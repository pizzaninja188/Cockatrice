//! Scope and recorded-history validation for fixed announced counter distributions.
use super::*;

impl GameEngine {
    /// Recognize a begun `DoubleCounters` instruction of a flat effect list, so it still finishes
    /// for the surviving permanents after a player leaves (CR 608.2m, 800.4a).
    pub(in crate::engine) fn begun_double_counter_placement(
        &self,
        pending: &PendingResolution,
        replacement: Option<&PendingReplacementEvent>,
    ) -> bool {
        let ResolutionContinuation::CounterReplacement {
            stack: Some(stack),
            completion: crate::state::CounterPlacementCompletion::StackEffect { .. },
        } = &pending.continuation
        else {
            return false;
        };
        let Some(PendingReplacementEvent::Counters(batch)) = replacement else {
            return false;
        };
        let effects = self.build_resolution_effects(&stack.item).0;
        let Some(mut effect) = stack
            .resume_effect_index()
            .and_then(|next| next.checked_sub(1))
            .and_then(|leaf| effects.get(leaf as usize))
            .map(|entry| &entry.effect)
        else {
            return false;
        };
        while let SpellEffectKind::Conditional { effect: inner, .. } = effect {
            effect = inner;
        }
        matches!(effect, SpellEffectKind::DoubleCounters { .. })
            && stack.program().is_none()
            && pending.presentation.source_object_id == stack.item.id
            && batch.event_index < batch.events.len()
            && batch.events.iter().all(|event| {
                matches!(event.recipient, CounterPlacementRecipient::Object { .. })
                    && event.actor == stack.item.controller
                    && event.origin == super::super::continuous::CounterPlacementOrigin::Effect
            })
    }

    pub(super) fn validate_distributed_counter_completion(
        &self,
        events: &[ProposedCounterPlacement],
        completion: &crate::state::CounterPlacementCompletion,
        parked: Option<&ParkedStackResolution>,
    ) -> Result<(), EngineError> {
        let crate::state::CounterPlacementCompletion::DistributedCounters {
            stack_id,
            leaf_index,
            controller,
            group_index,
            counter,
            total,
        } = completion
        else {
            return Ok(());
        };
        let invalid = || {
            EngineError::Illegal("distributed counters do not match the captured frame or history")
        };
        let frame = parked.ok_or_else(invalid)?;
        if frame.item.id != *stack_id
            || frame.item.controller != *controller
            || frame.program().is_some()
            || frame.resume_effect_index() != leaf_index.checked_add(1)
            || *total == 0
        {
            return Err(invalid());
        }
        // The flattened list covers spells, their chosen modes and abilities alike, and binds the
        // leaf to the targets announced for its own list.
        let effects = self.build_resolution_effects(&frame.item).0;
        let leaf = effects.get(*leaf_index as usize).ok_or_else(invalid)?;
        if !matches!(&leaf.effect, SpellEffectKind::DistributeCounters {
            counter: authored_counter,
            count,
            subject: tricerules_card_model::primitives::EffectSubject::Chosen(filter),
        } if authored_counter == counter
            && count == total
            && filter.kind == tricerules_card_model::primitives::TargetKind::Creature)
            || leaf.target_groups() != [*group_index]
        {
            return Err(invalid());
        }
        // A modal spell announces each mode's targets separately, in that mode's own groups.
        let announced = match leaf.mode_position {
            Some(position) => &frame.item.chosen_modes[position].targets,
            None => &frame.item.targets,
        };
        let mut receipts = BTreeMap::new();
        let mut remaining_total = 0u32;
        for target in announced {
            if target.group_index != *group_index {
                if target.counter_amount != 0 {
                    return Err(invalid());
                }
                continue;
            }
            let generation = target.zone_change_generation.ok_or_else(invalid)?;
            if target.kind != rv1::TargetRefKind::Permanent as i32
                || target.damage_amount != 0
                || target.counter_amount == 0
                || target.counter_amount > *total
                || receipts
                    .insert((target.object_id, generation), target.counter_amount)
                    .is_some()
            {
                return Err(invalid());
            }
            remaining_total = remaining_total
                .checked_add(target.counter_amount)
                .ok_or_else(invalid)?;
        }
        // CR608.2b removed illegal receipts before this frame was captured. Never redistribute
        // their missing shares or require the remaining cohort to sum to the original total.
        if remaining_total > *total {
            return Err(invalid());
        }
        let mut recipients = BTreeSet::new();
        for event in events {
            let CounterPlacementRecipient::Object {
                object_id,
                zone_change_generation,
            } = &event.recipient
            else {
                return Err(invalid());
            };
            let key = (*object_id, *zone_change_generation);
            let amount = *receipts.get(&key).ok_or_else(invalid)?;
            let baseline = BTreeMap::from([(*counter, amount)]);
            if !recipients.insert(key)
                || event.actor != *controller
                || event.origin != super::super::continuous::CounterPlacementOrigin::Effect
                || event.original_counters != baseline
                || event.entry_source.is_some()
                || event.entry_context.is_some()
                || event.counter_move_context.is_some()
                || event.cost_debit_index.is_some()
            {
                return Err(invalid());
            }
            if !Self::counter_placement_has_authenticated_replacement_history(event, true) {
                return Err(invalid());
            }
        }
        Ok(())
    }

    pub(in crate::engine) fn begun_distributed_counter_placement(
        &self,
        pending: &PendingResolution,
        replacement: Option<&PendingReplacementEvent>,
    ) -> bool {
        let ResolutionContinuation::CounterReplacement {
            stack: Some(stack),
            completion:
                completion @ crate::state::CounterPlacementCompletion::DistributedCounters { .. },
        } = &pending.continuation
        else {
            return false;
        };
        let Some(PendingReplacementEvent::Counters(batch)) = replacement else {
            return false;
        };
        pending.presentation.source_object_id == stack.item.id
            && batch.event_index < batch.events.len()
            && self
                .validate_distributed_counter_completion(&batch.events, completion, Some(stack))
                .is_ok()
    }
}
