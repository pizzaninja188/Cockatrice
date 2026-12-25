//! CR 601.2f and 702.51: normalized spell demands, shared by previews and Convoke commits.
//! Unexpected Assistance and Merrow Skyswimmer require the same colored/hybrid payment rules.
use super::super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::engine) struct Demand {
    /// W, U, B, R, G, C, generic, snow. Generic and snow are never mana-pool slots.
    pub amounts: [u32; 8],
    pub life: u32,
}

/// Index of the generic amount in [`Demand::amounts`].
pub(in crate::engine) const GENERIC: usize = 6;
/// Index of the `{S}` amount in [`Demand::amounts`] (CR 107.4h).
pub(in crate::engine) const SNOW: usize = 7;
/// Normalization sentinel for a Phyrexian branch paid with life.
const LIFE: usize = 8;

/// CR 107.4h: assign `amounts[SNOW]` `{S}` pips to colors of `mana`, using at most `snow[c]`
/// snow-source units of color `c` and leaving each color's fixed demand payable. A colored demand
/// can use either snow or nonsnow mana, so taking snow only from each color's slack is exact.
/// A symbol the permission covers keeps no per-type requirement.
pub(in crate::engine) fn snow_assignment(
    amounts: &[u32; 8],
    mana: [u32; 6],
    snow: [u32; 6],
    permission: ManaSpendPermission,
) -> [u32; 6] {
    let mut left = amounts[SNOW];
    let mut out = [0; 6];
    for slot in [5, 0, 1, 2, 3, 4] {
        let reserved = if permission.covers(slot) {
            0
        } else {
            amounts[slot]
        };
        let take = left
            .min(snow[slot])
            .min(mana[slot].saturating_sub(reserved));
        out[slot] = take;
        left -= take;
    }
    out
}

impl Demand {
    #[cfg(test)]
    pub fn pay(&self, creatures: &[usize], mana: [u32; 6]) -> Option<Self> {
        self.pay_with_permission(creatures, mana, [0; 6], ManaSpendPermission::None)
    }

    /// Pay this demand with `creatures` (Convoke/Waterbend slots) and exactly `mana`, of which
    /// at most `snow[c]` units of color `c` come from snow sources. Creatures never pay `{S}`.
    pub fn pay_with_permission(
        &self,
        creatures: &[usize],
        mana: [u32; 6],
        snow: [u32; 6],
        permission: ManaSpendPermission,
    ) -> Option<Self> {
        let mut result = self.clone();
        for &slot in creatures {
            if slot == SNOW {
                return None;
            }
            let amount = result.amounts.get_mut(slot)?;
            *amount = amount.checked_sub(1)?;
        }
        let assigned = snow_assignment(&result.amounts, mana, snow, permission);
        let mut mana = mana;
        for slot in 0..6 {
            mana[slot] -= assigned[slot];
            result.amounts[SNOW] -= assigned[slot];
        }
        if !permission.is_none() {
            // Unless any type can pay {C}, only actual colorless mana can. Reserve it first; all
            // remaining actual mana can satisfy covered or generic pips. Paying typed demands
            // before generic leaves the most flexible residual for later Convoke taps.
            let true_colorless = if permission.covers(5) {
                0
            } else {
                mana[5].min(result.amounts[5])
            };
            result.amounts[5] -= true_colorless;
            let mut remaining =
                mana.into_iter().map(u64::from).sum::<u64>() - u64::from(true_colorless);
            for (slot, demand) in result.amounts[..6].iter_mut().enumerate() {
                if !permission.covers(slot) {
                    continue;
                }
                let used = remaining.min(u64::from(*demand)) as u32;
                *demand -= used;
                remaining -= u64::from(used);
            }
            result.amounts[6] = result.amounts[6].checked_sub(u32::try_from(remaining).ok()?)?;
            return Some(result);
        }
        for (slot, amount) in mana.into_iter().enumerate() {
            let colored = amount.min(result.amounts[slot]);
            result.amounts[slot] -= colored;
            result.amounts[6] = result.amounts[6].checked_sub(amount - colored)?;
        }
        Some(result)
    }

    /// CR 118.7c: typed mana the reduction finds no matching symbol for reduces generic mana
    /// instead. CR 107.4h: `{S}` is neither, so it is never reduced.
    fn reduce(&mut self, reduction: FixedMana) {
        let mut generic = reduction.generic;
        for (amount, reduced) in self.amounts[..GENERIC].iter_mut().zip(reduction.typed) {
            generic = generic.saturating_add(reduced.saturating_sub(*amount));
            *amount = amount.saturating_sub(reduced);
        }
        self.amounts[GENERIC] = self.amounts[GENERIC].saturating_sub(generic);
    }

    pub fn complete(&self) -> bool {
        self.amounts.iter().all(|n| *n == 0)
    }

    pub fn label(&self) -> String {
        let mut text = String::new();
        if self.amounts[GENERIC] > 0 {
            text.push_str(&format!("{{{}}}", self.amounts[GENERIC]));
        }
        let typed = [SNOW, 0, 1, 2, 3, 4, 5].map(|slot| self.amounts[slot]);
        for (symbol, amount) in ["S", "W", "U", "B", "R", "G", "C"].into_iter().zip(typed) {
            // Display huge costs compactly; never allocate proportional to a client-supplied X.
            if amount > 20 {
                text.push_str(&format!("{amount} x {{{symbol}}}"));
            } else {
                for _ in 0..amount {
                    text.push_str(&format!("{{{symbol}}}"));
                }
            }
        }
        if text.is_empty() {
            text.push_str("{0}");
        }
        if self.life > 0 {
            text.push_str(&format!(" + {} life", self.life));
        }
        text
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::engine) enum PhyrexianPayment {
    Mana(ColorPip),
    Life,
}

/// Resolve only declared Phyrexian branches against the active indexed cost. Ordinary
/// mono-Phyrexian omission retains its legacy mana branch; hybrid Phyrexian is explicit.
pub(in crate::engine) fn validated_phyrexian_choices(
    cost: &ManaCost,
    choices: &[rv1::FlexPipPayment],
) -> Result<Vec<Option<PhyrexianPayment>>, EngineError> {
    let mut selected = vec![None; cost.pips.len()];
    for choice in choices {
        let index = choice.pip_index as usize;
        let Some(pip) = cost.pips.get(index) else {
            return Err(EngineError::Illegal("invalid flexible pip selection"));
        };
        if selected[index].is_some() {
            return Err(EngineError::Illegal("duplicate flexible pip selection"));
        }
        selected[index] = Some(match pip {
            ManaSymbol::Phyrexian(color) if choice.mana_color == 0 => {
                if choice.pay_life {
                    PhyrexianPayment::Life
                } else {
                    PhyrexianPayment::Mana(*color)
                }
            }
            ManaSymbol::HybridPhyrexian(_, _) if choice.pay_life && choice.mana_color == 0 => {
                PhyrexianPayment::Life
            }
            ManaSymbol::HybridPhyrexian(a, b) if !choice.pay_life => {
                let color = match rv1::ManaColor::try_from(choice.mana_color).ok() {
                    Some(rv1::ManaColor::White) => ColorPip::W,
                    Some(rv1::ManaColor::Blue) => ColorPip::U,
                    Some(rv1::ManaColor::Black) => ColorPip::B,
                    Some(rv1::ManaColor::Red) => ColorPip::R,
                    Some(rv1::ManaColor::Green) => ColorPip::G,
                    _ => return Err(EngineError::Illegal("invalid hybrid Phyrexian color")),
                };
                if color != *a && color != *b {
                    return Err(EngineError::Illegal(
                        "hybrid Phyrexian color is not a component",
                    ));
                }
                PhyrexianPayment::Mana(color)
            }
            _ => return Err(EngineError::Illegal("invalid flexible pip selection")),
        });
    }
    for (index, pip) in cost.pips.iter().enumerate() {
        match pip {
            ManaSymbol::HybridPhyrexian(_, _) if selected[index].is_none() => {
                return Err(EngineError::Illegal(
                    "hybrid Phyrexian pip needs an announced branch",
                ));
            }
            ManaSymbol::Phyrexian(color) if selected[index].is_none() => {
                selected[index] = Some(PhyrexianPayment::Mana(*color));
            }
            _ => {}
        }
    }
    Ok(selected)
}

pub(in crate::engine) fn normalize(
    cost: &ManaCost,
    x: u32,
    increase: FixedMana,
    reduction: impl Into<FixedMana>,
    life_pips: &[rv1::FlexPipPayment],
) -> Result<Vec<Demand>, EngineError> {
    normalize_branches(cost, x, increase, reduction.into(), Some(life_pips))
}

/// Read-only offers consider every Phyrexian branch; commits still require explicit choices.
/// Deduplicate equal demands as each pip is expanded, as for ordinary hybrid costs.
pub(in crate::engine) fn unannounced_demands(cost: &ManaCost) -> Result<Vec<Demand>, EngineError> {
    normalize_branches(cost, 0, FixedMana::default(), FixedMana::default(), None)
}

/// `increase` is fixed-type mana outside the indexed pips: generic cost increases and folded
/// repeated fees such as Multikicker's. `reduction` applies to the whole of each branch.
fn normalize_branches(
    cost: &ManaCost,
    x: u32,
    increase: FixedMana,
    reduction: FixedMana,
    life_pips: Option<&[rv1::FlexPipPayment]>,
) -> Result<Vec<Demand>, EngineError> {
    let phyrexian = life_pips
        .map(|choices| validated_phyrexian_choices(cost, choices))
        .transpose()?;

    let [w, u, b, r, g, c] = increase.typed;
    let mut demands = vec![Demand {
        amounts: [w, u, b, r, g, c, increase.generic, 0],
        life: 0,
    }];
    for (index, pip) in cost.pips.iter().enumerate() {
        let options: Vec<(usize, u32)> = match pip {
            ManaSymbol::W => vec![(0, 1)],
            ManaSymbol::U => vec![(1, 1)],
            ManaSymbol::B => vec![(2, 1)],
            ManaSymbol::R => vec![(3, 1)],
            ManaSymbol::G => vec![(4, 1)],
            ManaSymbol::C => vec![(5, 1)],
            ManaSymbol::Generic(n) => vec![(6, *n)],
            ManaSymbol::X => vec![(6, x)],
            ManaSymbol::S => vec![(SNOW, 1)],
            ManaSymbol::Hybrid(a, b) => vec![
                (super::mana::color_index(*a), 1),
                (super::mana::color_index(*b), 1),
            ],
            ManaSymbol::MonoHybrid(n, c) => vec![(super::mana::color_index(*c), 1), (6, *n)],
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_, _) => {
                if let Some(phyrexian) = &phyrexian {
                    match phyrexian[index].expect("validated Phyrexian choice") {
                        PhyrexianPayment::Life => vec![(LIFE, 2)],
                        PhyrexianPayment::Mana(color) => vec![(super::mana::color_index(color), 1)],
                    }
                } else {
                    match pip {
                        ManaSymbol::Phyrexian(color) => {
                            vec![(super::mana::color_index(*color), 1), (LIFE, 2)]
                        }
                        ManaSymbol::HybridPhyrexian(a, b) => vec![
                            (super::mana::color_index(*a), 1),
                            (super::mana::color_index(*b), 1),
                            (LIFE, 2),
                        ],
                        _ => unreachable!(),
                    }
                }
            }
        };
        let mut next = std::collections::BTreeSet::new();
        for demand in demands {
            for &(slot, amount) in &options {
                let mut d = demand.clone();
                let target = if slot == LIFE {
                    &mut d.life
                } else {
                    &mut d.amounts[slot]
                };
                *target = target
                    .checked_add(amount)
                    .ok_or(EngineError::Illegal("spell cost overflow"))?;
                next.insert(d);
            }
        }
        demands = next.into_iter().collect();
    }
    for demand in &mut demands {
        demand.reduce(reduction);
    }
    demands.sort();
    demands.dedup();
    Ok(demands)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snow_pips_survive_generic_reduction_and_need_snow_mana_with_slack() {
        // CR 107.4h: {S} is not generic, so a generic reduction leaves it in place.
        let demands = normalize(
            &ManaCost::parse("{1}{S}{B}").unwrap(),
            0,
            FixedMana::default(),
            5,
            &[],
        )
        .unwrap();
        assert_eq!(demands.len(), 1);
        let demand = &demands[0];
        assert_eq!(demand.amounts, [0, 0, 1, 0, 0, 0, 0, 1]);
        assert_eq!(demand.label(), "{S}{B}");
        // One snow B and one nonsnow B pay {S}{B} whichever B is snow.
        let paid = demand.pay_with_permission(
            &[],
            [0, 0, 2, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            ManaSpendPermission::None,
        );
        assert!(paid.is_some_and(|rest| rest.complete()));
        // A single snow B cannot pay both {S} and {B}.
        assert!(demand
            .pay_with_permission(
                &[],
                [0, 0, 1, 0, 0, 0],
                [0, 0, 1, 0, 0, 0],
                ManaSpendPermission::None
            )
            .is_none_or(|rest| !rest.complete()));
        // Nonsnow mana never pays {S}.
        assert!(demand
            .pay_with_permission(&[], [0, 0, 2, 0, 0, 0], [0; 6], ManaSpendPermission::None)
            .is_none_or(|rest| !rest.complete()));
        // Snow mana of another color pays {S} while nonsnow B pays {B}.
        assert!(demand
            .pay_with_permission(
                &[],
                [0, 0, 1, 0, 1, 0],
                [0, 0, 0, 0, 1, 0],
                ManaSpendPermission::None
            )
            .is_some_and(|rest| rest.complete()));
    }

    #[test]
    fn convoke_normalizes_hybrid_before_reductions_and_keeps_colorless_distinct() {
        let variants = normalize(
            &ManaCost::parse("{X}{2/W}{C}").unwrap(),
            2,
            FixedMana::generic(1),
            4,
            &[],
        )
        .expect("engine-calculated demands");
        assert!(variants
            .iter()
            .any(|d| d.amounts == [1, 0, 0, 0, 0, 1, 0, 0]));
        assert!(variants
            .iter()
            .any(|d| d.amounts == [0, 0, 0, 0, 0, 1, 1, 0]));
        assert_eq!(variants.len(), 2);
    }

    #[test]
    fn typed_reductions_spill_into_generic_after_the_branch_is_chosen() {
        let one_of_each = ManaCost::parse("{W}{U}{B}{R}{G}")
            .unwrap()
            .fixed_mana()
            .unwrap();
        for (cost, expected) in [
            ("{4}{G}{G}", vec!["{G}"]),
            ("{7}", vec!["{2}"]),
            ("{2}{W}{U}{B}{R}{G}", vec!["{2}"]),
            ("{C}{S}{S}", vec!["{S}{S}{C}"]),
            // {W/B}{W/B} paid with two different colors leaves nothing; with one color, one pip.
            ("{W/B}{W/B}", vec!["{0}", "{B}", "{W}"]),
            // The {2} branch is generic mana, so the unused red reduction applies to it.
            ("{2/R}{R}{R}", vec!["{R}{R}", "{R}"]),
        ] {
            let mut labels = normalize(
                &ManaCost::parse(cost).unwrap(),
                0,
                FixedMana::default(),
                one_of_each,
                &[],
            )
            .unwrap()
            .iter()
            .map(Demand::label)
            .collect::<Vec<_>>();
            let mut expected = expected;
            labels.sort();
            expected.sort();
            assert_eq!(labels, expected, "{cost}");
        }
    }

    #[test]
    fn convoke_phyrexian_life_is_not_a_creature_payment() {
        let cost = ManaCost::parse("{1}{U/P}").unwrap();
        let demand = normalize(
            &cost,
            0,
            FixedMana::default(),
            0,
            &[rv1::FlexPipPayment {
                pip_index: 1,
                pay_life: true,
                mana_color: 0,
            }],
        )
        .expect("life selection");
        assert_eq!(demand[0].life, 2);
        assert_eq!(demand[0].amounts, [0, 0, 0, 0, 0, 0, 1, 0]);
        assert!(normalize(
            &cost,
            0,
            FixedMana::default(),
            0,
            &[rv1::FlexPipPayment {
                pip_index: 0,
                pay_life: true,
                mana_color: 0,
            }]
        )
        .is_err());
    }

    #[test]
    fn convoke_demand_matches_hybrid_x_and_modifier_payment_without_mana_creation() {
        let variants = normalize(
            &ManaCost::parse("{X}{W/U}{C}").unwrap(),
            3,
            FixedMana::generic(2),
            4,
            &[],
        )
        .unwrap();
        assert!(variants.iter().any(|d| d
            .pay(&[0, 6], [0, 0, 0, 0, 0, 1])
            .is_some_and(|r| r.complete())));
        assert!(variants.iter().any(|d| d
            .pay(&[1], [0, 0, 0, 0, 0, 2])
            .is_some_and(|r| r.complete())));
        assert!(
            variants.iter().all(|d| d.pay(&[0, 6, 6], [0; 6]).is_none()),
            "generic creatures never pay explicit C"
        );
        assert!(
            variants.iter().all(|d| d.pay(&[4], [0; 6]).is_none()),
            "green cannot pay W/U"
        );
        assert!(normalize(
            &ManaCost::parse("{X}{1}").unwrap(),
            u32::MAX,
            FixedMana::default(),
            0,
            &[]
        )
        .is_err());
    }
}
