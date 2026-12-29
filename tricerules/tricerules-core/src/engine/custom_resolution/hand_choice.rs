use super::*;

impl GameEngine {
    fn stack_source_name(&self, stack: &ParkedStackResolution) -> String {
        self.registry
            .get(&stack.item.card_id)
            .and_then(|definition| definition.face(stack.item.face_index))
            .map(|face| face.name.to_string())
            .unwrap_or_else(|| stack.item.card_id.clone())
    }

    /// Resolve a chosen hand-card action after revalidating the complete cohort. Discard and
    /// direct exile deliberately share only this selection boundary; their semantic mutation
    /// paths stay distinct so discard triggers and replacement effects observe only true discards.
    pub(super) fn finish_hand_choice(
        &mut self,
        pending: PendingResolution,
        chosen: &[u32],
    ) -> Result<RuledEventBatch, EngineError> {
        let (stack, hand_choice) = match &pending.continuation {
            ResolutionContinuation::HandChoice { stack, hand_choice } => {
                (stack.clone(), hand_choice.clone())
            }
            _ => return Err(EngineError::Illegal("hand-choice continuation missing")),
        };
        let Some(player_index) = self.state.player_idx(hand_choice.affected_player) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "affected hand player no longer exists",
            ));
        };
        let hand = &self.state.players[player_index].hand;
        let hand_entry = hand_choice.action == HandCardAction::PutOntoBattlefield;
        let distinct = chosen
            .iter()
            .enumerate()
            .all(|(index, object_id)| !chosen[..index].contains(object_id));
        let within_hand_entry_bound = !hand_entry
            || (pending.presentation.min == 0 && chosen.len() <= pending.presentation.max as usize);
        let valid = chosen.iter().all(|object_id| {
            let Some(object) = self.state.objects.get(object_id) else {
                return false;
            };
            let candidate_member = pending.presentation.candidates.contains(object_id);
            let generation_matches =
                hand_choice
                    .candidate_generations
                    .iter()
                    .any(|(candidate, generation)| {
                        candidate == object_id
                            && self
                                .state
                                .zone_change_generation
                                .get(object_id)
                                .copied()
                                .unwrap_or(0)
                                == *generation
                    });
            let permanent = !hand_entry
                || self
                    .registry
                    .get(&object.card_id)
                    .is_some_and(|definition| {
                        definition.matches_card_type_outside_stack(
                            tricerules_card_model::primitives::CardTypeFilter::Land,
                        ) || definition.matches_card_type_outside_stack(
                            tricerules_card_model::primitives::CardTypeFilter::NonlandPermanent,
                        )
                    });
            candidate_member
                && generation_matches
                && permanent
                && object.owner == hand_choice.affected_player
                && object.zone == Zone::Hand
                && hand.contains(object_id)
        }) && distinct
            && within_hand_entry_bound;
        if !valid {
            self.state.pending_resolution = Some(pending);
            return Err(if hand_entry {
                EngineError::Illegal("chosen hand-entry cohort is stale or no longer legal")
            } else {
                EngineError::Illegal("chosen hand card is stale or no longer legal")
            });
        }

        if hand_choice.program_selection {
            let selected_hand_cards = chosen
                .iter()
                .map(|object_id| {
                    let generation = hand_choice
                        .candidate_generations
                        .iter()
                        .find_map(|(candidate, generation)| {
                            (candidate == object_id).then_some(*generation)
                        })
                        .expect("hand choice validated candidate generation");
                    TriggerObjectRef {
                        object_id: *object_id,
                        zone_change_generation: generation,
                        controller_at_event: hand_choice.affected_player,
                    }
                })
                .collect();
            return self.resume_parked_stack_with_completion(
                stack,
                crate::state::OperationResults::from_value(
                    crate::state::ProgramValue::HandSelection(selected_hand_cards),
                ),
                vec![ev_log(format!(
                    "P{} chooses {} card{}.",
                    hand_choice.affected_player,
                    chosen.len(),
                    if chosen.len() == 1 { "" } else { "s" },
                ))],
            );
        }

        if let Some(next) = &hand_choice.then_choose {
            // The affected player has only picked what to reveal; the controller now chooses.
            let mut events = Vec::new();
            let source_name = self.stack_source_name(&stack);
            let controller = stack.item.controller;
            let completion = resolution::zones::offer_hand_choice(
                self,
                &mut events,
                stack,
                &source_name,
                controller,
                hand_choice.affected_player,
                chosen,
                resolution::zones::HandCardChoiceSpec {
                    count: next.count,
                    chooser: HandCardChooser::Controller,
                    card_filter: next.card_filter,
                    eligible_override: None,
                    optional: next.optional,
                    visibility: HandChoiceVisibility::PublicReveal,
                    action: hand_choice.action,
                    put_prompt: None,
                    entry_cause: None,
                    entry_tapped: false,
                    entry_attacking: None,
                    cast_permission: hand_choice.cast_permission,
                    reveals: None,
                },
            );
            return match completion {
                Some(stack) => self.resume_parked_stack_with_completion(
                    stack,
                    OperationResults::default(),
                    events,
                ),
                None => Ok(finish_with_events(self, events)),
            };
        }

        if hand_choice.action == HandCardAction::Discard
            && !chosen.is_empty()
            && self.has_discard_library_replacement(hand_choice.affected_player)
        {
            return self.start_discard_replacements(
                stack,
                chosen
                    .iter()
                    .map(|oid| {
                        (
                            hand_choice.affected_player,
                            *oid,
                            crate::state::DiscardCause::Effect,
                        )
                    })
                    .collect(),
                hand_choice.revealed,
            );
        }
        let card_name = self.stack_source_name(&stack);
        let mut events = vec![];
        if hand_entry {
            if chosen.is_empty() {
                events.push(ev_log(format!(
                    "P{} puts no card onto the battlefield.",
                    hand_choice.affected_player
                )));
                return self.resume_parked_stack_with_completion(
                    stack,
                    OperationResults::default(),
                    events,
                );
            }
            let entries = chosen
                .iter()
                .map(|&object_id| {
                    let mut entry = resolution::zones::plain_return_entry(
                        self,
                        object_id,
                        hand_choice.affected_player,
                    );
                    entry.entry_cause = hand_choice.entry_cause.clone();
                    entry.tapped |= hand_choice.entry_tapped;
                    entry
                })
                .collect();
            // "If that card is an enchantment card" reads the card in hand, before it moves.
            if let (&[object_id], Some(filter)) = (chosen, &hand_choice.entry_attacking) {
                if zone_card_matches_filter(&self.state, self.registry, object_id, Some(filter)) {
                    let entry = BattlefieldEntryEvent {
                        entry_cause: hand_choice.entry_cause.clone(),
                        ..resolution::zones::plain_return_entry(
                            self,
                            object_id,
                            hand_choice.affected_player,
                        )
                    };
                    return match self.begin_attacking_entry(
                        stack,
                        entry,
                        &card_name,
                        "the chosen card",
                        None,
                        &mut events,
                    )? {
                        Some(stack) => self.resume_parked_stack(stack, events),
                        None => Ok(finish_with_events(self, events)),
                    };
                }
            }
            let Some(stack) = self.begin_zone_entry_batch(
                stack,
                entries,
                Zone::Hand,
                &card_name,
                None,
                &mut events,
            )?
            else {
                return Ok(finish_with_events(self, events));
            };
            return self.resume_parked_stack(stack, events);
        }
        let mut result = CardResultCohort::default();
        let mut discard_receipts = Vec::new();
        for &object_id in chosen {
            let (entry, discard_receipt) = resolution::zones::perform_hand_card_action(
                self,
                &mut events,
                hand_choice.affected_player,
                object_id,
                hand_choice.action,
                &card_name,
            )?;
            result.cards.push(entry);
            discard_receipts.extend(discard_receipt);
        }
        if !discard_receipts.is_empty() {
            self.fire_discard_batches(
                vec![(hand_choice.affected_player, discard_receipts)],
                &mut events,
            );
        }
        if let Some(mana) = hand_choice.cast_permission {
            // A replacement can send a card elsewhere; only a card in exile can be cast.
            let exiled: Vec<_> = chosen
                .iter()
                .copied()
                .filter(|object_id| {
                    self.state
                        .objects
                        .get(object_id)
                        .is_some_and(|object| object.zone == Zone::Exile)
                })
                .collect();
            if !exiled.is_empty() {
                self.grant_exile_play_permission_group(
                    stack.item.controller,
                    &exiled,
                    &card_name,
                    crate::state::ExilePlayPermissionGrant {
                        mana,
                        ..crate::state::ExilePlayPermissionGrant::printed(
                            crate::state::ExilePlayPermissionScope::CastCard,
                            crate::state::ExilePlayPermissionExpiry::WhileExiled,
                        )
                    },
                )?;
            }
        }
        self.resume_parked_stack_with_completion(stack, result.into(), events)
    }

    pub(super) fn finish_player_set_discard_choice(
        &mut self,
        pending: PendingResolution,
        chosen: &[u32],
    ) -> Result<RuledEventBatch, EngineError> {
        let (stack, mut discard) = match &pending.continuation {
            ResolutionContinuation::PlayerSetDiscard { stack, discard } => {
                (stack.clone(), discard.clone())
            }
            _ => {
                return Err(EngineError::Illegal(
                    "player-set discard continuation missing",
                ))
            }
        };
        let choice = discard
            .choices
            .get(discard.current)
            .expect("player-set discard current choice")
            .clone();
        if matches!(
            &discard.completion,
            crate::state::DiscardCompletion::OpponentRound(_)
        ) && !self.opponent_discard_choices_are_current(&discard)
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "opponent discard hand cohort became stale",
            ));
        }
        let cause = choice.selection_cause(chosen);
        if cause.is_none()
            || (cause == Some(crate::state::DiscardCause::Cost)
                && !zone_card_matches_filter(
                    &self.state,
                    self.registry,
                    chosen[0],
                    choice.alternative_filter.as_ref(),
                ))
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "chosen cards do not satisfy a discard alternative",
            ));
        }
        let valid = chosen.iter().all(|object_id| {
            if matches!(
                &discard.completion,
                crate::state::DiscardCompletion::OpponentRound(_)
            ) && !self.state.is_card_object(*object_id)
            {
                return false;
            }
            let Some(object) = self.state.objects.get(object_id) else {
                return false;
            };
            let generation_matches =
                choice
                    .candidate_generations
                    .iter()
                    .any(|(candidate, generation)| {
                        candidate == object_id
                            && self
                                .state
                                .zone_change_generation
                                .get(object_id)
                                .copied()
                                .unwrap_or(0)
                                == *generation
                    });
            let hand_contains = self
                .state
                .player_idx(choice.player)
                .is_some_and(|index| self.state.players[index].hand.contains(object_id));
            object.owner == choice.player
                && object.zone == Zone::Hand
                && hand_contains
                && generation_matches
        });
        if !valid {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "chosen hand card is stale or no longer legal",
            ));
        }

        let mut events = Vec::new();
        if choice.variable {
            events.push(ev_log(format!(
                "P{} chooses {} cards to discard.",
                choice.player,
                chosen.len()
            )));
        }
        if let crate::state::DiscardCompletion::OpponentRound(round) = &mut discard.completion {
            let Some((_, outcome)) = round
                .outcomes
                .iter_mut()
                .find(|(player, _)| *player == choice.player)
            else {
                return Err(EngineError::ProgramInvariant(
                    "opponent discard chooser has no round outcome",
                ));
            };
            if *outcome != crate::state::OpponentDiscardPayment::Pending {
                return Err(EngineError::ProgramInvariant(
                    "opponent discard payment was already chosen",
                ));
            }
            *outcome = if chosen.is_empty() {
                crate::state::OpponentDiscardPayment::Declined
            } else {
                crate::state::OpponentDiscardPayment::LegallyChosenToPay
            };
        }
        discard.selections.push(chosen.to_vec());
        discard.current += 1;
        self.prune_departed_player_set_discard_rows(&mut discard)?;
        if discard.current < discard.choices.len() {
            resolution::zones::park_player_set_discard_choice(self, &mut events, stack, discard);
            return Ok(finish_with_events(self, events));
        }

        if !self.player_set_discard_selections_are_current(&discard) {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "staged discard card is stale or no longer legal",
            ));
        }

        if matches!(
            &discard.completion,
            crate::state::DiscardCompletion::OpponentRound(_)
        ) {
            return self.complete_opponent_discard_choices(stack, discard, events);
        }
        let Some(result) = self.apply_player_set_discard(stack.clone(), &discard, &mut events)?
        else {
            return Ok(finish_with_events(self, events));
        };
        self.resume_parked_stack_with_completion(stack, result.into(), events)
    }

    fn player_set_discard_selections_are_current(&self, discard: &PendingPlayerSetDiscard) -> bool {
        discard.choices.len() == discard.selections.len()
            && discard
                .choices
                .iter()
                .zip(&discard.selections)
                .all(|(choice, selection)| {
                    let cause = choice.selection_cause(selection);
                    if cause.is_none()
                        || (cause == Some(crate::state::DiscardCause::Cost)
                            && !zone_card_matches_filter(
                                &self.state,
                                self.registry,
                                selection[0],
                                choice.alternative_filter.as_ref(),
                            ))
                    {
                        return false;
                    }
                    selection.iter().all(|object_id| {
                        let Some(object) = self.state.objects.get(object_id) else {
                            return false;
                        };
                        let generation_matches =
                            choice
                                .candidate_generations
                                .iter()
                                .any(|(candidate, generation)| {
                                    candidate == object_id
                                        && self
                                            .state
                                            .zone_change_generation
                                            .get(object_id)
                                            .copied()
                                            .unwrap_or(0)
                                            == *generation
                                });
                        let hand_contains =
                            self.state.player_idx(choice.player).is_some_and(|index| {
                                self.state.players[index].hand.contains(object_id)
                            });
                        object.owner == choice.player
                            && object.zone == Zone::Hand
                            && hand_contains
                            && generation_matches
                    })
                })
    }

    fn prune_departed_player_set_discard_rows(
        &self,
        discard: &mut PendingPlayerSetDiscard,
    ) -> Result<bool, EngineError> {
        if discard.current > discard.choices.len() || discard.selections.len() != discard.current {
            return Err(EngineError::Illegal(
                "player-set discard accepted prefix is misaligned",
            ));
        }
        let original_current = discard.current;
        let mut choices = Vec::with_capacity(discard.choices.len());
        let mut selections = Vec::with_capacity(discard.selections.len());
        for (index, choice) in discard.choices.iter().enumerate() {
            let departed = self
                .state
                .player_idx(choice.player)
                .is_none_or(|player_index| self.state.players[player_index].has_lost);
            if departed {
                continue;
            }
            choices.push(choice.clone());
            if index < original_current {
                selections.push(discard.selections[index].clone());
            }
        }
        let changed = choices.len() != discard.choices.len();
        discard.choices = choices;
        discard.selections = selections;
        discard.current = discard.selections.len();
        Ok(changed)
    }

    /// Retire departed chooser rows without reopening the operation or its accepted live prefix.
    /// Restoration forces a new offer ID even when only the saved outer prompt was interrupted.
    pub(in crate::engine) fn reconcile_pending_player_set_discard_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
        force_reoffer: bool,
    ) -> Result<bool, EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(false);
        };
        let ResolutionContinuation::PlayerSetDiscard { stack, discard } = &pending.continuation
        else {
            return Ok(false);
        };
        let stack = stack.clone();
        let mut discard = discard.clone();
        let changed = self.prune_departed_player_set_discard_rows(&mut discard)?;
        if matches!(
            &discard.completion,
            crate::state::DiscardCompletion::OpponentRound(_)
        ) && !self.opponent_discard_choices_are_current(&discard)
        {
            return Err(EngineError::ProgramInvariant(
                "restored opponent discard hand cohort became stale",
            ));
        }
        if !changed && !force_reoffer {
            return Ok(false);
        }
        if discard.current < discard.choices.len() {
            resolution::zones::park_player_set_discard_choice(self, events, stack, discard);
        } else {
            if !self.player_set_discard_selections_are_current(&discard) {
                return Err(EngineError::Illegal(
                    "staged discard card is stale or no longer legal",
                ));
            }
            self.state.pending_resolution = None;
            if matches!(
                &discard.completion,
                crate::state::DiscardCompletion::OpponentRound(_)
            ) {
                let completed =
                    self.complete_opponent_discard_choices(stack, discard, Vec::new())?;
                events.extend(completed.events);
                return Ok(true);
            }
            let Some(result) = self.apply_player_set_discard(stack.clone(), &discard, events)?
            else {
                return Ok(true);
            };
            let completed =
                self.resume_parked_stack_with_completion(stack, result.into(), Vec::new())?;
            events.extend(completed.events);
        }
        Ok(true)
    }

    /// Commit a fully selected cohort, or park its discard replacements without finishing the tail.
    pub(in crate::engine) fn apply_player_set_discard(
        &mut self,
        mut stack: ParkedStackResolution,
        discard: &PendingPlayerSetDiscard,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<CardResultCohort>, EngineError> {
        let program_discard_outcome = stack.program().map(|_| {
            discard
                .choices
                .iter()
                .enumerate()
                .find(|(_, choice)| choice.optional_exact)
                .map(|(index, _)| {
                    if discard.selections.get(index).is_some_and(Vec::is_empty) {
                        tricerules_card_model::DiscardResultOutcome::Declined
                    } else {
                        tricerules_card_model::DiscardResultOutcome::ChosenToPay
                    }
                })
                .unwrap_or(tricerules_card_model::DiscardResultOutcome::Performed)
        });
        if discard
            .choices
            .iter()
            .zip(&discard.selections)
            .any(|(choice, selection)| {
                !selection.is_empty()
                    && choice.selection_cause(selection) == Some(crate::state::DiscardCause::Effect)
                    && self.has_discard_library_replacement(choice.player)
            })
        {
            if let Some(outcome) = program_discard_outcome {
                stack.record_result_value(crate::state::ProgramValue::DiscardResult(
                    crate::state::ProgramDiscardResult {
                        outcome,
                        batches: Vec::new(),
                        cards: Vec::new(),
                    },
                ));
            }
            let selected = discard
                .choices
                .iter()
                .zip(&discard.selections)
                .flat_map(|(choice, selection)| {
                    selection.iter().map(|oid| {
                        (
                            choice.player,
                            *oid,
                            choice
                                .selection_cause(selection)
                                .expect("validated discard selection"),
                        )
                    })
                })
                .collect();
            let completion = crate::state::DiscardCompletion::PlayerSet {
                outlives_controller: can_preserve_player_set_discard_after_controller_departure(
                    &stack, discard,
                ),
            };
            let batch = self
                .start_discard_replacements_with_completion(stack, selected, false, completion)?;
            events.extend(batch.events);
            return Ok(None);
        }
        let card_name = self
            .registry
            .get(&stack.item.card_id)
            .and_then(|definition| definition.face(stack.item.face_index))
            .map(|face| face.name.to_string())
            .unwrap_or_else(|| stack.item.card_id.clone());
        let mut result = CardResultCohort::default();
        let mut discard_receipts: Vec<(PlayerId, Vec<crate::state::DiscardReceipt>)> = Vec::new();
        let mut typed_cards = Vec::new();
        for (choice, selection) in discard.choices.iter().zip(&discard.selections) {
            for object_id in selection {
                let (entry, discard_receipt) = resolution::zones::perform_discard_action(
                    self,
                    events,
                    choice.player,
                    *object_id,
                    &card_name,
                    choice
                        .selection_cause(selection)
                        .expect("validated discard selection"),
                )?;
                typed_cards.push(self.discard_card_result_entry(&discard_receipt, &entry));
                result.cards.push(entry);
                match discard_receipts
                    .iter_mut()
                    .find(|(player, _)| *player == choice.player)
                {
                    Some((_, receipts)) => receipts.push(discard_receipt),
                    None => discard_receipts.push((choice.player, vec![discard_receipt])),
                }
            }
        }
        let batches = self.fire_discard_batches(discard_receipts, events);
        if let Some(outcome) = program_discard_outcome {
            result.program_discard_result = Some(crate::state::ProgramDiscardResult {
                outcome,
                batches,
                cards: typed_cards,
            });
        }
        Ok(Some(result))
    }
}
