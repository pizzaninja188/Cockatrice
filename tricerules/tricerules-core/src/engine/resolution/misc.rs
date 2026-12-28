use super::destruction::{attempt_destroy, DestroyLogStyle, DestroyOutcome, DestroySnapshot};
use super::*;
use tricerules_card_model::PresentationPathComponent;

/// CR 606.3 and 609.4: a resolution grants its controller one independently usable permission
/// for each planeswalker incarnation; the source need not remain on the battlefield.
pub(super) fn grant_chain_veil_loyalty_permission(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    if cx
        .engine
        .state
        .player_idx(cx.controller)
        .is_none_or(|index| cx.engine.state.players[index].has_lost)
    {
        return Ok(EffectOutcome::Continue);
    }
    let state = &mut cx.engine.state;
    let id = state.next_chain_veil_permission_id;
    state.next_chain_veil_permission_id = id.checked_add(1).ok_or(
        EngineError::ProgramInvariant("Chain Veil permission identity overflow"),
    )?;
    state.chain_veil_permissions.push(ChainVeilPermission {
        id,
        player: cx.controller,
        used_walkers: Vec::new(),
    });
    Ok(EffectOutcome::Continue)
}

/// CR 305.2 / 611.2a / 514.2: the resolving controller may play `count` additional lands this
/// turn. The rule effect names that player and no source, so it outlives the spell or ability
/// that made it and ends with the turn's other "this turn" effects in cleanup.
pub(super) fn grant_extra_land_plays_this_turn(cx: &mut EffectCx<'_>, count: u32) -> EffectOutcome {
    push_controller_rule_this_turn(cx, ContinuousEffectKind::ExtraLandPlays(count));
    let lands = if count == 1 {
        "an additional land".to_owned()
    } else {
        format!("up to {count} additional lands")
    };
    cx.events.push(ev_log(format!(
        "{}: P{} may play {lands} this turn",
        cx.spell_label, cx.controller
    )));
    EffectOutcome::Continue
}

/// CR 611.2a / 514.2: a rule for the resolving controller that names no source, so it outlives
/// the spell or ability that made it and ends in this turn's cleanup step.
fn push_controller_rule_this_turn(cx: &mut EffectCx<'_>, kind: ContinuousEffectKind) {
    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Player(cx.controller),
        kind,
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: cx.engine.state.command_index,
    });
}

/// CR 702.11: the resolving controller gains hexproof for the turn.
pub(super) fn gain_player_hexproof_this_turn(cx: &mut EffectCx<'_>) -> EffectOutcome {
    push_controller_rule_this_turn(cx, ContinuousEffectKind::PlayerHexproof);
    cx.events.push(ev_log(format!(
        "{}: P{} gains hexproof until end of turn",
        cx.spell_label, cx.controller
    )));
    EffectOutcome::Continue
}

/// CR 708.5: the resolving controller may look at the other players' face-down creatures this
/// turn. The view of each player reads the rule live, so it covers creatures that appear later.
pub(super) fn look_at_face_down_creatures_this_turn(cx: &mut EffectCx<'_>) -> EffectOutcome {
    push_controller_rule_this_turn(cx, ContinuousEffectKind::LookAtFaceDownCreatures);
    cx.events.push(ev_log(format!(
        "{}: P{} may look at face-down creatures they don't control until end of turn",
        cx.spell_label, cx.controller
    )));
    EffectOutcome::Continue
}

/// CR 101.2 / 601.3: stop the selected players from casting matching spells this turn. The set
/// of players is relative to the resolving controller, who stays its reference point even after
/// leaving the game.
pub(super) fn prohibit_spell_casts_this_turn(
    cx: &mut EffectCx<'_>,
    prohibition: tricerules_card_model::primitives::SpellCastProhibition,
) -> EffectOutcome {
    push_controller_rule_this_turn(cx, ContinuousEffectKind::ProhibitSpellCasts(prohibition));
    let stopped = cx
        .engine
        .state
        .players
        .iter()
        .filter(|player| {
            !player.has_lost
                && super::super::history::relative_player_set_contains(
                    &cx.engine.state,
                    prohibition.players,
                    cx.controller,
                    player.id,
                )
        })
        .map(|player| format!("P{}", player.id))
        .collect::<Vec<_>>()
        .join(", ");
    let spells = if prohibition.spell_type.is_some() {
        "some spells"
    } else {
        "spells"
    };
    cx.events.push(ev_log(format!(
        "{}: {stopped} can't cast {spells} this turn",
        cx.spell_label
    )));
    EffectOutcome::Continue
}

/// CR 716.2a: resolve the level-up ability against its exact source incarnation. The transition
/// event also activates the matching bar ability before the settled public state is published.
pub(super) fn set_class_level(
    cx: &mut EffectCx<'_>,
    level: u32,
) -> Result<EffectOutcome, EngineError> {
    if let Some(source_id) = cx.top.source_permanent_id {
        if let Some(event) =
            cx.engine
                .change_class_level(source_id, cx.top.source_zone_change, level)
        {
            cx.engine.fire_triggers(&[event], cx.events);
        }
    }
    Ok(EffectOutcome::Continue)
}

/// CR 719.3a: the triggered ability marks only the exact Case incarnation that created it.
pub(super) fn solve_case(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    if cx.engine.source_is_current_object(cx.top) {
        cx.engine.state.grant_designation(
            source_id,
            tricerules_card_model::PermanentDesignation::Solved,
        );
    }
    Ok(EffectOutcome::Continue)
}
use crate::engine::presentation::{stack_child_presentation_ref, StackPresentationSource};
use crate::engine::{prepare_and_commit_untaps, set_tapped};

/// Mycosynth Gardens applies a layer-1 copy effect to its exact source incarnation. The target
/// snapshot contains only copiable values; physical identity, counters, attachments, and tapped
/// status remain on the Gardens object.
pub(super) fn copy_target_artifact_with_mana_value_x(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CopyTargetArtifactWithManaValueX { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(target) = cx
        .targets_by_role
        .first()
        .and_then(|targets| targets.first())
        .copied()
    else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    if !cx.engine.source_is_current_object(cx.top)
        || cx
            .engine
            .state
            .objects
            .get(&source_id)
            .is_none_or(|source| source.zone != Zone::Battlefield)
    {
        return Ok(EffectOutcome::Continue);
    }
    let Some(snapshot) = cx.target_token_copy_snapshot_in_role(target, 0) else {
        return Ok(EffectOutcome::Continue);
    };
    cx.engine.install_copy_effect(
        source_id,
        snapshot.values,
        crate::engine::copying::CopyEffectDuration::Indefinite,
    );
    cx.events.push(ev_log(format!(
        "{} becomes a copy of {}.",
        cx.spell_label,
        object_display_name(&cx.engine.state, cx.engine.registry, target),
    )));
    Ok(EffectOutcome::Continue)
}

/// Shuri and Saheeli: the first target becomes a copy of the second. The copied permanent's
/// copiable values are read now and never follow later changes to it (CR 707.2).
pub(super) fn become_copy_of_target(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::BecomeCopyOfTarget {
        duration,
        copy_exception,
        ..
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let current_target = |role: usize| {
        cx.targets_by_role
            .get(role)
            .and_then(|targets| targets.first())
            .copied()
            .filter(|&target| cx.target_is_current_in_role(target, role))
    };
    let (Some(permanent), Some(copied)) = (current_target(0), current_target(1)) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(mut snapshot) = cx.target_token_copy_snapshot_in_role(copied, 1) else {
        return Ok(EffectOutcome::Continue);
    };
    if let Some(exception) = &copy_exception {
        crate::engine::copying::apply_token_copy_exception(&mut snapshot, exception)?;
    }
    let before = object_display_name(&cx.engine.state, cx.engine.registry, permanent);
    let after = object_display_name(&cx.engine.state, cx.engine.registry, copied);
    cx.engine.install_copy_effect(
        permanent,
        snapshot.values,
        match duration {
            EffectDuration::UntilEndOfTurn => {
                crate::engine::copying::CopyEffectDuration::UntilEndOfTurn
            }
            _ => crate::engine::copying::CopyEffectDuration::Indefinite,
        },
    );
    cx.events.push(ev_log(format!(
        "{before} becomes a copy of {after} ({}).",
        cx.spell_label
    )));
    Ok(EffectOutcome::Continue)
}

/// CR 701.27c-f: whether the resolving ability can still change its source's face.
pub(super) fn source_face_can_change(
    engine: &GameEngine,
    top: &StackItem,
    action: tricerules_card_model::primitives::FaceChangeAction,
) -> bool {
    let Some(source_id) = top.source_permanent_id else {
        return false;
    };
    let face_generation = engine
        .state
        .face_change_generation
        .get(&source_id)
        .copied()
        .unwrap_or(0);
    engine.source_is_current_object(top)
        && face_generation == top.source_face_change
        && engine.face_change_destination(source_id, action).is_some()
}

pub(super) fn change_source_face(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ChangeSourceFace { action } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    if source_face_can_change(cx.engine, cx.top, action) {
        cx.engine
            .change_permanent_face(source_id, action, cx.events)?;
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn destroy(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let (subject, prevent_regeneration) = match effect {
        SpellEffectKind::DestroyTargets { targets } => {
            let mut objects = Vec::new();
            for role in 0..targets.len() {
                for object in cx.current_battlefield_targets(role) {
                    if !objects.contains(&object) {
                        objects.push(object);
                    }
                }
            }
            return destroy_objects(cx, objects, false);
        }
        SpellEffectKind::Destroy { subject } => (subject, false),
        SpellEffectKind::DestroyPreventingRegeneration { subject } => (subject, true),
        _ => return Err(EngineError::Illegal("resolution dispatch mismatch")),
    };
    let subjects: Vec<ObjectId> = match &subject {
        EffectSubject::Chosen(_) => cx.current_battlefield_targets(0),
        EffectSubject::Source
        | EffectSubject::AttachedObject
        | EffectSubject::TriggerObject
        | EffectSubject::PreviousEffectObject => {
            resolve_effect_subject(cx.engine, cx.top, cx.targets, &subject)
                .into_iter()
                .collect()
        }
        EffectSubject::PreviousEffectObjects => {
            return Err(EngineError::Illegal(
                "plural previous-object subject is unsupported for destroy",
            ));
        }
        EffectSubject::TargetAlias(_) => {
            return Err(EngineError::Illegal(
                "unlowered target alias reached destroy resolution",
            ));
        }
    };
    destroy_objects(cx, subjects, prevent_regeneration)
}

/// Destroy distinct permanents in one event (CR 603.3b, 700.1).
fn destroy_objects(
    cx: &mut EffectCx<'_>,
    subjects: Vec<ObjectId>,
    prevent_regeneration: bool,
) -> Result<EffectOutcome, EngineError> {
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let effect_result = &mut *cx.effect_result;
    let spell_label = cx.spell_label;

    let zone_snapshot = engine.snapshot_zone_event();
    let snapshots = subjects
        .into_iter()
        .map(|tid| DestroySnapshot::capture(engine, &zone_snapshot, tid, prevent_regeneration))
        .collect::<Result<Vec<_>, _>>()?;
    let mut trigger_events = Vec::new();
    for snapshot in snapshots {
        match attempt_destroy(
            engine,
            snapshot,
            prevent_regeneration,
            spell_label,
            DestroyLogStyle::Subject,
            events,
        )? {
            DestroyOutcome::Indestructible => {}
            DestroyOutcome::Regenerated {
                trigger_events: taps,
            } => trigger_events.extend(taps),
            DestroyOutcome::Destroyed {
                receipt,
                trigger_events: departures,
            } => {
                effect_result.record_cards(receipt)?;
                trigger_events.extend(departures);
            }
        }
    }

    engine.fire_zone_triggers(zone_snapshot, trigger_events, events);
    Ok(EffectOutcome::Continue)
}

pub(super) fn sacrifice(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Sacrifice { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let subjects: Vec<ObjectId> = match &subject {
        EffectSubject::Chosen(_) => cx.current_battlefield_targets(0),
        EffectSubject::Source
        | EffectSubject::AttachedObject
        | EffectSubject::TriggerObject
        | EffectSubject::PreviousEffectObject => {
            resolve_effect_subject(cx.engine, cx.top, cx.targets, &subject)
                .into_iter()
                .collect()
        }
        EffectSubject::PreviousEffectObjects => {
            return Err(EngineError::Illegal(
                "plural previous-object subject is unsupported for sacrifice",
            ));
        }
        EffectSubject::TargetAlias(_) => {
            return Err(EngineError::Illegal(
                "unlowered target alias reached sacrifice resolution",
            ));
        }
    };
    // CR 701.21a: the instructed player cannot sacrifice a permanent they no longer control.
    // Capture every event's effective characteristics before any member of this instruction moves.
    let sacrifices: Vec<_> = subjects
        .into_iter()
        .filter_map(|oid| {
            let object = cx.engine.state.objects.get(&oid)?;
            if object.zone != Zone::Battlefield {
                return None;
            }
            let source = cx.engine.trigger_source_snapshot(oid)?;
            let characteristics = cx.engine.characteristics(oid)?;
            (source.controller == cx.controller).then(|| {
                (
                    oid,
                    object.owner,
                    object_display_name(&cx.engine.state, cx.engine.registry, oid),
                    source,
                    characteristics,
                )
            })
        })
        .collect();
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let mut committed = Vec::new();
    let ids = sacrifices.iter().map(|row| row.0).collect::<Vec<_>>();
    let died = sacrifice_permanents(&mut cx.engine.state, cx.engine.registry, &ids)?;
    for ((oid, owner, name, source, characteristics), died) in sacrifices.into_iter().zip(died) {
        let was_creature = characteristics.is_creature();
        cx.effect_result.record_sacrifice(TriggerObjectRef {
            object_id: source.object_id,
            zone_change_generation: source.zone_change_generation,
            controller_at_event: source.controller,
        });
        // CR 118.12: a replacement destination still pays this sacrifice instruction.
        let receipt = cx
            .engine
            .sacrifice_receipt(cx.controller, &source, &characteristics)?;
        cx.effect_result.record_cards([receipt])?;
        cx.events.push(permanent_moved_event(
            &cx.engine.state,
            oid,
            owner,
            rv1::permanent_moved::Destination::Graveyard,
        ));
        cx.events
            .push(ev_log(format!("{} sacrifices {name}", cx.spell_label)));
        committed.extend(sacrifice_events(source, was_creature, cx.controller, died));
    }
    cx.engine
        .fire_zone_triggers(zone_snapshot, committed, cx.events);
    Ok(EffectOutcome::Continue)
}

/// CR 701.19 / 701.20: tap or untap the single declared target.
///
/// One body for both directions — they differ only in the flag and the log verb. The target is
/// left alone if it is no longer on the battlefield (CR 608.2b: it changed zones after targeting),
/// and a permanent already in the requested state is a legal target that simply does nothing.
fn set_target_tapped(cx: &mut EffectCx<'_>, tapped: bool) -> Result<EffectOutcome, EngineError> {
    let targets = cx.current_battlefield_targets(0);
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let spell_label = cx.spell_label;

    let tap_events = if tapped {
        engine.tap_permanents(cx.controller, &targets)
    } else {
        Vec::new()
    };
    for &tid in &targets {
        let tgt = object_display_name(&engine.state, engine.registry, tid);
        let on_battlefield = engine
            .state
            .objects
            .get(&tid)
            .is_some_and(|o| o.zone == Zone::Battlefield);
        let changed = if !on_battlefield {
            false
        } else if tapped {
            tap_events.iter().any(|event| {
                matches!(event,
                GameEvent::BecameTapped { object, .. } if object.object_id == tid)
            })
        } else {
            set_tapped(&mut engine.state, tid, false)
        };
        if on_battlefield && changed {
            let verb = if tapped { "taps" } else { "untaps" };
            events.push(ev_log(format!("{spell_label} {verb} {tgt}")));
        }
    }
    engine.fire_triggers(&tap_events, events);

    Ok(EffectOutcome::Continue)
}

pub(super) fn tap(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Tap { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if matches!(subject, EffectSubject::Chosen(_)) {
        return set_target_tapped(cx, true);
    }
    let tid = resolve_effect_subject(cx.engine, cx.top, cx.targets, &subject);
    let Some(tid) = tid else {
        return Ok(EffectOutcome::Continue);
    };
    let subject_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
    let on_battlefield = cx
        .engine
        .state
        .objects
        .get(&tid)
        .is_some_and(|object| object.zone == Zone::Battlefield);
    if on_battlefield {
        let tap_events = cx.engine.tap_permanents(cx.controller, &[tid]);
        if !tap_events.is_empty() {
            cx.engine.fire_triggers(&tap_events, cx.events);
            cx.events
                .push(ev_log(format!("{} taps {subject_name}", cx.spell_label)));
        }
    }
    Ok(EffectOutcome::Continue)
}

/// CR 502.3 / 611.2a: keep the targeted permanent from untapping during its controller's next
/// untap step. This is rules state rather than tap state: applying it to an already-tapped or
/// already-untapped permanent is meaningful, and the untap-step handler consumes it either way.
pub(super) fn skip_next_untap(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::SkipNextUntap { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    for tid in cx.current_battlefield_targets(0) {
        let generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&tid)
            .copied()
            .unwrap_or(0);
        cx.engine.state.skip_next_untap.insert((tid, generation));
        let subject_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
        cx.events.push(ev_log(format!(
            "{} keeps {subject_name} from untapping during its controller's next untap step",
            cx.spell_label
        )));
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn untap(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Untap { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let targets = cx.resolve_battlefield_subjects(&subject);
    for tid in prepare_and_commit_untaps(cx.engine, &targets) {
        let subject_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
        cx.events
            .push(ev_log(format!("{} untaps {subject_name}", cx.spell_label)));
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn set_prepared(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::SetPrepared { subject, prepared } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if let Some(id) = cx.resolve_battlefield_subject(&subject) {
        if prepared {
            cx.engine.prepare_permanent(id);
        } else {
            crate::engine::preparation::unprepare_permanent(&mut cx.engine.state, id);
        }
    }
    Ok(EffectOutcome::Continue)
}

/// CR 701.60a: suspect the subject, or make it no longer suspected.
pub(super) fn set_suspected(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::SetSuspected { subject, suspected } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(id) = cx.resolve_battlefield_subject(&subject) else {
        return Ok(EffectOutcome::Continue);
    };
    let changed = if suspected {
        cx.engine.suspect_permanent(id)
    } else {
        cx.engine.end_suspicion(id)
    };
    if changed {
        if suspected {
            // "If you do" after "you may suspect ..." reads the permanent that became suspected.
            let became = cx.engine.trigger_object_ref(id).into_iter().collect();
            cx.effect_result
                .set(crate::state::ProgramValue::PermanentSelection(became));
        }
        let subject_name = object_display_name(&cx.engine.state, cx.engine.registry, id);
        cx.events.push(ev_log(if suspected {
            format!("{} suspects {subject_name}", cx.spell_label)
        } else {
            format!("{}: {subject_name} is no longer suspected", cx.spell_label)
        }));
    }
    Ok(EffectOutcome::Continue)
}

/// CR 702.171a-b: each current battlefield subject becomes saddled until end of turn. A subject
/// that is already saddled stays saddled; the saddle ability may still be activated for it, and
/// doing so is again an event in which it becomes saddled.
pub(super) fn become_saddled(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::BecomeSaddled { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let mut saddled = Vec::new();
    for id in cx.resolve_battlefield_subjects(&subject) {
        let newly_saddled = cx.engine.saddle_permanent(id);
        let Some(event) = cx.engine.record_became_saddled(id) else {
            continue;
        };
        if newly_saddled {
            let subject_name = object_display_name(&cx.engine.state, cx.engine.registry, id);
            cx.events.push(ev_log(format!(
                "{}: {subject_name} becomes saddled",
                cx.spell_label
            )));
        }
        saddled.push(event);
    }
    // CR 603.2: "whenever this creature becomes saddled" observes each subject's event.
    cx.engine.fire_triggers(&saddled, cx.events);
    Ok(EffectOutcome::Continue)
}

/// CR 708.8: turn each current subject face up through the shared transition, which owns
/// prohibitions and the CR 701.40g reveal. A subject already face up is unchanged.
pub(super) fn turn_face_up(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::TurnFaceUp { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let mut turned_face_up = Vec::new();
    for id in cx.resolve_battlefield_subjects(&subject) {
        let outcome = cx.engine.turn_permanent_face_up(id, cx.events);
        let subject_name = object_display_name(&cx.engine.state, cx.engine.registry, id);
        match outcome {
            super::super::turn_face_up::FaceUpOutcome::TurnedFaceUp(object) => {
                cx.events.push(ev_log(format!(
                    "{} turns {subject_name} face up",
                    cx.spell_label
                )));
                turned_face_up.push(object);
            }
            super::super::turn_face_up::FaceUpOutcome::RevealedAndLeftFaceDown => {
                cx.events.push(ev_log(format!(
                    "{}: the revealed card can't be turned face up and stays face down",
                    cx.spell_label
                )))
            }
            super::super::turn_face_up::FaceUpOutcome::Unchanged => {}
        }
    }
    // CR 603.2: each permanent this instruction turned face up is one event, so a "when this
    // is turned face up" ability triggers even when an effect, not the special action, did it.
    // CR 107.3f: an effect that turns it up announces no X, so any X is 0.
    if turned_face_up.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let mut stack = cx.parked_stack();
    stack.set_flat_tail(cx.effect_index.checked_add(1), cx.effect_result.clone());
    if cx
        .engine
        .finish_turning_face_up(turned_face_up, 0, Some(stack), cx.events)?
    {
        Ok(EffectOutcome::Suspended)
    } else {
        Ok(EffectOutcome::Continue)
    }
}

pub(super) fn gain_control(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GainControl { duration, .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(target) = cx.first_current_battlefield_target(0) else {
        return Ok(EffectOutcome::Continue);
    };
    let duration = match duration {
        GainControlDuration::UntilEndOfTurn => EffectDuration::UntilEndOfTurn,
        GainControlDuration::Indefinite => EffectDuration::Indefinite,
        GainControlDuration::WhileYouControlSource => {
            let Some(source_object_id) = cx.top.source_permanent_id else {
                return Ok(EffectOutcome::Continue);
            };
            let source_is_current = cx
                .engine
                .state
                .objects
                .get(&source_object_id)
                .is_some_and(|object| object.zone == Zone::Battlefield)
                && cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&source_object_id)
                    .copied()
                    .unwrap_or(0)
                    == cx.top.source_zone_change;
            let source_controller = cx
                .engine
                .characteristics(source_object_id)
                .map(|characteristics| characteristics.controller);
            if !source_is_current || source_controller != Some(cx.controller) {
                return Ok(EffectOutcome::Continue);
            }
            EffectDuration::WhileSourceControlledBy {
                source_object_id,
                source_zone_change_generation: cx.top.source_zone_change,
                controller: cx.controller,
            }
        }
        GainControlDuration::UntilEndOfControllerNextTurnIfBattlefieldMaximumGreaterThanTargetManaValue {
            filter,
        } => {
            let target_mana_value = cx
                .engine
                .characteristics(target)
                .map_or(0, |characteristics| characteristics.mana_value);
            let maximum = cx.engine.resolve_amount(
                &Amount::Count(CountExpression::battlefield(
                    filter,
                    CohortAggregate::Maximum(ObjectCharacteristic::ManaValue),
                )),
                AmountContext::for_stack_item(cx.top, cx.controller)
                    .with_previous_effect_result(cx.previous_effect_result),
            );
            if maximum > target_mana_value {
                EffectDuration::UntilEndOfNextTurn {
                    player: cx.controller,
                    created_turn_instance: cx.engine.state.turn_instance,
                }
            } else {
                EffectDuration::UntilEndOfTurn
            }
        }
    };
    let duration_label = match duration {
        EffectDuration::UntilEndOfNextTurn { .. } => "until end of its controller's next turn",
        EffectDuration::WhileSourceControlledBy { .. } => "for as long as you control its source",
        EffectDuration::Indefinite => "indefinitely",
        _ => "until end of turn",
    };
    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: Some(cx.top.id),
        affected: AffectedScope::Single(target),
        kind: ContinuousEffectKind::Layer2Control {
            controller: ControllerReference::Fixed(cx.controller),
        },
        condition: None,
        duration,
        timestamp: cx.engine.state.command_index,
    });
    cx.engine.reindex_battlefield_control(cx.events)?;
    cx.events.push(ev_log(format!(
        "{} changes control of {} {duration_label}",
        cx.spell_label,
        object_display_name(&cx.engine.state, cx.engine.registry, target),
    )));
    Ok(EffectOutcome::Continue)
}

/// The target player gains control of each still-legal target permanent, all at once.
pub(super) fn target_player_gains_control(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    cx.effect_result.record_count(
        tricerules_card_model::primitives::CountResultKind::PermanentsGained,
        0,
    );
    let Some(recipient) = cx
        .targets_by_role
        .first()
        .and_then(|targets| targets.first())
        .copied()
        .filter(|&player| cx.target_is_current_in_role(player, 0))
        .map(|player| player as PlayerId)
    else {
        return Ok(EffectOutcome::Continue);
    };
    let controlled_by_recipient = |engine: &GameEngine, id: ObjectId| {
        engine
            .characteristics(id)
            .is_some_and(|characteristics| characteristics.controller == recipient)
    };
    let given = cx
        .current_battlefield_targets(1)
        .into_iter()
        .filter(|&id| !controlled_by_recipient(cx.engine, id))
        .collect::<Vec<_>>();
    for &id in &given {
        cx.engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(cx.top.id),
            affected: AffectedScope::Single(id),
            kind: ContinuousEffectKind::Layer2Control {
                controller: ControllerReference::Fixed(recipient),
            },
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: cx.engine.state.command_index,
        });
    }
    cx.engine.reindex_battlefield_control(cx.events)?;
    let gained = given
        .into_iter()
        .filter(|&id| controlled_by_recipient(cx.engine, id))
        .collect::<Vec<_>>();
    for &id in &gained {
        cx.events.push(ev_log(format!(
            "P{recipient} gains control of {}.",
            object_display_name(&cx.engine.state, cx.engine.registry, id)
        )));
    }
    cx.effect_result.record_count(
        tricerules_card_model::primitives::CountResultKind::PermanentsGained,
        gained.len() as u32,
    );
    Ok(EffectOutcome::Continue)
}

/// CR 701.12a-b: both permanents change control at once, or neither does.
pub(super) fn exchange_control(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let targets = cx.current_battlefield_targets(0);
    let controllers = targets
        .iter()
        .filter_map(|&id| cx.engine.controller_of(id))
        .collect::<Vec<_>>();
    let (&[first, second], &[first_controller, second_controller]) =
        (targets.as_slice(), controllers.as_slice())
    else {
        return Ok(EffectOutcome::Continue);
    };
    if first_controller == second_controller {
        return Ok(EffectOutcome::Continue);
    }
    for (id, recipient) in [(first, second_controller), (second, first_controller)] {
        cx.engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(cx.top.id),
            affected: AffectedScope::Single(id),
            kind: ContinuousEffectKind::Layer2Control {
                controller: ControllerReference::Fixed(recipient),
            },
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: cx.engine.state.command_index,
        });
    }
    cx.engine.reindex_battlefield_control(cx.events)?;
    for (id, recipient) in [(first, second_controller), (second, first_controller)] {
        cx.events.push(ev_log(format!(
            "P{recipient} gains control of {}.",
            object_display_name(&cx.engine.state, cx.engine.registry, id)
        )));
    }
    Ok(EffectOutcome::Continue)
}

/// CR 611.2a / 613.1b: Coveted Jewel's trigger changes control of its exact source permanent to
/// the event-time attacking player. The effect is untargeted and remains until the artifact leaves.
pub(super) fn give_control_of_source_to_attacking_player(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    if !cx.engine.source_is_current_object(cx.top) {
        return Ok(EffectOutcome::Continue);
    }
    let Some(attacking_player) = player_recipients(
        cx,
        tricerules_card_model::primitives::PlayerRecipient::TriggeringAttackingPlayer,
    )
    .first()
    .copied() else {
        return Ok(EffectOutcome::Continue);
    };

    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: Some(source_id),
        affected: AffectedScope::Single(source_id),
        kind: ContinuousEffectKind::Layer2Control {
            controller: ControllerReference::Fixed(attacking_player),
        },
        condition: None,
        duration: EffectDuration::Indefinite,
        timestamp: cx.engine.state.command_index,
    });
    cx.engine.reindex_battlefield_control(cx.events)?;
    cx.events.push(ev_log(format!(
        "P{attacking_player} gains control of {}.",
        object_display_name(&cx.engine.state, cx.engine.registry, source_id)
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn create_delayed_trigger(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    create_delayed_trigger_inner(cx, effect, None, None)
}

pub(super) fn create_repeating_delayed_trigger(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateRepeatingDelayedTrigger {
        damaged_player,
        duration,
        ability,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let damaged_player = match damaged_player {
        None => None,
        Some(player) => match player_recipients(cx, player).first() {
            Some(&player) => Some(player),
            None => return Ok(EffectOutcome::Continue),
        },
    };
    let (controller, created_turn_instance) = (cx.controller, cx.engine.state.turn_instance);
    let matcher = match &ability.trigger {
        TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer { cardinality, .. } => {
            EventObserverMatcher::CreatureCombatDamageToPlayerThisTurn {
                controller,
                created_turn_instance,
                damaged_player,
                cardinality: *cardinality,
            }
        }
        TriggerCondition::WheneverCreatureDies { .. } => {
            EventObserverMatcher::CreatureDiesThisTurn {
                controller,
                created_turn_instance,
            }
        }
        TriggerCondition::WheneverPlayerCastsSpell { .. } => {
            EventObserverMatcher::PlayerCastsSpell {
                duration: match duration {
                    tricerules_card_model::primitives::RepeatingTriggerDuration::ThisTurn => EffectDuration::UntilEndOfTurn,
                    tricerules_card_model::primitives::RepeatingTriggerDuration::UntilEndOfYourNextTurn => {
                        EffectDuration::UntilEndOfNextTurn {
                            player: controller,
                            created_turn_instance,
                        }
                    }
                },
            }
        }
        _ => {
            return Err(EngineError::Illegal(
                "repeating delayed observer has an unsupported trigger condition",
            ))
        }
    };
    create_delayed_trigger_inner(
        cx,
        SpellEffectKind::CreateDelayedTrigger {
            subject: None,
            affected_player: None,
            ability,
        },
        Some(matcher),
        None,
    )
}

pub(super) fn create_watched_combat_draw_until_next_turn(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { ability, .. } = effect else {
        return Err(EngineError::Illegal("watched combat draw profile missing"));
    };
    let targets = cx.current_battlefield_targets(0);
    for object_id in targets {
        let object = &cx.engine.state.objects[&object_id];
        let watched = TriggerObjectRef {
            object_id,
            zone_change_generation: cx
                .engine
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            controller_at_event: object.controller,
        };
        let matcher = EventObserverMatcher::WatchedObjectCombatDamageUntilControllerNextTurn {
            controller: cx.controller,
            created_turn_instance: cx.engine.state.turn_instance,
        };
        create_delayed_trigger_inner(
            cx,
            SpellEffectKind::CreateDelayedTrigger {
                subject: None,
                affected_player: None,
                ability: ability.clone(),
            },
            Some(matcher),
            Some(watched),
        )?;
    }
    Ok(EffectOutcome::Continue)
}

fn create_delayed_trigger_inner(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
    matcher_override: Option<EventObserverMatcher>,
    watched_override: Option<TriggerObjectRef>,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateDelayedTrigger {
        subject,
        affected_player,
        ability,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    // Only this registry-validated child consumes an inline, independently owned cohort.
    // Capture the already-revalidated role targets, including an intentionally empty selection.
    let delayed_phasing_cohort =
        if ability.effect.as_slice() == [SpellEffectKind::PhaseOutObservedObjects] {
            let current = cx.current_battlefield_targets(0);
            if current.len() > 2 {
                return Err(EngineError::ProgramInvariant(
                    "delayed phasing exceeded its two-target profile",
                ));
            }
            let mut cohort = [None; 2];
            for (slot, object_id) in current.into_iter().enumerate() {
                let receipt = cx.target_receipt_in_role(object_id, 0).ok_or(
                    EngineError::ProgramInvariant("delayed phasing lost its target receipt"),
                )?;
                cohort[slot] = Some(TriggerObjectRef {
                    object_id,
                    zone_change_generation: receipt.zone_change_generation.ok_or(
                        EngineError::ProgramInvariant("delayed phasing target has no generation"),
                    )?,
                    controller_at_event: cx.engine.controller_of(object_id).ok_or(
                        EngineError::ProgramInvariant("delayed phasing target has no controller"),
                    )?,
                });
            }
            Some(cohort)
        } else {
            None
        };
    let memory_jar_delayed = matches!(
        ability.effect.as_slice(),
        [
            SpellEffectKind::Discard {
                who: PlayerRecipient::EachPlayer,
                quantity: tricerules_card_model::primitives::DiscardQuantity::All
            },
            SpellEffectKind::ReturnMemoryJarHands
        ]
    ) && ability.trigger == TriggerCondition::AtBeginningOfNextEndStep;
    let memory_jar_cohort =
        if memory_jar_delayed {
            let key = cx.top.id;
            if cx
                .engine
                .state
                .player_idx(cx.controller)
                .is_none_or(|index| cx.engine.state.players[index].has_lost)
            {
                cx.engine.state.memory_jar_cohorts.remove(&key);
                return Ok(EffectOutcome::Continue);
            }
            let cohort = cx.engine.state.memory_jar_cohorts.get(&key).ok_or(
                EngineError::ProgramInvariant("Memory Jar delayed trigger lost its hand cohort"),
            )?;
            if cohort.controller != cx.controller {
                return Err(EngineError::ProgramInvariant(
                    "Memory Jar delayed trigger has the wrong controller",
                ));
            }
            Some(key)
        } else {
            None
        };
    let affected_player = match affected_player {
        Some(PlayerRecipient::ProgramInputPlayer) => {
            let Some(crate::state::ProgramValue::TargetedSpellController(Some(player))) =
                cx.previous_effect_result.value(|value| {
                    matches!(
                        value,
                        crate::state::ProgramValue::TargetedSpellController(_)
                    )
                })
            else {
                // A missing typed capture must not silently bind the delayed ability to its
                // controller. A resolving counter effect publishes this only for a legal target.
                return Ok(EffectOutcome::Continue);
            };
            Some(*player)
        }
        Some(_) => {
            return Err(EngineError::Illegal(
                "delayed trigger affected_player requires a single captured player",
            ));
        }
        None => None,
    };
    let exact_previous = if matches!(subject, Some(EffectSubject::PreviousEffectObject)) {
        match cx.previous_effect_result.object_refs() {
            [] => None,
            [object] => Some(*object),
            _ => {
                return Err(EngineError::Illegal(
                    "CreateDelayedTrigger PreviousEffectObject requires a single exact object",
                ));
            }
        }
    } else {
        None
    };
    let token_copy_cohort =
        if matches!(subject, Some(EffectSubject::PreviousEffectObjects)) {
            let cohort = cx.previous_effect_result.token_copy_batch().ok_or(EngineError::Illegal(
            "CreateDelayedTrigger PreviousEffectObjects requires a token-copy batch receipt",
        ))?.to_vec();
            if cohort.is_empty() {
                return Ok(EffectOutcome::Continue);
            }
            Some(cohort)
        } else {
            None
        };
    let emblem_object = matches!(subject, Some(EffectSubject::TriggerObject))
        .then_some(cx.top.trigger_context.emblem_graveyard_object)
        .flatten();
    let watched = if delayed_phasing_cohort.is_some() {
        None
    } else if let Some(object) = watched_override.or(emblem_object) {
        Some(object)
    } else if let Some(subject) = subject.as_ref() {
        let watched_id = match subject {
            EffectSubject::Source
            | EffectSubject::AttachedObject
            | EffectSubject::TriggerObject => {
                resolve_effect_subject(cx.engine, cx.top, cx.targets, subject)
            }
            EffectSubject::PreviousEffectObject => exact_previous.map(|object| object.object_id),
            EffectSubject::PreviousEffectObjects => token_copy_cohort
                .as_ref()
                .and_then(|cohort| cohort.first())
                .map(|object| object.object_id),
            EffectSubject::Chosen(_) => cx.first_current_battlefield_target(0),
            EffectSubject::TargetAlias(_) => {
                return Err(EngineError::Illegal(
                    "unlowered target alias reached delayed-trigger resolution",
                ));
            }
        };
        let Some(watched_id) = watched_id else {
            return Ok(EffectOutcome::Continue);
        };
        let watched = if let Some(previous) = exact_previous {
            previous
        } else if let Some(primary) = token_copy_cohort
            .as_ref()
            .and_then(|cohort| cohort.first())
            .copied()
        {
            primary
        } else {
            let Some(watched_object) = cx.engine.state.objects.get(&watched_id) else {
                return Ok(EffectOutcome::Continue);
            };
            if watched_object.zone != Zone::Battlefield {
                return Ok(EffectOutcome::Continue);
            }
            TriggerObjectRef {
                object_id: watched_id,
                zone_change_generation: cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&watched_id)
                    .copied()
                    .unwrap_or(0),
                controller_at_event: watched_object.controller,
            }
        };
        Some(watched)
    } else if matcher_override.is_some()
        || memory_jar_delayed
        || matches!(
            ability.trigger,
            TriggerCondition::AtBeginningOfNextTurnUpkeep | TriggerCondition::AtEndOfCombat
        )
    {
        None
    } else {
        return Err(EngineError::Illegal(
            "subjectless delayed trigger requires a temporal trigger condition",
        ));
    };
    let card_name = cx.spell_label.to_owned();
    let program_definition = if ability.program.is_some() {
        let mut definition = match cx.top.ability_program_owner() {
            Some(tricerules_card_model::ProgramOwnerId::Ability(definition)) => definition,
            Some(_) => {
                return Err(EngineError::ProgramInvariant(
                    "authored delayed child has no immutable parent ability definition",
                ));
            }
            None if is_spell_stack_item_for_delayed_child(cx.top) => {
                let face = cx
                    .engine
                    .registry
                    .get(&cx.top.card_id)
                    .and_then(|card| card.face(cx.top.face_index))
                    .ok_or(EngineError::ProgramInvariant(
                        "authored delayed spell child has no exact face definition",
                    ))?;
                tricerules_card_model::AbilityDefinitionId {
                    card_id: cx.top.card_id.clone(),
                    face_id: face.face_id.clone(),
                    ability_path: Vec::new(),
                }
            }
            None => {
                return Err(EngineError::ProgramInvariant(
                    "authored delayed child has no immutable parent ability definition",
                ));
            }
        };
        definition.ability_path.push(ability.ability_id.clone());
        let owner = tricerules_card_model::ProgramOwnerId::ability(definition.clone());
        let compiled = cx
            .engine
            .registry
            .compiled_program_for_owner(&owner)
            .ok_or(EngineError::ProgramInvariant(
                "authored delayed child has no exact compiled Program owner",
            ))?;
        if compiled.owner != owner {
            return Err(EngineError::ProgramInvariant(
                "authored delayed child compiled owner does not match its exact definition",
            ));
        }
        Some(definition)
    } else {
        None
    };
    let matcher = if let Some(matcher) = matcher_override {
        matcher
    } else {
        match ability.trigger {
            TriggerCondition::AtBeginningOfNextEndStep => {
                EventObserverMatcher::AtBeginningOfNextEndStep
            }
            TriggerCondition::AtEndOfCombat => EventObserverMatcher::AtEndOfCombat,
            TriggerCondition::AtBeginningOfControllerNextTurnEndStep => {
                EventObserverMatcher::AtBeginningOfControllerNextTurnEndStep {
                    controller: cx.controller,
                    created_turn_instance: cx.engine.state.turn_instance,
                    target_turn_instance: None,
                }
            }
            TriggerCondition::AtBeginningOfNextTurnUpkeep => {
                EventObserverMatcher::AtBeginningOfNextTurnUpkeep {
                    created_turn_instance: cx.engine.state.turn_instance,
                    target_turn_instance: None,
                }
            }
            TriggerCondition::WhenControllerLosesControlOf => {
                EventObserverMatcher::WhenControllerLosesControlOf
            }
            TriggerCondition::WhenWatchedObjectDiesThisTurn => {
                EventObserverMatcher::WhenWatchedObjectDiesThisTurn
            }
            TriggerCondition::WhenWatchedObjectDiesOrIsExiled => {
                EventObserverMatcher::WhenWatchedObjectDiesOrIsExiled
            }
            _ => {
                return Err(EngineError::Illegal(
                    "delayed trigger has a non-delayed condition",
                ));
            }
        }
    };
    // "Prevented this way" counts from the shield's creation, which is this ability's too.
    let damage_prevention_shield = ability
        .reads_damage_prevented_this_way()
        .then(|| cx.previous_effect_result.damage_prevention_shield())
        .flatten();
    if let Some(shield) = damage_prevention_shield {
        cx.engine
            .state
            .prevented_damage_tallies
            .entry(shield)
            .or_insert(0);
    }
    let ability_text = ability.fallback_text(&card_name);
    let parent = cx
        .engine
        .state
        .stack_presentations
        .get(&cx.top.id)
        .and_then(|stack| stack.primary.as_ref());
    let presentation = stack_child_presentation_ref(
        cx.engine.registry,
        &cx.top.card_id,
        cx.top.face_index,
        StackPresentationSource::for_stack(parent, cx.top.ability_text.is_none()),
        PresentationPathComponent::Ability(ability.ability_id.clone()),
        &ability.presentation,
        ability_text,
    );
    if let Some(cohort) = token_copy_cohort {
        let primary = watched.ok_or(EngineError::Illegal("delayed token cohort missing"))?;
        let key = (primary.object_id, primary.zone_change_generation);
        if cx.engine.state.observed_object_cohorts.contains_key(&key) {
            return Err(EngineError::Illegal("delayed token cohort already exists"));
        }
        cx.engine.state.observed_object_cohorts.insert(key, cohort);
    }
    cx.engine
        .state
        .active_event_observers
        .push(ActiveEventObserver {
            watched,
            matcher,
            payload: EventObserverPayload::StageDelayedTrigger(Box::new(DelayedTriggerPayload {
                source: cx.top.created_ability_source(cx.controller),
                controller: cx.controller,
                affected_player,
                memory_jar_cohort,
                damage_prevention_shield,
                delayed_phasing_cohort,
                card_id: cx.top.card_id.clone(),
                card_name,
                source_face_index: cx.top.face_index,
                presentation,
                program_definition,
                ability: *ability,
            })),
        });
    Ok(EffectOutcome::Continue)
}

/// A spell-face delayed child binds to the exact printed face even when the resolving spell is a
/// copy. Ability occurrences and parentless granted abilities must keep their existing closed
/// identity rules; source objects are deliberately not consulted here.
fn is_spell_stack_item_for_delayed_child(top: &StackItem) -> bool {
    top.ability_text.is_none()
        && !top.is_triggered
        && top.ability_index.is_none()
        && top.activated_ability.is_none()
        && top.activated_ability_occurrence.is_none()
        && top.triggered_ability.is_none()
        && top.trigger_use_key.is_none()
}

fn attach_equipment_source(
    cx: &mut EffectCx<'_>,
    effect_name: &str,
) -> Result<EffectOutcome, EngineError> {
    let target_id = cx.first_current_battlefield_target(0);
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let spell_label = cx.spell_label;

    let equip_oid = match top.source_permanent_id {
        Some(id) => id,
        None => {
            events.push(ev_log(format!(
                "{spell_label}: {effect_name} has no source permanent."
            )));
            return Ok(EffectOutcome::Continue);
        }
    };
    if !engine.source_is_current_object(top) {
        events.push(ev_log(format!(
            "{spell_label}: attachment source is no longer the same object."
        )));
        return Ok(EffectOutcome::Continue);
    }
    if let Some(target_id) = target_id {
        if super::super::targeting::equipment_attachment_legal(engine, equip_oid, target_id) {
            let tgt = object_display_name(&engine.state, engine.registry, target_id);
            let eq_name = object_display_name(&engine.state, engine.registry, equip_oid);
            let recipient = AttachmentRecipient::Object(target_id);
            let changed = engine.state.objects[&equip_oid].attached_to != Some(recipient);
            if changed {
                engine
                    .state
                    .objects
                    .get_mut(&equip_oid)
                    .expect("source exists")
                    .attached_to = Some(recipient);
                let timestamp = engine.state.command_index;
                for effect in &mut engine.state.continuous_effects {
                    if effect.source_id == Some(equip_oid)
                        && effect.duration == EffectDuration::WhileSourceOnBattlefield
                    {
                        effect.timestamp = timestamp;
                    }
                }
            }
            events.push(ev_log(format!(
                "{spell_label} attaches {eq_name} to {tgt}."
            )));
        }
    }

    Ok(EffectOutcome::Continue)
}

fn attach_equipment_subject(
    cx: &EffectCx<'_>,
    subject: &EffectSubject,
    chosen_role: &mut usize,
) -> Option<ObjectId> {
    match subject {
        EffectSubject::Chosen(_) => {
            let object = cx.first_current_battlefield_target(*chosen_role);
            *chosen_role += 1;
            object
        }
        EffectSubject::PreviousEffectObject => cx.previous_battlefield_object(),
        EffectSubject::PreviousEffectObjects => None,
        EffectSubject::Source => resolve_effect_subject(cx.engine, cx.top, &[], subject),
        EffectSubject::AttachedObject | EffectSubject::TriggerObject => None,
        EffectSubject::TargetAlias(_) => None,
    }
}

pub(super) fn attach_equipment(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::AttachEquipment {
        equipment,
        creature,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let mut chosen_role = 0;
    let Some(equipment_id) = attach_equipment_subject(cx, &equipment, &mut chosen_role) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(creature_id) = attach_equipment_subject(cx, &creature, &mut chosen_role) else {
        return Ok(EffectOutcome::Continue);
    };
    attach_equipment_ids(
        cx.engine,
        equipment_id,
        creature_id,
        cx.spell_label,
        cx.events,
    );
    Ok(EffectOutcome::Continue)
}

/// Commit one already-resolved Equipment/creature pair through the shared current attachment
/// legality check. The receipt-based Program path uses this same seam after filtering its exact
/// token cohort, while ordinary target and Vow paths keep their existing subject resolution.
pub(in crate::engine) fn attach_equipment_ids(
    engine: &mut GameEngine,
    equipment_id: ObjectId,
    creature_id: ObjectId,
    spell_label: &str,
    events: &mut Vec<rv1::RuledEvent>,
) -> bool {
    if !super::super::targeting::equipment_attachment_legal(engine, equipment_id, creature_id) {
        return false;
    }

    commit_equipment_attachment(engine, equipment_id, creature_id, spell_label, events)
}

pub(super) fn attach_source(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::AttachSource { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    attach_equipment_source(cx, "AttachSource")
}

pub(super) fn equip(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Equip { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    attach_equipment_source(cx, "equip ability")
}

pub(super) fn equip_planeswalker(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::EquipPlaneswalker { target } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(target_id) = cx.first_current_battlefield_target(0) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(equipment_id) = cx.top.source_permanent_id else {
        cx.events.push(ev_log(format!(
            "{}: equip planeswalker has no source permanent.",
            cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    };
    if !cx.engine.source_is_current_object(cx.top) {
        return Ok(EffectOutcome::Continue);
    }

    let source = cx.engine.characteristics(equipment_id);
    let source_is_attachable = source.as_ref().is_some_and(|characteristics| {
        characteristics.has_type("Equipment") && !characteristics.is_creature()
    });
    let target_is_legal = super::super::targeting::target_filter_legal_at_resolution(
        cx.engine,
        &target,
        target_id,
        cx.top.controller,
        &TargetSourceIdentity::for_stack_item(cx.engine, cx.top),
        cx.top.trigger_context,
    );
    let can_attach = equipment_id != target_id
        && source_is_attachable
        && target_is_legal
        && cx
            .engine
            .characteristics(target_id)
            .is_some_and(|characteristics| {
                characteristics.has_type("Planeswalker")
                    && characteristics.controller == cx.top.controller
            })
        && super::super::targeting::attachment_protection_legal(
            cx.engine,
            AttachmentRecipient::Object(target_id),
            equipment_id,
        );
    if can_attach {
        commit_equipment_attachment(
            cx.engine,
            equipment_id,
            target_id,
            cx.spell_label,
            cx.events,
        );
    }
    Ok(EffectOutcome::Continue)
}

/// Commit a pair after its operation-specific legality checks. Ordinary Equip and the exact
/// planeswalker-only Equip path share only the relation/timestamp mutation.
fn commit_equipment_attachment(
    engine: &mut GameEngine,
    equipment_id: ObjectId,
    recipient_id: ObjectId,
    spell_label: &str,
    events: &mut Vec<rv1::RuledEvent>,
) -> bool {
    let recipient = AttachmentRecipient::Object(recipient_id);
    if engine
        .state
        .objects
        .get(&equipment_id)
        .is_some_and(|equipment| equipment.attached_to == Some(recipient))
    {
        return true;
    }
    let Some(equipment) = engine.state.objects.get_mut(&equipment_id) else {
        return false;
    };
    equipment.attached_to = Some(recipient);
    let timestamp = engine.state.command_index;
    for continuous in &mut engine.state.continuous_effects {
        if continuous.source_id == Some(equipment_id)
            && continuous.duration == EffectDuration::WhileSourceOnBattlefield
        {
            continuous.timestamp = timestamp;
        }
    }
    let equipment_name = object_display_name(&engine.state, engine.registry, equipment_id);
    let recipient_name = object_display_name(&engine.state, engine.registry, recipient_id);
    events.push(ev_log(format!(
        "{spell_label} attaches {equipment_name} to {recipient_name}."
    )));
    true
}

pub(super) fn prevent_next_damage(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PreventNextDamage { amount, subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let target = match &subject {
        // A chosen recipient can be a player, which no permanent-valued subject resolves.
        EffectSubject::Chosen(_) => cx
            .targets
            .first()
            .copied()
            .filter(|&target| cx.target_is_current_in_role(target, 0)),
        _ => resolve_effect_subject(cx.engine, cx.top, cx.targets, &subject),
    };
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;

    // CR 614.1a: place a damage prevention shield on the target object or player.
    if let Some(tid) = target {
        let shield = engine.add_damage_prevention(
            Some(cx.top),
            cx.spell_label,
            DamagePreventionScope::Recipient(tid),
            DamagePreventionAmount::Remaining(amount),
        );
        cx.effect_result.record_damage_prevention_shield(shield);
        let tgt_name = if let Some(pi) = engine.state.player_idx(tid as i32) {
            format!("P{}", engine.state.players[pi].id)
        } else {
            object_display_name(&engine.state, engine.registry, tid)
        };
        events.push(ev_log(format!(
            "Prevention shield: the next {amount} damage to {tgt_name} is prevented."
        )));
    }

    Ok(EffectOutcome::Continue)
}

pub(super) fn prevent_all_combat_damage_turn(
    cx: &mut EffectCx<'_>,
    _effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;

    // CR 614.1a: prevent all combat damage this turn (Fog, Holy Day).
    engine.add_classified_damage_prevention(
        Some(cx.top),
        cx.spell_label,
        DamagePreventionScope::AnyRecipient,
        PreventedDamageClass::Combat,
        DamagePreventionAmount::All,
    );
    events.push(ev_log(
        "All combat damage is prevented this turn.".to_string(),
    ));

    Ok(EffectOutcome::Continue)
}

pub(super) fn prevent_all_combat_damage_to_target_turn(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PreventAllCombatDamageToTargetTurn { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(target_id) = cx.first_current_battlefield_target(0) else {
        return Ok(EffectOutcome::Continue);
    };
    let generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&target_id)
        .copied()
        .unwrap_or(0);
    let target_name = object_display_name(&cx.engine.state, cx.engine.registry, target_id);
    cx.engine.add_classified_damage_prevention(
        Some(cx.top),
        cx.spell_label,
        DamagePreventionScope::RecipientInstance {
            object_id: target_id,
            zone_change_generation: generation,
        },
        PreventedDamageClass::Combat,
        DamagePreventionAmount::All,
    );
    cx.events.push(ev_log(format!(
        "All combat damage that would be dealt to {target_name} this turn is prevented."
    )));

    Ok(EffectOutcome::Continue)
}

pub(super) fn prevent_all_combat_damage_by_target_turn(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PreventAllCombatDamageByTargetTurn { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(object_id) = cx.first_current_battlefield_target(0) else {
        return Ok(EffectOutcome::Continue);
    };
    let zone_change_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    cx.engine.add_classified_damage_prevention(
        Some(cx.top),
        cx.spell_label,
        DamagePreventionScope::SourceInstance {
            object_id,
            zone_change_generation,
        },
        PreventedDamageClass::Combat,
        DamagePreventionAmount::All,
    );
    let target_name = object_display_name(&cx.engine.state, cx.engine.registry, object_id);
    cx.events.push(ev_log(format!(
        "All combat damage that would be dealt by {target_name} this turn is prevented."
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn damage_cant_be_prevented_this_turn(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DamageCantBePreventedThisTurn = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    cx.engine
        .state
        .damage_prevention_prohibitions
        .push(DamagePreventionProhibition {
            source_id: Some(cx.top.id),
        });
    cx.events
        .push(ev_log("Damage can't be prevented this turn.".to_string()));
    Ok(EffectOutcome::Continue)
}

/// CR 605.3b: mana-ability output is added by the immediate mana-ability path, never by stack
/// resolution. Card validation rejects it in every stack-resolving ability, so reaching this
/// arm is an engine invariant failure rather than an ability that silently adds nothing.
pub(super) fn produce_mana(
    _cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let (SpellEffectKind::ProduceMana { .. }
    | SpellEffectKind::ProduceManaFromOpponentLands { .. }
    | SpellEffectKind::ProduceManaForEach { .. }
    | SpellEffectKind::ProduceManaOfChosenColor { .. }
    | SpellEffectKind::ProduceManaForEachColorAmong { .. }
    | SpellEffectKind::ProduceSplitManaFromRemovedStorageCounters { .. }) = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    Err(EngineError::Illegal(
        "mana-ability output reached stack resolution; stack abilities add mana with AddMana",
    ))
}

pub(super) fn add_mana(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let firebending = matches!(effect, SpellEffectKind::Firebending { .. });
    let (amount, retention) = match effect {
        SpellEffectKind::AddMana { amount, retention } => (amount, retention),
        // CR 702.189a: firebending N adds N {R} that lasts until end of combat.
        SpellEffectKind::Firebending { amount } => (
            tricerules_card_model::ManaAmount {
                r: amount,
                ..Default::default()
            },
            tricerules_card_model::primitives::ManaRetention::EndOfCombat,
        ),
        _ => return Err(EngineError::Illegal("resolution dispatch mismatch")),
    };
    let outcome = add_mana_to_controller(cx, amount, retention)?;
    if firebending {
        cx.engine
            .record_bend(cx.controller, crate::state::BendKind::Fire, cx.events);
    }
    Ok(outcome)
}

/// CR 608.2: the controller chooses one offered bag of mana as this spell or stack ability
/// resolves. The first dispatch parks a labeled branch per option; the resumed dispatch reads
/// the stored index and adds exactly that option before later instructions (such as a draw) run.
pub(super) fn add_chosen_mana(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    use tricerules_card_model::primitives::{ResolutionBranchDef, ResolutionCost};
    let SpellEffectKind::AddChosenMana { options, retention } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if let Some(choice) = cx
        .top
        .resolution_branch_choices
        .get(&cx.effect_index)
        .copied()
        .flatten()
    {
        let amount = *options
            .get(choice)
            .ok_or(EngineError::Illegal("mana choice became stale"))?;
        return add_mana_to_controller(cx, amount, retention);
    }
    let branches = options
        .iter()
        .enumerate()
        .map(|(index, amount)| ResolutionBranchDef {
            branch_id: tricerules_card_model::ChoiceId::new(format!("mana_option_{index}"))
                .expect("indexed mana option ids are valid"),
            presentation: tricerules_card_model::ChoicePresentation::Generated,
            runtime_fallback: Some(format!("Add {}.", amount.symbol_text())),
            cost: ResolutionCost::None,
            requirement: Default::default(),
            effects: Vec::new(),
        })
        .collect();
    super::choices::park_resolution_branches(cx, false, branches)
}

fn add_mana_to_controller(
    cx: &mut EffectCx<'_>,
    amount: tricerules_card_model::ManaAmount,
    retention: tricerules_card_model::primitives::ManaRetention,
) -> Result<EffectOutcome, EngineError> {
    let Some(player_idx) = cx.engine.state.player_idx(cx.top.controller) else {
        return Err(EngineError::UnknownPlayer(cx.top.controller));
    };
    // CR 107.4h: the resolving spell, or an ability's source, is the mana's source.
    let snow = cx
        .engine
        .mana_source_is_snow(cx.top.source_permanent_id.unwrap_or(cx.top.id));
    cx.engine.state.players[player_idx].mana_pool.add(
        crate::state::ManaProvenance::new(snow, retention, None),
        crate::state::ManaCounts::from_amount(amount),
    );
    Ok(EffectOutcome::Continue)
}

pub(super) fn regenerate(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Regenerate { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let tid = if matches!(subject, EffectSubject::Chosen(_)) {
        cx.first_current_battlefield_target(0)
    } else {
        resolve_effect_subject(cx.engine, cx.top, cx.targets, &subject)
    };
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let spell_label = cx.spell_label;
    if let Some(tid) = tid.filter(|tid| {
        engine
            .state
            .objects
            .get(tid)
            .is_some_and(|object| object.zone == Zone::Battlefield)
    }) {
        let tgt = object_display_name(&engine.state, engine.registry, tid);
        if let Some(o) = engine.state.objects.get_mut(&tid) {
            o.regeneration_shields += 1;
        }
        events.push(ev_log(format!(
            "{tgt} has a regeneration shield ({spell_label})."
        )));
    }

    Ok(EffectOutcome::Continue)
}

pub(super) fn none(
    _cx: &mut EffectCx<'_>,
    _effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    Ok(EffectOutcome::Continue)
}

pub(super) fn aura_attach(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::AuraAttach { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let spell_label = cx.spell_label;

    if let Some(obj) = engine.state.objects.get(&top.id) {
        if obj.zone == Zone::Battlefield {
            let Some(recipient) = obj.attached_to else {
                return Ok(EffectOutcome::Continue);
            };
            let tgt = match recipient {
                AttachmentRecipient::Object(object_id) => {
                    object_display_name(&engine.state, engine.registry, object_id)
                }
                AttachmentRecipient::Player(player_id) => format!("P{player_id}"),
            };
            events.push(rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::AuraAttached(rv1::AuraAttached {
                    aura_object_id: top.id,
                    attachment_recipient: Some(attachment_recipient_proto(recipient)),
                })),
            });
            events.push(ev_log(format!("{spell_label} attaches to {tgt}.")));
        }
    }

    Ok(EffectOutcome::Continue)
}

#[cfg(test)]
mod delayed_trigger_tests {
    use super::*;

    fn engine(seed: u64) -> GameEngine {
        GameEngine::new_with_default_decks(tricerules_cards::registry::global(), seed, &[0, 1], 20)
            .expect("delayed-trigger runtime fixture engine")
    }

    fn delayed_spell_item() -> StackItem {
        StackItem {
            phyrexian_symbols_paid_with_life: 0,
            mana_spent_to_cast: Default::default(),
            id: 900_001,
            controller: 0,
            card_id: "arcane_denial".into(),
            prototyped: false,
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
            cast_method: crate::state::SpellCastMethod::Normal,
            returned_attacker_assignment: None,
            chosen_x: 0,
            chosen_modes: Vec::new(),
            cast_cost_receipts: Vec::new(),
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: Some(0),
            payment_result: Default::default(),
            exiled_cohorts: Default::default(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: Default::default(),
        }
    }

    fn delayed_child_effect() -> SpellEffectKind {
        let face = tricerules_cards::registry::global()
            .get("arcane_denial")
            .expect("Arcane Denial definition")
            .primary_face();
        let program = face.spell_program.as_ref().expect("Arcane spell Program");
        let delayed = program
            .body
            .steps
            .get(1)
            .expect("targeted delayed trigger instruction");
        let tricerules_cards::primitives::InstructionKind::Perform(effect) = &delayed.kind else {
            panic!("the targeted delayed trigger is a performed effect");
        };
        effect.as_ref().clone()
    }

    fn invoke_delayed_child(
        engine: &mut GameEngine,
        top: &StackItem,
        effect: SpellEffectKind,
        target_controller: Option<i32>,
    ) -> Result<EffectOutcome, EngineError> {
        let previous_result = crate::state::OperationResults::from_value(
            crate::state::ProgramValue::TargetedSpellController(target_controller),
        );
        let mut effect_result = crate::state::OperationResults::default();
        let mut events = Vec::new();
        let mut cx = EffectCx {
            engine,
            events: &mut events,
            targets: &[],
            targets_by_role: &[],
            target_receipts: &[],
            target_role_group_indices: &[],
            top,
            controller: top.controller,
            affected_player: top.controller,
            spell_label: "Arcane Denial",
            previous_effect_result: &previous_result,
            resume_previous_result: Some(&previous_result),
            effect_result: &mut effect_result,
            effect_index: 1,
            program_state: None,
        };
        create_delayed_trigger(&mut cx, effect)
    }

    #[test]
    fn typed_none_target_controller_continues_without_an_observer() {
        let mut engine = engine(91_001);
        let top = delayed_spell_item();
        let before = engine.diagnostic_snapshot().unwrap();

        let result = invoke_delayed_child(&mut engine, &top, delayed_child_effect(), None);

        assert!(matches!(result, Ok(EffectOutcome::Continue)));
        assert!(engine.state.active_event_observers.is_empty());
        assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
    }

    #[test]
    fn missing_compiled_child_owner_errors_before_observer_publication() {
        let mut engine = engine(91_002);
        let top = delayed_spell_item();
        let mut effect = delayed_child_effect();
        let SpellEffectKind::CreateDelayedTrigger { ability, .. } = &mut effect else {
            panic!("the Arcane delayed-child fixture is a CreateDelayedTrigger")
        };
        ability.ability_id =
            tricerules_cards::AbilityId::new("missing_child").expect("fixture child ability id");
        let before = engine.diagnostic_snapshot().unwrap();

        let result = invoke_delayed_child(&mut engine, &top, effect, Some(1));

        assert!(matches!(
            result,
            Err(EngineError::ProgramInvariant(
                "authored delayed child has no exact compiled Program owner"
            ))
        ));
        assert!(engine.state.active_event_observers.is_empty());
        assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
    }

    #[test]
    fn unrelated_parentless_ability_cannot_claim_a_face_spell_child_owner() {
        let mut engine = engine(91_003);
        let mut top = delayed_spell_item();
        top.ability_text = Some("unrelated trigger".into());
        top.is_triggered = true;
        top.ability_index = Some(0);
        let before = engine.diagnostic_snapshot().unwrap();

        let result = invoke_delayed_child(&mut engine, &top, delayed_child_effect(), Some(1));

        assert!(matches!(
            result,
            Err(EngineError::ProgramInvariant(
                "authored delayed child has no immutable parent ability definition"
            ))
        ));
        assert!(engine.state.active_event_observers.is_empty());
        assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
    }
}
