//! CR 101.4 / 608.2d: "Starting with you, each player chooses up to one permanent ..." Players
//! answer one at a time from the resolving object's controller, each seeing the earlier choices,
//! and one later instruction acts on everything chosen (The Legend of Yangchen).
use super::events::{ev_log, object_display_name};
use super::*;
use crate::state::{
    AcceptedPermanentSelection, PendingEachPlayerPermanentChoice, PendingResolution,
    PendingResolutionPresentation, ProgramValue, ResolutionContinuation,
};
use tricerules_card_model::primitives::ObjectFilter;

impl GameEngine {
    /// Permanents the current player may choose now. The filter reads "you" as the resolving
    /// object's controller, whoever is choosing.
    pub(super) fn each_player_permanent_candidates(
        &self,
        item: &StackItem,
        filter: &ObjectFilter,
    ) -> Vec<(ObjectId, u64)> {
        let source = super::targeting::TargetSourceIdentity::for_stack_item(self, item);
        self.state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .filter(|&oid| {
                super::targeting::permanent_choice_filter_legal(
                    self,
                    filter,
                    oid,
                    item.controller,
                    &source,
                    item.trigger_context,
                )
            })
            .map(|oid| (oid, self.zone_generation(oid)))
            .collect()
    }

    /// Move to the next player who has something to choose, or report that everyone has answered.
    /// A player who left makes no choice, and an earlier choice whose permanent left is dropped.
    pub(super) fn advance_each_player_permanent_choice(
        &self,
        item: &StackItem,
        choice: &mut PendingEachPlayerPermanentChoice,
    ) -> bool {
        choice.accepted.retain(|selection| {
            self.object_is_current_battlefield_generation(
                selection.object_id,
                selection.zone_change_generation,
            )
        });
        while let Some(&player) = choice.players.get(choice.current) {
            let live = self
                .state
                .player_idx(player)
                .is_some_and(|index| !self.state.players[index].has_lost);
            if live {
                choice.candidate_generations =
                    self.each_player_permanent_candidates(item, &choice.filter);
                if !choice.candidate_generations.is_empty() {
                    return true;
                }
            }
            choice.current += 1;
        }
        choice.candidate_generations.clear();
        false
    }

    pub(super) fn park_each_player_permanent_choice(
        &mut self,
        stack: ParkedStackResolution,
        choice: PendingEachPlayerPermanentChoice,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let player = choice.players[choice.current];
        let candidates = choice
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
        let max = choice.max.min(candidates.len() as u32);
        let prompt = format!(
            "P{player}: {}",
            resolution::permanent_choice_prompt(&choice.filter, 0, max)
        );
        // Consumers key these by permanent, so one that several players chose appears once.
        let mut shown = HashSet::new();
        let accepted_permanent_selections = choice
            .accepted
            .iter()
            .filter(|selection| shown.insert(selection.object_id))
            .map(|selection| rv1::AcceptedPermanentSelection {
                selecting_player_id: selection.player,
                object_id: selection.object_id,
                zone_change_generation: selection.zone_change_generation,
            })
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
                    min: 0,
                    max,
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
                min: 0,
                max,
                ordered: false,
                prompt,
                choice_kind: rv1::ChoiceKind::PermanentObjects,
                unique_names: false,
            },
            ResolutionContinuation::EachPlayerPermanentChoice { stack, choice },
        ));
    }

    pub(super) fn finish_each_player_permanent_choice(
        &mut self,
        pending: PendingResolution,
        chosen: &[ObjectId],
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::EachPlayerPermanentChoice { stack, choice } =
            &pending.continuation
        else {
            unreachable!("the caller matched this continuation")
        };
        let (stack, mut choice) = (stack.clone(), choice.clone());
        let player = pending.deciding_player;
        let current = self.each_player_permanent_candidates(&stack.item, &choice.filter);
        let selected = chosen
            .iter()
            .map(|oid| {
                choice
                    .candidate_generations
                    .iter()
                    .find(|candidate| candidate.0 == *oid && current.contains(candidate))
                    .copied()
            })
            .collect::<Option<Vec<_>>>();
        let distinct = chosen.iter().collect::<HashSet<_>>().len() == chosen.len();
        let Some(selected) = selected.filter(|selected| {
            distinct
                && selected.len() <= choice.max as usize
                && choice.players.get(choice.current) == Some(&player)
        }) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "chosen permanent is stale or not offered",
            ));
        };
        let names = chosen
            .iter()
            .map(|oid| object_display_name(&self.state, self.registry, *oid))
            .collect::<Vec<_>>();
        let events = vec![ev_log(if names.is_empty() {
            format!("P{player} chooses no permanent.")
        } else {
            format!("P{player} chooses {}.", names.join(", "))
        })];
        choice.accepted.extend(
            selected
                .into_iter()
                .map(
                    |(object_id, zone_change_generation)| AcceptedPermanentSelection {
                        player,
                        object_id,
                        zone_change_generation,
                    },
                ),
        );
        choice.current += 1;
        self.state.pending_resolution = None;
        self.continue_each_player_permanent_choice(stack, choice, events)
    }

    /// Ask the next player, or hand every chosen permanent to the next instruction.
    fn continue_each_player_permanent_choice(
        &mut self,
        stack: ParkedStackResolution,
        mut choice: PendingEachPlayerPermanentChoice,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        if self.advance_each_player_permanent_choice(&stack.item, &mut choice) {
            self.park_each_player_permanent_choice(stack, choice, &mut events);
            return Ok(events::finish_with_events(self, events));
        }
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceProgress(
                rv1::ResolutionChoiceProgress {
                    source_object_id: stack.item.id,
                    accepted_permanent_selections: Vec::new(),
                },
            )),
        });
        let result = self.each_player_permanent_selection(&choice);
        self.resume_parked_stack_with_completion(
            stack,
            OperationResults::from_value(result),
            events,
        )
    }

    /// Two players may choose the same permanent; it is still one permanent.
    pub(super) fn each_player_permanent_selection(
        &self,
        choice: &PendingEachPlayerPermanentChoice,
    ) -> ProgramValue {
        let mut objects = Vec::<TriggerObjectRef>::new();
        for selection in &choice.accepted {
            if objects
                .iter()
                .any(|object| object.object_id == selection.object_id)
            {
                continue;
            }
            objects.push(TriggerObjectRef {
                object_id: selection.object_id,
                zone_change_generation: selection.zone_change_generation,
                controller_at_event: self
                    .characteristics(selection.object_id)
                    .map_or(selection.player, |characteristics| {
                        characteristics.controller
                    }),
            });
        }
        ProgramValue::PermanentSelection(objects)
    }

    /// Drop a departed chooser and anything that left with them, then ask whoever is next.
    pub(super) fn refresh_each_player_permanent_choice_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(pending) = self.state.pending_resolution.clone() else {
            return Ok(());
        };
        let ResolutionContinuation::EachPlayerPermanentChoice { stack, choice } =
            pending.continuation
        else {
            return Ok(());
        };
        self.state.pending_resolution = None;
        let continued =
            self.continue_each_player_permanent_choice(stack, choice, std::mem::take(events))?;
        events.extend(continued.events);
        Ok(())
    }
}
