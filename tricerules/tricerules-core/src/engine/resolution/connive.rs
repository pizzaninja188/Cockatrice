//! The resolving CR 701.50 connive instruction; the staged action itself lives in
//! `engine::connive`.
use super::*;
use crate::engine::connive::{ConniveProgress, ConniveTransaction};

pub(super) fn connive(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Connive { subject, count } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(conniver) = cx.keyword_action_subject(&subject)? else {
        return Ok(EffectOutcome::Continue);
    };
    // CR 701.50d: "connives X" reads X as the instruction resolves.
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let stack = cx.parked_stack();
    match cx.engine.begin_connive(
        stack,
        ConniveTransaction::new(conniver, count, cx.spell_label),
        cx.events,
    )? {
        ConniveProgress::Complete { result, .. } => {
            cx.effect_result.record_counter_placements(
                result
                    .counter_placement_facts()
                    .map(<[_]>::to_vec)
                    .unwrap_or_default(),
            );
            Ok(EffectOutcome::Continue)
        }
        ConniveProgress::Parked => Ok(EffectOutcome::Suspended),
        ConniveProgress::GameEnded => Ok(EffectOutcome::GameEnded),
    }
}
