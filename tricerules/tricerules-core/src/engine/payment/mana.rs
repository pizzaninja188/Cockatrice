use super::super::*;
use crate::state::{ManaCounts, ManaPool, ManaProvenance};

/// Pool counts indexed `[W, U, B, R, G, C]`. `C` is the colorless slot.
pub(in crate::engine) type PoolVec = [u32; 6];
pub(in crate::engine) const POOL_C: usize = 5;

/// Index into a [`PoolVec`] for a colored pip.
pub(in crate::engine) fn color_index(c: ColorPip) -> usize {
    match c {
        ColorPip::W => 0,
        ColorPip::U => 1,
        ColorPip::B => 2,
        ColorPip::R => 3,
        ColorPip::G => 4,
    }
}

/// A flexible pip resolved against the pool after fixed colored/colorless demands are met.
pub(in crate::engine) enum FlexPip {
    /// Pay one mana of either color (hybrid `{G/U}`).
    Hybrid(ColorPip, ColorPip),
    /// Pay one mana of the color, or `n` generic (mono-hybrid `{2/W}`).
    Mono(u32, ColorPip),
    /// Pay one mana of the color (Phyrexian `{B/P}` paid with mana, not life).
    Color(ColorPip),
}

/// Backtracking solve: can `flex` plus `generic` generic mana be paid from `pool`?
pub(in crate::engine) fn solve_flex(
    pool: PoolVec,
    flex: &[FlexPip],
    idx: usize,
    generic: u32,
) -> Option<PoolVec> {
    if idx == flex.len() {
        let mut p = pool;
        let mut g = generic;
        for &i in &[POOL_C, 0, 1, 2, 3, 4] {
            let t = g.min(p[i]);
            p[i] -= t;
            g -= t;
        }
        return (g == 0).then_some(p);
    }
    match &flex[idx] {
        FlexPip::Hybrid(a, b) => {
            for &c in &[*a, *b] {
                let i = color_index(c);
                if pool[i] > 0 {
                    let mut p = pool;
                    p[i] -= 1;
                    if let Some(r) = solve_flex(p, flex, idx + 1, generic) {
                        return Some(r);
                    }
                }
            }
            None
        }
        FlexPip::Color(c) => {
            let i = color_index(*c);
            if pool[i] == 0 {
                return None;
            }
            let mut p = pool;
            p[i] -= 1;
            solve_flex(p, flex, idx + 1, generic)
        }
        FlexPip::Mono(n, c) => {
            let i = color_index(*c);
            if pool[i] > 0 {
                let mut p = pool;
                p[i] -= 1;
                if let Some(r) = solve_flex(p, flex, idx + 1, generic) {
                    return Some(r);
                }
            }
            solve_flex(pool, flex, idx + 1, generic + n)
        }
    }
}

pub(in crate::engine) fn solve_flex_with_required_spend(
    pool: PoolVec,
    flex: &[FlexPip],
    idx: usize,
    generic: u32,
    max_remaining: PoolVec,
) -> Option<PoolVec> {
    if idx == flex.len() {
        let mut p = pool;
        let mut g = generic;
        for i in 0..6 {
            let required = p[i].saturating_sub(max_remaining[i]);
            if required > g {
                return None;
            }
            p[i] -= required;
            g -= required;
        }
        for &i in &[POOL_C, 0, 1, 2, 3, 4] {
            let t = g.min(p[i]);
            p[i] -= t;
            g -= t;
        }
        return (g == 0 && (0..6).all(|i| p[i] <= max_remaining[i])).then_some(p);
    }
    match &flex[idx] {
        FlexPip::Hybrid(a, b) => {
            for &color in &[*a, *b] {
                let i = color_index(color);
                if pool[i] > 0 {
                    let mut next = pool;
                    next[i] -= 1;
                    if let Some(result) =
                        solve_flex_with_required_spend(next, flex, idx + 1, generic, max_remaining)
                    {
                        return Some(result);
                    }
                }
            }
            None
        }
        FlexPip::Color(color) => {
            let i = color_index(*color);
            if pool[i] == 0 {
                return None;
            }
            let mut next = pool;
            next[i] -= 1;
            solve_flex_with_required_spend(next, flex, idx + 1, generic, max_remaining)
        }
        FlexPip::Mono(amount, color) => {
            let i = color_index(*color);
            if pool[i] > 0 {
                let mut next = pool;
                next[i] -= 1;
                if let Some(result) =
                    solve_flex_with_required_spend(next, flex, idx + 1, generic, max_remaining)
                {
                    return Some(result);
                }
            }
            solve_flex_with_required_spend(
                pool,
                flex,
                idx + 1,
                generic.saturating_add(*amount),
                max_remaining,
            )
        }
    }
}

/// One provenance's exact debit within a [`ManaPaymentPlan`].
pub(in crate::engine) type ManaDebit = (ManaProvenance, ManaCounts);

#[derive(Debug, Clone)]
pub(in crate::engine) struct ManaPaymentPlan {
    pub(in crate::engine) life_cost: u32,
    /// Count of symbols paid with life, not life points.
    pub(in crate::engine) phyrexian_symbols_paid_with_life: u32,
    /// The weakest live as-though permission this exact debit needs, beyond what the cost itself
    /// grants, even if another allocation from the same pool would pay without it.
    pub(in crate::engine) required_permission: ManaSpendPermission,
    /// Exact mana removed from each provenance of the pool, merged per provenance.
    debits: Vec<ManaDebit>,
    expected_pool: ManaPool,
    expected_life: i32,
}

fn sum_debits<'a>(debits: impl Iterator<Item = &'a ManaDebit>) -> ManaCounts {
    debits.fold(ManaCounts::default(), |total, (_, amount)| {
        total.saturating_add(*amount)
    })
}

impl ManaPaymentPlan {
    /// Unrestricted mana by type that this exact plan removes from the pool.
    pub(in crate::engine) fn unrestricted_spent(&self) -> ManaAmount {
        sum_debits(
            self.debits
                .iter()
                .filter(|(provenance, _)| !provenance.is_restricted()),
        )
        .to_amount()
    }

    /// Restricted mana spent per group, in order of first debit.
    pub(in crate::engine) fn restricted_spent(&self) -> Vec<(u32, ManaAmount)> {
        let mut groups: Vec<(u32, ManaCounts)> = Vec::new();
        for (provenance, amount) in &self.debits {
            let Some(group_id) = provenance.restriction_group_id else {
                continue;
            };
            match groups.iter_mut().find(|(id, _)| *id == group_id) {
                Some((_, total)) => *total = total.saturating_add(*amount),
                None => groups.push((group_id, *amount)),
            }
        }
        groups
            .into_iter()
            .map(|(group_id, amount)| (group_id, amount.to_amount()))
            .collect()
    }

    pub(in crate::engine) fn colors_spent(&self) -> crate::state::ManaColorsSpent {
        let spent = sum_debits(self.debits.iter()).as_array();
        crate::state::ManaColorsSpent::from_presence(std::array::from_fn(|i| spent[i] > 0))
    }

    /// Actual debits for Expend (Bark-Knuckle Boxer, Teapot Slinger), not the printed cost.
    /// Life is not mana.
    pub(in crate::engine) fn mana_spent(&self) -> u64 {
        sum_debits(self.debits.iter()).total()
    }

    /// CR 107.4h: mana from snow sources spent by this payment, by type.
    pub(in crate::engine) fn snow_spent_by_type(&self) -> [u32; 6] {
        sum_debits(self.debits.iter().filter(|(provenance, _)| provenance.snow)).as_array()
    }

    /// CR 107.4h: the amount of snow mana "spent to pay a cost" that `{S}`-counting cards read.
    pub(in crate::engine) fn snow_spent(&self) -> u64 {
        self.snow_spent_by_type().into_iter().map(u64::from).sum()
    }

    /// Rebind an already accepted payment debit to the restored state when an earlier mana
    /// activation is reversed. The receipt keeps the exact provenance allocation; only its
    /// expected pool snapshot changes. A replay fails closed if any exact debit is no longer
    /// available, which identifies a later mana activation that depended on the reversed one.
    pub(in crate::engine) fn rebase_for_attack_receipt(
        &self,
        state: &GameState,
        player_idx: usize,
    ) -> Result<Self, EngineError> {
        let player = state
            .players
            .get(player_idx)
            .ok_or(EngineError::Illegal("attack mana receipt payer changed"))?;
        let mut check = player.mana_pool.clone();
        for (provenance, amount) in &self.debits {
            if !check.debit(*provenance, *amount) {
                return Err(EngineError::Illegal(if provenance.is_restricted() {
                    "later mana activation depends on the reversed restricted-mana receipt"
                } else {
                    "later mana activation depends on the reversed mana receipt"
                }));
            }
        }
        let mut rebased = self.clone();
        rebased.expected_pool = player.mana_pool.clone();
        rebased.expected_life = player.life;
        Ok(rebased)
    }

    pub(in crate::engine) fn remap_restricted_groups(&mut self, remap: &HashMap<u32, u32>) {
        for (provenance, _) in &mut self.debits {
            if let Some(mapped) = provenance
                .restriction_group_id
                .and_then(|group_id| remap.get(&group_id))
            {
                provenance.restriction_group_id = Some(*mapped);
            }
        }
    }
}

/// A validated restricted selection: group id and exact amount by type.
pub(in crate::engine) type RestrictedSelection = (u32, [u32; 6]);

pub(in crate::engine) fn validated_restricted_selections(
    pool: &ManaPool,
    restricted_selections: &[rv1::ManaSpendSelection],
    eligible_group_ids: &[u32],
) -> Result<Vec<RestrictedSelection>, EngineError> {
    let available_groups = pool.restricted_by_group();
    let mut out = Vec::with_capacity(restricted_selections.len());
    let mut seen_groups = HashSet::new();
    for selection in restricted_selections {
        let group_id = selection.restriction_group_id;
        if group_id == 0 || !seen_groups.insert(group_id) || !eligible_group_ids.contains(&group_id)
        {
            return Err(EngineError::Illegal(
                "invalid or ineligible restricted mana selection",
            ));
        }
        let amount = [
            selection.w,
            selection.u,
            selection.b,
            selection.r,
            selection.g,
            selection.c,
        ];
        if amount.iter().all(|count| *count == 0) {
            return Err(EngineError::Illegal("restricted mana selection is empty"));
        }
        let available = available_groups.get(&group_id).copied().unwrap_or_default();
        if !available.contains(ManaCounts::from_array(amount)) {
            return Err(EngineError::Illegal(
                "restricted mana selection exceeds pool",
            ));
        }
        out.push((group_id, amount));
    }
    Ok(out)
}

/// CR 107.4h: snow-source units per type that a payment may spend — unrestricted snow mana up
/// to `unrestricted_limit`, plus the snow part of each selected restricted amount.
pub(in crate::engine) fn snow_caps(
    pool: &ManaPool,
    unrestricted_limit: [u32; 6],
    restricted: &[RestrictedSelection],
) -> [u32; 6] {
    let by_provenance = pool.by_provenance();
    let snow_where = |matches: &dyn Fn(ManaProvenance) -> bool| -> [u32; 6] {
        by_provenance
            .iter()
            .filter(|(provenance, _)| provenance.snow && matches(*provenance))
            .fold(ManaCounts::default(), |total, (_, amount)| {
                total.saturating_add(*amount)
            })
            .as_array()
    };
    let unrestricted = snow_where(&|provenance| !provenance.is_restricted());
    let mut caps: [u32; 6] =
        std::array::from_fn(|slot| unrestricted[slot].min(unrestricted_limit[slot]));
    for (group_id, amount) in restricted {
        let group = snow_where(&|provenance| provenance.restriction_group_id == Some(*group_id));
        for slot in 0..6 {
            caps[slot] = caps[slot].saturating_add(group[slot].min(amount[slot]));
        }
    }
    caps
}

/// CR 107.4h: every way to give `count` `{S}` pips a mana type, each type within `caps`, in a
/// deterministic order. Costs carry few `{S}` pips, so the enumeration stays small.
fn snow_type_choices(count: u32, caps: [u32; 6]) -> Vec<[u32; 6]> {
    fn walk(
        slot: usize,
        left: u32,
        caps: &[u32; 6],
        current: &mut [u32; 6],
        out: &mut Vec<[u32; 6]>,
    ) {
        if slot == 6 {
            if left == 0 {
                out.push(*current);
            }
            return;
        }
        let rest_cap = caps[slot + 1..]
            .iter()
            .fold(0u32, |sum, cap| sum.saturating_add(*cap));
        let low = left.saturating_sub(rest_cap);
        let high = left.min(caps[slot]);
        if low > high {
            return;
        }
        for take in (low..=high).rev() {
            current[slot] = take;
            walk(slot + 1, left - take, caps, current, out);
        }
        current[slot] = 0;
    }
    let mut out = Vec::new();
    walk(0, count, &caps, &mut [0; 6], &mut out);
    out
}

/// Turn per-type spend totals into exact provenance debits.
///
/// Within each mana type, selected restricted amounts are spent in full and `snow_need[c]` units
/// of type `c` must come from snow sources (CR 107.4h). Other unrestricted mana is spent in
/// [`ManaProvenance::spend_rank`] order, keeping snow mana for `{S}` and retained mana for later
/// steps. Mana types are independent, so this greedy allocation is exact. `None` when the snow
/// need or an amount cannot be met.
pub(in crate::engine) fn allocate_debits(
    pool: &ManaPool,
    unrestricted_spend: [u32; 6],
    restricted: &[RestrictedSelection],
    snow_need: [u32; 6],
) -> Option<Vec<ManaDebit>> {
    struct Allocation {
        available: Vec<(ManaProvenance, [u32; 6])>,
        debits: Vec<ManaDebit>,
    }
    impl Allocation {
        fn take(&mut self, matches: impl Fn(ManaProvenance) -> bool, slot: usize, max: u32) -> u32 {
            let mut taken = 0;
            for (provenance, have) in &mut self.available {
                if taken == max {
                    break;
                }
                if !matches(*provenance) {
                    continue;
                }
                let amount = have[slot].min(max - taken);
                if amount == 0 {
                    continue;
                }
                have[slot] -= amount;
                taken += amount;
                let mut counts = [0; 6];
                counts[slot] = amount;
                let counts = ManaCounts::from_array(counts);
                match self
                    .debits
                    .iter_mut()
                    .find(|(debited, _)| debited == provenance)
                {
                    Some((_, total)) => *total = total.saturating_add(counts),
                    None => self.debits.push((*provenance, counts)),
                }
            }
            taken
        }
    }
    let mut allocation = Allocation {
        available: pool
            .by_provenance()
            .into_iter()
            .map(|(provenance, amount)| (provenance, amount.as_array()))
            .collect(),
        debits: Vec::new(),
    };
    let mut need = snow_need;
    for &(group_id, amount) in restricted {
        let group = Some(group_id);
        for slot in 0..6 {
            let snow = allocation.take(
                |p| p.restriction_group_id == group && p.snow,
                slot,
                amount[slot].min(need[slot]),
            );
            need[slot] -= snow;
            let mut left = amount[slot] - snow;
            left -= allocation.take(|p| p.restriction_group_id == group && !p.snow, slot, left);
            left -= allocation.take(|p| p.restriction_group_id == group, slot, left);
            if left != 0 {
                return None;
            }
        }
    }
    for slot in 0..6 {
        let snow = allocation.take(
            |p| !p.is_restricted() && p.snow,
            slot,
            unrestricted_spend[slot].min(need[slot]),
        );
        if snow < need[slot] {
            return None;
        }
        let left = unrestricted_spend[slot] - snow;
        if allocation.take(|p| !p.is_restricted(), slot, left) != left {
            return None;
        }
    }
    Some(allocation.debits)
}

/// Validate a mana payment without mutating the pool or life total. Activated costs use this
/// plan as one component of their all-or-nothing CR 601.2h transaction.
pub(in crate::engine) fn plan_mana_payment(
    state: &GameState,
    player_idx: usize,
    cost: &ManaCost,
    x_value: u32,
    extra_generic: u32,
    flex_payments: &[rv1::FlexPipPayment],
) -> Result<ManaPaymentPlan, EngineError> {
    plan_mana_payment_with_reduction(
        state,
        player_idx,
        cost,
        x_value,
        extra_generic,
        0,
        flex_payments,
    )
}

/// Determine a mana payment after applying CR 601.2f's generic increases-then-reductions order.
/// The reduction is applied only after the printed generic pips, X, and dynamic increases have
/// been combined, and `saturating_sub` implements CR 118.7's {0} floor.
#[allow(clippy::too_many_arguments)]
pub(in crate::engine) fn plan_mana_payment_with_reduction(
    state: &GameState,
    player_idx: usize,
    cost: &ManaCost,
    x_value: u32,
    extra_generic: u32,
    generic_reduction: u32,
    flex_payments: &[rv1::FlexPipPayment],
) -> Result<ManaPaymentPlan, EngineError> {
    plan_mana_payment_with_restricted_reduction(
        state,
        player_idx,
        cost,
        x_value,
        extra_generic,
        generic_reduction,
        flex_payments,
        &[],
        &[],
    )
}

#[allow(clippy::too_many_arguments)]
pub(in crate::engine) fn plan_mana_payment_with_restricted_reduction(
    state: &GameState,
    player_idx: usize,
    cost: &ManaCost,
    x_value: u32,
    extra_generic: u32,
    generic_reduction: u32,
    flex_payments: &[rv1::FlexPipPayment],
    restricted_selections: &[rv1::ManaSpendSelection],
    eligible_group_ids: &[u32],
) -> Result<ManaPaymentPlan, EngineError> {
    plan_mana_payment_with_permission(
        state,
        player_idx,
        cost,
        x_value,
        FixedMana::generic(extra_generic),
        generic_reduction,
        flex_payments,
        restricted_selections,
        eligible_group_ids,
        ManaSpendPermission::None,
    )
}

/// Plan using the payer's live as-though permission; all pool entries remain actual mana.
/// `extra_mana` is fixed-type mana outside the indexed pips (cost increases and folded repeated
/// fees).
#[allow(clippy::too_many_arguments)]
pub(in crate::engine) fn plan_mana_payment_with_permission(
    state: &GameState,
    player_idx: usize,
    cost: &ManaCost,
    x_value: u32,
    extra_mana: FixedMana,
    reduction: impl Into<FixedMana>,
    flex_payments: &[rv1::FlexPipPayment],
    restricted_selections: &[rv1::ManaSpendSelection],
    eligible_group_ids: &[u32],
    permission: ManaSpendPermission,
) -> Result<ManaPaymentPlan, EngineError> {
    let reduction = reduction.into();
    let phyrexian = super::demand::validated_phyrexian_choices(cost, flex_payments)?;

    let mut need_color: PoolVec = extra_mana.typed;
    let mut need_generic = extra_mana.generic;
    let mut snow_pips = 0u32;
    let mut life_cost = 0u32;
    let mut phyrexian_symbols_paid_with_life = 0u32;
    let mut flex: Vec<FlexPip> = Vec::new();
    // `extra_mana` may already hold a large folded count; saturation cannot make it payable.
    let add_color = |need: &mut PoolVec, slot: usize| need[slot] = need[slot].saturating_add(1);
    for (i, pip) in cost.pips.iter().enumerate() {
        match pip {
            ManaSymbol::W => add_color(&mut need_color, color_index(ColorPip::W)),
            ManaSymbol::U => add_color(&mut need_color, color_index(ColorPip::U)),
            ManaSymbol::B => add_color(&mut need_color, color_index(ColorPip::B)),
            ManaSymbol::R => add_color(&mut need_color, color_index(ColorPip::R)),
            ManaSymbol::G => add_color(&mut need_color, color_index(ColorPip::G)),
            ManaSymbol::C => add_color(&mut need_color, POOL_C),
            ManaSymbol::Generic(n) => need_generic = need_generic.saturating_add(*n),
            ManaSymbol::X => need_generic = need_generic.saturating_add(x_value),
            // CR 107.4h: neither generic nor colored; reductions of generic mana never apply.
            ManaSymbol::S => snow_pips += 1,
            ManaSymbol::Hybrid(a, b) => flex.push(FlexPip::Hybrid(*a, *b)),
            ManaSymbol::MonoHybrid(n, c) => flex.push(FlexPip::Mono(*n, *c)),
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_, _) => {
                match phyrexian[i].expect("validated Phyrexian choice") {
                    super::demand::PhyrexianPayment::Life => {
                        life_cost += 2;
                        phyrexian_symbols_paid_with_life += 1;
                    }
                    super::demand::PhyrexianPayment::Mana(color) => {
                        flex.push(FlexPip::Color(color))
                    }
                }
            }
        }
    }
    need_generic = need_generic.saturating_sub(reduction.generic);

    // CR 119.4: a player can pay life only if they have at least that much.
    if life_cost > 0 && state.players[player_idx].life < life_cost as i32 {
        return Err(EngineError::Illegal(
            "not enough life to pay Phyrexian cost",
        ));
    }

    let player = &state.players[player_idx];
    let pool = &player.mana_pool;
    let unrestricted: PoolVec = pool.unrestricted().as_array();
    let restricted =
        validated_restricted_selections(pool, restricted_selections, eligible_group_ids)?;
    let mut working = unrestricted;
    for (_, amount) in &restricted {
        for slot in 0..6 {
            working[slot] = working[slot].saturating_add(amount[slot]);
        }
    }
    let solve = |available: PoolVec, flex: &[FlexPip], generic: u32| {
        if restricted.is_empty() {
            solve_flex(available, flex, 0, generic)
        } else {
            solve_flex_with_required_spend(available, flex, 0, generic, unrestricted)
        }
    };
    // A typed reduction depends on which branch of each symbol is paid, so it needs the same
    // expansion as an as-though permission.
    let pay_by_demand = !permission.is_none() || reduction.has_typed();
    let expanded_demands = if pay_by_demand {
        // Expand hybrid alternatives before applying generic reductions. The printed colored
        // alternatives remain colored until after reduction, even though actual mana can pay them
        // as any color. Prefer the least-mana valid alternative when several are available.
        let mut demands =
            super::demand::normalize(cost, x_value, extra_mana, reduction, flex_payments)?;
        demands.sort_by_key(|demand| demand.amounts.iter().map(|&n| u64::from(n)).sum::<u64>());
        demands
    } else {
        Vec::new()
    };
    // CR 107.4h: try each assignment of `{S}` pips to snow mana types; the rest of the cost is
    // then paid from whatever remains. Without `{S}` this is the single empty assignment.
    let caps = snow_caps(pool, unrestricted, &restricted);
    let caps: PoolVec = std::array::from_fn(|slot| caps[slot].min(working[slot]));
    for snow in snow_type_choices(snow_pips, caps) {
        let mut available = working;
        for slot in 0..6 {
            available[slot] -= snow[slot];
        }
        let remaining = if pay_by_demand {
            expanded_demands.iter().find_map(|demand| {
                let mut available = available;
                for slot in (0..6).filter(|slot| !permission.covers(*slot)) {
                    available[slot] = available[slot].checked_sub(demand.amounts[slot])?;
                }
                let generic = demand
                    .amounts
                    .iter()
                    .enumerate()
                    .filter(|(slot, _)| *slot == super::demand::GENERIC || permission.covers(*slot))
                    .try_fold(0u32, |sum, (_, amount)| sum.checked_add(*amount))?;
                solve(available, &[], generic)
            })
        } else {
            (0..6)
                .try_for_each(|slot| {
                    available[slot] = available[slot].checked_sub(need_color[slot])?;
                    Some(())
                })
                .and_then(|()| solve(available, &flex, need_generic))
        };
        let Some(remaining) = remaining else {
            continue;
        };
        let restricted_total: PoolVec = std::array::from_fn(|slot| {
            restricted
                .iter()
                .fold(0u32, |sum, (_, amount)| sum.saturating_add(amount[slot]))
        });
        let unrestricted_spend: PoolVec = std::array::from_fn(|slot| {
            (working[slot] - remaining[slot]).saturating_sub(restricted_total[slot])
        });
        if let Some(debits) = allocate_debits(pool, unrestricted_spend, &restricted, snow) {
            return Ok(ManaPaymentPlan {
                life_cost,
                phyrexian_symbols_paid_with_life,
                required_permission: ManaSpendPermission::None,
                debits,
                expected_pool: pool.clone(),
                expected_life: player.life,
            });
        }
    }
    Err(EngineError::Illegal(
        "not enough mana in pool; tap your lands first",
    ))
}

/// Exact mana selections are used by explicit previews, Convoke and witnesses. Creatures
/// never enter this pool; the caller has already matched them against the normalized demand.
/// `snow` names how many units of each type must come from snow sources to pay `{S}`.
#[allow(clippy::too_many_arguments)]
pub(in crate::engine) fn plan_exact_mana_payment(
    state: &GameState,
    player_idx: usize,
    ordinary: [u32; 6],
    restricted: &[rv1::ManaSpendSelection],
    eligible: &[u32],
    life: u32,
    snow: [u32; 6],
) -> Result<ManaPaymentPlan, EngineError> {
    let player = &state.players[player_idx];
    let pool = &player.mana_pool;
    if !pool
        .unrestricted()
        .contains(ManaCounts::from_array(ordinary))
        || i64::from(life) > i64::from(player.life)
    {
        return Err(EngineError::Illegal("selected mana or life is unavailable"));
    }
    let restricted = validated_restricted_selections(pool, restricted, eligible)?;
    let debits = allocate_debits(pool, ordinary, &restricted, snow).ok_or(EngineError::Illegal(
        "selected mana cannot pay {S}: it needs mana from a snow source",
    ))?;
    Ok(ManaPaymentPlan {
        life_cost: life,
        phyrexian_symbols_paid_with_life: 0,
        required_permission: ManaSpendPermission::None,
        debits,
        expected_pool: pool.clone(),
        expected_life: player.life,
    })
}

pub(super) fn mana_payment_still_valid(
    state: &GameState,
    player_idx: usize,
    plan: &ManaPaymentPlan,
) -> bool {
    state.players.get(player_idx).is_some_and(|player| {
        plan.expected_pool == player.mana_pool && plan.expected_life == player.life
    })
}

pub(in crate::engine) fn commit_mana_payment(
    state: &mut GameState,
    player_idx: usize,
    plan: ManaPaymentPlan,
) {
    let pool = &mut state.players[player_idx].mana_pool;
    for (provenance, amount) in &plan.debits {
        let debited = pool.debit(*provenance, *amount);
        debug_assert!(debited, "validated mana debit must be available");
    }
    crate::engine::history::commit_life_change(state, player_idx, -(plan.life_cost as i32));
}
