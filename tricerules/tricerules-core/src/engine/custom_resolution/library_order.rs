use super::*;

impl GameEngine {
    /// Apply one step of a private top-library partition. Scry sends the selected cohort to the
    /// library bottom; surveil and bounded looks send it to the graveyard. Every kind shares the
    /// same second interrupt for ordering two or more cards retained on top.
    pub(super) fn finish_library_partition(
        &mut self,
        pending: PendingResolution,
        chosen: &[u32],
    ) -> Result<RuledEventBatch, EngineError> {
        let controller = pending.deciding_player;
        let Some(idx) = self.state.player_idx(controller) else {
            return Err(EngineError::Illegal("library-partition player missing"));
        };
        let mut ev = vec![];
        let (stack, looked_at, candidate_generations, stage, kind) = match &pending.continuation {
            ResolutionContinuation::LibraryPartition {
                stack,
                looked_at,
                candidate_generations,
                stage,
                kind,
            } => (
                stack.clone(),
                looked_at.clone(),
                candidate_generations.clone(),
                *stage,
                *kind,
            ),
            _ => {
                return Err(EngineError::Illegal(
                    "library-partition continuation missing",
                ));
            }
        };

        // Library object ids survive zone changes for relay identity, but the looked-at card is
        // the exact physical incarnation captured when this resolution parked (CR 400.7). Check
        // the still-relevant cohort before any chosen card is moved so a stale answer is atomic.
        let cohort = if stage == PendingLibraryPartitionStage::ChooseDestination {
            looked_at.clone()
        } else {
            pending.presentation.candidates.clone()
        };
        if cohort.iter().any(|object_id| {
            let Some(expected_generation) = candidate_generations
                .iter()
                .find_map(|(candidate, generation)| {
                    (*candidate == *object_id).then_some(generation)
                })
                .copied()
            else {
                return true;
            };
            !(self.state.players[idx].library.contains(object_id)
                && self.state.objects.get(object_id).is_some_and(|object| {
                    object.zone == Zone::Library && object.owner == controller
                })
                && self
                    .state
                    .zone_change_generation
                    .get(object_id)
                    .copied()
                    .unwrap_or(0)
                    == expected_generation)
        }) {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("stale library-partition cohort"));
        }

        let kept_on_top = if stage == PendingLibraryPartitionStage::ChooseDestination {
            let remaining: Vec<ObjectId> = looked_at
                .iter()
                .copied()
                .filter(|oid| !chosen.contains(oid))
                .collect();

            match kind {
                PendingLibraryPartitionKind::Scry => {
                    if !chosen.is_empty() {
                        let names = self.object_names(chosen);
                        self.state.players[idx]
                            .library
                            .retain(|oid| !chosen.contains(oid));
                        for &oid in chosen {
                            self.state.players[idx].library.push_back(oid);
                        }
                        let noun = if chosen.len() == 1 { "card" } else { "cards" };
                        ev.push(ev_log(format!(
                            "P{controller} puts {} {noun} on the bottom of their library.",
                            chosen.len()
                        )));
                        ev.push(ev_log_private(
                            format!("P{controller} bottoms {}.", names.join(", ")),
                            controller,
                        ));
                    } else {
                        ev.push(ev_log(format!(
                            "P{controller} keeps every scried card on top."
                        )));
                    }
                }
                PendingLibraryPartitionKind::Surveil | PendingLibraryPartitionKind::Look => {
                    if !chosen.is_empty() {
                        let names = self.object_names(chosen);
                        for &oid in chosen {
                            let owner = self
                                .state
                                .objects
                                .get(&oid)
                                .map(|object| object.owner)
                                .ok_or(EngineError::Illegal("library candidate missing"))?;
                            let source_library_position = self.state.players[idx]
                                .library
                                .iter()
                                .position(|candidate| *candidate == oid)
                                .ok_or(EngineError::Illegal(
                                    "library candidate no longer in library",
                                ))?
                                as u32;
                            move_object_to_zone(
                                &mut self.state,
                                self.registry,
                                oid,
                                Zone::Graveyard,
                                None,
                            )?;
                            ev.push(permanent_moved_event_with_library_position(
                                &self.state,
                                oid,
                                owner,
                                rv1::permanent_moved::Destination::Graveyard,
                                source_library_position,
                            ));
                        }
                        let noun = if chosen.len() == 1 { "card" } else { "cards" };
                        ev.push(ev_log(format!(
                            "P{controller} puts {} {noun} into their graveyard.",
                            chosen.len()
                        )));
                        ev.push(ev_log_private(
                            format!(
                                "P{controller} puts {} into their graveyard.",
                                names.join(", ")
                            ),
                            controller,
                        ));
                    } else {
                        ev.push(ev_log(format!(
                            "P{controller} keeps every looked-at card on top."
                        )));
                    }
                }
            }

            if remaining.len() > 1 {
                return self.park_library_partition_ordering(pending, remaining, ev);
            }
            remaining.len()
        } else {
            self.state.players[idx]
                .library
                .retain(|oid| !chosen.contains(oid));
            for &oid in chosen {
                self.state.players[idx].library.push_front(oid);
            }
            ev.push(ev_log(format!(
                "P{controller} orders {} cards on top of their library.",
                chosen.len()
            )));
            ev.push(ev_log_private(
                format!(
                    "P{controller} puts {} back on top, in that order.",
                    self.object_names(chosen).join(", ")
                ),
                controller,
            ));
            chosen.len()
        };

        self.complete_library_partition(stack, controller, kind, kept_on_top as u32, ev)
    }

    fn park_library_partition_ordering(
        &mut self,
        pending: PendingResolution,
        remaining: Vec<ObjectId>,
        mut ev: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let mut pending = pending;
        let controller = pending.deciding_player;
        let source_object_id = pending.presentation.source_object_id;
        let n = remaining.len() as u32;
        let (candidate_card_ids, candidate_names) =
            super::resolution::candidate_identities(self, &remaining);
        let kind = match &pending.continuation {
            ResolutionContinuation::LibraryPartition { kind, .. } => *kind,
            _ => unreachable!("validated library-partition continuation"),
        };
        let label = match kind {
            PendingLibraryPartitionKind::Scry => "Scry",
            PendingLibraryPartitionKind::Surveil => "Surveil",
            PendingLibraryPartitionKind::Look => "Look",
        };
        let prompt = format!(
            "{label}: click the {n} cards staying on top in order — the last one you click is the \
             next card you draw."
        );
        let choice_kind = match kind {
            PendingLibraryPartitionKind::Scry => rv1::ChoiceKind::LibraryTop,
            PendingLibraryPartitionKind::Surveil | PendingLibraryPartitionKind::Look => {
                rv1::ChoiceKind::LibraryLook
            }
        };
        ev.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 0,
                    accepted_permanent_selections: Vec::new(),
                    candidate_token_identities: Vec::new(),
                    candidate_player_ids: Vec::new(),
                    deciding_player_id: controller,
                    source_object_id,
                    prompt_text: prompt.clone(),
                    choice_kind: choice_kind as i32,
                    candidate_object_ids: remaining.clone(),
                    candidate_card_ids,
                    candidate_names,
                    min: n,
                    max: n,
                    ordered: true,
                    unique_names: false,
                    candidate_server_card_ids: Vec::new(),
                    candidate_selectable: match kind {
                        PendingLibraryPartitionKind::Scry => Vec::new(),
                        PendingLibraryPartitionKind::Surveil
                        | PendingLibraryPartitionKind::Look => vec![true; n as usize],
                    },
                    public_reveal: None,
                    candidate_source_zones: Vec::new(),
                    ..Default::default()
                },
            )),
        });
        ev.push(ev_log_private(prompt.clone(), controller));
        pending.presentation.candidates = remaining;
        pending.presentation.min = n;
        pending.presentation.max = n;
        pending.presentation.ordered = true;
        pending.presentation.prompt = prompt;
        let ResolutionContinuation::LibraryPartition { stage, .. } = &mut pending.continuation
        else {
            unreachable!("validated library-partition continuation")
        };
        *stage = PendingLibraryPartitionStage::OrderTop;
        self.state.pending_resolution = Some(pending);
        Ok(finish_with_events(self, ev))
    }

    /// A player who leaves while scrying ends that scry; the resolving object's later
    /// instructions still happen (CR 608.2m, 800.4a).
    pub(in crate::engine) fn refresh_library_partition_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let departed = |player: PlayerId| {
            self.state
                .player_idx(player)
                .is_none_or(|index| self.state.players[index].has_lost)
        };
        let Some(pending) = &self.state.pending_resolution else {
            return Ok(());
        };
        let ResolutionContinuation::LibraryPartition { stack, kind, .. } = &pending.continuation
        else {
            return Ok(());
        };
        if !departed(pending.deciding_player) {
            return Ok(());
        }
        let (stack, player, kind) = (stack.clone(), pending.deciding_player, *kind);
        self.state.pending_resolution = None;
        let completed = self.complete_library_partition(stack, player, kind, 0, Vec::new())?;
        events.extend(completed.events);
        Ok(())
    }

    fn complete_library_partition(
        &mut self,
        stack: ParkedStackResolution,
        controller: PlayerId,
        kind: PendingLibraryPartitionKind,
        kept_on_top: u32,
        mut ev: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let mut results = OperationResults::default();
        if kind == PendingLibraryPartitionKind::Surveil {
            results.record_count(
                tricerules_card_model::primitives::CountResultKind::SurveilledCardsKeptOnTop,
                kept_on_top,
            );
            self.fire_triggers(&[GameEvent::Surveilled { player: controller }], &mut ev);
        }
        self.resume_parked_stack_with_completion(stack, results, ev)
    }

    /// Finish either step of a bounded library look. Step 0 moves the selected cohort to hand;
    /// random-order cards finish immediately, while chosen-order cards park one more image-based
    /// ordered pick. Step 1 appends the complete submitted permutation to the library bottom.
    pub(super) fn finish_look_choose_bottom(
        &mut self,
        pending: PendingResolution,
        chosen: &[ObjectId],
    ) -> Result<RuledEventBatch, EngineError> {
        if matches!(
            &pending.continuation,
            ResolutionContinuation::LibraryLook {
                stage: PendingLibraryLookStage::HandGraveyard(_),
                ..
            }
        ) {
            return self.finish_hand_graveyard_partition(pending, chosen);
        }
        let controller = pending.deciding_player;
        let Some(idx) = self.state.player_idx(controller) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("looking player missing"));
        };
        let mut ev = Vec::new();
        let (stack, stage) = match &pending.continuation {
            ResolutionContinuation::LibraryLook {
                stack,
                stage,
                candidates,
            } => {
                if !super::super::library_choices::current(self, controller, candidates) {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal("stale library-look cohort"));
                }
                (stack.clone(), stage.clone())
            }
            _ => return Err(EngineError::Illegal("library-look continuation missing")),
        };

        if let PendingLibraryLookStage::ThassaOracle { devotion_x } = stage {
            let ResolutionContinuation::LibraryLook { candidates, .. } = &pending.continuation
            else {
                unreachable!("validated library-look continuation")
            };
            let looked: Vec<_> = candidates.iter().map(|(oid, _)| *oid).collect();
            let current_top = self.state.players[idx]
                .library
                .iter()
                .take(looked.len())
                .copied()
                .eq(looked.iter().copied());
            if !current_top
                || chosen.len() > 1
                || chosen.iter().any(|object_id| !looked.contains(object_id))
            {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "stale Thassa's Oracle library look or choice",
                ));
            }

            let mut bottom: Vec<_> = looked
                .iter()
                .copied()
                .filter(|object_id| !chosen.contains(object_id))
                .collect();
            shuffle_object_ids_for_current_command(&self.state, controller, &mut bottom);
            let mut reordered = Vec::with_capacity(self.state.players[idx].library.len());
            reordered.extend_from_slice(chosen);
            reordered.extend(
                self.state.players[idx]
                    .library
                    .iter()
                    .skip(looked.len())
                    .copied(),
            );
            reordered.extend(bottom.iter().copied());
            self.state.players[idx].library = reordered.into();

            let selected_name = chosen
                .first()
                .map(|object_id| object_display_name(&self.state, self.registry, *object_id));
            ev.push(ev_log(format!(
                "P{controller} completes a Thassa's Oracle look."
            )));
            ev.push(ev_log_private(
                format!(
                    "P{controller} puts {} on top and randomly bottoms {}.",
                    selected_name.unwrap_or_else(|| "no card".into()),
                    self.object_names(&bottom).join(", ")
                ),
                controller,
            ));
            if devotion_x as usize >= self.state.players[idx].library.len() {
                self.state.outcome = Some(crate::state::GameOutcome::Winner(controller));
            }
            let mut stack = stack;
            stack.record_operation_completion(OperationResults::default());
            return self.resume_parked_stack(stack, ev);
        }

        if let PendingLibraryLookStage::Hideaway {
            looked_at,
            linked_exile_key,
        } = stage.clone()
        {
            let ResolutionContinuation::LibraryLook { candidates, .. } = &pending.continuation
            else {
                unreachable!("validated library-look continuation")
            };
            let current_top = !looked_at.is_empty()
                && looked_at.iter().copied().eq(self.state.players[idx]
                    .library
                    .iter()
                    .take(looked_at.len())
                    .copied());
            let valid_choice = chosen.len() == 1
                && looked_at.contains(&chosen[0])
                && candidates
                    .iter()
                    .any(|(object_id, _)| *object_id == chosen[0]);
            if !current_top || !valid_choice {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("stale Hideaway look or choice"));
            }

            let selected = chosen[0];
            let selected_name = object_display_name(&self.state, self.registry, selected);
            let owner = self
                .state
                .objects
                .get(&selected)
                .map(|object| object.owner)
                .ok_or(EngineError::Illegal("Hideaway selected card is stale"))?;
            let previous_generation = self
                .state
                .zone_change_generation
                .get(&selected)
                .copied()
                .unwrap_or(0);
            // Zone observers can emit public references during the move. Place the presentation
            // boundary before those events, after the move succeeds and its generation is known.
            let mut move_events = Vec::new();
            self.commit_observed_zone_move(selected, Zone::Exile, None, &mut move_events)?;
            let generation = self
                .state
                .zone_change_generation
                .get(&selected)
                .copied()
                .unwrap_or(previous_generation);
            if generation <= previous_generation
                || !self
                    .state
                    .objects
                    .get(&selected)
                    .is_some_and(|object| object.zone == Zone::Exile)
            {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("Hideaway exile did not complete"));
            }
            ev.push(events::ev_presentation_identity_break(selected, generation));
            ev.extend(move_events);
            self.state
                .objects
                .get_mut(&selected)
                .expect("validated Hideaway object")
                .face_down = true;
            self.state
                .linked_exile_records
                .entry(linked_exile_key.clone())
                .or_default()
                .push(crate::state::LinkedExiledObject {
                    object_id: selected,
                    zone_change_generation: generation,
                });
            self.state
                .hideaway_look_permissions
                .entry((linked_exile_key, selected, generation))
                .or_default()
                .insert(controller);
            self.refresh_hideaway_look_permissions();

            let mut bottom = looked_at
                .iter()
                .copied()
                .filter(|object_id| *object_id != selected)
                .collect::<Vec<_>>();
            shuffle_object_ids_for_current_command(&self.state, controller, &mut bottom);
            self.state.players[idx]
                .library
                .retain(|object_id| !bottom.contains(object_id));
            self.state.players[idx]
                .library
                .extend(bottom.iter().copied());
            ev.push(ev_log(format!(
                "P{controller} exiles a card face down and puts {} cards on the bottom of their library in a random order.",
                bottom.len()
            )));
            ev.push(ev_log_private(
                format!("P{controller} exiles {selected_name} face down."),
                controller,
            ));
            ev.push(permanent_moved_event(
                &self.state,
                selected,
                owner,
                rv1::permanent_moved::Destination::Exile,
            ));
            let mut stack = stack;
            stack.record_operation_completion(OperationResults::default());
            return self.resume_parked_stack(stack, ev);
        }

        if let PendingLibraryLookStage::ChooseBattlefield {
            filter,
            max_selected,
            remainder,
            reveal,
        } = &stage
        {
            let ResolutionContinuation::LibraryLook { candidates, .. } = &pending.continuation
            else {
                unreachable!("validated library-look continuation")
            };
            let current_top = !candidates.is_empty()
                && candidates
                    .iter()
                    .map(|(oid, _)| *oid)
                    .eq(self.state.players[idx]
                        .library
                        .iter()
                        .take(candidates.len())
                        .copied())
                && stack.item.controller == controller;
            let legal_accept = chosen.is_empty()
                || (chosen.len() <= *max_selected as usize
                    && chosen.iter().enumerate().all(|(index, oid)| {
                        !chosen[..index].contains(oid)
                            && candidates.iter().any(|(candidate, _)| candidate == oid)
                            && zone_card_matches_filter(
                                &self.state,
                                self.registry,
                                *oid,
                                Some(&ZoneCardFilter {
                                    card_type: Some(*filter),
                                    ..Default::default()
                                }),
                            )
                    }));
            if !current_top || !legal_accept {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "stale battlefield-look top or eligibility",
                ));
            }
            if *reveal && !chosen.is_empty() {
                ev.extend(super::super::reveals::reveal_cards(
                    &self.state,
                    self.registry,
                    chosen,
                    stack.item.id,
                    &object_display_name(&self.state, self.registry, stack.item.id),
                ));
            }
            let entries = chosen
                .iter()
                .map(|&oid| {
                    BattlefieldEntryEvent::new(oid, controller, self.player_life_snapshot())
                })
                .collect();
            let completion = (*remainder
                != tricerules_card_model::primitives::LibraryLookRemainderPolicy::KeepPosition
                || chosen.is_empty())
            .then_some(crate::state::ZoneEntryCompletion::LibraryLookRemainder {
                library_owner: controller,
                looked_refs: candidates.clone(),
                policy: *remainder,
            });
            let label = object_display_name(&self.state, self.registry, stack.item.id);
            let Some(stack) = self.begin_zone_entry_batch(
                stack,
                entries,
                Zone::Library,
                &label,
                completion,
                &mut ev,
            )?
            else {
                return Ok(finish_with_events(self, ev));
            };
            return self.resume_parked_stack(stack, ev);
        }

        if matches!(stage, PendingLibraryLookStage::OrderBottom) {
            self.state.players[idx]
                .library
                .retain(|oid| !chosen.contains(oid));
            for &oid in chosen {
                self.state.players[idx].library.push_back(oid);
            }
            ev.push(ev_log(format!(
                "P{controller} puts {} cards on the bottom of their library.",
                chosen.len()
            )));
            ev.push(ev_log_private(
                format!(
                    "P{controller} bottoms {}.",
                    self.object_names(chosen).join(", ")
                ),
                controller,
            ));
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                ev,
            );
        }

        let PendingLibraryLookStage::ChooseToHand {
            looked_at,
            remainder,
            reveal,
        } = stage
        else {
            unreachable!("order-bottom returned above")
        };
        if let crate::state::PendingHandLookRemainderDisposition::KeepPosition { filter, .. } =
            &remainder
        {
            let exact_top = looked_at.len() == 1
                && matches!(
                    &pending.continuation,
                    ResolutionContinuation::LibraryLook { candidates, .. }
                        if candidates.len() == 1
                            && candidates[0].0 == looked_at[0]
                )
                && self.state.players[idx].library.front() == looked_at.first()
                && stack.item.controller == controller;
            let valid_choice = chosen.is_empty()
                || (chosen.len() == 1
                    && chosen[0] == looked_at[0]
                    && zone_card_matches_filter(
                        &self.state,
                        self.registry,
                        chosen[0],
                        filter.as_ref(),
                    ));
            if !exact_top || !valid_choice {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "stale optional top-library look or choice",
                ));
            }
        }
        if matches!(
            &remainder,
            crate::state::PendingHandLookRemainderDisposition::KeepPosition {
                destination: tricerules_card_model::primitives::LookedTopCardDestination::Exile,
                ..
            }
        ) {
            for &object_id in chosen {
                resolution::zones::exile_library_card_face_up(self, object_id, 0, &mut ev)?;
                ev.push(ev_log(format!(
                    "P{controller} exiles {} from the top of their library.",
                    object_display_name(&self.state, self.registry, object_id)
                )));
            }
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                ev,
            );
        }
        let mut remaining: Vec<ObjectId> = looked_at
            .iter()
            .copied()
            .filter(|oid| !chosen.contains(oid))
            .collect();
        if reveal && !chosen.is_empty() {
            ev.extend(super::super::reveals::reveal_cards(
                &self.state,
                self.registry,
                chosen,
                stack.item.id,
                &object_display_name(&self.state, self.registry, stack.item.id),
            ));
        }
        super::super::library_choices::put_into_hand(self, controller, chosen, reveal, &mut ev)?;

        if matches!(
            &remainder,
            crate::state::PendingHandLookRemainderDisposition::KeepPosition { .. }
        ) {
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                ev,
            );
        }
        let crate::state::PendingHandLookRemainderDisposition::Bottom(bottom_order) = remainder
        else {
            unreachable!("keep-position remainder returned above")
        };

        if bottom_order == LibraryBottomOrder::Unmoved {
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                ev,
            );
        }

        if bottom_order == LibraryBottomOrder::Random {
            shuffle_object_ids_for_current_command(&self.state, controller, &mut remaining);
            self.state.players[idx]
                .library
                .retain(|oid| !remaining.contains(oid));
            for &oid in &remaining {
                self.state.players[idx].library.push_back(oid);
            }
            ev.push(ev_log(format!(
                "P{controller} puts {} cards on the bottom of their library in a random order.",
                remaining.len()
            )));
            // The player knows the looked-at cards, but not their new random library order.
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                ev,
            );
        }

        if remaining.len() <= 1 {
            self.state.players[idx]
                .library
                .retain(|oid| !remaining.contains(oid));
            for &oid in &remaining {
                self.state.players[idx].library.push_back(oid);
            }
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                ev,
            );
        }

        let n = remaining.len() as u32;
        let (candidate_card_ids, candidate_names) =
            super::resolution::candidate_identities(self, &remaining);
        let prompt = format!(
            "Click all {n} remaining card images in bottom order. The last image clicked becomes bottom-most."
        );
        ev.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 0,
                    accepted_permanent_selections: Vec::new(),
                    candidate_token_identities: Vec::new(),
                    candidate_player_ids: Vec::new(),
                    deciding_player_id: controller,
                    source_object_id: pending.presentation.source_object_id,
                    prompt_text: prompt.clone(),
                    choice_kind: rv1::ChoiceKind::LibraryLook as i32,
                    candidate_object_ids: remaining.clone(),
                    candidate_card_ids,
                    candidate_names,
                    min: n,
                    max: n,
                    ordered: true,
                    unique_names: false,
                    candidate_server_card_ids: Vec::new(),
                    candidate_selectable: vec![true; remaining.len()],
                    public_reveal: None,
                    candidate_source_zones: Vec::new(),
                    ..Default::default()
                },
            )),
        });
        let mut pending = pending;
        pending.presentation.candidates = std::mem::take(&mut remaining);
        pending.presentation.min = n;
        pending.presentation.max = n;
        pending.presentation.ordered = true;
        pending.presentation.prompt = prompt;
        let ResolutionContinuation::LibraryLook {
            stage, candidates, ..
        } = &mut pending.continuation
        else {
            unreachable!("validated library-look continuation")
        };
        *stage = PendingLibraryLookStage::OrderBottom;
        candidates.retain(|(oid, _)| !chosen.contains(oid));
        self.state.pending_resolution = Some(pending);
        Ok(finish_with_events(self, ev))
    }
}

#[cfg(test)]
mod library_look_choose_battlefield_tests {
    use super::*;

    #[test]
    fn deploy_private_fixture_preserves_previous_result_and_tail_once_across_all_entry_choices() {
        use tricerules_card_model::primitives::LibraryLookRemainderPolicy as Remainder;
        for (count, remainder) in (0..=2).flat_map(|count| {
            [Remainder::RandomBottom, Remainder::Hand].map(|remainder| (count, remainder))
        }) {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                90_210,
                &[0, 1],
                20,
                None,
                true,
            )
            .unwrap();
            engine.state.turn_step = TurnStep::Main1;
            battlefield_card(&mut engine, "orb_of_dreams");
            battlefield_card(&mut engine, "orb_of_dreams");
            let first = library_card(&mut engine, "jace_beleren");
            let second = library_card(&mut engine, "chandra,_novice_pyromancer");
            let rest = library_card(&mut engine, "forest");
            let looked = [first, second, rest];
            engine.state.players[0]
                .library
                .retain(|oid| !looked.contains(oid));
            for &oid in looked.iter().rev() {
                engine.state.players[0].library.push_front(oid);
            }
            let tail = super::super::synthetic_mill_receipt_gain_life_tail();
            let mut item = test_stack_item();
            item.card_id = "deploy_the_gatewatch".into();
            item.is_triggered = true;
            item.ability_text = Some("private Deploy continuation fixture".into());
            let mut ability = engine
                .registry
                .get("into_the_wilds")
                .unwrap()
                .primary_face()
                .triggered_abilities[0]
                .clone();
            ability.effect = vec![
                SpellEffectKind::LookChooseBattlefield {
                    count: 7,
                    filter: tricerules_card_model::primitives::CardTypeFilter::Planeswalker,
                    max_selected: 2,
                    remainder,
                    reveal: false,
                },
                tail,
            ];
            item.triggered_ability = Some(ability);
            let mut results = crate::state::OperationResults::default();
            results
                .record_cards([crate::state::CardResultEntry {
                    action: tricerules_card_model::primitives::CardResultAction::Mill,
                    affected_player: 0,
                    object_id: rest,
                    zone_change_generation: 0,
                    matched_card_types: vec![CardTypeFilter::BasicLand],
                    designations: Vec::new(),
                    provenance: crate::state::CardResultProvenance::ActionFacts,
                }])
                .expect("typed fixture facts");
            let stack = ParkedStackResolution::for_flat_effects(item, Some(1), results);
            engine.state.pending_resolution = Some(PendingResolution {
                resolution_prompt_id: crate::state::ResolutionPromptId::UNASSIGNED,
                resolution_prompt_semantics: None,

                deciding_player: 0,
                presentation: PendingResolutionPresentation {
                    source_object_id: 90_001,
                    candidates: vec![first, second],
                    min: 0,
                    max: 2,
                    ordered: false,
                    unique_names: false,
                    prompt: "fixture".into(),
                    choice_kind: custom::ChoiceKind::LibraryLook,
                },
                continuation: ResolutionContinuation::LibraryLook {
                    stack,
                    stage: PendingLibraryLookStage::ChooseBattlefield {
                        filter: tricerules_card_model::primitives::CardTypeFilter::Planeswalker,
                        max_selected: 2,
                        remainder,
                        reveal: false,
                    },
                    candidates: looked.iter().map(|&oid| (oid, 0)).collect(),
                },
            });
            let selected = [first, second][..count].to_vec();
            let mut batches = vec![engine
                .submit_resolution_choice(
                    0,
                    &rv1::SubmitResolutionChoice {
                        chosen_object_ids: selected.clone(),
                        ..Default::default()
                    },
                )
                .unwrap()];
            for _ in 0..10 {
                let Some(pending) = engine.state.pending_resolution.as_ref() else {
                    break;
                };
                assert_eq!(
                    engine.state.players[0].life, 20,
                    "tail waits for entry and bottom completion"
                );
                assert!(looked
                    .iter()
                    .all(|oid| engine.state.objects[oid].zone == Zone::Library));
                let chosen =
                    if pending.presentation.choice_kind == custom::ChoiceKind::ReplacementEffect {
                        vec![pending.presentation.candidates[0]]
                    } else {
                        assert_eq!(
                            pending.presentation.choice_kind,
                            custom::ChoiceKind::SimultaneousEntryOrder
                        );
                        pending.presentation.candidates.clone()
                    };
                batches.push(
                    engine
                        .submit_resolution_choice(
                            0,
                            &rv1::SubmitResolutionChoice {
                                chosen_object_ids: chosen,
                                ..Default::default()
                            },
                        )
                        .unwrap(),
                );
            }
            assert!(engine.state.pending_resolution.is_none());
            assert_eq!(engine.state.players[0].life, 21);
            for oid in selected {
                assert_eq!(engine.state.objects[&oid].zone, Zone::Battlefield);
                assert!(engine.state.objects[&oid].tapped);
            }
            let rest_count = 3 - count;
            let random_bottoms = batches.iter().flat_map(|batch| &batch.events).filter(|event| matches!(&event.ev, Some(rv1::ruled_event::Ev::Log(log)) if log.text.contains("in a random order"))).count();
            if remainder == Remainder::Hand {
                assert!(engine.state.players[0].hand.ends_with(&looked[count..]));
                assert_eq!(random_bottoms, 0);
            } else {
                assert!(
                    engine.state.players[0]
                        .library
                        .iter()
                        .rev()
                        .take(rest_count)
                        .any(|oid| *oid == rest),
                    "the remainder is bottomed before the saved tail finishes"
                );
                assert_eq!(random_bottoms, 1);
            }
            assert!(engine.state.stack.is_empty());
        }
    }
    fn library_card(engine: &mut GameEngine, card_id: &str) -> ObjectId {
        let player = &mut engine.state.players[0];
        let object_id = player.hand.pop().expect("fixture card in hand");
        let object = engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("fixture object");
        object.card_id = card_id.to_string();
        object.zone = Zone::Library;
        player.library.push_back(object_id);
        object_id
    }

    fn battlefield_card(engine: &mut GameEngine, card_id: &str) -> ObjectId {
        let player = &mut engine.state.players[0];
        let object_id = player.hand.pop().expect("fixture card in hand");
        let object = engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("fixture object");
        object.card_id = card_id.to_string();
        object.zone = Zone::Battlefield;
        player.battlefield.push(object_id);
        object_id
    }

    fn test_stack_item() -> StackItem {
        StackItem {
            phyrexian_symbols_paid_with_life: 0,
            prototyped: false,
            mana_spent_to_cast: Default::default(),
            id: 90_001,
            controller: 0,
            card_id: "cultivate".into(),
            targets: Vec::new(),
            ability_text: None,
            source_permanent_id: None,
            source_owner: Some(0),
            source_zone_change: 0,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: None,
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: false,
            is_copy: false,
            face_index: 0,
            cast_method: SpellCastMethod::Normal,
            returned_attacker_assignment: None,
            chosen_x: 0,
            chosen_modes: Vec::new(),
            cast_cost_receipts: Vec::new(),
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: Some(0),
            payment_result: Default::default(),
            exiled_cohorts: Default::default(),
            copy_exceptions: Vec::new(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: Default::default(),
        }
    }

    #[test]
    fn optional_land_entry_preserves_saved_previous_result_and_runs_tail_once() {
        for accept in [false, true] {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                90_200,
                &[0, 1],
                20,
                None,
                true,
            )
            .unwrap();
            engine.state.turn_step = TurnStep::Upkeep;
            battlefield_card(&mut engine, "orb_of_dreams");
            battlefield_card(&mut engine, "orb_of_dreams");
            let forest = library_card(&mut engine, "forest");
            engine.state.players[0].library.retain(|id| *id != forest);
            engine.state.players[0].library.push_front(forest);
            let tail = super::super::synthetic_mill_receipt_gain_life_tail();
            let mut item = test_stack_item();
            item.card_id = "into_the_wilds".into();
            item.is_triggered = true;
            item.ability_text = Some("private look plus sentinel".into());
            let mut ability = engine
                .registry
                .get("into_the_wilds")
                .unwrap()
                .primary_face()
                .triggered_abilities[0]
                .clone();
            ability.effect = vec![
                SpellEffectKind::LookChooseBattlefield {
                    count: 1,
                    filter: tricerules_card_model::primitives::CardTypeFilter::Land,
                    max_selected: 1,
                    remainder:
                        tricerules_card_model::primitives::LibraryLookRemainderPolicy::KeepPosition,
                    reveal: false,
                },
                tail,
            ];
            item.triggered_ability = Some(ability);
            let mut results = crate::state::OperationResults::default();
            results
                .record_cards([crate::state::CardResultEntry {
                    action: tricerules_card_model::primitives::CardResultAction::Mill,
                    affected_player: 0,
                    object_id: forest,
                    zone_change_generation: 0,
                    matched_card_types: vec![CardTypeFilter::BasicLand],
                    designations: Vec::new(),
                    provenance: crate::state::CardResultProvenance::ActionFacts,
                }])
                .expect("typed fixture facts");
            let stack = ParkedStackResolution::for_flat_effects(item, Some(1), results);
            engine.state.pending_resolution = Some(PendingResolution {
                resolution_prompt_id: crate::state::ResolutionPromptId::UNASSIGNED,
                resolution_prompt_semantics: None,

                deciding_player: 0,
                presentation: PendingResolutionPresentation {
                    source_object_id: 90_001,
                    candidates: vec![forest],
                    min: 0,
                    max: 1,
                    ordered: false,
                    unique_names: false,
                    prompt: "look".into(),
                    choice_kind: custom::ChoiceKind::LibraryLook,
                },
                continuation: ResolutionContinuation::LibraryLook {
                    stack,
                    stage: PendingLibraryLookStage::ChooseBattlefield {
                        filter: tricerules_card_model::primitives::CardTypeFilter::Land,
                        max_selected: 1,
                        remainder:
                            tricerules_card_model::primitives::LibraryLookRemainderPolicy::KeepPosition,
                        reveal: false,
                    },
                    candidates: vec![(forest, 0)],
                },
            });
            let selected = if accept { vec![forest] } else { Vec::new() };
            let mut batches = vec![engine
                .submit_resolution_choice(
                    0,
                    &rv1::SubmitResolutionChoice {
                        chosen_object_ids: selected,
                        ..Default::default()
                    },
                )
                .unwrap()];
            if accept {
                let pending = engine
                    .state
                    .pending_resolution
                    .as_ref()
                    .expect("entry replacement pauses");
                assert_eq!(
                    pending.presentation.choice_kind,
                    custom::ChoiceKind::ReplacementEffect
                );
                assert_eq!(
                    engine.state.players[0].life, 20,
                    "tail waits for accepted entry"
                );
                assert_eq!(engine.state.objects[&forest].zone, Zone::Library);
                let chosen = pending.presentation.candidates[0];
                batches.push(
                    engine
                        .submit_resolution_choice(
                            0,
                            &rv1::SubmitResolutionChoice {
                                chosen_object_ids: vec![chosen],
                                ..Default::default()
                            },
                        )
                        .unwrap(),
                );
                assert_eq!(engine.state.objects[&forest].zone, Zone::Battlefield);
                assert!(engine.state.objects[&forest].tapped);
                assert_eq!(engine.state.zone_change_generation[&forest], 1);
            } else {
                assert_eq!(engine.state.players[0].library.front(), Some(&forest));
                assert_eq!(
                    engine
                        .state
                        .zone_change_generation
                        .get(&forest)
                        .copied()
                        .unwrap_or(0),
                    0
                );
            }
            assert!(engine.state.pending_resolution.is_none());
            assert_eq!(
                engine.state.players[0].life, 21,
                "saved result admits tail exactly once"
            );
            assert!(!batches.iter().flat_map(|batch| &batch.events).any(|event|
                matches!(&event.ev, Some(rv1::ruled_event::Ev::Log(log)) if log.text.contains("shuffles"))));
            assert!(engine.state.stack.is_empty());
        }
    }

    #[test]
    fn prompt_ids_retain_only_same_offers_and_refresh_on_new_offer_or_incarnation_change() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_211,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let forest = library_card(&mut engine, "forest");
        let stack = ParkedStackResolution::dedicated(test_stack_item());
        engine.state.pending_resolution = Some(PendingResolution {
            deciding_player: 0,
            presentation: PendingResolutionPresentation {
                source_object_id: stack.item.id,
                candidates: Vec::new(),
                min: 0,
                max: 0,
                ordered: false,
                unique_names: false,
                prompt: "Choose zero or more cards.".into(),
                choice_kind: custom::ChoiceKind::LibraryLook,
            },
            continuation: ResolutionContinuation::LibraryLook {
                stack,
                stage: PendingLibraryLookStage::ChooseBattlefield {
                    filter: tricerules_card_model::primitives::CardTypeFilter::Land,
                    max_selected: 1,
                    remainder:
                        tricerules_card_model::primitives::LibraryLookRemainderPolicy::KeepPosition,
                    reveal: false,
                },
                candidates: Vec::new(),
            },
            resolution_prompt_id: crate::state::ResolutionPromptId::UNASSIGNED,
            resolution_prompt_semantics: None,
        });

        let make_events = |candidate_object_ids: Vec<ObjectId>, max: u32| {
            vec![RuledEvent {
                ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                    rv1::ResolutionChoiceRequired {
                        deciding_player_id: 0,
                        source_object_id: 90_001,
                        prompt_text: "Choose zero or more cards.".into(),
                        choice_kind: rv1::ChoiceKind::LibraryLook as i32,
                        candidate_object_ids,
                        min: 0,
                        max,
                        ..Default::default()
                    },
                )),
            }]
        };
        let prompt_id = |events: &[RuledEvent]| match events[0].ev.as_ref().unwrap() {
            rv1::ruled_event::Ev::ResolutionChoiceRequired(choice) => choice.resolution_prompt_id,
            _ => unreachable!(),
        };

        let mut first_offer = make_events(Vec::new(), 0);
        engine
            .publish_resolution_prompt_ids(&mut first_offer)
            .unwrap();
        let first_id = prompt_id(&first_offer);
        assert_ne!(first_id, 0);

        let mut same_offer = make_events(Vec::new(), 0);
        engine
            .publish_resolution_prompt_ids(&mut same_offer)
            .unwrap();
        assert_eq!(prompt_id(&same_offer), first_id);

        let pending = engine.state.pending_resolution.as_mut().unwrap();
        pending.resolution_prompt_id = crate::state::ResolutionPromptId::UNASSIGNED;
        pending.resolution_prompt_semantics = None;
        let mut identical_new_offer = make_events(Vec::new(), 0);
        engine
            .publish_resolution_prompt_ids(&mut identical_new_offer)
            .unwrap();
        let second_id = prompt_id(&identical_new_offer);
        assert!(
            second_id > first_id,
            "new identical prompt receives a fresh ID"
        );

        let candidate_generation = engine
            .state
            .zone_change_generation
            .get(&forest)
            .copied()
            .unwrap_or(0);
        let pending = engine.state.pending_resolution.as_mut().unwrap();
        pending.presentation.candidates = vec![forest];
        pending.presentation.max = 1;
        let ResolutionContinuation::LibraryLook { candidates, .. } = &mut pending.continuation
        else {
            unreachable!()
        };
        *candidates = vec![(forest, candidate_generation)];
        pending.resolution_prompt_id = crate::state::ResolutionPromptId::UNASSIGNED;
        pending.resolution_prompt_semantics = None;

        let mut candidate_offer = make_events(vec![forest], 1);
        engine
            .publish_resolution_prompt_ids(&mut candidate_offer)
            .unwrap();
        let candidate_id = prompt_id(&candidate_offer);
        *engine
            .state
            .zone_change_generation
            .entry(forest)
            .or_default() += 1;
        let mut changed_incarnation = make_events(vec![forest], 1);
        engine
            .publish_resolution_prompt_ids(&mut changed_incarnation)
            .unwrap();
        assert!(
            prompt_id(&changed_incarnation) > candidate_id,
            "a changed candidate incarnation receives a fresh ID"
        );

        engine.state.next_resolution_prompt_id.insert(0, u64::MAX);
        *engine
            .state
            .zone_change_generation
            .entry(forest)
            .or_default() += 1;
        let changed_state_before_publish = format!("{:?}", engine.state);
        let mut overflow_offer = make_events(vec![forest], 1);
        assert!(engine
            .publish_resolution_prompt_ids(&mut overflow_offer)
            .is_err());
        assert_eq!(format!("{:?}", engine.state), changed_state_before_publish);
    }

    #[test]
    fn retiring_a_transient_offer_preserves_its_public_reveal_payload() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_213,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let reveal = rv1::CardsRevealed {
            zone_owner_player_id: 1,
            source_zone: rv1::ChoiceCandidateSourceZone::Hand as i32,
            cards: vec![rv1::RevealedCard {
                object_id: 12,
                zone_change_generation: 3,
                card_id: "island".into(),
                card_name: "Island".into(),
            }],
            reveal_id: "event:7:2".into(),
            source_object_id: 90_001,
            source_description: "Transient public choice".into(),
            source_zone_change_generation: None,
        };
        let mut events = vec![RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 17,
                    public_reveal: Some(reveal.clone()),
                    ..Default::default()
                },
            )),
        }];

        engine
            .publish_resolution_prompt_ids(&mut events)
            .expect("a transient offer can be retired without an active continuation");

        let Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice)) = events[0].ev.as_ref()
        else {
            panic!("publisher preserves the transient choice event");
        };
        assert_eq!(choice.resolution_prompt_id, 0);
        assert_eq!(choice.public_reveal.as_ref(), Some(&reveal));
    }

    #[test]
    fn prompt_id_overflow_rolls_back_the_whole_resolving_command() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_212,
            &[0, 1],
            20,
            Some(vec![
                vec!["brainstorm".into(); 30],
                vec!["forest".into(); 30],
            ]),
            true,
        )
        .unwrap();
        for _ in 0..4 {
            let player = engine.state.priority_player_id();
            engine
                .apply_scenario_command(
                    player,
                    &RuledCommand {
                        cmd: Some(rv1::ruled_command::Cmd::PassPriority(
                            rv1::PassPriority::default(),
                        )),
                    },
                )
                .unwrap();
        }
        assert_eq!(engine.state.turn_step, TurnStep::Main1);
        assert_eq!(engine.state.active_player_id(), 0);
        engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
        let spell_index = engine.state.players[0]
            .hand
            .iter()
            .position(|object_id| engine.state.objects[object_id].card_id == "brainstorm")
            .expect("Brainstorm in opening hand");
        engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                        cast_method: rv1::CastMethod::Normal as i32,
                        source: Some(rv1::CastSource {
                            location: Some(rv1::cast_source::Location::HandIndex(
                                spell_index as u32,
                            )),
                            ..Default::default()
                        }),
                        ..Default::default()
                    })),
                },
            )
            .expect("cast Brainstorm");
        let first_pass = engine.state.priority_player_id();
        engine
            .apply_scenario_command(
                first_pass,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::PassPriority(
                        rv1::PassPriority::default(),
                    )),
                },
            )
            .expect("first player passes");
        engine.state.next_resolution_prompt_id.insert(0, u64::MAX);

        let resolving_player = engine.state.priority_player_id();
        let before_rejected_resolution = format!("{:?}", engine.state);
        let allocator_before_rejection = engine.state.next_resolution_prompt_id.clone();
        let command_index_before_rejection = engine.state.command_index;
        let error = engine
            .apply_scenario_command(
                resolving_player,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::PassPriority(
                        rv1::PassPriority::default(),
                    )),
                },
            )
            .expect_err("the resolving offer cannot allocate beyond u64::MAX");
        assert!(matches!(
            error,
            EngineError::ProgramInvariant("resolution prompt ID space exhausted")
        ));
        assert_eq!(format!("{:?}", engine.state), before_rejected_resolution);
        assert_eq!(
            engine.state.next_resolution_prompt_id,
            allocator_before_rejection
        );
        assert_eq!(engine.state.command_index, command_index_before_rejection);
        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(engine.state.stack.len(), 1);
    }
}
