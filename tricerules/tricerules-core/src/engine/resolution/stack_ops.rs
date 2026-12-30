use super::*;
use crate::state::{OwnerZoneDestination, StackDeparture};
use tricerules_card_model::primitives::SpellCardDestination;

pub(super) fn counter_triggering_spell(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let occurrence =
        cx.top
            .trigger_context
            .triggering_spell
            .ok_or(EngineError::ProgramInvariant(
                "countering a triggering spell requires its cast occurrence",
            ))?;
    counter_stack_object_ref(cx.engine, occurrence, cx.spell_label, cx.events)?;
    Ok(EffectOutcome::Continue)
}

pub(super) fn counter_target_spell(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CounterTargetSpell {
        unless_controller_pays,
        unless_controller_pays_by_cast_cost,
        destination,
        ..
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let parked_stack = cx.parked_stack();
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let targets = cx.targets;
    let spell_label = cx.spell_label;

    if let Some(&tid) = targets.first() {
        // A resolving program shares one target snapshot across its instructions. An earlier
        // instruction may have removed this spell before a later counter starts; compare the
        // captured generation before looking up its ObjectId so a same-id re-entry cannot satisfy
        // the old target. Modal targets are stored on the chosen mode, not `top.targets`.
        let matching_target_refs = cx
            .target_receipts
            .iter()
            .filter(|target| target.object_id == tid)
            .collect::<Vec<_>>();
        let target_identity_is_current =
            counter_target_refs_are_current(engine, &matching_target_refs);
        let targeted_spell_controller = target_identity_is_current
            .then(|| engine.state.stack.iter().find(|item| item.id == tid))
            .flatten()
            .map(|item| item.controller);
        cx.effect_result
            .set(crate::state::ProgramValue::TargetedSpellController(
                targeted_spell_controller,
            ));
        if !target_identity_is_current {
            if unless_controller_pays.is_some() {
                cx.effect_result
                    .set(crate::state::ProgramValue::CounterPaymentOutcome(
                        tricerules_card_model::primitives::CounterPaymentOutcome::NotOffered,
                    ));
            }
            return Ok(EffectOutcome::Continue);
        }
        let receipt_payment = unless_controller_pays_by_cast_cost.map(|conditional| {
            if cx.top.cast_cost_condition_matches(&conditional.condition) {
                conditional.if_selected
            } else {
                conditional.otherwise
            }
        });
        let payment = unless_controller_pays.as_ref().map(|amount| {
            engine.resolve_amount(
                amount,
                AmountContext::for_stack_item(cx.top, cx.controller)
                    .with_previous_effect_result(cx.previous_effect_result),
            )
        });
        if let Some(generic_mana_cost) = payment.or(receipt_payment) {
            let Some(target) = engine
                .state
                .stack
                .iter()
                .find(|item| item.id == tid)
                .cloned()
            else {
                if unless_controller_pays.is_some() {
                    cx.effect_result
                        .set(crate::state::ProgramValue::CounterPaymentOutcome(
                            tricerules_card_model::primitives::CounterPaymentOutcome::NotOffered,
                        ));
                }
                return Ok(EffectOutcome::Continue);
            };
            let deciding_player = target.controller;
            let prompt = format!(
                "Pay {{{generic_mana_cost}}} to prevent {spell_label} from countering this spell?"
            );
            let offer = engine.offer_resolution_cost(
                crate::engine::payment::resolution_cost::CostOfferRequest {
                    payer: deciding_player,
                    source: (cx.top.id, 0),
                    cost: ResolutionCost::Mana(ManaCost {
                        pips: vec![ManaSymbol::Generic(generic_mana_cost)],
                    }),
                    optional: true,
                    mana_target: tid,
                    prompt_source: cx.top.id,
                    prompt,
                },
            )?;
            let crate::engine::payment::resolution_cost::CostOffer::Prompt {
                payment,
                presentation,
            } = offer
            else {
                return Err(EngineError::ProgramInvariant(
                    "a mana payment offer is always published",
                ));
            };
            events.push(engine.cost_payment_choice_event(
                deciding_player,
                0,
                &presentation,
                &payment,
            ));
            let crate::state::PendingCostPaymentStage::Mana(payment) = payment.stage else {
                return Err(EngineError::ProgramInvariant(
                    "a mana payment offer stages a mana payment",
                ));
            };
            engine.state.pending_resolution = Some(PendingResolution::new_choice(
                deciding_player,
                presentation,
                ResolutionContinuation::ManaPayment {
                    stack: parked_stack,
                    payment,
                },
            ));
            // The payment is part of this spell's resolution (CR 608.2g). Keep the resolving
            // counter as the top stack item for public/reconnect state until the player pays or
            // declines; the blocking choice prevents it from resolving a second time.
            if !engine.state.stack.iter().any(|item| item.id == cx.top.id) {
                engine.state.stack.push(cx.top.clone());
            }
            return Ok(EffectOutcome::Suspended);
        }
        return depart_stack_spell(cx, tid, StackDeparture::Countered, destination);
    } else if unless_controller_pays.is_some() {
        cx.effect_result
            .set(crate::state::ProgramValue::CounterPaymentOutcome(
                tricerules_card_model::primitives::CounterPaymentOutcome::NotOffered,
            ));
    }

    Ok(EffectOutcome::Continue)
}

fn counter_target_refs_are_current(
    engine: &GameEngine,
    target_refs: &[&crate::state::StackTarget],
) -> bool {
    !target_refs.is_empty()
        && target_refs
            .iter()
            .all(|target| stack_target_identity_is_current(engine, target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_triggering_spell_without_a_cast_receipt_is_an_invariant_error() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            261_027_125,
            &[0, 1],
            20,
            Some(vec![vec!["opt".into(); 20], vec!["island".into(); 20]]),
            true,
        )
        .unwrap();
        engine.state.opening = None;
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
        engine
            .apply_scenario_command(
                0,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                        cast_method: rv1::CastMethod::Normal as i32,
                        source: Some(rv1::CastSource {
                            location: Some(rv1::cast_source::Location::HandIndex(0)),
                            ..Default::default()
                        }),
                        ..Default::default()
                    })),
                },
            )
            .expect("cast a synthetic wrong-context stack fixture");
        let top = engine.state.stack.last().unwrap().clone();
        assert!(top.trigger_context.triggering_spell.is_none());
        let before = engine.diagnostic_snapshot().unwrap();
        let prior = OperationResults::default();
        let mut result = OperationResults::default();
        let mut events = Vec::new();
        let outcome = {
            let mut cx = EffectCx {
                engine: &mut engine,
                events: &mut events,
                targets: &[],
                targets_by_role: &[],
                target_receipts: &[],
                target_role_group_indices: &[],
                top: &top,
                controller: top.controller,
                affected_player: top.controller,
                spell_label: "wrong-context fixture",
                previous_effect_result: &prior,
                effect_result: &mut result,
                effect_index: 0,
                resume_previous_result: None,
                program_state: None,
            };
            counter_triggering_spell(&mut cx)
        };
        assert!(matches!(outcome, Err(EngineError::ProgramInvariant(_))));
        assert!(events.is_empty());
        assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
    }

    #[test]
    fn soft_counter_does_not_offer_to_same_object_id_with_newer_generation() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            159_008,
            &[0, 1],
            20,
            Some(vec![
                vec!["opt".into(); 20],
                vec!["counterspell".into(); 20],
            ]),
            true,
        )
        .expect("new test engine");
        engine.state.opening = None;
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
        engine.state.players[1].mana_pool.ordinary_mut().blue = 2;
        engine
            .apply_scenario_command(
                0,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                        cast_method: rv1::CastMethod::Normal as i32,
                        source: Some(rv1::CastSource {
                            location: Some(rv1::cast_source::Location::HandIndex(0)),
                            ..Default::default()
                        }),
                        ..Default::default()
                    })),
                },
            )
            .expect("cast the target spell");
        let target_id = engine.state.stack.last().expect("target spell").id;
        engine
            .apply_scenario_command(
                0,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::PassPriority(
                        rv1::PassPriority::default(),
                    )),
                },
            )
            .expect("pass priority to the counter spell's controller");
        let captured_generation = engine
            .state
            .zone_change_generation
            .get(&target_id)
            .copied()
            .unwrap_or(0);
        engine
            .apply_scenario_command(
                1,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                        cast_method: rv1::CastMethod::Normal as i32,
                        source: Some(rv1::CastSource {
                            location: Some(rv1::cast_source::Location::HandIndex(0)),
                            ..Default::default()
                        }),
                        targets: vec![rv1::TargetRef {
                            object_id: target_id,
                            group_index: 0,
                            kind: rv1::TargetRefKind::Stack as i32,
                            expected_zone_change_generation: Some(captured_generation),
                            ..Default::default()
                        }],
                        ..Default::default()
                    })),
                },
            )
            .expect("cast a counter spell targeting the captured object");
        let top = engine.state.stack.last().expect("counter spell").clone();
        assert_eq!(
            top.targets[0].zone_change_generation,
            Some(captured_generation)
        );
        engine
            .state
            .zone_change_generation
            .insert(target_id, captured_generation + 1);
        assert!(engine.state.stack.iter().any(|item| item.id == target_id));

        let prior = OperationResults::default();
        let mut result = OperationResults::default();
        let mut events = Vec::new();
        let targets = [target_id];
        let outcome = {
            let mut cx = EffectCx {
                engine: &mut engine,
                events: &mut events,
                targets: &targets,
                targets_by_role: &[],
                target_receipts: &[],
                target_role_group_indices: &[],
                top: &top,
                controller: top.controller,
                affected_player: top.controller,
                spell_label: "Counterspell fixture",
                previous_effect_result: &prior,
                effect_result: &mut result,
                effect_index: 0,
                resume_previous_result: None,
                program_state: None,
            };
            counter_target_spell(
                &mut cx,
                SpellEffectKind::CounterTargetSpell {
                    spell_filter: Default::default(),
                    unless_controller_pays: Some(tricerules_card_model::Amount::Fixed(2)),
                    unless_controller_pays_by_cast_cost: None,
                    destination: tricerules_card_model::primitives::SpellCardDestination::Graveyard,
                },
            )
            .expect("resolve fixed-cost counter against stale captured incarnation")
        };

        assert!(matches!(outcome, EffectOutcome::Continue));
        assert!(matches!(
            result.value(|value| matches!(value, ProgramValue::CounterPaymentOutcome(_))),
            Some(ProgramValue::CounterPaymentOutcome(
                tricerules_card_model::primitives::CounterPaymentOutcome::NotOffered
            ))
        ));
        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.stack.iter().any(|item| item.id == target_id));
        assert!(!events.iter().any(|event| matches!(
            event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(_))
        )));
    }
}

pub(super) fn counter_triggering_stack_object_unless_pays(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(target) = cx.top.trigger_context.targeting_stack_object else {
        return Ok(EffectOutcome::Continue);
    };
    let deciding_player = cx
        .top
        .trigger_context
        .affected_player
        .ok_or(EngineError::Illegal(
            "Ward payer missing from trigger context",
        ))?;
    let ward_text = cx.top.ability_text.as_deref().unwrap_or("Ward").to_string();
    if cx
        .engine
        .state
        .player_idx(deciding_player)
        .is_none_or(|index| cx.engine.state.players[index].has_lost)
    {
        counter_stack_object_ref(cx.engine, target, &ward_text, cx.events)?;
        cx.effect_result
            .set(crate::state::ProgramValue::CounterPaymentOutcome(
                tricerules_card_model::primitives::CounterPaymentOutcome::ForcedUnpaid,
            ));
        return Ok(EffectOutcome::Continue);
    }
    let prompt = match &cost {
        ResolutionCost::DiscardCard { .. } => {
            format!("Discard a matching card to pay for {ward_text}, or decline.")
        }
        cost => format!(
            "{} for {ward_text}?",
            cost.payment_label()
                .ok_or(EngineError::Illegal("unsupported Ward cost"))?
        ),
    };
    let offer = cx.engine.offer_resolution_cost(
        crate::engine::payment::resolution_cost::CostOfferRequest {
            payer: deciding_player,
            // Ward's payment is relative to no source: the warded permanent is not an exclusion.
            source: (0, 0),
            cost,
            optional: true,
            mana_target: target.object_id,
            prompt_source: cx.top.id,
            prompt,
        },
    )?;
    let (payment, presentation) = match offer {
        crate::engine::payment::resolution_cost::CostOffer::Unaffordable => {
            // CR 702.21a: a cost that cannot be paid counters the triggering object.
            counter_stack_object_ref(cx.engine, target, &ward_text, cx.events)?;
            cx.effect_result
                .set(crate::state::ProgramValue::CounterPaymentOutcome(
                    tricerules_card_model::primitives::CounterPaymentOutcome::NotOffered,
                ));
            return Ok(EffectOutcome::Continue);
        }
        crate::engine::payment::resolution_cost::CostOffer::Prompt {
            payment,
            presentation,
        } => (payment, presentation),
    };
    let event = cx
        .engine
        .cost_payment_choice_event(deciding_player, 0, &presentation, &payment);
    cx.events.push(event);
    cx.events.push(ev_log(format!(
        "P{deciding_player} must decide whether to pay {ward_text}."
    )));
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        deciding_player,
        presentation,
        ResolutionContinuation::WardPayment {
            stack: cx.parked_stack(),
            ward: PendingWardPayment { target, payment },
        },
    ));
    if !cx
        .engine
        .state
        .stack
        .iter()
        .any(|item| item.id == cx.top.id)
    {
        cx.engine.state.stack.push(cx.top.clone());
    }
    Ok(EffectOutcome::Suspended)
}

pub(crate) fn stack_object_ref_present(engine: &GameEngine, target: StackObjectRef) -> bool {
    if !engine
        .state
        .stack
        .iter()
        .any(|item| item.id == target.object_id)
    {
        return false;
    }
    target.zone_change_generation.is_none_or(|generation| {
        engine
            .state
            .objects
            .get(&target.object_id)
            .is_some_and(|object| object.zone == Zone::Stack)
            && engine
                .state
                .zone_change_generation
                .get(&target.object_id)
                .copied()
                .unwrap_or(0)
                == generation
    })
}

pub(crate) fn counter_stack_object_ref(
    engine: &mut GameEngine,
    target: StackObjectRef,
    counter_label: &str,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<(), EngineError> {
    if !stack_object_ref_present(engine, target) {
        return Ok(());
    }
    counter_stack_object(engine, target.object_id, counter_label, events).map(|_| ())
}

/// Shared physical stack removal. Public authored effects retain their distinct spell/ability
/// vocabulary; this executor returns the exact removed item so a successful counter can feed a
/// generation-bound follow-up instruction without serializing private resolution state.
pub(crate) fn counter_stack_object(
    engine: &mut GameEngine,
    target_id: ObjectId,
    counter_label: &str,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<Option<StackItem>, EngineError> {
    remove_stack_object(
        engine,
        target_id,
        StackDeparture::Countered,
        Zone::Graveyard,
        counter_label,
        events,
    )
}

/// Exile one stack object without countering it, so "can't be countered" does not protect it
/// (CR 725.1b and the Time Stop rulings). An ability or a copy of a spell leaves no card behind.
pub(crate) fn exile_stack_object(
    engine: &mut GameEngine,
    target_id: ObjectId,
    label: &str,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<Option<StackItem>, EngineError> {
    remove_stack_object(
        engine,
        target_id,
        StackDeparture::Removed,
        Zone::Exile,
        label,
        events,
    )
}

/// The display name of a stack object for departure logs.
fn stack_object_label(engine: &GameEngine, target: &StackItem) -> String {
    engine
        .state
        .stack_presentations
        .get(&target.id)
        .and_then(|presentation| presentation.source_label.clone())
        .unwrap_or_else(|| {
            engine
                .registry
                .get(&target.card_id)
                .map(|definition| definition.name.as_str())
                .unwrap_or("spell")
                .to_owned()
        })
}

/// CR 113.6g: whether this spell itself has the stack-active static ability. A face-down spell has
/// none of its card's abilities (CR 708.4).
fn spell_has_static(
    registry: &'static CardRegistry,
    spell: &StackItem,
    wanted: &StaticAbilityDef,
) -> bool {
    spell.ability_text.is_none()
        && copying::stack_spell_face(registry, spell).is_some_and(|face| {
            face.static_abilities
                .iter()
                .any(|ability| ability.definition == *wanted)
        })
}

/// CR 101.2 / 707.10: whether "This spell can't be copied" applies to this spell.
pub(super) fn spell_cannot_be_copied(registry: &'static CardRegistry, spell: &StackItem) -> bool {
    spell_has_static(registry, spell, &StaticAbilityDef::SpellCannotBeCopied)
}

/// CR 101.2 / 701.6a: whether a "can't be countered" effect protects this stack object.
fn stack_object_cannot_be_countered(engine: &GameEngine, target: &StackItem) -> bool {
    spell_has_static(
        engine.registry,
        target,
        &StaticAbilityDef::SpellCannotBeCountered,
    ) || controller_static_protects_spell(engine, target)
        || engine
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter())
            .any(|&source| {
                engine
                    .active_static_ability_definitions(source)
                    .into_iter()
                    .any(|definition| {
                        matches!(
                            definition,
                            StaticAbilityDef::SpellsAndAbilitiesCannotBeCountered
                        )
                    })
            })
}

impl GameEngine {
    /// Retire a leaving item's Memory Jar cohort, unless a copy of the return trigger that is
    /// still on the stack shares it (CR 707.10).
    pub(in crate::engine) fn retire_memory_jar_cohort(&mut self, leaving: &StackItem) {
        let Some(key) = leaving.trigger_context.memory_jar_cohort else {
            return;
        };
        let shared = self.state.stack.iter().any(|item| {
            item.id != leaving.id && item.trigger_context.memory_jar_cohort == Some(key)
        });
        if !shared {
            self.state.memory_jar_cohorts.remove(&key);
        }
    }

    /// The tokens a leaving or resolving delayed trigger watches. The cohort retires with the
    /// last stack object that shares it (CR 707.10).
    pub(in crate::engine) fn take_observed_cohort(
        &mut self,
        leaving: &StackItem,
    ) -> Option<Vec<TriggerObjectRef>> {
        let key = leaving.observed_cohort_key()?;
        let shared = self
            .state
            .stack
            .iter()
            .any(|item| item.id != leaving.id && item.observed_cohort_key() == Some(key));
        if shared {
            self.state.observed_object_cohorts.get(&key).cloned()
        } else {
            self.state.observed_object_cohorts.remove(&key)
        }
    }

    /// Drop every record keyed to a copy that never reached the stack.
    pub(in crate::engine) fn discard_prospective_copy(&mut self, copy_id: ObjectId) {
        self.state.stack_presentations.remove(&copy_id);
        self.state.captured_activated_abilities.remove(&copy_id);
        self.state.captured_spell_copies.remove(&copy_id);
    }
}

/// Take one object off the stack and retire every engine record keyed to that stack object.
/// The card object (if any) is left in `Zone::Stack` for the caller's zone move.
pub(crate) fn detach_stack_item(engine: &mut GameEngine, target_id: ObjectId) -> Option<StackItem> {
    let pos = engine
        .state
        .stack
        .iter()
        .position(|item| item.id == target_id)?;
    let st = engine.state.stack.remove(pos);
    engine.clear_rebound_grant_for_stack_item(&st);
    engine.retire_memory_jar_cohort(&st);
    engine.refresh_captured_activated_ability(&st);
    engine.state.captured_activated_abilities.remove(&target_id);
    engine
        .state
        .millennium_calendar_state_trigger_stack_keys
        .remove(&target_id);
    engine.take_observed_cohort(&st);
    engine.refresh_captured_spell(&st);
    engine.state.captured_spell_copies.remove(&target_id);
    Some(st)
}

/// Remove one stack object whose card (if it has one) goes to a public zone that needs no
/// choice: the graveyard or exile. A countered object honours "can't be countered"; an ability
/// or a copy of a spell leaves no card behind (CR 707.10a). Flashback and harmonize exile the
/// card instead of any destination (CR 702.34a). Hand and library destinations go through
/// [`depart_stack_spell`] so the CR 903.9b commander replacement can apply.
fn remove_stack_object(
    engine: &mut GameEngine,
    target_id: ObjectId,
    departure: StackDeparture,
    destination: Zone,
    label: &str,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<Option<StackItem>, EngineError> {
    debug_assert!(matches!(destination, Zone::Graveyard | Zone::Exile));
    let Some(target) = engine
        .state
        .stack
        .iter()
        .find(|item| item.id == target_id)
        .cloned()
    else {
        return Ok(None);
    };
    let target_name = stack_object_label(engine, &target);
    if departure == StackDeparture::Countered && stack_object_cannot_be_countered(engine, &target) {
        events.push(ev_log(format!("{label} cannot counter {target_name}")));
        return Ok(None);
    }
    let st = detach_stack_item(engine, target_id)
        .ok_or(EngineError::ProgramInvariant("a found stack item vanished"))?;
    events.push(rv1::RuledEvent {
        ev: Some(match departure {
            StackDeparture::Countered => {
                rv1::ruled_event::Ev::StackObjectCountered(rv1::StackObjectCountered {
                    object_id: target_id,
                })
            }
            StackDeparture::Removed => {
                rv1::ruled_event::Ev::StackObjectRemoved(rv1::StackObjectRemoved {
                    object_id: target_id,
                })
            }
        }),
    });
    if st.ability_text.is_none() && !st.is_copy {
        let owner = engine.state.objects.get(&st.id).map(|object| object.owner);
        let destination = if st.cast_method.exiles_on_leave_stack() {
            Zone::Exile
        } else {
            destination
        };
        move_object_to_zone(&mut engine.state, engine.registry, st.id, destination, None)?;
        if let Some(owner) = owner {
            events.push(permanent_moved_event(
                &engine.state,
                st.id,
                owner,
                if destination == Zone::Exile {
                    rv1::permanent_moved::Destination::Exile
                } else {
                    rv1::permanent_moved::Destination::Graveyard
                },
            ));
        }
    }
    events.push(ev_log(match departure {
        StackDeparture::Countered => format!("{label} counters {target_name}"),
        StackDeparture::Removed => format!("{label} removes {target_name} from the stack"),
    }));
    engine.check_millennium_calendar_state_triggers();
    Ok(Some(st))
}

/// One authored spell departure: Counterspell, Dissipate, Remand, Lapse of Certainty and Take It
/// Back share this executor and differ only in `departure` and `destination`. "Can't be
/// countered" keeps a countered spell on the stack (Remand's ruling: nothing is returned); a
/// return is not a counter and moves even that spell (Take It Back's ruling).
pub(super) fn depart_stack_spell(
    cx: &mut EffectCx<'_>,
    target_id: ObjectId,
    departure: StackDeparture,
    destination: SpellCardDestination,
) -> Result<EffectOutcome, EngineError> {
    let Some(target) = cx
        .engine
        .state
        .stack
        .iter()
        .find(|item| item.id == target_id)
        .cloned()
    else {
        return Ok(EffectOutcome::Continue);
    };
    let owner_zone = match destination {
        SpellCardDestination::Graveyard => None,
        SpellCardDestination::Exile => None,
        SpellCardDestination::OwnersHand => Some(OwnerZoneDestination::Hand),
        SpellCardDestination::OwnersLibraryTop => {
            Some(OwnerZoneDestination::Library(LibraryPlacement::Top))
        }
        SpellCardDestination::OwnersLibraryBottom => {
            Some(OwnerZoneDestination::Library(LibraryPlacement::Bottom))
        }
    };
    // A copy or ability has no card to move, and flashback/harmonize exile the card instead of
    // any destination: none of those reach a hand or library, so none can involve a choice.
    let has_owner_zone_card = target.ability_text.is_none()
        && !target.is_copy
        && !target.cast_method.exiles_on_leave_stack();
    let Some(owner_zone) = owner_zone.filter(|_| has_owner_zone_card) else {
        let zone = if destination == SpellCardDestination::Exile {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        // A copy sent to a hand or library would cease to exist there (CR 707.10a, 704.5e);
        // it leaves the stack without reaching any card zone.
        remove_stack_object(
            cx.engine,
            target_id,
            departure,
            zone,
            cx.spell_label,
            cx.events,
        )?;
        return Ok(EffectOutcome::Continue);
    };
    if departure == StackDeparture::Countered
        && stack_object_cannot_be_countered(cx.engine, &target)
    {
        let name = stack_object_label(cx.engine, &target);
        cx.events
            .push(ev_log(format!("{} cannot counter {name}", cx.spell_label)));
        return Ok(EffectOutcome::Continue);
    }
    super::battlefield_returns::begin_owner_zone_move(
        cx,
        vec![target_id],
        owner_zone,
        Vec::new(),
        departure,
    )
}

/// Take It Back: return the exact targeted spell, if that incarnation is still on the stack.
pub(super) fn return_target_spell_to_owners_hand(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ReturnTargetSpellToOwnersHand { .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(&target_id) = cx.targets.first() else {
        return Ok(EffectOutcome::Continue);
    };
    let matching_target_refs = cx
        .target_receipts
        .iter()
        .filter(|target| target.object_id == target_id)
        .collect::<Vec<_>>();
    if !counter_target_refs_are_current(cx.engine, &matching_target_refs) {
        return Ok(EffectOutcome::Continue);
    }
    depart_stack_spell(
        cx,
        target_id,
        StackDeparture::Removed,
        SpellCardDestination::OwnersHand,
    )
}

/// Chimil and Rhythm of the Wild protect spells by their live controller and the spell's
/// current stack characteristics. This check belongs at counter resolution; it does not affect
/// target legality, so counterspells can still target those spells and finish their other effects.
fn controller_static_protects_spell(engine: &GameEngine, target: &StackItem) -> bool {
    if target.ability_text.is_some() {
        return false;
    }
    engine
        .state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .any(|source_id| {
            if engine.controller_of(source_id) != Some(target.controller) {
                return false;
            }
            engine
                .active_static_ability_definitions(source_id)
                .into_iter()
                .any(|definition| {
                    let StaticAbilityDef::ControllerSpellsCannotBeCountered { spell_filter } =
                        definition
                    else {
                        return false;
                    };
                    super::super::targeting::stack_spell_target_legal(
                        &engine.state,
                        engine.registry,
                        target.id,
                        &spell_filter,
                        target.controller,
                    )
                })
        })
}

pub(super) fn counter_target_ability(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CounterTargetAbility = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(&target_id) = cx.targets.first() else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(countered) = counter_stack_object(cx.engine, target_id, cx.spell_label, cx.events)?
    else {
        return Ok(EffectOutcome::Continue);
    };
    if let Some(source_id) = countered.source_permanent_id {
        cx.effect_result
            .set(crate::state::ProgramValue::CounteredAbilitySource(
                (vec![TriggerObjectRef {
                    object_id: source_id,
                    zone_change_generation: countered.source_zone_change,
                    controller_at_event: countered.controller,
                }])
                .into_iter()
                .next(),
            ));
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn copy_triggering_activated_ability(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let reference =
        cx.top
            .trigger_context
            .activated_stack_object
            .ok_or(EngineError::ProgramInvariant(
                "copy trigger lacks an activated-ability occurrence",
            ))?;
    // The parent Program can resume after a copy-target prompt and must still prove its input.
    // Its normal stack-exit path, rather than the copy operation, retires this receipt.
    let receipt = cx
        .engine
        .state
        .captured_activated_abilities
        .get(&cx.top.id)
        .cloned()
        .ok_or(EngineError::ProgramInvariant(
            "copy trigger lacks its activated-ability receipt",
        ))?;
    if reference.zone_change_generation.is_some() || reference.object_id != receipt.item.id {
        return Err(EngineError::ProgramInvariant(
            "copy trigger receipt identity mismatch",
        ));
    }
    let live = cx.engine.state.stack.iter().find(|item| {
        item.id == reference.object_id && !item.is_copy && item.activated_ability.is_some()
    });
    let original = live.cloned().unwrap_or(receipt.item);
    let presentation = live
        .and_then(|item| cx.engine.state.stack_presentations.get(&item.id))
        .cloned()
        .unwrap_or(receipt.presentation);
    copy_ability(cx, original, presentation)
}

/// CR 707.10: "Copy target instant spell, sorcery spell, activated ability, or triggered ability."
/// The copying effect waits while the copy's controller chooses new targets, so its later
/// instructions run after the copy is on the stack.
pub(super) fn copy_target_spell_or_ability(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let Some(original) = cx
        .targets
        .first()
        .and_then(|id| cx.engine.state.stack.iter().find(|item| item.id == *id))
        .cloned()
    else {
        return Ok(EffectOutcome::Continue);
    };
    if original.ability_text.is_none() {
        let parent = Some(Box::new(cx.parked_stack()));
        return copy_spell(cx, original, 1, None, parent);
    }
    let presentation = cx
        .engine
        .state
        .stack_presentations
        .get(&original.id)
        .cloned()
        .unwrap_or_default();
    copy_ability(cx, original, presentation)
}

/// Put a copy of an activated or triggered ability on the stack under the copying effect's
/// controller, who may choose new targets first (CR 707.10c). The copy keeps the original's modes,
/// X, source and event context, and is neither activated nor triggered.
fn copy_ability(
    cx: &mut EffectCx<'_>,
    original: StackItem,
    presentation: StackPresentation,
) -> Result<EffectOutcome, EngineError> {
    let copy_id = cx.engine.state.next_object_id;
    cx.engine.state.next_object_id += 1;
    let mut copy = original.clone();
    copy.id = copy_id;
    copy.controller = cx.controller;
    copy.is_copy = true;
    copy.mana_spent_to_cast = Default::default();
    copy.phyrexian_symbols_paid_with_life = 0;
    copy.cast_condition_results.clear();
    copy.cast_occurrence = None;
    copy.cast_by = None;
    copy.exiled_cohorts.clear();
    copy.chaos_warp_owner_instructions.clear();
    copy.resolution_branch_choices.clear();
    cx.engine
        .state
        .stack_presentations
        .insert(copy_id, presentation.clone());
    // A trigger that itself copies a spell or ability resolves from a receipt keyed to it.
    let state = &mut cx.engine.state;
    if let Some(receipt) = state
        .captured_activated_abilities
        .get(&original.id)
        .cloned()
    {
        state.captured_activated_abilities.insert(copy_id, receipt);
    }
    if let Some(receipt) = state.captured_spell_copies.get(&original.id).cloned() {
        state.captured_spell_copies.insert(copy_id, receipt);
    }

    if copy.chosen_targets().next().is_some() {
        let parent = Box::new(cx.parked_stack());
        cx.engine.begin_copy_target_choices(
            vec![ParkedStackResolution::dedicated(copy)],
            original.id,
            Some(parent),
            cx.events,
        )?;
        return Ok(EffectOutcome::Suspended);
    }

    let description = presentation
        .source_label
        .clone()
        .unwrap_or_else(|| "Ability".to_string());
    let annotation = copy
        .ability_text
        .as_ref()
        .map(|text| format!("{text} (copy)"))
        .unwrap_or_else(|| "(copy)".to_string());
    let ability_source = copy.source_permanent_id.and_then(|source_id| {
        cx.engine
            .public_stack_ability_source(source_id, copy.source_zone_change)
    });
    let (chosen_mode_indices, chosen_mode_labels, chosen_mode_presentations) =
        super::super::presentation::ability_stack_mode_presentation(
            cx.engine.registry,
            copy.ability_modal(),
            copy.ability_text.as_deref().unwrap_or("Ability"),
            &copy.chosen_modes,
            presentation.primary.as_ref(),
        )
        .map_err(EngineError::ProgramInvariant)?;
    let is_triggered = copy.is_triggered;
    cx.engine.state.stack.push(copy);
    cx.engine.state.passes_since_stack_change = 0;
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::StackPushed(rv1::StackPushed {
            object_id: copy_id,
            face_down: false,
            description: description.clone(),
            targets: Vec::new(),
            ability_annotation: annotation,
            card_id: String::new(),
            card_display_name: String::new(),
            is_prepare_spell: false,
            is_copy: true,
            is_triggered,
            copy_source_object_id: original.id,
            chosen_mode_indices,
            chosen_mode_labels,
            chosen_cast_cost_labels: Vec::new(),
            source_token_identity: presentation.source_token_identity,
            primary_presentation: presentation.primary,
            chosen_mode_presentations,
            chosen_cast_cost_presentations: presentation.chosen_cast_costs,
            prototyped: false,
            ability_controller_player_id: Some(cx.controller),
            ability_source,
        })),
    });
    cx.events.push(ev_log(format!(
        "{} copies {description} (P{})",
        cx.spell_label, cx.controller
    )));
    let targeting = cx.engine.targets_chosen_event(
        cx.controller,
        TargetingSourceKind::Ability,
        StackObjectRef {
            object_id: copy_id,
            zone_change_generation: None,
        },
        Vec::new(),
    );
    cx.engine.fire_triggers(&[targeting], cx.events);
    Ok(EffectOutcome::Continue)
}

/// "That spell" of a trigger that copies the spell it saw cast. One still on the stack is read as
/// it is now, for example with targets changed since it was cast; otherwise as it last was there
/// (CR 608.2h).
pub(super) fn take_triggering_spell(cx: &mut EffectCx<'_>) -> Option<StackItem> {
    let state = &mut cx.engine.state;
    let captured = state.captured_spell_copies.remove(&cx.top.id)?;
    let live = state
        .stack
        .iter()
        .find(|spell| spell.id == captured.id && spell.cast_occurrence == captured.cast_occurrence);
    Some(live.cloned().unwrap_or(captured))
}

pub(super) fn copy_target_spell(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    match effect {
        SpellEffectKind::CopyTargetSpell {
            count,
            copy_exception,
            ..
        } => {
            let Some(original) = cx
                .targets
                .first()
                .and_then(|id| cx.engine.state.stack.iter().find(|spell| spell.id == *id))
                .cloned()
            else {
                return Ok(EffectOutcome::Continue);
            };
            // Later instructions wait until this copy is on the stack (CR 608.2c).
            let parent = Some(Box::new(cx.parked_stack()));
            copy_spell(cx, original, count, copy_exception, parent)
        }
        SpellEffectKind::CopyTriggeringSpell { count } => match take_triggering_spell(cx) {
            Some(original) => copy_spell(cx, original, count, None, None),
            None => Ok(EffectOutcome::Continue),
        },
        _ => Err(EngineError::Illegal("resolution dispatch mismatch")),
    }
}

/// Copy one spell `count` times. With a `parent`, a target choice suspends the copying effect
/// until the copy is on the stack; without one the choice waits beside its finished resolution.
fn copy_spell(
    cx: &mut EffectCx<'_>,
    mut src: StackItem,
    count: u32,
    copy_exception: Option<tricerules_card_model::TokenCopyException>,
    parent: Option<Box<ParkedStackResolution>>,
) -> Result<EffectOutcome, EngineError> {
    if spell_cannot_be_copied(cx.engine.registry, &src) {
        cx.events.push(ev_log(format!(
            "{} can't be copied.",
            stack_object_label(cx.engine, &src)
        )));
        return Ok(EffectOutcome::Continue);
    }
    src.copy_exceptions.extend(
        copy_exception
            .map(|exception| AppliedCopyException::by(cx.engine.registry, cx.top, exception)),
    );
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let controller = cx.controller;
    let spell_label = cx.spell_label;

    // CR 707.10: create `count` copies of the target spell on the stack, each
    // controlled by this spell's controller. The copy is not cast (no mana/cast
    // triggers) and ceases to exist after resolving (handled by `is_copy`). It uses
    // the original's chosen X and face. CR 707.10c: the copy's controller may choose
    // new targets for each copy; if the copied spell has targets, we prompt before
    // placing the copy on the stack. Targeted copies are queued so every copy
    // gets its own choice before priority returns.
    // CR 707.2 / 708.2: a face-down spell's copy has only the face-down characteristics, never
    // the concealed card's, so it uses the rules definition that lists them.
    let face_down = src.cast_method == SpellCastMethod::Disguise;
    if face_down {
        src.card_id = tricerules_card_model::face_down::FACE_DOWN_WARD_2_ID.into();
        src.face_index = 0;
    }
    let copied_name = if face_down {
        super::super::face_down::FACE_DOWN_SPELL_DESCRIPTION.to_string()
    } else {
        engine
            .registry
            .get(&src.card_id)
            .and_then(|d| d.face(src.face_index))
            .map(|f| f.name.to_string())
            .unwrap_or_else(|| src.card_id.clone())
    };
    let target_count = if src.chosen_modes.is_empty() {
        src.targets.len()
    } else {
        src.chosen_modes.iter().map(|mode| mode.targets.len()).sum()
    };
    let needs_target_choice = target_count > 0;
    let copied_face = engine
        .registry
        .get(&src.card_id)
        .and_then(|definition| definition.face(src.face_index));
    let copied_modal = copied_face.and_then(|face| face.modal_spell.as_ref());
    let (chosen_mode_indices, chosen_mode_labels) = if src.chosen_modes.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let modal = copied_modal.ok_or(EngineError::Illegal(
            "copied modal spell has no mode definition",
        ))?;
        let indices = src
            .chosen_modes
            .iter()
            .map(|chosen| {
                modal
                    .mode_index(&chosen.mode_id)
                    .map(|index| index as u32)
                    .ok_or(EngineError::Illegal("copied modal mode no longer exists"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let labels = src
            .chosen_modes
            .iter()
            .map(|chosen| {
                modal
                    .mode_by_id(&chosen.mode_id)
                    .map(|mode| mode_fallback(&copied_name, &mode.mode_id))
                    .ok_or(EngineError::Illegal("copied modal mode no longer exists"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        (indices, labels)
    };
    let mut target_choice_copies = Vec::new();
    for _ in 0..count {
        let copy_id = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let copy_presentation = engine
            .state
            .stack_presentations
            .get(&src.id)
            .cloned()
            .unwrap_or_default();
        engine
            .state
            .stack_presentations
            .insert(copy_id, copy_presentation.clone());
        let copy_template = StackItem {
            phyrexian_symbols_paid_with_life: 0,
            mana_spent_to_cast: Default::default(),
            id: copy_id,
            controller,
            card_id: src.card_id.clone(),
            prototyped: src.prototyped,
            targets: src.targets.clone(),
            ability_text: None,
            source_permanent_id: None,
            source_owner: None,
            source_zone_change: 0,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: None,
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: false,
            is_copy: true,
            chosen_x: src.chosen_x,
            face_index: src.face_index,
            chosen_modes: src.chosen_modes.clone(),
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: None,
            cast_cost_receipts: src.cast_cost_receipts.clone(),
            payment_result: src.payment_result.clone(),
            exiled_cohorts: Default::default(),
            copy_exceptions: src.copy_exceptions.clone(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: src.blight_receipts.clone(),
            // CR 707.2: the copy has the original's characteristics and choices. `None`
            // for every spell today, but copying inherits it rather than dropping it.
            trigger_context: src.trigger_context,
            // CR 707.10 copies the Warp, Sneak or Mayhem choice, and a face-down spell's
            // copy keeps the face-down characteristics Disguise stands for; Flashback/Harmonize
            // stack-exit replacements still belong only to the spell actually cast that way.
            cast_method: if matches!(
                src.cast_method,
                SpellCastMethod::Warp
                    | SpellCastMethod::Sneak
                    | SpellCastMethod::Mayhem
                    | SpellCastMethod::Disguise
            ) {
                src.cast_method
            } else {
                SpellCastMethod::Normal
            },
            returned_attacker_assignment: src.returned_attacker_assignment,
        };
        if needs_target_choice {
            target_choice_copies.push(ParkedStackResolution::dedicated(copy_template));
        } else {
            engine.state.stack.push(copy_template);
            events.push(rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::StackPushed(rv1::StackPushed {
                    object_id: copy_id,
                    face_down,
                    description: copied_name.clone(),
                    targets: src
                        .targets
                        .iter()
                        .map(|target| rv1::TargetRef {
                            counter_amount: target.counter_amount,
                            object_id: target.object_id,
                            damage_amount: target.damage_amount,
                            group_index: target.group_index,
                            kind: target.kind,
                            expected_zone_change_generation: target.zone_change_generation,
                        })
                        .collect(),
                    ability_annotation: "(copy)".to_string(),
                    card_id: if face_down {
                        String::new()
                    } else {
                        src.card_id.clone()
                    },
                    card_display_name: if face_down {
                        String::new()
                    } else {
                        engine
                            .registry
                            .get(&src.card_id)
                            .and_then(|definition| definition.face_display_name(src.face_index))
                            .unwrap_or(&copied_name)
                            .to_string()
                    },
                    is_prepare_spell: engine
                        .registry
                        .get(&src.card_id)
                        .is_some_and(|d| d.layout == Layout::Preparation && src.face_index == 1),
                    is_copy: true,
                    is_triggered: false,
                    copy_source_object_id: src.id,
                    chosen_mode_indices: chosen_mode_indices.clone(),
                    chosen_mode_labels: chosen_mode_labels.clone(),
                    chosen_cast_cost_labels: src
                        .cast_cost_receipts
                        .iter()
                        .map(|receipt| receipt.label.clone())
                        .collect(),
                    source_token_identity: None,
                    primary_presentation: copy_presentation.primary,
                    chosen_mode_presentations: copy_presentation.chosen_modes,
                    chosen_cast_cost_presentations: copy_presentation.chosen_cast_costs,
                    prototyped: src.prototyped,
                    ability_controller_player_id: None,
                    ability_source: None,
                })),
            });
            events.push(ev_log(format!(
                "{spell_label} copies {copied_name} (P{controller})"
            )));
            let copied = engine.committed_spell_copy_event(copy_id)?;
            let targeting = engine.targets_chosen_event(
                controller,
                TargetingSourceKind::SpellCopy,
                StackObjectRef {
                    object_id: copy_id,
                    zone_change_generation: None,
                },
                src.targets.clone(),
            );
            engine.fire_triggers(&[copied, targeting], events);
        }
    }
    if !target_choice_copies.is_empty() {
        let suspends = parent.is_some();
        engine.begin_copy_target_choices(target_choice_copies, src.id, parent, events)?;
        if suspends {
            return Ok(EffectOutcome::Suspended);
        }
    }

    Ok(EffectOutcome::Continue)
}

/// CR 115.7a: "Change the target of target spell or ability with a single target."
pub(super) fn change_target_of_spell_or_ability(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let Some(&affected) = cx.targets.first() else {
        return Ok(EffectOutcome::Continue);
    };
    let stack = cx.parked_stack();
    Ok(
        if cx
            .engine
            .publish_change_target(stack, affected, cx.events)?
        {
            EffectOutcome::Suspended
        } else {
            EffectOutcome::Continue
        },
    )
}

#[cfg(test)]
mod cast_color_tests {
    use super::*;

    /// Internal executor coverage of copying a permanent spell without casting it.
    #[test]
    fn pentad_prism_uncast_copy_factory_clears_actual_paid_colors_before_token_entry() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            202_610_240,
            &[0, 1],
            20,
            Some(vec![
                vec!["pentad_prism".into(); 20],
                vec!["island".into(); 20],
            ]),
            true,
        )
        .unwrap();
        engine.state.opening = None;
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        engine.state.players[0].mana_pool.ordinary_mut().white = 1;
        engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
        engine
            .apply_scenario_command(
                0,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                        cast_method: rv1::CastMethod::Normal as i32,
                        source: Some(rv1::CastSource {
                            location: Some(rv1::cast_source::Location::HandIndex(0)),
                            ..Default::default()
                        }),
                        ..Default::default()
                    })),
                },
            )
            .unwrap();
        let original = engine.state.stack.last().unwrap().clone();
        assert_eq!(original.mana_spent_to_cast.colors.count(), 2);
        assert!(original.cast_occurrence.is_some());
        let mut events = Vec::new();
        let mut result = OperationResults::default();
        let prior = OperationResults::default();
        let targets = [original.id];
        let mut cx = EffectCx {
            engine: &mut engine,
            events: &mut events,
            targets: &targets,
            targets_by_role: &[],
            target_receipts: &[],
            target_role_group_indices: &[],
            top: &original,
            controller: 0,
            affected_player: 0,
            spell_label: "internal copy fixture",
            previous_effect_result: &prior,
            effect_result: &mut result,
            effect_index: 0,
            resume_previous_result: None,
            program_state: None,
        };
        copy_target_spell(
            &mut cx,
            SpellEffectKind::CopyTargetSpell {
                count: 1,
                copy_exception: None,
                spell_filter: Default::default(),
            },
        )
        .unwrap();
        let copy = engine.state.stack.last().unwrap();
        let copy_id = copy.id;
        assert_ne!(copy_id, original.id);
        assert!(copy.is_copy);
        assert!(copy.cast_occurrence.is_none());
        assert_eq!(copy.mana_spent_to_cast.colors.count(), 0);
        assert!(!engine.state.objects.contains_key(&copy_id));
        assert_eq!(engine.state.stack[0].mana_spent_to_cast.colors.count(), 2);
        for expected in [copy_id, original.id] {
            for _ in 0..2 {
                let actor = engine.state.priority_player_id();
                engine
                    .apply_scenario_command(
                        actor,
                        &rv1::RuledCommand {
                            cmd: Some(rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {})),
                        },
                    )
                    .unwrap();
            }
            assert_eq!(engine.state.objects[&expected].zone, Zone::Battlefield);
            assert_eq!(
                engine.state.objects[&expected].counter_count(CounterKind::Charge),
                if expected == copy_id { 0 } else { 2 }
            );
            if expected == copy_id {
                assert!(engine.state.objects[&expected].is_token());
                assert_eq!(engine.state.objects[&original.id].zone, Zone::Stack);
            }
        }
        assert!(engine.state.stack.is_empty());
    }

    /// Internal executor coverage of copying a permanent spell without casting it.
    #[test]
    fn compleated_history_uncast_copy_factory_clears_payment() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            2_026_110_204,
            &[0, 1],
            20,
            Some(vec![
                vec!["phyrexian_metamorph".into(); 20],
                vec!["island".into(); 20],
            ]),
            true,
        )
        .expect("registered Metamorph copy executor fixture");
        engine.state.opening = None;
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;

        let candidate_id = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let candidate_definition = engine
            .registry
            .get("grizzly_bears")
            .expect("registered creature copy source");
        engine.state.objects.insert(
            candidate_id,
            new_object_from_card(
                candidate_id,
                1,
                &candidate_definition.id,
                Zone::Battlefield,
                candidate_definition.primary_face(),
            ),
        );
        engine.state.players[1].battlefield.push(candidate_id);
        engine.state.zone_change_generation.insert(candidate_id, 1);

        engine.state.players[0].mana_pool.ordinary_mut().colorless = 3;
        engine
            .apply_scenario_command(
                0,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                        cast_method: rv1::CastMethod::Normal as i32,
                        source: Some(rv1::CastSource {
                            location: Some(rv1::cast_source::Location::HandIndex(0)),
                            ..Default::default()
                        }),
                        flex_payments: vec![rv1::FlexPipPayment {
                            pip_index: 1,
                            pay_life: true,
                            mana_color: 0,
                        }],
                        ..Default::default()
                    })),
                },
            )
            .expect("pay one actual Metamorph Phyrexian symbol with two life");
        let original = engine.state.stack.last().unwrap().clone();
        assert!(original.cast_occurrence.is_some());
        assert_eq!(engine.state.players[0].life, 18);
        let original_value = crate::diagnostic_json::to_value(&original)
            .expect("serialize actual Metamorph stack item");
        assert_eq!(
            original_value["phyrexian_symbols_paid_with_life"].as_u64(),
            Some(1)
        );

        let mut events = Vec::new();
        let mut result = OperationResults::default();
        let prior = OperationResults::default();
        let targets = [original.id];
        let mut cx = EffectCx {
            engine: &mut engine,
            events: &mut events,
            targets: &targets,
            targets_by_role: &[],
            target_receipts: &[],
            target_role_group_indices: &[],
            top: &original,
            controller: 0,
            affected_player: 0,
            spell_label: "internal Compleated copy fixture",
            previous_effect_result: &prior,
            effect_result: &mut result,
            effect_index: 0,
            resume_previous_result: None,
            program_state: None,
        };
        copy_target_spell(
            &mut cx,
            SpellEffectKind::CopyTargetSpell {
                count: 1,
                copy_exception: None,
                spell_filter: Default::default(),
            },
        )
        .expect("production uncast spell copy factory");

        let copy = engine
            .state
            .stack
            .last()
            .expect("uncast spell copy on stack");
        let copy_id = copy.id;
        assert_ne!(copy_id, original.id);
        assert!(copy.is_copy);
        assert!(copy.cast_occurrence.is_none());
        let copy_value =
            crate::diagnostic_json::to_value(copy).expect("serialize actual uncast Metamorph copy");
        assert_eq!(
            copy_value["phyrexian_symbols_paid_with_life"].as_u64(),
            Some(0)
        );
        let original_after_copy = engine
            .state
            .stack
            .iter()
            .find(|item| item.id == original.id)
            .expect("original cast remains below the copy");
        let original_after_copy_value = crate::diagnostic_json::to_value(original_after_copy)
            .expect("serialize original after uncast copy creation");
        assert_eq!(
            original_after_copy_value["phyrexian_symbols_paid_with_life"].as_u64(),
            Some(1)
        );

        for _ in 0..2 {
            let actor = engine.state.priority_player_id();
            engine
                .apply_scenario_command(
                    actor,
                    &rv1::RuledCommand {
                        cmd: Some(rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {})),
                    },
                )
                .expect("resolve the copied permanent until its entry prompt");
        }
        assert_eq!(engine.state.players[0].life, 18);
        let pending = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("copied Metamorph parks for its entry copy choice");
        assert_eq!(
            pending.presentation.choice_kind,
            rv1::ChoiceKind::CopySource
        );
        assert!(pending.presentation.candidates.contains(&candidate_id));
        let copied_entry_value = match engine.state.pending_replacement_event.as_ref() {
            Some(crate::engine::replacement::PendingReplacementEvent::BattlefieldEntry(entry)) => {
                crate::diagnostic_json::to_value(&entry.event)
                    .expect("serialize uncast copy's parked battlefield entry")
            }
            _ => panic!("uncast permanent copy should park a battlefield entry"),
        };
        assert_eq!(
            copied_entry_value["phyrexian_symbols_paid_with_life"].as_u64(),
            Some(0)
        );
    }
}
