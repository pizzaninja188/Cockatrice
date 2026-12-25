//! CR 701.58: cloak.
use super::*;

/// Exile the chosen permanents as one face-down pile, shuffle it, then cloak its cards at once in
/// the shuffled order.
pub(super) fn cloak_chosen_permanents(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let moves = cx
        .previous_effect_result
        .object_refs()
        .iter()
        .filter(|chosen| {
            cx.engine
                .state
                .objects
                .get(&chosen.object_id)
                .is_some_and(|object| object.zone == Zone::Battlefield)
                && cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&chosen.object_id)
                    .copied()
                    .unwrap_or(0)
                    == chosen.zone_change_generation
        })
        .map(|chosen| (chosen.object_id, Zone::Exile, None))
        .collect::<Vec<_>>();
    if moves.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let receipts = cx.engine.commit_face_down_exile_batch(&moves, cx.events)?;
    let mut pile = Vec::with_capacity(receipts.len());
    for receipt in receipts {
        cx.events.push(permanent_moved_event(
            &cx.engine.state,
            receipt.object_id,
            receipt.owner,
            rv1::permanent_moved::Destination::Exile,
        ));
        // CR 111.7 / 111.8: a token that left the battlefield can't come back.
        if receipt.destination == Zone::Exile
            && !cx.engine.state.objects[&receipt.object_id].is_token()
        {
            pile.push(receipt.object_id);
        }
    }
    cx.events.push(ev_log(format!(
        "{}: P{} exiles {} creature(s) in a face-down pile, shuffles it and cloaks the cards",
        cx.spell_label,
        cx.controller,
        moves.len()
    )));
    if pile.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    // The exile appended the cards in a public order; start from an order that doesn't matter.
    pile.sort_unstable();
    shuffle_object_ids_for_current_command(&cx.engine.state, cx.controller, &mut pile);
    for object_id in &pile {
        let object = cx
            .engine
            .state
            .objects
            .get_mut(object_id)
            .ok_or(EngineError::ProgramInvariant("a cloaked card is missing"))?;
        object.face_down = true;
        object.face_down_effect = Some(crate::state::FaceDownEffect::Cloak);
    }
    let entries = pile
        .into_iter()
        .map(|object_id| super::zones::plain_return_entry(cx.engine, object_id, cx.controller))
        .collect();
    let stack = cx.parked_stack();
    Ok(
        if cx
            .engine
            .begin_zone_entry_batch(
                stack,
                entries,
                Zone::Exile,
                cx.spell_label,
                Some(crate::state::ZoneEntryCompletion::ShuffledFaceDownPile),
                cx.events,
            )?
            .is_none()
        {
            EffectOutcome::Suspended
        } else {
            EffectOutcome::Continue
        },
    )
}
