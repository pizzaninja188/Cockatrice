//! Convoke (CR 702.51), shared by Unexpected Assistance and Merrow Skyswimmer.
//! Oracle/rulings checked 2026-08-26; CR 601.2f-h, 400.7, 702.51 in the official 2026-08-19 text.
//! Convoke and Waterbend queries never reserve objects, mutate state, or advance replay.
//! CastSpell, ActivateAbility and SubmitResolutionChoice commit the same validated payment plan.
use super::super::*;
use super::demand::{normalize, Demand};
use super::transaction::PreparedPaymentCosts;

pub(in crate::engine) fn mana_counts(mana: Option<&rv1::PaymentMana>) -> [u32; 6] {
    mana.map_or([0; 6], |m| [m.w, m.u, m.b, m.r, m.g, m.c])
}

pub(in crate::engine) fn selected_mana_total(
    mana: Option<&rv1::PaymentMana>,
    restricted: &[rv1::ManaSpendSelection],
) -> Result<u32, EngineError> {
    let total = mana_counts(mana)
        .into_iter()
        .chain(restricted.iter().flat_map(|selection| {
            [
                selection.w,
                selection.u,
                selection.b,
                selection.r,
                selection.g,
                selection.c,
            ]
        }))
        .try_fold(0u64, |total, amount| total.checked_add(u64::from(amount)))
        .ok_or(EngineError::Illegal("payment overflow"))?;
    u32::try_from(total).map_err(|_| EngineError::Illegal("payment overflow"))
}

fn mana_message(v: [u32; 6]) -> rv1::PaymentMana {
    rv1::PaymentMana {
        w: v[0],
        u: v[1],
        b: v[2],
        r: v[3],
        g: v[4],
        c: v[5],
    }
}

// Keep as much of one staged amount as still fits. Binary search keeps a preview bounded even
// for a very large X or a malicious amount; feasibility is monotonic as this amount increases.
fn retain_amount(requested: u32, mut fits: impl FnMut(u32) -> bool) -> u32 {
    let (mut low, mut high) = (0, requested);
    while low < high {
        let mid = low + (high - low) / 2 + (high - low) % 2;
        if fits(mid) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    fits(low);
    low
}

fn slot(kind: i32) -> Option<usize> {
    match kind {
        1..=5 => Some(kind as usize - 1),
        6 => Some(6),
        _ => None,
    }
}

/// CR 107.4h: snow-source units per type an exact selection may spend: its ordinary mana up
/// to the pool's unrestricted snow mana, plus the snow part of each restricted selection.
fn selection_snow_caps(
    pool: &crate::state::ManaPool,
    ordinary: [u32; 6],
    restricted: &[rv1::ManaSpendSelection],
) -> [u32; 6] {
    let restricted = restricted
        .iter()
        .map(|r| (r.restriction_group_id, [r.w, r.u, r.b, r.r, r.g, r.c]))
        .collect::<Vec<_>>();
    super::mana::snow_caps(pool, ordinary, &restricted)
}

type SelectionInputs = (Vec<usize>, [u32; 6], [u32; 6]);

fn selection_inputs(
    pool: &crate::state::ManaPool,
    cost: &PreparedPaymentCosts,
    selection: &rv1::PaymentSelection,
) -> Result<SelectionInputs, EngineError> {
    let ordinary = mana_counts(selection.mana.as_ref());
    let mut mana = ordinary;
    for r in &cost.restricted_mana {
        for (i, n) in [r.w, r.u, r.b, r.r, r.g, r.c].into_iter().enumerate() {
            mana[i] = mana[i]
                .checked_add(n)
                .ok_or(EngineError::Illegal("payment overflow"))?;
        }
    }
    let mut creatures = selection
        .convoke
        .iter()
        .map(|c| slot(c.kind).ok_or(EngineError::Illegal("invalid Convoke contribution")))
        .collect::<Result<Vec<_>, _>>()?;
    creatures.extend(std::iter::repeat_n(6, selection.waterbend.len()));
    let snow = selection_snow_caps(pool, ordinary, &cost.restricted_mana);
    Ok((creatures, mana, snow))
}

fn residuals(
    pool: &crate::state::ManaPool,
    cost: &PreparedPaymentCosts,
    selection: &rv1::PaymentSelection,
    live: ManaSpendPermission,
) -> Result<Vec<Demand>, EngineError> {
    let (creatures, mana, snow) = selection_inputs(pool, cost, selection)?;
    let permission = cost.combined_permission(live);
    Ok(normalize(
        &cost.mana,
        cost.x_value,
        cost.extra_mana,
        cost.generic_reduction,
        &cost.flex_payments,
    )?
    .into_iter()
    .filter_map(|d| d.pay_with_permission(&creatures, mana, snow, permission))
    .collect())
}

/// CR 107.4h: how many units of each type an exact selection must take from snow sources to pay
/// the cost's `{S}` pips. Uses the first demand the selection completes, else the first demand.
pub(in crate::engine) fn explicit_snow_assignment(
    pool: &crate::state::ManaPool,
    cost: &PreparedPaymentCosts,
    selection: &rv1::PaymentSelection,
    live: ManaSpendPermission,
) -> Result<[u32; 6], EngineError> {
    if !cost
        .mana
        .pips
        .iter()
        .any(|pip| matches!(pip, ManaSymbol::S))
    {
        return Ok([0; 6]);
    }
    let (creatures, mana, snow) = selection_inputs(pool, cost, selection)?;
    let permission = cost.combined_permission(live);
    let mut first = None;
    for demand in normalize(
        &cost.mana,
        cost.x_value,
        cost.extra_mana,
        cost.generic_reduction,
        &cost.flex_payments,
    )? {
        let mut amounts = demand.amounts;
        let creatures_fit = creatures.iter().all(|&slot| {
            amounts
                .get_mut(slot)
                .and_then(|amount| amount.checked_sub(1).map(|left| *amount = left))
                .is_some()
        });
        if !creatures_fit {
            continue;
        }
        let assignment = super::demand::snow_assignment(&amounts, mana, snow, permission);
        if demand
            .pay_with_permission(&creatures, mana, snow, permission)
            .is_some_and(|rest| rest.complete())
        {
            return Ok(assignment);
        }
        first.get_or_insert(assignment);
    }
    Ok(first.unwrap_or([0; 6]))
}

impl GameEngine {
    pub(in crate::engine) fn payment_object_ref(&self, oid: ObjectId) -> rv1::CostObjectRef {
        rv1::CostObjectRef {
            object_id: oid,
            zone_change_generation: self
                .state
                .zone_change_generation
                .get(&oid)
                .copied()
                .unwrap_or(0),
        }
    }

    pub(super) fn convoke_candidate(
        &self,
        player: PlayerId,
        costs: &PreparedPaymentCosts,
        c: &rv1::ObjectPaymentContribution,
    ) -> bool {
        let Some(reference) = c.object.as_ref() else {
            return false;
        };
        let oid = reference.object_id;
        if self.payment_object_ref(oid) != *reference || !costs.can_convoke(oid) {
            return false;
        }
        let Some(object) = self.state.objects.get(&oid) else {
            return false;
        };
        if object.zone != Zone::Battlefield || object.tapped || object.controller != player {
            return false;
        }
        let Some(characteristics) = self.characteristics(oid) else {
            return false;
        };
        if !characteristics.is_creature() {
            return false;
        }
        match slot(c.kind) {
            Some(6) => true,
            Some(i @ 0..=4) => characteristics.colors.contains(
                &[
                    Color::White,
                    Color::Blue,
                    Color::Black,
                    Color::Red,
                    Color::Green,
                ][i],
            ),
            _ => false,
        }
    }

    pub(in crate::engine) fn validate_explicit_payment(
        &self,
        player: PlayerId,
        source: ObjectId,
        has_convoke: bool,
        costs: &PreparedPaymentCosts,
        selection: &rv1::PaymentSelection,
    ) -> Result<u32, EngineError> {
        self.validate_explicit_payment_at_receipt(
            player,
            self.payment_object_ref(source),
            has_convoke,
            costs,
            selection,
        )
    }

    pub(in crate::engine) fn validate_explicit_payment_at_receipt(
        &self,
        player: PlayerId,
        source: rv1::CostObjectRef,
        has_convoke: bool,
        costs: &PreparedPaymentCosts,
        selection: &rv1::PaymentSelection,
    ) -> Result<u32, EngineError> {
        if selection.expected_state_revision != self.state.command_index
            || selection.source.as_ref() != Some(&source)
        {
            return Err(EngineError::Illegal("stale payment"));
        }
        let mut seen = HashSet::new();
        for c in &selection.convoke {
            if !has_convoke
                || !self.convoke_candidate(player, costs, c)
                || !seen.insert(c.object.as_ref().map(|o| o.object_id))
            {
                return Err(EngineError::Illegal(
                    "illegal or duplicate Convoke selection",
                ));
            }
        }
        if !selection.waterbend.is_empty() && costs.waterbend_limit.is_none() {
            return Err(EngineError::Illegal("unexpected Waterbend contribution"));
        }
        if selection.waterbend.len() > costs.waterbend_limit.unwrap_or(0) as usize
            || selection.waterbend.iter().any(|reference| {
                !self.waterbend_candidate(player, costs, reference)
                    || !seen.insert(Some(reference.object_id))
            })
        {
            return Err(EngineError::Illegal(
                "illegal or duplicate Waterbend selection",
            ));
        }
        residuals(
            &self.state.players[self
                .state
                .player_idx(player)
                .ok_or(EngineError::UnknownPlayer(player))?]
            .mana_pool,
            costs,
            selection,
            self.mana_spend_permission(player),
        )?
        .into_iter()
        .find(Demand::complete)
        .map(|d| d.life)
        .ok_or(EngineError::Illegal("payment is incomplete or excessive"))
    }

    pub fn preview_payment(
        &self,
        player: PlayerId,
        request: &rv1::PreviewPayment,
    ) -> rv1::PaymentPreview {
        let mut response = rv1::PaymentPreview {
            transaction_id: request.transaction_id,
            revision: request.revision,
            ..Default::default()
        };
        if let Err(error) = self.fill_payment_preview(player, request, &mut response) {
            response.error = error.to_string();
        }
        response
    }

    fn fill_payment_preview(
        &self,
        player: PlayerId,
        request: &rv1::PreviewPayment,
        response: &mut rv1::PaymentPreview,
    ) -> Result<(), EngineError> {
        if [
            request.cast_spell.is_some(),
            request.activate_ability.is_some(),
            request.resolution_choice.is_some(),
            request.execute_permanent_action.is_some(),
            request.commit_spell_cast.is_some(),
            request.commit_ability_activation.is_some(),
            request.commit_attack_declaration.is_some(),
        ]
        .into_iter()
        .filter(|present| *present)
        .count()
            != 1
        {
            return Err(EngineError::Illegal(
                "payment preview requires exactly one action",
            ));
        }
        let (mut prepared, source, mut selection, allows_convoke, validate_all_resources) =
            if let Some(command) = &request.commit_spell_cast {
                let pending = self
                    .state
                    .pending_spell_cast
                    .as_ref()
                    .ok_or(EngineError::Illegal("no spell cast is being paid"))?;
                if pending.caster != player || pending.transaction_id != command.transaction_id {
                    return Err(EngineError::Illegal("stale spell-cast transaction"));
                }
                self.validate_pending_spell_cast_emblem_constraints(pending)?;
                let internal = self
                    .pending_spell_cast_internal
                    .as_ref()
                    .ok_or(EngineError::Illegal("missing locked spell cost"))?;
                let mut prepared = internal.prepared.payment.clone();
                prepared.eligible_restricted_mana =
                    self.eligible_restricted_mana_for_pending_spell_cast(pending)?;
                prepared.restricted_mana = command.restricted_mana.clone();
                (
                    prepared,
                    Some(self.payment_object_ref(pending.reserved_object_id)),
                    command.payment.clone().unwrap_or_default(),
                    internal.prepared.convoke,
                    false,
                )
            } else if let Some(command) = &request.commit_ability_activation {
                let (costs, source, accepted_aggregate) =
                    self.prepare_pending_ability_payment(player, command)?;
                (
                    costs,
                    Some(source),
                    command.payment.clone().unwrap_or_default(),
                    false,
                    accepted_aggregate,
                )
            } else if let Some(command) = &request.commit_attack_declaration {
                let pending = self
                    .state
                    .pending_attack_declaration
                    .as_ref()
                    .ok_or(EngineError::Illegal("no attack declaration is being paid"))?;
                if pending.attacking_player_id != player
                    || pending.transaction_id != command.transaction_id
                    || pending.revision != command.expected_revision
                {
                    return Err(EngineError::Illegal("stale attack declaration payment"));
                }
                (
                    self.prepare_attack_payment_costs(
                        player,
                        pending.generic_mana_cost,
                        &command.restricted_mana,
                    )?,
                    None,
                    command.payment.clone().unwrap_or_default(),
                    false,
                    false,
                )
            } else if let Some(command) = &request.cast_spell {
                if self.special_cast_method(player).is_none()
                    && (self.state.priority_player_id() != player
                        || self.state.blocking_choice().is_some())
                {
                    return Err(EngineError::Illegal("spell payment is not available now"));
                }
                let cast = self.prepare_spell_cast(player, command)?;
                (
                    cast.payment,
                    Some(self.payment_object_ref(cast.oid)),
                    command.payment.clone().unwrap_or_default(),
                    cast.convoke,
                    false,
                )
            } else if let Some(command) = &request.activate_ability {
                (
                    self.prepare_activation_payment(player, command)?,
                    Some(self.payment_object_ref(command.source_object_id)),
                    command.payment.clone().unwrap_or_default(),
                    false,
                    false,
                )
            } else if let Some(command) = &request.resolution_choice {
                self.validate_resolution_prompt_id(player, command.resolution_prompt_id)?;
                let pending = self
                    .state
                    .pending_resolution
                    .as_ref()
                    .ok_or(EngineError::Illegal("no resolution payment"))?;
                let payment = pending
                    .continuation
                    .mana_payment()
                    .ok_or(EngineError::Illegal("no resolution payment"))?;
                if pending.deciding_player != player
                    || command.decision != rv1::ResolutionChoiceDecision::PayMana as i32
                    || !command.chosen_object_ids.is_empty()
                    || !command.chosen_player_ids.is_empty()
                    || command.selected_branch_index != 0
                    || command.cast_spell.is_some()
                    || command.spell_cast_announcement.is_some()
                    || command.chosen_combat_defender.is_some()
                {
                    return Err(EngineError::Illegal("invalid resolution payment proposal"));
                }
                if payment.variable_mana_contribution
                    && command.payment.as_ref().is_some_and(|selection| {
                        !selection.convoke.is_empty() || !selection.waterbend.is_empty()
                    })
                {
                    return Err(EngineError::Illegal(
                        "Join Forces accepts mana contributions only",
                    ));
                }
                let mut prepared = self.prepare_resolution_payment_costs(
                    player,
                    payment,
                    &command.restricted_mana,
                    &command.flex_payments,
                )?;
                if payment.variable_mana_contribution {
                    let amount = selected_mana_total(
                        command
                            .payment
                            .as_ref()
                            .and_then(|selection| selection.mana.as_ref()),
                        &command.restricted_mana,
                    )?;
                    prepared.mana = ManaCost {
                        pips: vec![tricerules_card_model::mana::ManaSymbol::Generic(amount)],
                    };
                }
                (
                    prepared,
                    Some(self.payment_object_ref(pending.presentation.source_object_id)),
                    command.payment.clone().unwrap_or_default(),
                    false,
                    false,
                )
            } else {
                let command = request.execute_permanent_action.as_ref().unwrap();
                let (prepared, source) = self.prepare_permanent_action_payment(player, command)?;
                (
                    prepared,
                    Some(source),
                    command.payment.clone().unwrap_or_default(),
                    false,
                    false,
                )
            };
        if let Some(source) = source {
            if selection.source.as_ref().is_some_and(|old| *old != source) {
                return Err(EngineError::Illegal("payment source changed"));
            }
            selection.source = Some(source);
        } else if selection.source.is_some() {
            return Err(EngineError::Illegal("attack payment has no card source"));
        }
        selection.expected_state_revision = self.state.command_index;
        let permission = self.mana_spend_permission(player);
        let idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        let pool = &self.state.players[idx].mana_pool;
        let requested_mana = mana_counts(selection.mana.as_ref());
        let requested_restricted = std::mem::take(&mut prepared.restricted_mana);
        selection.mana = Some(mana_message([0; 6]));
        let initial = normalize(
            &prepared.mana,
            prepared.x_value,
            prepared.extra_mana,
            prepared.generic_reduction,
            &prepared.flex_payments,
        )?;
        response.total_cost = initial
            .iter()
            .map(Demand::label)
            .collect::<Vec<_>>()
            .join(" or ");
        let old_creatures = std::mem::take(&mut selection.convoke);
        let old_waterbend = std::mem::take(&mut selection.waterbend);
        let mut seen = HashSet::new();
        for c in old_creatures {
            let valid = allows_convoke
                && prepared.waterbend_limit.is_none()
                && self.convoke_candidate(player, &prepared, &c)
                && seen.insert(c.object.as_ref().map(|o| o.object_id));
            if valid {
                selection.convoke.push(c);
                if !residuals(pool, &prepared, &selection, permission)?.is_empty() {
                    continue;
                }
                selection.convoke.pop();
            }
            response.selection_changed = true;
        }
        for reference in old_waterbend {
            if prepared
                .waterbend_limit
                .is_some_and(|limit| selection.waterbend.len() < limit as usize)
                && self.waterbend_candidate(player, &prepared, &reference)
                && seen.insert(Some(reference.object_id))
            {
                selection.waterbend.push(reference);
                if !residuals(pool, &prepared, &selection, permission)?.is_empty() {
                    continue;
                }
                selection.waterbend.pop();
            }
            response.selection_changed = true;
        }
        // Retain creatures first, then only remove unavailable or excess staged mana. The exact
        // resource planner also bounds restricted groups shared by multiple contributions.
        let fits = |costs: &PreparedPaymentCosts, selection: &rv1::PaymentSelection| {
            residuals(pool, costs, selection, permission).is_ok_and(|demands| !demands.is_empty())
                && super::mana::plan_exact_mana_payment(
                    &self.state,
                    idx,
                    mana_counts(selection.mana.as_ref()),
                    &costs.restricted_mana,
                    &costs.eligible_restricted_mana,
                    0,
                    explicit_snow_assignment(pool, costs, selection, permission)
                        .unwrap_or_default(),
                )
                .is_ok()
        };
        let mut ordinary = [0; 6];
        for i in 0..6 {
            let retained = retain_amount(requested_mana[i], |amount| {
                ordinary[i] = amount;
                selection.mana = Some(mana_message(ordinary));
                fits(&prepared, &selection)
            });
            response.selection_changed |= retained != requested_mana[i];
        }
        for requested in requested_restricted {
            if !prepared
                .eligible_restricted_mana
                .contains(&requested.restriction_group_id)
            {
                response.selection_changed = true;
                continue;
            }
            prepared.restricted_mana.push(rv1::ManaSpendSelection {
                restriction_group_id: requested.restriction_group_id,
                ..Default::default()
            });
            for (i, amount) in [
                requested.w,
                requested.u,
                requested.b,
                requested.r,
                requested.g,
                requested.c,
            ]
            .into_iter()
            .enumerate()
            {
                let retained = retain_amount(amount, |amount| {
                    let entry = prepared.restricted_mana.last_mut().unwrap();
                    match i {
                        0 => entry.w = amount,
                        1 => entry.u = amount,
                        2 => entry.b = amount,
                        3 => entry.r = amount,
                        4 => entry.g = amount,
                        _ => entry.c = amount,
                    }
                    fits(&prepared, &selection)
                });
                response.selection_changed |= retained != amount;
            }
            let last = prepared.restricted_mana.last().unwrap();
            if [last.w, last.u, last.b, last.r, last.g, last.c]
                .iter()
                .all(|n| *n == 0)
            {
                prepared.restricted_mana.pop();
            }
        }
        let mut remaining = residuals(pool, &prepared, &selection, permission)?;
        let life = remaining
            .first()
            .ok_or(EngineError::Illegal("invalid payment selection"))?
            .life;
        let mana = super::mana::plan_exact_mana_payment(
            &self.state,
            idx,
            mana_counts(selection.mana.as_ref()),
            &prepared.restricted_mana,
            &prepared.eligible_restricted_mana,
            life,
            explicit_snow_assignment(pool, &prepared, &selection, permission)?,
        )?;
        if validate_all_resources {
            self.validate_aggregate_preview_resources(&prepared, mana)?;
        }
        response.complete = remaining.iter().any(Demand::complete);
        remaining.sort_by_key(|d| {
            (
                d.amounts.iter().map(|n| u64::from(*n)).sum::<u64>(),
                d.amounts,
            )
        });
        response.remaining_cost = remaining
            .iter()
            .map(Demand::label)
            .collect::<Vec<_>>()
            .join(" or ");
        let mut objects = self.state.players[idx].battlefield.clone();
        objects.sort_unstable();
        for oid in objects {
            if selection
                .convoke
                .iter()
                .any(|c| c.object.as_ref().is_some_and(|o| o.object_id == oid))
            {
                continue;
            }
            let reference = self.payment_object_ref(oid);
            if let Some(limit) = prepared.waterbend_limit {
                if selection.waterbend.len() < limit as usize
                    && !selection.waterbend.iter().any(|r| r.object_id == oid)
                    && self.waterbend_candidate(player, &prepared, &reference)
                {
                    selection.waterbend.push(reference);
                    let fits = !residuals(pool, &prepared, &selection, permission)?.is_empty();
                    selection.waterbend.pop();
                    if fits {
                        response.candidates.push(rv1::ObjectPaymentCandidate {
                            object: Some(reference),
                            options: vec![rv1::ObjectPaymentKind::Waterbend as i32],
                        });
                    }
                }
                continue;
            }
            if !allows_convoke {
                continue;
            }
            let mut options = Vec::new();
            for kind in 1..=6 {
                let contribution = rv1::ObjectPaymentContribution {
                    object: Some(reference),
                    kind,
                };
                if !self.convoke_candidate(player, &prepared, &contribution) {
                    continue;
                }
                selection.convoke.push(contribution);
                if !residuals(pool, &prepared, &selection, permission)?.is_empty() {
                    options.push(kind);
                }
                selection.convoke.pop();
            }
            if !options.is_empty() {
                response.candidates.push(rv1::ObjectPaymentCandidate {
                    object: Some(reference),
                    options,
                });
            }
        }
        response.restricted_mana = prepared.restricted_mana;
        response.selection = Some(selection);
        response.valid = true;
        if response.selection_changed {
            response.error =
                "Payment changed; stale or unavailable selections were removed.".into();
        }
        Ok(())
    }
}
