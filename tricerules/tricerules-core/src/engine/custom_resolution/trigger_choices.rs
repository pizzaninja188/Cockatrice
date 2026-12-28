use super::*;
use crate::engine::presentation::child_presentation_ref;
use crate::engine::targeting::{
    ability_mode_program, ability_program, validate_ability_targets_with_context_and_program,
    validate_damage_division,
};
use tricerules_card_model::PresentationPathComponent;

impl GameEngine {
    pub(in crate::engine) fn choose_trigger_target(
        &mut self,
        player: PlayerId,
        targets: &[rv1::TargetRef],
        selected_modes: &[rv1::SelectedSpellMode],
        decline: bool,
    ) -> Result<RuledEventBatch, EngineError> {
        let pending = self
            .state
            .pending_triggers
            .pop_front()
            .ok_or(EngineError::Illegal("no pending trigger awaiting target"))?;

        if pending.controller != player {
            self.state.pending_triggers.push_front(pending);
            return Err(EngineError::Illegal("not your trigger to target"));
        }

        if decline {
            let reason = if pending.may {
                "optional trigger may be declined only on resolution"
            } else {
                "trigger is not optional"
            };
            self.state.pending_triggers.push_front(pending);
            return Err(EngineError::Illegal(reason));
        }

        // Validate before consuming `pending`: it has already been popped off the queue, so any
        // early return has to put it back. Otherwise a rejected target (clicking the wrong
        // permanent, or answering the wrong trigger when two are queued) silently destroys the
        // trigger while the client is still showing its prompt — and Decline then fails too,
        // because the engine no longer believes anything is pending.
        let card_name = pending.source_label.clone();
        let target_source =
            TargetSourceIdentity::captured(pending.source_permanent_id, pending.source_zone_change);
        let mode_history_key = pending
            .ability
            .modal
            .as_ref()
            .filter(|modal| modal.trigger_mode_selection_restriction.is_some())
            .and_then(|_| {
                pending.ability_origin.clone().map(|ability_origin| {
                    (
                        self.state.turn_instance,
                        TriggerUseKey {
                            object_id: pending.source_permanent_id,
                            zone_change_generation: pending.source_zone_change,
                            ability_origin,
                        },
                    )
                })
            });
        let mode_history_origin_missing = pending
            .ability
            .modal
            .as_ref()
            .is_some_and(|modal| modal.trigger_mode_selection_restriction.is_some())
            && pending.ability_origin.is_none();
        let authored_definition = pending
            .ability_origin
            .as_ref()
            .and_then(|origin| match origin {
                TriggerAbilityOrigin::Printed(definition)
                | TriggerAbilityOrigin::StaticGrant { definition, .. } => Some(definition),
                TriggerAbilityOrigin::ResolvingGrant { definition, .. } => definition.as_ref(),
                TriggerAbilityOrigin::SpellKeyword(_) => None,
            });
        let ability_program =
            authored_definition.and_then(|definition| ability_program(self, definition));
        let used_modes = mode_history_key
            .as_ref()
            .and_then(|key| self.state.trigger_modes_used_this_turn.get(key))
            .cloned()
            .unwrap_or_default();
        // The X the trigger's stack item resolves with (an entering X-cost spell's, otherwise 0).
        let trigger_x = pending.trigger_context.source_chosen_x.unwrap_or(0);
        let mut chosen_modes = Vec::new();
        let mut public_targets = Vec::new();
        let mut chosen_mode_indices = Vec::new();
        let mut chosen_mode_labels = Vec::new();
        let validation = if let Some(modal) = &pending.ability.modal {
            if mode_history_origin_missing {
                Err(EngineError::Illegal(
                    "restricted trigger mode choice requires ability provenance",
                ))
            } else if !targets.is_empty() {
                Err(EngineError::Illegal("illegal triggered mode selection"))
            } else {
                let (ordered, mut result) = match self
                    .mode_allowance(modal, pending.controller, &target_source, None)
                    .order_selection(modal, selected_modes)
                {
                    Ok(ordered) => (ordered, Ok(())),
                    Err(error) => (Vec::new(), Err(error)),
                };
                for selection in ordered {
                    let Some(mode) = modal.modes.get(selection.mode_index as usize) else {
                        result = Err(EngineError::Illegal("bad triggered mode index"));
                        break;
                    };
                    if modal.trigger_mode_selection_restriction.is_some()
                        && used_modes.contains(&mode.mode_id)
                    {
                        result = Err(EngineError::Illegal(
                            "trigger mode was already selected this turn",
                        ));
                        break;
                    }
                    let program = authored_definition.and_then(|definition| {
                        ability_mode_program(self, definition, &mode.mode_id)
                    });
                    if let Err(error) = validate_ability_targets_with_context_and_program(
                        self,
                        player,
                        &target_source,
                        &selection.targets,
                        TargetResolutionContext {
                            effects: &mode.effects,
                            targeting: mode.targeting.as_ref(),
                            trigger_context: pending.trigger_context,
                            program,
                            chosen_costs: None,
                        },
                    )
                    .and_then(|()| {
                        validate_damage_division(
                            self,
                            player,
                            &mode.effects,
                            mode.targeting.as_ref(),
                            program,
                            &selection.targets,
                            trigger_x,
                        )
                    }) {
                        result = Err(error);
                        break;
                    }
                    public_targets.extend(selection.targets.iter().cloned());
                    chosen_mode_indices.push(selection.mode_index);
                    chosen_mode_labels.push(mode_fallback(&pending.ability_text, &mode.mode_id));
                    chosen_modes.push(ChosenMode {
                        mode_id: mode.mode_id.clone(),
                        targets: selection
                            .targets
                            .iter()
                            .map(|target| capture_stack_target(self, target))
                            .collect(),
                    });
                }
                result
            }
        } else if selected_modes.is_empty() {
            validate_ability_targets_with_context_and_program(
                self,
                player,
                &target_source,
                targets,
                TargetResolutionContext {
                    effects: &pending.ability.effect,
                    targeting: pending.ability.targeting.as_ref(),
                    trigger_context: pending.trigger_context,
                    program: ability_program,
                    chosen_costs: None,
                },
            )
            .and_then(|()| {
                validate_damage_division(
                    self,
                    player,
                    &pending.ability.effect,
                    pending.ability.targeting.as_ref(),
                    ability_program,
                    targets,
                    trigger_x,
                )
            })
            .map(|()| public_targets.extend_from_slice(targets))
        } else {
            Err(EngineError::Illegal("nonmodal trigger cannot select modes"))
        };
        let validated = validation.map(|()| card_name);
        let card_name = match validated {
            Ok(name) => name,
            Err(e) => {
                self.state.pending_triggers.push_front(pending);
                return Err(e);
            }
        };

        if pending.ability.modal.is_some() && chosen_modes.is_empty() {
            // CR 603.3c: an ability with no mode chosen is removed from the stack.
            self.state
                .captured_activated_abilities
                .remove(&pending.object_id);
            let mut batch = RuledEventBatch::default();
            batch.events.push(ev_log(format!(
                "P{} chooses no mode for {card_name}",
                pending.controller
            )));
            self.resume_trigger_placement(&mut batch);
            fill_legal(&mut batch, self);
            return Ok(batch);
        }

        // Reserved when the trigger was collected, so the id the client saw in
        // `TriggerOrderRequired` is the id it now sees on the stack.
        let virtual_id = pending.object_id;

        let ability_text = pending.ability_text.clone();
        let primary_presentation = pending.presentation.clone();
        let chosen_mode_presentations = primary_presentation
            .as_ref()
            .zip(pending.ability.modal.as_ref())
            .map(|(parent, modal)| {
                chosen_modes
                    .iter()
                    .filter_map(|chosen| modal.mode_by_id(&chosen.mode_id))
                    .map(|mode| {
                        child_presentation_ref(
                            self.registry,
                            parent,
                            PresentationPathComponent::Mode(mode.mode_id.clone()),
                            &mode.presentation,
                            mode_fallback(&pending.ability_text, &mode.mode_id),
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let card_id = pending.card_id.clone();
        let source_id = pending.source_permanent_id;
        let source_owner = pending.source_owner;
        let source_face_index = pending.source_face_index;
        let source_zone_change = pending.source_zone_change;
        let trigger_use_key = pending
            .ability_origin
            .clone()
            .map(|ability_origin| TriggerUseKey {
                object_id: source_id,
                zone_change_generation: source_zone_change,
                ability_origin,
            });
        let source_face_change = pending.source_face_change;
        let ability_index = pending.ability_index;
        let ability = pending.ability;
        let controller = pending.controller;
        let trigger_context = pending.trigger_context;

        let trefs = public_targets
            .iter()
            .map(|target| target.object_id)
            .collect::<Vec<_>>();
        let stack_targets: Vec<_> = public_targets
            .iter()
            .map(|target| capture_stack_target(self, target))
            .collect();
        let tgt_line = format_spell_targets_log(&self.state, self.registry, &trefs);

        self.state.stack_presentations.insert(
            virtual_id,
            StackPresentation {
                source_label: Some(card_name.clone()),
                source_token_identity: None,
                activation_reveal_id: None,
                primary: primary_presentation.clone(),
                chosen_modes: chosen_mode_presentations.clone(),
                chosen_cast_costs: vec![],
            },
        );
        if let Some(history_key) = mode_history_key {
            self.state
                .trigger_modes_used_this_turn
                .entry(history_key)
                .or_default()
                .extend(chosen_modes.iter().map(|mode| mode.mode_id.clone()));
        }
        self.state.stack.push(StackItem {
            phyrexian_symbols_paid_with_life: 0,
            mana_spent_to_cast: Default::default(),
            id: virtual_id,
            controller,
            card_id: card_id.clone(),
            prototyped: false,
            targets: stack_targets.clone(),
            ability_text: Some(ability_text.clone()),
            source_permanent_id: Some(source_id),
            source_owner: Some(source_owner),
            source_zone_change,
            trigger_use_key,
            source_face_change,
            ability_index: Some(ability_index),
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: Some(ability),
            is_triggered: true,
            is_copy: false,
            chosen_x: trigger_context.source_chosen_x.unwrap_or(0),
            face_index: source_face_index,
            chosen_modes,
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: None,
            cast_cost_receipts: vec![],
            payment_result: CardResultCohort::default(),
            exiled_cohorts: Default::default(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context,
            cast_method: SpellCastMethod::Normal,
            returned_attacker_assignment: None,
        });
        self.state.passes_since_stack_change = 0;

        let mut batch = RuledEventBatch::default();
        batch.events.push(ev_log(format!(
            "P{controller} {card_name} trigger targets{tgt_line}"
        )));
        batch.events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::StackPushed(rv1::StackPushed {
                object_id: virtual_id,
                face_down: false,
                description: card_name,
                targets: public_targets.clone(),
                ability_annotation: ability_text,
                card_id: String::new(),
                card_display_name: String::new(),
                is_prepare_spell: false,
                is_copy: false,
                is_triggered: true,
                copy_source_object_id: 0,
                chosen_mode_indices,
                chosen_mode_labels,
                chosen_cast_cost_labels: vec![],
                source_token_identity: None,
                primary_presentation,
                chosen_mode_presentations,
                chosen_cast_cost_presentations: vec![],
                prototyped: false,
                ability_controller_player_id: Some(controller),
                ability_source: self.public_stack_ability_source(source_id, source_zone_change),
            })),
        });

        // Choosing a target for the original triggered ability can itself cause target-watchers
        // to trigger. This new simultaneous group waits behind the group currently being placed.
        let mut committed_events = vec![self.targets_chosen_event(
            controller,
            TargetingSourceKind::Ability,
            StackObjectRef {
                object_id: virtual_id,
                zone_change_generation: None,
            },
            stack_targets,
        )];
        committed_events.extend(self.crime_event(controller, &public_targets));
        self.fire_triggers(&committed_events, &mut batch.events);

        self.resume_trigger_placement(&mut batch);
        fill_legal(&mut batch, self);
        Ok(batch)
    }

    /// Continue placing staged triggers after one of them stopped the drain, and hand priority back
    /// when nothing is left to decide.
    ///
    /// Answering a trigger's target (or declining it) is the only thing that was blocking
    /// [`Self::flush_staged_triggers`], so it resumes here and either places the rest of the
    /// simultaneous group, parks the next target choice, or raises the next player's ordering
    /// prompt. The three call sites used to hand-roll "emit TriggerNeedsTarget for the new front,
    /// else priority" — that duplicate is gone now that at most one target is ever parked.
    pub(super) fn resume_trigger_placement(&mut self, batch: &mut RuledEventBatch) {
        self.flush_staged_triggers(&mut batch.events);
        if self.state.blocking_choice().is_none() {
            batch.events.push(ev_priority_changed(self));
        }
    }

    /// CR 603.3b: put the named trigger on the stack next.
    ///
    /// One pick, not a permutation. CR 603.3d chooses an ability's targets *as it is put on the
    /// stack*, so placing this one may immediately park a target choice; the remaining candidates
    /// stay in `pending_trigger_order` and the next prompt only goes out once that target is
    /// answered. [`Self::flush_staged_triggers`] owns all of that sequencing — this function just
    /// moves one trigger from the candidate set into the placement path.
    ///
    /// What you pick first is placed first and therefore resolves last (CR 405.5).
    pub(in crate::engine) fn submit_trigger_order(
        &mut self,
        player: PlayerId,
        trigger_object_id: u32,
    ) -> Result<RuledEventBatch, EngineError> {
        let pending = self
            .state
            .pending_trigger_order
            .as_mut()
            .ok_or(EngineError::Illegal("no simultaneous triggers to order"))?;

        // Unlike `choose_trigger_target` this validates *before* mutating, so there is nothing to
        // restore on a rejection — a refused pick leaves the prompt exactly as it was, which it
        // must, since nothing but this command can clear it.
        if pending.deciding_player != player {
            return Err(EngineError::Illegal("not your triggers to order"));
        }
        let Some(index) = pending
            .candidates
            .iter()
            .position(|candidate| candidate.object_id == trigger_object_id)
        else {
            return Err(EngineError::Illegal(
                "that trigger is not one of the ones waiting to be ordered",
            ));
        };

        let staged = pending.candidates.remove(index);
        // The candidate set changed, so the next drain must re-announce what is left.
        pending.prompt_emitted = false;
        let card_name = staged.card_name.clone();

        let mut batch = RuledEventBatch::default();
        batch.events.push(ev_log(format!(
            "P{player} puts {card_name} on the stack next"
        )));
        self.push_trigger(staged, &mut batch.events);
        self.flush_staged_triggers(&mut batch.events);
        if self.state.blocking_choice().is_none() {
            batch.events.push(ev_priority_changed(self));
        }
        fill_legal(&mut batch, self);
        Ok(batch)
    }
}
