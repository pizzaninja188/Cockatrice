use super::*;
use crate::engine::targeting::counter_move_end_is_current;
use crate::state::{CounterMoveEnd, CounterPlacementReceipt, PendingCounterMove};

impl GameEngine {
    pub(super) fn finish_counter_move_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let (stack, counter_move) = match &pending.continuation {
            ResolutionContinuation::CounterMove {
                stack,
                counter_move,
            } => (stack.clone(), counter_move.clone()),
            _ => unreachable!("counter-move continuation"),
        };
        if decision != rv1::ResolutionChoiceDecision::SelectBranch
            || !answer.chosen_object_ids.is_empty()
            || !answer.chosen_player_ids.is_empty()
            || answer.cast_spell.is_some()
            || answer.spell_cast_announcement.is_some()
            || answer.chosen_combat_defender.is_some()
            || answer.payment.is_some()
            || !answer.restricted_mana.is_empty()
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "counter-move choice requires one offered branch index",
            ));
        }
        let Some(kind) = counter_move
            .offered_counter_kinds
            .get(answer.selected_branch_index as usize)
            .copied()
        else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("unoffered counter-move choice"));
        };

        let mut events = Vec::new();
        let PendingCounterMove {
            source,
            destination,
            ..
        } = counter_move;
        if !self.counter_move_is_current(&stack.item, &source, &destination, kind) {
            return self.resume_parked_stack(stack, events);
        }
        match self.begin_counter_move(stack.clone(), source, destination, kind, &mut events)? {
            Some(receipts) => {
                let mut previous_result = stack.previous_result().clone();
                previous_result.record_counter_placements(receipts);
                self.resume_parked_stack_with_completion(stack, previous_result, events)
            }
            None => Ok(finish_with_events(self, events)),
        }
    }

    /// Whether both ends are still the permanents the move started with and one `kind` counter can
    /// move between them (CR 122.5). An impossible move does nothing at all.
    pub(in crate::engine) fn counter_move_is_current(
        &mut self,
        item: &StackItem,
        source: &CounterMoveEnd,
        destination: &CounterMoveEnd,
        kind: CounterKind,
    ) -> bool {
        counter_move_end_is_current(self, item, source)
            && counter_move_end_is_current(self, item, destination)
            && self.counter_move_can_complete(source.object_id(), destination.object_id(), kind)
    }

    /// Move one `kind` counter of a move that [`Self::counter_move_is_current`] admitted. The
    /// counter leaves its source as the placement commits; `None` means a replacement choice is
    /// parked with `stack`.
    pub(in crate::engine) fn begin_counter_move(
        &mut self,
        stack: ParkedStackResolution,
        source: CounterMoveEnd,
        destination: CounterMoveEnd,
        kind: CounterKind,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<CounterPlacementReceipt>>, EngineError> {
        let actor = stack.item.controller;
        let Some(mut proposal) = self.proposed_object_counter_placement(
            actor,
            destination.object_id(),
            [(kind, 1)],
            super::continuous::CounterPlacementOrigin::Effect,
        ) else {
            return Ok(Some(Vec::new()));
        };
        proposal.counter_move_context =
            Some(super::super::replacement::CounterMoveReplacementContext {
                source_object_id: source.object_id(),
                source_zone_change_generation: source.zone_change_generation(),
                kind,
            });
        let ability_label = self
            .registry
            .get(&stack.item.card_id)
            .map(|definition| definition.name.clone())
            .unwrap_or_else(|| stack.item.card_id.clone());
        let completion = crate::state::CounterPlacementCompletion::CounterMove {
            source,
            destination,
            kind,
            actor,
            ability_label,
        };
        self.begin_counter_placement_batch(vec![proposal], stack, completion, events)
    }
}
