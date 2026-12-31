use super::super::targeting::{ability_mode_program, x_target_group_indices};
use super::*;

type CopyTargetData<'a> = (
    &'a [SpellEffectKind],
    Option<&'a tricerules_card_model::primitives::TargetingDef>,
    Option<&'a tricerules_card_model::primitives::CompiledProgram>,
);

impl GameEngine {
    /// Reconcile a begun Program's pending ability copy only after departed objects and control
    /// effects have been removed. An unavailable copy never reaches the stack; its exact parent
    /// still finishes. A surviving chooser gets fresh offers and keeps every valid changed prefix.
    pub(in crate::engine) fn refresh_target_choice_after_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        if self.refresh_change_target_after_departure(events)? {
            return Ok(true);
        }
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(false);
        };
        let ResolutionContinuation::CopyTargets { progress, .. } = &pending.continuation else {
            return Ok(false);
        };
        if progress.parent.is_none() {
            return Ok(false);
        }
        let mut progress = progress.clone();
        if progress.selected_targets.len() != progress.cursor
            || progress.cursor >= progress.occurrences.len()
        {
            return Err(EngineError::ProgramInvariant(
                "copy target progress is inconsistent",
            ));
        }
        let controller_left = self
            .state
            .player_idx(progress.stack.item.controller)
            .is_none_or(|index| self.state.players[index].has_lost);
        if controller_left {
            // One copying effect makes every copy in the queue, all under its controller.
            // Fail closed if another producer ever queues a surviving player's copy here.
            if progress.remaining.iter().any(|copy| {
                self.state
                    .player_idx(copy.item.controller)
                    .is_some_and(|index| !self.state.players[index].has_lost)
            }) {
                return Err(EngineError::ProgramInvariant(
                    "copy queue contains a surviving controller",
                ));
            }
            // Suspend the whole transaction under an independently owed observer return. This
            // preserves both the parent's prior result and the distinct resultless completion;
            // restoration re-enters this reconciliation after that return has finished.
            if self.drain_immediate_observer_actions(None, events)? {
                return Ok(true);
            }
            self.state.pending_resolution = None;
            self.discard_prospective_copy(progress.stack.item.id);
            for copy in &progress.remaining {
                self.discard_prospective_copy(copy.item.id);
            }
            let parent = *progress.parent.take().expect("parent was checked above");
            let completed = self.resume_parked_stack_with_completion(
                parent,
                OperationResults::default(),
                std::mem::take(events),
            )?;
            *events = completed.events;
            return Ok(true);
        }

        let invalid_changed_prefix = progress
            .selected_targets
            .iter()
            .zip(&progress.occurrences)
            .any(|(target, occurrence)| {
                !same_copy_target_identity(target, &occurrence.original)
                    && self
                        .validate_copy_target_occurrence(&progress.stack.item, occurrence, target)
                        .is_err()
            });
        if invalid_changed_prefix {
            progress.cursor = 0;
            progress.selected_targets.clear();
        }
        // The previous offer can contain departed objects even if its accepted prefix is valid.
        self.state.pending_resolution = None;
        self.publish_copy_target_occurrence(progress, events)?;
        Ok(true)
    }

    /// Queue target selection for copied spells one at a time. Every copy gets its own CR
    /// 707.10c choice, and the next prompt is installed before target-chosen triggers are fired so
    /// priority cannot appear between copies.
    pub(in crate::engine) fn begin_copy_target_choices(
        &mut self,
        copies: Vec<ParkedStackResolution>,
        copy_source_object_id: ObjectId,
        parent: Option<Box<ParkedStackResolution>>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let mut copies = copies.into_iter();
        let Some(stack) = copies.next() else {
            return Ok(());
        };
        let occurrences = copy_target_occurrences(&stack.item);
        if occurrences.is_empty() {
            return Err(EngineError::ProgramInvariant(
                "copy target choice was queued without target occurrences",
            ));
        }
        self.publish_copy_target_occurrence(
            CopyTargetChoiceProgress {
                stack,
                parent,
                copy_source_object_id,
                remaining: copies.collect(),
                occurrences,
                cursor: 0,
                selected_targets: Vec::new(),
            },
            events,
        )
    }

    fn publish_copy_target_occurrence(
        &mut self,
        progress: CopyTargetChoiceProgress,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let occurrence =
            progress
                .occurrences
                .get(progress.cursor)
                .ok_or(EngineError::ProgramInvariant(
                    "copy target occurrence cursor is out of range",
                ))?;
        let resolving = progress.parent.as_ref().map(|parent| &parent.item);
        let (object_offers, offered_players) = self
            .with_resolving_item_on_stack(resolving, |engine| {
                engine.target_offers(&progress.stack.item, occurrence)
            })?;
        let (candidates, candidate_card_ids, candidate_names) =
            self.target_offer_candidates(&object_offers);
        let copied_name = if progress.stack.item.ability_text.is_some() {
            self.state
                .stack_presentations
                .get(&progress.stack.item.id)
                .and_then(|presentation| presentation.source_label.clone())
                .unwrap_or_else(|| "Ability".to_string())
        } else {
            self.registry
                .get(&progress.stack.item.card_id)
                .and_then(|definition| definition.face(progress.stack.item.face_index))
                .map(|face| face.name.to_string())
                .unwrap_or_else(|| progress.stack.item.card_id.clone())
        };
        let mode_label = progress
            .occurrences
            .get(progress.cursor)
            .and_then(|occurrence| occurrence.mode_position)
            .and_then(|position| {
                let mode_id = &progress.stack.item.chosen_modes.get(position)?.mode_id;
                let fallback = if progress.stack.item.ability_text.is_some() {
                    let modal = progress.stack.item.ability_modal()?;
                    let mode = modal.mode_by_id(mode_id)?;
                    mode_fallback(
                        progress
                            .stack
                            .item
                            .ability_text
                            .as_deref()
                            .unwrap_or("Ability"),
                        &mode.mode_id,
                    )
                } else {
                    let face = self
                        .registry
                        .get(&progress.stack.item.card_id)?
                        .face(progress.stack.item.face_index)?;
                    let modal = face.modal_spell.as_ref()?;
                    let mode = modal.mode_by_id(mode_id)?;
                    mode_fallback(&face.name, &mode.mode_id)
                };
                self.state
                    .stack_presentations
                    .get(&progress.stack.item.id)?
                    .chosen_modes
                    .get(position)
                    .map(|presentation| presentation.fallback_text.as_str())
                    .filter(|label| !label.trim().is_empty() && *label != fallback)
                    .map(str::to_owned)
            })
            .map(|label| format!(" for {label}"))
            .unwrap_or_default();
        let prompt = format!(
            "Target {} of {}{} for {copied_name} (copy): choose a new target or keep the original",
            progress.cursor + 1,
            progress.occurrences.len(),
            mode_label
        );
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    deciding_player_id: progress.stack.item.controller,
                    source_object_id: progress.stack.item.id,
                    prompt_text: prompt.clone(),
                    choice_kind: custom::ChoiceKind::TargetObjects as i32,
                    candidate_object_ids: candidates.clone(),
                    candidate_card_ids,
                    candidate_names,
                    candidate_player_ids: offered_players.clone(),
                    min: 0,
                    max: 1,
                    ..Default::default()
                },
            )),
        });
        events.push(ev_log(prompt.clone()));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            progress.stack.item.controller,
            PendingResolutionPresentation {
                source_object_id: progress.stack.item.id,
                candidates,
                min: 0,
                max: 1,
                ordered: false,
                prompt,
                choice_kind: custom::ChoiceKind::TargetObjects,
                unique_names: false,
            },
            ResolutionContinuation::CopyTargets {
                progress,
                offered_objects: object_offers,
                offered_players,
            },
        ));
        Ok(())
    }

    /// The targets one occurrence of `item` may legally be given now, by its own controller.
    pub(super) fn target_offers(
        &self,
        item: &StackItem,
        occurrence: &CopyTargetOccurrence,
    ) -> Result<(Vec<CopyTargetObjectOffer>, Vec<PlayerId>), EngineError> {
        let group = self.copy_target_group(item, occurrence)?;
        let mut offers = Vec::new();
        for (ids, kind) in [
            (&group.valid_permanent_ids, rv1::TargetRefKind::Permanent),
            (&group.valid_stack_ids, rv1::TargetRefKind::Stack),
            (&group.valid_graveyard_ids, rv1::TargetRefKind::Graveyard),
            (&group.valid_exile_ids, rv1::TargetRefKind::Exile),
        ] {
            for &object_id in ids {
                offers.push(CopyTargetObjectOffer {
                    object_id,
                    kind: kind as i32,
                    zone_change_generation: self.target_offer_generation(object_id),
                });
            }
        }
        offers.sort_by_key(|offer| offer.object_id);
        offers.dedup_by_key(|offer| offer.object_id);
        let mut players = self
            .state
            .players
            .iter()
            .filter(|player| {
                !player.has_lost && group.valid_player_ids.contains(&(player.id as u32))
            })
            .map(|player| player.id)
            .collect::<Vec<_>>();
        players.sort_unstable();
        Ok((offers, players))
    }

    /// The card incarnation behind an offered object. Abilities and spell copies have none.
    pub(super) fn target_offer_generation(&self, object_id: ObjectId) -> Option<u64> {
        self.state.objects.contains_key(&object_id).then(|| {
            self.state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0)
        })
    }

    /// Parallel object ids, card ids and names for a published target choice.
    pub(super) fn target_offer_candidates(
        &self,
        offers: &[CopyTargetObjectOffer],
    ) -> (Vec<ObjectId>, Vec<String>, Vec<String>) {
        let ids = offers
            .iter()
            .map(|offer| offer.object_id)
            .collect::<Vec<_>>();
        let card_ids = ids
            .iter()
            .map(|object_id| {
                self.state
                    .objects
                    .get(object_id)
                    .map(|object| object.card_id.clone())
                    .unwrap_or_default()
            })
            .collect();
        let names = ids
            .iter()
            .map(|object_id| {
                self.state
                    .objects
                    .get(object_id)
                    .and_then(|object| self.registry.get(&object.card_id))
                    .map(|definition| definition.name.clone())
                    .unwrap_or_else(|| "[object]".to_string())
            })
            .collect();
        (ids, card_ids, names)
    }

    fn copy_target_data<'a>(
        &'a self,
        item: &'a StackItem,
        mode_position: Option<usize>,
    ) -> Result<CopyTargetData<'a>, EngineError> {
        let mode_id = mode_position
            .map(|position| {
                item.chosen_modes
                    .get(position)
                    .map(|chosen| &chosen.mode_id)
                    .ok_or(EngineError::ProgramInvariant(
                        "copy target occurrence references an unknown chosen mode",
                    ))
            })
            .transpose()?;
        if item.ability_text.is_some() {
            let owner = item.ability_program_owner();
            if let Some(mode_id) = mode_id {
                let mode = item
                    .ability_modal()
                    .and_then(|modal| modal.mode_by_id(mode_id))
                    .ok_or(EngineError::Illegal("copied ability mode no longer exists"))?;
                let program = owner.as_ref().and_then(|owner| match owner {
                    tricerules_card_model::ProgramOwnerId::Ability(definition) => {
                        ability_mode_program(self, definition, mode_id)
                    }
                    _ => None,
                });
                return Ok((&mode.effects, mode.targeting.as_ref(), program));
            }
            let (effects, targeting) = item
                .triggered_ability
                .as_ref()
                .map(|ability| (&ability.effect, ability.targeting.as_ref()))
                .or_else(|| {
                    item.activated_ability
                        .as_ref()
                        .map(|ability| (&ability.effect, ability.targeting.as_ref()))
                })
                .ok_or(EngineError::ProgramInvariant(
                    "ability on the stack has no captured definition",
                ))?;
            let program = owner.and_then(|owner| self.registry.compiled_program_for_owner(&owner));
            return Ok((effects, targeting, program));
        }
        let face = self
            .registry
            .get(&item.card_id)
            .and_then(|definition| definition.face(item.face_index))
            .ok_or(EngineError::Illegal("copied spell face no longer exists"))?;
        if let Some(mode_id) = mode_id {
            let mode = face
                .modal_spell
                .as_ref()
                .and_then(|modal| modal.mode_by_id(mode_id))
                .ok_or(EngineError::Illegal("copied modal mode no longer exists"))?;
            Ok((
                &mode.effects,
                mode.targeting.as_ref(),
                face_mode_program(self, &item.card_id, &face.face_id, &mode.mode_id),
            ))
        } else {
            Ok((
                &face.spell_effect,
                face.targeting.as_ref(),
                face_program(self, &item.card_id, &face.face_id),
            ))
        }
    }

    fn copy_target_group(
        &self,
        item: &StackItem,
        occurrence: &CopyTargetOccurrence,
    ) -> Result<rv1::LegalTargetGroup, EngineError> {
        let (effects, targeting, program) =
            self.copy_target_data(item, occurrence.mode_position)?;
        let source = TargetSourceIdentity::for_stack_item(self, item);
        let trigger_context = if item.ability_text.is_some() {
            item.trigger_context
        } else {
            TriggerContext::default()
        };
        let targets = compute_copy_targets_with_context_and_program(
            self,
            item.controller,
            &source,
            effects,
            targeting,
            trigger_context,
            program,
            Some(&|condition| item.cast_cost_condition_matches(condition)),
            trigger_context.source_chosen_x.unwrap_or(item.chosen_x),
        );
        let mut group = targets
            .groups
            .into_iter()
            .find(|group| group.group_index == occurrence.group_index)
            .ok_or(EngineError::ProgramInvariant(
                "copy target occurrence references an unknown group",
            ))?;
        let x_bound = x_target_group_indices(effects, targeting, program)
            .contains(&(occurrence.group_index as usize));
        group.valid_permanent_ids.retain(|object_id| {
            required_target_controller_is_current(
                self,
                *object_id,
                occurrence.original.required_controller,
            ) && (!x_bound || self.mana_value_is(*object_id, item.chosen_x))
        });
        group
            .valid_graveyard_ids
            .retain(|object_id| !x_bound || self.mana_value_is(*object_id, item.chosen_x));
        group.valid_permanent_targets.retain(|target| {
            required_target_controller_is_current(
                self,
                target.object_id,
                occurrence.original.required_controller,
            )
        });
        // CR 115.5: a spell or ability on the stack is an illegal target for itself.
        group.valid_stack_ids.retain(|&id| id != item.id);
        Ok(group)
    }

    fn mana_value_is(&self, object_id: ObjectId, mana_value: u32) -> bool {
        super::super::targeting::x_target_mana_value(self, object_id) == Some(mana_value)
    }

    /// Consume one typed choice for one occurrence. Empty selection is the explicit
    /// keep-the-original branch, so an illegal unchanged target remains available as a receipt.
    pub(super) fn finish_copy_target_occurrence_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
    ) -> Result<RuledEventBatch, EngineError> {
        if answer.decision != rv1::ResolutionChoiceDecision::Unspecified as i32
            || answer.selected_branch_index != 0
            || answer.cast_spell.is_some()
            || answer.spell_cast_announcement.is_some()
            || answer.chosen_combat_defender.is_some()
            || answer.payment.is_some()
            || !answer.restricted_mana.is_empty()
            || answer.chosen_object_ids.len() + answer.chosen_player_ids.len() > 1
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "invalid copy-target occurrence answer",
            ));
        }
        let (mut progress, offered_objects, offered_players) = match &pending.continuation {
            ResolutionContinuation::CopyTargets {
                progress,
                offered_objects,
                offered_players,
            } => (
                progress.clone(),
                offered_objects.clone(),
                offered_players.clone(),
            ),
            _ => return Err(EngineError::Illegal("copy-target continuation missing")),
        };
        let Some(occurrence) = progress.occurrences.get(progress.cursor).cloned() else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::ProgramInvariant(
                "copy target occurrence cursor is out of range",
            ));
        };
        if progress.selected_targets.len() != progress.cursor {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::ProgramInvariant(
                "copy target receipts do not match the occurrence cursor",
            ));
        }

        let mut events = Vec::new();
        let replacement = if let Some(&object_id) = answer.chosen_object_ids.first() {
            let Some(offer) = offered_objects
                .iter()
                .find(|offer| offer.object_id == object_id)
            else {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "chosen object was not offered for this copy-target occurrence",
                ));
            };
            let current_generation = self.state.objects.contains_key(&object_id).then(|| {
                self.state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0)
            });
            if current_generation != offer.zone_change_generation {
                self.publish_copy_target_occurrence(progress, &mut events)?;
                return Ok(finish_with_events(self, events));
            }
            Some(StackTarget {
                counter_amount: occurrence.original.counter_amount,
                object_id,
                group_index: occurrence.group_index,
                damage_amount: occurrence.original.damage_amount,
                kind: offer.kind,
                zone_change_generation: offer.zone_change_generation,
                required_controller: occurrence.original.required_controller,
            })
        } else if let Some(&player_id) = answer.chosen_player_ids.first() {
            if !offered_players.contains(&player_id)
                || self
                    .state
                    .players
                    .iter()
                    .find(|candidate| candidate.id == player_id)
                    .is_none_or(|candidate| candidate.has_lost)
            {
                self.publish_copy_target_occurrence(progress, &mut events)?;
                return Ok(finish_with_events(self, events));
            }
            Some(StackTarget {
                counter_amount: occurrence.original.counter_amount,
                object_id: player_id as ObjectId,
                group_index: occurrence.group_index,
                damage_amount: occurrence.original.damage_amount,
                kind: rv1::TargetRefKind::Player as i32,
                zone_change_generation: None,
                required_controller: occurrence.original.required_controller,
            })
        } else {
            None
        };

        let resolving = progress.parent.as_ref().map(|parent| &parent.item);
        let selected = replacement.map_or_else(
            || occurrence.original,
            |candidate| {
                if same_copy_target_identity(&candidate, &occurrence.original) {
                    occurrence.original
                } else {
                    candidate
                }
            },
        );
        if !same_copy_target_identity(&selected, &occurrence.original)
            && self
                .with_resolving_item_on_stack(resolving, |engine| {
                    engine.validate_copy_target_occurrence(
                        &progress.stack.item,
                        &occurrence,
                        &selected,
                    )
                })
                .is_err()
        {
            self.publish_copy_target_occurrence(progress, &mut events)?;
            return Ok(finish_with_events(self, events));
        }
        progress.selected_targets.push(selected);

        if progress.cursor + 1 < progress.occurrences.len() {
            progress.cursor += 1;
            self.publish_copy_target_occurrence(progress, &mut events)?;
            return Ok(finish_with_events(self, events));
        }

        let resolving = progress.parent.as_ref().map(|parent| &parent.item);
        if self
            .with_resolving_item_on_stack(resolving, |engine| {
                engine.validate_final_copy_target_vector(
                    &progress.stack.item,
                    &progress.occurrences,
                    &progress.selected_targets,
                )
            })
            .is_err()
        {
            // CR 115.7e evaluates the completed set. Reopen the occurrence sequence so an earlier
            // mode or group decision can be repaired instead of consuming the copy.
            events.push(ev_log(
                "Those targets cannot be chosen together; choose the copied spell's targets again"
                    .to_owned(),
            ));
            progress.cursor = 0;
            progress.selected_targets.clear();
            self.publish_copy_target_occurrence(progress, &mut events)?;
            return Ok(finish_with_events(self, events));
        }

        self.push_copy_with_target_receipts(
            progress.stack,
            progress.copy_source_object_id,
            progress.remaining,
            progress.selected_targets,
            progress.parent,
        )
    }

    pub(super) fn validate_copy_target_occurrence(
        &self,
        item: &StackItem,
        occurrence: &CopyTargetOccurrence,
        target: &StackTarget,
    ) -> Result<(), EngineError> {
        let (effects, targeting, program) =
            self.copy_target_data(item, occurrence.mode_position)?;
        let schema = runtime_target_schema(
            self,
            item.controller,
            effects,
            targeting,
            program,
            Some(&|condition| item.cast_cost_condition_matches(condition)),
        )
        .0;
        let group = schema.groups.get(occurrence.group_index as usize).ok_or(
            EngineError::ProgramInvariant(
                "copy target occurrence references an unknown target group",
            ),
        )?;
        if target.zone_change_generation.is_some_and(|expected| {
            self.state
                .zone_change_generation
                .get(&target.object_id)
                .copied()
                .unwrap_or(0)
                != expected
        }) {
            return Err(EngineError::Illegal("copy target generation is stale"));
        }
        if target.kind == rv1::TargetRefKind::Stack as i32 && target.object_id == item.id {
            return Err(EngineError::Illegal(
                "a spell or ability can't target itself",
            ));
        }
        if x_target_group_indices(effects, targeting, program)
            .contains(&(occurrence.group_index as usize))
            && !self.mana_value_is(target.object_id, item.chosen_x)
        {
            return Err(EngineError::Illegal("target must have mana value X"));
        }
        if item.ability_text.is_some()
            && occurrence.mode_position.is_some()
            && matches!(
                rv1::TargetRefKind::try_from(target.kind),
                Ok(rv1::TargetRefKind::Permanent)
            )
            && target.zone_change_generation.is_none()
        {
            return Err(EngineError::Illegal("copy target generation is required"));
        }
        let source = TargetSourceIdentity::for_stack_item(self, item);
        if !required_target_controller_is_current(
            self,
            target.object_id,
            occurrence.original.required_controller,
        ) {
            return Err(EngineError::Illegal(
                "changed copy target must retain its bound controller",
            ));
        }
        for binding in &group.bindings {
            target_role_legality_error(
                self,
                binding.role,
                target.object_id,
                item.controller,
                &source,
                item.trigger_context,
            )?;
        }
        Ok(())
    }

    fn validate_final_copy_target_vector(
        &self,
        item: &StackItem,
        occurrences: &[CopyTargetOccurrence],
        selected: &[StackTarget],
    ) -> Result<(), EngineError> {
        if occurrences.len() != selected.len() {
            return Err(EngineError::Illegal(
                "wrong number of copied target occurrences",
            ));
        }
        let mut mode_positions = Vec::<Option<usize>>::new();
        for occurrence in occurrences {
            if !mode_positions.contains(&occurrence.mode_position) {
                mode_positions.push(occurrence.mode_position);
            }
        }
        for mode_position in mode_positions {
            let (effects, targeting, program) = self.copy_target_data(item, mode_position)?;
            let mut schema = runtime_target_schema(
                self,
                item.controller,
                effects,
                targeting,
                program,
                Some(&|condition| item.cast_cost_condition_matches(condition)),
            )
            .0;
            schema.settle_x(targeting, item.chosen_x);
            let owner_occurrences = occurrences
                .iter()
                .enumerate()
                .filter(|(_, occurrence)| occurrence.mode_position == mode_position)
                .collect::<Vec<_>>();
            for (group_index, group) in schema.groups.iter().enumerate() {
                let group_targets = owner_occurrences
                    .iter()
                    .filter(|(_, occurrence)| occurrence.group_index as usize == group_index)
                    .map(|(index, _)| &selected[*index])
                    .collect::<Vec<_>>();
                if group_targets.len() < group.min as usize
                    || group_targets.len() > group.max as usize
                {
                    return Err(EngineError::Illegal(
                        "copy target group cardinality is invalid",
                    ));
                }
                let mut within_group = HashSet::new();
                for target in &group_targets {
                    if !within_group.insert(copy_target_identity(target)) {
                        return Err(EngineError::Illegal("duplicate target in target group"));
                    }
                }
                for &other_group in group.distinct_from.iter() {
                    let other_targets = owner_occurrences
                        .iter()
                        .filter(|(_, occurrence)| occurrence.group_index == other_group)
                        .map(|(index, _)| &selected[*index]);
                    let other_targets = other_targets.collect::<Vec<_>>();
                    if group_targets.iter().any(|target| {
                        other_targets.iter().any(|other| {
                            copy_target_identity(target) == copy_target_identity(other)
                        })
                    }) {
                        return Err(EngineError::Illegal(
                            "target must be distinct across target groups",
                        ));
                    }
                }
                if let Some(limit) = group.total_mana_value_at_most {
                    let changed = owner_occurrences.iter().any(|(index, occurrence)| {
                        occurrence.group_index as usize == group_index
                            && !same_copy_target_identity(&selected[*index], &occurrence.original)
                    });
                    // A card that left its graveyard is an illegal target and adds nothing.
                    let total = crate::engine::targeting::total_graveyard_mana_value(
                        self,
                        group_targets
                            .iter()
                            .filter(|target| copy_target_is_current(self, target))
                            .map(|target| target.object_id),
                    );
                    if changed && total > u64::from(limit) {
                        return Err(EngineError::Illegal(
                            "targets exceed the group's total mana value",
                        ));
                    }
                }
                let Some(relation) = group.relation else {
                    continue;
                };
                // CR 707.10c keeps an unchanged original selection even if it became illegal.
                // A changed selection compares every covered target: a departed permanent by
                // its last-known controller, while a departed graveyard card is already illegal
                // and contributes nothing.
                let scope = std::iter::once(group_index)
                    .chain(relation.related_group())
                    .collect::<Vec<_>>();
                let in_scope = |occurrence: &CopyTargetOccurrence| {
                    scope.contains(&(occurrence.group_index as usize))
                };
                let changed = owner_occurrences.iter().any(|(index, occurrence)| {
                    in_scope(occurrence)
                        && !same_copy_target_identity(&selected[*index], &occurrence.original)
                });
                if !changed {
                    continue;
                }
                let keys = owner_occurrences
                    .iter()
                    .filter(|(_, occurrence)| in_scope(occurrence))
                    .filter_map(|(index, occurrence)| {
                        let target = &selected[*index];
                        let key = schema.groups[occurrence.group_index as usize].relation_key()?;
                        (key == TargetRelationKey::Controller
                            || copy_target_is_current(self, target))
                        .then(|| {
                            target_relation_key(
                                self,
                                key,
                                target.object_id,
                                target.zone_change_generation,
                            )
                        })
                    });
                if !relation.is_satisfied_by(keys) {
                    return Err(EngineError::Illegal(match relation {
                        TargetGroupRelation::SameGraveyard => {
                            "targets must be cards from the same graveyard"
                        }
                        TargetGroupRelation::DifferentControllers => {
                            "targets must be controlled by different players"
                        }
                        TargetGroupRelation::SamePlayerAs(_) => {
                            "related targets must belong to the same player"
                        }
                    }));
                }
            }
        }
        for (index, occurrence) in occurrences.iter().enumerate() {
            if same_copy_target_identity(&selected[index], &occurrence.original) {
                continue;
            }
            self.validate_copy_target_occurrence(item, occurrence, &selected[index])?;
        }
        Ok(())
    }

    pub(super) fn copy_target_choice_pending(&self, pending: &PendingResolution) -> bool {
        matches!(
            &pending.continuation,
            ResolutionContinuation::CopyTargets { .. }
        )
    }

    /// Push the copy only after every target occurrence and CR 115.7e relationship has passed.
    fn push_copy_with_target_receipts(
        &mut self,
        stack: ParkedStackResolution,
        copy_source_object_id: ObjectId,
        remaining: Vec<ParkedStackResolution>,
        selected_targets: Vec<StackTarget>,
        parent: Option<Box<ParkedStackResolution>>,
    ) -> Result<RuledEventBatch, EngineError> {
        let copy_id = stack.item.id;
        let card_id = stack.item.card_id.clone();
        let face_index = stack.item.face_index;
        let controller = stack.item.controller;
        let prototyped = stack.item.prototyped;
        let mut copy_item = stack.item;
        let is_ability = copy_item.ability_text.is_some();
        let is_triggered = copy_item.is_triggered;
        let ability_source = if is_ability {
            copy_item.source_permanent_id.and_then(|source_id| {
                self.public_stack_ability_source(source_id, copy_item.source_zone_change)
            })
        } else {
            None
        };
        let ability_annotation = copy_item
            .ability_text
            .clone()
            .map(|text| format!("{text} (copy)"))
            .unwrap_or_else(|| "(copy)".to_string());
        copy_item
            .replace_chosen_targets(selected_targets.clone())
            .ok_or(EngineError::ProgramInvariant(
                "copy has the wrong number of target receipts",
            ))?;

        let copied_name = if is_ability {
            self.state
                .stack_presentations
                .get(&copy_id)
                .and_then(|presentation| presentation.source_label.clone())
                .unwrap_or_else(|| "Ability".to_string())
        } else {
            self.registry
                .get(&card_id)
                .and_then(|d| d.face(face_index))
                .map(|f| f.name.to_string())
                .unwrap_or_else(|| card_id.clone())
        };

        let published_targets = selected_targets.iter().map(target_ref).collect();
        let event_targets = selected_targets;
        let chosen_cast_cost_labels = copy_item
            .cast_cost_receipts
            .iter()
            .map(|receipt| receipt.label.clone())
            .collect();
        let copy_presentation = self
            .state
            .stack_presentations
            .get(&copy_id)
            .cloned()
            .unwrap_or_default();
        let (chosen_mode_indices, chosen_mode_labels, chosen_mode_presentations) = if is_ability {
            super::super::presentation::ability_stack_mode_presentation(
                self.registry,
                copy_item.ability_modal(),
                copy_item.ability_text.as_deref().unwrap_or("Ability"),
                &copy_item.chosen_modes,
                copy_presentation.primary.as_ref(),
            )
            .map_err(EngineError::ProgramInvariant)?
        } else if copy_item.chosen_modes.is_empty() {
            (Vec::new(), Vec::new(), Vec::new())
        } else {
            let modal = self
                .registry
                .get(&card_id)
                .and_then(|definition| definition.face(face_index))
                .and_then(|face| face.modal_spell.as_ref())
                .ok_or(EngineError::Illegal(
                    "copied modal spell has no mode definition",
                ))?;
            let indices = copy_item
                .chosen_modes
                .iter()
                .map(|chosen| {
                    modal
                        .mode_index(&chosen.mode_id)
                        .map(|index| index as u32)
                        .ok_or(EngineError::Illegal("copied modal mode no longer exists"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let labels = copy_item
                .chosen_modes
                .iter()
                .map(|chosen| {
                    modal
                        .mode_by_id(&chosen.mode_id)
                        .map(|mode| mode_fallback(&copied_name, &mode.mode_id))
                        .ok_or(EngineError::Illegal("copied modal mode no longer exists"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            (indices, labels, copy_presentation.chosen_modes.clone())
        };
        self.state.stack.push(copy_item);
        self.state.passes_since_stack_change = 0;

        let target_ids = event_targets
            .iter()
            .map(|target| target.object_id)
            .collect::<Vec<_>>();
        let tgt_log = format_spell_targets_log(&self.state, self.registry, &target_ids);
        let mut ev = vec![
            rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::StackPushed(rv1::StackPushed {
                    object_id: copy_id,
                    face_down: false,
                    description: copied_name.clone(),
                    targets: published_targets,
                    ability_annotation,
                    card_id: if is_ability {
                        String::new()
                    } else {
                        card_id.clone()
                    },
                    card_display_name: if is_ability {
                        String::new()
                    } else {
                        self.registry
                            .get(&card_id)
                            .and_then(|definition| definition.face_display_name(face_index))
                            .unwrap_or(&copied_name)
                            .to_string()
                    },
                    is_prepare_spell: !is_ability
                        && self
                            .registry
                            .get(&card_id)
                            .is_some_and(|d| d.layout == Layout::Preparation && face_index == 1),
                    is_copy: true,
                    is_triggered,
                    copy_source_object_id,
                    chosen_mode_indices,
                    chosen_mode_labels,
                    chosen_cast_cost_labels,
                    source_token_identity: copy_presentation.source_token_identity,
                    primary_presentation: copy_presentation.primary,
                    chosen_mode_presentations,
                    chosen_cast_cost_presentations: copy_presentation.chosen_cast_costs,
                    prototyped,
                    ability_controller_player_id: is_ability.then_some(controller),
                    ability_source,
                })),
            },
            ev_log(format!(
                "{copied_name} copy targeting{tgt_log} (P{controller})"
            )),
        ];

        let mut trigger_events = Vec::new();
        if !is_ability {
            trigger_events.push(self.committed_spell_copy_event(copy_id)?);
        }
        trigger_events.push(self.targets_chosen_event(
            controller,
            if is_ability {
                TargetingSourceKind::Ability
            } else {
                TargetingSourceKind::SpellCopy
            },
            StackObjectRef {
                object_id: copy_id,
                zone_change_generation: None,
            },
            event_targets,
        ));
        let has_remaining = !remaining.is_empty();
        if has_remaining {
            self.begin_copy_target_choices(remaining, copy_source_object_id, parent, &mut ev)?;
        } else if let Some(parent) = parent {
            self.fire_triggers(&trigger_events, &mut ev);
            return self.resume_parked_stack_with_completion(
                *parent,
                OperationResults::default(),
                ev,
            );
        }
        self.fire_triggers(&trigger_events, &mut ev);

        if !has_remaining {
            if let Some(i) = self.state.player_idx(self.state.active_player_id()) {
                self.state.priority_idx = i;
            }
            ev.push(ev_priority_changed(self));
        }

        Ok(finish_with_events(self, ev))
    }
}

pub(super) fn target_ref(target: &StackTarget) -> rv1::TargetRef {
    rv1::TargetRef {
        counter_amount: target.counter_amount,
        object_id: target.object_id,
        damage_amount: target.damage_amount,
        group_index: target.group_index,
        kind: target.kind,
        expected_zone_change_generation: target.zone_change_generation,
    }
}

pub(super) fn copy_target_occurrences(item: &StackItem) -> Vec<CopyTargetOccurrence> {
    let mut occurrences = Vec::new();
    let mut append = |mode_position: Option<usize>, targets: &[StackTarget]| {
        let mut slots_by_group = HashMap::<u32, u32>::new();
        for target in targets {
            let slot_index = slots_by_group.entry(target.group_index).or_default();
            occurrences.push(CopyTargetOccurrence {
                mode_position,
                group_index: target.group_index,
                slot_index: *slot_index,
                original: *target,
            });
            *slot_index += 1;
        }
    };
    if item.chosen_modes.is_empty() {
        append(None, &item.targets);
    } else {
        for (position, mode) in item.chosen_modes.iter().enumerate() {
            append(Some(position), &mode.targets);
        }
    }
    occurrences
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum CopyTargetIdentity {
    Player(PlayerId),
    Object(ObjectId, Option<u64>),
}

fn copy_target_identity(target: &StackTarget) -> CopyTargetIdentity {
    match rv1::TargetRefKind::try_from(target.kind) {
        Ok(rv1::TargetRefKind::Player) => CopyTargetIdentity::Player(target.object_id as PlayerId),
        Ok(
            rv1::TargetRefKind::Permanent
            | rv1::TargetRefKind::Stack
            | rv1::TargetRefKind::Graveyard
            | rv1::TargetRefKind::Exile,
        ) => CopyTargetIdentity::Object(target.object_id, target.zone_change_generation),
        Ok(rv1::TargetRefKind::Unspecified) | Err(_) => {
            if target.zone_change_generation.is_some() {
                CopyTargetIdentity::Object(target.object_id, target.zone_change_generation)
            } else {
                CopyTargetIdentity::Player(target.object_id as PlayerId)
            }
        }
    }
}

pub(super) fn same_copy_target_identity(left: &StackTarget, right: &StackTarget) -> bool {
    copy_target_identity(left) == copy_target_identity(right)
}

fn copy_target_is_current(engine: &GameEngine, target: &StackTarget) -> bool {
    match rv1::TargetRefKind::try_from(target.kind) {
        Ok(rv1::TargetRefKind::Player) => engine
            .state
            .players
            .iter()
            .any(|player| player.id as ObjectId == target.object_id && !player.has_lost),
        Ok(rv1::TargetRefKind::Stack) if target.zone_change_generation.is_none() => engine
            .state
            .stack
            .iter()
            .any(|item| item.id == target.object_id),
        Ok(
            rv1::TargetRefKind::Permanent
            | rv1::TargetRefKind::Graveyard
            | rv1::TargetRefKind::Exile,
        )
        | Ok(rv1::TargetRefKind::Stack)
        | Ok(rv1::TargetRefKind::Unspecified)
        | Err(_) => target.zone_change_generation.is_some_and(|generation| {
            engine.state.objects.contains_key(&target.object_id)
                && engine
                    .state
                    .zone_change_generation
                    .get(&target.object_id)
                    .copied()
                    .unwrap_or(0)
                    == generation
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGETED_MODAL_COPY_FIXTURE: &str = r#"(
        id: "modal_copy_source", name: "Modal Copy Source", face_id: "modal_copy_source",
        types: ["Artifact"],
        activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
            costs: [Mana("{4}"), Tap], effect: [], timing: SorcerySpeed,
            modal: Some((min_modes: 1, max_modes: 1, modes: [
                (mode_id: "double_any_permanent", presentation: Fallback,
                    effects: [DoubleCounters(subject: Chosen((kind: AnyPermanent)))],
                    targeting: Some((groups: [
                        (min: 1, max: 1, prompt: "Choose a permanent", effect_indices: [0])
                    ]))
                ),
                (mode_id: "draw_one", presentation: Fallback,
                    effects: [Draw(who: Controller, count: 1)])
            ]))
        )],
    )"#;

    fn place_ready(engine: &mut GameEngine, player: PlayerId, name: &str) -> ObjectId {
        engine
            .apply_dev_command(
                player,
                &rv1::DevCommand {
                    target_player_id: player,
                    dev: Some(rv1::dev_command::Dev::PutCardInZone(
                        rv1::DevPutCardInZone {
                            card_name: name.into(),
                            zone: rv1::DevZone::Battlefield as i32,
                            ready: true,
                        },
                    )),
                },
            )
            .expect("place test permanent");
        engine.reconcile_activated_ability_slots();
        engine.state.next_object_id - 1
    }

    #[test]
    fn activated_modal_copy_changed_permanent_requires_current_generation_without_mutation() {
        let registry = tricerules_cards::CardRegistry::from_chunks_and_tokens(
            &[
                TARGETED_MODAL_COPY_FIXTURE,
                include_str!("../../../../tricerules-cards/data/forest.ron"),
                include_str!("../../../../tricerules-cards/data/grizzly_bears.ron"),
            ],
            &[],
        )
        .expect("modal copy validation registry compiles");
        let decks = (0..2)
            .map(|_| crate::engine::EngineDeck {
                mainboard: vec!["forest".into(); 40],
                commanders: Vec::new(),
            })
            .collect();
        let mut engine = GameEngine::new_with_registry(
            261_027_148,
            &[10, 20],
            20,
            Some(decks),
            true,
            Box::leak(Box::new(registry)),
        )
        .expect("create modal copy validation game");
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        engine.enable_dev_commands();
        let source = place_ready(&mut engine, 10, "Modal Copy Source");
        let original = place_ready(&mut engine, 10, "Grizzly Bears");
        let replacement = place_ready(&mut engine, 20, "Grizzly Bears");
        engine.state.players[0].mana_pool.ordinary_mut().colorless = 4;
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let original_generation = engine
            .state
            .zone_change_generation
            .get(&original)
            .copied()
            .unwrap_or(0);
        let source_ref = rv1::CostObjectRef {
            object_id: source,
            zone_change_generation: source_generation,
        };
        let activation = rv1::ActivateAbility {
            source_object_id: source,
            ability_index: 0,
            expected_zone_change_generation: source_generation,
            selected_modes: vec![rv1::SelectedSpellMode {
                mode_index: 0,
                targets: vec![rv1::TargetRef {
                    object_id: original,
                    group_index: 0,
                    kind: rv1::TargetRefKind::Permanent as i32,
                    expected_zone_change_generation: Some(original_generation),
                    ..Default::default()
                }],
            }],
            payment: Some(rv1::PaymentSelection {
                expected_state_revision: engine.state.command_index,
                source: Some(source_ref),
                mana: Some(rv1::PaymentMana {
                    c: 4,
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        };
        engine
            .apply_command(
                10,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::ActivateAbility(activation)),
                },
            )
            .expect("announce targeted modal activation");
        let item = engine
            .state
            .stack
            .last()
            .expect("activation on stack")
            .clone();
        let occurrence = copy_target_occurrences(&item)
            .into_iter()
            .next()
            .expect("captured mode target occurrence");
        let replacement_generation = engine
            .state
            .zone_change_generation
            .get(&replacement)
            .copied()
            .unwrap_or(0);

        let cases = [
            (None, "illegal command: copy target generation is required"),
            (
                Some(replacement_generation.saturating_add(1)),
                "illegal command: copy target generation is stale",
            ),
        ];
        for (generation, expected_error) in cases {
            let target = StackTarget {
                counter_amount: 0,
                object_id: replacement,
                required_controller: None,
                group_index: occurrence.group_index,
                damage_amount: 0,
                kind: rv1::TargetRefKind::Permanent as i32,
                zone_change_generation: generation,
            };
            let before = serde_json::to_value(&engine.state).expect("serialize before rejection");
            let error = engine
                .validate_copy_target_occurrence(&item, &occurrence, &target)
                .expect_err("missing or stale changed-target generation must be rejected");
            assert_eq!(error.to_string(), expected_error);
            assert_eq!(
                serde_json::to_value(&engine.state).expect("serialize after rejection"),
                before,
                "rejected target validation leaves activation, targets and payment unchanged"
            );
        }
    }
}
