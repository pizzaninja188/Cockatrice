use super::super::events::ev_log_private;
use super::super::events::finish_with_events;
use super::super::presentation::{stack_child_presentation_ref, StackPresentationSource};
use super::candidate_identities;
use super::*;
use crate::engine::replacement_order::{
    active_static_replacements, replaced_amount, AmountModification, AmountReplacement,
    AmountWording,
};
use crate::state::{
    BattlefieldCohortMember, ChosenPlayerAction, EntryCounterPlacement, EntryCounterSource,
    ManifestDreadLibraryRef, OwnerZoneDestination, PendingLinkedExileAction,
    PendingLinkedExileChoiceStage, SpecialCastCompletion,
};
use tricerules_card_model::primitives::{
    CohortReturnController, ExilePlayPermissionDuration, ExilePlayPermissionHolder,
    LibraryLookRemainderPolicy, LookedTopCardDestination, XManaValueComparison,
};
use tricerules_card_model::PresentationPathComponent;

fn entry_counter_instruction(
    actor: PlayerId,
    source: EntryCounterSource,
    counters: impl IntoIterator<Item = (CounterKind, u32)>,
) -> (
    std::collections::BTreeMap<CounterKind, u32>,
    Vec<EntryCounterPlacement>,
) {
    let mut counter_bag = std::collections::BTreeMap::new();
    for (kind, count) in counters {
        if count > 0 {
            let total = counter_bag.entry(kind).or_insert(0u32);
            *total = total.saturating_add(count);
        }
    }
    let placements = if counter_bag.is_empty() {
        Vec::new()
    } else {
        vec![EntryCounterPlacement {
            actor,
            counters: counter_bag.clone(),
            source,
            read_ahead_entry: false,
            applied_replacements: Vec::new(),
            history: None,
        }]
    };
    (counter_bag, placements)
}

pub(super) fn entry_counter_source(cx: &EffectCx<'_>) -> EntryCounterSource {
    EntryCounterSource::ResolutionEffect {
        stack_object_id: cx.top.id,
        stack_zone_change_generation: cx
            .engine
            .state
            .zone_change_generation
            .get(&cx.top.id)
            .copied()
            .unwrap_or(0),
        effect_index: cx.effect_index,
    }
}

pub(super) fn siege_defeat(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    let current_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&source_id)
        .copied()
        .unwrap_or(0);
    let Some(object) = cx.engine.state.objects.get(&source_id) else {
        return Ok(EffectOutcome::Continue);
    };
    if object.zone != Zone::Battlefield
        || current_generation != cx.top.source_zone_change
        || object.counter_count(CounterKind::Defense) != 0
        || !cx
            .engine
            .characteristics(source_id)
            .is_some_and(|value| value.has_type("Battle") && value.has_type("Siege"))
    {
        return Ok(EffectOutcome::Continue);
    }
    let owner = object.owner;
    let controller = cx.top.controller;
    let card_id = object.card_id.clone();
    let label = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let leave_event = cx.engine.battlefield_leave_event(source_id);
    move_object_to_zone(
        &mut cx.engine.state,
        cx.engine.registry,
        source_id,
        Zone::Exile,
        None,
    )?;
    cx.events.push(permanent_moved_event(
        &cx.engine.state,
        source_id,
        owner,
        rv1::permanent_moved::Destination::Exile,
    ));
    cx.events
        .push(ev_log(format!("{label} is defeated and exiled.")));
    cx.engine.fire_zone_triggers(
        zone_snapshot,
        leave_event.into_iter().collect::<Vec<_>>(),
        cx.events,
    );

    let Some(definition) = cx.engine.registry.get(&card_id) else {
        return Ok(EffectOutcome::Continue);
    };
    let face_index = 1usize;
    let Some(back) = definition.face(face_index) else {
        return Ok(EffectOutcome::Continue);
    };
    let exiled = TriggerObjectRef {
        object_id: source_id,
        zone_change_generation: cx
            .engine
            .state
            .zone_change_generation
            .get(&source_id)
            .copied()
            .unwrap_or(0),
        controller_at_event: controller,
    };
    let prompt = format!(
        "Cast {} transformed without paying its mana cost?",
        back.name
    );
    let stack = ParkedStackResolution::for_flat_effects(
        cx.top.clone(),
        Some(cx.effect_index + 1),
        Default::default(),
    );
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: source_id,
            candidates: vec![source_id],
            min: 0,
            max: 1,
            ordered: false,
            prompt: prompt.clone(),
            choice_kind: rv1::ChoiceKind::SpecialCast,
            unique_names: false,
        },
        ResolutionContinuation::SpecialCast {
            stack,
            exiled,
            face_index,
            method: SpellCastMethod::SiegeDefeat,
            cost: ManaCost::default(),
            undo_history_start: cx.engine.state.undoable_mana_abilities.len(),
            permission_scope: None,
            return_source_to_owner_hand_if_cast: false,
            max_face_mana_value: None,
            completion: SpecialCastCompletion::ResumeStack,
        },
    ));
    cx.events.push(
        cx.engine
            .resolution_payment_choice_event()
            .expect("special cast offer"),
    );
    cx.events.push(ev_log(prompt));
    Ok(EffectOutcome::Suspended)
}

pub(super) fn madness_cast(
    cx: &mut EffectCx<'_>,
    cost: ManaCost,
) -> Result<EffectOutcome, EngineError> {
    let Some(exiled) = cx.top.trigger_context.source_after_zone_change else {
        return Ok(EffectOutcome::Continue);
    };
    if !cx
        .engine
        .state
        .objects
        .get(&exiled.object_id)
        .is_some_and(|o| o.zone == Zone::Exile)
        || cx
            .engine
            .state
            .zone_change_generation
            .get(&exiled.object_id)
            .copied()
            != Some(exiled.zone_change_generation)
    {
        return Ok(EffectOutcome::Continue);
    }
    let prompt = format!(
        "Cast {} for its madness cost {}?",
        object_display_name(&cx.engine.state, cx.engine.registry, exiled.object_id),
        cost
    );
    let stack = ParkedStackResolution::for_flat_effects(
        cx.top.clone(),
        Some(cx.effect_index + 1),
        Default::default(),
    );
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        cx.top.controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates: vec![exiled.object_id],
            min: 0,
            max: 1,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: rv1::ChoiceKind::SpecialCast,
        },
        ResolutionContinuation::SpecialCast {
            stack,
            exiled,
            face_index: 0,
            method: SpellCastMethod::Madness,
            cost,
            undo_history_start: cx.engine.state.undoable_mana_abilities.len(),
            permission_scope: None,
            return_source_to_owner_hand_if_cast: false,
            max_face_mana_value: None,
            completion: SpecialCastCompletion::ResumeStack,
        },
    ));
    cx.events.push(
        cx.engine
            .resolution_payment_choice_event()
            .expect("special cast offer"),
    );
    Ok(EffectOutcome::Suspended)
}

pub(super) fn exile_until_source_leaves(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ExileUntilSourceLeaves { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    let source_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&source_id)
        .copied()
        .unwrap_or(0);
    let Some(source) = cx.engine.state.objects.get(&source_id) else {
        return Ok(EffectOutcome::Continue);
    };
    // CR 610.3b: if the source left before its ETB trigger resolved, nothing is exiled.
    if source.zone != Zone::Battlefield || source_generation != cx.top.source_zone_change {
        return Ok(EffectOutcome::Continue);
    }
    let source_ref = TriggerObjectRef {
        object_id: source_id,
        zone_change_generation: source_generation,
        controller_at_event: source.controller,
    };
    let Some(target_id) = cx.first_current_battlefield_target(0) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some((owner, target_label)) = cx.engine.state.objects.get(&target_id).map(|object| {
        (
            object.owner,
            object_display_name(&cx.engine.state, cx.engine.registry, target_id),
        )
    }) else {
        return Ok(EffectOutcome::Continue);
    };
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let leave_event = cx.engine.battlefield_leave_event(target_id);
    move_object_to_zone(
        &mut cx.engine.state,
        cx.engine.registry,
        target_id,
        Zone::Exile,
        None,
    )?;
    cx.engine.fire_zone_triggers(
        zone_snapshot,
        leave_event.into_iter().collect::<Vec<_>>(),
        cx.events,
    );
    let exiled = TriggerObjectRef {
        object_id: target_id,
        zone_change_generation: cx
            .engine
            .state
            .zone_change_generation
            .get(&target_id)
            .copied()
            .unwrap_or(0),
        controller_at_event: owner,
    };
    cx.engine
        .state
        .active_event_observers
        .push(ActiveEventObserver {
            watched: Some(source_ref),
            matcher: EventObserverMatcher::WhenWatchedObjectLeavesBattlefield,
            payload: EventObserverPayload::ReturnExiledObject { exiled },
        });
    cx.events
        .push(ev_log(format!("{} exiles {target_label}.", cx.spell_label)));
    cx.events.push(permanent_moved_event(
        &cx.engine.state,
        target_id,
        owner,
        rv1::permanent_moved::Destination::Exile,
    ));
    Ok(EffectOutcome::Continue)
}

pub(super) fn draw(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Draw { who, count } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let drawers = player_recipients(cx, who);
    let parked_stack = cx.parked_stack();
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let spell_label = cx.spell_label;

    // Blue Sun's Zenith / Braingeyser: `count` may be the cast-time X.
    let requests = drawers
        .into_iter()
        .map(|drawer| {
            let value = engine.resolve_amount(
                &count,
                AmountContext::for_stack_item(top, cx.controller)
                    .with_affected_player(drawer)
                    .with_previous_effect_result(cx.previous_effect_result),
            );
            (drawer, value)
        })
        .collect();
    let completion =
        super::super::draw::DrawCompletion::resume_effects(parked_stack, cx.effect_result.clone());
    match engine.start_draw_transaction(requests, completion, spell_label, events)? {
        super::super::draw::DrawProgress::Complete(done) => {
            cx.effect_result
                .append(crate::state::ProgramValue::DrawReceipt(done.receipts))?;
            Ok(EffectOutcome::Continue)
        }
        super::super::draw::DrawProgress::Parked => Ok(EffectOutcome::Suspended),
        super::super::draw::DrawProgress::GameEnded => Ok(EffectOutcome::GameEnded),
    }
}

pub(super) fn exile_cards_with_chosen_name(cx: &mut EffectCx<'_>, max: u32) -> EffectOutcome {
    let Some(player) = cx
        .targets
        .first()
        .copied()
        .filter(|&target| cx.target_is_current_in_role(target, 0))
        .map(|target| target as PlayerId)
    else {
        return EffectOutcome::Continue;
    };
    let stack = cx.parked_stack();
    cx.engine
        .begin_named_card_search(stack, player, Some(max), cx.events);
    EffectOutcome::Suspended
}

/// "Search its owner's graveyard, hand, and library for any number of cards with that name", for
/// the card the bound choice picked. What it was called doesn't depend on where it is now.
pub(super) fn exile_owners_cards_with_same_name(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let Some((owner, names)) = cx
        .previous_effect_result
        .card_entries()
        .first()
        .and_then(|card| cx.engine.state.objects.get(&card.object_id))
        .and_then(|object| {
            let definition = cx.engine.registry.get(&object.card_id)?;
            let names = definition.names_outside_stack();
            Some((
                object.owner,
                names.into_iter().map(str::to_owned).collect::<Vec<_>>(),
            ))
        })
    else {
        return Ok(EffectOutcome::Continue);
    };
    let stack = cx.parked_stack();
    match cx
        .engine
        .begin_same_name_search(stack, owner, names, cx.events)?
    {
        Some(outcomes) => {
            cx.effect_result.set(outcomes);
            Ok(EffectOutcome::Continue)
        }
        None => Ok(EffectOutcome::Suspended),
    }
}

pub(super) fn target_player_draws(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::TargetPlayerDraws { count, .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(player) = cx
        .targets
        .first()
        .copied()
        .filter(|&target| cx.target_is_current_in_role(target, 0))
        .map(|target| target as PlayerId)
    else {
        return Ok(EffectOutcome::Continue);
    };
    if cx.engine.state.player_idx(player).is_some() {
        let count = cx.engine.resolve_amount(
            &count,
            AmountContext::for_stack_item(cx.top, cx.controller)
                .with_affected_player(player)
                .with_previous_effect_result(cx.previous_effect_result),
        );
        let completion = super::super::draw::DrawCompletion::resume_effects(
            ParkedStackResolution::dedicated(cx.top.clone()),
            cx.effect_result.clone(),
        );
        match cx.engine.start_draw_transaction(
            vec![(player, count)],
            completion,
            cx.spell_label,
            cx.events,
        )? {
            super::super::draw::DrawProgress::Complete(done) => cx
                .effect_result
                .append(crate::state::ProgramValue::DrawReceipt(done.receipts))?,
            super::super::draw::DrawProgress::Parked => return Ok(EffectOutcome::Suspended),
            super::super::draw::DrawProgress::GameEnded => return Ok(EffectOutcome::GameEnded),
        }
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn shuffle_resolving_spell_into_owners_library(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    // Created spell copies have no physical card; their ordinary completion retires the copy.
    // The printed instruction still shuffles their owner's library (CR 701.24c).
    let owner = if cx.top.is_copy {
        cx.top.controller
    } else {
        cx.engine
            .state
            .objects
            .get(&cx.top.id)
            .map_or(cx.top.controller, |object| object.owner)
    };
    if !cx.top.is_copy
        && cx
            .engine
            .state
            .objects
            .get(&cx.top.id)
            .is_some_and(|object| object.zone == Zone::Stack)
    {
        let exile = cx.top.cast_method.exiles_on_leave_stack();
        move_object_to_zone(
            &mut cx.engine.state,
            cx.engine.registry,
            cx.top.id,
            if exile { Zone::Exile } else { Zone::Library },
            None,
        )?;
        cx.events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::StackResolved(rv1::StackResolved {
                object_id: cx.top.id,
                destination: if exile {
                    rv1::StackResolveDestination::Exile
                } else {
                    rv1::StackResolveDestination::Library
                } as i32,
                owner_player_id: Some(owner),
            })),
        });
    }
    shuffle_player_library_for_current_command(&mut cx.engine.state, owner);
    cx.events
        .push(ev_log(format!("P{owner} shuffles their library.")));
    Ok(EffectOutcome::Continue)
}

pub(super) fn exile_resolving_spell(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    // A copy put onto the stack without being cast has no object to move. Its successful exit
    // reports this instruction in finish_deferred_stack_exit, then it ceases to exist (CR 704.5e).
    let Some(object) = cx.engine.state.objects.get(&cx.top.id) else {
        return Ok(EffectOutcome::Continue);
    };
    if object.zone != Zone::Stack {
        return Ok(EffectOutcome::Continue);
    }

    let owner = object.owner;
    move_object_to_zone(
        &mut cx.engine.state,
        cx.engine.registry,
        cx.top.id,
        Zone::Exile,
        None,
    )?;
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::StackResolved(rv1::StackResolved {
            object_id: cx.top.id,
            destination: rv1::StackResolveDestination::Exile as i32,
            owner_player_id: Some(owner),
        })),
    });
    Ok(EffectOutcome::Continue)
}

pub(super) fn discard(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Discard { who, quantity } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let optional_exact = matches!(
        &quantity,
        tricerules_card_model::primitives::DiscardQuantity::OptionalExact(_)
    );
    let recipients = player_recipients(cx, who);
    // CR 609.3: hand sizes settle the outcome of a mandatory discard before anyone chooses. The
    // replacement of a discard's destination does not undo it (CR 701.9c).
    if let tricerules_card_model::primitives::DiscardQuantity::Exact(count) = &quantity {
        let outcomes = recipients
            .iter()
            .filter_map(|&player| {
                let index = cx.engine.state.player_idx(player)?;
                let hand = cx.engine.state.players[index].hand.len();
                Some(crate::state::PlayerOutcome {
                    player,
                    acted: hand > 0,
                    able: hand >= *count as usize,
                    discarded: Vec::new(),
                })
            })
            .collect();
        cx.effect_result
            .set(crate::state::ProgramValue::PlayerOutcomes(outcomes));
    }
    let mut choices = Vec::new();
    for player in recipients {
        let Some(player_index) = cx.engine.state.player_idx(player) else {
            continue;
        };
        let hand = cx.engine.state.players[player_index].hand.clone();
        let optional_exact_count = match &quantity {
            tricerules_card_model::primitives::DiscardQuantity::OptionalExact(count) => {
                Some(*count)
            }
            _ => None,
        };
        if optional_exact_count.is_some_and(|count| hand.len() < count as usize) {
            // OptionalExact is not an "up to" instruction. An undersized candidate set is an
            // unpayable result and must not expose a partial-selection prompt.
            if cx.program_state.is_some() {
                *cx.effect_result = crate::state::OperationResults::from_value(
                    crate::state::ProgramValue::DiscardResult(crate::state::ProgramDiscardResult {
                        outcome: tricerules_card_model::DiscardResultOutcome::Unpayable,
                        batches: Vec::new(),
                        cards: Vec::new(),
                    }),
                );
            }
            return Ok(EffectOutcome::Continue);
        }
        let required = match &quantity {
            tricerules_card_model::primitives::DiscardQuantity::Exact(count)
            | tricerules_card_model::primitives::DiscardQuantity::UpTo(count)
            | tricerules_card_model::primitives::DiscardQuantity::UnlessOne { count, .. } => {
                (*count).min(hand.len() as u32)
            }
            tricerules_card_model::primitives::DiscardQuantity::OptionalExact(count) => *count,
            tricerules_card_model::primitives::DiscardQuantity::All
            | tricerules_card_model::primitives::DiscardQuantity::AnyNumber => hand.len() as u32,
        };
        if required == 0 {
            cx.events.push(ev_log(format!(
                "P{player} has no cards to discard ({}).",
                cx.spell_label
            )));
            continue;
        }
        let alternative_filter = match &quantity {
            tricerules_card_model::primitives::DiscardQuantity::UnlessOne { filter, .. } => {
                Some(filter.clone())
            }
            _ => None,
        };
        let alternative_candidates = alternative_filter
            .as_ref()
            .map(|filter| {
                hand.iter()
                    .copied()
                    .filter(|oid| {
                        zone_card_matches_filter(
                            &cx.engine.state,
                            cx.engine.registry,
                            *oid,
                            Some(filter),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        choices.push(PendingPlayerDiscardChoice {
            player,
            candidate_generations: hand
                .into_iter()
                .map(|object_id| {
                    (
                        object_id,
                        cx.engine
                            .state
                            .zone_change_generation
                            .get(&object_id)
                            .copied()
                            .unwrap_or(0),
                    )
                })
                .collect(),
            required,
            variable: matches!(
                &quantity,
                tricerules_card_model::primitives::DiscardQuantity::UpTo(_)
                    | tricerules_card_model::primitives::DiscardQuantity::AnyNumber
            ),
            optional_exact: optional_exact_count.is_some(),
            alternative_filter,
            alternative_candidates,
        });
    }
    if choices.is_empty() {
        if cx.program_state.is_some() && cx.effect_result.discard_result().is_none() {
            cx.effect_result
                .set(crate::state::ProgramValue::DiscardResult(
                    crate::state::ProgramDiscardResult {
                        outcome: if optional_exact {
                            // No eligible recipient means the optional payment cannot be made. Keep
                            // it distinct from a completed mandatory discard, and never substitute a
                            // controller or another player for an empty rules-defined player set.
                            tricerules_card_model::DiscardResultOutcome::Unpayable
                        } else {
                            tricerules_card_model::DiscardResultOutcome::Performed
                        },
                        batches: Vec::new(),
                        cards: Vec::new(),
                    },
                ));
        }
        return Ok(EffectOutcome::Continue);
    }

    if quantity == tricerules_card_model::primitives::DiscardQuantity::All {
        let selections = choices
            .iter()
            .map(|choice| {
                choice
                    .candidate_generations
                    .iter()
                    .map(|(oid, _)| *oid)
                    .collect()
            })
            .collect();
        let discard = PendingPlayerSetDiscard {
            choices,
            current: 0,
            selections,
            completion: crate::state::DiscardCompletion::Ordinary,
        };
        let stack = cx.parked_stack();
        return match cx
            .engine
            .apply_player_set_discard(stack, &discard, cx.events)?
        {
            Some(result) => {
                *cx.effect_result = result.into();
                Ok(EffectOutcome::Continue)
            }
            None => Ok(EffectOutcome::Suspended),
        };
    }

    park_player_set_discard_choice(
        cx.engine,
        cx.events,
        cx.parked_stack(),
        PendingPlayerSetDiscard {
            choices,
            current: 0,
            selections: Vec::new(),
            completion: crate::state::DiscardCompletion::Ordinary,
        },
    );
    Ok(EffectOutcome::Suspended)
}

pub(in crate::engine) fn park_player_set_discard_choice(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    stack: ParkedStackResolution,
    discard: PendingPlayerSetDiscard,
) {
    let choice = &discard.choices[discard.current];
    let candidates = choice
        .candidate_generations
        .iter()
        .map(|(object_id, _)| *object_id)
        .collect::<Vec<_>>();
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &candidates);
    let mut selection_alternatives = Vec::new();
    if choice.optional_exact || choice.alternative_filter.is_some() {
        selection_alternatives.push(rv1::ResolutionSelectionAlternative {
            count: choice.required,
            candidate_indices: (0..candidates.len() as u32).collect(),
        });
        if !choice.alternative_candidates.is_empty() && choice.required > 1 {
            selection_alternatives.push(rv1::ResolutionSelectionAlternative {
                count: 1,
                candidate_indices: candidates
                    .iter()
                    .enumerate()
                    .filter_map(|(index, oid)| {
                        choice
                            .alternative_candidates
                            .contains(oid)
                            .then_some(index as u32)
                    })
                    .collect(),
            });
        }
    }
    let prompt = if choice.optional_exact {
        let noun = if choice.required == 1 {
            "card"
        } else {
            "cards"
        };
        format!(
            "P{}: choose zero or exactly {} {noun} to discard.",
            choice.player, choice.required
        )
    } else if choice.variable {
        format!(
            "P{}: choose zero to {} cards to discard.",
            choice.player, choice.required
        )
    } else if choice.minimum() < choice.required {
        let matching = match choice
            .alternative_filter
            .as_ref()
            .and_then(|filter| filter.card_type)
        {
            Some(tricerules_card_model::primitives::CardTypeFilter::Creature) => "creature",
            Some(tricerules_card_model::primitives::CardTypeFilter::Artifact) => "artifact",
            _ => "matching",
        };
        format!(
            "P{}: choose one {matching} card or {} cards to discard.",
            choice.player, choice.required
        )
    } else {
        format!(
            "P{}: choose {} card(s) to discard.",
            choice.player, choice.required
        )
    };
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: choice.player,
                source_object_id: stack.item.id,
                prompt_text: prompt.clone(),
                choice_kind: custom::ChoiceKind::HandCards as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                candidate_names,
                min: choice.minimum(),
                max: choice.required,
                ordered: false,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable: vec![true; candidates.len()],
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                selection_alternatives,
                ..Default::default()
            },
        )),
    });
    events.push(ev_log(prompt.clone()));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        choice.player,
        PendingResolutionPresentation {
            source_object_id: stack.item.id,
            candidates,
            min: choice.minimum(),
            max: choice.required,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: custom::ChoiceKind::HandCards,
        },
        ResolutionContinuation::PlayerSetDiscard { stack, discard },
    ));
}

/// Move one card from its owner's library to exile face up and publish the move.
pub(in crate::engine) fn exile_library_card_face_up(
    engine: &mut GameEngine,
    object_id: ObjectId,
    library_position: u32,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<(), EngineError> {
    let owner = engine.state.objects[&object_id].owner;
    move_object_to_zone(
        &mut engine.state,
        engine.registry,
        object_id,
        Zone::Exile,
        None,
    )?;
    events.push(permanent_moved_event_with_library_position(
        &engine.state,
        object_id,
        owner,
        rv1::permanent_moved::Destination::Exile,
        library_position,
    ));
    Ok(())
}

fn exile_play_window(duration: ExilePlayPermissionDuration) -> &'static str {
    match duration {
        ExilePlayPermissionDuration::UntilEndOfRecipientNextTurn => {
            "until the end of that player's next turn"
        }
        ExilePlayPermissionDuration::ThisTurn => "this turn",
    }
}

/// Tersa Lightshatter: permission for the cards the bound instruction exiled that are still those
/// objects in exile (CR 400.7).
pub(super) fn allow_playing_exiled_cards(
    cx: &mut EffectCx<'_>,
    duration: ExilePlayPermissionDuration,
) -> Result<EffectOutcome, EngineError> {
    let state = &cx.engine.state;
    let object_ids = cx
        .previous_effect_result
        .card_entries()
        .iter()
        .filter(|entry| {
            state
                .objects
                .get(&entry.object_id)
                .is_some_and(|object| object.zone == Zone::Exile)
                && state.zone_change_generation.get(&entry.object_id)
                    == Some(&entry.zone_change_generation)
        })
        .map(|entry| entry.object_id)
        .collect::<Vec<_>>();
    if object_ids.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let names = object_ids
        .iter()
        .map(|&id| object_display_name(state, cx.engine.registry, id))
        .collect::<Vec<_>>()
        .join(", ");
    let holder = cx.controller;
    cx.engine.grant_exile_play_permission_group(
        holder,
        &object_ids,
        cx.spell_label,
        crate::state::ExilePlayPermissionGrant::printed(
            ExilePlayPermissionScope::PlayCard,
            duration.into(),
        ),
    )?;
    cx.events.push(ev_log(format!(
        "P{holder} may play {names} {} ({}).",
        exile_play_window(duration),
        cx.spell_label
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn exile_top_with_play_permission(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ExileTopWithPlayPermission {
        player,
        count,
        duration,
        granted_to,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let window = exile_play_window(duration);
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.top.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let recipients = player_recipients(cx, player);
    let spell_label = cx.spell_label.to_string();
    for recipient in recipients {
        let player_index = cx
            .engine
            .state
            .player_idx(recipient)
            .ok_or(EngineError::UnknownPlayer(recipient))?;
        let object_ids = cx.engine.state.players[player_index]
            .library
            .iter()
            .copied()
            .take(count as usize)
            .collect::<Vec<_>>();
        if object_ids.is_empty() {
            continue;
        }
        let mut card_names = Vec::new();
        for object_id in &object_ids {
            card_names.push(object_display_name(
                &cx.engine.state,
                cx.engine.registry,
                *object_id,
            ));
            exile_library_card_face_up(cx.engine, *object_id, 0, cx.events)?;
            cx.effect_result.record_cards([payment::card_result_entry(
                &cx.engine.state,
                cx.engine.registry,
                CardResultAction::Exile,
                recipient,
                *object_id,
            )])?;
        }
        let holder = match granted_to {
            ExilePlayPermissionHolder::ExilingPlayer => recipient,
            ExilePlayPermissionHolder::Controller => cx.controller,
        };
        cx.engine.grant_exile_play_permission_group(
            holder,
            &object_ids,
            &spell_label,
            crate::state::ExilePlayPermissionGrant::printed(
                ExilePlayPermissionScope::PlayCard,
                duration.into(),
            ),
        )?;
        cx.events.push(ev_log(format!(
            "P{recipient} exiles {}. P{holder} may play those cards {window} ({spell_label}).",
            card_names.join(", ")
        )));
    }
    Ok(EffectOutcome::Continue)
}

/// Improvisation Capstone: exile from the top one card at a time until the total is reached. The
/// moved cards are this instruction's result.
pub(super) fn exile_top_until_total_mana_value(
    cx: &mut EffectCx<'_>,
    total: u32,
) -> Result<EffectOutcome, EngineError> {
    let controller = cx.controller;
    let Some(player_index) = cx.engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let mut cards = Vec::new();
    let mut exiled_total = 0_u32;
    for object_id in cx.engine.state.library_card_objects(controller) {
        if exiled_total >= total {
            break;
        }
        let card_id = &cx.engine.state.objects[&object_id].card_id;
        let definition = cx
            .engine
            .registry
            .get(card_id)
            .ok_or_else(|| EngineError::MissingCard(card_id.clone()))?;
        exiled_total = exiled_total.saturating_add(definition.mana_value_outside_stack());
        cards.push(object_id);
    }
    cx.effect_result.record_cards([])?;
    if cards.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let mut names = Vec::new();
    for object_id in cards {
        let position = cx.engine.state.players[player_index]
            .library
            .iter()
            .position(|candidate| *candidate == object_id)
            .expect("a listed library card") as u32;
        names.push(object_display_name(
            &cx.engine.state,
            cx.engine.registry,
            object_id,
        ));
        move_object_to_zone(
            &mut cx.engine.state,
            cx.engine.registry,
            object_id,
            Zone::Exile,
            None,
        )?;
        cx.events.push(permanent_moved_event_with_library_position(
            &cx.engine.state,
            object_id,
            controller,
            rv1::permanent_moved::Destination::Exile,
            position,
        ));
        cx.effect_result.record_cards([payment::card_result_entry(
            &cx.engine.state,
            cx.engine.registry,
            CardResultAction::Exile,
            controller,
            object_id,
        )])?;
    }
    cx.events.push(ev_log(format!(
        "P{controller} exiles {} ({}).",
        names.join(", "),
        cx.spell_label
    )));
    cx.engine
        .fire_zone_triggers(zone_snapshot, Vec::new(), cx.events);
    Ok(EffectOutcome::Continue)
}

pub(super) fn linked_exile_key(
    engine: &GameEngine,
    top: &StackItem,
    ability_link_id: tricerules_card_model::AbilityLinkId,
    producer_ability_id: tricerules_card_model::AbilityId,
) -> Result<LinkedExileKey, EngineError> {
    let source_object_id = top.source_permanent_id.ok_or(EngineError::Illegal(
        "linked exile requires an ability source",
    ))?;
    let occurrence = top
        .trigger_context
        .linked_exile_occurrence
        .ok_or(EngineError::Illegal(
            "linked exile requires an event-time pair occurrence",
        ))?;
    let (card_id, face_id) = match &top.activated_ability_occurrence {
        // Both abilities of the pair are printed on the graveyard card.
        Some(crate::state::ActivatedAbilityOccurrence::OfGraveyardCard(ability)) => (
            ability.definition.card_id.clone(),
            ability.definition.face_id.clone(),
        ),
        _ => engine
            .registry
            .get(&top.card_id)
            .and_then(|card| card.faces.get(top.face_index))
            .map(|face| (top.card_id.clone(), face.face_id.clone()))
            .ok_or(EngineError::Illegal(
                "linked exile requires a stable producer face identity",
            ))?,
    };
    Ok(LinkedExileKey {
        source_object_id,
        source_zone_change: top.source_zone_change,
        producer: AbilityDefinitionId {
            card_id,
            face_id,
            ability_path: vec![producer_ability_id],
        },
        ability_link_id,
        occurrence,
    })
}

pub(super) fn linked_exile_copy_snapshot(
    engine: &GameEngine,
    top: &StackItem,
    ability_link_id: tricerules_card_model::AbilityLinkId,
    producer_ability_id: tricerules_card_model::AbilityId,
) -> Option<crate::state::TokenCopySnapshot> {
    let key = linked_exile_key(engine, top, ability_link_id, producer_ability_id).ok()?;
    engine
        .state
        .linked_exile_records
        .get(&key)?
        .iter()
        .rev()
        .find_map(|linked| {
            let object = engine.state.objects.get(&linked.object_id)?;
            let generation = engine
                .state
                .zone_change_generation
                .get(&linked.object_id)
                .copied()
                .unwrap_or(0);
            if object.zone != Zone::Exile || generation != linked.zone_change_generation {
                return None;
            }
            let snapshot = super::super::copying::token_copy_snapshot_from(
                &engine.state,
                engine.registry,
                linked.object_id,
            )?;
            snapshot.values.face.is_permanent().then_some(snapshot)
        })
}

/// The key of the cards the resolving ability itself exiles under `ability_link_id`.
fn ability_linked_exile_key(
    engine: &GameEngine,
    top: &StackItem,
    ability_link_id: tricerules_card_model::AbilityLinkId,
) -> Result<LinkedExileKey, EngineError> {
    let producer_ability_id = top
        .triggered_ability
        .as_ref()
        .map(|ability| ability.ability_id.clone())
        .or_else(|| {
            top.activated_ability
                .as_ref()
                .map(|ability| ability.ability_id.clone())
        })
        .ok_or(EngineError::Illegal(
            "linked exile requires a triggered or activated producer",
        ))?;
    linked_exile_key(engine, top, ability_link_id, producer_ability_id)
}

impl GameEngine {
    /// CR 607.2a: link a card to the ability that just exiled it. A move that a replacement sent
    /// elsewhere, or that didn't happen, records nothing.
    pub(in crate::engine) fn record_linked_exile(
        &mut self,
        key: LinkedExileKey,
        object_id: ObjectId,
        previous_generation: u64,
    ) {
        let zone_change_generation = self
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        let exiled = self
            .state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Exile);
        if exiled && zone_change_generation > previous_generation {
            self.state
                .linked_exile_records
                .entry(key)
                .or_default()
                .push(LinkedExiledObject {
                    object_id,
                    zone_change_generation,
                });
        }
    }
}

pub(super) fn exile(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Exile {
        subject,
        linked_exile_id,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let tid = match subject {
        EffectSubject::PreviousEffectObject => cx.previous_battlefield_object(),
        _ => resolve_zone_effect_subject(
            cx.engine,
            cx.top,
            cx.targets,
            cx.target_receipts,
            cx.target_role_group_indices,
            &subject,
        ),
    };
    let result_group = tid.and_then(|object_id| target_exile_result_group(cx, object_id));
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let spell_label = cx.spell_label;

    if let Some(tid) = tid {
        let tgt = object_display_name(&engine.state, engine.registry, tid);
        let owner = engine.state.objects.get(&tid).map(|o| o.owner);
        let controller = engine.state.objects.get(&tid).map(|o| o.controller);
        let input_zone = engine.state.objects.get(&tid).map(|object| object.zone);
        let previous_generation = engine
            .state
            .zone_change_generation
            .get(&tid)
            .copied()
            .unwrap_or(0);
        let linked_key = linked_exile_id
            .map(|link| ability_linked_exile_key(engine, cx.top, link))
            .transpose()?;
        let zone_snapshot = engine.snapshot_zone_event();
        let leave_event = engine.battlefield_leave_event(tid);
        move_object_to_zone(&mut engine.state, engine.registry, tid, Zone::Exile, None)?;
        engine.fire_zone_triggers(
            zone_snapshot,
            leave_event.into_iter().collect::<Vec<_>>(),
            events,
        );
        let new_generation = engine
            .state
            .zone_change_generation
            .get(&tid)
            .copied()
            .unwrap_or(previous_generation);
        if let (Some(group_index), Some(affected_player), Some(input_zone)) =
            (result_group, controller, input_zone)
        {
            if input_zone == Zone::Battlefield
                && new_generation > previous_generation
                && engine
                    .state
                    .objects
                    .get(&tid)
                    .is_some_and(|object| object.zone == Zone::Exile)
            {
                // Only a direct chosen Exile that declared this exact typed target cohort
                // publishes the second output. Linked Exile and legacy ExiledObject-only
                // consumers retain their existing receipt shapes.
                debug_assert!(cx
                    .target_receipts
                    .iter()
                    .any(|target| target.object_id == tid && target.group_index == group_index));
                cx.effect_result
                    .record_cards([payment::committed_card_result_entry(
                        &engine.state,
                        engine.registry,
                        CardResultAction::Exile,
                        affected_player,
                        tid,
                        input_zone,
                        previous_generation,
                    )?])?;
            }
        }
        if let Some(key) = linked_key {
            engine.record_linked_exile(key, tid, previous_generation);
        }
        if let Some(controller_at_event) = controller {
            cx.effect_result.record_exiled_objects([TriggerObjectRef {
                object_id: tid,
                zone_change_generation: new_generation,
                controller_at_event,
            }]);
        }
        events.push(ev_log(format!("{spell_label} exiles {tgt}")));
        if let Some(owner_id) = owner {
            events.push(permanent_moved_event(
                &engine.state,
                tid,
                owner_id,
                rv1::permanent_moved::Destination::Exile,
            ));
        }
    }

    Ok(EffectOutcome::Continue)
}

/// Exile the chosen permanents and graveyard cards in one event and link them to the source.
pub(super) fn exile_permanents_or_graveyard_cards(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ExilePermanentsOrGraveyardCards {
        linked_exile_id, ..
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let producer = cx
        .top
        .triggered_ability
        .as_ref()
        .map(|ability| ability.ability_id.clone())
        .ok_or(EngineError::Illegal(
            "linked exile requires a triggered producer",
        ))?;
    let key = linked_exile_key(cx.engine, cx.top, linked_exile_id, producer)?;
    let exiling = cx
        .targets_by_role
        .first()
        .into_iter()
        .flatten()
        .copied()
        .filter(|&id| {
            cx.target_in_zone_is_current_in_role(id, 0, Zone::Battlefield)
                || cx.target_in_zone_is_current_in_role(id, 0, Zone::Graveyard)
        })
        .filter_map(|id| {
            let object = cx.engine.state.objects.get(&id)?;
            let name = object_display_name(&cx.engine.state, cx.engine.registry, id);
            Some((id, object.owner, object.controller, name))
        })
        .collect::<Vec<_>>();
    if exiling.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let engine = &mut *cx.engine;
    let snapshot = engine.snapshot_zone_event();
    let leave_events = exiling
        .iter()
        .filter_map(|(id, ..)| engine.battlefield_leave_event(*id))
        .collect::<Vec<_>>();
    for (id, ..) in &exiling {
        move_object_to_zone(&mut engine.state, engine.registry, *id, Zone::Exile, None)?;
    }
    engine.fire_zone_triggers(snapshot, leave_events, cx.events);
    for (id, owner, controller, name) in exiling {
        cx.events
            .push(ev_log(format!("{} exiles {name}", cx.spell_label)));
        cx.events.push(permanent_moved_event(
            &engine.state,
            id,
            owner,
            rv1::permanent_moved::Destination::Exile,
        ));
        // A replacement may have sent the object somewhere else; only an exiled card is linked.
        if engine
            .state
            .objects
            .get(&id)
            .is_none_or(|object| object.zone != Zone::Exile)
        {
            continue;
        }
        let zone_change_generation = engine
            .state
            .zone_change_generation
            .get(&id)
            .copied()
            .unwrap_or(0);
        engine
            .state
            .linked_exile_records
            .entry(key.clone())
            .or_default()
            .push(LinkedExiledObject {
                object_id: id,
                zone_change_generation,
            });
        cx.effect_result.record_exiled_objects([TriggerObjectRef {
            object_id: id,
            zone_change_generation,
            controller_at_event: controller,
        }]);
    }
    Ok(EffectOutcome::Continue)
}

/// Exile the named subjects that are still on the battlefield in one event, and publish the exact
/// objects that reached exile.
pub(super) fn exile_permanents(
    cx: &mut EffectCx<'_>,
    subjects: &[EffectSubject],
) -> Result<EffectOutcome, EngineError> {
    let mut object_ids = Vec::new();
    for object_id in subjects.iter().flat_map(|subject| match subject {
        // One authored role may expand to a slot for each opponent (Kaya, Spirits' Justice).
        EffectSubject::Chosen(_) => (0..cx.targets_by_role.len())
            .flat_map(|role| cx.current_battlefield_targets(role))
            .collect(),
        _ => cx.resolve_battlefield_subjects(subject),
    }) {
        if !object_ids.contains(&object_id) {
            object_ids.push(object_id);
        }
    }
    let engine = &mut *cx.engine;
    let snapshot = engine.snapshot_zone_event();
    let departing = object_ids
        .into_iter()
        .map(|object_id| {
            let object = &engine.state.objects[&object_id];
            let name = object_display_name(&engine.state, engine.registry, object_id);
            (object_id, object.owner, object.controller, name)
        })
        .collect::<Vec<_>>();
    let leave_events = departing
        .iter()
        .filter_map(|(object_id, ..)| engine.battlefield_leave_event(*object_id))
        .collect::<Vec<_>>();
    for (object_id, ..) in &departing {
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            *object_id,
            Zone::Exile,
            None,
        )?;
    }
    if !departing.is_empty() {
        engine.fire_zone_triggers(snapshot, leave_events, cx.events);
    }
    for (object_id, owner, controller_at_event, name) in departing {
        cx.events
            .push(ev_log(format!("{} exiles {name}.", cx.spell_label)));
        cx.events.push(permanent_moved_event(
            &engine.state,
            object_id,
            owner,
            rv1::permanent_moved::Destination::Exile,
        ));
        if engine
            .state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Exile)
        {
            cx.effect_result.record_exiled_objects([TriggerObjectRef {
                object_id,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0),
                controller_at_event,
            }]);
        }
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn exile_target_and_copy_unless_aura(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ExileTargetAndCopyUnlessAura { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let EffectSubject::Chosen(target_filter) = subject else {
        return Err(EngineError::Illegal(
            "Kaya exile-and-copy requires one chosen target",
        ));
    };
    let [target_id] = cx.targets_by_role.first().map(Vec::as_slice).unwrap_or(&[]) else {
        return Err(EngineError::Illegal(
            "Kaya exile-and-copy requires one target receipt",
        ));
    };
    let target_id = *target_id;
    let target_generation = cx
        .target_receipt_in_role(target_id, 0)
        .and_then(|receipt| receipt.zone_change_generation)
        .ok_or(EngineError::Illegal(
            "Kaya exile-and-copy requires a generation-bound target receipt",
        ))?;

    // Use the ordinary synchronous Exile path with the already captured role receipt. That path
    // emits the normal move event and records exact-generation LKI before the copy tail runs.
    let outcome = exile(
        cx,
        SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(target_filter),
            linked_exile_id: None,
        },
    )?;
    if outcome != EffectOutcome::Continue {
        return Ok(outcome);
    };

    let Some((types, mut snapshot)) =
        token_copy_source_after_move(cx.engine, target_id, target_generation)
    else {
        return Ok(EffectOutcome::Continue);
    };
    if types.iter().any(|kind| kind == "Aura") {
        return Ok(EffectOutcome::Continue);
    }

    let exception = tricerules_card_model::TokenCopyException {
        colors: Some(vec![Color::White]),
        power: Some(1),
        toughness: Some(1),
        remove_legendary: false,
        add_legendary: false,
        no_mana_cost: false,
        added_card_types: vec![PermanentTypeFilter::Creature],
        creature_subtypes: Some(tricerules_card_model::TokenCopyCreatureSubtypeChange {
            mode: tricerules_card_model::TokenCopySubtypeMode::Add,
            subtypes: vec!["Spirit".into()],
        }),
        added_keywords: vec![Keyword::Flying],
        added_triggered_abilities: Vec::new(),
    };
    let applied = AppliedCopyException::by(cx.engine.registry, cx.top, exception);
    super::copying::apply_token_copy_exception(&mut snapshot, &applied)?;
    let parked_stack = cx.parked_stack();
    let Some(produced_objects) = cx.engine.create_tokens(
        TokenCreationRequest::copies_of(&snapshot, 1, vec![cx.controller], cx.spell_label),
        parked_stack,
        false,
        None,
        cx.events,
    )?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    cx.effect_result
        .set(crate::state::ProgramValue::CreatedTokenBatch(
            produced_objects,
        ));
    Ok(EffectOutcome::Continue)
}

pub(super) fn token_copy_source_after_move(
    engine: &GameEngine,
    object_id: ObjectId,
    zone_change_generation: u64,
) -> Option<(Vec<String>, crate::state::TokenCopySnapshot)> {
    let same_battlefield_incarnation = engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
        == zone_change_generation
        && engine
            .state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Battlefield);
    let types = if same_battlefield_incarnation {
        engine.characteristics(object_id)?.types
    } else {
        engine
            .state
            .last_known_information
            .types(&(object_id, zone_change_generation))?
            .clone()
    };
    let snapshot = super::copying::token_copy_snapshot_for_incarnation(
        &engine.state,
        engine.registry,
        object_id,
        zone_change_generation,
    )?;
    Some((types, snapshot))
}

fn target_exile_result_group(cx: &EffectCx<'_>, object_id: ObjectId) -> Option<u32> {
    let program = cx.program_state.as_ref()?;
    let in_flight = program.in_flight.as_ref()?;
    let compiled = cx
        .engine
        .registry
        .compiled_program_for_owner(&program.owner)?;
    in_flight
        .iter()
        .find_map(|slot_id| match &compiled.slot(*slot_id)?.result_type {
            ResultType::TargetCardResultCohort {
                action: CardResultAction::Exile,
                target_group_index,
                ..
            } => Some(*target_group_index),
            _ => None,
        })
        .filter(|group_index| {
            cx.target_receipts
                .iter()
                .any(|target| target.object_id == object_id && target.group_index == *group_index)
        })
}

pub(super) fn exile_with_owner_cast_permission(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ExileWithOwnerCastPermission {
        subject,
        alternative_cost,
        airbend,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(object_id) = resolve_zone_effect_subject(
        cx.engine,
        cx.top,
        cx.targets,
        cx.target_receipts,
        cx.target_role_group_indices,
        &subject,
    ) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some((owner, is_token)) = cx
        .engine
        .state
        .objects
        .get(&object_id)
        .map(|object| (object.owner, object.is_token()))
    else {
        return Ok(EffectOutcome::Continue);
    };
    let label = object_display_name(&cx.engine.state, cx.engine.registry, object_id);
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let leave_event = cx.engine.battlefield_leave_event(object_id);
    move_object_to_zone(
        &mut cx.engine.state,
        cx.engine.registry,
        object_id,
        Zone::Exile,
        None,
    )?;
    cx.engine.fire_zone_triggers(
        zone_snapshot,
        leave_event.into_iter().collect::<Vec<_>>(),
        cx.events,
    );
    cx.events
        .push(ev_log(format!("{} exiles {label}", cx.spell_label)));
    cx.events.push(permanent_moved_event(
        &cx.engine.state,
        object_id,
        owner,
        rv1::permanent_moved::Destination::Exile,
    ));

    if !is_token
        && cx
            .engine
            .state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Exile)
    {
        cx.engine.grant_exile_play_permission(
            owner,
            object_id,
            cx.spell_label,
            crate::state::ExilePlayPermissionGrant {
                scope: ExilePlayPermissionScope::CastCard,
                cast_cost: crate::state::ExilePermissionCastCost::AlternativeManaCost(
                    alternative_cost,
                ),
                origin: crate::state::ExilePlayPermissionOrigin::Effect,
                available_after_turn_instance: None,
                expiry: crate::state::ExilePlayPermissionExpiry::WhileExiled,
                mana: Default::default(),
            },
        )?;
    }
    if airbend {
        // Any part of the action may have been impossible; it has still been done.
        cx.engine
            .record_bend(cx.controller, crate::state::BendKind::Air, cx.events);
    }

    Ok(EffectOutcome::Continue)
}

pub(super) fn exile_if_would_die_this_turn(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ExileIfWouldDieThisTurn { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let source = cx.engine.replacement_stack_source_presentation(cx.top);
    let watched = match subject {
        tricerules_card_model::primitives::ExileInsteadSubject::Target(_) => {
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
            vec![ActiveDeathReplacement {
                source,
                object_id,
                zone_change_generation,
            }]
        }
        // CR 614.1a: watch each exact incarnation the bound damage receipt names that still
        // matches the filter now; a member that already left the battlefield is a new object.
        tricerules_card_model::primitives::ExileInsteadSubject::DealtDamageThisWay(filter) => cx
            .previous_effect_result
            .damaged_permanents()
            .ok_or(EngineError::ProgramInvariant(
                "DealtDamageThisWay requires its bound damaged-permanent receipt",
            ))?
            .iter()
            .filter(|member| {
                cx.engine.object_is_current_battlefield_generation(
                    member.object_id,
                    member.zone_change_generation,
                ) && super::super::targeting::object_matches_scoped_mass_filter(
                    cx.engine,
                    member.object_id,
                    &filter,
                    cx.controller,
                )
            })
            .map(|member| ActiveDeathReplacement {
                source: source.clone(),
                object_id: member.object_id,
                zone_change_generation: member.zone_change_generation,
            })
            .collect(),
    };
    for replacement in watched {
        if !cx
            .engine
            .state
            .death_replacement_effects
            .contains(&replacement)
        {
            cx.engine.state.death_replacement_effects.push(replacement);
        }
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn return_to_owners_hand(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    super::battlefield_returns::return_to_owners_hand(cx, effect)
}

pub(in crate::engine) fn move_permanent_to_owners_library(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    object_id: ObjectId,
    placement: LibraryPlacement,
    spell_label: &str,
) -> Result<(), EngineError> {
    let object = engine
        .state
        .objects
        .get(&object_id)
        .ok_or(EngineError::Illegal("no target object"))?;
    let card = BattlefieldCohortMember {
        object_id,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
        owner: object.owner,
        origin: object.zone,
    };
    let library_owners = if placement == LibraryPlacement::Shuffle {
        vec![card.owner]
    } else {
        Vec::new()
    };
    super::battlefield_returns::commit_owner_zone_cohort(
        engine,
        events,
        super::battlefield_returns::OwnerZoneCommit {
            cohort: &[card],
            destination: OwnerZoneDestination::Library(placement),
            commander_destinations: &[],
            library_orders: &[],
            library_owners: &library_owners,
            spell_label,
            stack_departure: crate::state::StackDeparture::Removed,
        },
    )
}

pub(super) fn put_in_owners_library(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PutInOwnersLibrary { subject, placement } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let attached_shuffle = matches!(
        (&subject, placement),
        (EffectSubject::AttachedObject, LibraryPlacement::Shuffle)
    );
    let tid = if attached_shuffle {
        let attachment = cx.top.source_permanent_id.and_then(|source_id| {
            super::targeting::attached_object_lki(
                &cx.engine.state,
                source_id,
                cx.top.source_zone_change,
            )
        });
        let Some(attachment) = attachment else {
            // A live Aura that was detached before it left no longer names an attached object.
            return Ok(EffectOutcome::Continue);
        };
        let target_is_same_battlefield_object = cx
            .engine
            .state
            .zone_change_generation
            .get(&attachment.object_id)
            .copied()
            .unwrap_or(0)
            == attachment.zone_change_generation
            && cx
                .engine
                .state
                .objects
                .get(&attachment.object_id)
                .is_some_and(|object| object.zone == Zone::Battlefield);
        if target_is_same_battlefield_object {
            Some(attachment.object_id)
        } else {
            // CR 701.24c: the departed Aura's LKI still identifies which owner's library to
            // shuffle, but the stale attached object cannot move or bind to a returned object.
            // A player who has left the game has no library to shuffle (CR 800.4a).
            return super::battlefield_returns::begin_battlefield_cohort_move(
                cx,
                Vec::new(),
                OwnerZoneDestination::Library(LibraryPlacement::Shuffle),
                vec![attachment.owner],
            );
        }
    } else {
        resolve_zone_effect_subject(
            cx.engine,
            cx.top,
            cx.targets,
            cx.target_receipts,
            cx.target_role_group_indices,
            &subject,
        )
    };
    super::battlefield_returns::begin_battlefield_cohort_move(
        cx,
        tid.into_iter().collect(),
        OwnerZoneDestination::Library(placement),
        Vec::new(),
    )
}

pub(super) fn shuffle_permanents_into_owners_libraries(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { subjects } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };

    // CR 701.24c: the instruction still shuffles a named object's owner's library when that
    // object is no longer in the expected zone. Capture the source owner on the stack item so a
    // departed source, including a token that has ceased to exist, still identifies that library.
    let mut affected_owners = Vec::new();
    let mut object_ids = Vec::new();
    let mut chosen_role = 0usize;
    for subject in subjects {
        match subject {
            EffectSubject::Source => {
                if let Some(owner) = cx.top.source_owner {
                    if !affected_owners.contains(&owner) {
                        affected_owners.push(owner);
                    }
                }
                if cx.engine.source_is_current_object(cx.top) {
                    if let Some(object_id) = cx.top.source_permanent_id {
                        if cx
                            .engine
                            .state
                            .objects
                            .get(&object_id)
                            .is_some_and(|object| object.zone == Zone::Battlefield)
                            && !object_ids.contains(&object_id)
                        {
                            object_ids.push(object_id);
                        }
                    }
                }
            }
            EffectSubject::Chosen(_) => {
                let targets = cx
                    .targets_by_role
                    .get(chosen_role)
                    .ok_or(EngineError::Illegal(
                        "missing target role for multi-subject library shuffle",
                    ))?;
                // CR 701.24c still shuffles a chosen object's owner's library when that object
                // has left the expected zone. Use the captured role to name owners, but only
                // move objects whose exact battlefield receipts remain current.
                for &object_id in targets {
                    if let Some(owner) = cx
                        .engine
                        .state
                        .objects
                        .get(&object_id)
                        .map(|object| object.owner)
                    {
                        if !affected_owners.contains(&owner) {
                            affected_owners.push(owner);
                        }
                    }
                }
                let current_targets = cx.current_battlefield_targets(chosen_role);
                chosen_role += 1;
                for object_id in current_targets {
                    let Some(object) = cx.engine.state.objects.get(&object_id) else {
                        continue;
                    };
                    if !affected_owners.contains(&object.owner) {
                        affected_owners.push(object.owner);
                    }
                    if !object_ids.contains(&object_id) {
                        object_ids.push(object_id);
                    }
                }
            }
            EffectSubject::AttachedObject
            | EffectSubject::TriggerObject
            | EffectSubject::PreviousEffectObject
            | EffectSubject::PreviousEffectObjects => {
                return Err(EngineError::Illegal(
                    "unsupported subject for multi-subject library shuffle",
                ));
            }
            EffectSubject::TargetAlias(_) => {
                return Err(EngineError::Illegal(
                    "unlowered target alias reached library shuffle resolution",
                ));
            }
        }
    }

    super::battlefield_returns::begin_battlefield_cohort_move(
        cx,
        object_ids,
        OwnerZoneDestination::Library(LibraryPlacement::Shuffle),
        affected_owners,
    )
}

pub(super) fn shuffle_nonland_permanents_into_owners_libraries(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries { players } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let RelativePlayerSet::TargetedPlayer { group_index, .. } = players else {
        return Err(EngineError::Illegal(
            "nonland library shuffle requires a targeted player",
        ));
    };
    let target_player = super::target_player_from_group(cx.target_receipts, group_index).ok_or(
        EngineError::Illegal("nonland library shuffle is missing its target player"),
    )?;
    let target_live = cx
        .engine
        .state
        .player_idx(target_player)
        .is_some_and(|index| !cx.engine.state.players[index].has_lost);
    let cohort_permanents = if target_live {
        super::current_targeted_player_control_cohort(cx.engine, target_player).permanents
    } else {
        cx.engine
            .state
            .departed_targeted_player_control_cohorts
            .get(&target_player)
            .filter(|cohort| cohort.player_id == target_player)
            .ok_or(EngineError::Illegal(
                "nonland library shuffle is missing its departed targeted-player cohort",
            ))?
            .permanents
            .clone()
    };

    let mut affected_owners = Vec::new();
    let mut object_ids = Vec::new();
    for member in &cohort_permanents {
        let current_generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&member.object_id)
            .copied()
            .unwrap_or(0);
        let current_battlefield_object = current_generation == member.zone_change_generation
            && cx
                .engine
                .state
                .objects
                .get(&member.object_id)
                .is_some_and(|object| object.zone == Zone::Battlefield);
        let is_nonland = if current_battlefield_object {
            cx.engine
                .characteristics(member.object_id)
                .is_some_and(|characteristics| !characteristics.has_type("Land"))
        } else {
            cx.engine
                .state
                .last_known_information
                .types(&(member.object_id, member.zone_change_generation))
                .is_some_and(|types| !types.iter().any(|kind| kind == "Land"))
        };
        if !is_nonland {
            continue;
        }
        if !affected_owners.contains(&member.owner) {
            affected_owners.push(member.owner);
        }
        if !current_battlefield_object {
            continue;
        }
        object_ids.push(member.object_id);
    }

    // The shared transaction performs each qualifying move, all Commander replacements, and
    // every surviving library shuffle at one boundary. Stale/departed cohort entries retain only
    // their owner receipts, so they still contribute the required surviving-owner shuffle.
    super::battlefield_returns::begin_battlefield_cohort_move(
        cx,
        object_ids,
        OwnerZoneDestination::Library(LibraryPlacement::Shuffle),
        affected_owners,
    )
}

pub(super) fn choose_hand_cards(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ChooseHandCards {
        action,
        count,
        target: _,
        chooser,
        card_filter,
        optional,
        visibility,
        cast_permission,
        reveals,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let cast_permission = cast_permission
        .filter(|permission| {
            permission
                .cast_cost
                .as_ref()
                .is_none_or(|condition| cx.top.cast_cost_condition_matches(condition))
        })
        .map(|permission| permission.mana);
    let amount_context = AmountContext::for_stack_item(cx.top, cx.top.controller)
        .with_previous_effect_result(cx.previous_effect_result);
    let count = cx.engine.resolve_amount(&count, amount_context);
    let reveals = reveals.map(|reveals| cx.engine.resolve_amount(&reveals, amount_context));
    let Some(target) = cx
        .targets
        .first()
        .copied()
        .filter(|&target| cx.target_is_current_in_role(target, 0))
    else {
        return Ok(EffectOutcome::Continue);
    };
    choose_hand_cards_for_player(
        cx,
        target as PlayerId,
        HandCardChoiceSpec {
            count,
            chooser,
            card_filter,
            eligible_override: None,
            optional,
            visibility,
            action,
            put_prompt: None,
            entry_cause: None,
            entry_tapped: false,
            entry_attacking: None,
            cast_permission,
            reveals,
        },
    )
}

pub(super) fn put_permanent_from_hand(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let (filter, max_mana_value, up_to_count, tapped, tapped_and_attacking) = match effect {
        SpellEffectKind::PutPermanentFromHand {
            filter,
            max_mana_value,
            up_to_count,
            tapped,
            tapped_and_attacking,
        } => (
            filter,
            max_mana_value,
            up_to_count,
            tapped,
            tapped_and_attacking,
        ),
        _ => return Err(EngineError::Illegal("resolution dispatch mismatch")),
    };
    let up_to_count = cx.engine.resolve_amount(
        &up_to_count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let trigger_object_max_mana_value = match max_mana_value {
        None => None,
        Some(tricerules_card_model::primitives::ManaValueLimit::TriggerObject) => {
            super::super::targeting::trigger_object_mana_value(cx.engine, cx.top.trigger_context)
        }
        Some(tricerules_card_model::primitives::ManaValueLimit::ActivatedAbilityX) => {
            return Err(EngineError::Illegal(
                "PutPermanentFromHand cannot consume the activated-ability X bound",
            ));
        }
    };
    let missing_trigger_object =
        max_mana_value.is_some() && trigger_object_max_mana_value.is_none();
    let candidates = if missing_trigger_object {
        Vec::new()
    } else {
        cx.engine
            .state
            .player_idx(cx.controller)
            .map(|index| cx.engine.state.players[index].hand.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|object_id| {
                let Some(object) = cx.engine.state.objects.get(object_id) else {
                    return false;
                };
                let Some(definition) = cx.engine.registry.get(&object.card_id) else {
                    return false;
                };
                let is_permanent = definition.matches_card_type_outside_stack(CardTypeFilter::Land)
                    || definition.matches_card_type_outside_stack(CardTypeFilter::NonlandPermanent);
                is_permanent
                    && trigger_object_max_mana_value
                        .is_none_or(|maximum| definition.mana_value_outside_stack() <= maximum)
                    && zone_card_matches_filter(
                        &cx.engine.state,
                        cx.engine.registry,
                        *object_id,
                        filter.as_ref(),
                    )
            })
            .collect()
    };
    let put_prompt = match filter.as_ref().and_then(|filter| filter.card_type) {
        Some(CardTypeFilter::Land) => "land card",
        Some(CardTypeFilter::Creature) => "creature card",
        _ => "permanent card",
    };
    let entry_cause = cx.top.trigger_use_key.clone();
    choose_hand_cards_for_player(
        cx,
        cx.controller,
        HandCardChoiceSpec {
            count: up_to_count,
            chooser: HandCardChooser::AffectedPlayer,
            card_filter: None,
            eligible_override: Some(candidates),
            optional: true,
            visibility: HandChoiceVisibility::PrivateLook,
            action: HandCardAction::PutOntoBattlefield,
            put_prompt: Some(put_prompt),
            entry_cause,
            entry_tapped: tapped,
            entry_attacking: tapped_and_attacking,
            cast_permission: None,
            reveals: None,
        },
    )
}

pub(in crate::engine) struct HandCardChoiceSpec {
    pub(in crate::engine) count: u32,
    pub(in crate::engine) chooser: HandCardChooser,
    pub(in crate::engine) card_filter: Option<CardTypeFilter>,
    pub(in crate::engine) eligible_override: Option<Vec<ObjectId>>,
    pub(in crate::engine) optional: bool,
    pub(in crate::engine) visibility: HandChoiceVisibility,
    pub(in crate::engine) action: HandCardAction,
    pub(in crate::engine) put_prompt: Option<&'static str>,
    pub(in crate::engine) entry_cause: Option<TriggerUseKey>,
    pub(in crate::engine) entry_tapped: bool,
    pub(in crate::engine) entry_attacking: Option<ZoneCardFilter>,
    pub(in crate::engine) cast_permission: Option<ManaSpendPermission>,
    /// The affected player reveals only this many cards, and the chooser picks among those.
    pub(in crate::engine) reveals: Option<u32>,
}
fn choose_hand_cards_for_player(
    cx: &mut EffectCx<'_>,
    affected_player: PlayerId,
    spec: HandCardChoiceSpec,
) -> Result<EffectOutcome, EngineError> {
    let Some(player_index) = cx.engine.state.player_idx(affected_player) else {
        return Ok(EffectOutcome::Continue);
    };
    let hand = cx.engine.state.players[player_index].hand.clone();
    match spec.reveals {
        // No cards are revealed, so there is nothing to choose.
        Some(0) => return Ok(EffectOutcome::Continue),
        Some(reveals) if (reveals as usize) < hand.len() => {
            return Ok(park_hand_reveal_choice(
                cx,
                affected_player,
                &hand,
                reveals,
                spec,
            ));
        }
        // CR 609.3: a player with no more cards than that reveals the whole hand.
        _ => {}
    }

    if spec.chooser == HandCardChooser::Random {
        let eligible = eligible_hand_cards(cx.engine, &hand, &spec);
        if spec.visibility == HandChoiceVisibility::PublicReveal {
            reveal_hand_cards(
                cx.engine,
                cx.events,
                affected_player,
                &hand,
                cx.top.id,
                cx.spell_label,
            );
        }
        if spec.count == 0 {
            return Ok(EffectOutcome::Continue);
        }
        let action = spec.action;
        let spell_label = cx.spell_label;
        let engine = &mut *cx.engine;
        let events = &mut *cx.events;
        let chosen_count = (spec.count as usize).min(eligible.len());
        if chosen_count == 0 {
            events.push(ev_log(format!(
                "P{affected_player} has no eligible cards to {} ({spell_label}).",
                hand_action_verb(action)
            )));
        } else {
            let mut shuffled = eligible;
            shuffle_object_ids_for_current_command(&engine.state, affected_player, &mut shuffled);
            let selected: Vec<_> = shuffled.into_iter().take(chosen_count).collect();
            if action == HandCardAction::Discard
                && engine.has_discard_library_replacement(affected_player)
            {
                let batch = engine.start_discard_replacements(
                    ParkedStackResolution::dedicated(cx.top.clone()),
                    selected
                        .iter()
                        .map(|oid| (affected_player, *oid, crate::state::DiscardCause::Effect))
                        .collect(),
                    spec.visibility == HandChoiceVisibility::PublicReveal,
                )?;
                events.extend(batch.events);
                return Ok(EffectOutcome::Suspended);
            }
            let mut discard_receipts = Vec::new();
            for oid in selected {
                let (result, discard_receipt) = perform_hand_card_action(
                    engine,
                    events,
                    affected_player,
                    oid,
                    action,
                    spell_label,
                )?;
                cx.effect_result.record_cards([result])?;
                discard_receipts.extend(discard_receipt);
            }
            if !discard_receipts.is_empty() {
                engine.fire_discard_batches(vec![(affected_player, discard_receipts)], events);
            }
        }
        return Ok(EffectOutcome::Continue);
    }

    let stack = cx.parked_stack();
    Ok(
        match offer_hand_choice(
            cx.engine,
            cx.events,
            stack,
            cx.spell_label,
            cx.controller,
            affected_player,
            &hand,
            spec,
        ) {
            Some(_) => EffectOutcome::Continue,
            None => EffectOutcome::Suspended,
        },
    )
}

fn eligible_hand_cards(
    engine: &GameEngine,
    shown: &[ObjectId],
    spec: &HandCardChoiceSpec,
) -> Vec<ObjectId> {
    spec.eligible_override.clone().unwrap_or_else(|| {
        shown
            .iter()
            .copied()
            .filter(|object_id| {
                card_matches_type_filter(
                    &engine.state,
                    engine.registry,
                    *object_id,
                    spec.card_filter.as_ref(),
                )
            })
            .collect()
    })
}

fn hand_card_generations(engine: &GameEngine, cards: &[ObjectId]) -> Vec<(ObjectId, u64)> {
    cards
        .iter()
        .map(|object_id| {
            let generation = engine.state.zone_change_generation.get(object_id);
            (*object_id, generation.copied().unwrap_or(0))
        })
        .collect()
}

/// Reveal hand cards to every player when no pending choice will present them.
fn reveal_hand_cards(
    engine: &GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    player: PlayerId,
    cards: &[ObjectId],
    source_id: ObjectId,
    source_name: &str,
) {
    events.extend(super::super::reveals::reveal_cards(
        &engine.state,
        engine.registry,
        cards,
        source_id,
        source_name,
    ));
    if !cards.is_empty() {
        events.push(ev_log(format!(
            "P{player} reveals: {}.",
            cards
                .iter()
                .map(|&oid| object_display_name(&engine.state, engine.registry, oid))
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }
}

/// Ask `affected_player` which `reveals` cards of a larger hand to reveal. This choice is private:
/// the other cards stay hidden, and `finish_hand_choice` then offers only the picked cards to the
/// controller.
fn park_hand_reveal_choice(
    cx: &mut EffectCx<'_>,
    affected_player: PlayerId,
    hand: &[ObjectId],
    reveals: u32,
    spec: HandCardChoiceSpec,
) -> EffectOutcome {
    let stack = cx.parked_stack();
    let engine = &mut *cx.engine;
    let source_id = cx.top.id;
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, hand);
    let noun = if reveals == 1 { "card" } else { "cards" };
    let prompt = format!("P{affected_player}: choose {reveals} {noun} from your hand to reveal.");
    let choice_kind = custom::ChoiceKind::HandCards;
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                deciding_player_id: affected_player,
                source_object_id: source_id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: hand.to_vec(),
                candidate_card_ids,
                candidate_names,
                min: reveals,
                max: reveals,
                candidate_selectable: vec![true; hand.len()],
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(prompt.clone()));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        affected_player,
        PendingResolutionPresentation {
            source_object_id: source_id,
            candidates: hand.to_vec(),
            min: reveals,
            max: reveals,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind,
        },
        ResolutionContinuation::HandChoice {
            stack,
            hand_choice: PendingHandChoice {
                affected_player,
                action: spec.action,
                program_selection: false,
                candidate_generations: hand_card_generations(engine, hand),
                revealed: false,
                entry_cause: None,
                entry_tapped: false,
                entry_attacking: None,
                cast_permission: spec.cast_permission,
                then_choose: Some(PendingRevealedHandChoice {
                    count: spec.count,
                    card_filter: spec.card_filter,
                    optional: spec.optional,
                }),
            },
        },
    ));
    EffectOutcome::Suspended
}

/// Offer a nonrandom choice among `shown`: a player's whole hand, or the part they picked to
/// reveal. Returns the stack unparked when there is nothing to choose.
#[allow(clippy::too_many_arguments)]
pub(in crate::engine) fn offer_hand_choice(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    stack: ParkedStackResolution,
    source_name: &str,
    controller: PlayerId,
    affected_player: PlayerId,
    shown: &[ObjectId],
    spec: HandCardChoiceSpec,
) -> Option<ParkedStackResolution> {
    let source_id = stack.item.id;
    let eligible = eligible_hand_cards(engine, shown, &spec);
    let HandCardChoiceSpec {
        count,
        chooser,
        optional,
        visibility,
        action,
        put_prompt,
        entry_cause,
        entry_tapped,
        entry_attacking,
        cast_permission,
        ..
    } = spec;
    if visibility == HandChoiceVisibility::PublicReveal && (count == 0 || eligible.is_empty()) {
        reveal_hand_cards(
            engine,
            events,
            affected_player,
            shown,
            source_id,
            source_name,
        );
    }
    // "Discards X cards" with X = 0 asks for nothing.
    if count == 0 {
        return Some(stack);
    }

    let optional_battlefield_choice = optional && action == HandCardAction::PutOntoBattlefield;
    if eligible.is_empty() && !optional_battlefield_choice {
        events.push(ev_log(format!(
            "P{affected_player} has no eligible cards to {} ({source_name}).",
            hand_action_verb(action)
        )));
        return Some(stack);
    }

    let n = (eligible.len() as u32).min(count);
    let min = if optional { 0 } else { n };
    // Hand contents are private. Keep an optional battlefield instruction's public upper bound
    // stable even when no card currently qualifies; the chooser's private selectable mask carries
    // the legal cohort.
    let max = if optional_battlefield_choice {
        count
    } else {
        n
    };
    let deciding_player = match chooser {
        HandCardChooser::AffectedPlayer => affected_player,
        HandCardChooser::Controller => controller,
        HandCardChooser::Random => unreachable!("handled above"),
    };
    let choice_kind = match chooser {
        HandCardChooser::AffectedPlayer => custom::ChoiceKind::HandCards,
        HandCardChooser::Controller => custom::ChoiceKind::OpponentHand,
        HandCardChooser::Random => unreachable!("handled above"),
    };
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, shown);
    let candidate_selectable = shown
        .iter()
        .map(|object_id| eligible.contains(object_id))
        .collect();
    let verb = hand_action_verb(action);
    let prompt = if action == HandCardAction::PutOntoBattlefield {
        let put_prompt = put_prompt.unwrap_or("permanent card");
        let destination = if entry_tapped {
            "the battlefield tapped"
        } else {
            "the battlefield"
        };
        if count == 1 {
            format!(
                "P{deciding_player}: you may choose a {put_prompt} from your hand to put onto {destination}."
            )
        } else {
            format!(
                "P{deciding_player}: you may choose up to {count} {put_prompt}s from your hand to put onto {destination}."
            )
        }
    } else if optional {
        format!("P{deciding_player}: you may choose a card for P{affected_player} to {verb}.")
    } else {
        format!("P{deciding_player}: choose {n} card(s) for P{affected_player} to {verb}.")
    };
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: deciding_player,
                source_object_id: source_id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: shown.to_vec(),
                candidate_card_ids,
                candidate_names,
                min,
                max,
                ordered: false,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable,
                public_reveal: if visibility == HandChoiceVisibility::PublicReveal {
                    super::super::reveals::reveal_choice(
                        &engine.state,
                        engine.registry,
                        shown,
                        source_id,
                        source_name,
                    )
                } else {
                    None
                },
                candidate_source_zones: Vec::new(),
                ..Default::default()
            },
        )),
    });
    events.push(ev_log(prompt.clone()));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        deciding_player,
        PendingResolutionPresentation {
            source_object_id: source_id,
            candidates: eligible.clone(),
            min,
            max,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind,
        },
        ResolutionContinuation::HandChoice {
            stack,
            hand_choice: PendingHandChoice {
                affected_player,
                action,
                program_selection: false,
                candidate_generations: hand_card_generations(engine, &eligible),
                revealed: visibility == HandChoiceVisibility::PublicReveal,
                entry_cause,
                entry_tapped,
                entry_attacking,
                cast_permission,
                then_choose: None,
            },
        },
    ));
    None
}

/// Ask the resolving controller to choose an exact-as-possible ordered cohort from their live
/// hand for a typed resolution-program result. The selection itself is private and does not move
/// cards; `finish_hand_choice` captures generation-bound references for a later instruction.
pub(super) fn select_hand_cards_for_program(
    cx: &mut EffectCx<'_>,
    count: u32,
    ordered: bool,
    authored_prompt: &str,
) -> Result<EffectOutcome, EngineError> {
    let program = cx
        .program_state
        .clone()
        .ok_or(EngineError::ProgramInvariant(
            "hand selection has no owning program frame",
        ))?;
    // The owning frame is retained as-is: this choice publishes its own selection on resume.
    let stack = ParkedStackResolution::for_program(
        cx.top.clone(),
        None,
        cx.resume_previous_result.cloned().unwrap_or_default(),
        program,
    );
    let engine = &mut *cx.engine;
    let top = cx.top;
    let result = &mut *cx.effect_result;
    let events = &mut *cx.events;
    let Some(player_index) = engine.state.player_idx(top.controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let hand = engine.state.players[player_index].hand.clone();
    let chosen_count = count.min(hand.len() as u32);
    if chosen_count == 0 {
        result.set(crate::state::ProgramValue::HandSelection(Vec::new()));
        return Ok(EffectOutcome::Continue);
    }

    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &hand);
    let prompt = authored_prompt.trim().to_string();
    if prompt.is_empty() {
        return Err(EngineError::Illegal(
            "resolution-program hand prompt is empty",
        ));
    }
    let choice_kind = rv1::ChoiceKind::HandCards;
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                deciding_player_id: top.controller,
                source_object_id: top.id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: hand.clone(),
                candidate_card_ids,
                candidate_names,
                min: chosen_count,
                max: chosen_count,
                ordered,
                candidate_selectable: vec![true; hand.len()],
                public_reveal: None,
                ..Default::default()
            },
        )),
    });
    events.push(ev_log(prompt.clone()));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        top.controller,
        PendingResolutionPresentation {
            source_object_id: top.id,
            candidates: hand.clone(),
            min: chosen_count,
            max: chosen_count,
            ordered,
            prompt,
            choice_kind,
            unique_names: false,
        },
        ResolutionContinuation::HandChoice {
            stack,
            hand_choice: PendingHandChoice {
                affected_player: top.controller,
                // `program_selection` is handled before this fallback action can commit.
                action: HandCardAction::Discard,
                program_selection: true,
                candidate_generations: hand
                    .iter()
                    .map(|object_id| {
                        (
                            *object_id,
                            engine
                                .state
                                .zone_change_generation
                                .get(object_id)
                                .copied()
                                .unwrap_or(0),
                        )
                    })
                    .collect(),
                revealed: false,
                entry_cause: None,
                entry_tapped: false,
                entry_attacking: None,
                cast_permission: None,
                then_choose: None,
            },
        },
    ));
    Ok(EffectOutcome::Suspended)
}

fn hand_action_verb(action: HandCardAction) -> &'static str {
    match action {
        HandCardAction::Discard => "discard",
        HandCardAction::Exile => "exile",
        HandCardAction::PutOntoBattlefield => "put onto the battlefield",
    }
}

/// Commit one card of a semantic discard action without publishing triggers. Callers collect the
/// returned receipt and publish the action's batch through [`GameEngine::fire_discard_batches`].
pub(in crate::engine) fn perform_discard_action(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    affected_player: PlayerId,
    object_id: ObjectId,
    spell_label: &str,
    cause: crate::state::DiscardCause,
) -> Result<(CardResultEntry, crate::state::DiscardReceipt), EngineError> {
    let (card_name, moved, discard_receipt) =
        engine.commit_discard(affected_player, object_id, cause, false)?;
    events.push(moved);
    events.push(ev_log(format!(
        "P{affected_player} discards {card_name} ({spell_label})."
    )));
    Ok((
        payment::card_result_entry(
            &engine.state,
            engine.registry,
            CardResultAction::Discard,
            affected_player,
            object_id,
        ),
        discard_receipt,
    ))
}

fn perform_exile_from_hand(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    affected_player: PlayerId,
    object_id: ObjectId,
    spell_label: &str,
) -> Result<CardResultEntry, EngineError> {
    let card_name = object_display_name(&engine.state, engine.registry, object_id);
    move_object_to_zone(
        &mut engine.state,
        engine.registry,
        object_id,
        Zone::Exile,
        None,
    )?;
    events.push(permanent_moved_event(
        &engine.state,
        object_id,
        affected_player,
        rv1::permanent_moved::Destination::Exile,
    ));
    events.push(ev_log(format!(
        "P{affected_player} exiles {card_name} from their hand ({spell_label})."
    )));
    Ok(payment::card_result_entry(
        &engine.state,
        engine.registry,
        CardResultAction::Exile,
        affected_player,
        object_id,
    ))
}

pub(crate) fn perform_hand_card_action(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    affected_player: PlayerId,
    object_id: ObjectId,
    action: HandCardAction,
    spell_label: &str,
) -> Result<(CardResultEntry, Option<crate::state::DiscardReceipt>), EngineError> {
    match action {
        HandCardAction::Discard => perform_discard_action(
            engine,
            events,
            affected_player,
            object_id,
            spell_label,
            crate::state::DiscardCause::Effect,
        )
        .map(|(entry, receipt)| (entry, Some(receipt))),
        HandCardAction::Exile => {
            perform_exile_from_hand(engine, events, affected_player, object_id, spell_label)
                .map(|entry| (entry, None))
        }
        HandCardAction::PutOntoBattlefield => Err(EngineError::Illegal(
            "putting a chosen hand card onto the battlefield requires the entry pipeline",
        )),
    }
}

pub(super) fn mill_target_player(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::MillTargetPlayer { count, .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let recipients = cx
        .targets
        .first()
        .copied()
        .filter(|&target| cx.target_is_current_in_role(target, 0))
        .map(|target| target as PlayerId);
    if let Some(recipient) = recipients {
        let amount = cx.engine.resolve_amount(
            &count,
            AmountContext::for_stack_item(cx.top, cx.controller)
                .with_previous_effect_result(cx.previous_effect_result),
        );
        *cx.effect_result = mill_players(cx, &[(recipient, amount)])?.into();
    }

    Ok(EffectOutcome::Continue)
}

pub(super) fn mill(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Mill { count, who } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let amount_context = AmountContext::for_stack_item(cx.top, cx.controller)
        .with_previous_effect_result(cx.previous_effect_result);
    let recipients = player_recipients(cx, who);
    let mills = if amount_uses_recipient_hand_count(&count) {
        recipients
            .into_iter()
            .map(|recipient| {
                let context = amount_context.with_affected_player(recipient);
                (recipient, cx.engine.resolve_amount(&count, context))
            })
            .collect::<Vec<_>>()
    } else {
        let amount = cx.engine.resolve_amount(&count, amount_context);
        recipients
            .into_iter()
            .map(|recipient| (recipient, amount))
            .collect()
    };
    let result = mill_players(cx, &mills)?;
    *cx.effect_result = result.into();
    Ok(EffectOutcome::Continue)
}

fn amount_uses_recipient_hand_count(amount: &Amount) -> bool {
    match amount {
        Amount::Count(expression) => count_uses_recipient_hand_count(expression),
        Amount::DivideRoundedDown { amount, .. } => amount_uses_recipient_hand_count(amount),
        _ => false,
    }
}

fn count_uses_recipient_hand_count(expression: &CountExpression) -> bool {
    match expression {
        CountExpression::CardsInHandForRecipient => true,
        CountExpression::Affine { terms, .. } => terms
            .iter()
            .any(|term| count_uses_recipient_hand_count(&term.quantity)),
        _ => false,
    }
}

/// CR 614.1a / 614.5 / 616.1: how many cards each player mills after replacements. The mills are
/// one event, so every player's order is settled before any card moves (CR 101.4).
fn replaced_mill_counts(
    engine: &mut GameEngine,
    mills: &[(PlayerId, u32)],
) -> Result<Vec<(PlayerId, u32)>, EngineError> {
    use tricerules_card_model::primitives::MillModification;
    let mut replaced = Vec::with_capacity(mills.len());
    let mut undecided = false;
    for &(player, count) in mills {
        if count == 0 {
            replaced.push((player, 0));
            continue;
        }
        let event = engine.state.next_replaced_event();
        let state = &engine.state;
        let replacements =
            active_static_replacements(state, engine.registry, |ability| match ability {
                StaticAbilityDef::ReplaceMill {
                    players,
                    modification,
                } => Some((*players, *modification)),
                _ => None,
            })
            .into_iter()
            .filter(|(_, _, controller, (players, _))| {
                crate::engine::history::relative_player_set_contains(
                    state,
                    *players,
                    *controller,
                    player,
                )
            })
            .map(
                |(application, source, _, (_, modification))| AmountReplacement {
                    application,
                    source,
                    modification: match modification {
                        MillModification::Double => AmountModification::Double,
                        MillModification::Plus(more) => AmountModification::Plus(more),
                    },
                },
            )
            .collect();
        let wording = AmountWording {
            event: "milling",
            action: "Mill",
            unit: "card(s)",
        };
        match replaced_amount(
            state,
            engine.registry,
            event,
            player,
            count,
            replacements,
            wording,
        ) {
            Some(count) => replaced.push((player, u32::try_from(count).unwrap_or(u32::MAX))),
            None => undecided = true,
        }
    }
    if undecided {
        return Err(engine.state.require_replacement_order());
    }
    Ok(replaced)
}

fn mill_players(
    cx: &mut EffectCx<'_>,
    mills: &[(PlayerId, u32)],
) -> Result<CardResultCohort, EngineError> {
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let spell_label = cx.spell_label;
    let mut result = CardResultCohort::default();

    for (pid, count) in replaced_mill_counts(engine, mills)? {
        let Some(pi) = engine.state.player_idx(pid) else {
            continue;
        };
        let mut milled = 0u32;
        for _ in 0..count {
            let Some(oid) = engine.state.players[pi].library.front().copied() else {
                break;
            };
            let input_generation = engine
                .state
                .zone_change_generation
                .get(&oid)
                .copied()
                .unwrap_or(0);
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                oid,
                Zone::Graveyard,
                None,
            )?;
            events.push(permanent_moved_event(
                &engine.state,
                oid,
                pid,
                rv1::permanent_moved::Destination::Graveyard,
            ));
            result.cards.push(payment::committed_card_result_entry(
                &engine.state,
                engine.registry,
                CardResultAction::Mill,
                pid,
                oid,
                Zone::Library,
                input_generation,
            )?);
            milled += 1;
        }
        // CR 609.3: a mill that runs out of library cards does only as much as possible.
        result.incomplete |= milled < count;
        events.push(ev_log(format!(
            "{spell_label} mills {milled} card(s) from P{pid}"
        )));
    }

    Ok(result)
}

pub(super) fn target_player_sacrifices(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::TargetPlayerSacrifices {
        filter,
        restriction,
        ..
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let target = cx
        .targets
        .first()
        .copied()
        .filter(|&target| cx.target_is_current_in_role(target, 0));
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let spell_label = cx.spell_label;

    if let Some(tid) = target {
        if let Some(pi) = engine.state.player_idx(tid as i32) {
            let pid = engine.state.players[pi].id;
            // Collect matching permanents on the target player's battlefield.
            let qualifying: Vec<ObjectId> = engine
                .current_player_sacrifice_candidates(
                    pid,
                    &filter,
                    None,
                    &HashSet::new(),
                    restriction,
                )
                .into_iter()
                .map(|(oid, _)| oid)
                .collect();
            if qualifying.is_empty() {
                events.push(ev_log(format!(
                    "P{pid} has no valid permanents to sacrifice ({spell_label})."
                )));
            } else {
                let candidate_card_ids: Vec<String> = qualifying
                    .iter()
                    .map(|&oid| {
                        engine
                            .state
                            .objects
                            .get(&oid)
                            .map(|o| o.card_id.clone())
                            .unwrap_or_default()
                    })
                    .collect();
                let candidate_names: Vec<String> = candidate_card_ids
                    .iter()
                    .map(|cid| {
                        engine
                            .registry
                            .get(cid)
                            .map(|d| d.name.clone())
                            .unwrap_or_else(|| cid.clone())
                    })
                    .collect();
                let prompt = format!("P{pid}: choose a permanent to sacrifice ({spell_label}).");
                events.push(rv1::RuledEvent {
                    ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                        rv1::ResolutionChoiceRequired {
                            resolution_prompt_id: 0,
                            accepted_permanent_selections: Vec::new(),
                            candidate_token_identities: Vec::new(),
                            candidate_player_ids: Vec::new(),
                            deciding_player_id: pid,
                            source_object_id: top.id,
                            prompt_text: prompt.clone(),
                            // Revealed: the battlefield is public so no
                            // hidden-zone redaction is needed.
                            choice_kind: custom::ChoiceKind::Revealed as i32,
                            candidate_object_ids: qualifying.clone(),
                            candidate_card_ids,
                            candidate_names,
                            min: 1,
                            max: 1,
                            ordered: false,
                            unique_names: false,
                            candidate_server_card_ids: Vec::new(),
                            candidate_selectable: Vec::new(),
                            public_reveal: None,
                            candidate_source_zones: Vec::new(),
                            ..Default::default()
                        },
                    )),
                });
                events.push(ev_log(prompt.clone()));
                engine.state.pending_resolution = Some(PendingResolution::new_choice(
                    pid,
                    PendingResolutionPresentation {
                        source_object_id: top.id,
                        candidates: qualifying,
                        min: 1,
                        max: 1,
                        ordered: false,
                        unique_names: false,
                        prompt,
                        choice_kind: custom::ChoiceKind::Revealed,
                    },
                    ResolutionContinuation::Sacrifice {
                        stack: ParkedStackResolution::dedicated(top.clone()),
                    },
                ));
                return Ok(EffectOutcome::Suspended);
            }
        }
    }

    Ok(EffectOutcome::Continue)
}

pub(super) fn choose_card(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ChooseCard {
        source,
        filter,
        destination,
        optional,
        count,
        max_total_mana_value,
        chooser,
        linked_exile_id,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let recipients = super::player_recipients(cx, chooser);
    let [chooser] = recipients.as_slice() else {
        return Err(EngineError::Illegal(
            "card choice requires exactly one deciding player",
        ));
    };
    let chooser = *chooser;
    // CR 800.4a: a player who left has no graveyard to choose from.
    if cx
        .engine
        .state
        .player_idx(chooser)
        .is_none_or(|index| cx.engine.state.players[index].has_lost)
    {
        return Ok(EffectOutcome::Continue);
    }
    let linked_exile_key = linked_exile_id
        .map(|link| ability_linked_exile_key(cx.engine, cx.top, link))
        .transpose()?;
    let mut candidate_refs = Vec::new();
    let mut seen = HashSet::new();
    match source {
        ChooseCardSource::WholeCurrentGraveyard
        | ChooseCardSource::EveryGraveyard
        | ChooseCardSource::OpponentGraveyards => {
            let graveyard_cards = cx
                .engine
                .state
                .players
                .iter()
                .filter(|player| match source {
                    ChooseCardSource::WholeCurrentGraveyard => player.id == chooser,
                    ChooseCardSource::OpponentGraveyards => player.id != chooser,
                    _ => true,
                })
                .flat_map(|player| player.graveyard.iter().copied())
                .collect::<Vec<_>>();
            for oid in graveyard_cards {
                let generation = cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&oid)
                    .copied()
                    .unwrap_or(0);
                let source_zone = Zone::Graveyard;
                if seen.insert((oid, generation))
                    && live_choose_card_candidate(cx.engine, oid, generation, source_zone)
                    && choose_card_filter_matches(cx.engine, oid, source_zone, &filter)
                {
                    candidate_refs.push(crate::state::CardChoiceCandidateRef {
                        object_id: oid,
                        zone_change_generation: generation,
                        source_zone,
                    });
                }
            }
        }
        ChooseCardSource::CardResultCohort { players } => {
            for entry in cx.previous_effect_result.card_entries() {
                let Some(candidate) =
                    committed_choose_card_candidate(cx.engine, entry, chooser, players, &filter)
                else {
                    continue;
                };
                // A card already on the battlefield or the stack cannot be put onto the
                // battlefield from its result zone.
                if matches!(
                    destination,
                    tricerules_card_model::primitives::GraveyardDestination::Battlefield { .. }
                ) && matches!(candidate.source_zone, Zone::Battlefield | Zone::Stack)
                {
                    continue;
                }
                if seen.insert((candidate.object_id, candidate.zone_change_generation)) {
                    candidate_refs.push(candidate);
                }
            }
        }
    }
    // A card dearer than the whole budget is never part of a legal choice.
    if let Some(budget) = max_total_mana_value {
        candidate_refs.retain(|candidate| {
            choose_card_mana_value(cx.engine, candidate.object_id) <= u64::from(budget)
        });
    }
    if candidate_refs.is_empty() {
        cx.events.push(ev_log(format!(
            "P{chooser} has no matching public card ({}).",
            cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    }

    let candidates = candidate_refs
        .iter()
        .map(|candidate| candidate.object_id)
        .collect::<Vec<_>>();
    let (candidate_card_ids, candidate_names) = candidate_identities(cx.engine, &candidates);
    let choice_kind = if candidate_refs.iter().all(|candidate| {
        candidate.source_zone == Zone::Graveyard
            && cx
                .engine
                .state
                .objects
                .get(&candidate.object_id)
                .is_some_and(|object| object.owner == chooser)
    }) {
        custom::ChoiceKind::GraveyardCards
    } else {
        custom::ChoiceKind::ZoneSearch
    };
    let max = count.min(candidate_refs.len() as u32);
    let min = match (optional, max_total_mana_value) {
        (true, _) => 0,
        // The rest may not fit the budget, so only one card is certain.
        (false, Some(_)) => 1,
        (false, None) => max,
    };
    let selection_alternatives = max_total_mana_value.map_or_else(Vec::new, |budget| {
        let values = candidates
            .iter()
            .map(|&oid| choose_card_mana_value(cx.engine, oid))
            .collect::<Vec<_>>();
        budgeted_choice_alternatives(&values, u64::from(budget), max)
    });
    let quantity = match (count, optional) {
        (1, _) => "a matching card".to_owned(),
        (_, true) => format!("up to {count} matching cards"),
        (_, false) => format!("{count} matching cards"),
    };
    let budget = max_total_mana_value
        .map(|budget| format!(" with total mana value {budget} or less"))
        .unwrap_or_default();
    let prompt = if optional {
        format!("P{chooser}: you may choose {quantity}{budget} from the offered public zones.")
    } else {
        format!("P{chooser}: choose {quantity}{budget} from the offered public zones.")
    };
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                deciding_player_id: chooser,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                min,
                max,
                ordered: false,
                candidate_names,
                candidate_server_card_ids: Vec::new(),
                candidate_source_zones: candidate_refs
                    .iter()
                    .map(|candidate| choice_candidate_source_zone(candidate.source_zone) as i32)
                    .collect(),
                selection_alternatives,
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(prompt.clone()));
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        chooser,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates,
            min,
            max,
            ordered: false,
            prompt,
            choice_kind,
            unique_names: false,
        },
        ResolutionContinuation::ChooseCard {
            stack: cx.parked_stack(),
            chooser,
            destination,
            candidates: candidate_refs,
            max_total_mana_value,
            linked_exile_key,
            spell_label: cx.spell_label.to_string(),
        },
    ));
    Ok(EffectOutcome::Suspended)
}

pub(in crate::engine) fn choose_card_mana_value(engine: &GameEngine, oid: ObjectId) -> u64 {
    super::super::card_predicates::zone_card_characteristics_through_layer_5(
        &engine.state,
        engine.registry,
        oid,
    )
    .map_or(0, |characteristics| u64::from(characteristics.mana_value))
}

/// Every legal selection of one card, or of two within the budget. Two cheap cards (each at most
/// half the budget) always fit together; a dearer card fits only with cards that leave it room.
fn budgeted_choice_alternatives(
    values: &[u64],
    budget: u64,
    max: u32,
) -> Vec<rv1::ResolutionSelectionAlternative> {
    let mut alternatives = vec![rv1::ResolutionSelectionAlternative {
        count: 1,
        candidate_indices: (0..values.len() as u32).collect(),
    }];
    if max < 2 {
        return alternatives;
    }
    let indices_where = |keep: &dyn Fn(usize) -> bool| {
        (0..values.len())
            .filter(|&index| keep(index))
            .map(|index| index as u32)
            .collect::<Vec<_>>()
    };
    let mut pairs = vec![indices_where(&|index| values[index] * 2 <= budget)];
    for (dear, value) in values.iter().enumerate() {
        if value * 2 > budget {
            pairs.push(indices_where(&|index| {
                index == dear || values[index] + value <= budget && values[index] * 2 <= budget
            }));
        }
    }
    alternatives.extend(
        pairs
            .into_iter()
            .filter(|candidate_indices| candidate_indices.len() > 1)
            .map(|candidate_indices| rv1::ResolutionSelectionAlternative {
                count: 2,
                candidate_indices,
            }),
    );
    alternatives
}

/// Every milled card that matches goes to its owner's hand as one event, once each commander's
/// owner has chosen its destination (CR 903.9b).
pub(super) fn put_milled_cards_into_hand(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PutMilledCardsIntoHand { filter } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let cards = cx
        .previous_effect_result
        .card_entries()
        .iter()
        .filter_map(|entry| {
            committed_choose_card_candidate(
                cx.engine,
                entry,
                cx.controller,
                RelativePlayerSet::All,
                &filter,
            )
        })
        .map(|card| card.object_id)
        .collect::<Vec<_>>();
    if cards.is_empty() {
        cx.events.push(ev_log(format!(
            "No milled card goes to a hand ({}).",
            cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    }
    super::battlefield_returns::begin_battlefield_cohort_move(
        cx,
        cards,
        OwnerZoneDestination::Hand,
        Vec::new(),
    )
}

fn committed_choose_card_candidate(
    engine: &GameEngine,
    entry: &crate::state::CardResultEntry,
    controller: PlayerId,
    players: RelativePlayerSet,
    filter: &ZoneCardFilter,
) -> Option<crate::state::CardChoiceCandidateRef> {
    if !super::super::history::relative_player_set_contains(
        &engine.state,
        players,
        controller,
        entry.affected_player,
    ) {
        return None;
    }
    // A destroyed permanent counts even when its move was replaced, but only a card that reached a
    // graveyard was "put into" one this way.
    if entry.action == CardResultAction::Destroy
        && !matches!(
            entry.provenance,
            CardResultProvenance::CommittedMovement {
                actual_output_zone: Zone::Graveyard,
                ..
            }
        )
    {
        return None;
    }
    let (source_zone, visibility) = match entry.provenance {
        CardResultProvenance::ActionFacts => return None,
        CardResultProvenance::CommittedMovement {
            actual_output_zone,
            output_visibility,
            ..
        } => (actual_output_zone, output_visibility),
    };
    if visibility != CardResultOutputVisibility::FaceUpPublic
        || !matches!(
            source_zone,
            Zone::Graveyard | Zone::Battlefield | Zone::Exile | Zone::Stack | Zone::Command
        )
        || !live_choose_card_candidate(
            engine,
            entry.object_id,
            entry.zone_change_generation,
            source_zone,
        )
        || !choose_card_filter_matches(engine, entry.object_id, source_zone, filter)
    {
        return None;
    }
    Some(crate::state::CardChoiceCandidateRef {
        object_id: entry.object_id,
        zone_change_generation: entry.zone_change_generation,
        source_zone,
    })
}

pub(super) fn choice_candidate_source_zone(zone: Zone) -> rv1::ChoiceCandidateSourceZone {
    match zone {
        Zone::Hand => rv1::ChoiceCandidateSourceZone::Hand,
        Zone::Graveyard => rv1::ChoiceCandidateSourceZone::Graveyard,
        Zone::Library => rv1::ChoiceCandidateSourceZone::Library,
        Zone::Battlefield => rv1::ChoiceCandidateSourceZone::Battlefield,
        Zone::Exile => rv1::ChoiceCandidateSourceZone::Exile,
        Zone::Stack => rv1::ChoiceCandidateSourceZone::Stack,
        Zone::Command => rv1::ChoiceCandidateSourceZone::Command,
    }
}

pub(in crate::engine) fn live_choose_card_candidate(
    engine: &GameEngine,
    oid: ObjectId,
    generation: u64,
    source_zone: Zone,
) -> bool {
    if !matches!(
        source_zone,
        Zone::Graveyard | Zone::Battlefield | Zone::Exile | Zone::Stack | Zone::Command
    ) || engine
        .state
        .zone_change_generation
        .get(&oid)
        .copied()
        .unwrap_or(0)
        != generation
    {
        return false;
    }
    let Some(object) = engine.state.objects.get(&oid) else {
        return false;
    };
    // Do not derive or project card identity until both the recorded and live visibility gates
    // have established that this exact incarnation is a public face-up card.
    if object.zone != source_zone || object.face_down || !engine.state.is_card_object(oid) {
        return false;
    }
    if source_zone == Zone::Stack {
        return engine.state.stack.iter().any(|item| {
            item.id == oid
                && item.ability_text.is_none()
                && !item.is_copy
                && item.card_id == object.card_id
                && item.face_index == object.face_up_index
                && item.prototyped == object.prototyped
                && item.cast_occurrence
                    == Some(crate::state::StackObjectRef {
                        object_id: oid,
                        zone_change_generation: Some(generation),
                    })
        });
    }
    true
}

pub(super) fn choose_card_filter_matches(
    engine: &GameEngine,
    oid: ObjectId,
    source_zone: Zone,
    filter: &ZoneCardFilter,
) -> bool {
    if let Some(branches) = &filter.any_of {
        return branches
            .iter()
            .any(|branch| choose_card_filter_matches(engine, oid, source_zone, branch));
    }
    match source_zone {
        Zone::Battlefield => {
            let Some(characteristics) = engine.characteristics(oid) else {
                return false;
            };
            zone_filter_matches_characteristics(engine, oid, filter, &characteristics, None)
        }
        Zone::Stack => {
            let Some(item) = engine
                .state
                .stack
                .iter()
                .find(|item| item.id == oid && item.ability_text.is_none() && !item.is_copy)
                .cloned()
            else {
                return false;
            };
            let Some(object) = engine.state.objects.get(&oid) else {
                return false;
            };
            if item.card_id != object.card_id
                || item.face_index != object.face_up_index
                || item.prototyped != object.prototyped
            {
                return false;
            }
            let Some(definition) = engine.registry.get(&item.card_id) else {
                return false;
            };
            let Some(printed_face) = definition.face(item.face_index) else {
                return false;
            };
            let prototype_face;
            let face = if item.prototyped {
                let Some(face) = printed_face.prototyped_face() else {
                    return false;
                };
                prototype_face = face;
                &prototype_face
            } else {
                printed_face
            };
            let characteristics = super::super::characteristics::spell_cast_characteristics(
                &engine.state,
                engine.registry,
                item.id,
                item.controller,
                face,
            );
            zone_filter_matches_characteristics(
                engine,
                oid,
                filter,
                &characteristics,
                Some((&item, definition, face)),
            )
        }
        Zone::Graveyard | Zone::Exile | Zone::Command => {
            super::super::card_predicates::zone_card_matches_filter(
                &engine.state,
                engine.registry,
                oid,
                Some(filter),
            )
        }
        Zone::Hand | Zone::Library => false,
    }
}

fn zone_filter_matches_characteristics(
    engine: &GameEngine,
    oid: ObjectId,
    filter: &ZoneCardFilter,
    characteristics: &super::super::characteristics::Characteristics,
    stack: Option<(
        &crate::state::StackItem,
        &tricerules_card_model::CardDefinition,
        &tricerules_card_model::CardFace,
    )>,
) -> bool {
    let Some(object) = engine.state.objects.get(&oid) else {
        return false;
    };
    let Some(definition) = engine.registry.get(&object.card_id) else {
        return false;
    };
    let type_matches = |card_type| characteristics.matches_card_type(card_type);
    let name_matches = filter.exact_name.as_deref().is_none_or(|name| {
        if stack.is_some() {
            engine
                .characteristics(oid)
                .is_some_and(|current| current.has_name(name))
        } else {
            characteristics.has_name(name)
        }
    });
    let colors = if let Some((item, _, _)) = stack {
        super::super::characteristics::stack_spell_colors(&engine.state, engine.registry, item)
    } else {
        Some(characteristics.colors.clone())
    };
    let live_fields_match = name_matches
        && filter.card_type.is_none_or(type_matches)
        && !filter.excluded_card_types.iter().copied().any(type_matches)
        && (!filter.has_color_leaf()
            || colors
                .as_deref()
                .is_some_and(|colors| filter.color_leaves_match(colors)))
        && filter.min_mana_value.is_none_or(|minimum| {
            stack.is_some_and(|(item, _, face)| {
                face.mana_cost.mana_value_on_stack(item.chosen_x) >= minimum
            }) || (stack.is_none() && characteristics.mana_value >= minimum)
        })
        && filter.max_mana_value.is_none_or(|maximum| {
            stack.is_some_and(|(item, _, face)| {
                face.mana_cost.mana_value_on_stack(item.chosen_x) <= maximum
            }) || (stack.is_none() && characteristics.mana_value <= maximum)
        })
        && filter
            .required_subtypes
            .iter()
            .all(|subtype| characteristics.has_type(subtype))
        && !filter
            .excluded_subtypes
            .iter()
            .any(|subtype| characteristics.has_type(subtype))
        && filter.required_supertypes.iter().all(|supertype| {
            characteristics
                .supertypes
                .iter()
                .any(|value| value == supertype)
        });
    if !live_fields_match {
        return false;
    }
    let printed_filter = ZoneCardFilter {
        has_adventure: filter.has_adventure,
        has_warp: filter.has_warp,
        printed_power: filter.printed_power,
        ..Default::default()
    };
    if printed_filter == ZoneCardFilter::default() {
        return true;
    }
    if let Some((item, definition, _)) = stack {
        definition.matches_zone_card_filter_for_face(item.face_index, &printed_filter)
    } else {
        definition.matches_zone_card_filter(&printed_filter)
    }
}

pub(super) fn choose_linked_exiled_card(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ChooseLinkedExiledCard {
        producer_ability_id,
        linked_exile_id,
        filter,
        destination,
        optional,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    choose_linked_exiled_card_action(
        cx,
        producer_ability_id,
        linked_exile_id,
        Some(filter),
        PendingLinkedExileAction::Move {
            destination,
            optional,
        },
    )
}

pub(super) fn play_linked_exiled_card(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PlayLinkedExiledCard {
        producer_ability_id,
        linked_exile_id,
        filter,
        play_kind,
        return_source_to_owner_hand_if_cast,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if return_source_to_owner_hand_if_cast
        && play_kind != tricerules_card_model::primitives::LinkedExiledCardPlayKind::Cast
    {
        return Err(EngineError::Illegal(
            "source return after casting requires a cast-only linked permission",
        ));
    }
    choose_linked_exiled_card_action(
        cx,
        producer_ability_id,
        linked_exile_id,
        filter,
        PendingLinkedExileAction::Play {
            kind: play_kind,
            return_source_to_owner_hand_if_cast,
        },
    )
}

fn choose_linked_exiled_card_action(
    cx: &mut EffectCx<'_>,
    producer_ability_id: tricerules_card_model::AbilityId,
    linked_exile_id: tricerules_card_model::AbilityLinkId,
    filter: Option<ZoneCardFilter>,
    action: PendingLinkedExileAction,
) -> Result<EffectOutcome, EngineError> {
    let key = linked_exile_key(cx.engine, cx.top, linked_exile_id, producer_ability_id)?;
    // An authored Program parks its exact frame and output slot. Only its mandatory owner-GY
    // profile is constrained to face-up linked objects; legacy Hideaway permissions remain local.
    let mut stack = cx.parked_stack();
    if stack.program().is_none() {
        stack.set_flat_tail(Some(cx.effect_index + 1), stack.previous_result().clone());
    }
    let controller_is_live = cx
        .engine
        .state
        .player_idx(cx.controller)
        .is_some_and(|index| !cx.engine.state.players[index].has_lost);
    if stack.program().is_some()
        && !controller_is_live
        && matches!(
            &action,
            PendingLinkedExileAction::Play {
                kind: tricerules_card_model::primitives::LinkedExiledCardPlayKind::Play,
                ..
            }
        )
    {
        // A departed Program controller cannot choose a linked card or transfer the permission
        // to a surviving player. Completing this resultless leaf lets the saved Program tail run.
        return Ok(EffectOutcome::Continue);
    }
    let public_program_profile = cx
        .engine
        .is_mandatory_program_linked_owner_graveyard_choice(&stack, &key, action);
    let controller = cx.controller;
    let mut seen = HashSet::new();
    let candidates: Vec<_> = cx
        .engine
        .state
        .linked_exile_records
        .get(&key)
        .into_iter()
        .flatten()
        .filter(|linked| seen.insert((linked.object_id, linked.zone_change_generation)))
        .filter(|linked| {
            cx.engine
                .state
                .objects
                .get(&linked.object_id)
                .is_some_and(|object| {
                    object.zone == Zone::Exile && (!public_program_profile || !object.face_down)
                })
                && cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&linked.object_id)
                    .copied()
                    .unwrap_or(0)
                    == linked.zone_change_generation
                && super::super::card_predicates::linked_exile_card_matches_filter(
                    &cx.engine.state,
                    cx.engine.registry,
                    &key,
                    controller,
                    linked.object_id,
                    linked.zone_change_generation,
                    filter.as_ref(),
                )
        })
        .map(|linked| (linked.object_id, linked.zone_change_generation))
        .collect();
    if candidates.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let candidate_ids: Vec<_> = candidates.iter().map(|(object_id, _)| *object_id).collect();
    let (candidate_card_ids, candidate_names) = candidate_identities(cx.engine, &candidate_ids);
    let (min, prompt) = match action {
        PendingLinkedExileAction::Move { optional, .. } => (
            u32::from(!optional),
            if optional {
                format!("P{controller}: you may choose a linked card in exile.")
            } else {
                format!("P{controller}: choose a linked card in exile.")
            },
        ),
        PendingLinkedExileAction::Play {
            kind: tricerules_card_model::primitives::LinkedExiledCardPlayKind::Cast,
            ..
        } => (
            0,
            format!("P{controller}: you may cast one linked card in exile without paying its mana cost."),
        ),
        PendingLinkedExileAction::Play {
            kind: tricerules_card_model::primitives::LinkedExiledCardPlayKind::Play,
            ..
        } => (
            0,
            format!("P{controller}: you may play one linked card in exile without paying its mana cost."),
        ),
    };
    if let PendingLinkedExileAction::Play {
        kind,
        return_source_to_owner_hand_if_cast,
    } = action
    {
        if cx.engine.state.pending_linked_exile_play.is_some() {
            return Err(EngineError::Illegal(
                "another linked exile play occurrence is already resolving",
            ));
        }
        cx.engine.state.pending_linked_exile_play =
            Some(Box::new(crate::state::PendingLinkedExilePlay {
                stack: stack.clone(),
                key: key.clone(),
                remaining: candidates
                    .iter()
                    .map(|(object_id, zone_change_generation)| TriggerObjectRef {
                        object_id: *object_id,
                        zone_change_generation: *zone_change_generation,
                        controller_at_event: controller,
                    })
                    .collect(),
                in_flight: None,
                filter: filter.clone(),
                kind,
                return_source_to_owner_hand_if_cast,
                any_cast_committed: false,
                spell_label: cx.spell_label.to_string(),
            }));
    }
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: custom::ChoiceKind::LinkedExileCards as i32,
                candidate_object_ids: candidate_ids.clone(),
                candidate_card_ids,
                min,
                max: 1,
                ordered: false,
                candidate_names,
                candidate_server_card_ids: Vec::new(),
                unique_names: false,
                candidate_selectable: Vec::new(),
                public_reveal: None,
                candidate_source_zones: vec![
                    rv1::ChoiceCandidateSourceZone::Exile as i32;
                    candidate_ids.len()
                ],
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(prompt.clone()));
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates: candidate_ids,
            min,
            max: 1,
            ordered: false,
            prompt,
            choice_kind: custom::ChoiceKind::LinkedExileCards,
            unique_names: false,
        },
        ResolutionContinuation::LinkedExileChoice {
            stack,
            key,
            action,
            candidate_generations: candidates,
            stage: crate::state::PendingLinkedExileChoiceStage::default(),
            spell_label: cx.spell_label.to_string(),
        },
    ));
    Ok(EffectOutcome::Suspended)
}

impl GameEngine {
    fn reconcile_pending_program_linked_exile_choice(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(mut pending) = self.state.pending_resolution.take() else {
            return Ok(false);
        };
        let (stack, key, offered, stage, spell_label) = match &pending.continuation {
            ResolutionContinuation::LinkedExileChoice {
                stack,
                key,
                action,
                candidate_generations,
                stage,
                spell_label,
            } if self.is_mandatory_program_linked_owner_graveyard_choice(stack, key, *action) => (
                stack.clone(),
                key.clone(),
                candidate_generations.clone(),
                stage.clone(),
                spell_label.clone(),
            ),
            _ => {
                self.state.pending_resolution = Some(pending);
                return Ok(false);
            }
        };
        let chooser = stack.item.controller;
        let filter = match self
            .current_program_perform(stack.program().expect("profile requires a Program"))?
        {
            SpellEffectKind::ChooseLinkedExiledCard { filter, .. } => Some(filter),
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::ProgramInvariant(
                    "linked Exile choice no longer matches its Program instruction",
                ));
            }
        };
        let linked_records = self
            .state
            .linked_exile_records
            .get(&key)
            .cloned()
            .unwrap_or_default();
        let mut seen = HashSet::new();
        let current: Vec<_> = offered
            .iter()
            .copied()
            .filter(|candidate| seen.insert(*candidate))
            .filter(|(object_id, generation)| {
                linked_records.iter().any(|record| {
                    record.object_id == *object_id && record.zone_change_generation == *generation
                }) && self
                    .state
                    .objects
                    .get(object_id)
                    .is_some_and(|object| object.zone == Zone::Exile && !object.face_down)
                    && self.state.zone_change_generation.get(object_id).copied()
                        == Some(*generation)
                    && super::super::card_predicates::linked_exile_card_matches_filter(
                        &self.state,
                        self.registry,
                        &key,
                        chooser,
                        *object_id,
                        *generation,
                        filter.as_ref(),
                    )
            })
            .collect();
        if current.is_empty() {
            events.push(ev_log(format!(
                "No offered linked Exile card remains for {spell_label}; the mandatory instruction continues with an empty cohort."
            )));
            events.extend(
                {
                    let mut resumed_stack = stack;
                    resumed_stack
                        .record_operation_completion(crate::state::OperationResults::default());
                    self.resume_parked_stack(resumed_stack, Vec::new())
                }?
                .events,
            );
            return Ok(true);
        }

        let candidates_changed = current != offered;
        let prompt_was_reset = pending.resolution_prompt_id.get() == 0;
        if candidates_changed {
            pending.presentation.candidates = current.iter().map(|(id, _)| *id).collect();
        }
        let current_actor_live = self
            .state
            .player_idx(pending.deciding_player)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let current_selector_live = current_actor_live;
        let mut refresh_event = candidates_changed || prompt_was_reset;

        let selecting_delegate_slots = match &stage {
            PendingLinkedExileChoiceStage::Selecting {
                delegate_candidates,
            } => delegate_candidates.clone(),
            PendingLinkedExileChoiceStage::ChoosingDelegate { candidates } => candidates.clone(),
        };
        let chooser_live = self
            .state
            .player_idx(chooser)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let needs_delegate = !current_actor_live;
        let stage_is_delegate = matches!(
            stage,
            PendingLinkedExileChoiceStage::ChoosingDelegate { .. }
        );

        if needs_delegate || stage_is_delegate {
            let eligible =
                super::resolution_choice_delegate_candidates(&self.state, chooser, chooser);
            if eligible.is_empty() {
                events.push(ev_log(format!(
                    "No live player can make P{chooser}'s linked Exile choice; the mandatory instruction continues with an empty cohort."
                )));
                events.extend(
                    {
                        let mut resumed_stack = stack;
                        resumed_stack
                            .record_operation_completion(crate::state::OperationResults::default());
                        self.resume_parked_stack(resumed_stack, Vec::new())
                    }?
                    .events,
                );
                return Ok(true);
            }
            let selector = if chooser_live {
                Some(chooser)
            } else {
                self.state
                    .player_idx(chooser)
                    .and_then(|index| self.state.next_in_game_player_idx(index))
                    .map(|index| self.state.players[index].id)
                    .or_else(|| {
                        self.state
                            .players
                            .iter()
                            .find(|player| !player.has_lost)
                            .map(|player| player.id)
                    })
            };
            let mut slots = selecting_delegate_slots;
            for slot in &mut slots {
                if slot.is_some_and(|candidate| !eligible.contains(&candidate)) {
                    *slot = None;
                }
            }
            for candidate in eligible.iter().copied() {
                if !slots.contains(&Some(candidate)) {
                    slots.push(Some(candidate));
                }
            }
            let selector = selector.ok_or(EngineError::Illegal(
                "no live player can select a linked Exile delegate",
            ))?;
            if eligible.len() == 1 {
                let delegate = eligible[0];
                if !matches!(stage, PendingLinkedExileChoiceStage::Selecting { .. })
                    || pending.deciding_player != delegate
                {
                    refresh_event = true;
                }
                pending.deciding_player = delegate;
                pending.presentation.choice_kind = rv1::ChoiceKind::LinkedExileCards;
                pending.presentation.min = 1;
                pending.presentation.max = 1;
                pending.presentation.prompt =
                    format!("P{delegate}: choose a linked card in exile.");
                if let ResolutionContinuation::LinkedExileChoice { stage, .. } =
                    &mut pending.continuation
                {
                    *stage = PendingLinkedExileChoiceStage::Selecting {
                        delegate_candidates: slots,
                    };
                }
            } else {
                let unchanged_delegate_prompt = stage_is_delegate
                    && current_selector_live
                    && pending.deciding_player == selector
                    && matches!(
                        &stage,
                        PendingLinkedExileChoiceStage::ChoosingDelegate { candidates }
                            if *candidates == slots
                    );
                if !unchanged_delegate_prompt {
                    refresh_event = true;
                }
                pending.deciding_player = selector;
                pending.presentation.choice_kind = rv1::ChoiceKind::ResolutionBranch;
                pending.presentation.min = 1;
                pending.presentation.max = 1;
                pending.presentation.prompt = format!(
                    "P{selector}: choose a player to make P{chooser}'s linked Exile choice."
                );
                if let ResolutionContinuation::LinkedExileChoice { stage, .. } =
                    &mut pending.continuation
                {
                    *stage = PendingLinkedExileChoiceStage::ChoosingDelegate { candidates: slots };
                }
            }
        } else {
            if candidates_changed {
                pending.presentation.choice_kind = rv1::ChoiceKind::LinkedExileCards;
                pending.presentation.min = 1;
                pending.presentation.max = 1;
                if let ResolutionContinuation::LinkedExileChoice {
                    stage: PendingLinkedExileChoiceStage::Selecting { .. },
                    ..
                } = &pending.continuation
                {
                    pending.presentation.prompt = format!(
                        "P{}: choose a linked card in exile.",
                        pending.deciding_player
                    );
                }
            }
        }

        if let ResolutionContinuation::LinkedExileChoice {
            candidate_generations,
            ..
        } = &mut pending.continuation
        {
            *candidate_generations = current;
        }
        if refresh_event {
            pending.resolution_prompt_id = crate::state::ResolutionPromptId::UNASSIGNED;
            pending.resolution_prompt_semantics = None;
        }
        self.state.pending_resolution = Some(pending);
        if refresh_event {
            events.push(super::linked_exile_choice_event(self).ok_or(
                EngineError::ProgramInvariant(
                    "refreshed linked Exile offer no longer matches its Program",
                ),
            )?);
        }
        Ok(true)
    }

    /// Rebuild the live linked-play prompt after a player leaves. A chooser who has left cannot
    /// make further choices, so its already-started instruction continues through the saved tail.
    pub(in crate::engine) fn reconcile_pending_linked_exile_after_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        if self.reconcile_pending_program_linked_exile_choice(events)? {
            return Ok(());
        }
        let Some(cohort) = self.state.pending_linked_exile_play.as_ref() else {
            return Ok(());
        };
        let root_id = cohort.stack.item.id;
        let root_generation = cohort.stack.item.source_zone_change;
        let key = cohort.key.clone();
        let chooser = cohort.stack.item.controller;
        let chooser_is_live = self
            .state
            .player_idx(chooser)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let pending = self.state.pending_resolution.as_ref();
        let pending_matches_root = pending
            .and_then(|pending| pending.continuation.stack())
            .is_some_and(|stack| {
                stack.item.id == root_id && stack.item.source_zone_change == root_generation
            });
        let linked_choice_matches = pending.is_some_and(|pending| {
            matches!(
                &pending.continuation,
                ResolutionContinuation::LinkedExileChoice { stack, key: pending_key, action: PendingLinkedExileAction::Play { .. }, .. }
                    if stack.item.id == root_id
                        && stack.item.source_zone_change == root_generation
                        && *pending_key == key
            )
        });
        let invalid_special_cast_matches = pending.is_some_and(|pending| {
            let ResolutionContinuation::SpecialCast { stack, exiled, .. } = &pending.continuation
            else {
                return false;
            };
            if stack.item.id != root_id || stack.item.source_zone_change != root_generation {
                return false;
            }
            let live_reservation = self.state.pending_spell_cast.as_ref().is_some_and(|cast| {
                cast.resolution_time_offer
                    && cast.caster == chooser
                    && cast.reserved_object_id == exiled.object_id
            });
            let linked_exile_is_current =
                self.state
                    .linked_exile_records
                    .get(&key)
                    .is_some_and(|records| {
                        records.iter().any(|record| {
                            record.object_id == exiled.object_id
                                && record.zone_change_generation == exiled.zone_change_generation
                        })
                    })
                    && self
                        .state
                        .objects
                        .get(&exiled.object_id)
                        .is_some_and(|object| object.zone == Zone::Exile)
                    && self
                        .state
                        .zone_change_generation
                        .get(&exiled.object_id)
                        .copied()
                        .unwrap_or(0)
                        == exiled.zone_change_generation;
            !live_reservation && !linked_exile_is_current
        });
        let invalid_linked_land_entry_matches = self
            .state
            .pending_replacement_event
            .as_ref()
            .and_then(|event| match event {
                super::replacement::PendingReplacementEvent::BattlefieldEntry(entry)
                    if matches!(
                        entry.completion,
                        BattlefieldEntryCompletion::LandPlay { player, .. }
                            if player == chooser
                    ) =>
                {
                    Some((entry.event.object_id, entry.event.destination_controller))
                }
                _ => None,
            })
            .zip(cohort.in_flight)
            .is_some_and(|((entry_object, destination_controller), current)| {
                entry_object == current.object_id
                    && (destination_controller != chooser
                        || self
                            .state
                            .objects
                            .get(&current.object_id)
                            .is_none_or(|object| object.zone != Zone::Exile)
                        || self
                            .state
                            .zone_change_generation
                            .get(&current.object_id)
                            .copied()
                            != Some(current.zone_change_generation))
            });

        if chooser_is_live
            && !linked_choice_matches
            && !invalid_special_cast_matches
            && !invalid_linked_land_entry_matches
        {
            return Ok(());
        }
        if !chooser_is_live
            && pending_matches_root
            && self
                .state
                .pending_resolution
                .as_ref()
                .is_some_and(|pending| pending.deciding_player != chooser)
        {
            // A live observer/replacement choice is part of the already-started instruction.
            // Its completion will come back through the normal root continuation.
            return Ok(());
        }

        if linked_choice_matches
            || invalid_special_cast_matches
            || invalid_linked_land_entry_matches
            || (!chooser_is_live
                && (pending_matches_root || self.state.pending_resolution.is_none()))
        {
            self.state.pending_resolution = None;
            if invalid_linked_land_entry_matches {
                // Retire this exact stale land-entry transaction before advancing its cohort;
                // otherwise a later, unrelated concession could mistake its saved stack for
                // the active resolution.
                self.state.pending_replacement_event = None;
            }
            let cohort = *self
                .state
                .pending_linked_exile_play
                .take()
                .expect("linked play cohort checked above");
            let batch = self.advance_pending_linked_exile_play(cohort, Vec::new())?;
            events.extend(batch.events);
        }
        Ok(())
    }

    /// Continue a linked play occurrence after a card's play/cast transaction, an explicit
    /// decline, or departure cleanup. The occurrence finishes through its saved stack cursor,
    /// so an authored Program resumes its remaining instructions and a flat list its tail.
    pub(in crate::engine) fn advance_pending_linked_exile_play(
        &mut self,
        cohort: crate::state::PendingLinkedExilePlay,
        events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        self.advance_pending_linked_exile_play_through_stack(cohort, events)
    }

    /// Finish a normal linked-play root continuation through its complete parked-stack cursor.
    pub(in crate::engine) fn advance_pending_linked_exile_play_through_stack(
        &mut self,
        mut cohort: crate::state::PendingLinkedExilePlay,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        cohort.in_flight = None;
        let chooser = cohort.stack.item.controller;
        let chooser_is_live = self
            .state
            .player_idx(chooser)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let linked_records = self
            .state
            .linked_exile_records
            .get(&cohort.key)
            .cloned()
            .unwrap_or_default();
        let mut seen = HashSet::new();
        cohort.remaining.retain(|candidate| {
            if !seen.insert((candidate.object_id, candidate.zone_change_generation)) {
                return false;
            }
            let linked = linked_records.iter().any(|record| {
                record.object_id == candidate.object_id
                    && record.zone_change_generation == candidate.zone_change_generation
            });
            linked
                && self
                    .state
                    .objects
                    .get(&candidate.object_id)
                    .is_some_and(|object| object.zone == Zone::Exile)
                && self
                    .state
                    .zone_change_generation
                    .get(&candidate.object_id)
                    .copied()
                    == Some(candidate.zone_change_generation)
                && super::super::card_predicates::linked_exile_card_matches_filter(
                    &self.state,
                    self.registry,
                    &cohort.key,
                    chooser,
                    candidate.object_id,
                    candidate.zone_change_generation,
                    cohort.filter.as_ref(),
                )
        });

        if chooser_is_live && !cohort.remaining.is_empty() {
            let candidate_ids: Vec<_> = cohort
                .remaining
                .iter()
                .map(|candidate| candidate.object_id)
                .collect();
            let candidate_generations: Vec<_> = cohort
                .remaining
                .iter()
                .map(|candidate| (candidate.object_id, candidate.zone_change_generation))
                .collect();
            let (candidate_card_ids, candidate_names) = candidate_identities(self, &candidate_ids);
            let verb = match cohort.kind {
                tricerules_card_model::primitives::LinkedExiledCardPlayKind::Cast => "cast",
                tricerules_card_model::primitives::LinkedExiledCardPlayKind::Play => "play",
            };
            let prompt = format!(
                "P{chooser}: you may choose another linked card to {verb} without paying its mana cost, or finish."
            );
            events.push(rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                    rv1::ResolutionChoiceRequired {
                        resolution_prompt_id: 0,
                        accepted_permanent_selections: Vec::new(),
                        candidate_token_identities: Vec::new(),
                        candidate_player_ids: Vec::new(),
                        deciding_player_id: chooser,
                        source_object_id: cohort.stack.item.id,
                        prompt_text: prompt.clone(),
                        choice_kind: custom::ChoiceKind::LinkedExileCards as i32,
                        candidate_object_ids: candidate_ids.clone(),
                        candidate_card_ids,
                        min: 0,
                        max: 1,
                        ordered: false,
                        candidate_names,
                        candidate_server_card_ids: Vec::new(),
                        unique_names: false,
                        candidate_selectable: Vec::new(),
                        public_reveal: None,
                        candidate_source_zones: vec![
                            rv1::ChoiceCandidateSourceZone::Exile as i32;
                            candidate_ids.len()
                        ],
                        ..Default::default()
                    },
                )),
            });
            events.push(ev_log(prompt.clone()));
            self.state.pending_resolution = Some(PendingResolution::new_choice(
                chooser,
                PendingResolutionPresentation {
                    source_object_id: cohort.stack.item.id,
                    candidates: candidate_ids,
                    min: 0,
                    max: 1,
                    ordered: false,
                    prompt,
                    choice_kind: custom::ChoiceKind::LinkedExileCards,
                    unique_names: false,
                },
                ResolutionContinuation::LinkedExileChoice {
                    stack: cohort.stack.clone(),
                    key: cohort.key.clone(),
                    action: PendingLinkedExileAction::Play {
                        kind: cohort.kind,
                        return_source_to_owner_hand_if_cast: cohort
                            .return_source_to_owner_hand_if_cast,
                    },
                    candidate_generations,
                    stage: crate::state::PendingLinkedExileChoiceStage::default(),
                    spell_label: cohort.spell_label.clone(),
                },
            ));
            self.state.pending_linked_exile_play = Some(Box::new(cohort));
            return Ok(finish_with_events(self, events));
        }

        self.state.pending_linked_exile_play = None;
        if cohort.any_cast_committed && cohort.return_source_to_owner_hand_if_cast {
            self.return_linked_cast_source_to_owner_hand(&cohort.stack.item, &mut events)?;
        }
        self.resume_parked_stack(cohort.stack, events)
    }
}

pub(super) fn exile_graveyards(
    cx: &mut EffectCx<'_>,
    players: RelativePlayerSet,
    filter: Option<&ZoneCardFilter>,
    linked_exile_id: Option<tricerules_card_model::AbilityLinkId>,
    capture_exile_cohort: Option<tricerules_card_model::ExiledCohortId>,
) -> Result<EffectOutcome, EngineError> {
    if capture_exile_cohort
        .as_ref()
        .is_some_and(|id| cx.top.exiled_cohorts.contains_key(id))
    {
        return Err(EngineError::Illegal(
            "retained exile cohort already captured",
        ));
    }
    let engine = &*cx.engine;
    let target_players: Vec<_> = match players {
        RelativePlayerSet::TargetedPlayer { group_index, .. } => {
            let Some(player) = super::target_player_from_group(cx.target_receipts, group_index)
            else {
                return Ok(EffectOutcome::Continue);
            };
            let Some(index) = engine.state.player_idx(player) else {
                return Ok(EffectOutcome::Continue);
            };
            if engine.state.players[index].has_lost {
                return Ok(EffectOutcome::Continue);
            }
            vec![player]
        }
        _ => engine
            .state
            .players
            .iter()
            .filter(|player| {
                super::super::history::relative_player_set_contains(
                    &engine.state,
                    players,
                    cx.controller,
                    player.id,
                )
            })
            .map(|player| player.id)
            .collect(),
    };
    let cohort = engine
        .state
        .players
        .iter()
        .filter(|player| target_players.contains(&player.id))
        .flat_map(|player| player.graveyard.iter().copied())
        .filter(|oid| engine.state.is_card_object(*oid))
        .filter(|oid| {
            engine
                .state
                .objects
                .get(oid)
                .is_some_and(|object| object.zone == Zone::Graveyard)
        })
        .filter(|oid| zone_card_matches_filter(&engine.state, engine.registry, *oid, filter))
        .collect();
    let linked_key = linked_exile_id
        .map(|ability_link_id| {
            let producer_ability_id = cx
                .top
                .triggered_ability
                .as_ref()
                .map(|ability| ability.ability_id.clone())
                .or_else(|| {
                    cx.top
                        .activated_ability
                        .as_ref()
                        .map(|ability| ability.ability_id.clone())
                })
                .ok_or(EngineError::Illegal(
                    "linked graveyard exile requires an activated or triggered producer",
                ))?;
            linked_exile_key(cx.engine, cx.top, ability_link_id, producer_ability_id)
        })
        .transpose()?;
    exile_graveyard_cohort(cx, cohort, linked_key)?;
    Ok(if let Some(id) = capture_exile_cohort {
        EffectOutcome::RetainedExile(
            id,
            cx.effect_result
                .card_entries()
                .iter()
                .map(|card| TriggerObjectRef {
                    object_id: card.object_id,
                    zone_change_generation: card.zone_change_generation,
                    controller_at_event: card.affected_player,
                })
                .collect(),
        )
    } else {
        EffectOutcome::Continue
    })
}

/// Tersa Lightshatter: the engine picks, so nobody chooses or targets the card.
pub(super) fn exile_random_graveyard_card(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let state = &cx.engine.state;
    let Some(index) = state.player_idx(cx.controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let cards = state.players[index]
        .graveyard
        .iter()
        .copied()
        .filter(|&object_id| state.is_card_object(object_id))
        .collect::<Vec<_>>();
    let chosen = choose_random_object_for_current_command(state, cx.controller, &cards);
    exile_graveyard_cohort(cx, chosen.into_iter().collect(), None)
}

pub(super) fn return_exiled_cohort_to_owners_battlefield(
    cx: &mut EffectCx<'_>,
    id: &tricerules_card_model::ExiledCohortId,
) -> Result<EffectOutcome, EngineError> {
    let cohort = cx.top.exiled_cohorts.get(id).ok_or(EngineError::Illegal(
        "retained exile cohort was not captured",
    ))?;
    return_exiled_incarnations(cx, cohort, ParkedStackResolution::dedicated(cx.top.clone()))
}

/// Return the cards the bound `ExilePermanents` instruction exiled, continuing the Program from
/// `cx.parked_stack()` when the opponent or an entry needs a choice.
pub(super) fn return_exiled_cohort(
    cx: &mut EffectCx<'_>,
    controller: CohortReturnController,
) -> Result<EffectOutcome, EngineError> {
    let cohort = cx.previous_effect_result.object_refs();
    let stack = cx.parked_stack();
    match controller {
        CohortReturnController::Owner => return_exiled_incarnations(cx, cohort, stack),
        CohortReturnController::OpponentOfYourChoice => {
            let action = ChosenPlayerAction::ReturnCohort(cohort.to_vec());
            let progress = cx.engine.act_on_another_player(stack, action, cx.events)?;
            Ok(match progress {
                Some(_) => EffectOutcome::Continue,
                None => EffectOutcome::Suspended,
            })
        }
    }
}

/// The members of `cohort` that are still that incarnation in exile. An exiled token isn't a card
/// and never returns (CR 111.8).
pub(super) fn returnable_cohort(
    engine: &GameEngine,
    cohort: &[TriggerObjectRef],
) -> Vec<TriggerObjectRef> {
    let state = &engine.state;
    cohort
        .iter()
        .filter(|reference| {
            state.is_card_object(reference.object_id)
                && state
                    .objects
                    .get(&reference.object_id)
                    .is_some_and(|object| object.zone == Zone::Exile)
                && state
                    .zone_change_generation
                    .get(&reference.object_id)
                    .copied()
                    .unwrap_or(0)
                    == reference.zone_change_generation
        })
        .copied()
        .collect()
}

/// Return every returnable card of `cohort` under its owner's control, all at once.
fn return_exiled_incarnations(
    cx: &mut EffectCx<'_>,
    cohort: &[TriggerObjectRef],
    stack: ParkedStackResolution,
) -> Result<EffectOutcome, EngineError> {
    let entries = returnable_cohort(cx.engine, cohort)
        .iter()
        .map(|reference| {
            let owner = cx.engine.state.objects[&reference.object_id].owner;
            plain_return_entry(cx.engine, reference.object_id, owner)
        })
        .collect();
    Ok(
        if cx
            .engine
            .begin_zone_entry_batch(stack, entries, Zone::Exile, cx.spell_label, None, cx.events)?
            .is_none()
        {
            EffectOutcome::Suspended
        } else {
            EffectOutcome::Continue
        },
    )
}

pub(super) fn return_all_graveyard_permanents(
    cx: &mut EffectCx<'_>,
    players: RelativePlayerSet,
    filter: &ZoneCardFilter,
) -> Result<EffectOutcome, EngineError> {
    return_matching_graveyard_permanents(cx, players, filter, None)
}

pub(super) fn return_different_named_permanents_from_graveyard(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let controller = cx.controller;
    let Some(index) = cx.engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let permanent_filter = ZoneCardFilter {
        any_of: Some(vec![
            ZoneCardFilter {
                card_type: Some(CardTypeFilter::Land),
                ..Default::default()
            },
            ZoneCardFilter {
                card_type: Some(CardTypeFilter::NonlandPermanent),
                ..Default::default()
            },
        ]),
        ..Default::default()
    };
    let candidates: Vec<ObjectId> =
        cx.engine.state.players[index]
            .graveyard
            .iter()
            .copied()
            .filter(|oid| {
                cx.engine.state.objects.get(oid).is_some_and(|object| {
                    object.zone == Zone::Graveyard && object.owner == controller
                })
            })
            .filter(|oid| {
                zone_card_matches_filter(
                    &cx.engine.state,
                    cx.engine.registry,
                    *oid,
                    Some(&permanent_filter),
                )
            })
            .collect();
    if candidates.is_empty() {
        cx.events.push(ev_log(format!(
            "P{controller} has no permanent cards in their graveyard ({}).",
            cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    }

    let max = u32::try_from(candidates.len())
        .map_err(|_| EngineError::Illegal("too many graveyard candidates"))?;
    let prompt = format!(
        "P{controller}: choose any number of permanent cards with different names from your graveyard."
    );
    let (candidate_card_ids, candidate_names) = candidate_identities(cx.engine, &candidates);
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: custom::ChoiceKind::GraveyardCards as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                min: 0,
                max,
                ordered: false,
                candidate_names,
                candidate_server_card_ids: Vec::new(),
                unique_names: true,
                candidate_selectable: Vec::new(),
                public_reveal: None,
                candidate_source_zones: vec![
                    rv1::ChoiceCandidateSourceZone::Graveyard as i32;
                    candidates.len()
                ],
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(prompt.clone()));
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates: candidates.clone(),
            min: 0,
            max,
            ordered: false,
            prompt,
            choice_kind: custom::ChoiceKind::GraveyardCards,
            unique_names: true,
        },
        ResolutionContinuation::DifferentNamedGraveyardReturn {
            stack: ParkedStackResolution::dedicated(cx.top.clone()),
            candidate_generations: candidates
                .iter()
                .map(|oid| {
                    (
                        *oid,
                        cx.engine
                            .state
                            .zone_change_generation
                            .get(oid)
                            .copied()
                            .unwrap_or(0),
                    )
                })
                .collect(),
            spell_label: cx.spell_label.to_string(),
        },
    ));
    Ok(EffectOutcome::Suspended)
}

pub(super) fn return_all_graveyard_permanents_with_mana_value_x(
    cx: &mut EffectCx<'_>,
    comparison: XManaValueComparison,
    filter: &ZoneCardFilter,
) -> Result<EffectOutcome, EngineError> {
    return_matching_graveyard_permanents(
        cx,
        RelativePlayerSet::Controller,
        filter,
        Some((comparison, cx.top.chosen_x)),
    )
}

fn return_matching_graveyard_permanents(
    cx: &mut EffectCx<'_>,
    players: RelativePlayerSet,
    filter: &ZoneCardFilter,
    announced_x: Option<(XManaValueComparison, u32)>,
) -> Result<EffectOutcome, EngineError> {
    let controller = cx.controller;
    let permanent_filter = ZoneCardFilter {
        any_of: Some(vec![
            ZoneCardFilter {
                card_type: Some(CardTypeFilter::Land),
                ..Default::default()
            },
            ZoneCardFilter {
                card_type: Some(CardTypeFilter::NonlandPermanent),
                ..Default::default()
            },
        ]),
        ..Default::default()
    };
    let entries = {
        let engine = &*cx.engine;
        engine
            .state
            .players
            .iter()
            .filter(|player| {
                super::super::history::relative_player_set_contains(
                    &engine.state,
                    players,
                    controller,
                    player.id,
                )
            })
            .flat_map(|player| {
                let graveyard_owner = player.id;
                player.graveyard.iter().copied().filter(move |oid| {
                    engine.state.objects.get(oid).is_some_and(|object| {
                        object.zone == Zone::Graveyard && object.owner == graveyard_owner
                    })
                })
            })
            .filter(|oid| {
                zone_card_matches_filter(
                    &engine.state,
                    engine.registry,
                    *oid,
                    Some(&permanent_filter),
                )
            })
            .filter(|oid| {
                zone_card_matches_filter(&engine.state, engine.registry, *oid, Some(filter))
            })
            .filter(|oid| {
                announced_x.is_none_or(|(comparison, x)| {
                    let Some(object) = engine.state.objects.get(oid) else {
                        return false;
                    };
                    engine
                        .registry
                        .get(&object.card_id)
                        .is_some_and(|definition| {
                            comparison.holds(definition.mana_value_outside_stack(), x)
                        })
                })
            })
            .map(|oid| plain_return_entry(engine, oid, controller))
            .collect()
    };
    Ok(
        if cx
            .engine
            .begin_zone_entry_batch(
                ParkedStackResolution::dedicated(cx.top.clone()),
                entries,
                Zone::Graveyard,
                cx.spell_label,
                None,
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

pub(in crate::engine) fn plain_return_entry(
    engine: &GameEngine,
    object_id: ObjectId,
    destination_controller: PlayerId,
) -> BattlefieldEntryEvent {
    BattlefieldEntryEvent::new(
        object_id,
        destination_controller,
        engine.player_life_snapshot(),
    )
}

pub(super) fn exchange_artifact_with_graveyard(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let (Some(departure), Some(incoming)) = (
        cx.first_current_battlefield_target(0),
        cx.first_current_graveyard_target(1),
    ) else {
        // Welder requires both legal targets even when normal partial-target resolution proceeds.
        return Ok(EffectOutcome::Continue);
    };
    let Some(player) = targeting::artifact_exchange_player(cx.engine, departure, incoming) else {
        return Ok(EffectOutcome::Continue);
    };
    let reference = |object_id| TriggerObjectRef {
        object_id,
        zone_change_generation: cx
            .engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
        controller_at_event: player,
    };
    let completion = crate::state::ZoneEntryCompletion::PairedArtifactExchange {
        departure: reference(departure),
        incoming: reference(incoming),
        player,
    };
    let entry = plain_return_entry(cx.engine, incoming, player);
    Ok(
        if cx
            .engine
            .begin_zone_entry_batch(
                ParkedStackResolution::dedicated(cx.top.clone()),
                vec![entry],
                Zone::Graveyard,
                cx.spell_label,
                Some(completion),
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

/// Selection is caller-owned: targeted moves have already revalidated their targets;
/// mass exile selects current graveyards. Both commit one generation-bound zone event.
fn exile_graveyard_cohort(
    cx: &mut EffectCx<'_>,
    cohort: Vec<ObjectId>,
    linked_exile_key: Option<LinkedExileKey>,
) -> Result<EffectOutcome, EngineError> {
    let engine = &mut *cx.engine;
    let cohort: Vec<_> = cohort
        .into_iter()
        .map(|oid| {
            (
                oid,
                engine
                    .state
                    .zone_change_generation
                    .get(&oid)
                    .copied()
                    .unwrap_or(0),
            )
        })
        .collect();
    let snapshot = engine.snapshot_zone_event();
    for (oid, generation) in cohort {
        if engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0)
            != generation
            || !engine
                .state
                .objects
                .get(&oid)
                .is_some_and(|object| object.zone == Zone::Graveyard)
        {
            continue;
        }
        let owner = engine.state.objects[&oid].owner;
        let name = object_display_name(&engine.state, engine.registry, oid);
        move_object_to_zone(&mut engine.state, engine.registry, oid, Zone::Exile, None)?;
        if let Some(key) = &linked_exile_key {
            let linked = LinkedExiledObject {
                object_id: oid,
                zone_change_generation: engine.state.zone_change_generation[&oid],
            };
            let records = engine
                .state
                .linked_exile_records
                .entry(key.clone())
                .or_default();
            if !records.contains(&linked) {
                records.push(linked);
            }
        }
        cx.effect_result.record_cards([payment::card_result_entry(
            &engine.state,
            engine.registry,
            CardResultAction::Exile,
            owner,
            oid,
        )])?;
        cx.events.push(ev_log(format!(
            "{} moves {name} from graveyard to exile.",
            cx.spell_label
        )));
        cx.events.push(permanent_moved_event(
            &engine.state,
            oid,
            owner,
            rv1::permanent_moved::Destination::Exile,
        ));
    }
    engine.fire_zone_triggers(snapshot, vec![], cx.events);
    Ok(EffectOutcome::Continue)
}

/// Give flashback, harmonize or embalm to each target card still in its graveyard (CR 608.2b).
pub(super) fn grant_graveyard_keyword(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GrantGraveyardKeyword { keyword, cost, .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    for oid in cx.current_graveyard_targets() {
        cx.engine
            .grant_graveyard_keyword(oid, keyword, cost.clone(), cx.events);
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn move_graveyard_cards(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::MoveGraveyardCards {
        filter: _,
        destination,
        linked_exile_id,
        entry_modifiers,
        modified_cards,
        one_to_battlefield,
        attached_to,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    use tricerules_card_model::primitives::GraveyardDestination;
    let targets = cx.current_graveyard_targets();
    if destination == GraveyardDestination::Exile {
        let linked_exile_key = linked_exile_id
            .map(|ability_link_id| {
                let producer_ability_id = cx
                    .top
                    .activated_ability
                    .as_ref()
                    .map(|ability| ability.ability_id.clone())
                    .or_else(|| {
                        cx.top
                            .triggered_ability
                            .as_ref()
                            .map(|ability| ability.ability_id.clone())
                    })
                    .ok_or(EngineError::Illegal(
                        "linked exile requires a triggered or activated producer",
                    ))?;
                linked_exile_key(cx.engine, cx.top, ability_link_id, producer_ability_id)
            })
            .transpose()?;
        return exile_graveyard_cohort(cx, targets, linked_exile_key);
    }
    if let GraveyardDestination::Battlefield { tapped } = destination {
        let entries = targets
            .into_iter()
            .map(|oid| BattlefieldEntryEvent {
                deciding_player: cx.engine.state.objects[&oid].owner,
                tapped,
                entry_modifiers: if zone_card_matches_filter(
                    &cx.engine.state,
                    cx.engine.registry,
                    oid,
                    modified_cards.as_ref(),
                ) {
                    entry_modifiers.clone()
                } else {
                    Vec::new()
                },
                attach_on_entry: attached_to.clone().map(Box::new),
                ..BattlefieldEntryEvent::new(oid, cx.controller, cx.engine.player_life_snapshot())
            })
            .collect();
        let stack = cx.parked_stack();
        let Some(completed) = cx.engine.begin_zone_entry_batch_with_resume(
            stack,
            entries,
            Zone::Graveyard,
            cx.spell_label,
            None,
            cx.events,
        )?
        else {
            return Ok(EffectOutcome::Suspended);
        };
        if let Some(result) = completed.program_operation_result {
            *cx.effect_result = result;
        }
        return Ok(EffectOutcome::Continue);
    }
    // Hand and library moves share the owner-zone transaction with battlefield and stack
    // returns: each owner may replace a commander's move (CR 903.9b), and an owner putting two or
    // more cards on one edge of their library arranges them privately (CR 401.4).
    let destination = match destination {
        GraveyardDestination::Hand => OwnerZoneDestination::Hand,
        GraveyardDestination::LibraryTop => OwnerZoneDestination::Library(LibraryPlacement::Top),
        GraveyardDestination::LibraryBottom => {
            OwnerZoneDestination::Library(LibraryPlacement::Bottom)
        }
        GraveyardDestination::Battlefield { .. } | GraveyardDestination::Exile => unreachable!(),
    };
    let battlefield_candidates = one_to_battlefield
        .filter(|alternative| cx.top.cast_cost_condition_matches(&alternative.condition))
        .map(|alternative| ZoneCardFilter {
            max_mana_value: Some(alternative.max_mana_value),
            ..Default::default()
        })
        .map(|filter| {
            targets
                .iter()
                .copied()
                .filter(|oid| {
                    zone_card_matches_filter(
                        &cx.engine.state,
                        cx.engine.registry,
                        *oid,
                        Some(&filter),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    super::battlefield_returns::begin_owner_zone_move_with_battlefield_choice(
        cx,
        targets,
        destination,
        battlefield_candidates,
    )
}

/// Put each target card still in exile into its owner's hand or library (CR 608.2b), through the
/// same owner-zone transaction as graveyard moves.
pub(super) fn move_exiled_cards(
    cx: &mut EffectCx<'_>,
    destination: tricerules_card_model::primitives::ExiledCardDestination,
) -> Result<EffectOutcome, EngineError> {
    use tricerules_card_model::primitives::ExiledCardDestination;
    let targets = cx.current_card_targets(Zone::Exile);
    let destination = match destination {
        ExiledCardDestination::Hand => OwnerZoneDestination::Hand,
        ExiledCardDestination::LibraryBottom => {
            OwnerZoneDestination::Library(LibraryPlacement::Bottom)
        }
    };
    super::battlefield_returns::begin_battlefield_cohort_move(cx, targets, destination, Vec::new())
}

pub(super) fn return_linked_exiled_cards(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ReturnLinkedExiledCards {
        producer_ability_id,
        linked_exile_id,
        filter,
        targeted,
        tapped,
        entry_counters,
        entry_modifiers,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let key = linked_exile_key(cx.engine, cx.top, linked_exile_id, producer_ability_id)?;
    let mut linked = cx
        .engine
        .state
        .linked_exile_records
        .get(&key)
        .cloned()
        .unwrap_or_default();
    if targeted {
        linked.retain(|linked| {
            cx.target_in_zone_is_current_in_role(linked.object_id, 0, Zone::Exile)
        });
    }
    let (entry_counters, entry_counter_placements) = entry_counter_instruction(
        cx.controller,
        entry_counter_source(cx),
        entry_counters
            .into_iter()
            .map(|placement| (placement.counter, placement.count)),
    );
    let entries = linked
        .into_iter()
        .filter(|linked| {
            cx.engine
                .state
                .objects
                .get(&linked.object_id)
                .is_some_and(|object| object.zone == Zone::Exile)
                && cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&linked.object_id)
                    .copied()
                    .unwrap_or(0)
                    == linked.zone_change_generation
                && zone_card_matches_filter(
                    &cx.engine.state,
                    cx.engine.registry,
                    linked.object_id,
                    Some(&filter),
                )
        })
        .map(|linked| {
            let mut event = plain_return_entry(cx.engine, linked.object_id, cx.controller);
            event.entry_counters = entry_counters.clone();
            event.entry_counter_placements = entry_counter_placements.clone();
            event.entry_modifiers = entry_modifiers.clone();
            event.tapped |= tapped;
            event
        })
        .collect();
    Ok(
        if cx
            .engine
            .begin_zone_entry_batch(
                ParkedStackResolution::dedicated(cx.top.clone()),
                entries,
                Zone::Exile,
                cx.spell_label,
                None,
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

/// CR 607.2a: the cards this source incarnation exiled, through any of its linked abilities or
/// its spell's exiling cast costs, go to their owners' hands together.
pub(super) fn return_cards_exiled_with_source_to_hand(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let (Some(source), Some(occurrence)) = (
        cx.top.source_permanent_id,
        cx.top.trigger_context.linked_exile_occurrence,
    ) else {
        return Err(EngineError::Illegal(
            "linked exile requires an ability source",
        ));
    };
    let state = &cx.engine.state;
    let mut returnees = Vec::new();
    for record in state
        .linked_exile_records
        .iter()
        .filter(|(key, _)| {
            key.source_object_id == source
                && key.source_zone_change == cx.top.source_zone_change
                && key.occurrence == occurrence
        })
        .flat_map(|(_, records)| records)
    {
        let Some(object) = state.objects.get(&record.object_id) else {
            continue;
        };
        let current = object.zone == Zone::Exile
            && state
                .zone_change_generation
                .get(&record.object_id)
                .copied()
                .unwrap_or(0)
                == record.zone_change_generation;
        let entry = (record.object_id, object.owner);
        if current && !returnees.contains(&entry) {
            returnees.push(entry);
        }
    }
    if returnees.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let snapshot = engine.snapshot_zone_event();
    for (object_id, owner) in returnees {
        let name = object_display_name(&engine.state, engine.registry, object_id);
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            object_id,
            Zone::Hand,
            None,
        )?;
        events.push(ev_log(format!(
            "{} returns {name} to its owner's hand.",
            cx.spell_label
        )));
        events.push(permanent_moved_event(
            &engine.state,
            object_id,
            owner,
            rv1::permanent_moved::Destination::Hand,
        ));
    }
    engine.fire_zone_triggers(snapshot, vec![], events);
    Ok(EffectOutcome::Continue)
}

pub(super) fn return_other_linked_exiled_cards(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ReturnOtherLinkedExiledCards {
        producer_ability_id,
        linked_exile_id,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let key = linked_exile_key(cx.engine, cx.top, linked_exile_id, producer_ability_id)?;
    let linked = cx
        .engine
        .state
        .linked_exile_records
        .get(&key)
        .cloned()
        .unwrap_or_default();
    let attempted_receipt = match cx
        .previous_effect_result
        .value(|value| matches!(value, ProgramValue::TriggerObjectLinkedExileReceipt(_)))
    {
        Some(ProgramValue::TriggerObjectLinkedExileReceipt(receipt)) => *receipt,
        _ => None,
    };
    let excluded_new_imprint = attempted_receipt
        .filter(|receipt| {
            cx.engine
                .state
                .objects
                .get(&receipt.object_id)
                .is_some_and(|object| object.zone == Zone::Exile)
                && cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&receipt.object_id)
                    .copied()
                    .unwrap_or(0)
                    == receipt.zone_change_generation
                && linked.iter().any(|record| {
                    record.object_id == receipt.object_id
                        && record.zone_change_generation == receipt.zone_change_generation
                })
        })
        .map(|receipt| (receipt.object_id, receipt.zone_change_generation));
    let returnees = linked
        .into_iter()
        .filter(|record| {
            Some((record.object_id, record.zone_change_generation)) != excluded_new_imprint
                && cx
                    .engine
                    .state
                    .objects
                    .get(&record.object_id)
                    .is_some_and(|object| object.zone == Zone::Exile)
                && cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&record.object_id)
                    .copied()
                    .unwrap_or(0)
                    == record.zone_change_generation
        })
        .filter_map(|record| {
            let object = cx.engine.state.objects.get(&record.object_id)?;
            Some((record.object_id, object.owner))
        })
        .collect::<Vec<_>>();
    if returnees.is_empty() {
        return Ok(EffectOutcome::Continue);
    }

    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let snapshot = engine.snapshot_zone_event();
    for (object_id, owner) in &returnees {
        let name = object_display_name(&engine.state, engine.registry, *object_id);
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            *object_id,
            Zone::Graveyard,
            None,
        )?;
        events.push(ev_log(format!(
            "{} returns {name} to its owner's graveyard.",
            cx.spell_label
        )));
        events.push(permanent_moved_event(
            &engine.state,
            *object_id,
            *owner,
            rv1::permanent_moved::Destination::Graveyard,
        ));
    }
    engine.fire_zone_triggers(snapshot, vec![], events);
    Ok(EffectOutcome::Continue)
}

pub(super) fn return_triggered_card(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ReturnTriggeredCard {
        reference,
        from,
        destination,
        tapped,
        controller,
        entry_counters,
        set_types,
        suspected,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let (source_id, event_generation) = match reference {
        TriggeredCardReference::AbilitySource => {
            let Some(source_id) = cx.top.source_permanent_id else {
                return Ok(EffectOutcome::Continue);
            };
            (source_id, cx.top.source_zone_change)
        }
        TriggeredCardReference::TriggerObject => {
            let Some(observed) = cx.top.trigger_context.observed_object else {
                return Ok(EffectOutcome::Continue);
            };
            (observed.object_id, observed.zone_change_generation)
        }
        TriggeredCardReference::ExactTriggerObject => {
            let Some(observed) = cx.top.trigger_context.observed_object else {
                return Ok(EffectOutcome::Continue);
            };
            (observed.object_id, observed.zone_change_generation)
        }
        // The exact incarnation an earlier Exile in this Program published. A declined or
        // skipped Exile publishes no object, so nothing returns (CR 608.2b, 400.7).
        TriggeredCardReference::PreviousEffectObject => {
            match cx.previous_effect_result.object_refs() {
                [] => return Ok(EffectOutcome::Continue),
                [captured] => (captured.object_id, captured.zone_change_generation),
                _ => {
                    return Err(EngineError::ProgramInvariant(
                        "ReturnTriggeredCard PreviousEffectObject requires one exact object",
                    ))
                }
            }
        }
    };
    let current_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&source_id)
        .copied()
        .unwrap_or(0);
    let Some(object) = cx.engine.state.objects.get(&source_id) else {
        return Ok(EffectOutcome::Continue);
    };
    let origin = match object.zone {
        Zone::Graveyard => tricerules_card_model::primitives::EventZone::Graveyard,
        Zone::Exile => tricerules_card_model::primitives::EventZone::Exile,
        _ => return Ok(EffectOutcome::Continue),
    };
    let expected_generation = match reference {
        TriggeredCardReference::ExactTriggerObject
        | TriggeredCardReference::PreviousEffectObject => event_generation,
        TriggeredCardReference::AbilitySource | TriggeredCardReference::TriggerObject => {
            event_generation.saturating_add(1)
        }
    };
    if !from.contains(&origin) || current_generation != expected_generation {
        return Ok(EffectOutcome::Continue);
    }

    let owner = object.owner;
    if destination == tricerules_card_model::primitives::TriggeredCardDestination::Hand {
        if object.is_token() {
            return Ok(EffectOutcome::Continue);
        }
        let object_label = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
        let snapshot = cx.engine.snapshot_zone_event();
        move_object_to_zone(
            &mut cx.engine.state,
            cx.engine.registry,
            source_id,
            Zone::Hand,
            None,
        )?;
        cx.events.push(ev_log(format!(
            "{} returns {object_label} to its owner's hand.",
            cx.spell_label
        )));
        cx.events.push(permanent_moved_event(
            &cx.engine.state,
            source_id,
            owner,
            rv1::permanent_moved::Destination::Hand,
        ));
        cx.engine.fire_zone_triggers(snapshot, vec![], cx.events);
        return Ok(EffectOutcome::Continue);
    }
    let destination_controller = match controller {
        ReturnController::Owner => owner,
        ReturnController::AbilityController => cx.controller,
    };
    let object_label = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
    let (entry_counters, entry_counter_placements) = entry_counter_instruction(
        // CR 122.6a: the player it enters under the control of puts them on it.
        destination_controller,
        entry_counter_source(cx),
        entry_counters
            .into_iter()
            .map(|placement| (placement.counter, placement.count)),
    );
    let entry = BattlefieldEntryEvent {
        tapped,
        suspected,
        set_types,
        entry_counters,
        entry_counter_placements,
        ..BattlefieldEntryEvent::new(
            source_id,
            destination_controller,
            cx.engine.player_life_snapshot(),
        )
    };
    let entered_log = format!(
        "{} returns {object_label} to the battlefield.",
        cx.spell_label
    );
    let completion = BattlefieldEntryCompletion::ResolutionEffect {
        owner,
        spell_label: cx.spell_label.to_string(),
        object_label,
        triggered_return_generation: Some(current_generation),
        from_zone: match origin {
            tricerules_card_model::primitives::EventZone::Graveyard => Zone::Graveyard,
            tricerules_card_model::primitives::EventZone::Exile => Zone::Exile,
            _ => unreachable!("return source was restricted above"),
        },
    };
    enter_single_card(cx, entry, owner, completion, entered_log)
}

/// Put one card onto the battlefield as part of the resolving instruction, parking the
/// resolution with its authored cursor if entering needs a choice.
fn enter_single_card(
    cx: &mut EffectCx<'_>,
    entry: BattlefieldEntryEvent,
    owner: PlayerId,
    completion: BattlefieldEntryCompletion,
    entered_log: String,
) -> Result<EffectOutcome, EngineError> {
    let object_id = entry.object_id;
    let program_stack = cx.program_state.as_ref().map(|_| cx.parked_stack());
    match cx
        .engine
        .begin_battlefield_entry(cx.top.clone(), entry, completion, cx.events)?
    {
        super::super::replacement::BattlefieldEntryProgress::Parked => {
            if let Some(stack) = program_stack.as_ref() {
                // Entry choices are initially created from the stack item alone. Restore the
                // exact authored cursor and previous result into that continuation before the
                // copy/replacement choice can be answered.
                cx.engine.transfer_entry_choice_resume(stack);
            }
            Ok(EffectOutcome::Suspended)
        }
        super::super::replacement::BattlefieldEntryProgress::Skipped(entry) => {
            cx.engine.restore_skipped_battlefield_entry(&entry)?;
            Ok(EffectOutcome::Continue)
        }
        super::super::replacement::BattlefieldEntryProgress::Ready(entry) => {
            cx.engine
                .commit_battlefield_entry(*entry, None, cx.events)?;
            cx.events.push(ev_log(entered_log));
            cx.events.push(permanent_moved_event(
                &cx.engine.state,
                object_id,
                owner,
                rv1::permanent_moved::Destination::Battlefield,
            ));
            Ok(EffectOutcome::Continue)
        }
    }
}

pub(super) fn put_ability_source_onto_battlefield_tapped_and_attacking(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    if !matches!(
        effect,
        SpellEffectKind::PutAbilitySourceOntoBattlefieldTappedAndAttacking
    ) {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    }
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    let current_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&source_id)
        .copied()
        .unwrap_or(0);
    let Some(object) = cx.engine.state.objects.get(&source_id) else {
        return Ok(EffectOutcome::Continue);
    };
    // CR 400.7: only the exact object still in the zone its ability functions from. Ninjutsu
    // enters from the hand with the defender its cost captured; a graveyard trigger has none.
    if current_generation != cx.top.source_zone_change {
        return Ok(EffectOutcome::Continue);
    }
    let paid = match (object.zone, cx.top.returned_attacker_assignment) {
        (Zone::Hand, Some(assignment)) => Some(assignment),
        // The Persistent Marshstalker ruling of 2024-07-26: its controller chooses.
        (Zone::Graveyard, None) => None,
        _ => return Ok(EffectOutcome::Continue),
    };
    let entry = BattlefieldEntryEvent {
        face_index: cx.top.face_index,
        entry_cause: cx.top.trigger_use_key.clone(),
        ..plain_return_entry(cx.engine, source_id, cx.controller)
    };
    let name = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
    let stack = cx.parked_stack();
    let entered =
        cx.engine
            .begin_attacking_entry(stack, entry, cx.spell_label, &name, paid, cx.events)?;
    Ok(match entered {
        Some(_) => EffectOutcome::Continue,
        None => EffectOutcome::Suspended,
    })
}

pub(super) fn put_ability_source_onto_battlefield(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PutAbilitySourceOntoBattlefield { entry_counters } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    let current_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&source_id)
        .copied()
        .unwrap_or(0);
    let Some(object) = cx.engine.state.objects.get(&source_id) else {
        return Ok(EffectOutcome::Continue);
    };
    // CR 113.6m / 400.7: only the exact object still in the zone its ability functions from.
    // An unchanged generation means it never left the zone it was in when the ability was
    // activated or triggered; validation admits only hand and graveyard ability zones.
    let from_zone = object.zone;
    if !matches!(from_zone, Zone::Hand | Zone::Graveyard)
        || current_generation != cx.top.source_zone_change
    {
        return Ok(EffectOutcome::Continue);
    }

    let owner = object.owner;
    let object_label = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
    let (entry_counters, entry_counter_placements) = entry_counter_instruction(
        cx.controller,
        entry_counter_source(cx),
        entry_counters
            .into_iter()
            .map(|placement| (placement.counter, placement.count)),
    );
    let entry = BattlefieldEntryEvent {
        face_index: cx.top.face_index,
        entry_counters,
        entry_counter_placements,
        ..BattlefieldEntryEvent::new(source_id, cx.controller, cx.engine.player_life_snapshot())
    };
    let entered_log = format!(
        "P{} puts {object_label} onto the battlefield ({}).",
        cx.controller, cx.spell_label
    );
    let completion = BattlefieldEntryCompletion::ResolutionEffect {
        owner,
        spell_label: cx.spell_label.to_string(),
        object_label,
        from_zone,
        triggered_return_generation: None,
    };
    enter_single_card(cx, entry, owner, completion, entered_log)
}

pub(super) fn exile_source_then_return_transformed(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ExileSourceThenReturnTransformed {
        controller,
        entry_counters,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };

    let is_spell = cx.top.ability_text.is_none();
    if is_spell && cx.top.is_copy {
        return Ok(EffectOutcome::Continue);
    }
    let source_id = if is_spell {
        cx.top.id
    } else {
        let Some(source_id) = cx.top.source_permanent_id else {
            return Ok(EffectOutcome::Continue);
        };
        if !cx.engine.source_is_current_object(cx.top) {
            return Ok(EffectOutcome::Continue);
        }
        source_id
    };
    let Some((owner, old_zone)) = cx
        .engine
        .state
        .objects
        .get(&source_id)
        .map(|object| (object.owner, object.zone))
    else {
        return Ok(EffectOutcome::Continue);
    };
    if (is_spell && old_zone != Zone::Stack) || (!is_spell && old_zone != Zone::Battlefield) {
        return Ok(EffectOutcome::Continue);
    }
    let object_label = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let leave_event = (!is_spell)
        .then(|| cx.engine.battlefield_leave_event(source_id))
        .flatten();
    move_object_to_zone(
        &mut cx.engine.state,
        cx.engine.registry,
        source_id,
        Zone::Exile,
        None,
    )?;
    cx.engine.fire_zone_triggers(
        zone_snapshot,
        leave_event.into_iter().collect::<Vec<_>>(),
        cx.events,
    );
    cx.events.push(permanent_moved_event(
        &cx.engine.state,
        source_id,
        owner,
        rv1::permanent_moved::Destination::Exile,
    ));
    if is_spell {
        cx.events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::StackResolved(rv1::StackResolved {
                object_id: source_id,
                destination: rv1::StackResolveDestination::Exile as i32,
                owner_player_id: Some(owner),
            })),
        });
    }
    let destination_controller = match controller {
        ReturnController::Owner => owner,
        ReturnController::AbilityController => cx.controller,
    };
    return_exiled_card_transformed(
        cx,
        source_id,
        object_label,
        destination_controller,
        entry_counters,
    )
}

/// CR 702.167a: return the card this craft ability's own cost exiled. The payment receipt names
/// both the permanent that was exiled and the object it became, so a card that has since left
/// exile, or was never this ability's source, does not return (CR 400.7).
pub(super) fn return_crafted_source(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    let exiled_generation = cx.top.payment_result.cards.iter().find_map(|paid| {
        (paid.object_id == source_id
            && matches!(
                paid.provenance,
                crate::state::CardResultProvenance::CommittedMovement {
                    input_zone: Zone::Battlefield,
                    input_generation,
                    actual_output_zone: Zone::Exile,
                    ..
                } if input_generation == cx.top.source_zone_change
            ))
        .then_some(paid.zone_change_generation)
    });
    let state = &cx.engine.state;
    let Some(owner) = state
        .objects
        .get(&source_id)
        .filter(|object| {
            object.zone == Zone::Exile
                && state.is_card_object(source_id)
                && state.zone_change_generation.get(&source_id).copied() == exiled_generation
        })
        .map(|object| object.owner)
    else {
        return Ok(EffectOutcome::Continue);
    };
    let object_label = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
    return_exiled_card_transformed(cx, source_id, object_label, owner, Vec::new())
}

/// Put a card in exile onto the battlefield with its back face up. CR 712.14a: a card that is not
/// a transforming double-faced card with a permanent back face stays where it is.
fn return_exiled_card_transformed(
    cx: &mut EffectCx<'_>,
    source_id: ObjectId,
    object_label: String,
    destination_controller: PlayerId,
    entry_counters: Vec<tricerules_card_model::primitives::CounterPlacement>,
) -> Result<EffectOutcome, EngineError> {
    let Some(object) = cx.engine.state.objects.get(&source_id) else {
        return Ok(EffectOutcome::Continue);
    };
    let owner = object.owner;
    let can_enter_transformed = cx
        .engine
        .registry
        .get(&object.card_id)
        .is_some_and(|definition| {
            definition.layout == Layout::Transform
                && definition.face(1).is_some_and(CardFace::is_permanent)
        });
    if !can_enter_transformed {
        return Ok(EffectOutcome::Continue);
    }
    let (entry_counters, entry_counter_placements) = entry_counter_instruction(
        // CR 122.6a: the player it enters under the control of puts them on it.
        destination_controller,
        entry_counter_source(cx),
        entry_counters
            .into_iter()
            .map(|placement| (placement.counter, placement.count)),
    );
    match cx.engine.begin_battlefield_entry(
        cx.top.clone(),
        BattlefieldEntryEvent {
            face_index: 1,
            entry_counters,
            entry_counter_placements,
            ..BattlefieldEntryEvent::new(
                source_id,
                destination_controller,
                cx.engine.player_life_snapshot(),
            )
        },
        BattlefieldEntryCompletion::ResolutionEffect {
            owner,
            spell_label: cx.spell_label.to_string(),
            object_label: object_label.clone(),
            from_zone: Zone::Exile,
            triggered_return_generation: None,
        },
        cx.events,
    )? {
        super::super::replacement::BattlefieldEntryProgress::Parked => Ok(EffectOutcome::Suspended),
        super::super::replacement::BattlefieldEntryProgress::Skipped(entry) => {
            cx.engine.restore_skipped_battlefield_entry(&entry)?;
            Ok(EffectOutcome::Continue)
        }
        super::super::replacement::BattlefieldEntryProgress::Ready(entry) => {
            let entry = *entry;
            cx.engine.commit_battlefield_entry(entry, None, cx.events)?;
            cx.events.push(ev_log(format!(
                "{} returns {object_label} transformed from exile to the battlefield.",
                cx.spell_label
            )));
            cx.events.push(permanent_moved_event(
                &cx.engine.state,
                source_id,
                owner,
                rv1::permanent_moved::Destination::Battlefield,
            ));
            Ok(EffectOutcome::Continue)
        }
    }
}

pub(super) fn reveal_top_card(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::RevealTopCard {
        filter,
        matched,
        unmatched,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(player_idx) = cx.engine.state.player_idx(cx.controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(object_id) = cx.engine.state.players[player_idx].library.front().copied() else {
        cx.events.push(ev_log(format!(
            "P{} has no card to reveal for {}.",
            cx.controller, cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    };
    let Some((owner, card_id)) = cx
        .engine
        .state
        .objects
        .get(&object_id)
        .map(|object| (object.owner, object.card_id.clone()))
    else {
        return Ok(EffectOutcome::Continue);
    };
    let card_name = cx
        .engine
        .registry
        .get(&card_id)
        .map(|definition| definition.name.clone())
        .unwrap_or_else(|| "card".into());
    let matches = zone_card_matches_filter(
        &cx.engine.state,
        cx.engine.registry,
        object_id,
        Some(&filter),
    );
    let offer_bottom = !matches
        && unmatched == tricerules_card_model::primitives::RevealedTopUnmatchedPolicy::MayPutBottom;
    let mut receipt = super::super::reveals::reveal_choice(
        &cx.engine.state,
        cx.engine.registry,
        &[object_id],
        cx.top.id,
        cx.spell_label,
    )
    .ok_or(EngineError::Illegal("top-card reveal receipt is missing"))?;
    if offer_bottom {
        // Allocate before publishing or cloning: all views of this occurrence share one ID.
        receipt.reveal_id = format!(
            "revealed-top:{}:{}:{}",
            cx.engine.state.command_index,
            cx.top.id,
            cx.events.len()
        );
    }
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::CardsRevealed(receipt.clone())),
    });
    cx.events.push(ev_log(format!(
        "P{} reveals {card_name} for {}.",
        cx.controller, cx.spell_label
    )));

    if matches && matched == tricerules_card_model::primitives::RevealedTopMatchedAction::Draw {
        return draw(
            cx,
            SpellEffectKind::Draw {
                who: Default::default(),
                count: 1.into(),
            },
        );
    }
    if matches {
        move_object_to_zone(
            &mut cx.engine.state,
            cx.engine.registry,
            object_id,
            Zone::Hand,
            None,
        )?;
        cx.events.push(permanent_moved_event_with_library_position(
            &cx.engine.state,
            object_id,
            owner,
            rv1::permanent_moved::Destination::Hand,
            0,
        ));
    } else if offer_bottom {
        let mut stack = cx.parked_stack();
        stack.set_flat_tail(Some(cx.effect_index + 1), stack.previous_result().clone());
        let generation = receipt.cards[0].zone_change_generation;
        let prompt = format!("Keep {card_name} on top or put it on the bottom of your library?");
        cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
            cx.controller,
            PendingResolutionPresentation {
                source_object_id: cx.top.id,
                candidates: Vec::new(),
                min: 1,
                max: 1,
                ordered: false,
                prompt,
                choice_kind: rv1::ChoiceKind::ResolutionBranch,
                unique_names: false,
            },
            ResolutionContinuation::RevealedTopBottom {
                stack,
                library_owner: cx.controller,
                object_id,
                zone_change_generation: generation,
                public_reveal: receipt,
            },
        ));
        cx.events.push(
            cx.engine
                .revealed_top_bottom_choice_event()
                .expect("unmatched top choice"),
        );
        return Ok(EffectOutcome::Suspended);
    }
    Ok(EffectOutcome::Continue)
}

/// Sorin, Grim Nemesis's activated +1 reveals the exact top library object, moves it to hand,
/// and publishes the pre-move mana value for the immediately following program instruction.
pub(super) fn reveal_top_card_to_hand(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    if cx.program_state.is_none() {
        return Err(EngineError::ProgramInvariant(
            "RevealTopCardToHand requires an activated resolution program",
        ));
    }
    let Some(player_idx) = cx.engine.state.player_idx(cx.controller) else {
        return Err(EngineError::ProgramInvariant(
            "RevealTopCardToHand controller is missing from turn order",
        ));
    };
    let Some(object_id) = cx.engine.state.players[player_idx].library.front().copied() else {
        cx.events.push(ev_log(format!(
            "P{} has no card to reveal for {}.",
            cx.controller, cx.spell_label
        )));
        cx.effect_result
            .set(crate::state::ProgramValue::RevealedCardReceipt(
                crate::state::RevealedCardReceipt::EmptyLibrary,
            ));
        return Ok(EffectOutcome::Continue);
    };
    let object = cx
        .engine
        .state
        .objects
        .get(&object_id)
        .filter(|object| object.zone == Zone::Library)
        .ok_or(EngineError::ProgramInvariant(
            "library top card has no matching library object",
        ))?;
    let owner = object.owner;
    let card_name = cx
        .engine
        .registry
        .get(&object.card_id)
        .map(|definition| definition.name.clone())
        .unwrap_or_else(|| "card".into());
    let zone_change_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    let mana_value = super::super::characteristics::characteristics_from(
        &cx.engine.state,
        cx.engine.registry,
        object_id,
    )
    .map(|characteristics| characteristics.mana_value)
    .ok_or(EngineError::ProgramInvariant(
        "library top card has no mana-value snapshot",
    ))?;

    cx.events.extend(super::super::reveals::reveal_cards(
        &cx.engine.state,
        cx.engine.registry,
        &[object_id],
        cx.top.id,
        cx.spell_label,
    ));
    cx.events.push(ev_log(format!(
        "P{} reveals {card_name} for {}.",
        cx.controller, cx.spell_label
    )));
    move_object_to_zone(
        &mut cx.engine.state,
        cx.engine.registry,
        object_id,
        Zone::Hand,
        None,
    )?;
    cx.events.push(permanent_moved_event_with_library_position(
        &cx.engine.state,
        object_id,
        owner,
        rv1::permanent_moved::Destination::Hand,
        0,
    ));
    cx.effect_result
        .set(crate::state::ProgramValue::RevealedCardReceipt(
            crate::state::RevealedCardReceipt::Revealed {
                object_id,
                zone_change_generation,
                mana_value,
            },
        ));
    Ok(EffectOutcome::Continue)
}

pub(super) fn reveal_until_artifact(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let Some(player_idx) = cx.engine.state.player_idx(cx.controller) else {
        cx.effect_result.record_count(
            tricerules_card_model::primitives::CountResultKind::RevealedPrefix,
            0,
        );
        return Ok(EffectOutcome::Continue);
    };
    let library: Vec<ObjectId> = cx.engine.state.players[player_idx]
        .library
        .iter()
        .copied()
        .collect();
    let artifact_filter = tricerules_card_model::primitives::ZoneCardFilter {
        card_type: Some(tricerules_card_model::primitives::CardTypeFilter::Artifact),
        ..Default::default()
    };
    let mut revealed_refs = Vec::new();
    let mut found = None;
    for object_id in library {
        let generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        revealed_refs.push((object_id, generation));
        if zone_card_matches_filter(
            &cx.engine.state,
            cx.engine.registry,
            object_id,
            Some(&artifact_filter),
        ) {
            found = Some((object_id, generation));
            break;
        }
    }
    let revealed_count = u32::try_from(revealed_refs.len())
        .map_err(|_| EngineError::Illegal("revealed library prefix is too large"))?;
    cx.effect_result.record_count(
        tricerules_card_model::primitives::CountResultKind::RevealedPrefix,
        revealed_count,
    );
    let object_ids: Vec<_> = revealed_refs
        .iter()
        .map(|(object_id, _)| *object_id)
        .collect();
    cx.events.extend(super::super::reveals::reveal_cards(
        &cx.engine.state,
        cx.engine.registry,
        &object_ids,
        cx.top.source_permanent_id.unwrap_or(cx.top.id),
        cx.spell_label,
    ));

    if let Some(found_ref) = found {
        let entry = plain_return_entry(cx.engine, found_ref.0, cx.controller);
        let program_result = cx
            .program_state
            .as_ref()
            .map(|_| Box::new(cx.effect_result.clone()));
        let completion = crate::state::ZoneEntryCompletion::RevealedLibraryCard {
            library_owner: cx.controller,
            found_ref,
            revealed_refs,
            program_result,
        };
        let parked_stack = if cx.program_state.is_some() {
            cx.parked_stack()
        } else {
            ParkedStackResolution::dedicated(cx.top.clone())
        };
        if cx
            .engine
            .begin_zone_entry_batch(
                parked_stack,
                vec![entry],
                Zone::Library,
                cx.spell_label,
                Some(completion),
                cx.events,
            )?
            .is_none()
        {
            return Ok(EffectOutcome::Suspended);
        }
    } else {
        cx.engine
            .bottom_revealed_library_refs(cx.controller, &revealed_refs, None, cx.events)?;
    }
    Ok(EffectOutcome::Continue)
}

/// Getaway Barrel: the reveal is public, the engine picks at random, and the card enters through
/// the same path as [`reveal_until_artifact`] before the rest goes to the bottom.
pub(super) fn reveal_top_put_random_onto_battlefield(
    cx: &mut EffectCx<'_>,
    count: u32,
    card_type: CardTypeFilter,
) -> Result<EffectOutcome, EngineError> {
    let controller = cx.controller;
    let Some(player_idx) = cx.engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let state = &cx.engine.state;
    let revealed: Vec<ObjectId> = state.players[player_idx]
        .library
        .iter()
        .take(count as usize)
        .copied()
        .collect();
    let revealed_refs: Vec<_> = revealed
        .iter()
        .map(|object_id| {
            let generation = state.zone_change_generation.get(object_id);
            (*object_id, generation.copied().unwrap_or(0))
        })
        .collect();
    cx.events.extend(super::super::reveals::reveal_cards(
        &cx.engine.state,
        cx.engine.registry,
        &revealed,
        cx.top.source_permanent_id.unwrap_or(cx.top.id),
        cx.spell_label,
    ));
    let filter = ZoneCardFilter {
        card_type: Some(card_type),
        ..Default::default()
    };
    let matching: Vec<ObjectId> = revealed
        .into_iter()
        .filter(|&object_id| {
            zone_card_matches_filter(
                &cx.engine.state,
                cx.engine.registry,
                object_id,
                Some(&filter),
            )
        })
        .collect();
    let found_ref =
        choose_random_object_for_current_command(&cx.engine.state, controller, &matching)
            .and_then(|found| revealed_refs.iter().find(|(oid, _)| *oid == found))
            .copied();
    let Some(found_ref) = found_ref else {
        cx.engine
            .bottom_revealed_library_refs(controller, &revealed_refs, None, cx.events)?;
        return Ok(EffectOutcome::Continue);
    };
    let entry = plain_return_entry(cx.engine, found_ref.0, controller);
    let completion = crate::state::ZoneEntryCompletion::RevealedLibraryCard {
        library_owner: controller,
        found_ref,
        revealed_refs,
        program_result: None,
    };
    let entered = cx.engine.begin_zone_entry_batch(
        cx.parked_stack(),
        vec![entry],
        Zone::Library,
        cx.spell_label,
        Some(completion),
        cx.events,
    )?;
    Ok(if entered.is_some() {
        EffectOutcome::Continue
    } else {
        EffectOutcome::Suspended
    })
}

#[derive(Clone, Copy)]
enum LibraryCastOffer {
    Discover { value: u32 },
    Cascade { source_mana_value: u32 },
}

impl LibraryCastOffer {
    fn matches_outside_stack_mana_value(self, mana_value: u32) -> bool {
        match self {
            Self::Discover { value } => mana_value <= value,
            Self::Cascade { source_mana_value } => mana_value < source_mana_value,
        }
    }

    fn max_face_mana_value(self) -> Option<u32> {
        match self {
            Self::Discover { value } => Some(value),
            Self::Cascade { source_mana_value } => source_mana_value.checked_sub(1),
        }
    }

    fn completion(
        self,
        library_owner: PlayerId,
        found: Option<TriggerObjectRef>,
        cohort: Vec<TriggerObjectRef>,
    ) -> SpecialCastCompletion {
        match self {
            Self::Discover { .. } => SpecialCastCompletion::Discover {
                library_owner,
                found,
                cohort,
            },
            Self::Cascade { .. } => SpecialCastCompletion::Cascade {
                library_owner,
                found,
                cohort,
            },
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Discover { .. } => "Discover",
            Self::Cascade { .. } => "Cascade",
        }
    }
}

/// CR 701.57: Discover exiles through the first nonland at or below its value.
pub(super) fn discover(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Discover { value } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    resolve_library_cast_offer(cx, LibraryCastOffer::Discover { value })
}

/// CR 702.85a: Cascade exiles through the first nonland with mana value strictly below the
/// captured source spell value. Its resulting spell face must also be strictly below that value.
pub(super) fn cascade(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Cascade { source_mana_value } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    resolve_library_cast_offer(cx, LibraryCastOffer::Cascade { source_mana_value })
}

fn resolve_library_cast_offer(
    cx: &mut EffectCx<'_>,
    offer: LibraryCastOffer,
) -> Result<EffectOutcome, EngineError> {
    let controller = cx.controller;
    let top = cx.top.clone();
    let resume_effect_index = cx.effect_index + 1;
    let spell_label = cx.spell_label.to_string();
    let Some(player_index) = cx.engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let library = cx.engine.state.players[player_index]
        .library
        .iter()
        .copied()
        .collect::<Vec<_>>();
    let mut prefix = Vec::new();
    let mut found = None;
    for object_id in library {
        let generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        let object = cx
            .engine
            .state
            .objects
            .get(&object_id)
            .ok_or(EngineError::Illegal("library object is missing"))?;
        let definition = cx
            .engine
            .registry
            .get(&object.card_id)
            .ok_or_else(|| EngineError::MissingCard(object.card_id.clone()))?;
        prefix.push((object_id, generation));
        if !definition.matches_card_type_outside_stack(CardTypeFilter::Land)
            && offer.matches_outside_stack_mana_value(definition.mana_value_outside_stack())
        {
            found = Some((object_id, generation));
            break;
        }
    }

    let object_ids = prefix
        .iter()
        .map(|(object_id, _)| *object_id)
        .collect::<Vec<_>>();
    if !object_ids.is_empty() {
        cx.events.extend(super::super::reveals::reveal_cards(
            &cx.engine.state,
            cx.engine.registry,
            &object_ids,
            top.source_permanent_id.unwrap_or(top.id),
            &spell_label,
        ));
        let zone_snapshot = cx.engine.snapshot_zone_event();
        for (object_id, generation) in &prefix {
            let still_current = cx
                .engine
                .state
                .objects
                .get(object_id)
                .is_some_and(|object| {
                    object.zone == Zone::Library
                        && object.owner == controller
                        && cx
                            .engine
                            .state
                            .zone_change_generation
                            .get(object_id)
                            .copied()
                            .unwrap_or(0)
                            == *generation
                });
            if !still_current {
                continue;
            }
            let name = object_display_name(&cx.engine.state, cx.engine.registry, *object_id);
            move_object_to_zone(
                &mut cx.engine.state,
                cx.engine.registry,
                *object_id,
                Zone::Exile,
                None,
            )?;
            cx.events.push(permanent_moved_event(
                &cx.engine.state,
                *object_id,
                controller,
                rv1::permanent_moved::Destination::Exile,
            ));
            cx.events.push(ev_log(format!(
                "{spell_label} exiles {name} while resolving {}.",
                offer.label()
            )));
        }
        cx.engine
            .fire_zone_triggers(zone_snapshot, Vec::new(), cx.events);
    }

    let cohort = prefix
        .iter()
        .filter_map(|(object_id, _)| {
            cx.engine.state.objects.get(object_id).and_then(|object| {
                (object.zone == Zone::Exile).then(|| TriggerObjectRef {
                    object_id: *object_id,
                    zone_change_generation: cx
                        .engine
                        .state
                        .zone_change_generation
                        .get(object_id)
                        .copied()
                        .unwrap_or(0),
                    controller_at_event: controller,
                })
            })
        })
        .collect::<Vec<_>>();
    let found = found.and_then(|(object_id, _)| {
        cohort
            .iter()
            .copied()
            .find(|reference| reference.object_id == object_id)
    });
    let completion = offer.completion(controller, found, cohort);
    let mut stack = ParkedStackResolution::dedicated(top.clone())
        .with_previous_result(cx.effect_result.clone());
    stack.set_flat_tail(Some(resume_effect_index), stack.previous_result().clone());

    let Some(found) = found else {
        let suspended =
            cx.engine
                .finish_special_cast_completion(&completion, false, stack, cx.events)?;
        return Ok(if suspended {
            EffectOutcome::Suspended
        } else {
            EffectOutcome::Continue
        });
    };
    let found_name = object_display_name(&cx.engine.state, cx.engine.registry, found.object_id);
    let prompt = format!("Cast {found_name} without paying its mana cost?");
    let completion_for_no_cast = completion.clone();
    let stack_for_no_cast = stack.clone();
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: stack.item.id,
            candidates: vec![found.object_id],
            min: 0,
            max: 1,
            ordered: false,
            prompt: prompt.clone(),
            choice_kind: rv1::ChoiceKind::SpecialCast,
            unique_names: false,
        },
        ResolutionContinuation::SpecialCast {
            stack,
            exiled: found,
            face_index: 0,
            method: SpellCastMethod::Permission,
            cost: ManaCost::default(),
            undo_history_start: cx.engine.state.undoable_mana_abilities.len(),
            permission_scope: Some(ExilePlayPermissionScope::CastCard),
            return_source_to_owner_hand_if_cast: false,
            max_face_mana_value: offer.max_face_mana_value(),
            completion,
        },
    ));
    let can_cast = super::super::legal_actions::legal_zone_cast_actions(cx.engine, controller)
        .iter()
        .any(|action| action.object_id == found.object_id);
    if !can_cast {
        cx.engine.state.pending_resolution = None;
        let suspended = cx.engine.finish_special_cast_completion(
            &completion_for_no_cast,
            false,
            stack_for_no_cast,
            cx.events,
        )?;
        return Ok(if suspended {
            EffectOutcome::Suspended
        } else {
            EffectOutcome::Continue
        });
    }
    cx.events.push(
        cx.engine
            .resolution_payment_choice_event()
            .expect("library cast offer"),
    );
    cx.events.push(ev_log(prompt));
    Ok(EffectOutcome::Suspended)
}

/// Offer the card the preceding search exiled face down, then put it into its owner's hand if it
/// isn't cast. The offer is made even when the card can't be cast, because skipping it would tell
/// the other players something about a card only the controller may look at.
pub(super) fn cast_exiled_search_card_or_put_in_hand(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CastExiledSearchCardOrPutInHand {
        condition,
        max_mana_value,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(exiled) = cx.previous_effect_result.object_refs().first().copied() else {
        return Ok(EffectOutcome::Continue);
    };
    let controller = cx.controller;
    let completion = SpecialCastCompletion::FaceDownSearchCard {
        library_owner: controller,
        exiled,
    };
    let stack = cx.parked_stack();
    if !cx.top.cast_cost_condition_matches(&condition) {
        let suspended =
            cx.engine
                .finish_special_cast_completion(&completion, false, stack, cx.events)?;
        return Ok(if suspended {
            EffectOutcome::Suspended
        } else {
            EffectOutcome::Continue
        });
    }
    let prompt = "Cast the exiled card without paying its mana cost?".to_string();
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: stack.item.id,
            candidates: vec![exiled.object_id],
            min: 0,
            max: 1,
            ordered: false,
            prompt: prompt.clone(),
            choice_kind: rv1::ChoiceKind::SpecialCast,
            unique_names: false,
        },
        ResolutionContinuation::SpecialCast {
            stack,
            exiled,
            face_index: 0,
            method: SpellCastMethod::Permission,
            cost: ManaCost::default(),
            undo_history_start: cx.engine.state.undoable_mana_abilities.len(),
            permission_scope: Some(ExilePlayPermissionScope::CastCard),
            return_source_to_owner_hand_if_cast: false,
            max_face_mana_value: Some(max_mana_value),
            completion,
        },
    ));
    cx.events.push(
        cx.engine
            .resolution_payment_choice_event()
            .expect("exiled search card offer"),
    );
    cx.events.push(ev_log(prompt));
    Ok(EffectOutcome::Suspended)
}

/// Rebound's delayed trigger offers only the exact Exile incarnation captured when its resolving
/// spell left the stack. A later zone incarnation with the same physical object id is not a
/// substitute for that receipt.
pub(super) fn cast_rebounded_card(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let exiled = cx
        .top
        .trigger_context
        .observed_object
        .ok_or(EngineError::ProgramInvariant(
            "CastReboundedCard requires its captured Exile object reference",
        ))?;
    let exact_exile_is_current = cx
        .engine
        .state
        .objects
        .get(&exiled.object_id)
        .is_some_and(|object| object.zone == Zone::Exile)
        && cx
            .engine
            .state
            .zone_change_generation
            .get(&exiled.object_id)
            .copied()
            == Some(exiled.zone_change_generation);
    if !exact_exile_is_current {
        return Ok(EffectOutcome::Continue);
    }

    offer_free_exile_cast(cx, exiled)
}

/// CR 702.192a: create a copy of the paradigm card in exile and offer to cast it. A copy that is
/// not cast ceases to exist when state-based actions are next checked (CR 704.5e).
pub(super) fn cast_paradigm_copy(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    if cx
        .engine
        .state
        .player_idx(cx.controller)
        .is_none_or(|index| cx.engine.state.players[index].has_lost)
    {
        return Ok(EffectOutcome::Continue);
    }
    let definition = cx
        .engine
        .registry
        .get(&cx.top.card_id)
        .ok_or_else(|| EngineError::MissingCard(cx.top.card_id.clone()))?;
    let copy = cx.engine.create_card_copy_in_exile(
        cx.controller,
        definition,
        cx.top.face_index,
        crate::state::CardCopyOrigin::CastOffer,
    );
    cx.events.push(ev_log(format!(
        "P{} creates a copy of {} in exile.",
        cx.controller, definition.name
    )));
    offer_free_exile_cast(cx, copy)
}

/// Offer the controller one exact object in exile to cast for free as this ability resolves.
fn offer_free_exile_cast(
    cx: &mut EffectCx<'_>,
    exiled: TriggerObjectRef,
) -> Result<EffectOutcome, EngineError> {
    let controller = cx.controller;
    let mut stack = ParkedStackResolution::dedicated(cx.top.clone())
        .with_previous_result(cx.effect_result.clone());
    stack.set_flat_tail(Some(cx.effect_index + 1), stack.previous_result().clone());
    let completion = SpecialCastCompletion::ResumeStack;
    let prompt = format!(
        "Cast {} without paying its mana cost?",
        object_display_name(&cx.engine.state, cx.engine.registry, exiled.object_id)
    );
    let completion_for_no_cast = completion.clone();
    let stack_for_no_cast = stack.clone();
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: stack.item.id,
            candidates: vec![exiled.object_id],
            min: 0,
            max: 1,
            ordered: false,
            prompt: prompt.clone(),
            choice_kind: rv1::ChoiceKind::SpecialCast,
            unique_names: false,
        },
        ResolutionContinuation::SpecialCast {
            stack,
            exiled,
            face_index: cx.top.face_index,
            method: SpellCastMethod::Permission,
            cost: ManaCost::default(),
            undo_history_start: cx.engine.state.undoable_mana_abilities.len(),
            permission_scope: Some(ExilePlayPermissionScope::CastCard),
            return_source_to_owner_hand_if_cast: false,
            max_face_mana_value: None,
            completion,
        },
    ));

    let can_cast = super::super::legal_actions::legal_zone_cast_actions(cx.engine, controller)
        .iter()
        .any(|action| action.object_id == exiled.object_id);
    if !can_cast {
        cx.engine.state.pending_resolution = None;
        let suspended = cx.engine.finish_special_cast_completion(
            &completion_for_no_cast,
            false,
            stack_for_no_cast,
            cx.events,
        )?;
        return Ok(if suspended {
            EffectOutcome::Suspended
        } else {
            EffectOutcome::Continue
        });
    }

    cx.events.push(
        cx.engine
            .resolution_payment_choice_event()
            .expect("free exile cast offer"),
    );
    cx.events.push(ev_log(prompt));
    Ok(EffectOutcome::Suspended)
}

/// CR 701.22 scry enters the shared private top-library partition state machine. Scry's selected
/// cohort goes to the library bottom; the retained cohort may require a second ordering choice.
pub(super) fn scry(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Scry { who, count } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    if count == 0 {
        return Ok(EffectOutcome::Continue);
    }
    // The scrying player looks at and arranges their own library, whoever controls the effect.
    let Some(&player) = player_recipients(cx, who).first() else {
        return Ok(EffectOutcome::Continue);
    };
    begin_library_partition(
        cx,
        player,
        count,
        0,
        None,
        PendingLibraryPartitionKind::Scry,
    )
}

/// CR 701.44: reveal the top card, move a revealed land to hand, or put a +1/+1 counter on the
/// exploring permanent and let its controller optionally put a revealed nonland into the
/// graveyard. The optional nonland move parks behind a public image choice.
pub(super) fn explore(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Explore { subject } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(explorer) = cx.keyword_action_subject(&subject)? else {
        return Ok(EffectOutcome::Continue);
    };
    let controller = explorer.controller_at_event;
    let explorer_is_current_battlefield_incarnation =
        cx.engine.object_is_current_battlefield_generation(
            explorer.object_id,
            explorer.zone_change_generation,
        );
    let Some(player_idx) = cx.engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let revealed_id = cx.engine.state.players[player_idx].library.front().copied();

    if revealed_id.is_none() {
        if explorer_is_current_battlefield_incarnation {
            if let Some(proposal) = cx.engine.proposed_object_counter_placement(
                controller,
                explorer.object_id,
                [(CounterKind::PlusOnePlusOne, 1)],
                super::super::continuous::CounterPlacementOrigin::Effect,
            ) {
                let receipts = cx.engine.begin_counter_placement_batch(
                    vec![proposal],
                    ParkedStackResolution::dedicated(cx.top.clone()),
                    crate::state::CounterPlacementCompletion::Explore {
                        controller,
                        explorer,
                        revealed: None,
                        spell_label: cx.spell_label.to_owned(),
                    },
                    cx.events,
                )?;
                let Some(receipts) = receipts else {
                    return Ok(EffectOutcome::Suspended);
                };
                cx.effect_result.record_counter_placements(receipts);
            }
        }
        cx.events.push(ev_log(format!(
            "P{controller} explores with an empty library ({}).",
            cx.spell_label
        )));
        cx.engine
            .fire_triggers(&[GameEvent::Explored { object: explorer }], cx.events);
        return Ok(EffectOutcome::Continue);
    }

    let revealed_id = revealed_id.expect("checked above");
    let revealed_generation = cx
        .engine
        .state
        .zone_change_generation
        .get(&revealed_id)
        .copied()
        .unwrap_or(0);
    let revealed_owner = cx
        .engine
        .state
        .objects
        .get(&revealed_id)
        .map(|object| object.owner)
        .ok_or(EngineError::Illegal("Explore revealed card missing"))?;
    let revealed = TriggerObjectRef {
        object_id: revealed_id,
        zone_change_generation: revealed_generation,
        controller_at_event: controller,
    };
    let (_, candidate_names) = candidate_identities(cx.engine, &[revealed_id]);
    let revealed_name = candidate_names
        .first()
        .cloned()
        .unwrap_or_else(|| "a card".into());
    cx.events.push(ev_log(format!(
        "P{controller} reveals {revealed_name} while exploring ({}).",
        cx.spell_label
    )));

    if card_matches_type_filter(
        &cx.engine.state,
        cx.engine.registry,
        revealed_id,
        Some(&CardTypeFilter::Land),
    ) {
        cx.events.extend(super::super::reveals::reveal_cards(
            &cx.engine.state,
            cx.engine.registry,
            &[revealed_id],
            cx.top.id,
            cx.spell_label,
        ));
        move_object_to_zone(
            &mut cx.engine.state,
            cx.engine.registry,
            revealed_id,
            Zone::Hand,
            None,
        )?;
        cx.events.push(permanent_moved_event_with_library_position(
            &cx.engine.state,
            revealed_id,
            revealed_owner,
            rv1::permanent_moved::Destination::Hand,
            0,
        ));
        cx.events.push(ev_log(format!(
            "P{controller} puts {revealed_name} into their hand."
        )));
        cx.engine
            .fire_triggers(&[GameEvent::Explored { object: explorer }], cx.events);
        return Ok(EffectOutcome::Continue);
    }

    let mut stack = ParkedStackResolution::dedicated(cx.top.clone());
    stack.record_operation_completion(cx.resume_previous_result.cloned().unwrap_or_default());
    if explorer_is_current_battlefield_incarnation {
        if let Some(proposal) = cx.engine.proposed_object_counter_placement(
            controller,
            explorer.object_id,
            [(CounterKind::PlusOnePlusOne, 1)],
            super::super::continuous::CounterPlacementOrigin::Effect,
        ) {
            let receipts = cx.engine.begin_counter_placement_batch(
                vec![proposal],
                stack.clone(),
                crate::state::CounterPlacementCompletion::Explore {
                    controller,
                    explorer,
                    revealed: Some(revealed),
                    spell_label: cx.spell_label.to_owned(),
                },
                cx.events,
            )?;
            let Some(receipts) = receipts else {
                return Ok(EffectOutcome::Suspended);
            };
            stack.record_counter_placements(receipts.clone());
            cx.effect_result.record_counter_placements(receipts);
        }
    }
    cx.engine.park_explore_choice(
        stack,
        controller,
        explorer,
        revealed,
        cx.spell_label,
        cx.events,
    )?;
    Ok(EffectOutcome::Suspended)
}

impl GameEngine {
    pub(in crate::engine) fn park_explore_choice(
        &mut self,
        stack: ParkedStackResolution,
        controller: PlayerId,
        explorer: TriggerObjectRef,
        revealed: TriggerObjectRef,
        spell_label: &str,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let current_generation = self
            .state
            .zone_change_generation
            .get(&revealed.object_id)
            .copied()
            .unwrap_or(0);
        if current_generation != revealed.zone_change_generation
            || !self
                .state
                .objects
                .get(&revealed.object_id)
                .is_some_and(|object| object.zone == Zone::Library)
            || self
                .state
                .player_idx(controller)
                .and_then(|index| self.state.players[index].library.front().copied())
                != Some(revealed.object_id)
        {
            return Err(EngineError::Illegal(
                "Explore revealed card is no longer on top of the library",
            ));
        }
        let (candidate_card_ids, candidate_names) =
            candidate_identities(self, &[revealed.object_id]);
        let revealed_name = candidate_names
            .first()
            .cloned()
            .unwrap_or_else(|| "a card".into());
        let prompt = format!(
            "{revealed_name} was revealed while exploring. Click it to put it into your graveyard, or submit without selecting it to leave it on top of your library."
        );
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 0,
                    accepted_permanent_selections: Vec::new(),
                    candidate_token_identities: Vec::new(),
                    candidate_player_ids: Vec::new(),
                    deciding_player_id: controller,
                    source_object_id: stack.item.id,
                    prompt_text: prompt.clone(),
                    choice_kind: rv1::ChoiceKind::LibraryLook as i32,
                    candidate_object_ids: vec![revealed.object_id],
                    candidate_card_ids,
                    candidate_names,
                    min: 0,
                    max: 1,
                    ordered: false,
                    unique_names: false,
                    candidate_server_card_ids: Vec::new(),
                    candidate_selectable: vec![true],
                    public_reveal: super::super::reveals::reveal_choice(
                        &self.state,
                        self.registry,
                        &[revealed.object_id],
                        stack.item.id,
                        spell_label,
                    ),
                    candidate_source_zones: Vec::new(),
                    ..Default::default()
                },
            )),
        });
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            controller,
            PendingResolutionPresentation {
                source_object_id: stack.item.id,
                candidates: vec![revealed.object_id],
                min: 0,
                max: 1,
                ordered: false,
                unique_names: false,
                prompt,
                choice_kind: rv1::ChoiceKind::LibraryLook,
            },
            ResolutionContinuation::Explore {
                stack,
                explorer,
                revealed,
            },
        ));
        Ok(())
    }
}

/// CR 701.25 surveil and nonkeyword bounded looks share the same private choice contract. The
/// selected cohort goes to the graveyard; cards retained on top are ordered in a second step when
/// necessary.
pub(super) fn library_partition(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::LibraryPartition {
        count,
        top_min,
        top_max,
        kind,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let pending_kind = match kind {
        LibraryPartitionKind::Surveil => PendingLibraryPartitionKind::Surveil,
        LibraryPartitionKind::Look => PendingLibraryPartitionKind::Look,
    };
    begin_library_partition(cx, cx.controller, count, top_min, top_max, pending_kind)
}

/// Resolve Thassa's Oracle's coupled library look and devotion win condition (WotC Theros Beyond
/// Death release notes; CR 608.2c). X is read once as the trigger resolves and carried through the
/// private choice continuation. The unchosen looked-at cohort is randomized onto the bottom;
/// cards that were not looked at retain their relative position above it.
pub(super) fn thassa_oracle(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let controller = cx.controller;
    let top = cx.top.clone();
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let Some(player_idx) = engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let devotion_x = super::super::characteristics::devotion_value(
        &engine.state,
        engine.registry,
        controller,
        tricerules_card_model::primitives::Color::Blue,
        None,
    );
    let library_len = engine.state.players[player_idx].library.len();
    let look_count = (devotion_x as usize).min(library_len);
    if look_count == 0 {
        if devotion_x as usize >= library_len {
            engine.state.outcome = Some(crate::state::GameOutcome::Winner(controller));
            return Ok(EffectOutcome::GameEnded);
        }
        return Ok(EffectOutcome::Continue);
    }

    let looked: Vec<ObjectId> = engine.state.players[player_idx]
        .library
        .iter()
        .take(look_count)
        .copied()
        .collect();
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &looked);
    let prompt = format!(
        "Look at the top {look_count} cards. Choose up to one to put on top; put the rest on the bottom in a random order."
    );
    events.push(ev_log(format!(
        "P{controller} looks at the top {look_count} cards for Thassa's Oracle."
    )));
    events.push(ev_log_private(
        format!("P{controller} looks at {}.", candidate_names.join(", ")),
        controller,
    ));
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: top.id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::LibraryLook as i32,
                candidate_object_ids: looked.clone(),
                candidate_card_ids,
                candidate_names,
                min: 0,
                max: 1,
                ordered: false,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable: vec![true; looked.len()],
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                ..Default::default()
            },
        )),
    });
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: top.id,
            candidates: looked.clone(),
            min: 0,
            max: 1,
            ordered: false,
            prompt,
            choice_kind: rv1::ChoiceKind::LibraryLook,
            unique_names: false,
        },
        ResolutionContinuation::LibraryLook {
            stack: ParkedStackResolution::dedicated(top),
            stage: PendingLibraryLookStage::ThassaOracle { devotion_x },
            candidates: super::super::library_choices::capture(engine, &looked),
        },
    ));
    Ok(EffectOutcome::Suspended)
}

fn begin_library_partition(
    cx: &mut EffectCx<'_>,
    player: PlayerId,
    count: u32,
    top_min: u32,
    top_max: Option<u32>,
    kind: PendingLibraryPartitionKind,
) -> Result<EffectOutcome, EngineError> {
    // Capture the full resolution cursor before borrowing the engine and event sink mutably.
    let stack = cx.parked_stack();
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let spell_label = cx.spell_label;

    let Some(idx) = engine.state.player_idx(player) else {
        return Ok(EffectOutcome::Continue);
    };
    // CR 701.22a and CR 609.3: scrying fewer cards than asked for is legal — look at as many as
    // there are.
    let candidates: Vec<ObjectId> = engine.state.players[idx]
        .library
        .iter()
        .take(count as usize)
        .copied()
        .collect();
    let n = candidates.len() as u32;
    if n == 0 {
        let verb = match kind {
            PendingLibraryPartitionKind::Scry => "scries",
            PendingLibraryPartitionKind::Surveil => "surveils",
            PendingLibraryPartitionKind::Look => "looks at",
        };
        events.push(ev_log(format!(
            "P{player} {verb} {count} with an empty library ({spell_label})."
        )));
        // CR 701.25d: the surveil event happens after the process is complete even when every
        // action was impossible because the library was empty.
        if kind == PendingLibraryPartitionKind::Surveil {
            engine.fire_triggers(&[GameEvent::Surveilled { player }], events);
        }
        return Ok(EffectOutcome::Continue);
    }

    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &candidates);
    let candidate_generations = candidates
        .iter()
        .map(|object_id| {
            (
                *object_id,
                engine
                    .state
                    .zone_change_generation
                    .get(object_id)
                    .copied()
                    .unwrap_or(0),
            )
        })
        .collect::<Vec<_>>();
    let effective_top_min = top_min.min(n);
    let effective_top_max = top_max.unwrap_or(n).min(n);
    let destination_min = n - effective_top_max;
    let destination_max = n - effective_top_min;
    if destination_max == 0 {
        // "Look at the top N cards, then put them back in any order" (Sensei's Divining Top,
        // Index): no card may leave the top, so the only decision is their order. Skip the
        // empty destination question and ask for the order directly; one card needs no answer.
        return begin_library_partition_order_only(
            engine,
            events,
            stack,
            player,
            spell_label,
            candidates,
            candidate_generations,
            kind,
        );
    }
    let (prompt, choice_kind, candidate_selectable) = match kind {
        PendingLibraryPartitionKind::Scry => (
            format!(
                "Scry {n}: click any number of cards to put on the bottom of your library — they \
                 go down in the order you click them, so the last one ends up bottom-most. The \
                 rest stay on top."
            ),
            custom::ChoiceKind::LibraryTop,
            Vec::new(),
        ),
        PendingLibraryPartitionKind::Surveil => (
            format!(
                "Surveil {n}: click any number of cards to put into your graveyard — the last one \
                 you click becomes the top card of your graveyard. The rest stay on top of your \
                 library."
            ),
            custom::ChoiceKind::LibraryLook,
            vec![true; n as usize],
        ),
        PendingLibraryPartitionKind::Look => (
            format!(
                "Look at the top {n} cards: click between {destination_min} and {destination_max} \
                 cards to put into your graveyard — the last one you click becomes the top card \
                 of your graveyard. The rest stay on top of your library."
            ),
            custom::ChoiceKind::LibraryLook,
            vec![true; n as usize],
        ),
    };
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: player,
                source_object_id: top.id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                candidate_names: candidate_names.clone(),
                min: destination_min,
                max: destination_max,
                ordered: true,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable,
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                ..Default::default()
            },
        )),
    });
    let verb = match kind {
        PendingLibraryPartitionKind::Scry => "scries",
        PendingLibraryPartitionKind::Surveil => "surveils",
        PendingLibraryPartitionKind::Look => "looks at",
    };
    // The count is public knowledge; the identities are not.
    events.push(ev_log(format!("P{player} {verb} {n} ({spell_label}).")));
    events.push(ev_log_private(
        format!("P{player} looks at {}.", candidate_names.join(", ")),
        player,
    ));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        player,
        PendingResolutionPresentation {
            source_object_id: top.id,
            candidates: candidates.clone(),
            min: destination_min,
            max: destination_max,
            ordered: true,
            unique_names: false,
            prompt,
            choice_kind,
        },
        ResolutionContinuation::LibraryPartition {
            stack,
            looked_at: candidates,
            candidate_generations,
            stage: PendingLibraryPartitionStage::ChooseDestination,
            kind,
        },
    ));
    Ok(EffectOutcome::Suspended)
}

/// The ordering-only form of a top-library partition whose bounds keep every looked-at card on
/// top. It parks directly in the shared ordering stage, so the answer and its stale-cohort checks
/// are the same as the second interrupt of any other partition.
#[allow(clippy::too_many_arguments)]
fn begin_library_partition_order_only(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    stack: ParkedStackResolution,
    player: PlayerId,
    spell_label: &str,
    candidates: Vec<ObjectId>,
    candidate_generations: Vec<(ObjectId, u64)>,
    kind: PendingLibraryPartitionKind,
) -> Result<EffectOutcome, EngineError> {
    let n = candidates.len() as u32;
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &candidates);
    events.push(ev_log(format!("P{player} looks at {n} ({spell_label}).")));
    events.push(ev_log_private(
        format!("P{player} looks at {}.", candidate_names.join(", ")),
        player,
    ));
    if n < 2 {
        return Ok(EffectOutcome::Continue);
    }
    let prompt = format!(
        "Look at the top {n} cards and put them back in any order: click all {n} in order — the \
         last one you click is the next card you draw."
    );
    let choice_kind = rv1::ChoiceKind::LibraryLook;
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                deciding_player_id: player,
                source_object_id: stack.item.id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                candidate_names,
                min: n,
                max: n,
                ordered: true,
                candidate_selectable: vec![true; n as usize],
                ..Default::default()
            },
        )),
    });
    let source_object_id = stack.item.id;
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        player,
        PendingResolutionPresentation {
            source_object_id,
            candidates: candidates.clone(),
            min: n,
            max: n,
            ordered: true,
            unique_names: false,
            prompt,
            choice_kind,
        },
        ResolutionContinuation::LibraryPartition {
            stack,
            looked_at: candidates,
            candidate_generations,
            stage: PendingLibraryPartitionStage::OrderTop,
            kind,
        },
    ));
    Ok(EffectOutcome::Suspended)
}

/// CR 701.62: look at the top two cards, manifest one, and put the other into the graveyard.
/// The two-card branch parks behind the existing private library image picker; short libraries
/// complete deterministically without asking a meaningless question.
pub(super) fn manifest_dread(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let program_stack = cx.program_state.as_ref().map(|_| cx.parked_stack());
    let engine = &mut *cx.engine;
    let controller = cx.controller;
    let Some(player_idx) = engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let candidates: Vec<ObjectId> = engine.state.players[player_idx]
        .library
        .iter()
        .take(2)
        .copied()
        .collect();
    let library_refs = candidates
        .iter()
        .enumerate()
        .map(|(position, &object_id)| ManifestDreadLibraryRef {
            object_id,
            zone_change_generation: engine
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            library_position: position as u32,
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        cx.events.push(ev_log(format!(
            "P{controller} manifests dread with an empty library ({}).",
            cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    }
    if candidates.len() == 1 {
        let object_id = candidates[0];
        let library_position = 0;
        engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("library object")
            .face_down = true;
        match engine.begin_battlefield_entry(
            cx.top.clone(),
            BattlefieldEntryEvent::new(object_id, controller, engine.player_life_snapshot()),
            BattlefieldEntryCompletion::ManifestDread {
                owner: controller,
                library_refs: library_refs.clone(),
            },
            cx.events,
        )? {
            super::super::replacement::BattlefieldEntryProgress::Parked => {
                if let Some(stack) = program_stack.as_ref() {
                    engine.transfer_entry_choice_resume(stack);
                }
                return Ok(EffectOutcome::Suspended);
            }
            super::super::replacement::BattlefieldEntryProgress::Skipped(entry) => {
                engine.restore_skipped_battlefield_entry(&entry)?;
                if let Some(object) = engine.state.objects.get_mut(&entry.object_id) {
                    object.face_down = false;
                }
                let owner = engine
                    .state
                    .objects
                    .get(&object_id)
                    .map(|object| object.owner)
                    .ok_or(EngineError::Illegal("manifested card is missing"))?;
                move_object_to_zone(
                    &mut engine.state,
                    engine.registry,
                    object_id,
                    Zone::Graveyard,
                    None,
                )?;
                cx.events.push(permanent_moved_event_with_library_position(
                    &engine.state,
                    object_id,
                    owner,
                    rv1::permanent_moved::Destination::Graveyard,
                    library_position,
                ));
                return Ok(EffectOutcome::Continue);
            }
            super::super::replacement::BattlefieldEntryProgress::Ready(entry) => {
                let entry = *entry;
                engine.commit_battlefield_entry(entry, None, cx.events)?;
                cx.events.push(permanent_moved_event_with_library_position(
                    &engine.state,
                    object_id,
                    controller,
                    rv1::permanent_moved::Destination::Battlefield,
                    0,
                ));
                cx.events
                    .push(ev_log(format!("P{controller} manifests dread.")));
                cx.effect_result
                    .set(crate::state::ProgramValue::ManifestedPermanent(
                        (vec![TriggerObjectRef {
                            object_id,
                            zone_change_generation: engine
                                .state
                                .zone_change_generation
                                .get(&object_id)
                                .copied()
                                .unwrap_or(0),
                            controller_at_event: controller,
                        }])
                        .into_iter()
                        .next(),
                    ));
                return Ok(EffectOutcome::Continue);
            }
        }
    }

    let candidate_ids = library_refs
        .iter()
        .map(|reference| reference.object_id)
        .collect::<Vec<_>>();
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &candidate_ids);
    let prompt =
        "Choose one of the top two cards to manifest. The other will be put into your graveyard."
            .to_string();
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: custom::ChoiceKind::ManifestDread as i32,
                candidate_object_ids: candidate_ids.clone(),
                candidate_card_ids,
                candidate_names: candidate_names.clone(),
                min: 1,
                max: 1,
                ordered: false,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable: Vec::new(),
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(format!(
        "P{controller} looks at the top two cards to manifest dread ({}).",
        cx.spell_label
    )));
    cx.events.push(ev_log_private(
        format!("P{controller} looks at {}.", candidate_names.join(", ")),
        controller,
    ));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates: candidate_ids,
            min: 1,
            max: 1,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: custom::ChoiceKind::ManifestDread,
        },
        ResolutionContinuation::ManifestDread {
            stack: program_stack
                .unwrap_or_else(|| ParkedStackResolution::dedicated(cx.top.clone())),
            looked_at: library_refs,
        },
    ));
    Ok(EffectOutcome::Suspended)
}

fn library_look_candidates(
    cx: &mut EffectCx<'_>,
    count: u32,
    filter: Option<&ZoneCardFilter>,
) -> Option<(Vec<ObjectId>, Vec<bool>)> {
    let engine = &*cx.engine;
    let controller = cx.controller;
    let idx = engine.state.player_idx(controller)?;
    let looked: Vec<ObjectId> = engine.state.players[idx]
        .library
        .iter()
        .take(count as usize)
        .copied()
        .collect();
    if looked.is_empty() {
        cx.events.push(ev_log(format!(
            "P{controller} looks at an empty library ({}).",
            cx.spell_label
        )));
        return None;
    }

    let selectable: Vec<bool> = looked
        .iter()
        .map(|&oid| zone_card_matches_filter(&engine.state, engine.registry, oid, filter))
        .collect();
    Some((looked, selectable))
}

pub(super) fn publish_library_look(
    cx: &mut EffectCx<'_>,
    looked: &[ObjectId],
    selectable: Vec<bool>,
    min: u32,
    max: u32,
    prompt: String,
) -> PendingResolutionPresentation {
    let controller = cx.controller;
    let legal: Vec<ObjectId> = looked
        .iter()
        .copied()
        .zip(&selectable)
        .filter_map(|(oid, selectable)| selectable.then_some(oid))
        .collect();
    let (candidate_card_ids, candidate_names) = candidate_identities(cx.engine, looked);
    let n = looked.len() as u32;
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: custom::ChoiceKind::LibraryLook as i32,
                candidate_object_ids: looked.to_vec(),
                candidate_card_ids,
                candidate_names: candidate_names.clone(),
                min,
                max,
                ordered: false,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable: selectable,
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(format!(
        "P{controller} looks at the top {n} cards of their library ({}).",
        cx.spell_label
    )));
    cx.events.push(ev_log_private(
        format!("P{controller} looks at {}.", candidate_names.join(", ")),
        controller,
    ));
    PendingResolutionPresentation {
        source_object_id: cx.top.id,
        candidates: legal,
        min,
        max,
        ordered: false,
        unique_names: false,
        prompt,
        choice_kind: custom::ChoiceKind::LibraryLook,
    }
}

/// Look at a bounded library prefix, privately acknowledge every looked card, and offer eligible
/// permanents for the existing simultaneous library-origin entry path.
pub(super) fn look_choose_battlefield(
    cx: &mut EffectCx<'_>,
    count: u32,
    card_type: tricerules_card_model::primitives::CardTypeFilter,
    max_selected: u32,
    remainder: LibraryLookRemainderPolicy,
    reveal: bool,
) -> Result<EffectOutcome, EngineError> {
    let filter = ZoneCardFilter {
        card_type: Some(card_type),
        ..Default::default()
    };
    let Some((looked, selectable)) = library_look_candidates(cx, count, Some(&filter)) else {
        return Ok(EffectOutcome::Continue);
    };
    let min = 0;
    let max = (selectable.iter().filter(|&&eligible| eligible).count() as u32).min(max_selected);
    // Wording must not disclose the hidden card's type to waiting recipients.
    let look_phrase = if count == 1 {
        "the top card".to_string()
    } else {
        format!("the top {count} cards")
    };
    let noun = card_type.noun();
    let noun = if max_selected == 1 {
        noun.to_string()
    } else {
        format!("{noun}s")
    };
    let remainder_text = match remainder {
        LibraryLookRemainderPolicy::Hand if count == 1 => {
            " If you don't, put the card into your hand."
        }
        LibraryLookRemainderPolicy::Hand => " Put the rest into your hand.",
        LibraryLookRemainderPolicy::KeepPosition | LibraryLookRemainderPolicy::RandomBottom => "",
    };
    let prompt = format!(
        "Look at {look_phrase}. You may put up to {max_selected} {noun} onto the battlefield.{remainder_text}"
    );
    let presentation = publish_library_look(cx, &looked, selectable, min, max, prompt);
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        cx.controller,
        presentation,
        ResolutionContinuation::LibraryLook {
            stack: cx.parked_stack(),
            candidates: super::super::library_choices::capture(cx.engine, &looked),
            stage: PendingLibraryLookStage::ChooseBattlefield {
                filter: card_type,
                max_selected,
                remainder,
                reveal,
            },
        },
    ));
    Ok(EffectOutcome::Suspended)
}

/// Look at a bounded top-library cohort, publishing every card image while letting the
/// controller choose matching cards to hand. Eligibility stays engine-authored.
pub(super) fn look_choose_to_hand(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::LookChooseToHand {
        count,
        filter,
        bottom_order,
        min,
        max,
        reveal,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    if count == 0 {
        return Ok(EffectOutcome::Continue);
    }
    let parked_stack = cx.parked_stack();
    let Some((looked, selectable)) = library_look_candidates(cx, count, filter.as_ref()) else {
        return Ok(EffectOutcome::Continue);
    };
    let n = looked.len() as u32;
    let legal_count = selectable.iter().filter(|&&eligible| eligible).count() as u32;
    let min = min.min(legal_count);
    let max = max.min(legal_count);
    let selection = if min == max {
        format!("exactly {min}")
    } else {
        format!("{min} to {max}")
    };
    let reveal_text = if reveal { "reveal and " } else { "" };
    let prompt = format!("Look at the top {n} cards. Choose {selection} matching cards to {reveal_text}put into your hand.");
    let presentation = publish_library_look(cx, &looked, selectable, min, max, prompt);
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        cx.controller,
        presentation,
        ResolutionContinuation::LibraryLook {
            stack: parked_stack,
            candidates: super::super::library_choices::capture(cx.engine, &looked),
            stage: PendingLibraryLookStage::ChooseToHand {
                looked_at: looked,
                remainder: crate::state::PendingHandLookRemainderDisposition::Bottom(bottom_order),
                reveal,
            },
        },
    ));
    Ok(EffectOutcome::Suspended)
}

/// Look privately at exactly the top card and offer to move it to the printed destination.
pub(super) fn look_top_card_may_move(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::LookTopCardMayMove {
        filter,
        destination,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let parked_stack = cx.parked_stack();
    let engine = &mut *cx.engine;
    let controller = cx.controller;
    let Some(idx) = engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(top) = engine.state.players[idx].library.front().copied() else {
        cx.events.push(ev_log(format!(
            "P{controller} looks at an empty library ({}).",
            cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    };

    let looked = vec![top];
    let selectable = zone_card_matches_filter(&engine.state, engine.registry, top, filter.as_ref());
    let legal = selectable.then_some(top).into_iter().collect::<Vec<_>>();
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &looked);
    let max = if selectable { 1 } else { 0 };
    let prompt = if selectable {
        match destination {
            LookedTopCardDestination::RevealedToHand => {
                "Look at the top card. You may reveal it and put it into your hand."
            }
            LookedTopCardDestination::Exile => "Look at the top card. You may exile it.",
        }
        .to_string()
    } else {
        "Look at the top card.".to_string()
    };
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: custom::ChoiceKind::LibraryLook as i32,
                candidate_object_ids: looked.clone(),
                candidate_card_ids,
                candidate_names: candidate_names.clone(),
                min: 0,
                max,
                ordered: false,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable: vec![selectable],
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(format!(
        "P{controller} privately looks at the top card of their library ({}).",
        cx.spell_label
    )));
    cx.events.push(ev_log_private(
        format!("P{controller} looks at {}.", candidate_names.join(", ")),
        controller,
    ));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates: legal,
            min: 0,
            max,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: custom::ChoiceKind::LibraryLook,
        },
        ResolutionContinuation::LibraryLook {
            stack: parked_stack,
            candidates: super::super::library_choices::capture(engine, &looked),
            stage: PendingLibraryLookStage::ChooseToHand {
                looked_at: looked,
                remainder: crate::state::PendingHandLookRemainderDisposition::KeepPosition {
                    filter,
                    destination,
                },
                reveal: destination == LookedTopCardDestination::RevealedToHand,
            },
        },
    ));
    Ok(EffectOutcome::Suspended)
}

/// CR 702.75a / 406.3: perform one bounded Hideaway look, select a card to exile face down,
/// bind that exact exile generation to the source-incarnation pair, and randomly bottom the rest.
pub(super) fn hideaway(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Hideaway {
        count,
        linked_exile_id,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let producer_ability_id = cx
        .top
        .triggered_ability
        .as_ref()
        .map(|ability| ability.ability_id.clone())
        .ok_or(EngineError::Illegal(
            "Hideaway requires a triggered-ability source",
        ))?;
    let linked_exile_key =
        linked_exile_key(cx.engine, cx.top, linked_exile_id, producer_ability_id)?;
    let controller = cx.controller;
    let Some(player_index) = cx.engine.state.player_idx(controller) else {
        return Ok(EffectOutcome::Continue);
    };
    let looked_at = cx.engine.state.players[player_index]
        .library
        .iter()
        .take(count as usize)
        .copied()
        .collect::<Vec<_>>();
    if looked_at.is_empty() {
        cx.events.push(ev_log(format!(
            "P{controller} looks at an empty library ({}).",
            cx.spell_label
        )));
        return Ok(EffectOutcome::Continue);
    }

    let (candidate_card_ids, candidate_names) = candidate_identities(cx.engine, &looked_at);
    let looked_count = looked_at.len() as u32;
    let prompt = format!(
        "Look at the top {looked_count} cards. Exile one face down and put the rest on the bottom in a random order."
    );
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: custom::ChoiceKind::LibraryLook as i32,
                candidate_object_ids: looked_at.clone(),
                candidate_card_ids,
                candidate_names: candidate_names.clone(),
                min: 1,
                max: 1,
                ordered: false,
                unique_names: false,
                candidate_server_card_ids: Vec::new(),
                candidate_selectable: vec![true; looked_at.len()],
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                ..Default::default()
            },
        )),
    });
    cx.events.push(ev_log(format!(
        "P{controller} looks at the top {looked_count} cards of their library ({}) and exiles one face down.",
        cx.spell_label
    )));
    cx.events.push(ev_log_private(
        format!("P{controller} looks at {}.", candidate_names.join(", ")),
        controller,
    ));
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates: looked_at.clone(),
            min: 1,
            max: 1,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: custom::ChoiceKind::LibraryLook,
        },
        ResolutionContinuation::LibraryLook {
            stack: ParkedStackResolution::dedicated(cx.top.clone()),
            candidates: crate::engine::library_choices::capture(cx.engine, &looked_at),
            stage: PendingLibraryLookStage::Hideaway {
                looked_at,
                linked_exile_key,
            },
        },
    ));
    Ok(EffectOutcome::Suspended)
}

pub(in crate::engine) fn search_zone_combinations(
    available: &[CardSearchZone],
) -> Vec<Vec<CardSearchZone>> {
    let mut combinations = Vec::new();
    for size in 1..=available.len() {
        for mask in 1usize..(1usize << available.len()) {
            if mask.count_ones() as usize == size {
                combinations.push(
                    available
                        .iter()
                        .enumerate()
                        .filter_map(|(index, zone)| ((mask & (1 << index)) != 0).then_some(*zone))
                        .collect(),
                );
            }
        }
    }
    combinations
}

fn search_zone_label(zone: CardSearchZone) -> &'static str {
    match zone {
        CardSearchZone::Hand => "Hand",
        CardSearchZone::Graveyard => "Graveyard",
        CardSearchZone::Library => "Library",
    }
}

fn search_zone_proto(zone: CardSearchZone) -> i32 {
    match zone {
        CardSearchZone::Hand => rv1::ChoiceCandidateSourceZone::Hand as i32,
        CardSearchZone::Graveyard => rv1::ChoiceCandidateSourceZone::Graveyard as i32,
        CardSearchZone::Library => rv1::ChoiceCandidateSourceZone::Library as i32,
    }
}

fn searched_land_types(engine: &GameEngine, oid: ObjectId) -> Vec<String> {
    engine.characteristics(oid).map_or_else(Vec::new, |value| {
        value
            .types
            .into_iter()
            .filter(|subtype| super::super::characteristics::is_land_subtype(subtype))
            .collect()
    })
}

pub(in crate::engine) fn search_selection_constraint_holds(
    engine: &GameEngine,
    selected: &[ObjectId],
    constraint: Option<tricerules_card_model::primitives::SearchSelectionConstraint>,
) -> bool {
    match constraint {
        None => true,
        Some(tricerules_card_model::primitives::SearchSelectionConstraint::SharedLandType) => {
            if selected.len() <= 1 {
                return true;
            }
            selected.len() == 2
                && searched_land_types(engine, selected[0])
                    .iter()
                    .any(|subtype| searched_land_types(engine, selected[1]).contains(subtype))
        }
        Some(tricerules_card_model::primitives::SearchSelectionConstraint::DifferentNames) => {
            let mut names = HashSet::new();
            selected.iter().all(|object_id| {
                let Some(object) = engine.state.objects.get(object_id) else {
                    return false;
                };
                let card_names = engine
                    .registry
                    .get(&object.card_id)
                    .map(|definition| {
                        definition
                            .names_outside_stack()
                            .into_iter()
                            .map(str::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_else(|| vec![object.card_id.clone()]);
                if card_names.is_empty() || card_names.iter().any(|name| names.contains(name)) {
                    return false;
                }
                names.extend(card_names);
                true
            })
        }
    }
}

fn shared_land_search_alternatives(
    engine: &GameEngine,
    candidates: &[ObjectId],
    constraint: Option<tricerules_card_model::primitives::SearchSelectionConstraint>,
) -> Vec<rv1::ResolutionSelectionAlternative> {
    if !matches!(
        constraint,
        Some(tricerules_card_model::primitives::SearchSelectionConstraint::SharedLandType)
    ) || candidates.is_empty()
    {
        return Vec::new();
    }
    let mut groups: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for (index, &oid) in candidates.iter().enumerate() {
        for subtype in searched_land_types(engine, oid) {
            let group = groups.entry(subtype).or_default();
            if !group.contains(&(index as u32)) {
                group.push(index as u32);
            }
        }
    }
    let mut alternatives = vec![rv1::ResolutionSelectionAlternative {
        count: 1,
        candidate_indices: (0..candidates.len() as u32).collect(),
    }];
    for candidate_indices in groups.into_values().filter(|group| group.len() >= 2) {
        // Distinct land types can describe the same physical candidate set.
        if !alternatives.iter().any(|alternative| {
            alternative.count == 2 && alternative.candidate_indices == candidate_indices
        }) {
            alternatives.push(rv1::ResolutionSelectionAlternative {
                count: 2,
                candidate_indices,
            });
        }
    }
    alternatives
}

pub(in crate::engine) struct ZoneSearchRequest {
    pub count: u32,
    pub selection_bounds: Option<tricerules_card_model::primitives::SearchSelectionBounds>,
    pub filter: Option<ZoneCardFilter>,
    pub selection_constraint: Option<tricerules_card_model::primitives::SearchSelectionConstraint>,
    pub slots: Vec<SearchSelectionSlot>,
    pub zones: Vec<CardSearchZone>,
    pub destination: SearchDestination,
    pub conditional_destination: Option<ConditionalSearchDestination>,
    pub shuffle: bool,
    pub reveal: bool,
    pub stack: ParkedStackResolution,
}

pub(in crate::engine) struct SearchRequest {
    pub count: u32,
    pub selection_bounds: Option<tricerules_card_model::primitives::SearchSelectionBounds>,
    pub filter: Option<ZoneCardFilter>,
    pub selection_constraint: Option<tricerules_card_model::primitives::SearchSelectionConstraint>,
    pub slots: Vec<SearchSelectionSlot>,
    pub zones: SearchZoneSelection,
    pub destination: SearchDestination,
    pub conditional_destination: Option<ConditionalSearchDestination>,
    pub shuffle: bool,
    /// An optional search that has become forbidden is not chosen and owes no shuffle.
    pub shuffle_if_blocked: bool,
    pub reveal: bool,
    pub stack: ParkedStackResolution,
}

pub(in crate::engine) enum SearchRequestOutcome {
    Parked,
    Completed(Box<OperationResults>),
}

fn permitted_search_zones(
    engine: &GameEngine,
    top: &StackItem,
    searcher: PlayerId,
    zones: &SearchZoneSelection,
) -> (SearchZoneSelection, bool) {
    if !engine.prohibits_own_library_search(top.controller, searcher) {
        return (zones.clone(), false);
    }
    let (available, is_choice) = match zones {
        SearchZoneSelection::Fixed(zones) => (zones, false),
        SearchZoneSelection::PlayerChoice(zones) => (zones, true),
    };
    let removed_library = available.contains(&CardSearchZone::Library);
    let remaining = available
        .iter()
        .copied()
        .filter(|zone| *zone != CardSearchZone::Library)
        .collect();
    (
        if is_choice {
            SearchZoneSelection::PlayerChoice(remaining)
        } else {
            SearchZoneSelection::Fixed(remaining)
        },
        removed_library,
    )
}

fn search_zones_are_empty(zones: &SearchZoneSelection) -> bool {
    match zones {
        SearchZoneSelection::Fixed(zones) | SearchZoneSelection::PlayerChoice(zones) => {
            zones.is_empty()
        }
    }
}

fn complete_prohibited_search(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    searcher: PlayerId,
    destination: SearchDestination,
    shuffle: bool,
) -> OperationResults {
    if shuffle {
        crate::engine::shuffle_player_library_for_current_command(&mut engine.state, searcher);
        events.push(ev_log(format!("P{searcher} shuffles their library.")));
    }
    match destination {
        SearchDestination::KeepInLibrary => {
            OperationResults::from_value(ProgramValue::FoundLibraryCohort(Vec::new()))
        }
        SearchDestination::Battlefield { .. } => {
            OperationResults::from_value(ProgramValue::PermanentSelection(Vec::new()))
        }
        _ => OperationResults::default(),
    }
}

/// The admitted resultless Program searches use their controller as searcher. Only a
/// single direct search is checked; compound or cost-bearing branches keep their own rules.
pub(super) fn direct_program_search_is_selectable(
    engine: &GameEngine,
    top: &StackItem,
    effect: &SpellEffectKind,
) -> bool {
    let SpellEffectKind::SearchLibrary {
        who: PlayerRecipient::Controller,
        zones,
        ..
    } = effect
    else {
        return true;
    };
    let (allowed, removed_library) = permitted_search_zones(engine, top, top.controller, zones);
    !removed_library || !search_zones_are_empty(&allowed)
}

pub(in crate::engine) fn park_zone_search_choice(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    top: &StackItem,
    searcher: PlayerId,
    request: ZoneSearchRequest,
) -> Result<(), EngineError> {
    let ZoneSearchRequest {
        count,
        selection_bounds,
        filter,
        selection_constraint,
        slots,
        zones,
        destination,
        conditional_destination,
        shuffle,
        reveal,
        mut stack,
    } = request;
    let idx = engine
        .state
        .player_idx(searcher)
        .ok_or(EngineError::UnknownPlayer(searcher))?;
    let heterogeneous = !slots.is_empty();
    let mut candidates = Vec::new();
    let mut candidate_zones = Vec::new();
    for zone in &zones {
        let cohort: Vec<ObjectId> = match zone {
            CardSearchZone::Hand => engine.state.players[idx].hand.clone(),
            CardSearchZone::Graveyard => engine.state.players[idx].graveyard.clone(),
            CardSearchZone::Library => engine.state.players[idx].library.iter().copied().collect(),
        };
        for oid in cohort.into_iter().filter(|oid| {
            if heterogeneous {
                slots.iter().any(|slot| {
                    zone_card_matches_filter(
                        &engine.state,
                        engine.registry,
                        *oid,
                        Some(&slot.filter),
                    )
                })
            } else {
                zone_card_matches_filter(&engine.state, engine.registry, *oid, filter.as_ref())
            }
        }) {
            candidates.push(oid);
            candidate_zones.push(search_zone_proto(*zone));
        }
    }
    let public_graveyard_match = candidates
        .iter()
        .zip(&candidate_zones)
        .any(|(_, zone)| *zone == rv1::ChoiceCandidateSourceZone::Graveyard as i32);
    let bounded_min = selection_bounds.map(|bounds| bounds.min.min(candidates.len() as u32));
    let min = if let Some(min) = bounded_min {
        min
    } else if destination == SearchDestination::KeepInLibrary || heterogeneous {
        0
    } else if public_graveyard_match || (filter.is_none() && !candidates.is_empty()) {
        count.min(candidates.len() as u32)
    } else {
        0
    };
    let zone_names = zones
        .iter()
        .map(|zone| search_zone_label(*zone))
        .collect::<Vec<_>>()
        .join(" / ");
    let max = if let Some(bounds) = selection_bounds {
        // Preserve authored capacity; candidate count can reveal hidden Library contents.
        bounds.max.min(count)
    } else if heterogeneous {
        slots.len() as u32
    } else {
        count
    };
    let ordered = matches!(destination, SearchDestination::BattlefieldTappedThenHand);
    let prompt = if selection_bounds.is_some() && min == max {
        format!("P{searcher}: search {zone_names} for exactly {min} matching card(s).")
    } else if selection_constraint
        == Some(tricerules_card_model::primitives::SearchSelectionConstraint::DifferentNames)
    {
        format!("P{searcher}: search {zone_names} for up to {max} cards with different names.")
    } else if selection_constraint.is_some() {
        format!("P{searcher}: search your library for up to two basic land cards. If you choose two, they must share a land type.")
    } else if ordered {
        format!(
            "P{searcher}: search {zone_names} for up to {max} matching card(s). Choose them in order: the first enters the battlefield tapped, and any remaining chosen card goes into your hand."
        )
    } else {
        format!("P{searcher}: search {zone_names} for up to {max} matching card(s).")
    };
    let (candidate_card_ids, candidate_names) = candidate_identities(engine, &candidates);
    let multi_zone = zones.len() > 1 || zones.first() != Some(&CardSearchZone::Library);
    let choice_kind = if multi_zone {
        custom::ChoiceKind::ZoneSearch
    } else {
        custom::ChoiceKind::LibrarySearch
    };
    let selection_slots: Vec<rv1::ResolutionSelectionSlot> = slots
        .iter()
        .map(|slot| rv1::ResolutionSelectionSlot {
            label: slot.fallback_label(),
            candidate_indices: candidates
                .iter()
                .enumerate()
                .filter_map(|(index, oid)| {
                    zone_card_matches_filter(
                        &engine.state,
                        engine.registry,
                        *oid,
                        Some(&slot.filter),
                    )
                    .then_some(index as u32)
                })
                .collect(),
            presentation: stack_child_presentation_ref(
                engine.registry,
                &top.card_id,
                top.face_index,
                StackPresentationSource::for_stack(
                    engine
                        .state
                        .stack_presentations
                        .get(&top.id)
                        .and_then(|stack| stack.primary.as_ref()),
                    top.ability_text.is_none(),
                ),
                PresentationPathComponent::SearchSlot(slot.slot_id.clone()),
                &slot.presentation,
                slot.fallback_label(),
            ),
        })
        .collect();
    let selection_slot_candidates = selection_slots
        .iter()
        .map(|slot| {
            slot.candidate_indices
                .iter()
                .filter_map(|index| candidates.get(*index as usize).copied())
                .collect()
        })
        .collect();
    let candidate_generations = candidates
        .iter()
        .map(|oid| {
            (
                *oid,
                engine
                    .state
                    .zone_change_generation
                    .get(oid)
                    .copied()
                    .unwrap_or(0),
            )
        })
        .collect();
    let selection_alternatives =
        shared_land_search_alternatives(engine, &candidates, selection_constraint);
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: searcher,
                source_object_id: top.id,
                prompt_text: prompt.clone(),
                choice_kind: choice_kind as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                candidate_names,
                min,
                max,
                ordered,
                unique_names: selection_constraint
                    == Some(tricerules_card_model::primitives::SearchSelectionConstraint::DifferentNames),
                candidate_server_card_ids: Vec::new(),
                candidate_selectable: Vec::new(),
                public_reveal: None,
                candidate_source_zones: if multi_zone {
                    candidate_zones
                } else {
                    Vec::new()
                },
                selection_slots,
                selection_alternatives,
                ..Default::default()
            },
        )),
    });
    events.push(ev_log(prompt.clone()));
    stack.item = top.clone();
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        searcher,
        PendingResolutionPresentation {
            source_object_id: top.id,
            candidates,
            min,
            max,
            ordered,
            unique_names: selection_constraint
                == Some(
                    tricerules_card_model::primitives::SearchSelectionConstraint::DifferentNames,
                ),
            prompt,
            choice_kind,
        },
        ResolutionContinuation::SearchLibrary {
            stack,
            searcher,
            zones,
            filter,
            selection_constraint,
            candidate_generations,
            selection_slot_candidates,
            destination,
            conditional_destination,
            shuffle,
            reveal,
            commander_choice: None,
        },
    ));
    Ok(())
}

pub(in crate::engine) fn begin_search_request(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    top: &StackItem,
    searcher: PlayerId,
    request: SearchRequest,
) -> Result<SearchRequestOutcome, EngineError> {
    let SearchRequest {
        count,
        selection_bounds,
        filter,
        selection_constraint,
        slots,
        zones,
        destination,
        conditional_destination,
        shuffle,
        shuffle_if_blocked,
        reveal,
        stack,
    } = request;
    let (zones, removed_library) = permitted_search_zones(engine, top, searcher, &zones);
    if removed_library && search_zones_are_empty(&zones) {
        return Ok(SearchRequestOutcome::Completed(Box::new(
            complete_prohibited_search(
                engine,
                events,
                searcher,
                destination,
                shuffle && shuffle_if_blocked,
            ),
        )));
    }
    match zones {
        SearchZoneSelection::Fixed(zones) => {
            park_zone_search_choice(
                engine,
                events,
                top,
                searcher,
                ZoneSearchRequest {
                    count,
                    selection_bounds,
                    filter,
                    selection_constraint,
                    slots,
                    zones,
                    destination,
                    conditional_destination,
                    shuffle,
                    reveal,
                    stack,
                },
            )?;
            Ok(SearchRequestOutcome::Parked)
        }
        SearchZoneSelection::PlayerChoice(available_zones) => {
            if selection_constraint.is_some() || selection_bounds.is_some() {
                return Err(EngineError::Illegal(
                    "typed search bounds require a fixed library search",
                ));
            }
            let combinations = search_zone_combinations(&available_zones);
            let prompt = format!("P{searcher}: choose which zones to search.");
            let branches = combinations
                .iter()
                .enumerate()
                .map(|(index, zones)| rv1::ResolutionBranchOption {
                    branch_index: index as u32,
                    label: zones
                        .iter()
                        .map(|zone| search_zone_label(*zone))
                        .collect::<Vec<_>>()
                        .join(" + "),
                    cost_kind: rv1::ResolutionBranchCostKind::Unspecified as i32,
                    cost_text: String::new(),
                    selectable: true,
                    search_zones: zones.iter().map(|zone| search_zone_proto(*zone)).collect(),
                    presentation: None,
                })
                .collect();
            events.push(rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                    rv1::ResolutionChoiceRequired {
                        resolution_prompt_id: 0,
                        accepted_permanent_selections: Vec::new(),
                        candidate_token_identities: Vec::new(),
                        candidate_player_ids: Vec::new(),
                        deciding_player_id: searcher,
                        source_object_id: top.id,
                        prompt_text: prompt.clone(),
                        choice_kind: custom::ChoiceKind::ResolutionBranch as i32,
                        candidate_object_ids: Vec::new(),
                        candidate_card_ids: Vec::new(),
                        min: 1,
                        max: 1,
                        ordered: false,
                        candidate_names: Vec::new(),
                        candidate_server_card_ids: Vec::new(),
                        unique_names: false,
                        resolution_branches: branches,
                        candidate_selectable: Vec::new(),
                        public_reveal: None,
                        candidate_source_zones: Vec::new(),
                        ..Default::default()
                    },
                )),
            });
            events.push(ev_log(prompt.clone()));
            engine.state.pending_resolution = Some(PendingResolution::new_choice(
                searcher,
                PendingResolutionPresentation {
                    source_object_id: top.id,
                    candidates: Vec::new(),
                    min: 1,
                    max: 1,
                    ordered: false,
                    prompt,
                    choice_kind: custom::ChoiceKind::ResolutionBranch,
                    unique_names: false,
                },
                ResolutionContinuation::SearchZoneScope {
                    stack,
                    searcher,
                    count,
                    available_zones,
                    filter,
                    destination,
                    conditional_destination,
                    shuffle,
                    reveal,
                },
            ));
            Ok(SearchRequestOutcome::Parked)
        }
    }
}

pub(super) fn search_library(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::SearchLibrary {
        who,
        optional,
        filter,
        mana_value_x,
        selection_constraint,
        count,
        slots,
        zones,
        destination,
        conditional_destination,
        shuffle,
        reveal,
        selection_bounds,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if optional && selection_constraint.is_some() {
        return Err(EngineError::Illegal(
            "shared land constraint requires a mandatory search",
        ));
    }
    if optional && selection_bounds.is_some() {
        return Err(EngineError::Illegal(
            "typed retained library search cannot be optional",
        ));
    }
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    // The bound becomes part of the filter, so every later step of the search checks it.
    let filter = match mana_value_x {
        Some(comparison) => Some(
            filter
                .unwrap_or_default()
                .within_announced_x(comparison, cx.top.chosen_x),
        ),
        None => filter,
    };
    let slots = slots
        .into_iter()
        .filter(|slot| {
            slot.enabled_by_cast_cost
                .as_ref()
                .is_none_or(|condition| cx.top.cast_cost_condition_matches(condition))
        })
        .collect();
    let Some(searcher) = super::player_recipients(cx, who).into_iter().next() else {
        return Ok(EffectOutcome::Continue);
    };
    let parked_stack = cx.parked_stack();
    let resultless_program_search = cx
        .program_state
        .as_ref()
        .is_some_and(|program| program.in_flight.as_ref().is_some_and(Vec::is_empty));
    // A prohibition applies before the empty-library shortcut and before any optional or
    // private choice is offered. SearchLibrary's searcher also owns the searched zones.
    let (allowed_zones, removed_library) =
        permitted_search_zones(cx.engine, cx.top, searcher, &zones);
    if removed_library && search_zones_are_empty(&allowed_zones) {
        *cx.effect_result = complete_prohibited_search(
            cx.engine,
            cx.events,
            searcher,
            destination,
            shuffle && !optional,
        );
        return Ok(EffectOutcome::Continue);
    }
    if selection_bounds.is_some()
        && cx
            .engine
            .state
            .player_idx(searcher)
            .is_some_and(|index| cx.engine.state.players[index].library.is_empty())
    {
        cx.events
            .push(ev_log(format!("P{searcher} finds no card.")));
        let shuffled = resultless_program_search && shuffle;
        if shuffled {
            crate::engine::shuffle_player_library_for_current_command(
                &mut cx.engine.state,
                searcher,
            );
            cx.events
                .push(ev_log(format!("P{searcher} shuffles their library.")));
        }
        let program = cx.program_state.as_ref().map(|_| cx.top.id);
        cx.engine
            .observe_own_library_search(program, searcher, shuffled, cx.events);
        if !resultless_program_search {
            cx.effect_result
                .set(ProgramValue::FoundLibraryCohort(Vec::new()));
        }
        return Ok(EffectOutcome::Continue);
    }
    if optional {
        let prompt = format!("P{searcher}: search your library?");
        cx.events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 0,
                    accepted_permanent_selections: Vec::new(),
                    candidate_token_identities: Vec::new(),
                    candidate_player_ids: Vec::new(),
                    deciding_player_id: searcher,
                    source_object_id: cx.top.id,
                    prompt_text: prompt.clone(),
                    choice_kind: custom::ChoiceKind::ResolutionBranch as i32,
                    candidate_object_ids: Vec::new(),
                    candidate_card_ids: Vec::new(),
                    candidate_names: Vec::new(),
                    min: 0,
                    max: 1,
                    ordered: false,
                    unique_names: false,
                    candidate_server_card_ids: Vec::new(),
                    candidate_selectable: Vec::new(),
                    resolution_branches: vec![rv1::ResolutionBranchOption {
                        branch_index: 0,
                        label: "Search".into(),
                        cost_kind: rv1::ResolutionBranchCostKind::Unspecified as i32,
                        cost_text: String::new(),
                        selectable: true,
                        search_zones: Vec::new(),
                        presentation: None,
                    }],
                    public_reveal: None,
                    candidate_source_zones: Vec::new(),
                    ..Default::default()
                },
            )),
        });
        cx.events.push(ev_log(prompt.clone()));
        cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
            searcher,
            PendingResolutionPresentation {
                source_object_id: cx.top.id,
                candidates: Vec::new(),
                min: 0,
                max: 1,
                ordered: false,
                unique_names: false,
                prompt,
                choice_kind: custom::ChoiceKind::ResolutionBranch,
            },
            ResolutionContinuation::OptionalSearch {
                stack: parked_stack,
                searcher,
                count,
                filter,
                slots,
                zones,
                destination,
                conditional_destination,
                shuffle,
                reveal,
            },
        ));
        return Ok(EffectOutcome::Suspended);
    }
    let parked_stack = cx.parked_stack();
    let outcome = begin_search_request(
        cx.engine,
        cx.events,
        cx.top,
        searcher,
        SearchRequest {
            count,
            selection_bounds,
            filter,
            selection_constraint,
            slots,
            zones,
            destination,
            conditional_destination,
            shuffle,
            shuffle_if_blocked: true,
            reveal,
            stack: parked_stack,
        },
    )?;
    match outcome {
        SearchRequestOutcome::Parked => Ok(EffectOutcome::Suspended),
        SearchRequestOutcome::Completed(result) => {
            *cx.effect_result = *result;
            Ok(EffectOutcome::Continue)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ProgramFrame;

    fn synthetic_hidden_linked_program_fixture(
        face_down: bool,
    ) -> (
        GameEngine,
        StackItem,
        crate::state::LinkedExileKey,
        ObjectId,
    ) {
        const SOURCE_ID: &str = "linked_program_source";
        const HIDDEN_ID: &str = "linked_hidden_secret";
        const AURA_ID: &str = "linked_observer_aura";
        let source = r#"(
            id: "linked_program_source", name: "Linked Program Source",
            face_id: "linked_program_source", types: ["Artifact"],
            triggered_abilities: [(
                ability_id: "exile_cards", presentation: Fallback,
                trigger: WheneverPlayerDiscardsCard(player: Controller),
                effect: [Exile(subject: TriggerObject, linked_exile_id: Some("linked_cards"))],
            ), (
                ability_id: "exile_play_cards", presentation: Fallback,
                trigger: WheneverPlayerDiscardsCard(player: Controller),
                effect: [Exile(subject: TriggerObject, linked_exile_id: Some("linked_play_cards"))],
            ), (
                ability_id: "exile_departure_play_cards", presentation: Fallback,
                trigger: WheneverPlayerDiscardsCard(player: Controller),
                effect: [Exile(subject: TriggerObject, linked_exile_id: Some("linked_departure_play_cards"))],
            )],
            activated_abilities: [
                (
                    ability_id: "return_linked_card", presentation: Fallback,
                    source_zone: Battlefield, costs: [Tap], effect: [],
                    program: Some((body: (steps: [
                        (id: "choose", bind: ["chosen"], input: None, kind: Perform(
                            ChooseLinkedExiledCard(
                                producer_ability_id: "exile_cards",
                                linked_exile_id: "linked_cards",
                                filter: (card_type: Some(Creature)),
                                destination: OwnerGraveyard,
                                optional: false,
                            )
                        )),
                    ], yields: []), target_bindings: [])),
                ),
                (
                    ability_id: "play_linked_with_tail", presentation: Fallback,
                    source_zone: Battlefield, costs: [], effect: [],
                    program: Some((body: (steps: [
                        (id: "play_linked", kind: Perform(PlayLinkedExiledCard(
                            producer_ability_id: "exile_play_cards",
                            linked_exile_id: "linked_play_cards",
                            filter: None,
                            play_kind: Play,
                            return_source_to_owner_hand_if_cast: false,
                        ))),
                        (id: "tail_gain_life", kind: Perform(GainLife(who: Controller, amount: 3))),
                    ], yields: []), target_bindings: [])),
                ),
                (
                    ability_id: "play_linked_with_departure_tail", presentation: Fallback,
                    source_zone: Battlefield, costs: [], effect: [],
                    program: Some((body: (steps: [
                        (id: "play_linked", kind: Perform(PlayLinkedExiledCard(
                            producer_ability_id: "exile_departure_play_cards",
                            linked_exile_id: "linked_departure_play_cards",
                            filter: None,
                            play_kind: Play,
                            return_source_to_owner_hand_if_cast: false,
                        ))),
                        (id: "tail_lose_life", kind: Perform(LoseLife(
                            amount: Fixed(1), who: EachOpponent,
                        ))),
                    ], yields: []), target_bindings: [])),
                ),
            ],
        )"#;
        let hidden = r#"(
            id: "linked_hidden_secret", name: "Hidden Secret",
            face_id: "linked_hidden_secret", types: ["Creature"],
            power: Some(1), toughness: Some(1),
        )"#;
        let aura = r#"(
            id: "linked_observer_aura", name: "Linked Observer Aura",
            face_id: "linked_observer_aura", types: ["Enchantment", "Aura"],
            spell_effect: [AuraAttach(target: (kind: Creature))],
        )"#;
        let registry = Box::leak(Box::new(
            tricerules_card_model::CardRegistry::from_chunks_and_tokens(
                &[source, hidden, aura],
                &[],
            )
            .expect("synthetic linked Program registry"),
        ));
        let mut owner_deck = vec![HIDDEN_ID.into(); 8];
        owner_deck.push(AURA_ID.into());
        let mut source_owner_deck = vec![SOURCE_ID.into(); 8];
        source_owner_deck.push(HIDDEN_ID.into());
        let mut engine = GameEngine::new(
            registry,
            90_301,
            &[0, 1, 2],
            20,
            Some(vec![
                owner_deck,
                source_owner_deck,
                vec![HIDDEN_ID.into(); 8],
            ]),
            true,
        )
        .expect("synthetic linked Program engine");
        let source_object = *engine.state.players[1]
            .library
            .front()
            .expect("source in P1 library");
        let hidden_object = engine.state.players[0]
            .library
            .iter()
            .copied()
            .find(|object_id| engine.state.objects[object_id].card_id == HIDDEN_ID)
            .expect("hidden card in P0 library");
        let mut movement_events = Vec::new();
        engine
            .commit_observed_zone_move(
                source_object,
                Zone::Battlefield,
                Some(1),
                &mut movement_events,
            )
            .expect("move the linked Program source to the battlefield");
        engine
            .commit_observed_zone_move(hidden_object, Zone::Exile, None, &mut movement_events)
            .expect("move a candidate into Exile");
        engine
            .state
            .objects
            .get_mut(&hidden_object)
            .expect("hidden linked object")
            .face_down = face_down;
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source_object)
            .copied()
            .unwrap_or(0);
        let hidden_generation = engine
            .state
            .zone_change_generation
            .get(&hidden_object)
            .copied()
            .unwrap_or(0);
        let mut top =
            linked_exile_test_item(crate::state::LinkedExileOccurrence::NativeOrTokenBase);
        top.id = 90_302;
        top.controller = 1;
        top.card_id = SOURCE_ID.into();
        top.source_permanent_id = Some(source_object);
        top.source_owner = Some(1);
        top.source_zone_change = source_generation;
        top.ability_index = Some(0);
        let source_face = engine
            .registry
            .get(SOURCE_ID)
            .and_then(|definition| definition.face(0))
            .expect("source face");
        let activated_ability = source_face
            .activated_abilities
            .first()
            .expect("captured activated ability")
            .clone();
        let ability_definition = tricerules_card_model::AbilityDefinitionId {
            card_id: SOURCE_ID.into(),
            face_id: source_face.face_id.clone(),
            ability_path: vec![activated_ability.ability_id.clone()],
        };
        top.activated_ability = Some(activated_ability);
        top.activated_ability_occurrence = Some(crate::state::ActivatedAbilityOccurrence::Printed(
            ability_definition,
        ));
        top.is_triggered = false;
        let key = linked_exile_key(
            &engine,
            &top,
            tricerules_card_model::AbilityLinkId::new("linked_cards").unwrap(),
            tricerules_card_model::AbilityId::new("exile_cards").unwrap(),
        )
        .expect("exact linked producer/source incarnation");
        engine.state.linked_exile_records.insert(
            key.clone(),
            vec![crate::state::LinkedExiledObject {
                object_id: hidden_object,
                zone_change_generation: hidden_generation,
            }],
        );
        engine
            .state
            .hideaway_look_permissions
            .entry((key.clone(), hidden_object, hidden_generation))
            .or_default()
            .insert(1);
        engine.state.stack.push(top.clone());
        (engine, top, key, hidden_object)
    }

    fn synthetic_linked_program_run(engine: &GameEngine, top: &StackItem) -> ProgramRunState {
        let owner = top
            .ability_program_owner()
            .expect("captured activated Program owner");
        let mut run = engine
            .begin_program_run(top, vec![owner])
            .expect("initialize exact compiled Program slots");
        run.frames
            .last_mut()
            .expect("active compiled Program frame")
            .next_instruction = 1;
        run.in_flight = Some(vec![tricerules_card_model::primitives::ResultSlotId(0)]);
        run
    }

    fn open_synthetic_linked_program_choice(
        engine: &mut GameEngine,
        top: &StackItem,
    ) -> (EffectOutcome, Vec<rv1::RuledEvent>) {
        let program_state = synthetic_linked_program_run(engine, top);
        let operation = engine
            .current_program_perform(&program_state)
            .expect("resolve the exact compiled linked-choice operation");
        let previous_result = OperationResults::default();
        let mut effect_result = OperationResults::default();
        let mut events = Vec::new();
        let outcome = super::super::execute_leaf(
            &mut EffectCx {
                engine,
                events: &mut events,
                targets: &[],
                targets_by_role: &[],
                target_receipts: &[],
                target_role_group_indices: &[],
                top,
                controller: 1,
                affected_player: 1,
                spell_label: "synthetic linked Program",
                previous_effect_result: &previous_result,
                resume_previous_result: Some(&previous_result),
                effect_result: &mut effect_result,
                effect_index: 0,
                program_state: Some(program_state),
            },
            operation,
        )
        .expect("open the exact synthetic Program linked-choice operation");
        (outcome, events)
    }

    fn assert_no_hidden_linked_identity(events: &[rv1::RuledEvent], hidden_object: ObjectId) {
        assert!(!events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice))
                if choice.candidate_object_ids.contains(&hidden_object)
                    || choice.candidate_card_ids.iter().any(|card_id| card_id == "linked_hidden_secret")
                    || choice.candidate_names.iter().any(|name| name == "Hidden Secret")
        )), "a face-down linked record must never appear in a public Program offer");
        assert!(
            !format!("{events:?}").contains("Hidden Secret"),
            "event logs must not reveal the face-down linked card identity"
        );
    }

    #[test]
    fn linked_program_play_completion_runs_tail_when_its_source_owner_leaves() {
        let (mut engine, mut top, _old_key, _old_linked_object) =
            synthetic_hidden_linked_program_fixture(false);
        let key = linked_exile_key(
            &engine,
            &top,
            tricerules_card_model::AbilityLinkId::new("linked_play_cards").unwrap(),
            tricerules_card_model::AbilityId::new("exile_play_cards").unwrap(),
        )
        .expect("separate exact linked-play producer/source incarnation");
        let source_object = top.source_permanent_id.expect("linked Program source");
        let hidden_object = engine.state.players[1]
            .library
            .iter()
            .copied()
            .find(|object_id| engine.state.objects[object_id].card_id == "linked_hidden_secret")
            .expect("P1 owns a second hidden-card fixture for the source-owner departure");
        engine
            .commit_observed_zone_move(hidden_object, Zone::Exile, None, &mut Vec::new())
            .expect("place P1's exact candidate into linked Exile");
        let hidden_generation = engine.state.zone_change_generation[&hidden_object];
        engine.state.linked_exile_records.insert(
            key.clone(),
            vec![crate::state::LinkedExiledObject {
                object_id: hidden_object,
                zone_change_generation: hidden_generation,
            }],
        );
        engine
            .state
            .hideaway_look_permissions
            .entry((key, hidden_object, hidden_generation))
            .or_default()
            .insert(0);

        let source_face = engine
            .registry
            .get("linked_program_source")
            .and_then(|definition| definition.face(0))
            .expect("source face");
        let ability_index = source_face
            .activated_abilities
            .iter()
            .position(|ability| ability.ability_id.as_str() == "play_linked_with_tail")
            .expect("synthetic Program ability with a trailing life instruction");
        let ability = source_face.activated_abilities[ability_index].clone();
        let definition = tricerules_card_model::AbilityDefinitionId {
            card_id: "linked_program_source".into(),
            face_id: source_face.face_id.clone(),
            ability_path: vec![ability.ability_id.clone()],
        };
        top.controller = 0;
        top.ability_index = Some(ability_index);
        top.activated_ability = Some(ability);
        top.activated_ability_occurrence = Some(crate::state::ActivatedAbilityOccurrence::Printed(
            definition,
        ));
        top.is_triggered = false;
        let source_generation = engine.state.zone_change_generation[&source_object];
        top.source_owner = Some(1);
        top.source_zone_change = source_generation;
        *engine.state.stack.last_mut().expect("parked Program item") = top.clone();

        engine
            .state
            .continuous_effects
            .push(crate::state::ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: crate::state::AffectedScope::Single(source_object),
                kind: tricerules_card_model::primitives::ContinuousEffectKind::Layer2Control {
                    controller: tricerules_card_model::primitives::ControllerReference::Fixed(0),
                },
                condition: None,
                duration: tricerules_card_model::primitives::EffectDuration::UntilEndOfTurn,
                timestamp: engine.state.command_index,
            });
        engine
            .reindex_battlefield_control(&mut Vec::new())
            .expect("reindex after control effect");
        assert_eq!(engine.state.objects[&source_object].owner, 1);
        assert_eq!(engine.state.objects[&source_object].controller, 0);

        let owners = engine
            .compiled_resolution_program_owners(&top)
            .expect("exact synthetic Program owner lookup")
            .expect("captured Program ability has an exact owner");
        let run = engine
            .begin_program_run(&top, owners)
            .expect("synthetic linked-play Program starts");
        let mut initial_events = Vec::new();
        assert!(matches!(
            engine
                .run_program_with_previous(
                    &top,
                    run,
                    OperationResults::default(),
                    &mut initial_events,
                )
                .expect("Program parks at its linked-play instruction"),
            ResolutionProgress::Parked
        ));
        let initial_choice = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("live controller receives the linked-card choice");
        assert_eq!(initial_choice.deciding_player, 0);
        assert_eq!(initial_choice.presentation.candidates, [hidden_object]);
        let choice_stack = match &initial_choice.continuation {
            crate::state::ResolutionContinuation::LinkedExileChoice {
                stack,
                action:
                    crate::state::PendingLinkedExileAction::Play {
                        kind: tricerules_card_model::primitives::LinkedExiledCardPlayKind::Play,
                        ..
                    },
                ..
            } => stack,
            _ => panic!("the test must park at its resultless linked Play action"),
        };
        assert!(matches!(
            engine.current_program_perform(choice_stack.program().expect("parked Program frame"),),
            Ok(SpellEffectKind::PlayLinkedExiledCard {
                play_kind: tricerules_card_model::primitives::LinkedExiledCardPlayKind::Play,
                ..
            })
        ));

        let life_before = engine.state.players[0].life;
        assert_eq!(
            life_before, 20,
            "the Program tail is still pending before departure"
        );
        let departure = engine
            .concede_batch(1)
            .expect("source and linked-card owner leave while P0 controls the resolving ability");
        assert!(engine.state.players[1].has_lost);
        assert!(!engine.state.objects.contains_key(&source_object));
        assert!(!engine.state.objects.contains_key(&hidden_object));
        assert!(engine.state.pending_resolution.is_none());
        assert!(
            engine.diagnostic_snapshot().expect("post-departure state")["state"]
                ["pending_linked_exile_play"]
                .is_null()
        );
        assert_eq!(engine.state.players[0].life, life_before + 3);
        assert!(
            engine.state.stack.is_empty(),
            "the Program root must retire once"
        );
        assert_eq!(
            departure
                .events
                .iter()
                .filter(|event| matches!(
                    &event.ev,
                    Some(rv1::ruled_event::Ev::StackResolved(resolved))
                        if resolved.object_id == top.id
                ))
                .count(),
            1,
            "the through-stack completion retires the exact Program once"
        );
    }

    #[test]
    fn linked_program_play_completion_runs_tail_once_when_its_controller_leaves() {
        use crate::state::PendingLinkedExileChoiceStage;

        let (mut engine, mut top, _old_key, _old_linked_object) =
            synthetic_hidden_linked_program_fixture(true);
        let key = linked_exile_key(
            &engine,
            &top,
            tricerules_card_model::AbilityLinkId::new("linked_departure_play_cards").unwrap(),
            tricerules_card_model::AbilityId::new("exile_departure_play_cards").unwrap(),
        )
        .expect("separate exact linked-play producer/source incarnation");
        let source_object = top.source_permanent_id.expect("linked Program source");
        let source_generation = engine.state.zone_change_generation[&source_object];
        let hidden_object = engine.state.players[1]
            .library
            .iter()
            .copied()
            .find(|object_id| engine.state.objects[object_id].card_id == "linked_hidden_secret")
            .expect("P1 owns a hidden candidate for the controller-departure test");
        engine
            .commit_observed_zone_move(hidden_object, Zone::Exile, None, &mut Vec::new())
            .expect("place P1's exact candidate into linked Exile");
        engine
            .state
            .objects
            .get_mut(&hidden_object)
            .expect("hidden linked object")
            .face_down = true;
        let hidden_generation = engine.state.zone_change_generation[&hidden_object];
        engine.state.linked_exile_records.insert(
            key.clone(),
            vec![crate::state::LinkedExiledObject {
                object_id: hidden_object,
                zone_change_generation: hidden_generation,
            }],
        );
        engine
            .state
            .hideaway_look_permissions
            .entry((key.clone(), hidden_object, hidden_generation))
            .or_default()
            .insert(0);

        let source_face = engine
            .registry
            .get("linked_program_source")
            .and_then(|definition| definition.face(0))
            .expect("source face");
        let ability_index = source_face
            .activated_abilities
            .iter()
            .position(|ability| ability.ability_id.as_str() == "play_linked_with_departure_tail")
            .expect("synthetic Program with a tail visible to surviving opponents");
        let ability = source_face.activated_abilities[ability_index].clone();
        let definition = tricerules_card_model::AbilityDefinitionId {
            card_id: "linked_program_source".into(),
            face_id: source_face.face_id.clone(),
            ability_path: vec![ability.ability_id.clone()],
        };
        top.controller = 0;
        top.ability_index = Some(ability_index);
        top.activated_ability = Some(ability);
        top.activated_ability_occurrence = Some(crate::state::ActivatedAbilityOccurrence::Printed(
            definition,
        ));
        top.is_triggered = false;
        top.source_owner = Some(1);
        top.source_zone_change = source_generation;
        *engine.state.stack.last_mut().expect("parked Program item") = top.clone();
        engine
            .state
            .continuous_effects
            .push(crate::state::ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: crate::state::AffectedScope::Single(source_object),
                kind: tricerules_card_model::primitives::ContinuousEffectKind::Layer2Control {
                    controller: tricerules_card_model::primitives::ControllerReference::Fixed(0),
                },
                condition: None,
                duration: tricerules_card_model::primitives::EffectDuration::UntilEndOfTurn,
                timestamp: engine.state.command_index,
            });
        engine
            .reindex_battlefield_control(&mut Vec::new())
            .expect("reindex after control effect");
        assert_eq!(engine.state.objects[&source_object].owner, 1);
        assert_eq!(engine.state.objects[&source_object].controller, 0);
        assert_eq!(engine.state.objects[&hidden_object].owner, 1);

        let owners = engine
            .compiled_resolution_program_owners(&top)
            .expect("exact synthetic Program owner lookup")
            .expect("captured Program ability has an exact owner");
        let run = engine
            .begin_program_run(&top, owners)
            .expect("synthetic linked-play Program starts");
        let mut initial_events = Vec::new();
        assert!(matches!(
            engine
                .run_program_with_previous(
                    &top,
                    run,
                    OperationResults::default(),
                    &mut initial_events
                )
                .expect("Program parks at its linked-play instruction"),
            ResolutionProgress::Parked
        ));
        let initial_choice = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("live P0 receives the linked Play choice");
        assert_eq!(initial_choice.deciding_player, 0);
        assert_eq!(initial_choice.presentation.candidates, [hidden_object]);
        assert_eq!(
            initial_choice.presentation.choice_kind,
            rv1::ChoiceKind::LinkedExileCards
        );
        let choice_stack = match &initial_choice.continuation {
            crate::state::ResolutionContinuation::LinkedExileChoice {
                stack,
                key: pending_key,
                action:
                    crate::state::PendingLinkedExileAction::Play {
                        kind: tricerules_card_model::primitives::LinkedExiledCardPlayKind::Play,
                        ..
                    },
                candidate_generations,
                stage: PendingLinkedExileChoiceStage::Selecting { .. },
                ..
            } => {
                assert_eq!(pending_key, &key);
                assert_eq!(candidate_generations, &[(hidden_object, hidden_generation)]);
                stack
            }
            _ => panic!("the test must park at the original actor's linked Play choice"),
        };
        let root_item_id = choice_stack.item.id;
        assert_eq!(choice_stack.item.controller, 0);
        assert_eq!(choice_stack.item.source_permanent_id, Some(source_object));
        assert!(matches!(
            engine.current_program_perform(choice_stack.program().expect("parked Program frame"),),
            Ok(SpellEffectKind::PlayLinkedExiledCard {
                play_kind: tricerules_card_model::primitives::LinkedExiledCardPlayKind::Play,
                ..
            })
        ));
        let live_life_before = [1, 2]
            .map(|player| engine.state.players[engine.state.player_idx(player).unwrap()].life);

        let departure = engine
            .concede_batch(0)
            .expect("reconcile the pending Play choice after P0 leaves");
        let departure_events = departure.events;

        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.pending_linked_exile_play.is_none());
        assert!(engine.state.stack.is_empty());
        assert_eq!(engine.state.players[0].life, 20);
        assert_eq!(engine.state.players[1].life, live_life_before[0] - 1);
        assert_eq!(engine.state.players[2].life, live_life_before[1] - 1);
        for player in [1, 2] {
            assert_eq!(
                departure_events
                    .iter()
                    .filter(|event| matches!(
                        &event.ev,
                        Some(rv1::ruled_event::Ev::LifeChanged(change))
                            if change.player_id == player && change.delta == -1
                    ))
                    .count(),
                1,
                "the surviving opponent receives the Program tail once"
            );
        }
        assert_eq!(
            departure_events
                .iter()
                .filter(|event| matches!(
                    &event.ev,
                    Some(rv1::ruled_event::Ev::StackResolved(resolved))
                        if resolved.object_id == root_item_id
                ))
                .count(),
            1,
            "the exact Program root completes through its saved stack cursor once"
        );
        assert_no_hidden_linked_identity(&departure_events, hidden_object);
        assert!(!departure_events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(_))
        )));
        assert_eq!(engine.state.objects[&source_object].zone, Zone::Battlefield);
        assert_eq!(engine.state.objects[&source_object].owner, 1);
        assert_eq!(engine.state.objects[&source_object].controller, 1);
        assert_eq!(
            engine.state.zone_change_generation[&source_object],
            source_generation
        );
        assert_eq!(engine.state.objects[&hidden_object].zone, Zone::Exile);
        assert_eq!(engine.state.objects[&hidden_object].owner, 1);
        assert!(engine.state.objects[&hidden_object].face_down);
        assert_eq!(
            engine.state.zone_change_generation[&hidden_object],
            hidden_generation
        );
        assert_eq!(
            engine.state.linked_exile_records[&key][0].object_id,
            hidden_object
        );
        assert_eq!(
            engine.state.linked_exile_records[&key][0].zone_change_generation,
            hidden_generation
        );
    }

    #[test]
    fn program_linked_choice_initial_offer_rejects_a_hidden_record_despite_old_controller_permission(
    ) {
        let (mut engine, top, _key, hidden_object) = synthetic_hidden_linked_program_fixture(true);
        assert!(engine
            .state
            .hideaway_look_permissions
            .values()
            .any(|viewers| { viewers.contains(&1) && !viewers.contains(&0) }));

        let (outcome, events) = open_synthetic_linked_program_choice(&mut engine, &top);

        assert!(matches!(outcome, EffectOutcome::Continue));
        assert!(engine.state.pending_resolution.is_none());
        assert_no_hidden_linked_identity(&events, hidden_object);
    }

    #[test]
    fn program_linked_choice_reconcile_removes_a_newly_hidden_record() {
        let (mut engine, top, _key, hidden_object) = synthetic_hidden_linked_program_fixture(false);
        let (outcome, mut events) = open_synthetic_linked_program_choice(&mut engine, &top);
        assert!(matches!(outcome, EffectOutcome::Suspended));
        assert!(engine
            .state
            .pending_resolution
            .as_ref()
            .expect("face-up candidate is offered")
            .presentation
            .candidates
            .contains(&hidden_object));
        events.clear();
        engine
            .state
            .objects
            .get_mut(&hidden_object)
            .expect("linked object")
            .face_down = true;

        engine
            .reconcile_pending_linked_exile_after_departure(&mut events)
            .expect("reconcile a linked choice after hidden state changes");

        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(engine.state.objects[&hidden_object].zone, Zone::Exile);
        assert_no_hidden_linked_identity(&events, hidden_object);
    }

    #[test]
    fn program_linked_choice_answer_rejects_a_candidate_that_became_hidden() {
        let (mut engine, top, _key, hidden_object) = synthetic_hidden_linked_program_fixture(false);
        let (outcome, mut events) = open_synthetic_linked_program_choice(&mut engine, &top);
        assert!(matches!(outcome, EffectOutcome::Suspended));
        engine
            .publish_resolution_prompt_ids(&mut events)
            .expect("publish the initial linked-card prompt ID");
        let prompt_id = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("pending linked choice")
            .resolution_prompt_id
            .get();
        engine
            .state
            .objects
            .get_mut(&hidden_object)
            .expect("linked object")
            .face_down = true;
        let before = engine
            .diagnostic_snapshot()
            .expect("snapshot before hidden-card answer");
        let command_index = engine.state.command_index;
        let answer = RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                rv1::SubmitResolutionChoice {
                    resolution_prompt_id: prompt_id,
                    chosen_object_ids: vec![hidden_object],
                    decision: rv1::ResolutionChoiceDecision::Unspecified as i32,
                    ..Default::default()
                },
            )),
        };

        assert!(engine.apply_scenario_command(1, &answer).is_err());

        assert_eq!(
            engine
                .diagnostic_snapshot()
                .expect("snapshot after rejected hidden-card answer"),
            before,
            "rejecting a now-hidden candidate must preserve the parked operation atomically"
        );
        assert_eq!(engine.state.command_index, command_index);
        assert_eq!(engine.state.objects[&hidden_object].zone, Zone::Exile);
        assert!(engine.state.pending_resolution.is_some());
    }

    #[test]
    fn program_linked_choice_observer_restore_revalidates_visibility_before_republication() {
        let (mut engine, top, key, hidden_object) = synthetic_hidden_linked_program_fixture(false);
        let permission_key = (
            key,
            hidden_object,
            engine.state.zone_change_generation[&hidden_object],
        );
        assert!(engine.state.hideaway_look_permissions[&permission_key].contains(&1));
        assert!(!engine.state.hideaway_look_permissions[&permission_key].contains(&0));

        let (outcome, mut initial_events) = open_synthetic_linked_program_choice(&mut engine, &top);
        assert!(matches!(outcome, EffectOutcome::Suspended));
        engine
            .publish_resolution_prompt_ids(&mut initial_events)
            .expect("publish the old controller's face-up offer");
        let original_pending = engine
            .state
            .pending_resolution
            .take()
            .expect("the original linked-card offer is saved below the observer");
        assert_eq!(original_pending.presentation.candidates, [hidden_object]);
        let departing_controller = engine.state.player_idx(1).unwrap();
        engine.state.players[departing_controller].has_lost = true;
        engine
            .state
            .objects
            .get_mut(&hidden_object)
            .expect("linked object")
            .face_down = true;
        engine.state.pending_observer_return_batch =
            Some(crate::state::PendingObserverReturnBatch {
                ready: Vec::new(),
                remaining: Default::default(),
                resume_stack: None,
                suspended_resolution: Some(original_pending),
                suspended_replacement_event: None,
            });

        let observer = engine
            .state
            .pending_observer_return_batch
            .take()
            .expect("synthetic observer-return batch");
        let mut restored_events = Vec::new();
        assert!(engine
            .restore_suspended_observer_resolution(
                observer.suspended_resolution,
                observer.suspended_replacement_event,
                &mut restored_events,
            )
            .expect("restore and reconcile the saved linked-card offer"));

        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(engine.state.objects[&hidden_object].zone, Zone::Exile);
        assert!(engine.state.objects[&hidden_object].face_down);
        assert_no_hidden_linked_identity(&restored_events, hidden_object);
    }

    #[test]
    fn real_concede_saves_and_restores_the_linked_program_below_an_aura_observer() {
        let (mut engine, top, key, linked_object) = synthetic_hidden_linked_program_fixture(false);
        let source = top.source_permanent_id.expect("linked Program source");
        let source_generation = top.source_zone_change;
        let aura = engine
            .state
            .objects
            .values()
            .find(|object| object.owner == 0 && object.card_id == "linked_observer_aura")
            .map(|object| object.id)
            .expect("owner has the observer Aura in their library");
        let target = *engine.state.players[2]
            .library
            .front()
            .expect("P2 has a creature to enchant");
        let mut setup_events = Vec::new();
        engine
            .commit_observed_zone_move(aura, Zone::Exile, None, &mut setup_events)
            .expect("exile the Aura for its paired return observer");
        engine
            .commit_observed_zone_move(target, Zone::Battlefield, Some(2), &mut setup_events)
            .expect("put a legal Aura target on P2's battlefield");
        let aura_generation = engine.state.zone_change_generation[&aura];
        engine
            .state
            .active_event_observers
            .push(crate::state::ActiveEventObserver {
                watched: Some(crate::state::TriggerObjectRef {
                    object_id: source,
                    zone_change_generation: source_generation,
                    controller_at_event: 1,
                }),
                matcher: crate::state::EventObserverMatcher::WhenWatchedObjectLeavesBattlefield,
                payload: crate::state::EventObserverPayload::ReturnExiledObject {
                    exiled: crate::state::TriggerObjectRef {
                        object_id: aura,
                        zone_change_generation: aura_generation,
                        controller_at_event: 0,
                    },
                },
            });

        let (outcome, mut initial_events) = open_synthetic_linked_program_choice(&mut engine, &top);
        assert!(matches!(outcome, EffectOutcome::Suspended));
        engine
            .publish_resolution_prompt_ids(&mut initial_events)
            .expect("publish the original linked-card prompt");
        let original_prompt_id = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("original linked-card choice")
            .resolution_prompt_id
            .get();
        assert_ne!(original_prompt_id, 0);
        assert_eq!(engine.state.objects[&linked_object].zone, Zone::Exile);

        let concede_batch = engine
            .apply_scenario_command(
                1,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .expect("the linked Program controller/source owner concedes");
        assert!(engine.state.players[engine.state.player_idx(1).unwrap()].has_lost);
        assert!(!engine.state.objects.contains_key(&source));
        let saved = engine
            .state
            .pending_observer_return_batch
            .as_ref()
            .and_then(|batch| batch.suspended_resolution.as_ref())
            .expect("the real Aura return saves the delegated linked Program");
        assert_eq!(
            resolution_choice_delegate_candidates(&engine.state, 1, 1),
            [0, 2],
            "both surviving players are eligible to choose the original controller's delegate"
        );
        let saved_prompt_id = saved.resolution_prompt_id.get();
        let ResolutionContinuation::LinkedExileChoice {
            stack,
            key: saved_key,
            stage:
                PendingLinkedExileChoiceStage::Selecting {
                    delegate_candidates,
                },
            candidate_generations,
            action:
                PendingLinkedExileAction::Move {
                    destination:
                        tricerules_card_model::primitives::LinkedExiledCardDestination::OwnerGraveyard,
                    optional: false,
                },
            ..
        } = &saved.continuation
        else {
            panic!(
                "the observer batch retains the exact mandatory linked Program delegate: {:?}",
                saved.continuation
            );
        };
        assert_eq!(saved_key, &key);
        assert!(stack.program().is_some());
        assert_eq!(saved.deciding_player, 1);
        assert!(delegate_candidates.is_empty());
        assert_eq!(
            candidate_generations,
            &[(
                linked_object,
                engine.state.zone_change_generation[&linked_object]
            )]
        );
        assert_eq!(saved_prompt_id, original_prompt_id);
        assert!(matches!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .map(|pending| &pending.continuation),
            Some(ResolutionContinuation::EntryAuraRecipient { .. })
        ));
        let aura_prompt = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("the owner chooses the Aura's return target");
        assert_eq!(aura_prompt.deciding_player, 0);
        assert_eq!(aura_prompt.presentation.candidates, [target]);
        assert!(concede_batch.events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice))
                if choice.choice_kind == rv1::ChoiceKind::AuraPermanent as i32
                    && choice.deciding_player_id == 0
                    && choice.candidate_object_ids == [target]
        )));

        let aura_prompt_id = aura_prompt.resolution_prompt_id.get();
        let aura_completed = engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            resolution_prompt_id: aura_prompt_id,
                            chosen_object_ids: vec![target],
                            ..Default::default()
                        },
                    )),
                },
            )
            .expect("P0 completes the independent Aura return");
        let restored_selector = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("the saved Program is restored as a fresh selector");
        assert_eq!(restored_selector.deciding_player, 2);
        assert_eq!(
            restored_selector.presentation.choice_kind,
            rv1::ChoiceKind::ResolutionBranch
        );
        assert_ne!(restored_selector.resolution_prompt_id.get(), 0);
        assert!(aura_completed.events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice))
                if choice.choice_kind == rv1::ChoiceKind::ResolutionBranch as i32
                    && choice.deciding_player_id == 2
        )));
        assert!(engine.state.pending_observer_return_batch.is_none());

        let selector_prompt_id = restored_selector.resolution_prompt_id.get();
        let delegated = engine
            .apply_scenario_command(
                2,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            resolution_prompt_id: selector_prompt_id,
                            decision: rv1::ResolutionChoiceDecision::SelectBranch as i32,
                            selected_branch_index: 0,
                            ..Default::default()
                        },
                    )),
                },
            )
            .expect("P2 delegates the original linked choice to P0");
        let linked_prompt = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("P0 receives the resumed linked-card offer");
        assert_eq!(linked_prompt.deciding_player, 0);
        assert_eq!(
            linked_prompt.presentation.choice_kind,
            rv1::ChoiceKind::LinkedExileCards
        );
        assert_eq!(linked_prompt.presentation.candidates, [linked_object]);
        assert_ne!(linked_prompt.resolution_prompt_id.get(), 0);
        assert!(delegated.events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice))
                if choice.choice_kind == rv1::ChoiceKind::LinkedExileCards as i32
                    && choice.deciding_player_id == 0
                    && choice.candidate_object_ids == [linked_object]
        )));

        let linked_prompt_id = linked_prompt.resolution_prompt_id.get();
        engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            resolution_prompt_id: linked_prompt_id,
                            chosen_object_ids: vec![linked_object],
                            ..Default::default()
                        },
                    )),
                },
            )
            .expect("P0 completes the saved linked Program after the real Concede");
        assert_eq!(engine.state.objects[&linked_object].zone, Zone::Graveyard);
        assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield);
        assert_eq!(
            engine.state.objects[&aura].attached_to,
            Some(crate::state::AttachmentRecipient::Object(target))
        );
        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.pending_observer_return_batch.is_none());
        assert!(engine.state.stack.is_empty());
    }

    #[test]
    fn choose_card_requires_a_committed_public_live_output_incarnation() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_098,
            &[0, 1],
            20,
            Some(vec![
                vec!["grizzly_bears".to_string(); 8],
                vec!["island".to_string(); 8],
            ]),
            true,
        )
        .expect("new game");
        let oid = *engine.state.players[0]
            .library
            .front()
            .expect("fixture bear is in the library");
        let input_generation = engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0);
        let mut movement_events = Vec::new();
        engine
            .commit_observed_zone_move(oid, Zone::Graveyard, None, &mut movement_events)
            .expect("move the fixture card into public graveyard");
        let entry = payment::committed_card_result_entry(
            &engine.state,
            engine.registry,
            CardResultAction::Mill,
            0,
            oid,
            Zone::Library,
            input_generation,
        )
        .expect("record the committed output");
        assert!(matches!(
            entry.provenance,
            CardResultProvenance::CommittedMovement {
                input_zone: Zone::Library,
                input_generation: recorded_input,
                owner: 0,
                actual_output_zone: Zone::Graveyard,
                output_visibility: CardResultOutputVisibility::FaceUpPublic,
                outside_stack_mana_value: Some(2),
            } if recorded_input == input_generation
        ));
        assert_ne!(entry.zone_change_generation, input_generation);

        let filter = ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..Default::default()
        };
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &filter,
        )
        .is_some());

        let mut action_facts = entry.clone();
        action_facts.provenance = CardResultProvenance::ActionFacts;
        assert!(committed_choose_card_candidate(
            &engine,
            &action_facts,
            0,
            RelativePlayerSet::Controller,
            &filter,
        )
        .is_none());

        let mut hidden_evidence = entry.clone();
        hidden_evidence.provenance = CardResultProvenance::CommittedMovement {
            input_zone: Zone::Library,
            input_generation,
            owner: 0,
            actual_output_zone: Zone::Graveyard,
            output_visibility: CardResultOutputVisibility::UnknownHidden,
            outside_stack_mana_value: None,
        };
        assert!(committed_choose_card_candidate(
            &engine,
            &hidden_evidence,
            0,
            RelativePlayerSet::Controller,
            &filter,
        )
        .is_none());

        engine.state.objects.get_mut(&oid).unwrap().face_down = true;
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &filter,
        )
        .is_none());
        engine.state.objects.get_mut(&oid).unwrap().face_down = false;
        engine
            .commit_observed_zone_move(oid, Zone::Hand, None, &mut movement_events)
            .expect("move the fixture card into a hidden zone");
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &filter,
        )
        .is_none());
        let committed_output_generation = entry.zone_change_generation;
        engine
            .commit_observed_zone_move(oid, Zone::Graveyard, None, &mut movement_events)
            .expect("return the candidate to the original public source zone");
        assert_eq!(engine.state.objects[&oid].zone, Zone::Graveyard);
        assert_eq!(
            engine.state.zone_change_generation[&oid],
            committed_output_generation + 2
        );
        assert!(
            committed_choose_card_candidate(
                &engine,
                &entry,
                0,
                RelativePlayerSet::Controller,
                &filter,
            )
            .is_none(),
            "returning to Graveyard does not revive the old committed output generation"
        );
    }

    #[test]
    fn choose_card_accepts_only_exact_live_incarnations_from_each_supported_public_zone() {
        for source_zone in [
            Zone::Graveyard,
            Zone::Battlefield,
            Zone::Exile,
            Zone::Stack,
            Zone::Command,
        ] {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                90_120 + source_zone as u64,
                &[0, 1],
                20,
                Some(vec![
                    vec!["grizzly_bears".to_string(); 8],
                    vec!["island".to_string(); 8],
                ]),
                true,
            )
            .expect("new game");
            let oid = *engine.state.players[0]
                .library
                .front()
                .expect("fixture bear is in the library");
            let input_generation = engine
                .state
                .zone_change_generation
                .get(&oid)
                .copied()
                .unwrap_or(0);
            let mut movement_events = Vec::new();
            engine
                .commit_observed_zone_move(oid, source_zone, None, &mut movement_events)
                .expect("move the fixture into the public output zone");
            if source_zone == Zone::Stack {
                let object = &engine.state.objects[&oid];
                let generation = engine.state.zone_change_generation[&oid];
                let mut item =
                    linked_exile_test_item(crate::state::LinkedExileOccurrence::NativeOrTokenBase);
                item.id = oid;
                item.card_id = object.card_id.clone();
                item.face_index = object.face_up_index;
                item.prototyped = object.prototyped;
                item.ability_text = None;
                item.is_copy = false;
                item.cast_occurrence = Some(crate::state::StackObjectRef {
                    object_id: oid,
                    zone_change_generation: Some(generation),
                });
                engine.state.stack.push(item);
            }
            let entry = payment::committed_card_result_entry(
                &engine.state,
                engine.registry,
                CardResultAction::Mill,
                0,
                oid,
                Zone::Library,
                input_generation,
            )
            .expect("record exact public output");
            let filter = ZoneCardFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..Default::default()
            };
            let candidate = committed_choose_card_candidate(
                &engine,
                &entry,
                0,
                RelativePlayerSet::Controller,
                &filter,
            )
            .unwrap_or_else(|| panic!("{source_zone:?} should be an eligible public source"));
            assert_eq!(candidate.source_zone, source_zone);
            assert_eq!(candidate.object_id, oid);
            assert_eq!(
                candidate.zone_change_generation,
                entry.zone_change_generation
            );

            let mut stale = entry.clone();
            stale.zone_change_generation = stale.zone_change_generation.saturating_sub(1);
            assert!(
                committed_choose_card_candidate(
                    &engine,
                    &stale,
                    0,
                    RelativePlayerSet::Controller,
                    &filter,
                )
                .is_none(),
                "{source_zone:?} must reject a stale generation"
            );
            if source_zone == Zone::Stack {
                engine
                    .state
                    .stack
                    .iter_mut()
                    .find(|item| item.id == oid)
                    .expect("exact physical stack spell")
                    .is_copy = true;
                assert!(
                    committed_choose_card_candidate(
                        &engine,
                        &entry,
                        0,
                        RelativePlayerSet::Controller,
                        &filter,
                    )
                    .is_none(),
                    "a copied stack item has no physical candidate card"
                );
                let item = engine
                    .state
                    .stack
                    .iter_mut()
                    .find(|item| item.id == oid)
                    .expect("exact physical stack spell");
                item.is_copy = false;
                item.ability_text = Some("activated ability".into());
                assert!(
                    committed_choose_card_candidate(
                        &engine,
                        &entry,
                        0,
                        RelativePlayerSet::Controller,
                        &filter,
                    )
                    .is_none(),
                    "an ability object is not a physical spell card"
                );
            }
        }
    }

    #[test]
    fn choose_card_battlefield_filter_uses_current_layer_characteristics() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_125,
            &[0, 1],
            20,
            Some(vec![
                vec!["grizzly_bears".to_string(); 8],
                vec!["island".to_string(); 8],
            ]),
            true,
        )
        .expect("new game");
        let oid = *engine.state.players[0]
            .library
            .front()
            .expect("fixture bear is in the library");
        let input_generation = engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0);
        let mut movement_events = Vec::new();
        engine
            .commit_observed_zone_move(oid, Zone::Battlefield, None, &mut movement_events)
            .expect("move the fixture into the public output zone");
        let entry = payment::committed_card_result_entry(
            &engine.state,
            engine.registry,
            CardResultAction::Mill,
            0,
            oid,
            Zone::Library,
            input_generation,
        )
        .expect("record the committed public output");
        let creature_filter = ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..Default::default()
        };
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &creature_filter,
        )
        .is_some());
        assert!(!engine.characteristics(oid).unwrap().colors.is_empty());
        let green = ZoneCardFilter {
            is_color: Some(tricerules_card_model::Color::Green),
            ..Default::default()
        };
        let multicolored = ZoneCardFilter {
            is_multicolored: Some(true),
            ..Default::default()
        };
        let candidate = |engine: &GameEngine, filter: &ZoneCardFilter| {
            committed_choose_card_candidate(
                engine,
                &entry,
                0,
                RelativePlayerSet::Controller,
                filter,
            )
            .is_some()
        };
        assert!(candidate(&engine, &green));
        assert!(!candidate(&engine, &multicolored));

        engine
            .state
            .continuous_effects
            .push(crate::state::ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: crate::state::AffectedScope::Single(oid),
                kind: tricerules_card_model::primitives::ContinuousEffectKind::Layer4RemoveCreature,
                condition: None,
                duration: tricerules_card_model::primitives::EffectDuration::UntilEndOfTurn,
                timestamp: 0,
            });
        engine
            .state
            .continuous_effects
            .push(crate::state::ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: crate::state::AffectedScope::Single(oid),
                kind: tricerules_card_model::primitives::ContinuousEffectKind::Layer5SetColors(
                    Vec::new(),
                ),
                condition: None,
                duration: tricerules_card_model::primitives::EffectDuration::UntilEndOfTurn,
                timestamp: 1,
            });
        let live = engine
            .characteristics(oid)
            .expect("layered Battlefield values");
        assert!(!live.has_type("Creature"));
        assert!(live.colors.is_empty());
        assert_eq!(live.mana_value, 2);
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &creature_filter,
        )
        .is_none());
        let colorless_and_mv_two = ZoneCardFilter {
            is_colorless: Some(true),
            min_mana_value: Some(2),
            max_mana_value: Some(2),
            ..Default::default()
        };
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &colorless_and_mv_two,
        )
        .is_some());
        let printed_color_filter = ZoneCardFilter {
            is_colorless: Some(false),
            ..Default::default()
        };
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &printed_color_filter,
        )
        .is_none());
        let wrong_mana_value = ZoneCardFilter {
            max_mana_value: Some(1),
            ..Default::default()
        };
        assert!(committed_choose_card_candidate(
            &engine,
            &entry,
            0,
            RelativePlayerSet::Controller,
            &wrong_mana_value,
        )
        .is_none());
        assert!(!candidate(&engine, &green), "Layer 5 made it colorless");
        engine
            .state
            .continuous_effects
            .push(crate::state::ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: crate::state::AffectedScope::Single(oid),
                kind: tricerules_card_model::primitives::ContinuousEffectKind::Layer5SetColors(
                    vec![
                        tricerules_card_model::Color::White,
                        tricerules_card_model::Color::Blue,
                    ],
                ),
                condition: None,
                duration: tricerules_card_model::primitives::EffectDuration::UntilEndOfTurn,
                timestamp: 2,
            });
        assert!(
            candidate(&engine, &multicolored),
            "current colors are white and blue"
        );
        assert!(
            !candidate(&engine, &green),
            "the printed green no longer applies"
        );
    }

    fn linked_exile_test_item(occurrence: crate::state::LinkedExileOccurrence) -> StackItem {
        StackItem {
            phyrexian_symbols_paid_with_life: 0,
            prototyped: false,
            mana_spent_to_cast: Default::default(),
            id: 90_100,
            controller: 0,
            card_id: "nautiloid_ship".into(),
            targets: Vec::new(),
            ability_text: Some("linked exile".into()),
            source_permanent_id: Some(90_099),
            source_owner: Some(0),
            source_zone_change: 3,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: Some(0),
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: true,
            is_copy: false,
            face_index: 0,
            cast_method: crate::state::SpellCastMethod::Normal,
            returned_attacker_assignment: None,
            chosen_x: 0,
            chosen_modes: Vec::new(),
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: None,
            cast_cost_receipts: Vec::new(),
            payment_result: Default::default(),
            exiled_cohorts: Default::default(),
            copy_exceptions: Vec::new(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: crate::state::TriggerContext {
                linked_exile_occurrence: Some(occurrence),
                ..Default::default()
            },
        }
    }

    #[test]
    fn copied_nautiloid_occurrences_use_independent_linked_exile_sets() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_099,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new game");
        let link_id = tricerules_card_model::AbilityLinkId::new("exiled_cards").unwrap();
        let producer = tricerules_card_model::AbilityId::new("exile_target_graveyard").unwrap();
        let base_key = linked_exile_key(
            &engine,
            &linked_exile_test_item(crate::state::LinkedExileOccurrence::NativeOrTokenBase),
            link_id.clone(),
            producer.clone(),
        )
        .unwrap();
        let copy_key = linked_exile_key(
            &engine,
            &linked_exile_test_item(crate::state::LinkedExileOccurrence::AcquiredCopy(1)),
            link_id,
            producer,
        )
        .unwrap();
        assert_ne!(base_key, copy_key);
        engine.state.linked_exile_records.insert(
            base_key.clone(),
            vec![crate::state::LinkedExiledObject {
                object_id: 90_101,
                zone_change_generation: 1,
            }],
        );
        assert!(engine.state.linked_exile_records.contains_key(&base_key));
        assert!(!engine.state.linked_exile_records.contains_key(&copy_key));
    }

    #[test]
    fn optional_exact_discard_with_no_live_recipient_is_unpayable_without_fallback() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_098,
            &[0, 1],
            20,
            Some(vec![vec!["island".into(); 30], vec!["forest".into(); 30]]),
            true,
        )
        .expect("new game");
        engine.concede_batch(1).expect("opponent concedes");

        let mut top =
            linked_exile_test_item(crate::state::LinkedExileOccurrence::NativeOrTokenBase);
        top.trigger_context.affected_player = Some(0);
        let owner = tricerules_card_model::ProgramOwnerId::face(
            "nautiloid_ship",
            tricerules_card_model::CardFaceId::new("nautiloid_ship").unwrap(),
        );
        let program_state = ProgramRunState {
            owner,
            pending_owners: Vec::new(),
            frames: vec![ProgramFrame {
                path: Vec::new(),
                next_instruction: 0,
                yield_to: Vec::new(),
            }],
            slots: Vec::new(),
            in_flight: None,
            in_flight_results: OperationResults::default(),
        };
        let previous_result = OperationResults::default();
        let mut effect_result = OperationResults::default();
        let mut events = Vec::new();
        let result = discard(
            &mut EffectCx {
                engine: &mut engine,
                events: &mut events,
                targets: &[],
                targets_by_role: &[],
                target_receipts: &[],
                target_role_group_indices: &[],
                top: &top,
                controller: 0,
                affected_player: 0,
                spell_label: "departed optional discard",
                previous_effect_result: &previous_result,
                resume_previous_result: Some(&previous_result),
                effect_result: &mut effect_result,
                effect_index: 0,
                program_state: Some(program_state),
            },
            SpellEffectKind::Discard {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                quantity: tricerules_card_model::primitives::DiscardQuantity::OptionalExact(1),
            },
        )
        .expect("empty recipient cohort is handled as an outcome");

        assert!(matches!(result, EffectOutcome::Continue));
        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(
            effect_result.discard_result().unwrap().outcome,
            tricerules_card_model::DiscardResultOutcome::Unpayable
        );
        assert!(events.is_empty());
        // The game-rule recipient is specifically "other than the captured affected player".
        // A departed sole opponent must never cause a controller fallback choice.
        assert!(!engine.state.players[0].hand.is_empty());
    }

    #[test]
    fn shared_search_uses_all_actual_land_types_and_excludes_other_type_categories() {
        use tricerules_card_model::primitives::SearchSelectionConstraint::SharedLandType;
        let cases = [
            (vec!["Land", "Forest"], vec!["Land", "Forest"], true),
            (
                vec!["Land", "Forest", "Island"],
                vec!["Land", "Island"],
                true,
            ),
            (vec!["Land", "Planet"], vec!["Land", "Planet"], true),
            (vec!["Land", "Town"], vec!["Land", "Town"], true),
            (vec!["Land", "Plains"], vec!["Land", "Island"], false),
            (vec!["Land"], vec!["Land"], false),
            (
                vec!["Land", "Creature", "Wizard"],
                vec!["Land", "Creature", "Wizard"],
                false,
            ),
        ];
        for (left, right, allowed) in cases {
            let draft = |id, types: &[&str]| {
                format!(
                "(id:\"{id}\",name:\"{id}\",face_id:\"{id}\",types:{},supertypes:[\"Basic\",\"Snow\"]{})",
                serde_json::to_string(types).unwrap(),
                if types.contains(&"Creature") { ",power:1,toughness:1" } else { "" },
            )
            };
            let a = draft("typed_basic_a", &left);
            let b = draft("typed_basic_b", &right);
            let registry = Box::leak(Box::new(
                CardRegistry::from_chunks_and_tokens(
                    &[
                        &a,
                        &b,
                        include_str!("../../../../tricerules-cards/data/forest.ron"),
                        include_str!("../../../../tricerules-cards/data/island.ron"),
                    ],
                    &[],
                )
                .unwrap(),
            ));
            let decks = vec![
                crate::EngineDeck {
                    mainboard: vec!["forest".into(); 20],
                    commanders: Vec::new()
                };
                2
            ];
            let mut engine =
                GameEngine::new_with_registry(90_030, &[0, 1], 20, Some(decks), true, registry)
                    .unwrap();
            let ids = engine.state.players[0]
                .hand
                .iter()
                .copied()
                .take(2)
                .collect::<Vec<_>>();
            for (oid, card_id) in ids.iter().zip(["typed_basic_a", "typed_basic_b"]) {
                engine.state.objects.get_mut(oid).unwrap().card_id = card_id.into();
                move_object_to_zone(&mut engine.state, registry, *oid, Zone::Library, None)
                    .unwrap();
                assert!(zone_card_matches_filter(
                    &engine.state,
                    registry,
                    *oid,
                    Some(&ZoneCardFilter {
                        card_type: Some(CardTypeFilter::BasicLand),
                        ..Default::default()
                    })
                ));
            }
            assert_eq!(
                search_selection_constraint_holds(&engine, &ids, Some(SharedLandType)),
                allowed,
                "{left:?} and {right:?}"
            );
            let alternatives = shared_land_search_alternatives(&engine, &ids, Some(SharedLandType));
            assert_eq!(
                alternatives
                    .iter()
                    .any(|alternative| alternative.count == 2),
                allowed
            );
            assert!(search_selection_constraint_holds(
                &engine,
                &ids[..1],
                Some(SharedLandType)
            ));
        }
    }

    #[test]
    fn bottom_placement_appends_to_the_owners_library() {
        let decks = Some(vec![
            vec!["forest".to_string(); 12],
            vec!["forest".to_string(); 12],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            8906,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("new game");
        let target = engine.state.players[1]
            .library
            .front()
            .copied()
            .expect("card in library");
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            target,
            Zone::Battlefield,
            Some(1),
        )
        .expect("put target on battlefield");

        let mut events = Vec::new();
        move_permanent_to_owners_library(
            &mut engine,
            &mut events,
            target,
            LibraryPlacement::Bottom,
            "test effect",
        )
        .expect("put target on bottom");

        assert_eq!(
            engine.state.players[1].library.back().copied(),
            Some(target)
        );
        assert_eq!(
            engine.state.objects.get(&target).expect("target").zone,
            Zone::Library
        );
    }

    #[test]
    fn unresolved_library_position_rejects_without_moving_the_card() {
        for placement in [
            LibraryPlacement::OwnerChoiceTopOrBottom,
            LibraryPlacement::OwnerChoiceSecondFromTopOrBottom,
        ] {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                89_061,
                &[0, 1],
                20,
                Some(vec![vec!["forest".into(); 12], vec!["forest".into(); 12]]),
                true,
            )
            .expect("new game");
            let target = *engine.state.players[1].library.front().unwrap();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                target,
                Zone::Battlefield,
                Some(1),
            )
            .expect("target begins on the battlefield");
            let before = format!("{:?}", engine.state);
            let mut events = Vec::new();

            assert!(move_permanent_to_owners_library(
                &mut engine,
                &mut events,
                target,
                placement,
                "unanswered placement",
            )
            .is_err());
            assert!(
                format!("{:?}", engine.state) == before,
                "an unanswered library-position choice must not mutate zones, generations or history"
            );
            assert!(
                events.is_empty(),
                "rejected placement must not publish movement or triggers"
            );
        }
    }

    #[test]
    fn second_from_top_clamps_to_empty_and_one_card_libraries() {
        for retained_cards in [0, 1, 5] {
            let decks = Some(vec![
                vec!["forest".to_string(); 12],
                vec!["forest".to_string(); 12],
            ]);
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                159_012 + retained_cards,
                &[0, 1],
                20,
                decks,
                true,
            )
            .expect("new game");
            let target = engine.state.players[1]
                .library
                .pop_front()
                .expect("card in library");
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                target,
                Zone::Battlefield,
                Some(1),
            )
            .expect("put target on battlefield");
            engine.state.players[1]
                .library
                .truncate(retained_cards as usize);

            move_permanent_to_owners_library(
                &mut engine,
                &mut Vec::new(),
                target,
                LibraryPlacement::SecondFromTop,
                "test effect",
            )
            .expect("put target second from top");

            assert_eq!(
                engine.state.players[1]
                    .library
                    .iter()
                    .position(|oid| *oid == target),
                Some(if retained_cards == 0 { 0 } else { 1 })
            );
        }
    }

    #[test]
    fn reveal_top_card_with_missing_controller_is_program_invariant_not_empty_library() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            90_103,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new game");
        let mut top =
            linked_exile_test_item(crate::state::LinkedExileOccurrence::NativeOrTokenBase);
        top.controller = 99;
        top.is_triggered = false;
        let owner = tricerules_card_model::ProgramOwnerId::face(
            "nautiloid_ship",
            tricerules_card_model::CardFaceId::new("nautiloid_ship").unwrap(),
        );
        let program_state = ProgramRunState {
            owner,
            pending_owners: Vec::new(),
            frames: vec![ProgramFrame {
                path: Vec::new(),
                next_instruction: 0,
                yield_to: Vec::new(),
            }],
            slots: Vec::new(),
            in_flight: None,
            in_flight_results: OperationResults::default(),
        };
        let previous_result = OperationResults::default();
        let mut effect_result = OperationResults::default();
        let mut events = Vec::new();
        let result = reveal_top_card_to_hand(&mut EffectCx {
            engine: &mut engine,
            events: &mut events,
            targets: &[],
            targets_by_role: &[],
            target_receipts: &[],
            target_role_group_indices: &[],
            top: &top,
            controller: 99,
            affected_player: 99,
            spell_label: "invalid controller reveal",
            previous_effect_result: &previous_result,
            resume_previous_result: Some(&previous_result),
            effect_result: &mut effect_result,
            effect_index: 0,
            program_state: Some(program_state),
        });

        assert!(matches!(
            result,
            Err(EngineError::ProgramInvariant(
                "RevealTopCardToHand controller is missing from turn order"
            ))
        ));
        assert!(effect_result.value(|_| true).is_none());
        assert!(events.is_empty());
    }

    #[test]
    fn three_search_zones_produce_all_seven_nonempty_combinations_deterministically() {
        use CardSearchZone::{Graveyard, Hand, Library};
        assert_eq!(
            search_zone_combinations(&[Hand, Graveyard, Library]),
            vec![
                vec![Hand],
                vec![Graveyard],
                vec![Library],
                vec![Hand, Graveyard],
                vec![Hand, Library],
                vec![Graveyard, Library],
                vec![Hand, Graveyard, Library],
            ]
        );
    }
}
