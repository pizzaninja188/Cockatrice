//! CR 608.2d: "distribute three stun counters among any number of tapped creatures your opponents
//! control" (Crashing Wave). Nothing is targeted, so the resolving object's controller divides the
//! counters as the instruction is followed. They are assigned one at a time, which lets one
//! permanent receive several, and are then all put at once.
use super::events::{ev_log, object_display_name};
use super::*;
use crate::state::{
    CounterPlacementCompletion, PendingCounterDistribution, PendingResolution,
    PendingResolutionPresentation, ResolutionContinuation,
};

impl GameEngine {
    /// Refresh the offer and assign what is no longer a choice. Returns whether to ask again.
    pub(super) fn advance_counter_distribution(
        &self,
        item: &StackItem,
        distribution: &mut PendingCounterDistribution,
    ) -> bool {
        distribution.candidate_generations =
            self.each_player_permanent_candidates(item, &distribution.filter);
        let candidates = &distribution.candidate_generations;
        distribution
            .assigned
            .retain(|assigned| candidates.contains(assigned));
        // "Any number" includes none, so even a lone candidate is a choice until it has a counter.
        if let ([only], false) = (candidates.as_slice(), distribution.assigned.is_empty()) {
            distribution
                .assigned
                .resize(distribution.count as usize, *only);
        }
        !candidates.is_empty() && distribution.assigned.len() < distribution.count as usize
    }

    pub(super) fn park_counter_distribution(
        &mut self,
        stack: ParkedStackResolution,
        distribution: PendingCounterDistribution,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let player = stack.item.controller;
        let candidates = distribution
            .candidate_generations
            .iter()
            .map(|(oid, _)| *oid)
            .collect::<Vec<_>>();
        let candidate_card_ids = candidates
            .iter()
            .map(|oid| {
                self.state
                    .objects
                    .get(oid)
                    .filter(|object| !object.face_down)
                    .map(|object| object.card_id.clone())
                    .unwrap_or_default()
            })
            .collect();
        let candidate_names = candidates
            .iter()
            .map(|oid| object_display_name(&self.state, self.registry, *oid))
            .collect();
        let min = u32::from(!distribution.assigned.is_empty());
        let selection_prompt = resolution::permanent_choice_prompt(&distribution.filter, min, 1);
        let prompt = format!(
            "P{player}: {} for {} counter {} of {}.",
            selection_prompt.trim_end_matches('.'),
            distribution.counter.label(),
            distribution.assigned.len() + 1,
            distribution.count,
        );
        // Consumers key these by permanent, so one with several counters appears once.
        let mut shown = HashSet::new();
        let accepted_permanent_selections = distribution
            .assigned
            .iter()
            .filter(|(object_id, _)| shown.insert(*object_id))
            .map(
                |&(object_id, zone_change_generation)| rv1::AcceptedPermanentSelection {
                    selecting_player_id: player,
                    object_id,
                    zone_change_generation,
                },
            )
            .collect();
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    deciding_player_id: player,
                    source_object_id: stack.item.id,
                    prompt_text: prompt.clone(),
                    choice_kind: rv1::ChoiceKind::PermanentObjects as i32,
                    candidate_object_ids: candidates.clone(),
                    candidate_card_ids,
                    candidate_names,
                    candidate_selectable: vec![true; candidates.len()],
                    min,
                    max: 1,
                    accepted_permanent_selections,
                    ..Default::default()
                },
            )),
        });
        events.push(ev_log(prompt.clone()));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            player,
            PendingResolutionPresentation {
                source_object_id: stack.item.id,
                candidates,
                min,
                max: 1,
                ordered: false,
                prompt,
                choice_kind: rv1::ChoiceKind::PermanentObjects,
                unique_names: false,
            },
            ResolutionContinuation::CounterDistribution {
                stack,
                distribution,
            },
        ));
    }

    pub(super) fn finish_counter_distribution_choice(
        &mut self,
        pending: PendingResolution,
        chosen: &[ObjectId],
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::CounterDistribution {
            stack,
            distribution,
        } = &pending.continuation
        else {
            unreachable!("the caller matched this continuation")
        };
        let current = self.each_player_permanent_candidates(&stack.item, &distribution.filter);
        let selected = match chosen {
            [] => distribution.assigned.is_empty().then_some(None),
            [oid] => distribution
                .candidate_generations
                .iter()
                .find(|candidate| candidate.0 == *oid && current.contains(candidate))
                .map(|candidate| Some(*candidate)),
            _ => None,
        };
        let Some(selected) = selected else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "chosen permanent is stale or not offered",
            ));
        };
        let (stack, mut distribution) = (stack.clone(), distribution.clone());
        let player = pending.deciding_player;
        self.state.pending_resolution = None;
        let Some(selected) = selected else {
            let events = vec![ev_log(format!("P{player} distributes no counters."))];
            return self.place_distributed_counters(stack, &distribution, events);
        };
        let events = vec![ev_log(format!(
            "P{player} assigns a {} counter to {}.",
            distribution.counter.label(),
            object_display_name(&self.state, self.registry, selected.0)
        ))];
        distribution.assigned.push(selected);
        self.continue_counter_distribution(stack, distribution, events)
    }

    fn continue_counter_distribution(
        &mut self,
        stack: ParkedStackResolution,
        mut distribution: PendingCounterDistribution,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        if self.advance_counter_distribution(&stack.item, &mut distribution) {
            self.park_counter_distribution(stack, distribution, &mut events);
            return Ok(events::finish_with_events(self, events));
        }
        self.place_distributed_counters(stack, &distribution, events)
    }

    /// Put every assigned counter in one event, with one placement for each permanent.
    fn place_distributed_counters(
        &mut self,
        stack: ParkedStackResolution,
        distribution: &PendingCounterDistribution,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceProgress(
                rv1::ResolutionChoiceProgress {
                    source_object_id: stack.item.id,
                    accepted_permanent_selections: Vec::new(),
                },
            )),
        });
        let mut totals = Vec::<(ObjectId, u32)>::new();
        for (object_id, _) in &distribution.assigned {
            match totals.iter_mut().find(|(oid, _)| oid == object_id) {
                Some((_, total)) => *total += 1,
                None => totals.push((*object_id, 1)),
            }
        }
        let proposals = totals
            .into_iter()
            .filter_map(|(object_id, total)| {
                self.proposed_object_counter_placement(
                    stack.item.controller,
                    object_id,
                    [(distribution.counter, total)],
                    super::continuous::CounterPlacementOrigin::Effect,
                )
            })
            .collect();
        let (_, spell_label) = self.build_resolution_effects(&stack.item);
        let placed = self.begin_counter_placement_batch(
            proposals,
            stack.clone(),
            CounterPlacementCompletion::StackEffect { spell_label },
            &mut events,
        )?;
        let Some(receipts) = placed else {
            return Ok(events::finish_with_events(self, events));
        };
        let mut result = OperationResults::default();
        result.record_counter_placements(receipts);
        self.resume_parked_stack_with_completion(stack, result, events)
    }

    /// Another player left with their permanents: offer what remains.
    pub(super) fn refresh_counter_distribution_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(pending) = self.state.pending_resolution.clone() else {
            return Ok(());
        };
        let ResolutionContinuation::CounterDistribution {
            stack,
            distribution,
        } = pending.continuation
        else {
            return Ok(());
        };
        self.state.pending_resolution = None;
        let continued =
            self.continue_counter_distribution(stack, distribution, std::mem::take(events))?;
        events.extend(continued.events);
        Ok(())
    }
}
