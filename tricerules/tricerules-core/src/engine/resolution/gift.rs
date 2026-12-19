//! CR 702.174: Gift. The cast transaction records the chosen opponent in the Gift option's
//! receipt; this module names the players a gift can be promised to and gives the gift.
use super::*;
use tricerules_card_model::primitives::GiftKind;

impl GameEngine {
    /// CR 702.174a: "you may choose an opponent". The caster's opponents still in the game, in
    /// APNAP order. Legal actions publish this list and the cast transaction checks against it.
    pub(in crate::engine) fn gift_recipient_candidates(&self, caster: PlayerId) -> Vec<PlayerId> {
        let mut players = self
            .state
            .players
            .iter()
            .filter(|player| !player.has_lost && self.state.are_opponents(caster, player.id))
            .map(|player| player.id)
            .collect::<Vec<_>>();
        players.sort_by_key(|player| self.state.apnap_rank(*player));
        players
    }

    /// The opponent the resolving object's gift was promised to, if it was promised. A gift spell
    /// (or a copy of one, CR 707.10) carries its own receipt; a permanent's gift trigger reads the
    /// receipt of the spell that became that exact incarnation, even after it leaves (CR 603.4).
    fn promised_gift_recipient(&self, item: &StackItem) -> Option<PlayerId> {
        if item.ability_text.is_none() {
            return item
                .cast_cost_receipts
                .iter()
                .find_map(|receipt| receipt.gift_recipient);
        }
        let source = item.source_permanent_id?;
        self.entered_spell_cast_receipt(source, item.source_zone_change)?
            .gift_recipient
    }
}

/// CR 702.174b, 702.174d-i: the chosen player gets the gift. A player who has left the game gets
/// nothing (CR 800.4a), and an unpromised gift does nothing.
pub(super) fn give_gift(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GiveGift { gift } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(recipient) = cx.engine.promised_gift_recipient(cx.top) else {
        return Ok(EffectOutcome::Continue);
    };
    if cx
        .engine
        .state
        .player_idx(recipient)
        .is_none_or(|idx| cx.engine.state.players[idx].has_lost)
    {
        return Ok(EffectOutcome::Continue);
    }
    match gift {
        GiftKind::Card => {
            let completion = super::super::draw::DrawCompletion::resume_effects(
                cx.parked_stack(),
                cx.effect_result.clone(),
            );
            match cx.engine.start_draw_transaction(
                vec![(recipient, 1)],
                completion,
                cx.spell_label,
                cx.events,
            )? {
                super::super::draw::DrawProgress::Complete(done) => {
                    cx.effect_result
                        .append(crate::state::ProgramValue::DrawReceipt(done.receipts))?;
                    Ok(EffectOutcome::Continue)
                }
                super::super::draw::DrawProgress::Parked => Ok(EffectOutcome::Suspended),
                super::super::draw::DrawProgress::GameEnded => Ok(EffectOutcome::GameEnded),
            }
        }
        GiftKind::ExtraTurn => {
            cx.engine.schedule_extra_turns(recipient, 1);
            Ok(EffectOutcome::Continue)
        }
        GiftKind::Food | GiftKind::Treasure | GiftKind::TappedFish | GiftKind::Octopus => {
            let token_id = gift.token_id().expect("token gifts name their token");
            let parked_stack = cx.parked_stack();
            let Some(created) = cx.engine.create_tokens(
                TokenCreationRequest {
                    token_id,
                    copy: None,
                    count: 1,
                    recipients: vec![recipient],
                    spell_label: cx.spell_label,
                },
                parked_stack,
                gift == GiftKind::TappedFish,
                None,
                cx.events,
            )?
            else {
                return Ok(EffectOutcome::Suspended);
            };
            cx.effect_result
                .set(crate::state::ProgramValue::CreatedTokenBatch(created));
            Ok(EffectOutcome::Continue)
        }
    }
}
