//! CR 701.67: Foggy Swamp Vinebender and Waterbending Lesson share mixed payments.
//! Oracle/rulings and official CR text checked 2026-08-28. This is not mana production.
use super::super::*;
use super::transaction::{CostTransactionPlan, PreparedPaymentCosts};

pub(super) fn generic_component(cost: &ManaCost) -> Result<u32, EngineError> {
    cost.pips.iter().try_fold(0u32, |sum, pip| match pip {
        ManaSymbol::Generic(n) => sum
            .checked_add(*n)
            .ok_or(EngineError::Illegal("Waterbend cost overflow")),
        ManaSymbol::X => Err(EngineError::Illegal("unbound X in Waterbend cost")),
        _ => Ok(sum),
    })
}

impl GameEngine {
    pub(in crate::engine) fn resolving_mana_payment_for(&self, player: PlayerId) -> bool {
        self.state
            .pending_resolution
            .as_ref()
            .is_some_and(|pending| {
                pending.deciding_player == player
                    && pending.continuation.mana_window_undo_start().is_some()
            })
    }

    pub(in crate::engine) fn waterbend_candidate(
        &self,
        player: PlayerId,
        costs: &PreparedPaymentCosts,
        reference: &rv1::CostObjectRef,
    ) -> bool {
        let oid = reference.object_id;
        self.payment_object_ref(oid) == *reference
            && costs.can_convoke(oid)
            && self
                .state
                .objects
                .get(&oid)
                .is_some_and(|o| o.zone == Zone::Battlefield && !o.tapped)
            && self
                .characteristics(oid)
                .is_some_and(|c| c.controller == player && (c.is_creature() || c.is_artifact()))
    }

    pub(in crate::engine) fn prepare_activation_payment(
        &self,
        player: PlayerId,
        command: &rv1::ActivateAbility,
    ) -> Result<PreparedPaymentCosts, EngineError> {
        use super::super::targeting::{
            validate_ability_targets_with_context_and_program, TargetResolutionContext,
            TargetSourceIdentity,
        };
        let source = command.source_object_id;
        let resolving_mana_payment = self.resolving_mana_payment_for(player);
        let casting_mana_payment = self
            .state
            .pending_spell_cast
            .as_ref()
            .is_some_and(|pending| pending.caster == player)
            || self
                .state
                .pending_attack_declaration
                .as_ref()
                .is_some_and(|pending| pending.attacking_player_id == player)
            || self.paying_ability_activation(player);
        let attack_mana_payment = self
            .state
            .pending_attack_declaration
            .as_ref()
            .is_some_and(|pending| pending.attacking_player_id == player);
        if (!resolving_mana_payment
            && !self.paying_ability_activation(player)
            && !attack_mana_payment
            && (self.state.priority_player_id() != player
                || self.state.blocking_choice().is_some()
                || super::super::priority::cleanup_withholds_priority(&self.state)))
            || super::super::combat::priority_locked_for_combat_declaration(&self.state)
                && !attack_mana_payment
        {
            return Err(EngineError::Illegal("activation payment unavailable now"));
        }
        let idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        let source_zone = match rv1::AbilitySourceZone::try_from(command.source_zone)
            .map_err(|_| EngineError::Illegal("unknown ability source zone"))?
        {
            rv1::AbilitySourceZone::Battlefield => AbilitySourceZone::Battlefield,
            rv1::AbilitySourceZone::Hand => AbilitySourceZone::Hand,
            rv1::AbilitySourceZone::Graveyard => AbilitySourceZone::Graveyard,
        };
        let source_current =
            self.state
                .objects
                .get(&source)
                .is_some_and(|object| match source_zone {
                    AbilitySourceZone::Battlefield => {
                        object.zone == Zone::Battlefield
                            && object.controller == player
                            && self.state.players[idx].battlefield.contains(&source)
                    }
                    AbilitySourceZone::Hand => {
                        object.zone == Zone::Hand
                            && object.owner == player
                            && self.state.players[idx].hand.contains(&source)
                    }
                    AbilitySourceZone::Graveyard => {
                        object.zone == Zone::Graveyard
                            && object.owner == player
                            && self.state.players[idx].graveyard.contains(&source)
                    }
                    AbilitySourceZone::Exile => false,
                });
        if !source_current
            || self.payment_object_ref(source).zone_change_generation
                != command.expected_zone_change_generation
        {
            return Err(EngineError::Illegal("stale activation source"));
        }
        let effective = match source_zone {
            AbilitySourceZone::Exile => None,
            AbilitySourceZone::Battlefield => self
                .effective_activated_abilities(source)
                .into_iter()
                .find(|effective| effective.slot == command.ability_index),
            AbilitySourceZone::Hand | AbilitySourceZone::Graveyard => self
                .authored_zone_activated_abilities(source, source_zone)
                .into_iter()
                .find(|(index, _, _)| *index == command.ability_index as usize)
                .map(|(_, ability, face_index)| {
                    let definition = self.ability_definition(
                        source,
                        face_index,
                        vec![ability.ability_id.clone()],
                    );
                    EffectiveActivatedAbility::authored(command.ability_index, ability, definition)
                }),
        }
        .ok_or(EngineError::Illegal("missing activated ability"))?;
        let ability = effective.definition;
        let program = self.program_for_activation_occurrence(&effective.occurrence);
        if ability.requires_opponent_target_choice() {
            return Err(EngineError::Illegal(
                "opponent target choices require staged activation before payment",
            ));
        }
        if (resolving_mana_payment || casting_mana_payment) && !ability.is_mana_ability() {
            return Err(EngineError::Illegal(
                "only mana abilities may be activated during payment",
            ));
        }
        self.validate_activation_mana_choice(
            source,
            source_zone,
            &ability,
            command.mana_option_index,
            command.x_value,
            command.mana_split_first_color_count,
        )?;
        if !self.ability_activatable(source, command.ability_index as usize, &ability) {
            return Err(EngineError::Illegal("activation restrictions not met"));
        }
        let activation_targets = if let Some(modal) = ability.modal.as_ref() {
            self.validate_and_capture_modal_activation(
                player,
                &TargetSourceIdentity::captured_for_ability(
                    source,
                    command.expected_zone_change_generation,
                    &ability,
                ),
                modal,
                command,
            )?
            .0
        } else {
            if !command.selected_modes.is_empty() {
                return Err(EngineError::Illegal(
                    "selected_modes given for a nonmodal activated ability",
                ));
            }
            validate_ability_targets_with_context_and_program(
                self,
                player,
                &TargetSourceIdentity::captured(source, command.expected_zone_change_generation),
                &command.targets,
                TargetResolutionContext {
                    effects: &ability.effect,
                    targeting: ability.targeting.as_ref(),
                    trigger_context: TriggerContext::default(),
                    program,
                },
            )?;
            command.targets.clone()
        };
        let prepared = self.prepare_ability_costs(
            player,
            idx,
            source,
            &ability.costs,
            &command.flex_payments,
            &command.cost_selections,
            &command.restricted_mana,
            command.x_value,
            self.targeting_cost_increase(
                player,
                TargetingCostAction::ActivatedAbilities,
                &activation_targets,
            ),
            self.activated_mana_reduction(player, source, &ability)?,
        )?;
        Ok(prepared)
    }

    pub(in crate::engine) fn finish_ability_payment(
        &self,
        player: PlayerId,
        source: ObjectId,
        prepared: PreparedPaymentCosts,
        selection: Option<&rv1::PaymentSelection>,
    ) -> Result<CostTransactionPlan, EngineError> {
        self.finish_ability_payment_at_receipt(
            player,
            self.payment_object_ref(source),
            prepared,
            selection,
        )
    }

    pub(in crate::engine) fn finish_ability_payment_at_receipt(
        &self,
        player: PlayerId,
        source: rv1::CostObjectRef,
        prepared: PreparedPaymentCosts,
        selection: Option<&rv1::PaymentSelection>,
    ) -> Result<CostTransactionPlan, EngineError> {
        if let Some(selection) = selection {
            let life = self.validate_explicit_payment_at_receipt(
                player, source, false, &prepared, selection,
            )?;
            prepared.finish_explicit_with_any_color(
                &self.state,
                selection,
                life,
                self.may_spend_mana_as_any_color(player),
            )
        } else {
            prepared.finish_with_any_color(&self.state, self.may_spend_mana_as_any_color(player))
        }
    }
}
