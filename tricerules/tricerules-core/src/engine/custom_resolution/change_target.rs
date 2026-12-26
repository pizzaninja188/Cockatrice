use super::copy_choices::{copy_target_occurrences, same_copy_target_identity, target_ref};
use super::*;

type ChangeTargetOffers = (Vec<CopyTargetObjectOffer>, Vec<PlayerId>);

impl GameEngine {
    /// CR 115.7a: ask the resolving effect's controller for the affected object's new target.
    /// Returns false, leaving the target unchanged, when no other legal target exists or the
    /// affected object or the chooser has left.
    pub(in crate::engine) fn publish_change_target(
        &mut self,
        stack: ParkedStackResolution,
        affected_object_id: ObjectId,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let chooser = stack.item.controller;
        let chooser_left = self
            .state
            .player_idx(chooser)
            .is_none_or(|index| self.state.players[index].has_lost);
        let affected = self
            .state
            .stack
            .iter()
            .find(|item| item.id == affected_object_id)
            .cloned();
        let Some(affected) = affected.filter(|_| !chooser_left) else {
            return Ok(false);
        };
        let occurrences = copy_target_occurrences(&affected);
        let [occurrence] = occurrences.as_slice() else {
            return Ok(false);
        };
        let label = self.target_change_label(&affected);
        let (offered_objects, offered_players) =
            self.change_target_offers(&stack.item, &affected, occurrence)?;
        if offered_objects.is_empty() && offered_players.is_empty() {
            events.push(ev_log(format!(
                "{label} has no other legal target, so its target doesn't change"
            )));
            return Ok(false);
        }
        let (candidates, candidate_card_ids, candidate_names) =
            self.target_offer_candidates(&offered_objects);
        let prompt = format!("Choose a new target for {label}");
        // The affected object, not the resolving one, is what the choice describes.
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    deciding_player_id: chooser,
                    source_object_id: affected_object_id,
                    prompt_text: prompt.clone(),
                    choice_kind: custom::ChoiceKind::TargetObjects as i32,
                    candidate_object_ids: candidates.clone(),
                    candidate_card_ids,
                    candidate_names,
                    candidate_player_ids: offered_players.clone(),
                    min: 1,
                    max: 1,
                    ..Default::default()
                },
            )),
        });
        events.push(ev_log(prompt.clone()));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            chooser,
            PendingResolutionPresentation {
                source_object_id: affected_object_id,
                candidates,
                min: 1,
                max: 1,
                ordered: false,
                prompt,
                choice_kind: custom::ChoiceKind::TargetObjects,
                unique_names: false,
            },
            ResolutionContinuation::ChangeTarget {
                stack,
                affected_object_id,
                occurrence: occurrence.clone(),
                offered_objects,
                offered_players,
            },
        ));
        Ok(true)
    }

    /// Every other target the affected object's own controller could legally give it.
    fn change_target_offers(
        &mut self,
        resolving: &StackItem,
        affected: &StackItem,
        occurrence: &CopyTargetOccurrence,
    ) -> Result<ChangeTargetOffers, EngineError> {
        self.with_resolving_item_on_stack(Some(resolving), |engine| {
            let (mut objects, mut players) = engine.target_offers(affected, occurrence)?;
            objects.retain(|offer| {
                let target = replacement_target(
                    occurrence,
                    offer.object_id,
                    offer.kind,
                    offer.zone_change_generation,
                );
                engine.is_legal_change(affected, occurrence, &target)
            });
            players.retain(|&player| {
                let target = replacement_target(
                    occurrence,
                    player as ObjectId,
                    rv1::TargetRefKind::Player as i32,
                    None,
                );
                engine.is_legal_change(affected, occurrence, &target)
            });
            Ok((objects, players))
        })
    }

    fn is_legal_change(
        &self,
        affected: &StackItem,
        occurrence: &CopyTargetOccurrence,
        target: &StackTarget,
    ) -> bool {
        !same_copy_target_identity(target, &occurrence.original)
            && self
                .validate_copy_target_occurrence(affected, occurrence, target)
                .is_ok()
    }

    /// CR 608.2n: a resolving spell or ability is still on the stack, so it may become the new
    /// target. The engine holds the resolving item apart from `state.stack`.
    pub(super) fn with_resolving_item_on_stack<T>(
        &mut self,
        resolving: Option<&StackItem>,
        inspect: impl FnOnce(&Self) -> T,
    ) -> T {
        self.state.stack.extend(resolving.cloned());
        let result = inspect(self);
        if resolving.is_some() {
            self.state.stack.pop();
        }
        result
    }

    fn target_change_label(&self, item: &StackItem) -> String {
        if item.ability_text.is_some() {
            return self
                .state
                .stack_presentations
                .get(&item.id)
                .and_then(|presentation| presentation.source_label.clone())
                .map_or_else(
                    || "the ability".to_owned(),
                    |source| format!("{source}'s ability"),
                );
        }
        if item.cast_method == SpellCastMethod::Disguise {
            return super::super::face_down::FACE_DOWN_SPELL_DESCRIPTION.to_owned();
        }
        self.registry
            .get(&item.card_id)
            .and_then(|definition| definition.face(item.face_index))
            .map(|face| face.name.to_string())
            .unwrap_or_else(|| item.card_id.clone())
    }

    pub(super) fn finish_change_target_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::ChangeTarget {
            stack,
            affected_object_id,
            occurrence,
            offered_objects,
            offered_players,
        } = &pending.continuation
        else {
            return Err(EngineError::Illegal("change-target continuation missing"));
        };
        let selected = match (
            answer.chosen_object_ids.as_slice(),
            answer.chosen_player_ids.as_slice(),
        ) {
            ([object_id], []) => offered_objects
                .iter()
                .find(|offer| offer.object_id == *object_id)
                .map(|offer| {
                    replacement_target(
                        occurrence,
                        *object_id,
                        offer.kind,
                        offer.zone_change_generation,
                    )
                }),
            ([], [player]) => offered_players.contains(player).then(|| {
                replacement_target(
                    occurrence,
                    *player as ObjectId,
                    rv1::TargetRefKind::Player as i32,
                    None,
                )
            }),
            _ => None,
        };
        let plain_answer = answer.decision == rv1::ResolutionChoiceDecision::Unspecified as i32
            && answer.selected_branch_index == 0
            && answer.cast_spell.is_none()
            && answer.spell_cast_announcement.is_none()
            && answer.chosen_combat_defender.is_none()
            && answer.payment.is_none()
            && answer.restricted_mana.is_empty();
        let Some(selected) = selected.filter(|_| plain_answer) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "choose exactly one of the offered new targets",
            ));
        };

        let (stack, affected_object_id, occurrence) =
            (stack.clone(), *affected_object_id, occurrence.clone());
        let mut events = Vec::new();
        let affected = self
            .state
            .stack
            .iter()
            .find(|item| item.id == affected_object_id)
            .cloned();
        let legal = affected.as_ref().is_some_and(|affected| {
            self.with_resolving_item_on_stack(Some(&stack.item), |engine| {
                engine.is_legal_change(affected, &occurrence, &selected)
            })
        });
        if !legal {
            // Nothing can normally change while the choice waits; offer the live targets again.
            if self.publish_change_target(stack.clone(), affected_object_id, &mut events)? {
                return Ok(finish_with_events(self, events));
            }
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                events,
            );
        }
        self.commit_changed_target(affected_object_id, selected, &mut events)?;
        self.resume_parked_stack_with_completion(stack, OperationResults::default(), events)
    }

    /// Replace the affected object's only target. Its modes, X and any division stay as announced,
    /// and it becomes the source of a new "becomes the target" event without being cast again.
    fn commit_changed_target(
        &mut self,
        affected_object_id: ObjectId,
        selected: StackTarget,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let affected = self
            .state
            .stack
            .iter_mut()
            .find(|item| item.id == affected_object_id)
            .ok_or(EngineError::ProgramInvariant(
                "changed target lost its stack object",
            ))?;
        affected
            .replace_chosen_targets(vec![selected])
            .ok_or(EngineError::ProgramInvariant(
                "changed target lost its occurrence",
            ))?;
        let affected = affected.clone();
        let label = self.target_change_label(&affected);
        let target_log =
            format_spell_targets_log(&self.state, self.registry, &[selected.object_id]);
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::StackTargetsChanged(
                rv1::StackTargetsChanged {
                    object_id: affected_object_id,
                    targets: vec![target_ref(&selected)],
                },
            )),
        });
        events.push(ev_log(format!(
            "The target of {label} changes:{target_log}"
        )));
        let targeting = self.targets_chosen_event(
            affected.controller,
            if affected.ability_text.is_some() {
                TargetingSourceKind::Ability
            } else {
                // Changing a target isn't casting, so "whenever you cast" conditions don't see it.
                TargetingSourceKind::SpellCopy
            },
            self.stack_exit_reference(&affected),
            vec![selected],
        );
        self.fire_triggers(&[targeting], events);
        Ok(())
    }

    /// Rebuild a waiting change-target choice once a departed player's objects are gone.
    pub(super) fn refresh_change_target_after_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(ResolutionContinuation::ChangeTarget {
            stack,
            affected_object_id,
            ..
        }) = self
            .state
            .pending_resolution
            .as_ref()
            .map(|pending| &pending.continuation)
        else {
            return Ok(false);
        };
        let (stack, affected_object_id) = (stack.clone(), *affected_object_id);
        // An owed observer return comes first; restoring this choice re-enters here.
        if self.drain_immediate_observer_actions(None, events)? {
            return Ok(true);
        }
        self.state.pending_resolution = None;
        if !self.publish_change_target(stack.clone(), affected_object_id, events)? {
            let completed = self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                std::mem::take(events),
            )?;
            *events = completed.events;
        }
        Ok(true)
    }
}

/// The new target keeps the announced slot, division and counter share of the one it replaces.
fn replacement_target(
    occurrence: &CopyTargetOccurrence,
    object_id: ObjectId,
    kind: i32,
    zone_change_generation: Option<u64>,
) -> StackTarget {
    StackTarget {
        object_id,
        kind,
        zone_change_generation,
        ..occurrence.original
    }
}
