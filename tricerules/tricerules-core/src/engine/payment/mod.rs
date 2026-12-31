//! Shared planning and commit machinery for engine-authoritative cost payments.
//!
//! Callers remain responsible for action-specific timing, targeting, stack placement, logging,
//! trigger staging, priority, and legal-action publication. This module owns only the reusable
//! resource transaction.

pub(super) mod candidates;
pub(super) mod components;
pub(super) mod convoke;
pub(super) mod demand;
mod feasibility;
pub(super) mod search;
pub(super) use feasibility::PoolPaymentFeasibility;
#[cfg(test)]
mod hybrid_phyrexian_tests;
pub(super) mod mana;
pub(super) mod resolution_cost;
pub(super) mod transaction;
pub(super) mod waterbend;

#[cfg(test)]
pub(in crate::engine) use mana::commit_mana_payment;
pub(in crate::engine) use mana::plan_mana_payment;
#[cfg(test)]
pub(in crate::engine) use mana::plan_mana_payment_with_reduction;
pub(in crate::engine) use transaction::{
    card_result_entry, committed_card_result_entry, PaidCardCost, PreparedPaymentCosts,
};

use super::*;
use tricerules_card_model::ManaSpendingRestriction;

pub(in crate::engine) fn spell_cost_filter_matches(
    filter: &SpellCostFilter,
    characteristics: &super::characteristics::Characteristics,
) -> bool {
    if let Some(alternatives) = &filter.any_of {
        return alternatives
            .iter()
            .any(|alternative| spell_cost_filter_matches(alternative, characteristics));
    }
    filter
        .card_type
        .is_none_or(|card_type| characteristics.matches_card_type(card_type))
        && filter
            .is_color
            .is_none_or(|color| characteristics.colors.contains(&color))
        && filter
            .required_subtypes
            .iter()
            .all(|subtype| characteristics.has_type(subtype))
}

/// The total of a spell's increases for each target beyond the first; `None` on overflow.
pub(in crate::engine) fn extra_target_cost(
    modifiers: &[SpellCostModifier],
    targets: usize,
) -> Option<FixedMana> {
    let extra_targets = u32::try_from(targets.saturating_sub(1)).ok()?;
    modifiers
        .iter()
        .filter_map(|modifier| match modifier {
            SpellCostModifier::IncreasePerTargetBeyondFirst { cost } => cost.fixed_mana(),
            _ => None,
        })
        .try_fold(FixedMana::default(), |total, cost| {
            total.checked_add(cost.checked_mul(extra_targets)?)
        })
}

/// The mana symbols each target beyond the first adds, for the client's payment prompt.
pub(in crate::engine) fn extra_target_cost_label(modifiers: &[SpellCostModifier]) -> String {
    modifiers
        .iter()
        .filter_map(|modifier| match modifier {
            SpellCostModifier::IncreasePerTargetBeyondFirst { cost } => Some(cost.to_string()),
            _ => None,
        })
        .collect()
}

/// CR 118.7 / 702.193: automatic reductions used while determining an activated ability's
/// total mana cost. The six fixed slots are W, U, B, R, G, and C; generic reductions are
/// accumulated separately so they compose with existing conditional reductions.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::engine) struct ActivatedManaReduction {
    generic: u32,
    fixed: [u32; 6],
    source_cost_applied: bool,
    /// Generic reductions that can't reduce the mana in the cost to less than one mana
    /// (Forensic Gadgeteer, Training Grounds).
    floored: u32,
}

/// Apply `reduction` generic mana to a whole cost, leaving at least one mana in it. Applied before
/// every unfloored reduction, the order that costs the player least (CR 601.2f). Returns the part
/// of the reduction that falls on the mana paid for {X}, which has no pip amount to lower.
fn apply_floored_reduction(
    cost: &mut ManaCost,
    extra_generic: &mut u32,
    x_value: u32,
    flex_payments: &[rv1::FlexPipPayment],
    reduction: u32,
) -> u32 {
    let (mut generic, mut x_mana, mut other) = (*extra_generic, 0_u32, 0_u32);
    for (index, pip) in cost.pips.iter().enumerate() {
        match pip {
            ManaSymbol::Generic(amount) => generic = generic.saturating_add(*amount),
            ManaSymbol::X => x_mana = x_mana.saturating_add(x_value),
            // CR 601.2b: a Phyrexian symbol paid with life leaves no mana in the cost. Until that
            // choice is announced it cannot be counted on to keep the total above one.
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_, _) => {
                other = other.saturating_add(u32::from(
                    flex_payments
                        .iter()
                        .any(|payment| payment.pip_index as usize == index && !payment.pay_life),
                ));
            }
            _ => other = other.saturating_add(1),
        }
    }
    let total = generic.saturating_add(x_mana).saturating_add(other);
    let mut remaining = reduction
        .min(generic.saturating_add(x_mana))
        .min(total.saturating_sub(1));
    let mut take = |amount: &mut u32| {
        let applied = (*amount).min(remaining);
        *amount -= applied;
        remaining -= applied;
    };
    for pip in &mut cost.pips {
        if let ManaSymbol::Generic(amount) = pip {
            take(amount);
        }
    }
    take(extra_generic);
    remaining
}

fn fixed_mana_slot(symbol: &ManaSymbol) -> Option<usize> {
    match symbol {
        ManaSymbol::W => Some(0),
        ManaSymbol::U => Some(1),
        ManaSymbol::B => Some(2),
        ManaSymbol::R => Some(3),
        ManaSymbol::G => Some(4),
        ManaSymbol::C => Some(5),
        _ => None,
    }
}

/// The reduced indexed cost, the reduced `extra_generic`, and the generic reduction still to take
/// from the mana paid for {X}.
pub(in crate::engine) fn apply_activated_mana_reduction(
    cost: &ManaCost,
    mut extra_generic: u32,
    x_value: u32,
    flex_payments: &[rv1::FlexPipPayment],
    reduction: ActivatedManaReduction,
) -> Result<(ManaCost, u32, u32), EngineError> {
    let mut cost = cost.clone();
    let x_reduction = apply_floored_reduction(
        &mut cost,
        &mut extra_generic,
        x_value,
        flex_payments,
        reduction.floored,
    );
    if !reduction.source_cost_applied {
        let mut remaining = reduction.generic;
        for symbol in &mut cost.pips {
            if let ManaSymbol::Generic(amount) = symbol {
                let applied = (*amount).min(remaining);
                *amount -= applied;
                remaining -= applied;
            }
        }
        return Ok((cost, extra_generic.saturating_sub(remaining), x_reduction));
    }

    let mut fixed = [0u32; 6];
    let mut generic = extra_generic;
    for symbol in &cost.pips {
        if let Some(slot) = fixed_mana_slot(symbol) {
            fixed[slot] = fixed[slot]
                .checked_add(1)
                .ok_or(EngineError::Illegal("ability mana cost overflow"))?;
        } else if let ManaSymbol::Generic(amount) = symbol {
            generic = generic
                .checked_add(*amount)
                .ok_or(EngineError::Illegal("ability mana cost overflow"))?;
        } else {
            return Err(EngineError::Illegal(
                "source mana cost reduction does not support flexible or variable ability symbols",
            ));
        }
    }

    let mut overflow = 0u32;
    for (need, available) in fixed.iter_mut().zip(reduction.fixed) {
        let applied = (*need).min(available);
        *need -= applied;
        overflow = overflow
            .checked_add(available - applied)
            .ok_or(EngineError::Illegal("mana cost reduction overflow"))?;
    }
    generic = generic.saturating_sub(reduction.generic.saturating_add(overflow));

    let mut pips = Vec::new();
    if generic > 0 {
        pips.push(ManaSymbol::Generic(generic));
    }
    for (slot, amount) in fixed.into_iter().enumerate() {
        let symbol = match slot {
            0 => ManaSymbol::W,
            1 => ManaSymbol::U,
            2 => ManaSymbol::B,
            3 => ManaSymbol::R,
            4 => ManaSymbol::G,
            _ => ManaSymbol::C,
        };
        pips.extend(std::iter::repeat_n(symbol, amount as usize));
    }
    Ok((ManaCost { pips }, 0, x_reduction))
}

/// `cast_from` is the zone a spell is being cast from, `None` for an ability's source.
fn mana_filter_matches(
    filter: &ManaSpendFilter,
    characteristics: &Characteristics,
    cast_from: Option<Zone>,
) -> bool {
    (filter.cast_from.is_empty()
        || cast_from.is_some_and(|zone| {
            filter
                .cast_from
                .iter()
                .any(|origin| super::history::cast_origin_matches(*origin, zone))
        }))
        && filter
            .card_type
            .is_none_or(|card_type| characteristics.matches_card_type(card_type))
        && filter
            .subtype
            .as_ref()
            .is_none_or(|subtype| characteristics.has_type(subtype))
}

#[derive(Clone, Copy)]
enum ManaSpendPurpose<'a> {
    CastSpell(&'a Characteristics, Zone),
    ActivateAbility(&'a Characteristics),
    SpecialAction(SpecialActionManaPurpose),
    ResolutionPayment,
    AttackCost,
}

fn restriction_allows_purpose(
    restriction: &ManaSpendingRestriction,
    purpose: ManaSpendPurpose<'_>,
) -> bool {
    if restriction.unrestricted {
        return true;
    }
    match purpose {
        ManaSpendPurpose::CastSpell(characteristics, zone) => restriction
            .cast_spell
            .iter()
            .any(|filter| mana_filter_matches(filter, characteristics, Some(zone))),
        ManaSpendPurpose::ActivateAbility(characteristics) => {
            restriction.all_nonspell_costs
                || restriction.activate_any_ability
                || restriction
                    .activate_ability
                    .iter()
                    .any(|filter| mana_filter_matches(filter, characteristics, None))
        }
        ManaSpendPurpose::SpecialAction(action) => {
            restriction.all_nonspell_costs || restriction.special_actions.contains(&action)
        }
        ManaSpendPurpose::ResolutionPayment | ManaSpendPurpose::AttackCost => {
            restriction.all_nonspell_costs
        }
    }
}

impl GameEngine {
    pub(in crate::engine) fn mana_spending_keywords_for_spell(
        &self,
        characteristics: &Characteristics,
        cast_from: Zone,
        spent: &[rv1::ManaSpendSelection],
    ) -> Vec<Keyword> {
        let mut keywords = Vec::new();
        for selection in spent {
            if [
                selection.w,
                selection.u,
                selection.b,
                selection.r,
                selection.g,
                selection.c,
            ]
            .into_iter()
            .all(|count| count == 0)
            {
                continue;
            }
            let Some(group) = self
                .state
                .mana_restriction_groups
                .get(selection.restriction_group_id)
            else {
                continue;
            };
            for effect in &group.restriction.spending_effects {
                if let tricerules_card_model::ManaSpendingEffect::GrantKeywordsToSpellUntilEndOfTurn {
                    filter,
                    keywords: granted,
                } = effect
                {
                    if mana_filter_matches(filter, characteristics, Some(cast_from)) {
                        for keyword in granted {
                            if !keywords.contains(keyword) {
                                keywords.push(*keyword);
                            }
                        }
                    }
                }
            }
        }
        keywords
    }
}

/// Pays `cost` after first proving the whole mana component is affordable.
#[cfg(test)]
pub(super) fn pay_mana(
    state: &mut GameState,
    player_idx: usize,
    cost: &ManaCost,
    x_value: u32,
    extra_generic: u32,
    flex_payments: &[rv1::FlexPipPayment],
) -> Result<u32, EngineError> {
    let plan = plan_mana_payment(
        state,
        player_idx,
        cost,
        x_value,
        extra_generic,
        flex_payments,
    )?;
    let life_cost = plan.life_cost;
    commit_mana_payment(state, player_idx, plan);
    Ok(life_cost)
}

impl GameEngine {
    fn eligible_restricted_mana_for_purpose(
        &self,
        player_idx: usize,
        purpose: ManaSpendPurpose<'_>,
    ) -> Vec<u32> {
        // `restricted_by_group` is keyed in ascending group order, so the ids are sorted.
        self.state.players[player_idx]
            .mana_pool
            .restricted_by_group()
            .into_keys()
            .filter(|group_id| {
                self.state
                    .mana_restriction_groups
                    .get(*group_id)
                    .is_some_and(|group| restriction_allows_purpose(&group.restriction, purpose))
            })
            .collect()
    }

    pub(in crate::engine) fn activated_mana_reduction(
        &self,
        controller: PlayerId,
        source_id: ObjectId,
        ability: &ActivatedAbilityDef,
    ) -> Result<ActivatedManaReduction, EngineError> {
        let context = ConditionContext {
            controller,
            source_object_id: source_id,
            source_zone_change: self
                .state
                .zone_change_generation
                .get(&source_id)
                .copied()
                .unwrap_or(0),
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let mut reduction = ActivatedManaReduction::default();
        for modifier in &ability.cost_modifiers {
            match modifier {
                ActivatedCostModifier::GenericReduction { amount } => {
                    reduction.generic = reduction.generic.saturating_add(
                        self.resolve_amount(amount, AmountContext::from_condition(context)),
                    );
                }
                ActivatedCostModifier::ConditionalGenericReduction { amount, condition }
                    if self.condition_holds(condition, context) =>
                {
                    reduction.generic = reduction.generic.saturating_add(*amount);
                }
                ActivatedCostModifier::ConditionalSourceManaCostReduction { condition }
                    if self.condition_holds(condition, context) =>
                {
                    reduction.source_cost_applied = true;
                    let face = self
                        .effective_face(source_id)
                        .ok_or(EngineError::Illegal("activation source face missing"))?;
                    for symbol in &face.mana_cost.pips {
                        if let Some(slot) = fixed_mana_slot(symbol) {
                            reduction.fixed[slot] = reduction.fixed[slot]
                                .checked_add(1)
                                .ok_or(EngineError::Illegal("mana cost reduction overflow"))?;
                        } else if let ManaSymbol::Generic(amount) = symbol {
                            reduction.generic = reduction.generic.saturating_add(*amount);
                        } else {
                            return Err(EngineError::Illegal(
                                "source mana cost reduction does not support flexible or variable source symbols",
                            ));
                        }
                    }
                }
                ActivatedCostModifier::ConditionalGenericReduction { .. }
                | ActivatedCostModifier::ConditionalSourceManaCostReduction { .. } => {}
            }
        }
        reduction.floored = self.activated_ability_generic_reduction(source_id);
        Ok(reduction)
    }

    /// CR 118.7 / 602.2b: static reductions for the activated abilities of matching permanents.
    /// They read the permanent and its controller, never who activates the ability.
    fn activated_ability_generic_reduction(&self, source_id: ObjectId) -> u32 {
        if self
            .state
            .objects
            .get(&source_id)
            .is_none_or(|object| object.zone != Zone::Battlefield)
        {
            return 0;
        }
        self.state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .fold(0_u32, |total, static_source| {
                let Some(controller) = self.controller_of(static_source) else {
                    return total;
                };
                self.applying_layer_free_static_definitions(static_source)
                    .into_iter()
                    .fold(total, |total, ability| match ability {
                        StaticAbilityDef::ActivatedAbilityGenericReduction { filter, amount }
                            if self.battlefield_permanent_matches_now(
                                &filter,
                                source_id,
                                self.static_source_condition_context(static_source, controller),
                            ) =>
                        {
                            total.saturating_add(amount)
                        }
                        _ => total,
                    })
            })
    }

    /// The mana cost offered before {X}, targets and Phyrexian payments are announced, and the
    /// part of a floored reduction those announcements can still use.
    pub(in crate::engine) fn effective_ability_mana_cost(
        &self,
        controller: PlayerId,
        source_id: ObjectId,
        ability: &ActivatedAbilityDef,
    ) -> (String, u32) {
        let reduction = self
            .activated_mana_reduction(controller, source_id, ability)
            .unwrap_or_default();
        let mut reduced = ManaCost::default();
        for cost in &ability.costs {
            if let AbilityCost::Mana(cost) | AbilityCost::Waterbend(cost) = cost {
                reduced.pips.extend(cost.pips.iter().cloned());
            }
        }
        let mana = |cost: &ManaCost| {
            cost.pips.iter().fold(0_u32, |total, pip| match pip {
                ManaSymbol::Generic(amount) => total.saturating_add(*amount),
                _ => total,
            })
        };
        let floored_only = ActivatedManaReduction {
            floored: reduction.floored,
            ..Default::default()
        };
        let applied = apply_activated_mana_reduction(&reduced, 0, 0, &[], floored_only)
            .map_or(0, |(cost, _, _)| mana(&reduced).saturating_sub(mana(&cost)));
        let unused = reduction.floored.saturating_sub(applied);
        let label = apply_activated_mana_reduction(&reduced, 0, 0, &[], reduction)
            .map(|(mut cost, _, _)| {
                // The submitted branch indexes the retained active pip vector. Preserve
                // zero placeholders for hybrid Phyrexian instead of renumbering its pip.
                if !cost
                    .pips
                    .iter()
                    .any(|pip| matches!(pip, ManaSymbol::HybridPhyrexian(_, _)))
                {
                    cost.pips
                        .retain(|symbol| !matches!(symbol, ManaSymbol::Generic(0)));
                }
                cost.to_string()
            })
            .unwrap_or_else(|_| reduced.to_string());
        (label, unused)
    }

    /// CR 118.7: a special action's cost after the active reductions its player controls. Every
    /// option builder applies this once, so the offered, paid and logged costs are the same.
    pub(super) fn reduced_special_action_cost(
        &self,
        player: PlayerId,
        action: SpecialActionManaPurpose,
        cost: &ManaCost,
    ) -> ManaCost {
        let reduction = self
            .state
            .players
            .iter()
            .flat_map(|candidate| candidate.battlefield.iter().copied())
            .filter(|source_id| self.controller_of(*source_id) == Some(player))
            .flat_map(|source_id| self.applying_layer_free_static_definitions(source_id))
            .fold(0u32, |total, ability| match ability {
                StaticAbilityDef::SpecialActionGenericReduction {
                    action: reduced,
                    amount,
                } if reduced == action => total.saturating_add(amount),
                _ => total,
            });
        Self::cost_less_generic(cost, reduction)
    }

    /// `cost` with up to `remaining` of its generic mana removed (CR 118.7a).
    pub(super) fn cost_less_generic(cost: &ManaCost, mut remaining: u32) -> ManaCost {
        let mut cost = cost.clone();
        if remaining == 0 {
            return cost;
        }
        cost.pips.retain_mut(|symbol| {
            let ManaSymbol::Generic(amount) = symbol else {
                return true;
            };
            let applied = (*amount).min(remaining);
            *amount -= applied;
            remaining -= applied;
            *amount > 0
        });
        cost
    }

    pub(super) fn prepare_permanent_action_payment(
        &self,
        player: PlayerId,
        command: &rv1::ExecutePermanentAction,
    ) -> Result<(PreparedPaymentCosts, rv1::CostObjectRef), EngineError> {
        if self.state.priority_player_id() != player {
            return Err(EngineError::Illegal("you do not have priority"));
        }
        let generation = self
            .state
            .zone_change_generation
            .get(&command.object_id)
            .copied()
            .unwrap_or(0);
        if generation != command.expected_zone_change_generation {
            return Err(EngineError::Illegal("stale permanent action"));
        }
        let kind = rv1::PermanentActionKind::try_from(command.kind).ok();
        let object = self
            .state
            .objects
            .get(&command.object_id)
            .ok_or(EngineError::Illegal("no such permanent"))?;
        // Plot's source is a card in the actor's hand or library; every other special action names a
        // permanent the actor controls.
        if kind != Some(rv1::PermanentActionKind::Plot)
            && (object.zone != Zone::Battlefield || object.controller != player)
        {
            return Err(EngineError::Illegal("you do not control that permanent"));
        }
        if command.x_value != 0 && kind != Some(rv1::PermanentActionKind::TurnFaceUp) {
            return Err(EngineError::Illegal("this action has no X to choose"));
        }
        let (cost, purpose) = match kind {
            Some(rv1::PermanentActionKind::TurnFaceUp) => {
                if !object.face_down {
                    return Err(EngineError::Illegal("permanent cannot be turned face up"));
                }
                if self.permanent_change_prohibited(
                    command.object_id,
                    ProhibitedPermanentChange::TurnFaceUp,
                ) {
                    return Err(EngineError::Illegal(
                        "turning this permanent face up is prohibited",
                    ));
                }
                let cost = self
                    .face_up_option(
                        command.object_id,
                        command.face_up_procedure,
                        command.x_value,
                    )?
                    .cost;
                (cost, SpecialActionManaPurpose::TurnFaceUp)
            }
            Some(rv1::PermanentActionKind::UnlockRoomDoor) => {
                if self.state.active_player_id() != player
                    || !matches!(self.state.turn_step, TurnStep::Main1 | TurnStep::Main2)
                    || !self.state.stack.is_empty()
                {
                    return Err(EngineError::Illegal(
                        "a Room door may be unlocked only during your main phase with an empty stack",
                    ));
                }
                let face_index = command
                    .face_index
                    .map(|index| index as usize)
                    .ok_or(EngineError::Illegal("Room door action has no face index"))?;
                let room = self
                    .state
                    .room_states
                    .get(&command.object_id)
                    .ok_or(EngineError::Illegal("permanent is not a Room"))?;
                if room.unlocked.get(face_index).copied() != Some(false) {
                    return Err(EngineError::Illegal("that Room door is already unlocked"));
                }
                let cost = self
                    .room_faces(command.object_id)
                    .and_then(|faces| faces.get(face_index))
                    .map(|door| {
                        self.reduced_special_action_cost(
                            player,
                            SpecialActionManaPurpose::UnlockRoomDoor,
                            &door.mana_cost,
                        )
                    })
                    .ok_or(EngineError::Illegal("invalid Room door face"))?;
                (cost, SpecialActionManaPurpose::UnlockRoomDoor)
            }
            Some(rv1::PermanentActionKind::Plot) => {
                if !self.plot_timing_available(player) {
                    return Err(EngineError::Illegal(
                        "a card may be plotted only during your main phase with an empty stack",
                    ));
                }
                let option = self.plot_option(player, command)?;
                (option.cost, SpecialActionManaPurpose::Plot)
            }
            _ => return Err(EngineError::Illegal("unknown permanent action")),
        };
        let prepared = self.prepare_special_action_payment_costs(
            player,
            &cost,
            &command.flex_payments,
            &command.restricted_mana,
            purpose,
        )?;
        Ok((prepared, self.payment_object_ref(command.object_id)))
    }

    pub(in crate::engine) fn targeting_cost_increase(
        &self,
        actor: PlayerId,
        action: TargetingCostAction,
        targets: &[rv1::TargetRef],
    ) -> u32 {
        // Every increase is conditioned on a protected target; with none, nothing applies.
        if targets.is_empty() {
            return 0;
        }
        let mut sources = self
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .collect::<Vec<_>>();
        sources.sort_unstable();

        sources.into_iter().fold(0u32, |total, source_id| {
            if !self.printed_static_source_available(source_id) {
                return total;
            }
            let Some(source_controller) = self.controller_of(source_id) else {
                return total;
            };
            let actor_matches = |set: RelativePlayerSet| match set {
                RelativePlayerSet::Controller => actor == source_controller,
                RelativePlayerSet::Opponents => self.state.are_opponents(actor, source_controller),
                RelativePlayerSet::All => true,
                RelativePlayerSet::TargetedPlayer { .. } => false,
            };
            self.active_static_ability_definitions(source_id)
                .iter()
                .filter_map(|ability| {
                    let StaticAbilityDef::TargetingCostIncrease {
                        protected,
                        actors,
                        actions,
                        amount,
                    } = ability
                    else {
                        return None;
                    };
                    let action_matches =
                        matches!(actions, TargetingCostAction::SpellsAndActivatedAbilities)
                            || actions == &action;
                    if !action_matches || !actor_matches(*actors) {
                        return None;
                    }
                    targets
                        .iter()
                        .any(|target| {
                            self.target_is_protected(
                                source_id,
                                source_controller,
                                protected,
                                target,
                            )
                        })
                        .then_some(*amount)
                })
                .fold(total, u32::saturating_add)
        })
    }

    fn target_is_protected(
        &self,
        source_id: ObjectId,
        source_controller: PlayerId,
        protected: &TargetingCostProtected,
        target: &rv1::TargetRef,
    ) -> bool {
        let kind =
            rv1::TargetRefKind::try_from(target.kind).unwrap_or(rv1::TargetRefKind::Unspecified);
        let is_object = match kind {
            rv1::TargetRefKind::Player => false,
            rv1::TargetRefKind::Permanent
            | rv1::TargetRefKind::Stack
            | rv1::TargetRefKind::Graveyard
            | rv1::TargetRefKind::Exile => true,
            rv1::TargetRefKind::Unspecified => self.state.objects.contains_key(&target.object_id),
        };
        match protected {
            TargetingCostProtected::Source => is_object && target.object_id == source_id,
            TargetingCostProtected::Creatures(filter) => {
                if !is_object {
                    return false;
                }
                let Some(object) = self.state.objects.get(&target.object_id) else {
                    return false;
                };
                if object.zone != Zone::Battlefield {
                    return false;
                }
                let Some(characteristics) = self.characteristics(target.object_id) else {
                    return false;
                };
                super::characteristics::creature_matches_scope(
                    &self.state,
                    self.registry,
                    filter,
                    source_controller,
                    filter.exclude_self.then_some(source_id),
                    target.object_id,
                    &characteristics,
                )
            }
            TargetingCostProtected::Players(set) => {
                if is_object {
                    return false;
                }
                let target_player = target.object_id as PlayerId;
                self.state.player_idx(target_player).is_some()
                    && match set {
                        RelativePlayerSet::Controller => target_player == source_controller,
                        RelativePlayerSet::Opponents => {
                            self.state.are_opponents(target_player, source_controller)
                        }
                        RelativePlayerSet::All => true,
                        RelativePlayerSet::TargetedPlayer { .. } => false,
                    }
            }
        }
    }

    pub(super) fn targeting_cost_applications(
        &self,
        actor: PlayerId,
        action: TargetingCostAction,
        groups: &[rv1::LegalTargetGroup],
    ) -> Vec<rv1::TargetingCostApplication> {
        let mut candidates = Vec::new();
        for group in groups {
            candidates.extend(group.valid_permanent_ids.iter().map(|&object_id| {
                rv1::TargetCandidateRef {
                    kind: rv1::TargetRefKind::Permanent as i32,
                    object_id,
                }
            }));
            candidates.extend(group.valid_stack_ids.iter().map(|&object_id| {
                rv1::TargetCandidateRef {
                    kind: rv1::TargetRefKind::Stack as i32,
                    object_id,
                }
            }));
            candidates.extend(group.valid_graveyard_ids.iter().map(|&object_id| {
                rv1::TargetCandidateRef {
                    kind: rv1::TargetRefKind::Graveyard as i32,
                    object_id,
                }
            }));
            candidates.extend(group.valid_exile_ids.iter().map(|&object_id| {
                rv1::TargetCandidateRef {
                    kind: rv1::TargetRefKind::Exile as i32,
                    object_id,
                }
            }));
            for player in &self.state.players {
                if group.valid_player_ids.contains(&(player.id as u32)) {
                    candidates.push(rv1::TargetCandidateRef {
                        kind: rv1::TargetRefKind::Player as i32,
                        object_id: player.id as ObjectId,
                    });
                }
            }
        }
        candidates.sort_by_key(|candidate| (candidate.kind, candidate.object_id));
        candidates.dedup_by_key(|candidate| (candidate.kind, candidate.object_id));

        let mut sources = self
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .collect::<Vec<_>>();
        sources.sort_unstable();
        let mut applications = Vec::new();
        for source_id in sources {
            if !self.printed_static_source_available(source_id) {
                continue;
            }
            let Some(source_controller) = self.controller_of(source_id) else {
                continue;
            };
            for (ability_index, ability) in self
                .active_static_abilities(source_id)
                .into_iter()
                .enumerate()
            {
                let StaticAbilityDef::TargetingCostIncrease {
                    protected,
                    actors,
                    actions,
                    amount,
                } = &ability.definition
                else {
                    continue;
                };
                let actor_matches = match actors {
                    RelativePlayerSet::Controller => actor == source_controller,
                    RelativePlayerSet::Opponents => {
                        self.state.are_opponents(actor, source_controller)
                    }
                    RelativePlayerSet::All => true,
                    RelativePlayerSet::TargetedPlayer { .. } => false,
                };
                let action_matches =
                    matches!(actions, TargetingCostAction::SpellsAndActivatedAbilities)
                        || *actions == action;
                if !actor_matches || !action_matches {
                    continue;
                }
                let affected_targets = candidates
                    .iter()
                    .filter(|candidate| {
                        self.target_is_protected(
                            source_id,
                            source_controller,
                            protected,
                            &rv1::TargetRef {
                                object_id: candidate.object_id,
                                kind: candidate.kind,
                                ..Default::default()
                            },
                        )
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                if !affected_targets.is_empty() {
                    applications.push(rv1::TargetingCostApplication {
                        application_id: (u64::from(source_id) << 32) | ability_index as u64,
                        generic_mana: *amount,
                        affected_targets,
                    });
                }
            }
        }
        applications
    }

    pub(super) fn targeted_cost_reduction_applications(
        &self,
        actor: PlayerId,
        source: &super::targeting::TargetSourceIdentity,
        modifiers: &[SpellCostModifier],
        groups: &[rv1::LegalTargetGroup],
    ) -> Vec<rv1::TargetedCostReductionApplication> {
        let mut candidates = groups
            .iter()
            .flat_map(|group| {
                group
                    .valid_permanent_ids
                    .iter()
                    .map(|oid| (rv1::TargetRefKind::Permanent as i32, *oid))
                    .chain(
                        group
                            .valid_graveyard_ids
                            .iter()
                            .map(|oid| (rv1::TargetRefKind::Graveyard as i32, *oid)),
                    )
            })
            .collect::<Vec<_>>();
        candidates.sort_unstable();
        candidates.dedup();

        modifiers
            .iter()
            .enumerate()
            .filter_map(|(modifier_index, modifier)| {
                let SpellCostModifier::TargetMatchGenericReduction { amount, filter } = modifier
                else {
                    return None;
                };
                let qualifying_targets = candidates
                    .iter()
                    .copied()
                    .filter(|(kind, candidate)| {
                        super::targeting::cost_target_matches(
                            self, filter, *kind, *candidate, actor, source,
                        )
                    })
                    .map(|(kind, object_id)| rv1::TargetCandidateRef { kind, object_id })
                    .collect::<Vec<_>>();
                (!qualifying_targets.is_empty()).then_some(rv1::TargetedCostReductionApplication {
                    application_id: (u64::from(source.object_id()) << 32) | modifier_index as u64,
                    generic_mana: *amount,
                    qualifying_targets,
                })
            })
            .collect()
    }

    /// Room unlocking and turning a manifested permanent face up are distinct from spells and
    /// activated abilities. Use this same engine-owned quote for publication and final payment.
    pub(super) fn eligible_restricted_mana_for_special_action(
        &self,
        player_idx: usize,
        purpose: SpecialActionManaPurpose,
    ) -> Vec<u32> {
        self.eligible_restricted_mana_for_purpose(
            player_idx,
            ManaSpendPurpose::SpecialAction(purpose),
        )
    }

    /// The zone the proposed or announced spell `spell` is being cast from (CR 601.2a).
    fn spell_cast_zone(&self, spell: ObjectId) -> Zone {
        self.state
            .pending_spell_cast
            .as_ref()
            .filter(|pending| pending.reserved_object_id == spell)
            .map(|pending| pending.original_zone)
            .unwrap_or_else(|| self.state.objects[&spell].zone)
    }

    pub(super) fn eligible_restricted_mana_for_spell(
        &self,
        player_idx: usize,
        spell: ObjectId,
        face: &CardFace,
    ) -> Vec<u32> {
        let characteristics = super::characteristics::spell_cast_characteristics(
            &self.state,
            self.registry,
            spell,
            self.state.players[player_idx].id,
            face,
        );
        self.eligible_restricted_mana_for_purpose(
            player_idx,
            ManaSpendPurpose::CastSpell(&characteristics, self.spell_cast_zone(spell)),
        )
    }

    pub(super) fn eligible_restricted_mana_for_ability(
        &self,
        player_idx: usize,
        source_oid: ObjectId,
    ) -> Vec<u32> {
        let Some(characteristics) = self.characteristics(source_oid) else {
            return Vec::new();
        };
        self.eligible_restricted_mana_for_purpose(
            player_idx,
            ManaSpendPurpose::ActivateAbility(&characteristics),
        )
    }

    pub(super) fn eligible_restricted_mana_for_ability_characteristics(
        &self,
        player_idx: usize,
        characteristics: &Characteristics,
    ) -> Vec<u32> {
        self.eligible_restricted_mana_for_purpose(
            player_idx,
            ManaSpendPurpose::ActivateAbility(characteristics),
        )
    }

    pub(super) fn eligible_restricted_mana_for_resolution_payment(
        &self,
        player_idx: usize,
    ) -> Vec<u32> {
        self.eligible_restricted_mana_for_purpose(player_idx, ManaSpendPurpose::ResolutionPayment)
    }

    pub(super) fn eligible_restricted_mana_for_attack_cost(&self, player_idx: usize) -> Vec<u32> {
        self.eligible_restricted_mana_for_purpose(player_idx, ManaSpendPurpose::AttackCost)
    }

    /// Reduction one cast-cost option gives its own spell once announced (CR 601.2f).
    pub(super) fn cast_cost_option_generic_reduction(
        modifiers: &[SpellCostModifier],
        group_id: &tricerules_card_model::ChoiceId,
        option_id: &tricerules_card_model::ChoiceId,
    ) -> u32 {
        modifiers
            .iter()
            .filter_map(|modifier| match modifier {
                SpellCostModifier::CastCostGenericReduction { amount, option }
                    if option.group_id == *group_id && option.option_id == *option_id =>
                {
                    Some(*amount)
                }
                _ => None,
            })
            .fold(0, u32::saturating_add)
    }

    /// Reduction each object that pays this option gives its own spell.
    pub(super) fn cast_cost_option_object_reduction(
        modifiers: &[SpellCostModifier],
        group_id: &tricerules_card_model::ChoiceId,
        option_id: &tricerules_card_model::ChoiceId,
    ) -> u32 {
        modifiers
            .iter()
            .filter_map(|modifier| match modifier {
                SpellCostModifier::CastCostObjectGenericReduction {
                    amount_per_object,
                    option,
                } if option.group_id == *group_id && option.option_id == *option_id => {
                    Some(*amount_per_object)
                }
                _ => None,
            })
            .fold(0, u32::saturating_add)
    }

    /// CR 601.2f: what the spell's own text and static abilities take off its cost before any
    /// target or cast-cost option is announced.
    pub(super) fn spell_cost_reduction(
        &self,
        player: PlayerId,
        source_oid: ObjectId,
        face: &CardFace,
        modifiers: &[SpellCostModifier],
    ) -> FixedMana {
        let context = ConditionContext {
            controller: player,
            source_object_id: source_oid,
            source_zone_change: self
                .state
                .zone_change_generation
                .get(&source_oid)
                .copied()
                .unwrap_or(0),
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let intrinsic = modifiers
            .iter()
            .fold(0u32, |total, modifier| match modifier {
                SpellCostModifier::GenericReduction { amount } => total.saturating_add(
                    self.resolve_amount(amount, AmountContext::from_condition(context)),
                ),
                SpellCostModifier::ConditionalGenericReduction { amount, condition }
                    if self.condition_holds(condition, context) =>
                {
                    total.saturating_add(*amount)
                }
                SpellCostModifier::ConditionalGenericReduction { .. } => total,
                SpellCostModifier::BattlefieldCountGenericReduction {
                    amount_per_match,
                    filter,
                    aggregate,
                } => total.saturating_add(
                    self.battlefield_aggregate_value(filter, *aggregate, context)
                        .saturating_mul(*amount_per_match),
                ),
                // Added separately from the announced targets and cast-cost options.
                SpellCostModifier::TargetMatchGenericReduction { .. }
                | SpellCostModifier::CastCostGenericReduction { .. }
                | SpellCostModifier::CastCostObjectGenericReduction { .. }
                | SpellCostModifier::IncreasePerTargetBeyondFirst { .. } => total,
            });

        let mut sources = self
            .state
            .players
            .iter()
            .flat_map(|candidate| candidate.battlefield.iter().copied())
            .collect::<Vec<_>>();
        sources.sort_unstable();
        let spell_characteristics = super::characteristics::spell_cast_characteristics(
            &self.state,
            self.registry,
            source_oid,
            player,
            face,
        );
        // Costs are locked in before the spell is moved to the stack, so its current zone is the
        // zone it is cast from (CR 601.2a, 601.2f).
        let cast_zone = self
            .state
            .objects
            .get(&source_oid)
            .map_or(Zone::Hand, |object| object.zone);
        debug_assert_ne!(cast_zone, Zone::Stack);
        sources
            .into_iter()
            .fold(FixedMana::generic(intrinsic), |total, source_id| {
                let Some(source_controller) = self.controller_of(source_id) else {
                    return total;
                };
                self.applying_layer_free_static_definitions(source_id)
                    .into_iter()
                    .fold(total, |total, ability| {
                        let (casters, spell_filter, cast_from) = match &ability {
                            StaticAbilityDef::SpellGenericReduction {
                                casters,
                                spell_filter,
                                cast_from,
                                ..
                            } => (casters, spell_filter, cast_from.as_slice()),
                            StaticAbilityDef::SpellManaReduction {
                                casters,
                                spell_filter,
                                ..
                            } => (casters, spell_filter, [].as_slice()),
                            _ => return total,
                        };
                        let caster_matches = match casters {
                            RelativePlayerSet::Controller => player == source_controller,
                            RelativePlayerSet::Opponents => {
                                self.state.are_opponents(player, source_controller)
                            }
                            RelativePlayerSet::All => true,
                            RelativePlayerSet::TargetedPlayer { .. } => false,
                        };
                        if !caster_matches
                            || !(cast_from.is_empty()
                                || cast_from.iter().any(|origin| {
                                    super::history::cast_origin_matches(*origin, cast_zone)
                                }))
                            || spell_filter.as_ref().is_some_and(|filter| {
                                !spell_cost_filter_matches(filter, &spell_characteristics)
                            })
                        {
                            return total;
                        }
                        let reduction = match &ability {
                            StaticAbilityDef::SpellGenericReduction { amount, .. } => {
                                let context = self
                                    .static_source_condition_context(source_id, source_controller);
                                FixedMana::generic(
                                    self.resolve_amount(
                                        amount,
                                        AmountContext::from_condition(context),
                                    ),
                                )
                            }
                            StaticAbilityDef::SpellManaReduction { mana, .. } => {
                                mana.fixed_mana().unwrap_or_default()
                            }
                            _ => unreachable!("only cost reductions get here"),
                        };
                        total.saturating_add(reduction)
                    })
            })
    }

    pub(super) fn spell_target_generic_reduction(
        &self,
        player: PlayerId,
        source: &super::targeting::TargetSourceIdentity,
        targets: &[rv1::TargetRef],
        modifiers: &[SpellCostModifier],
    ) -> u32 {
        modifiers.iter().fold(0u32, |total, modifier| {
            let SpellCostModifier::TargetMatchGenericReduction { amount, filter } = modifier else {
                return total;
            };
            if targets.iter().any(|target| {
                super::targeting::cost_target_matches(
                    self,
                    filter,
                    target.kind,
                    target.object_id,
                    player,
                    source,
                )
            }) {
                total.saturating_add(*amount)
            } else {
                total
            }
        })
    }

    pub(super) fn can_pay_generic_mana(&self, player: PlayerId, amount: u32) -> bool {
        self.state.player_idx(player).is_some_and(|player_idx| {
            plan_mana_payment(
                &self.state,
                player_idx,
                &ManaCost::default(),
                0,
                amount,
                &[],
            )
            .is_ok()
        })
    }

    #[cfg(test)]
    pub(super) fn pay_generic_mana(
        &mut self,
        player: PlayerId,
        amount: u32,
    ) -> Result<(), EngineError> {
        let player_idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        let plan = plan_mana_payment(
            &self.state,
            player_idx,
            &ManaCost::default(),
            0,
            amount,
            &[],
        )?;
        commit_mana_payment(&mut self.state, player_idx, plan);
        Ok(())
    }

    pub(super) fn can_pay_resolution_mana(&self, player: PlayerId, cost: &ManaCost) -> bool {
        let Some(idx) = self.state.player_idx(player) else {
            return false;
        };
        let payer = &self.state.players[idx];
        let available = payer.mana_pool.unrestricted().as_array();
        // CR 107.4h: only unrestricted snow mana can pay a resolution's `{S}` here.
        let snow = mana::snow_caps(&payer.mana_pool, available, &[]);
        let permission = self.mana_spend_permission(player);
        demand::unannounced_demands(cost).is_ok_and(|demands| {
            demands.iter().any(|demand| {
                if (demand.life > 0 && i64::from(demand.life) > i64::from(payer.life))
                    || (0..6).any(|slot| {
                        !permission.covers(slot) && demand.amounts[slot] > available[slot]
                    })
                {
                    return false;
                }
                let assigned =
                    demand::snow_assignment(&demand.amounts, available, snow, permission);
                if assigned.iter().sum::<u32>() < demand.amounts[demand::SNOW] {
                    return false;
                }
                demand.amounts.iter().map(|n| u64::from(*n)).sum::<u64>()
                    <= available.iter().map(|n| u64::from(*n)).sum::<u64>()
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_cost_reduction_applies_after_increases_and_composes_with_generic_reductions() {
        // Ability {3}{W}{U}{C} plus a two-mana tax, reduced by source {2}{W}{R} and one
        // additional generic reduction: W matches W, R overflows to generic, and U/C remain.
        let reduction = ActivatedManaReduction {
            generic: 3,
            fixed: [1, 0, 0, 1, 0, 0],
            source_cost_applied: true,
            floored: 0,
        };
        let (cost, increase, x_reduction) = apply_activated_mana_reduction(
            &ManaCost::parse("{3}{W}{U}{C}").unwrap(),
            2,
            0,
            &[],
            reduction,
        )
        .unwrap();
        assert_eq!(cost.to_string(), "{1}{U}{C}");
        assert_eq!((increase, x_reduction), (0, 0));
    }

    #[test]
    fn floored_reductions_leave_one_mana_and_reach_increases_and_x() {
        let life = [rv1::FlexPipPayment {
            pip_index: 1,
            pay_life: true,
            ..Default::default()
        }];
        // (cost, increase, X, Phyrexian choices, floored, unfloored) -> (cost, increase, off X)
        for (cost, increase, x, flex, floored, generic, expected) in [
            ("{2}", 0, 0, &[][..], 1, 0, ("{1}", 0, 0)),
            ("{1}", 0, 0, &[][..], 1, 0, ("{1}", 0, 0)),
            ("{0}", 0, 0, &[][..], 1, 0, ("{0}", 0, 0)),
            ("{3}", 0, 0, &[][..], 5, 0, ("{1}", 0, 0)),
            ("{1}{U}", 0, 0, &[][..], 2, 0, ("{0}{U}", 0, 0)),
            ("{U}", 0, 0, &[][..], 1, 0, ("{U}", 0, 0)),
            ("{1}", 1, 0, &[][..], 1, 0, ("{0}", 1, 0)),
            ("{X}", 0, 3, &[][..], 1, 0, ("{X}", 0, 1)),
            ("{X}", 0, 1, &[][..], 1, 0, ("{X}", 0, 0)),
            ("{X}{1}", 0, 3, &[][..], 2, 0, ("{X}{0}", 0, 1)),
            // The floored reduction applies first, so another reduction can still reach zero.
            ("{2}", 0, 0, &[][..], 1, 1, ("{0}", 0, 0)),
            // {1}{U/P} paid with life leaves only {1}.
            ("{1}{U/P}", 0, 0, &life[..], 1, 0, ("{1}{U/P}", 0, 0)),
        ] {
            let reduction = ActivatedManaReduction {
                generic,
                floored,
                ..Default::default()
            };
            let (reduced, extra, off_x) = apply_activated_mana_reduction(
                &ManaCost::parse(cost).unwrap(),
                increase,
                x,
                flex,
                reduction,
            )
            .unwrap();
            assert_eq!(
                (reduced.to_string().as_str(), extra, off_x),
                expected,
                "{cost} +{increase} X={x}"
            );
        }
    }
}

#[cfg(test)]
mod restricted_mana_filter_tests {
    use super::*;

    #[test]
    fn planeswalker_subtype_filter_requires_both_characteristics() {
        let filter = ManaSpendFilter {
            card_type: Some(CardTypeFilter::Planeswalker),
            subtype: Some("Chandra".into()),
            ..Default::default()
        };
        let registry = tricerules_cards::registry::global();
        let engine = GameEngine::new_with_default_decks(registry, 330_002, &[0, 1], 20).unwrap();
        let spell = |types: &[&str]| {
            super::super::characteristics::spell_cast_characteristics(
                &engine.state,
                registry,
                engine.state.players[0].hand[0],
                0,
                &CardFace {
                    types: types.iter().map(ToString::to_string).collect(),
                    ..Default::default()
                },
            )
        };
        let chandra = spell(&["Planeswalker", "Chandra"]);
        let jaya = spell(&["Planeswalker", "Jaya"]);
        let elemental_named_chandra = spell(&["Creature", "Elemental", "Chandra"]);

        assert!(mana_filter_matches(&filter, &chandra, None));
        assert!(!mana_filter_matches(&filter, &jaya, None));
        assert!(!mana_filter_matches(
            &filter,
            &elemental_named_chandra,
            None
        ));
    }
}

#[cfg(test)]
mod spell_cost_filter_tests {
    use super::*;
    use crate::state::{AffectedScope, ContinuousEffect};
    use tricerules_card_model::primitives::{Color, TypeLineReplacement};
    use tricerules_card_model::PermanentTypeFilter;

    #[test]
    fn spell_cost_filters_use_current_type_and_color_characteristics() {
        let deck = |card_id: &str| vec![card_id.to_string(); 20];
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            341_006,
            &[0, 1],
            20,
            Some(vec![deck("airbending_lesson"), deck("forest")]),
            true,
        )
        .expect("engine");
        let spell_oid = engine.state.players[0].hand[0];
        let face = engine
            .registry
            .get("airbending_lesson")
            .expect("Lesson card")
            .primary_face();
        let white = SpellCostFilter {
            is_color: Some(Color::White),
            ..Default::default()
        };
        let red = SpellCostFilter {
            is_color: Some(Color::Red),
            ..Default::default()
        };
        let printed = super::super::characteristics::spell_cast_characteristics(
            &engine.state,
            engine.registry,
            spell_oid,
            0,
            face,
        );
        assert!(spell_cost_filter_matches(&white, &printed));
        assert!(!spell_cost_filter_matches(&red, &printed));
        let hybrid_face = engine
            .registry
            .get("uncle_iroh")
            .expect("hybrid red-green spell")
            .primary_face();
        let hybrid = super::super::characteristics::spell_cast_characteristics(
            &engine.state,
            engine.registry,
            spell_oid,
            0,
            hybrid_face,
        );
        assert!(
            spell_cost_filter_matches(&red, &hybrid),
            "a color filter matches one color of a multicolored spell"
        );

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(spell_oid),
            kind: ContinuousEffectKind::Layer5SetColors(vec![Color::Red]),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });
        let changed_color = super::super::characteristics::spell_cast_characteristics(
            &engine.state,
            engine.registry,
            spell_oid,
            0,
            face,
        );
        assert!(spell_cost_filter_matches(&red, &changed_color));
        assert!(!spell_cost_filter_matches(&white, &changed_color));

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(spell_oid),
            kind: ContinuousEffectKind::Layer4SetTypeLine(TypeLineReplacement {
                artifact_types: Vec::new(),
                land_types: Vec::new(),
                card_types: vec![PermanentTypeFilter::Artifact],
                creature_types: vec![],
            }),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 2,
        });
        let changed_type = super::super::characteristics::spell_cast_characteristics(
            &engine.state,
            engine.registry,
            spell_oid,
            0,
            face,
        );
        assert!(spell_cost_filter_matches(
            &SpellCostFilter {
                card_type: Some(CardTypeFilter::Artifact),
                ..Default::default()
            },
            &changed_type,
        ));
        assert!(!spell_cost_filter_matches(
            &SpellCostFilter {
                card_type: Some(CardTypeFilter::Instant),
                ..Default::default()
            },
            &changed_type,
        ));
    }
}
