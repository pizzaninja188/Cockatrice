//! "[A permanent] becomes a copy of ..." (CR 707.2, 613.2a): one layer-1 copy effect on a permanent
//! already on the battlefield. The copied values are read once, as the instruction resolves.
use super::stack_ops::{spell_cannot_be_copied, take_triggering_spell};
use super::zones::{
    choice_candidate_source_zone, choose_card_filter_matches, linked_exile_key,
    live_choose_card_candidate,
};
use super::*;
use crate::engine::copying::{
    apply_token_copy_exception, retain_resolving_ability, spell_copy_snapshot,
    token_copy_snapshot_from, CopyEffectDuration,
};
use crate::state::{CardChoiceCandidateRef, PendingBecomeCopy};
use tricerules_card_model::primitives::CopiedObject;

pub(super) fn become_copy(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::BecomeCopy {
        subject,
        copied,
        duration,
        copy_exception,
        mana_value_is_x: _,
        keeps_this_ability,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let (permanent, copied_role) = match subject {
        // CR 400.7: a source that left the battlefield has nothing to turn into a copy.
        EffectSubject::Source => (
            cx.top
                .source_permanent_id
                .filter(|_| cx.engine.source_is_current_object(cx.top))
                .filter(|source| {
                    cx.engine
                        .state
                        .objects
                        .get(source)
                        .is_some_and(|object| object.zone == Zone::Battlefield)
                }),
            0,
        ),
        _ => (cx.first_current_battlefield_target(0), 1),
    };
    let Some(permanent) = permanent else {
        return Ok(EffectOutcome::Continue);
    };
    let copy = PendingBecomeCopy {
        subject: TriggerObjectRef {
            object_id: permanent,
            zone_change_generation: generation(cx.engine, permanent),
            controller_at_event: cx.controller,
        },
        duration: match duration {
            EffectDuration::UntilEndOfTurn => CopyEffectDuration::UntilEndOfTurn,
            _ => CopyEffectDuration::Indefinite,
        },
        copy_exception,
        keeps_this_ability,
    };
    let snapshot = match copied {
        CopiedObject::Permanent(_) => {
            // A target that was legal as this began to resolve and left since then gives its
            // last known copiable values (CR 608.2h).
            let Some(&target) = cx
                .targets_by_role
                .get(copied_role)
                .and_then(|targets| targets.first())
            else {
                return Ok(EffectOutcome::Continue);
            };
            cx.target_token_copy_snapshot_in_role(target, copied_role)
        }
        CopiedObject::GraveyardCard(_) => {
            let Some(target) = cx.first_current_graveyard_target(copied_role) else {
                return Ok(EffectOutcome::Continue);
            };
            token_copy_snapshot_from(&cx.engine.state, cx.engine.registry, target)
        }
        CopiedObject::TriggeringSpell => take_triggering_spell(cx)
            .filter(|spell| !spell_cannot_be_copied(cx.engine.registry, spell))
            .and_then(|spell| spell_copy_snapshot(cx.engine.registry, &spell)),
        CopiedObject::LinkedExiledCard {
            producer_ability_id,
            linked_exile_id,
            filter,
        } => {
            let key = linked_exile_key(cx.engine, cx.top, linked_exile_id, producer_ability_id)?;
            let linked = cx
                .engine
                .state
                .linked_exile_records
                .get(&key)
                .into_iter()
                .flatten()
                .map(|record| (record.object_id, record.zone_change_generation))
                .collect();
            return Ok(offer_exiled_cards(cx, linked, &filter, copy));
        }
        CopiedObject::TriggerExiledCard { filter } => {
            let exiled = cx
                .top
                .trigger_context
                .trigger_object_group
                .and_then(|group| cx.engine.state.trigger_object_groups.get(group as usize))
                .into_iter()
                .flatten()
                .map(|exiled| (exiled.object_id, exiled.zone_change_generation))
                .collect();
            return Ok(offer_exiled_cards(cx, exiled, &filter, copy));
        }
    };
    if let Some(snapshot) = snapshot {
        let copied_name = snapshot.values.display_name.clone();
        let log =
            cx.engine
                .apply_become_copy(cx.top, &copy, snapshot, &copied_name, cx.spell_label)?;
        cx.events.push(log);
    }
    Ok(EffectOutcome::Continue)
}

fn generation(engine: &GameEngine, object_id: ObjectId) -> u64 {
    engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

/// "You may" choose one of these cards, if it is still the same face-up card in exile and matches
/// there. A token that was exiled is never a card (CR 108.2b).
fn offer_exiled_cards(
    cx: &mut EffectCx<'_>,
    exiled: Vec<(ObjectId, u64)>,
    filter: &ZoneCardFilter,
    copy: PendingBecomeCopy,
) -> EffectOutcome {
    let mut seen = HashSet::new();
    let candidates = exiled
        .into_iter()
        .filter(|&(object_id, generation)| {
            seen.insert(object_id)
                && live_choose_card_candidate(cx.engine, object_id, generation, Zone::Exile)
                && choose_card_filter_matches(cx.engine, object_id, Zone::Exile, filter)
        })
        .map(
            |(object_id, zone_change_generation)| CardChoiceCandidateRef {
                object_id,
                zone_change_generation,
                source_zone: Zone::Exile,
            },
        )
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return EffectOutcome::Continue;
    }
    let candidate_ids = candidates
        .iter()
        .map(|candidate| candidate.object_id)
        .collect::<Vec<_>>();
    let (candidate_card_ids, candidate_names) = candidate_identities(cx.engine, &candidate_ids);
    let controller = cx.controller;
    let permanent =
        object_display_name(&cx.engine.state, cx.engine.registry, copy.subject.object_id);
    let until = match copy.duration {
        CopyEffectDuration::UntilEndOfTurn => " until end of turn",
        CopyEffectDuration::Indefinite => "",
    };
    let prompt = format!(
        "P{controller}: you may choose a card in exile for {permanent} to become a copy of{until}."
    );
    let choice_kind = custom::ChoiceKind::LinkedExileCards;
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                deciding_player_id: controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: candidate_ids.clone(),
                candidate_card_ids,
                min: 0,
                max: 1,
                candidate_names,
                candidate_source_zones: vec![
                    choice_candidate_source_zone(Zone::Exile) as i32;
                    candidate_ids.len()
                ],
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(prompt.clone()));
    let mut stack = cx.parked_stack();
    if stack.program().is_none() {
        stack.set_flat_tail(Some(cx.effect_index + 1), stack.previous_result().clone());
    }
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates: candidate_ids,
            min: 0,
            max: 1,
            ordered: false,
            prompt,
            choice_kind,
            unique_names: false,
        },
        ResolutionContinuation::CopyCardChoice {
            stack,
            copy,
            candidates,
            spell_label: cx.spell_label.to_string(),
        },
    ));
    EffectOutcome::Suspended
}

impl GameEngine {
    fn apply_become_copy(
        &mut self,
        item: &StackItem,
        copy: &PendingBecomeCopy,
        mut snapshot: TokenCopySnapshot,
        copied_name: &str,
        spell_label: &str,
    ) -> Result<rv1::RuledEvent, EngineError> {
        if let Some(exception) = &copy.copy_exception {
            let applied = AppliedCopyException::by(self.registry, item, exception.clone());
            apply_token_copy_exception(&mut snapshot, &applied)?;
        }
        if copy.keeps_this_ability {
            retain_resolving_ability(&mut snapshot.values, item);
        }
        let permanent = copy.subject.object_id;
        let before = object_display_name(&self.state, self.registry, permanent);
        self.install_copy_effect(permanent, snapshot.values, copy.duration);
        let until = match copy.duration {
            CopyEffectDuration::UntilEndOfTurn => " until end of turn",
            CopyEffectDuration::Indefinite => "",
        };
        Ok(ev_log(format!(
            "{before} becomes a copy of {copied_name}{until} ({spell_label})."
        )))
    }

    /// The controller chose which card in exile the permanent copies, or declined.
    pub(in crate::engine) fn finish_copy_card_choice(
        &mut self,
        pending: PendingResolution,
        chosen: &[ObjectId],
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::CopyCardChoice {
            stack,
            copy,
            candidates,
            spell_label,
        } = &pending.continuation
        else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "copy card choice continuation missing",
            ));
        };
        let mut events = Vec::new();
        if let Some(&object_id) = chosen.first() {
            let current = candidates.iter().any(|candidate| {
                candidate.object_id == object_id
                    && live_choose_card_candidate(
                        self,
                        object_id,
                        candidate.zone_change_generation,
                        candidate.source_zone,
                    )
            });
            let snapshot = current
                .then(|| token_copy_snapshot_from(&self.state, self.registry, object_id))
                .flatten();
            let Some(snapshot) = snapshot else {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("the card to copy became stale"));
            };
            let subject = copy.subject;
            if self.object_is_current_battlefield_generation(
                subject.object_id,
                subject.zone_change_generation,
            ) {
                let copied_name = object_display_name(&self.state, self.registry, object_id);
                events.push(self.apply_become_copy(
                    &stack.item,
                    copy,
                    snapshot,
                    &copied_name,
                    spell_label,
                )?);
            }
        } else {
            events.push(ev_log(format!(
                "P{} declines to choose a card to copy.",
                pending.deciding_player
            )));
        }
        let stack = stack.clone();
        self.resume_parked_stack_with_completion(
            stack,
            crate::state::OperationResults::default(),
            events,
        )
    }
}
