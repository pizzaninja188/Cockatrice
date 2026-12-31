use super::*;

pub(super) fn put_poison_counters_on_target_player(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PutPoisonCountersOnTargetPlayer { count, .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(&target_id) = cx
        .targets_by_role
        .first()
        .and_then(|targets| targets.first())
    else {
        return Ok(EffectOutcome::Continue);
    };
    let receipt = cx
        .target_receipt_in_role(target_id, 0)
        .ok_or(EngineError::Illegal("fixed poison target receipt missing"))?;
    if count == 0
        || receipt.kind != rv1::TargetRefKind::Player as i32
        || receipt.zone_change_generation.is_some()
        || receipt.counter_amount != 0
        || receipt.damage_amount != 0
        || !cx.target_is_current_in_role(target_id, 0)
    {
        return Err(EngineError::Illegal(
            "fixed poison requires one current player target",
        ));
    }
    let target_player = target_id as PlayerId;
    let proposal = cx
        .engine
        .proposed_player_counter_placement(
            cx.controller,
            target_player,
            [(CounterKind::Poison, count)],
            super::super::continuous::CounterPlacementOrigin::Effect,
        )
        .ok_or(EngineError::Illegal("fixed poison recipient unavailable"))?;
    let completion = crate::state::CounterPlacementCompletion::TargetedPoison {
        stack_id: cx.top.id,
        leaf_index: cx.effect_index,
        controller: cx.controller,
        target_player,
        count,
    };
    *cx.effect_result = cx.resume_previous_result.cloned().unwrap_or_default();
    let mut stack = cx.parked_stack();
    stack.set_flat_tail(cx.effect_index.checked_add(1), cx.effect_result.clone());
    if cx
        .engine
        .begin_counter_placement_batch(vec![proposal], stack, completion, cx.events)?
        .is_some()
    {
        Ok(EffectOutcome::Continue)
    } else {
        Ok(EffectOutcome::Suspended)
    }
}

pub(super) fn poison_target_up_to_nine(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    let Some(&target_id) = cx
        .targets_by_role
        .first()
        .and_then(|targets| targets.first())
    else {
        return Ok(EffectOutcome::Continue);
    };
    let receipt = cx
        .target_receipt_in_role(target_id, 0)
        .ok_or(EngineError::Illegal("poison player receipt is missing"))?;
    if receipt.kind != rv1::TargetRefKind::Player as i32
        || receipt.zone_change_generation.is_some()
        || !cx.target_is_current_in_role(target_id, 0)
    {
        return Err(EngineError::Illegal(
            "poison target must be a current player receipt",
        ));
    }
    let target_player = target_id as PlayerId;
    let index = cx
        .engine
        .state
        .player_idx(target_player)
        .ok_or(EngineError::Illegal("poison target is missing"))?;
    let poison_before = cx.engine.state.players[index]
        .counters
        .get(&CounterKind::Poison)
        .copied()
        .unwrap_or(0);
    if poison_before >= 9 {
        return Ok(EffectOutcome::Continue);
    }
    let proposal = cx
        .engine
        .proposed_player_counter_placement(
            cx.controller,
            target_player,
            [(CounterKind::Poison, 9 - poison_before)],
            super::super::continuous::CounterPlacementOrigin::Effect,
        )
        .ok_or(EngineError::Illegal("poison recipient became unavailable"))?;
    let completion = crate::state::CounterPlacementCompletion::PoisonTargetUpToNine {
        stack_id: cx.top.id,
        leaf_index: cx.effect_index,
        controller: cx.controller,
        target_player,
        poison_before,
    };
    *cx.effect_result = cx.resume_previous_result.cloned().unwrap_or_default();
    let mut stack = cx.parked_stack();
    stack.set_flat_tail(cx.effect_index.checked_add(1), cx.effect_result.clone());
    if cx
        .engine
        .begin_counter_placement_batch(vec![proposal], stack, completion, cx.events)?
        .is_some()
    {
        Ok(EffectOutcome::Continue)
    } else {
        Ok(EffectOutcome::Suspended)
    }
}

/// "Distribute N counters among any number of ..." with the division made now (CR 608.2d).
pub(super) fn distribute_counters_among(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DistributeCountersAmong {
        counter,
        count,
        filter,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let mut distribution = crate::state::PendingCounterDistribution {
        counter,
        count,
        filter,
        candidate_generations: Vec::new(),
        assigned: Vec::new(),
    };
    // Dividing among any number of permanents is always a choice while there is one to choose.
    if cx
        .engine
        .advance_counter_distribution(cx.top, &mut distribution)
    {
        let stack = cx.parked_stack();
        cx.engine
            .park_counter_distribution(stack, distribution, cx.events);
        return Ok(EffectOutcome::Suspended);
    }
    Ok(EffectOutcome::Continue)
}

fn resolve_counter_placements(
    cx: &mut EffectCx<'_>,
    placements: Vec<super::super::replacement::ProposedCounterPlacement>,
) -> Result<EffectOutcome, EngineError> {
    let result = cx.engine.begin_counter_placement_batch(
        placements,
        cx.parked_stack(),
        crate::state::CounterPlacementCompletion::StackEffect {
            spell_label: cx.spell_label.to_owned(),
        },
        cx.events,
    )?;
    if let Some(receipts) = result {
        cx.effect_result.record_counter_placements(receipts);
        Ok(EffectOutcome::Continue)
    } else {
        Ok(EffectOutcome::Suspended)
    }
}

fn materialize_resolving_duration(
    cx: &EffectCx<'_>,
    ordinary_source_id: Option<ObjectId>,
    duration: ResolvingEffectDuration,
) -> Option<(Option<ObjectId>, EffectDuration)> {
    match duration {
        ResolvingEffectDuration::Indefinite => {
            Some((ordinary_source_id, EffectDuration::Indefinite))
        }
        ResolvingEffectDuration::UntilEndOfTurn => {
            Some((ordinary_source_id, EffectDuration::UntilEndOfTurn))
        }
        ResolvingEffectDuration::UntilControllerNextTurn => Some((
            ordinary_source_id,
            EffectDuration::UntilTurnStart(cx.controller),
        )),
        ResolvingEffectDuration::WhileSourceOnBattlefield => {
            let source_id = cx.top.source_permanent_id?;
            let source_is_current = cx
                .engine
                .state
                .objects
                .get(&source_id)
                .is_some_and(|source| source.zone == Zone::Battlefield)
                && cx
                    .engine
                    .state
                    .zone_change_generation
                    .get(&source_id)
                    .copied()
                    .unwrap_or(0)
                    == cx.top.source_zone_change;
            source_is_current.then_some((Some(source_id), EffectDuration::WhileSourceOnBattlefield))
        }
    }
}

fn resolving_duration_label(duration: &ResolvingEffectDuration) -> &'static str {
    match duration {
        ResolvingEffectDuration::Indefinite => "",
        ResolvingEffectDuration::UntilEndOfTurn => " until end of turn",
        ResolvingEffectDuration::WhileSourceOnBattlefield => {
            " for as long as its source remains on the battlefield"
        }
        ResolvingEffectDuration::UntilControllerNextTurn => " until its controller's next turn",
    }
}

pub(in crate::engine) fn materialize_resolving_modifier(
    modifier: ResolvingPermanentModifier,
) -> Vec<ContinuousEffectKind> {
    match modifier {
        ResolvingPermanentModifier::SetTypeLine(replacement) => {
            vec![ContinuousEffectKind::Layer4SetTypeLine(replacement)]
        }
        ResolvingPermanentModifier::AddTypes(addition) => {
            vec![ContinuousEffectKind::Layer4AddTypes(addition)]
        }
        ResolvingPermanentModifier::SetCreatureTypes(types) => {
            vec![ContinuousEffectKind::Layer4SetCreatureTypes(types)]
        }
        ResolvingPermanentModifier::SetColors(colors) => {
            vec![ContinuousEffectKind::Layer5SetColors(colors)]
        }
        ResolvingPermanentModifier::GrantCantBeBlocked => {
            vec![ContinuousEffectKind::Layer6AddCantBeBlocked]
        }
        ResolvingPermanentModifier::SetBasePowerToughness { power, toughness } => {
            vec![ContinuousEffectKind::Layer7bSetPt { power, toughness }]
        }
        ResolvingPermanentModifier::GrantKeywords(keywords) => keywords
            .into_iter()
            .map(ContinuousEffectKind::Layer6AddKeyword)
            .collect(),
        ResolvingPermanentModifier::GrantActivatedAbility(ability) => {
            vec![ContinuousEffectKind::GrantActivatedAbility(ability)]
        }
    }
}

pub(super) fn create_static_emblem(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateStaticEmblem {
        emblem_id,
        display_name,
        effects,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let object_id = cx.engine.state.next_object_id;
    cx.engine.state.next_object_id += 1;
    cx.engine.state.static_emblems.push(StaticEmblemInstance {
        object_id,
        controller: cx.controller,
        emblem_id,
        display_name: display_name.clone(),
        effects: effects.clone(),
        triggered_ability: None,
    });
    for effect in effects {
        match effect {
            StaticEmblemEffect::CreaturePt {
                filter,
                power,
                toughness,
            } => {
                cx.engine.state.continuous_effects.push(ContinuousEffect {
                    trigger_grant_origin: None,
                    source_id: Some(object_id),
                    affected: AffectedScope::CreaturesMatching {
                        reference_player: cx.controller,
                        filter,
                        exclude: None,
                    },
                    kind: ContinuousEffectKind::PtModify {
                        delta_power: power,
                        delta_toughness: toughness,
                    },
                    condition: None,
                    duration: EffectDuration::Indefinite,
                    timestamp: cx.engine.state.command_index,
                });
            }
            StaticEmblemEffect::CreatureKeyword { filter, keyword } => {
                cx.engine.state.continuous_effects.push(ContinuousEffect {
                    trigger_grant_origin: None,
                    source_id: Some(object_id),
                    affected: AffectedScope::CreaturesMatching {
                        reference_player: cx.controller,
                        filter,
                        exclude: None,
                    },
                    kind: ContinuousEffectKind::Layer6AddKeyword(keyword),
                    condition: None,
                    duration: EffectDuration::Indefinite,
                    timestamp: cx.engine.state.command_index,
                });
            }
            StaticEmblemEffect::GrantSpellKeyword { .. } => {}
            StaticEmblemEffect::PlaneswalkerLoyaltyInstantTiming => {
                // The marker retains this permission for the loyalty-timing query.
            }
            StaticEmblemEffect::ProhibitSpellCasts(_) => {}
            StaticEmblemEffect::CastSpellsFromHandWithoutPayingManaCost => {}
            StaticEmblemEffect::PreventAllButOneDamageToYouAndYourPlaneswalkers => {
                // The marker supplies lifetime identity, not a physical replacement source.
                // The default empty presentation keeps replacement choices source-free.
                let id = cx.engine.add_damage_prevention(
                    None,
                    display_name.clone(),
                    DamagePreventionScope::ControllerAndPlaneswalkers {
                        controller: cx.controller,
                    },
                    DamagePreventionAmount::AllButOne,
                );
                let prevention = cx
                    .engine
                    .state
                    .damage_prevention_effects
                    .iter_mut()
                    .find(|effect| effect.id == id)
                    .expect("new emblem prevention exists");
                prevention.source_id = Some(object_id);
                prevention.duration = EffectDuration::Indefinite;
            }
        }
    }
    cx.events
        .push(ev_log(format!("P{} gets {display_name}.", cx.controller)));
    Ok(EffectOutcome::Continue)
}

pub(super) fn create_triggered_emblem(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateTriggeredEmblem {
        emblem_id,
        display_name,
        ability,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let parent_ability_id = cx
        .top
        .activated_ability
        .as_ref()
        .map(|a| &a.ability_id)
        .or_else(|| cx.top.triggered_ability.as_ref().map(|a| &a.ability_id))
        .cloned()
        .ok_or(EngineError::ProgramInvariant(
            "triggered emblem has no captured parent ability",
        ))?;
    let object_id = cx.engine.state.next_object_id;
    cx.engine.state.next_object_id += 1;
    cx.engine.state.static_emblems.push(StaticEmblemInstance {
        object_id,
        controller: cx.controller,
        emblem_id,
        display_name: display_name.clone(),
        effects: Vec::new(),
        triggered_ability: Some(crate::state::TriggeredEmblemAbility {
            card_id: cx.top.card_id.clone(),
            face_index: cx.top.face_index,
            parent_ability_id,
            ability: *ability,
        }),
    });
    cx.events
        .push(ev_log(format!("P{} gets {display_name}.", cx.controller)));
    Ok(EffectOutcome::Continue)
}

/// Resolve a one-shot pump's shared [`PtScaleBasis::Amount`] multiplier at resolution. A
/// per-subject basis has no shared value and is read per creature by [`pump_target`].
fn resolve_shared_pt_scale_units(cx: &mut EffectCx<'_>, scale: Option<&PtScale>) -> Option<i64> {
    match &scale?.basis {
        PtScaleBasis::Amount(amount) => Some(i64::from(
            cx.engine.resolve_amount(
                amount,
                AmountContext::for_stack_item(cx.top, cx.controller)
                    .with_previous_effect_result(cx.previous_effect_result),
            ),
        )),
        PtScaleBasis::Subject(_) => None,
    }
}

/// `fixed + per_unit * units`, saturating and clamped to the i32 modifier range.
fn scaled_pt_delta(fixed: i32, per_unit: i32, units: i64) -> i32 {
    i64::from(fixed)
        .saturating_add(i64::from(per_unit).saturating_mul(units))
        .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

pub(super) fn pump_target(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PumpTarget {
        power,
        toughness,
        scale,
        subject,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let shared_units = resolve_shared_pt_scale_units(cx, scale.as_ref());

    // Appeal to Eirdu and the one-target Giant Growth share this effect. A grouped Chosen
    // subject applies to every surviving target; Source/Triggered subjects still bind once. CR
    // 608.2h fixes every subject-relative value before any of this instruction's modifiers are
    // installed, so grouped subjects cannot observe one another's newly created effects.
    let affected = cx.resolve_battlefield_subjects(&subject);
    let source_subject = matches!(&subject, EffectSubject::Source);
    let adjustments = affected
        .into_iter()
        .filter_map(|tid| {
            // CR 208.3a: a P/T modifier on a noncreature permanent (an uncrewed Vehicle, an
            // unsaddled noncreature) is still created and applies once it becomes a creature.
            let characteristics = cx.engine.characteristics(tid)?;
            let (delta_power, delta_toughness) =
                scale.as_ref().map_or((power, toughness), |scale| {
                    let units = match scale.basis {
                        PtScaleBasis::Amount(_) => shared_units.unwrap_or(0),
                        PtScaleBasis::Subject(PowerToughnessCharacteristic::Power) => {
                            characteristics.signed_power.unwrap_or(0)
                        }
                        PtScaleBasis::Subject(PowerToughnessCharacteristic::Toughness) => {
                            characteristics.signed_toughness.unwrap_or(0)
                        }
                    };
                    (
                        scaled_pt_delta(power, scale.power_per_unit, units),
                        scaled_pt_delta(toughness, scale.toughness_per_unit, units),
                    )
                });
            (!source_subject || delta_power != 0 || delta_toughness != 0).then_some((
                tid,
                delta_power,
                delta_toughness,
            ))
        })
        .collect::<Vec<_>>();
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let spell_label = cx.spell_label;
    for (tid, delta_power, delta_toughness) in adjustments {
        let tgt = object_display_name(&engine.state, engine.registry, tid);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: top.source_permanent_id,
            affected: AffectedScope::Single(tid),
            kind: ContinuousEffectKind::PtModify {
                delta_power,
                delta_toughness,
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
        events.push(ev_log(format!(
            "{spell_label} gives {delta_power:+}/{delta_toughness:+} to {tgt}"
        )));
    }

    Ok(EffectOutcome::Continue)
}

pub(super) fn pump_all(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PumpAll {
        filter,
        power,
        toughness,
        scale,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    // CR 608.2h: Terror Tide's X is read once as the spell resolves and shared by every affected
    // creature. Registry validation admits only an Amount basis on a mass pump.
    let (power, toughness) = match (&scale, resolve_shared_pt_scale_units(cx, scale.as_ref())) {
        (Some(scale), Some(units)) => (
            scaled_pt_delta(power, scale.power_per_unit, units),
            scaled_pt_delta(toughness, scale.toughness_per_unit, units),
        ),
        _ => (power, toughness),
    };
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let controller = cx.controller;
    let spell_label = cx.spell_label;

    // CR 611.2c / 613.4: snapshot the filtered creature set as the one-shot effect resolves, then
    // represent its layer-7c modification as one UntilEndOfTurn effect per affected object.
    // A creature entering later this turn was not affected and must not inherit the pump.
    let filter_source = top.source_permanent_id.unwrap_or(top.id);
    let affected = snapshot_mass_creature_scope(
        engine,
        &filter,
        controller,
        filter_source,
        cx.target_receipts,
    );
    for oid in affected {
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(top.id),
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::PtModify {
                delta_power: power,
                delta_toughness: toughness,
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
    }
    events.push(ev_log(format!(
        "{spell_label} gives {power:+}/{toughness:+} to each affected creature"
    )));

    Ok(EffectOutcome::Continue)
}

fn doubling_delta(value: i64, characteristic: &'static str) -> Result<i32, EngineError> {
    let delta = i32::try_from(value)
        .map_err(|_| EngineError::PowerToughnessNumericRange(characteristic))?;
    // PtModify stores i32 bonuses, and Qt projects the unsigned public P/T into int.
    // Check the doubled result too: a representable bonus alone can overflow that projection.
    let doubled = value
        .checked_mul(2)
        .ok_or(EngineError::PowerToughnessNumericRange(characteristic))?;
    i32::try_from(doubled).map_err(|_| EngineError::PowerToughnessNumericRange(characteristic))?;
    Ok(delta)
}

pub(super) fn double_power_toughness_all(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DoublePowerToughnessAll { filter } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let source = cx.top.source_permanent_id.unwrap_or(cx.top.id);
    let affected = snapshot_mass_creature_scope(
        cx.engine,
        &filter,
        cx.controller,
        source,
        cx.target_receipts,
    );
    // CR 608.2h / 701.10b,c: fix every creature's two signed values before installing
    // any layer-7c effect. Independent instructions would observe earlier modifications.
    let mut adjustments = Vec::with_capacity(affected.len());
    for oid in affected {
        let Some(characteristics) = cx.engine.characteristics(oid) else {
            continue;
        };
        let power = doubling_delta(characteristics.signed_power.unwrap_or(0), "power")?;
        let toughness = doubling_delta(characteristics.signed_toughness.unwrap_or(0), "toughness")?;
        adjustments.push((oid, power, toughness));
    }
    for (oid, delta_power, delta_toughness) in adjustments {
        cx.engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(cx.top.id),
            affected: AffectedScope::Single(oid),
            kind: ContinuousEffectKind::PtModify {
                delta_power,
                delta_toughness,
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: cx.engine.state.command_index,
        });
    }
    cx.events.push(ev_log(format!(
        "{} doubles the power and toughness of each affected creature until end of turn",
        cx.spell_label
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn grant_keywords_all(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GrantKeywordsAll {
        filter,
        keywords,
        duration,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let duration_label = resolving_duration_label(&duration);
    let Some((source_id, duration)) = materialize_resolving_duration(cx, Some(cx.top.id), duration)
    else {
        return Ok(EffectOutcome::Continue);
    };
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let controller = cx.controller;
    let spell_label = cx.spell_label;

    // CR 611.2c / 613 layer 6: snapshot the filtered creature set as this one-shot effect
    // resolves. Creatures that enter or begin matching later do not acquire the keyword.
    let filter_source = top.source_permanent_id.unwrap_or(top.id);
    let affected = snapshot_mass_creature_scope(
        engine,
        &filter,
        controller,
        filter_source,
        cx.target_receipts,
    );
    let kw_names: Vec<&str> = keywords.iter().map(|k| k.as_str()).collect();
    for oid in affected {
        for kw in &keywords {
            engine.state.continuous_effects.push(ContinuousEffect {
                trigger_grant_origin: None,
                source_id,
                affected: AffectedScope::Single(oid),
                kind: ContinuousEffectKind::Layer6AddKeyword(*kw),
                condition: None,
                duration: duration.clone(),
                timestamp: engine.state.command_index,
            });
        }
    }
    events.push(ev_log(format!(
        "{spell_label} grants {} to each affected creature{duration_label}",
        kw_names.join(", ")
    )));

    Ok(EffectOutcome::Continue)
}

pub(super) fn remove_abilities_all(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::RemoveAbilitiesAll { filter } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let source = cx.top.source_permanent_id.unwrap_or(cx.top.id);
    let affected = snapshot_creature_scope(cx.engine, &filter, cx.controller, source);
    for oid in &affected {
        cx.engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(cx.top.id),
            affected: AffectedScope::Single(*oid),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: cx.engine.state.command_index,
        });
    }
    cx.events.push(ev_log(format!(
        "{} removes all abilities from {} creature(s) until end of turn",
        cx.spell_label,
        affected.len()
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn remove_all_abilities(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::RemoveAllAbilities { subject, duration } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some((object_id, ordinary_source_id)) = cx.resolve_continuous_subject(&subject) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some((source_id, runtime_duration)) =
        materialize_resolving_duration(cx, ordinary_source_id, duration.clone())
    else {
        return Ok(EffectOutcome::Continue);
    };

    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id,
        affected: AffectedScope::Single(object_id),
        kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
        condition: None,
        duration: runtime_duration,
        timestamp: cx.engine.state.command_index,
    });
    let duration_label = resolving_duration_label(&duration);
    cx.events.push(ev_log(format!(
        "{} removes all abilities from {}{}",
        cx.spell_label,
        object_display_name(&cx.engine.state, cx.engine.registry, object_id),
        duration_label
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn apply_permanent_modifier(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::ApplyPermanentModifier {
        subject,
        modifier,
        duration,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if matches!(subject, EffectSubject::PreviousEffectObjects) {
        let batch = cx
            .previous_effect_result
            .value(|value| {
                matches!(
                    value,
                    crate::state::ProgramValue::TokenCopyBatch(_)
                        | crate::state::ProgramValue::CreatedTokenBatch(_)
                )
            })
            .ok_or(EngineError::Illegal(
                "ApplyPermanentModifier PreviousEffectObjects requires a token batch receipt",
            ))?
            .clone();
        let (crate::state::ProgramValue::TokenCopyBatch(tokens)
        | crate::state::ProgramValue::CreatedTokenBatch(tokens)) = &batch
        else {
            unreachable!("matched above")
        };
        let tokens = tokens.clone();
        cx.effect_result.set(batch);

        let Some((source_id, runtime_duration)) =
            materialize_resolving_duration(cx, Some(cx.top.id), duration.clone())
        else {
            return Ok(EffectOutcome::Continue);
        };
        let kinds = materialize_resolving_modifier(modifier);
        let mut modified = 0usize;
        for token in tokens {
            let object_id = token.object_id;
            if !cx
                .engine
                .object_is_current_battlefield_generation(object_id, token.zone_change_generation)
            {
                continue;
            }
            for kind in &kinds {
                cx.engine.state.continuous_effects.push(ContinuousEffect {
                    trigger_grant_origin: None,
                    source_id,
                    affected: AffectedScope::Single(object_id),
                    kind: kind.clone(),
                    condition: None,
                    duration: runtime_duration.clone(),
                    timestamp: cx.engine.state.command_index,
                });
            }
            modified += 1;
        }
        cx.events.push(ev_log(format!(
            "{} modifies {modified} token(s){}",
            cx.spell_label,
            resolving_duration_label(&duration)
        )));
        return Ok(EffectOutcome::Continue);
    }
    if matches!(subject, EffectSubject::PreviousEffectObject) {
        if let Some(value) = cx.previous_effect_result.object_value() {
            cx.effect_result.set(value.clone());
        }
    }
    let Some((object_id, ordinary_source_id)) = cx.resolve_continuous_subject(&subject) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some((source_id, runtime_duration)) =
        materialize_resolving_duration(cx, ordinary_source_id, duration.clone())
    else {
        return Ok(EffectOutcome::Continue);
    };
    let kinds = materialize_resolving_modifier(modifier);
    for kind in kinds {
        let trigger_grant_origin = match &kind {
            ContinuousEffectKind::GrantActivatedAbility(ability) => {
                Some(resolving_grant_origin(cx, &ability.ability_id))
            }
            _ => None,
        };
        let effect = ContinuousEffect {
            trigger_grant_origin,
            source_id,
            affected: AffectedScope::Single(object_id),
            kind,
            condition: None,
            duration: runtime_duration.clone(),
            timestamp: cx.engine.state.command_index,
        };
        if matches!(effect.kind, ContinuousEffectKind::GrantActivatedAbility(_)) {
            cx.engine.state.add_activated_ability_grant(effect);
        } else {
            cx.engine.state.continuous_effects.push(effect);
        }
    }
    cx.events.push(ev_log(format!(
        "{} modifies {}{}",
        cx.spell_label,
        object_display_name(&cx.engine.state, cx.engine.registry, object_id),
        resolving_duration_label(&duration)
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn grant_keywords(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GrantKeywords { subject, keywords } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let subjects = if matches!(&subject, EffectSubject::Chosen(_)) {
        // Match the same current legal role cohort as PutCounters, independently of whether
        // its counters were prevented. Other subject and binding forms keep their old meaning.
        cx.resolve_battlefield_subjects(&subject)
            .into_iter()
            .map(|id| (id, Some(cx.top.id)))
            .collect::<Vec<_>>()
    } else {
        cx.resolve_continuous_subject(&subject)
            .into_iter()
            .collect()
    };
    let keyword_names: Vec<&str> = keywords.iter().map(|keyword| keyword.as_str()).collect();
    for (tid, effect_source_id) in subjects {
        let target_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
        for &keyword in &keywords {
            cx.engine.state.continuous_effects.push(ContinuousEffect {
                trigger_grant_origin: None,
                source_id: effect_source_id,
                affected: AffectedScope::Single(tid),
                kind: ContinuousEffectKind::Layer6AddKeyword(keyword),
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: cx.engine.state.command_index,
            });
        }
        cx.events.push(ev_log(format!(
            "{} grants {} to {target_name} until end of turn",
            cx.spell_label,
            keyword_names.join(", ")
        )));
    }
    Ok(EffectOutcome::Continue)
}

pub(super) fn grant_keyword_choice(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GrantKeywordChoice { subject, choices } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if let Some(choice) = cx
        .top
        .resolution_branch_choices
        .get(&cx.effect_index)
        .copied()
        .flatten()
    {
        let keyword = *choices
            .get(choice)
            .ok_or(EngineError::Illegal("keyword choice became stale"))?;
        grant_keywords(
            cx,
            SpellEffectKind::GrantKeywords {
                subject,
                keywords: vec![keyword],
            },
        )
    } else {
        let branches = choices
            .into_iter()
            .map(|keyword| {
                let label = keyword.as_str().to_string();
                ResolutionBranchDef {
                    branch_id: tricerules_card_model::ChoiceId::new(
                        tricerules_card_model::slugify(&label),
                    )
                    .expect("keyword names produce stable choice ids"),
                    presentation: tricerules_card_model::ChoicePresentation::Generated,
                    runtime_fallback: Some(label),
                    cost: ResolutionCost::None,
                    requirement: Default::default(),
                    effects: Vec::new(),
                }
            })
            .collect();
        super::choices::park_resolution_branches(cx, false, branches)
    }
}

pub(super) fn grant_protection(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GrantProtection {
        subject,
        protection,
        chooser,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };

    let quality = match protection {
        ProtectionGrant::Fixed(quality) => quality,
        ProtectionGrant::Choose(options) => {
            if let Some(choice) = cx
                .top
                .resolution_branch_choices
                .get(&cx.effect_index)
                .copied()
                .flatten()
            {
                options
                    .get(choice)
                    .cloned()
                    .ok_or(EngineError::Illegal("protection choice became stale"))?
            } else {
                let branches = options
                    .into_iter()
                    .map(|option| {
                        let label = option.choice_label();
                        ResolutionBranchDef {
                            branch_id: tricerules_card_model::ChoiceId::new(
                                tricerules_card_model::slugify(&label),
                            )
                            .expect("protection qualities produce stable choice ids"),
                            presentation: tricerules_card_model::ChoicePresentation::Generated,
                            runtime_fallback: Some(label),
                            cost: ResolutionCost::None,
                            requirement: Default::default(),
                            effects: Vec::new(),
                        }
                    })
                    .collect();
                return super::choices::park_resolution_branches_for(cx, chooser, false, branches);
            }
        }
    };

    let Some((tid, effect_source_id)) = cx.resolve_continuous_subject(&subject) else {
        return Ok(EffectOutcome::Continue);
    };
    let target_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
    let quality_label = quality.label();
    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: effect_source_id,
        affected: AffectedScope::Single(tid),
        kind: ContinuousEffectKind::Layer6AddProtection(quality),
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: cx.engine.state.command_index,
    });
    cx.events.push(ev_log(format!(
        "{} grants {quality_label} to {target_name} until end of turn",
        cx.spell_label,
    )));
    Ok(EffectOutcome::Continue)
}

/// A fresh resolving-grant occurrence whose child node publishes on the granting card, under
/// the resolving stack item (or `spell`), exactly like a delayed child.
fn resolving_grant_origin(
    cx: &mut EffectCx<'_>,
    child: &tricerules_card_model::AbilityId,
) -> crate::state::TriggerAbilityOrigin {
    let parent = cx
        .engine
        .state
        .stack_presentations
        .get(&cx.top.id)
        .and_then(|stack| stack.primary.as_ref());
    let node = crate::engine::presentation::stack_child_presentation_node(
        cx.engine.registry,
        &cx.top.card_id,
        cx.top.face_index,
        crate::engine::presentation::StackPresentationSource::for_stack(
            parent,
            cx.top.ability_text.is_none(),
        ),
        tricerules_card_model::PresentationPathComponent::Ability(child.clone()),
    );
    cx.engine.state.allocate_resolving_grant_origin(None, node)
}

pub(super) fn grant_triggered_ability(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GrantTriggeredAbility {
        subject,
        ability,
        duration,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some((tid, effect_source_id)) = cx.resolve_continuous_subject(&subject) else {
        return Ok(EffectOutcome::Continue);
    };

    let duration_label = resolving_duration_label(&duration);
    let Some((effect_source_id, duration)) =
        materialize_resolving_duration(cx, effect_source_id, duration)
    else {
        return Ok(EffectOutcome::Continue);
    };

    let target_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
    let ability_text = ability.fallback_text(cx.spell_label);
    let origin = resolving_grant_origin(cx, &ability.ability_id);
    cx.engine
        .state
        .add_triggered_ability_grant(ContinuousEffect {
            trigger_grant_origin: Some(origin),
            source_id: effect_source_id,
            affected: AffectedScope::Single(tid),
            kind: ContinuousEffectKind::GrantTriggeredAbility(ability),
            condition: None,
            duration,
            timestamp: cx.engine.state.command_index,
        });
    cx.events.push(ev_log(format!(
        "{} grants \"{ability_text}\" to {target_name}{duration_label}",
        cx.spell_label
    )));
    Ok(EffectOutcome::Continue)
}

/// CR 701.66a / 611.2a / 613: Badgermole and Rebellious Captives resolve one
/// inseparable action; SBAs cannot see the intermediate 0/0 before its counters.
pub(super) fn earthbend(
    cx: &mut EffectCx<'_>,
    count: Amount,
) -> Result<EffectOutcome, EngineError> {
    use tricerules_card_model::primitives::{
        earthbend_target_filter, EventZone, ReturnController, TriggerCondition,
        TriggeredAbilityDef, TriggeredCardReference, TypeLineAddition,
    };
    let filter = earthbend_target_filter();
    let Some(oid) = cx.first_current_battlefield_target(0) else {
        return Ok(EffectOutcome::Continue);
    };
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    for kind in [
        ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
            all_creature_types: false,
            artifact_types: Vec::new(),
            land_types: Vec::new(),
            card_types: vec![
                tricerules_card_model::primitives::PermanentTypeFilter::Land,
                tricerules_card_model::primitives::PermanentTypeFilter::Creature,
            ],
            creature_types: vec![],
        }),
        ContinuousEffectKind::Layer6AddKeyword(Keyword::Haste),
        ContinuousEffectKind::Layer7bSetPt {
            power: 0,
            toughness: 0,
        },
    ] {
        cx.engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(cx.top.id),
            affected: AffectedScope::Single(oid),
            kind,
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: cx.engine.state.command_index,
        });
    }
    let counter_placement = cx
        .engine
        .proposed_object_counter_placement(
            cx.controller,
            oid,
            [(
                tricerules_card_model::primitives::CounterKind::PlusOnePlusOne,
                count,
            )],
            super::super::continuous::CounterPlacementOrigin::Effect,
        )
        .into_iter()
        .collect();
    cx.events.push(ev_log(format!(
        "{} earthbends {} for {count}.",
        cx.spell_label,
        object_display_name(&cx.engine.state, cx.engine.registry, oid)
    )));
    super::misc::create_delayed_trigger(
        cx,
        SpellEffectKind::CreateDelayedTrigger {
            subject: Some(EffectSubject::Chosen(Box::new(filter.clone()))),
            affected_player: None,
            ability: Box::new(TriggeredAbilityDef {
                ability_id: tricerules_card_model::AbilityId::new("earthbend_return")
                    .expect("intrinsic ability id"),
                presentation: tricerules_card_model::AbilityPresentation::Fallback,
                trigger: TriggerCondition::WhenWatchedObjectDiesOrIsExiled,
                effect: vec![SpellEffectKind::ReturnTriggeredCard {
                    reference: TriggeredCardReference::TriggerObject,
                    from: vec![EventZone::Graveyard, EventZone::Exile],
                    destination:
                        tricerules_card_model::primitives::TriggeredCardDestination::Battlefield,
                    tapped: true,
                    controller: ReturnController::AbilityController,
                    entry_counters: vec![],
                    set_types: None,
                    suspected: false,
                }],
                program: None,
                modal: None,
                targeting: None,
                may: false,
                while_condition: None,
                intervening_if: None,
                max_triggers_per_turn: None,
                once_each_turn_action: false,
                triggers_only_once: false,
                source_zone: Default::default(),
            }),
        },
    )?;
    let outcome = resolve_counter_placements(cx, counter_placement)?;
    cx.engine
        .record_bend(cx.controller, crate::state::BendKind::Earth, cx.events);
    Ok(outcome)
}

pub(super) fn animate_self(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    use tricerules_card_model::primitives::{
        CreatureTypeChange, PermanentTypeFilter, TypeLineAddition,
    };

    let SpellEffectKind::AnimateSelf {
        base_power,
        base_toughness,
        colors,
        creature_types,
        keywords,
        duration,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if !matches!(
        duration,
        ResolvingEffectDuration::UntilEndOfTurn | ResolvingEffectDuration::Indefinite
    ) {
        return Err(EngineError::Illegal(
            "AnimateSelf requires a resolving-effect duration",
        ));
    }
    let Some((oid, source_id)) = cx.resolve_continuous_subject(&EffectSubject::Source) else {
        return Ok(EffectOutcome::Continue);
    };

    let mut kinds = vec![ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
        card_types: vec![PermanentTypeFilter::Creature],
        all_creature_types: creature_types == CreatureTypeChange::All,
        ..Default::default()
    })];
    if let CreatureTypeChange::Replace(creature_types) = creature_types {
        kinds.push(ContinuousEffectKind::Layer4SetCreatureTypes(creature_types));
    }
    if let Some(colors) = colors {
        kinds.push(ContinuousEffectKind::Layer5SetColors(colors));
    }
    kinds.extend(
        keywords
            .into_iter()
            .map(ContinuousEffectKind::Layer6AddKeyword),
    );
    kinds.push(ContinuousEffectKind::Layer7bSetPt {
        power: base_power,
        toughness: base_toughness,
    });

    let Some((source_id, runtime_duration)) =
        materialize_resolving_duration(cx, source_id, duration.clone())
    else {
        return Ok(EffectOutcome::Continue);
    };
    for kind in kinds {
        cx.engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id,
            affected: AffectedScope::Single(oid),
            kind,
            condition: None,
            duration: runtime_duration.clone(),
            timestamp: cx.engine.state.command_index,
        });
    }
    let duration_label = resolving_duration_label(&duration);
    cx.events.push(ev_log(format!(
        "{} animates {} as a {base_power}/{base_toughness} creature{duration_label}",
        cx.spell_label,
        object_display_name(&cx.engine.state, cx.engine.registry, oid)
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn add_types(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::AddTypes { subject, addition } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some((tid, effect_source_id)) = cx.resolve_continuous_subject(&subject) else {
        return Ok(EffectOutcome::Continue);
    };

    let target_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
    let mut type_names: Vec<String> = addition
        .card_types
        .iter()
        .map(|card_type| card_type.as_str().to_string())
        .collect();
    type_names.extend(
        addition
            .artifact_types
            .iter()
            .map(|artifact_type| artifact_type.as_str().to_owned()),
    );
    type_names.extend(addition.creature_types.iter().cloned());
    if addition.all_creature_types {
        type_names.push("all creature types".into());
    }
    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: effect_source_id,
        affected: AffectedScope::Single(tid),
        kind: ContinuousEffectKind::Layer4AddTypes(addition),
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: cx.engine.state.command_index,
    });
    cx.events.push(ev_log(format!(
        "{} adds {} to {target_name} until end of turn",
        cx.spell_label,
        type_names.join(", ")
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn set_base_power_toughness(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::SetBasePowerToughness {
        power, toughness, ..
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(tid) = cx.first_current_battlefield_target(0) else {
        return Ok(EffectOutcome::Continue);
    };

    let source_values = cx
        .engine
        .source_power_toughness(AmountContext::for_stack_item(cx.top, cx.controller));
    let resolve = |value: BasePowerToughnessValue| match value {
        BasePowerToughnessValue::Fixed(value) => value,
        BasePowerToughnessValue::Source(PowerToughnessCharacteristic::Power) => source_values.0,
        BasePowerToughnessValue::Source(PowerToughnessCharacteristic::Toughness) => source_values.1,
    };
    let power = resolve(power);
    let toughness = resolve(toughness);
    let target_name = object_display_name(&cx.engine.state, cx.engine.registry, tid);
    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: Some(cx.top.id),
        affected: AffectedScope::Single(tid),
        kind: ContinuousEffectKind::Layer7bSetPt { power, toughness },
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: cx.engine.state.command_index,
    });
    cx.events.push(ev_log(format!(
        "{} sets {target_name}'s base power and toughness to {power}/{toughness} until end of turn",
        cx.spell_label
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn set_source_base_power(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::SetSourceBasePower { amount } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(source_id) = cx.top.source_permanent_id else {
        return Ok(EffectOutcome::Continue);
    };
    let source_is_current = cx
        .engine
        .state
        .objects
        .get(&source_id)
        .is_some_and(|source| source.zone == Zone::Battlefield)
        && cx
            .engine
            .state
            .zone_change_generation
            .get(&source_id)
            .copied()
            .unwrap_or(0)
            == cx.top.source_zone_change;
    if !source_is_current {
        return Ok(EffectOutcome::Continue);
    }

    let power = i64::from(
        cx.engine.resolve_amount(
            &amount,
            AmountContext::for_stack_item(cx.top, cx.controller)
                .with_previous_effect_result(cx.previous_effect_result),
        ),
    );
    let source_name = object_display_name(&cx.engine.state, cx.engine.registry, source_id);
    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: Some(source_id),
        affected: AffectedScope::Single(source_id),
        kind: ContinuousEffectKind::Layer7bSetPower { power },
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: cx.engine.state.command_index,
    });
    cx.events.push(ev_log(format!(
        "{} sets {source_name}'s base power to {power} until end of turn",
        cx.spell_label
    )));
    Ok(EffectOutcome::Continue)
}

fn add_permanent_keyword_grant(cx: &mut EffectCx<'_>, oid: ObjectId, keyword: Keyword) {
    cx.engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: Some(cx.top.id),
        affected: AffectedScope::Single(oid),
        kind: ContinuousEffectKind::Layer6AddKeyword(keyword),
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: cx.engine.state.command_index,
    });
}

pub(super) fn grant_keywords_all_permanents(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::GrantKeywordsAllPermanents { filter, keywords } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };

    // Snapshot the affected permanents now. A permanent entering later in the turn was not
    // affected by this resolving one-shot effect (CR 611.2c).
    let affected = cx
        .engine
        .state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .filter(|oid| object_matches_scoped_mass_filter(cx.engine, *oid, &filter, cx.controller))
        .collect::<Vec<_>>();
    let keyword_names: Vec<&str> = keywords.iter().map(|keyword| keyword.as_str()).collect();
    for oid in affected {
        for keyword in &keywords {
            add_permanent_keyword_grant(cx, oid, *keyword);
        }
    }
    cx.events.push(ev_log(format!(
        "{} grants {} to each affected permanent until end of turn",
        cx.spell_label,
        keyword_names.join(", ")
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn protect_all_permanents_you_control_with_counters(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    // Mutational Advantage's ruling makes the same permanent set govern both the keyword grant
    // and the following "those permanents" damage prevention. Capture exact engine identities
    // once before adding either continuous effect; later counter changes must not alter this set.
    let affected = cx
        .engine
        .state
        .players
        .iter()
        .find(|player| player.id == cx.controller)
        .into_iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .filter(|oid| {
            cx.engine
                .state
                .objects
                .get(oid)
                .is_some_and(|object| object.counters.values().any(|count| *count > 0))
        })
        .collect::<Vec<_>>();

    for &oid in &affected {
        for keyword in [Keyword::Hexproof, Keyword::Indestructible] {
            add_permanent_keyword_grant(cx, oid, keyword);
        }
        cx.engine.add_damage_prevention(
            Some(cx.top),
            cx.spell_label,
            DamagePreventionScope::Recipient(oid),
            DamagePreventionAmount::All,
        );
    }

    cx.events.push(ev_log(format!(
        "{} protects {} counter-bearing permanents until end of turn",
        cx.spell_label,
        affected.len()
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn double_your_counters(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let selected_mode = match cx.top.chosen_modes.as_slice() {
        [mode] => mode,
        _ => {
            return Err(EngineError::Illegal(
                "DoubleYourCounters requires one captured activated mode",
            ));
        }
    };
    let ability = cx
        .top
        .activated_ability
        .as_ref()
        .filter(|_| !cx.top.is_triggered)
        .ok_or(EngineError::Illegal(
            "DoubleYourCounters requires a captured activated ability",
        ))?;
    let direct_legacy_leaf = ability
        .modal
        .as_ref()
        .and_then(|modal| modal.mode_by_id(&selected_mode.mode_id))
        .is_some_and(|mode| {
            ability.program.is_none()
                && ability.effect.is_empty()
                && mode.program.is_none()
                && mode.effects.get(cx.effect_index as usize)
                    == Some(&SpellEffectKind::DoubleYourCounters)
        });
    if !direct_legacy_leaf {
        return Err(EngineError::Illegal(
            "DoubleYourCounters requires a direct legacy activated-modal leaf",
        ));
    }
    if cx.program_state.is_some() || cx.controller != cx.top.controller {
        return Err(EngineError::Illegal(
            "DoubleYourCounters requires its captured activated controller",
        ));
    }

    let player_index = cx
        .engine
        .state
        .player_idx(cx.controller)
        .ok_or(EngineError::Illegal(
            "DoubleYourCounters controller is missing",
        ))?;
    let snapshot = if cx.engine.state.players[player_index].has_lost {
        std::collections::BTreeMap::new()
    } else {
        cx.engine.state.players[player_index]
            .counters
            .iter()
            .filter_map(|(&kind, &count)| (count > 0).then_some((kind, count)))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let mut placements = Vec::new();
    if !snapshot.is_empty() {
        placements.push(
            cx.engine
                .proposed_player_counter_placement(
                    cx.controller,
                    cx.controller,
                    snapshot.iter().map(|(&kind, &count)| (kind, count)),
                    super::super::continuous::CounterPlacementOrigin::Effect,
                )
                .ok_or(EngineError::Illegal(
                    "DoubleYourCounters player became unavailable",
                ))?,
        );
    }

    let leaf_index = cx.effect_index;
    let mut stack = cx.parked_stack();
    let resume_index = leaf_index.checked_add(1).ok_or(EngineError::Illegal(
        "DoubleYourCounters effect cursor overflow",
    ))?;
    stack.set_flat_tail(Some(resume_index), stack.previous_result().clone());
    let completion = crate::state::CounterPlacementCompletion::DoubleYourCounters {
        stack_id: cx.top.id,
        mode_id: selected_mode.mode_id.clone(),
        leaf_index,
        controller: cx.controller,
        snapshot,
    };
    let result = cx
        .engine
        .begin_counter_placement_batch(placements, stack, completion, cx.events)?;
    if result.is_some() {
        Ok(EffectOutcome::Continue)
    } else {
        Ok(EffectOutcome::Suspended)
    }
}

pub(super) fn double_counters(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DoubleCounters { counter, subject } = effect else {
        return Err(EngineError::Illegal("counter doubling dispatch mismatch"));
    };
    // Read every legal recipient's current bag once before the first placement (CR 608.2h).
    let cohorts = cx
        .resolve_battlefield_subjects(&subject)
        .into_iter()
        .filter_map(|oid| {
            cx.engine.state.objects.get(&oid).map(|object| {
                let counters = object
                    .counters
                    .iter()
                    .filter(|&(&kind, &count)| {
                        count > 0 && counter.is_none_or(|doubled| doubled == kind)
                    })
                    .map(|(&kind, &count)| (kind, count))
                    .collect::<Vec<_>>();
                (oid, counters)
            })
        })
        .collect::<Vec<_>>();
    let mut proposed = Vec::new();
    for (oid, counters) in cohorts {
        if let Some(event) = cx.engine.proposed_object_counter_placement(
            cx.controller,
            oid,
            counters,
            super::super::continuous::CounterPlacementOrigin::Effect,
        ) {
            proposed.push(event);
        }
    }
    resolve_counter_placements(cx, proposed)
}

pub(super) fn distribute_counters(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DistributeCounters {
        counter,
        count,
        subject,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let group = *cx
        .target_role_group_indices
        .first()
        .ok_or(EngineError::Illegal(
            "counter distribution target role is missing",
        ))?;
    let announced = cx
        .target_receipts
        .iter()
        .filter(|receipt| receipt.group_index == group)
        .collect::<Vec<_>>();
    let mut total = 0u32;
    for receipt in &announced {
        if receipt.kind != rv1::TargetRefKind::Permanent as i32
            || receipt.zone_change_generation.is_none()
            || receipt.counter_amount == 0
        {
            return Err(EngineError::Illegal(
                "counter distribution announcement is malformed",
            ));
        }
        total = total
            .checked_add(receipt.counter_amount)
            .ok_or(EngineError::Illegal(
                "counter distribution announcement overflowed",
            ))?;
    }
    // CR 608.2b has already removed illegal target receipts. Their shares are lost;
    // only activation/copy announcement validates the complete original total.
    if total > count {
        return Err(EngineError::Illegal(
            "counter distribution receipts exceed the authored total",
        ));
    }
    let mut proposed = Vec::new();
    for object_id in cx.resolve_battlefield_subjects(&subject) {
        let amount = cx
            .target_receipt_in_role(object_id, 0)
            .ok_or(EngineError::Illegal(
                "counter distribution target receipt is missing",
            ))?
            .counter_amount;
        if let Some(event) = cx.engine.proposed_object_counter_placement(
            cx.controller,
            object_id,
            [(counter, amount)],
            super::super::continuous::CounterPlacementOrigin::Effect,
        ) {
            proposed.push(event);
        }
    }
    let completion = crate::state::CounterPlacementCompletion::DistributedCounters {
        stack_id: cx.top.id,
        leaf_index: cx.effect_index,
        controller: cx.controller,
        group_index: group,
        counter,
        total: count,
    };
    let mut stack = cx.parked_stack();
    stack.set_flat_tail(cx.effect_index.checked_add(1), cx.effect_result.clone());
    if let Some(receipts) = cx
        .engine
        .begin_counter_placement_batch(proposed, stack, completion, cx.events)?
    {
        cx.effect_result.record_counter_placements(receipts);
        Ok(EffectOutcome::Continue)
    } else {
        Ok(EffectOutcome::Suspended)
    }
}

pub(super) fn put_counters(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PutCounters {
        counter,
        count,
        subject,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let subjects = cx.resolve_battlefield_subjects(&subject);
    let proposed = subjects
        .into_iter()
        .filter_map(|object_id| {
            cx.engine.proposed_object_counter_placement(
                cx.controller,
                object_id,
                [(counter, count)],
                super::super::continuous::CounterPlacementOrigin::Effect,
            )
        })
        .collect();
    resolve_counter_placements(cx, proposed)
}

/// CR 122 / 608.2h: put `count` counters on every creature matching the authored scope. Untargeted
/// mass sibling of [`put_counters`]; the filtered set is snapshotted as the instruction resolves so
/// a creature that later begins matching never gains counters from this one-shot effect.
pub(super) fn put_counters_all(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PutCountersAll {
        counter,
        count,
        filter,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let filter_source = cx.top.source_permanent_id.unwrap_or(cx.top.id);
    let affected = snapshot_mass_creature_scope(
        cx.engine,
        &filter,
        cx.controller,
        filter_source,
        cx.target_receipts,
    );
    let proposed = affected
        .into_iter()
        .filter_map(|object_id| {
            cx.engine.proposed_object_counter_placement(
                cx.controller,
                object_id,
                [(counter, count)],
                super::super::continuous::CounterPlacementOrigin::Effect,
            )
        })
        .collect();
    resolve_counter_placements(cx, proposed)
}

/// CR 122 / 608.2h: put `count` counters on each planeswalker the resolving ability's controller
/// currently controls. Brokers Ascendancy uses this resolution-time type and control check.
pub(super) fn put_counters_all_planeswalkers(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::PutCountersAllPlaneswalkers {
        counter,
        count,
        exclude_self,
        subtype,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let source = cx
        .top
        .source_permanent_id
        .map(|source_id| (source_id, cx.top.source_zone_change));
    let affected = cx
        .engine
        .state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .filter_map(|object_id| {
            cx.engine
                .characteristics(object_id)
                .map(|characteristics| (object_id, characteristics))
        })
        .filter(|(object_id, characteristics)| {
            let is_source_object = source.is_some_and(|(source_id, source_generation)| {
                *object_id == source_id
                    && cx
                        .engine
                        .state
                        .zone_change_generation
                        .get(object_id)
                        .copied()
                        .unwrap_or(0)
                        == source_generation
            });
            characteristics.controller == cx.controller
                && characteristics.has_type("Planeswalker")
                && subtype.is_none_or(|subtype| characteristics.has_type(subtype.as_str()))
                && (!exclude_self || !is_source_object)
        })
        .map(|(object_id, _)| object_id)
        .collect::<Vec<_>>();

    let proposed = affected
        .into_iter()
        .filter_map(|object_id| {
            cx.engine.proposed_object_counter_placement(
                cx.controller,
                object_id,
                [(counter, count)],
                super::super::continuous::CounterPlacementOrigin::Effect,
            )
        })
        .collect();
    resolve_counter_placements(cx, proposed)
}

/// Ajani's two sets are one instruction. A creature/planeswalker gets one proposal with both
/// counter kinds so replacement effects act on that combined event (CR 616.1).
pub(super) fn put_counters_on_creatures_and_other_planeswalkers(
    cx: &mut EffectCx<'_>,
) -> Result<EffectOutcome, EngineError> {
    use tricerules_card_model::primitives::CounterKind;
    let source = cx
        .top
        .source_permanent_id
        .map(|id| (id, cx.top.source_zone_change));
    let proposed = cx
        .engine
        .state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .filter_map(|object_id| {
            let characteristics = cx.engine.characteristics(object_id)?;
            if characteristics.controller != cx.controller {
                return None;
            }
            let source_incarnation = source.is_some_and(|(source_id, generation)| {
                object_id == source_id
                    && cx
                        .engine
                        .state
                        .zone_change_generation
                        .get(&object_id)
                        .copied()
                        .unwrap_or(0)
                        == generation
            });
            let mut counters = Vec::with_capacity(2);
            if characteristics.is_creature() {
                counters.push((CounterKind::PlusOnePlusOne, 1));
            }
            if characteristics.has_type("Planeswalker") && !source_incarnation {
                counters.push((CounterKind::Loyalty, 1));
            }
            cx.engine.proposed_object_counter_placement(
                cx.controller,
                object_id,
                counters,
                super::super::continuous::CounterPlacementOrigin::Effect,
            )
        })
        .collect();
    resolve_counter_placements(cx, proposed)
}

pub(super) fn can_put_counters(
    engine: &GameEngine,
    top: &StackItem,
    targets: &[ObjectId],
    subject: &EffectSubject,
) -> bool {
    resolve_effect_subject(engine, top, targets, subject)
        .is_some_and(|object_id| engine.can_receive_counters(object_id))
}

pub(super) fn change_counters(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    use tricerules_card_model::primitives::CounterSnapshotSource;
    let (subject, counters, removing) = match effect {
        SpellEffectKind::RemoveAllCounters { counter, subject } => {
            for oid in cx.resolve_battlefield_subjects(&subject) {
                // CR 122.1: snapshot the live counts first, so an every-kind removal takes all
                // kinds in this one instruction before any state-based action is checked.
                let live: Vec<(CounterKind, u32)> = cx.engine.state.objects.get(&oid).map_or_else(
                    Vec::new,
                    |object| match counter {
                        Some(kind) => vec![(kind, object.counter_count(kind))],
                        None => object
                            .counters
                            .iter()
                            .map(|(&kind, &count)| (kind, count))
                            .collect(),
                    },
                );
                for (kind, count) in live {
                    let changed = cx.engine.remove_counters(oid, kind, count);
                    if changed > 0 {
                        cx.events.push(ev_log(format!(
                            "{} removes {changed} {} counter(s) from {}",
                            cx.spell_label,
                            kind.label(),
                            object_display_name(&cx.engine.state, cx.engine.registry, oid)
                        )));
                    }
                }
            }
            return Ok(EffectOutcome::Continue);
        }
        SpellEffectKind::RemoveCounters {
            counter,
            count,
            subject,
        } => (subject, BTreeMap::from([(counter, count)]), true),
        SpellEffectKind::PutCounterSnapshot { from, subject } => {
            let reference = match from {
                CounterSnapshotSource::Source => cx
                    .top
                    .source_permanent_id
                    .map(|id| (id, cx.top.source_zone_change)),
                CounterSnapshotSource::TriggerObject => cx
                    .top
                    .trigger_context
                    .observed_object
                    .map(|r| (r.object_id, r.zone_change_generation)),
            };
            let counters = reference
                .and_then(|r| cx.engine.state.last_known_information.counters(&r))
                .cloned()
                .unwrap_or_default();
            (subject, counters, false)
        }
        _ => return Err(EngineError::Illegal("counter dispatch mismatch")),
    };
    let subjects = cx.resolve_battlefield_subjects(&subject);
    if !removing {
        let proposed = subjects
            .into_iter()
            .filter_map(|object_id| {
                cx.engine.proposed_object_counter_placement(
                    cx.controller,
                    object_id,
                    counters.iter().map(|(&kind, &count)| (kind, count)),
                    super::super::continuous::CounterPlacementOrigin::Effect,
                )
            })
            .collect();
        return resolve_counter_placements(cx, proposed);
    }
    for object_id in subjects {
        for (&kind, &count) in &counters {
            let changed = cx.engine.remove_counters(object_id, kind, count);
            if changed > 0 {
                cx.events.push(ev_log(format!(
                    "{} removes {changed} {} counter(s) from {}",
                    cx.spell_label,
                    kind.label(),
                    object_display_name(&cx.engine.state, cx.engine.registry, object_id)
                )));
            }
        }
    }
    Ok(EffectOutcome::Continue)
}

#[cfg(test)]
mod growth_tests {
    use super::*;

    fn signed_fixture(pairs: &[(i64, i64)]) -> (GameEngine, Vec<ObjectId>) {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            104_910,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.state.opening = None;
        engine.state.turn_step = TurnStep::Main1;
        engine.state.active_player_idx = 0;
        engine.state.priority_idx = 0;
        let growth = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&growth).unwrap().card_id = "unnatural_growth".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            growth,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let mut creatures = Vec::new();
        for &(power, toughness) in pairs {
            let oid = engine.state.players[0].hand[0];
            engine.state.objects.get_mut(&oid).unwrap().card_id = "grizzly_bears".into();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                oid,
                Zone::Battlefield,
                None,
            )
            .unwrap();
            engine.state.continuous_effects.push(ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(oid),
                kind: ContinuousEffectKind::Layer7bSetPt { power, toughness },
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 0,
            });
            creatures.push(oid);
        }
        // Negative-toughness pairs deliberately exercise the private instruction before SBA.
        // This is not a claim that such creatures survive an ordinary priority boundary.
        engine.fire_triggers(
            &[GameEvent::PhaseBegan {
                phase: rv1::PhaseId::BeginCombat,
                active_player: 0,
            }],
            &mut Vec::new(),
        );
        engine.flush_staged_triggers(&mut Vec::new());
        assert_eq!(engine.state.stack.len(), 1);
        (engine, creatures)
    }

    fn double_now(engine: &mut GameEngine) -> Result<EffectOutcome, EngineError> {
        let top = engine.state.stack.last().unwrap().clone();
        let mut events = Vec::new();
        let previous = OperationResults::default();
        let mut result = OperationResults::default();
        let mut cx = EffectCx {
            engine,
            events: &mut events,
            targets: &[],
            targets_by_role: &[],
            target_receipts: &[],
            target_role_group_indices: &[],
            top: &top,
            controller: 0,
            affected_player: 0,
            spell_label: "Unnatural Growth",
            previous_effect_result: &previous,
            effect_result: &mut result,
            effect_index: 0,
            resume_previous_result: None,
            program_state: None,
        };
        double_power_toughness_all(
            &mut cx,
            SpellEffectKind::DoublePowerToughnessAll {
                filter: CreatureScopeFilter {
                    controller: Some(CreatureScopeController::YouControl),
                    ..Default::default()
                },
            },
        )
    }

    #[test]
    fn growth_joint_signed_pairs_and_exact_numeric_boundaries() {
        let pairs = [
            (-2, 3),
            (3, -2),
            (-2, -3),
            (0, 0),
            (1_073_741_823, -1_073_741_824),
        ];
        let (mut engine, creatures) = signed_fixture(&pairs);
        double_now(&mut engine).unwrap();
        for (oid, (power, toughness)) in creatures.into_iter().zip(pairs) {
            let c = engine.characteristics(oid).unwrap();
            assert_eq!(
                (c.signed_power, c.signed_toughness),
                (Some(power * 2), Some(toughness * 2))
            );
        }
        for value in [1_073_741_824, -1_073_741_825, i64::MAX, i64::MIN] {
            assert!(matches!(
                doubling_delta(value, "power"),
                Err(EngineError::PowerToughnessNumericRange("power"))
            ));
        }
    }

    #[test]
    fn growth_actual_trigger_keeps_negative_power_and_reuses_same_turn_boundary() {
        let (mut engine, creatures) = signed_fixture(&[(-2, 3)]);
        let pass = RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {})),
        };
        for _ in 0..2 {
            let actor = engine.state.priority_player_id();
            engine.apply_scenario_command(actor, &pass).unwrap();
        }
        let c = engine.characteristics(creatures[0]).unwrap();
        assert_eq!((c.signed_power, c.signed_toughness), (Some(-4), Some(6)));
        let turn = engine.state.turn;
        engine.fire_triggers(
            &[GameEvent::PhaseBegan {
                phase: rv1::PhaseId::BeginCombat,
                active_player: 1,
            }],
            &mut Vec::new(),
        );
        engine.flush_staged_triggers(&mut Vec::new());
        for _ in 0..2 {
            let actor = engine.state.priority_player_id();
            engine.apply_scenario_command(actor, &pass).unwrap();
        }
        assert_eq!(engine.state.turn, turn);
        let c = engine.characteristics(creatures[0]).unwrap();
        assert_eq!((c.signed_power, c.signed_toughness), (Some(-8), Some(12)));
        // Public unsigned projection remains baseline 0, independently of rules arithmetic.
        assert_eq!(c.power, Some(0));
    }

    #[test]
    fn growth_numeric_failure_restores_earlier_draw_and_all_publication_caches() {
        let (mut engine, _) = signed_fixture(&[(2, 3), (1_073_741_824, 3)]);
        engine
            .state
            .stack
            .last_mut()
            .unwrap()
            .triggered_ability
            .as_mut()
            .unwrap()
            .effect
            .insert(
                0,
                SpellEffectKind::Draw {
                    who: PlayerRecipient::Controller,
                    count: Amount::Fixed(1),
                },
            );
        engine.initial_response_batch();
        let pass = RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {})),
        };
        engine.apply_scenario_command(0, &pass).unwrap();
        let before = engine.diagnostic_snapshot().unwrap();
        let zones = engine.private_zone_cache.clone();
        let battlefield = engine.battlefield_view_cache.clone();
        let strike = engine.first_strike_step_pending_cache;
        assert!(matches!(
            engine.apply_scenario_command(1, &pass),
            Err(EngineError::PowerToughnessNumericRange(_))
        ));
        assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
        assert!(engine.private_zone_cache == zones);
        assert!(engine.battlefield_view_cache == battlefield);
        assert_eq!(engine.first_strike_step_pending_cache, strike);
        assert!(engine.pending_spell_cast_internal.is_none());
        assert!(engine.pending_ability_activation_internal.is_none());
    }
}

#[cfg(test)]
mod issue_236_tests {
    use super::*;
    use tricerules_card_model::primitives::TypeLineAddition;

    #[test]
    fn wrenn_shaped_modifiers_compile_to_existing_layer_kinds() {
        let modifiers = vec![
            ResolvingPermanentModifier::AddTypes(TypeLineAddition {
                all_creature_types: false,
                artifact_types: Vec::new(),
                land_types: Vec::new(),
                card_types: vec![PermanentTypeFilter::Creature],
                creature_types: vec!["Treefolk".into()],
            }),
            ResolvingPermanentModifier::SetBasePowerToughness {
                power: 3,
                toughness: 3,
            },
            ResolvingPermanentModifier::GrantKeywords(vec![
                Keyword::Vigilance,
                Keyword::Hexproof,
                Keyword::Haste,
            ]),
        ];
        let kinds = modifiers
            .into_iter()
            .flat_map(materialize_resolving_modifier)
            .collect::<Vec<_>>();
        assert!(matches!(
            &kinds[0],
            ContinuousEffectKind::Layer4AddTypes(addition)
                if addition.card_types == [PermanentTypeFilter::Creature]
                    && addition.creature_types == ["Treefolk"]
        ));
        assert_eq!(
            kinds[1],
            ContinuousEffectKind::Layer7bSetPt {
                power: 3,
                toughness: 3,
            }
        );
        assert_eq!(
            &kinds[2..],
            [
                ContinuousEffectKind::Layer6AddKeyword(Keyword::Vigilance),
                ContinuousEffectKind::Layer6AddKeyword(Keyword::Hexproof),
                ContinuousEffectKind::Layer6AddKeyword(Keyword::Haste),
            ]
        );
    }
}
