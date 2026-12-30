use super::*;
use crate::engine::damage::{DamageEvent, DamageRecipient, DamageSpec};
use tricerules_card_model::primitives::SubjectDamageRecipient;

// Resolve the retained typed occurrence, never an unrelated player with the same number.
pub(super) fn current_damage_recipient(
    engine: &GameEngine,
    target: &StackTarget,
) -> Option<DamageRecipient> {
    let player = match rv1::TargetRefKind::try_from(target.kind).ok()? {
        rv1::TargetRefKind::Player => true,
        rv1::TargetRefKind::Permanent => false,
        rv1::TargetRefKind::Unspecified => target.zone_change_generation.is_none(),
        _ => return None,
    };
    if player {
        return engine
            .state
            .player_idx(target.object_id as PlayerId)
            .filter(|index| !engine.state.players[*index].has_lost)
            .map(|index| DamageRecipient::Player(engine.state.players[index].id));
    }
    (stack_target_identity_is_current(engine, target)
        && engine
            .state
            .objects
            .get(&target.object_id)
            .is_some_and(|object| {
                object.zone == Zone::Battlefield && object.phase_status.is_none()
            }))
    .then_some(DamageRecipient::Permanent(target.object_id))
}

pub(super) fn damage_target(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DamageTarget { amount, .. } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let source_has_deathtouch = cx
        .engine
        .resolving_source_has_keyword(cx.top, Keyword::Deathtouch);
    let source_has_lifelink = cx
        .engine
        .resolving_source_has_keyword(cx.top, Keyword::Lifelink);
    let parked_stack = cx.parked_stack();
    let Some(tid) = cx
        .targets
        .first()
        .copied()
        .filter(|&target| cx.target_is_current_in_role(target, 0))
    else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(recipient) = cx
        .target_receipt_in_role(tid, 0)
        .and_then(|receipt| current_damage_recipient(cx.engine, receipt))
    else {
        return Ok(EffectOutcome::Continue);
    };
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let top = cx.top;
    let spell_label = cx.spell_label;

    // CR 107.3: `amount` may be the cast-time X (Fireball) or a literal (Bolt).
    let amount = engine.resolve_amount(
        &amount,
        AmountContext::for_stack_item(top, top.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let damage = vec![DamageSpec {
        event: DamageEvent::noncombat(
            resolving_damage_source_id(top),
            top.controller,
            spell_label,
            recipient,
            amount,
        ),
        source_has_deathtouch,
        source_has_lifelink,
    }];
    let Some(completed) =
        engine.process_or_park_damage_batch_with_stack(parked_stack, damage, events)?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    engine.commit_completed_damage_batch(&completed, events)?;
    engine.record_damage_results(&completed, cx.effect_result);

    Ok(EffectOutcome::Continue)
}

pub(super) fn creature_deals_damage_equal_to_power(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreatureDealsDamageEqualToPower {
        power_multiplier, ..
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let Some(source) = cx
        .targets_by_role
        .first()
        .and_then(|targets| targets.first())
        .copied()
    else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(recipient) = cx
        .targets_by_role
        .get(1)
        .and_then(|targets| targets.first())
        .copied()
    else {
        return Ok(EffectOutcome::Continue);
    };
    if !cx.target_is_current_in_role(recipient, 1) {
        return Ok(EffectOutcome::Continue);
    }
    let Some(source_generation) = cx
        .target_receipt_in_role(source, 0)
        .and_then(|receipt| receipt.zone_change_generation)
    else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(controller) = cx
        .engine
        .controller_at_generation(source, source_generation)
    else {
        return Ok(EffectOutcome::Continue);
    };
    let amount = cx
        .engine
        .object_power_toughness(source, source_generation)
        .0
        .saturating_mul(i64::from(power_multiplier))
        .clamp(0, i64::from(u32::MAX)) as u32;
    let source_label = if cx
        .engine
        .object_is_current_battlefield_generation(source, source_generation)
    {
        object_display_name(&cx.engine.state, cx.engine.registry, source)
    } else {
        cx.engine
            .state
            .last_known_information
            .names(&(source, source_generation))
            .and_then(|names| names.iter().find(|name| !name.is_empty()))
            .cloned()
            .unwrap_or_else(|| "Unknown source".to_string())
    };
    let mut event = DamageEvent::noncombat(
        source,
        controller,
        source_label,
        DamageRecipient::Permanent(recipient),
        amount,
    );
    event.source.zone_change_generation = Some(source_generation);
    let damage = vec![DamageSpec {
        event,
        source_has_deathtouch: cx.engine.object_has_keyword_at_generation(
            source,
            source_generation,
            Keyword::Deathtouch,
        ),
        source_has_lifelink: cx.engine.object_has_keyword_at_generation(
            source,
            source_generation,
            Keyword::Lifelink,
        ),
    }];
    let Some(completed) = cx
        .engine
        .process_or_park_damage_batch(cx.top, damage, cx.events)?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    cx.engine
        .commit_completed_damage_batch(&completed, cx.events)?;
    Ok(EffectOutcome::Continue)
}

/// The subject is the source (CR 120.2b), live or as it last existed, under its own or last-known
/// controller. A permanent that is not a creature deals no damage (Champion of the Path ruling).
pub(super) fn subject_deals_damage_equal_to_power(
    cx: &mut EffectCx<'_>,
    subject: EffectSubject,
    to: SubjectDamageRecipient,
) -> Result<EffectOutcome, EngineError> {
    let identity = match subject {
        EffectSubject::TriggerObject => cx
            .top
            .trigger_context
            .observed_object
            .map(|object| (object.object_id, object.zone_change_generation)),
        EffectSubject::AttachedObject => cx.top.source_permanent_id.and_then(|source| {
            crate::engine::targeting::attached_object_identity(
                &cx.engine.state,
                source,
                cx.top.source_zone_change,
            )
        }),
        _ => {
            return Err(EngineError::Illegal(
                "power damage requires a trigger or attached object",
            ))
        }
    };
    let Some((source, generation)) = identity else {
        return Ok(EffectOutcome::Continue);
    };
    let live = cx
        .engine
        .object_is_current_battlefield_generation(source, generation);
    let is_creature = if live {
        cx.engine
            .characteristics(source)
            .is_some_and(|c| c.is_creature())
    } else {
        cx.engine
            .state
            .last_known_information
            .types(&(source, generation))
            .is_some_and(|types| types.iter().any(|t| t == "Creature"))
    };
    let Some(controller) = cx
        .engine
        .controller_at_generation(source, generation)
        .filter(|_| is_creature)
    else {
        return Ok(EffectOutcome::Continue);
    };
    let amount = cx
        .engine
        .object_power_toughness(source, generation)
        .0
        .clamp(0, i64::from(u32::MAX)) as u32;
    let source_label = if live {
        object_display_name(&cx.engine.state, cx.engine.registry, source)
    } else {
        cx.engine
            .state
            .last_known_information
            .names(&(source, generation))
            .and_then(|names| names.iter().find(|name| !name.is_empty()))
            .cloned()
            .unwrap_or_else(|| "Unknown source".to_string())
    };
    let source_has_lifelink =
        cx.engine
            .object_has_keyword_at_generation(source, generation, Keyword::Lifelink);
    let recipients = match to {
        SubjectDamageRecipient::EachOpponent => {
            player_recipients(cx, PlayerRecipient::EachOpponent)
        }
        SubjectDamageRecipient::SubjectController => vec![controller],
    };
    let damage = recipients
        .into_iter()
        .map(|player| {
            let mut event = DamageEvent::noncombat(
                source,
                controller,
                source_label.clone(),
                DamageRecipient::Player(player),
                amount,
            );
            event.source.zone_change_generation = Some(generation);
            DamageSpec {
                event,
                source_has_deathtouch: false,
                source_has_lifelink,
            }
        })
        .collect();
    let parked_stack = cx.parked_stack();
    let Some(completed) =
        cx.engine
            .process_or_park_damage_batch_with_stack(parked_stack, damage, cx.events)?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    cx.engine
        .commit_completed_damage_batch(&completed, cx.events)?;
    Ok(EffectOutcome::Continue)
}

pub(super) fn fight(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Fight { first, second } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };

    let first_filter_index = matches!(first, EffectSubject::Chosen(_)).then_some(0);
    let second_filter_index = matches!(second, EffectSubject::Chosen(_))
        .then_some(usize::from(first_filter_index.is_some()));
    let first_id = match first_filter_index {
        Some(role_index) => cx.first_current_battlefield_target(role_index),
        None => resolve_effect_subject(cx.engine, cx.top, cx.targets, &first),
    };
    let Some(first_id) = first_id else {
        return Ok(EffectOutcome::Continue);
    };
    let second_id = match second_filter_index {
        Some(role_index) => cx.first_current_battlefield_target(role_index),
        None => resolve_effect_subject(cx.engine, cx.top, cx.targets, &second),
    };
    let Some(second_id) = second_id else {
        return Ok(EffectOutcome::Continue);
    };

    let Some(first_characteristics) = cx.engine.characteristics(first_id) else {
        return Ok(EffectOutcome::Continue);
    };
    let Some(second_characteristics) = cx.engine.characteristics(second_id) else {
        return Ok(EffectOutcome::Continue);
    };
    if !first_characteristics.is_creature() || !second_characteristics.is_creature() {
        return Ok(EffectOutcome::Continue);
    }

    let first_power = first_characteristics.power.unwrap_or(0);
    let second_power = second_characteristics.power.unwrap_or(0);
    let first_controller = first_characteristics.controller;
    let second_controller = second_characteristics.controller;
    let first_has_deathtouch = cx
        .engine
        .effective_has_keyword(first_id, Keyword::Deathtouch);
    let first_has_lifelink = cx.engine.effective_has_keyword(first_id, Keyword::Lifelink);
    let second_has_deathtouch = cx
        .engine
        .effective_has_keyword(second_id, Keyword::Deathtouch);
    let second_has_lifelink = cx
        .engine
        .effective_has_keyword(second_id, Keyword::Lifelink);
    let first_name = object_display_name(&cx.engine.state, cx.engine.registry, first_id);
    let second_name = object_display_name(&cx.engine.state, cx.engine.registry, second_id);

    let damage = if first_id == second_id {
        vec![DamageSpec {
            event: DamageEvent::noncombat(
                first_id,
                first_controller,
                first_name,
                DamageRecipient::Permanent(first_id),
                first_power.saturating_mul(2),
            ),
            source_has_deathtouch: first_has_deathtouch,
            source_has_lifelink: first_has_lifelink,
        }]
    } else {
        vec![
            DamageSpec {
                event: DamageEvent::noncombat(
                    first_id,
                    first_controller,
                    first_name,
                    DamageRecipient::Permanent(second_id),
                    first_power,
                ),
                source_has_deathtouch: first_has_deathtouch,
                source_has_lifelink: first_has_lifelink,
            },
            DamageSpec {
                event: DamageEvent::noncombat(
                    second_id,
                    second_controller,
                    second_name,
                    DamageRecipient::Permanent(first_id),
                    second_power,
                ),
                source_has_deathtouch: second_has_deathtouch,
                source_has_lifelink: second_has_lifelink,
            },
        ]
    };
    let Some(completed) = cx
        .engine
        .process_or_park_damage_batch(cx.top, damage, cx.events)?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    cx.engine
        .commit_completed_damage_batch(&completed, cx.events)?;
    Ok(EffectOutcome::Continue)
}

pub(super) fn damage_targets(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DamageTargets {
        target: _,
        amount,
        division,
        ..
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let source_has_deathtouch = cx
        .engine
        .resolving_source_has_keyword(cx.top, Keyword::Deathtouch);
    let source_has_lifelink = cx
        .engine
        .resolving_source_has_keyword(cx.top, Keyword::Lifelink);
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let targets = cx.targets;
    let target_group_index = cx.target_role_group_indices.first().copied();
    let target_receipts = cx
        .target_receipts
        .iter()
        .filter(|target| {
            Some(target.group_index) == target_group_index && targets.contains(&target.object_id)
        })
        .collect::<Vec<_>>();
    let controller = cx.controller;
    let spell_label = cx.spell_label;

    // CR 608.2b: skip targets that became illegal at resolution. Fireball's even division is
    // calculated only after that filtering; Fire's choose-at-cast allocation remains attached to
    // each target independently.
    let even_damage = if matches!(division, DamageDivision::EvenAtResolution) {
        let legal_count = target_receipts
            .iter()
            .filter(|target| current_damage_recipient(engine, target).is_some())
            .count() as u32;
        if legal_count == 0 {
            0
        } else {
            engine
                .resolve_amount(
                    &amount,
                    AmountContext::for_stack_item(cx.top, controller)
                        .with_previous_effect_result(cx.previous_effect_result),
                )
                .checked_div(legal_count)
                .unwrap_or(0)
        }
    } else {
        0
    };
    let per_target_damage = if matches!(division, DamageDivision::PerTarget) {
        engine.resolve_amount(
            &amount,
            AmountContext::for_stack_item(cx.top, controller)
                .with_previous_effect_result(cx.previous_effect_result),
        )
    } else {
        0
    };
    let mut damage = Vec::new();
    for target in &target_receipts {
        let tid = target.object_id;
        let damage_amount = if matches!(division, DamageDivision::EvenAtResolution) {
            even_damage
        } else if matches!(division, DamageDivision::PerTarget) {
            per_target_damage
        } else {
            target.damage_amount
        };
        if damage_amount == 0 {
            continue;
        }
        let Some(recipient) = current_damage_recipient(engine, target) else {
            events.push(ev_log(format!(
                "{spell_label}: target {tid} is no longer legal, skipping."
            )));
            continue;
        };
        damage.push(DamageSpec {
            event: DamageEvent::noncombat(
                resolving_damage_source_id(cx.top),
                controller,
                spell_label,
                recipient,
                damage_amount,
            ),
            source_has_deathtouch,
            source_has_lifelink,
        });
    }
    let Some(completed) = engine.process_or_park_damage_batch(cx.top, damage, events)? else {
        return Ok(EffectOutcome::Suspended);
    };
    engine.commit_completed_damage_batch(&completed, events)?;

    Ok(EffectOutcome::Continue)
}

/// CR 120.3a + CR 115.1: untargeted damage to a named player (Sulfuric Vortex, Serendib Efreet).
///
/// Deliberately *not* folded into [`damage_targets`]: that one gates both its branches on a
/// per-target `damage_amount == 0` check and logs unconditionally, so sharing a body would
/// change its behaviour.
pub(super) fn damage_player(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DamagePlayer { amount, who } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let amount = cx.engine.resolve_amount(
        &amount,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let parked_stack = cx.parked_stack();
    let source_has_lifelink = cx
        .engine
        .resolving_source_has_keyword(cx.top, Keyword::Lifelink);
    // CR 101.4: APNAP for the multi-player recipients, so the log and the life-loss order are
    // reproducible in a replay.
    let recipients = player_recipients(cx, who);
    // CR 113.7a / 120.3f: damage and lifelink belong to the source's current
    // controller (or its incarnation's LKI), independently of the trigger controller.
    let damage_controller = source_controller(cx.engine, cx.top).unwrap_or(cx.controller);
    let damage: Vec<_> = recipients
        .into_iter()
        .map(|player| DamageSpec {
            event: DamageEvent::noncombat(
                resolving_damage_source_id(cx.top),
                damage_controller,
                cx.spell_label,
                DamageRecipient::Player(player),
                amount,
            ),
            source_has_deathtouch: false,
            source_has_lifelink,
        })
        .collect();
    let Some(completed) =
        cx.engine
            .process_or_park_damage_batch_with_stack(parked_stack, damage, cx.events)?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    cx.engine
        .commit_completed_damage_batch(&completed, cx.events)?;
    Ok(EffectOutcome::Continue)
}

pub(super) fn damage_attacked_player_or_planeswalker(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::DamageAttackedPlayerOrPlaneswalker { amount } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let recipient = if let Some(player) = cx.top.trigger_context.attacked_player {
        cx.engine
            .state
            .player_idx(player)
            .filter(|&index| !cx.engine.state.players[index].has_lost)
            .map(|_| DamageRecipient::Player(player))
    } else if let Some(permanent) = cx.top.trigger_context.attacked_planeswalker {
        let generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&permanent.object_id)
            .copied()
            .unwrap_or(0);
        cx.engine
            .state
            .objects
            .get(&permanent.object_id)
            .is_some_and(|object| object.zone == Zone::Battlefield)
            .then_some(())
            .filter(|_| generation == permanent.zone_change_generation)
            .map(|_| DamageRecipient::Permanent(permanent.object_id))
    } else {
        None
    };
    let Some(recipient) = recipient else {
        return Ok(EffectOutcome::Continue);
    };
    let amount = cx.engine.resolve_amount(
        &amount,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    if amount == 0 {
        return Ok(EffectOutcome::Continue);
    }
    let source_has_lifelink = cx
        .engine
        .resolving_source_has_keyword(cx.top, Keyword::Lifelink);
    let damage = vec![DamageSpec {
        event: DamageEvent::noncombat(
            resolving_damage_source_id(cx.top),
            super::source_controller(cx.engine, cx.top).unwrap_or(cx.controller),
            cx.spell_label,
            recipient,
            amount,
        ),
        source_has_deathtouch: cx
            .engine
            .resolving_source_has_keyword(cx.top, Keyword::Deathtouch),
        source_has_lifelink,
    }];
    let Some(completed) = cx
        .engine
        .process_or_park_damage_batch(cx.top, damage, cx.events)?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    cx.engine
        .commit_completed_damage_batch(&completed, cx.events)?;
    Ok(EffectOutcome::Continue)
}

#[cfg(test)]
mod damage_source_tests {
    use super::*;

    fn item(id: ObjectId, source_permanent_id: Option<ObjectId>) -> StackItem {
        StackItem {
            phyrexian_symbols_paid_with_life: 0,
            prototyped: false,
            mana_spent_to_cast: Default::default(),
            id,
            controller: 0,
            card_id: "test".into(),
            targets: Vec::new(),
            ability_text: source_permanent_id.map(|_| "ability".into()),
            source_permanent_id,
            source_owner: source_permanent_id.map(|_| 0),
            source_zone_change: 0,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: None,
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: source_permanent_id.is_some(),
            is_copy: false,
            face_index: 0,
            cast_method: SpellCastMethod::Normal,
            returned_attacker_assignment: None,
            chosen_x: 0,
            chosen_modes: Vec::new(),
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: None,
            cast_cost_receipts: Vec::new(),
            payment_result: CardResultCohort::default(),
            exiled_cohorts: Default::default(),
            copy_exceptions: Vec::new(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: TriggerContext::default(),
        }
    }

    #[test]
    fn spells_deal_damage_as_the_stack_card_and_abilities_as_their_physical_source() {
        assert_eq!(resolving_damage_source_id(&item(40, None)), 40);
        assert_eq!(resolving_damage_source_id(&item(90, Some(12))), 12);
    }

    fn fight_engine() -> (GameEngine, ObjectId, ObjectId) {
        let decks = Some(vec![
            vec!["grizzly_bears".to_string(); 20],
            vec!["hill_giant".to_string(); 20],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            117_900,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("new");
        let first = engine.state.players[0]
            .library
            .pop_front()
            .expect("first fighter");
        let second = engine.state.players[1]
            .library
            .pop_front()
            .expect("second fighter");
        for (player, object_id) in [(0, first), (1, second)] {
            engine.state.players[player].battlefield.push(object_id);
            let object = engine.state.objects.get_mut(&object_id).expect("fighter");
            object.zone = Zone::Battlefield;
            object.summoning_sick = false;
        }
        (engine, first, second)
    }

    fn resolve_source_fight(
        engine: &mut GameEngine,
        source: ObjectId,
        chosen: ObjectId,
    ) -> Result<EffectOutcome, EngineError> {
        let top = item(900, Some(source));
        let chosen_generation = engine
            .state
            .zone_change_generation
            .get(&chosen)
            .copied()
            .unwrap_or(0);
        let targets = vec![chosen];
        let targets_by_role = vec![vec![chosen]];
        let target_receipts = vec![StackTarget {
            counter_amount: 0,
            object_id: chosen,
            group_index: 0,
            damage_amount: 0,
            kind: rv1::TargetRefKind::Permanent as i32,
            zone_change_generation: Some(chosen_generation),
            required_controller: None,
        }];
        let target_role_group_indices = vec![0];
        let previous_effect_result = OperationResults::default();
        let mut effect_result = OperationResults::default();
        let mut events = Vec::new();
        let mut cx = EffectCx {
            engine,
            events: &mut events,
            targets: &targets,
            targets_by_role: &targets_by_role,
            target_receipts: &target_receipts,
            target_role_group_indices: &target_role_group_indices,
            top: &top,
            controller: 0,
            affected_player: 0,
            spell_label: "test fight ability",
            previous_effect_result: &previous_effect_result,
            effect_result: &mut effect_result,
            effect_index: 0,
            resume_previous_result: None,
            program_state: None,
        };
        fight(
            &mut cx,
            SpellEffectKind::Fight {
                first: EffectSubject::Source,
                second: EffectSubject::Chosen(Box::new(ObjectFilter::default_creature())),
            },
        )
    }

    fn resolve_chosen_power_damage(
        engine: &mut GameEngine,
        source: ObjectId,
        source_generation: u64,
        recipient: ObjectId,
        include_source_receipt: bool,
    ) -> Result<EffectOutcome, EngineError> {
        let top = item(900, None);
        let recipient_generation = engine
            .state
            .zone_change_generation
            .get(&recipient)
            .copied()
            .unwrap_or(0);
        let targets = vec![source, recipient];
        let targets_by_role = vec![vec![source], vec![recipient]];
        let mut target_receipts = Vec::new();
        if include_source_receipt {
            target_receipts.push(StackTarget {
                counter_amount: 0,
                object_id: source,
                group_index: 0,
                damage_amount: 0,
                kind: rv1::TargetRefKind::Permanent as i32,
                zone_change_generation: Some(source_generation),
                required_controller: None,
            });
        }
        target_receipts.push(StackTarget {
            counter_amount: 0,
            object_id: recipient,
            group_index: 1,
            damage_amount: 0,
            kind: rv1::TargetRefKind::Permanent as i32,
            zone_change_generation: Some(recipient_generation),
            required_controller: None,
        });
        let target_role_group_indices = vec![0, 1];
        let previous_effect_result = OperationResults::default();
        let mut effect_result = OperationResults::default();
        let mut events = Vec::new();
        let mut cx = EffectCx {
            engine,
            events: &mut events,
            targets: &targets,
            targets_by_role: &targets_by_role,
            target_receipts: &target_receipts,
            target_role_group_indices: &target_role_group_indices,
            top: &top,
            controller: 0,
            affected_player: 0,
            spell_label: "test bite",
            previous_effect_result: &previous_effect_result,
            effect_result: &mut effect_result,
            effect_index: 0,
            resume_previous_result: None,
            program_state: None,
        };
        creature_deals_damage_equal_to_power(
            &mut cx,
            SpellEffectKind::CreatureDealsDamageEqualToPower {
                source: ObjectFilter::default_creature(),
                target: ObjectFilter::default_creature(),
                power_multiplier: 1,
            },
        )
    }

    #[test]
    fn source_bound_fight_resolves_with_only_the_opposing_creature_targeted() {
        let (mut engine, first, second) = fight_engine();

        assert_eq!(
            resolve_source_fight(&mut engine, first, second).expect("fight"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.objects[&first].damage, 3);
        assert_eq!(engine.state.objects[&second].damage, 2);
    }

    #[test]
    fn stale_source_bound_fighter_causes_no_fight_damage() {
        let (mut engine, first, second) = fight_engine();
        *engine
            .state
            .zone_change_generation
            .entry(first)
            .or_default() += 1;

        assert_eq!(
            resolve_source_fight(&mut engine, first, second).expect("no-op fight"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.objects[&first].damage, 0);
        assert_eq!(engine.state.objects[&second].damage, 0);
    }

    #[test]
    fn a_creature_fighting_itself_deals_twice_its_power_once() {
        let (mut engine, first, _) = fight_engine();
        engine.state.players[0].life = 10;
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(first),
            kind: ContinuousEffectKind::Layer6AddKeyword(Keyword::Lifelink),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });

        assert_eq!(
            resolve_source_fight(&mut engine, first, first).expect("self fight"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.players[0].life, 14);
        assert_eq!(engine.state.objects[&first].damage, 4);
    }

    #[test]
    fn chosen_power_damage_uses_the_captured_source_generation_after_return() {
        let (mut engine, source, recipient) = fight_engine();
        engine.state.players[0].life = 10;
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6AddKeyword(Keyword::Lifelink),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
        super::super::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("source leaves");
        engine.state.continuous_effects.clear();
        super::super::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(1),
        )
        .expect("same object returns under the opponent's control");
        engine.state.objects.get_mut(&source).expect("source").power = Some(6);
        assert_ne!(
            engine
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            source_generation
        );

        assert_eq!(
            resolve_chosen_power_damage(&mut engine, source, source_generation, recipient, true)
                .expect("captured source damage"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.objects[&recipient].damage, 2);
        assert_eq!(engine.state.players[0].life, 12);
    }

    #[test]
    fn chosen_power_damage_requires_a_role_zero_generation_receipt() {
        let (mut engine, source, recipient) = fight_engine();
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);

        assert_eq!(
            resolve_chosen_power_damage(&mut engine, source, source_generation, recipient, false)
                .expect("missing receipt fails closed"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.objects[&recipient].damage, 0);
    }

    #[test]
    fn chosen_power_damage_still_requires_the_recipient_generation() {
        let (mut engine, source, recipient) = fight_engine();
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        super::super::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            recipient,
            Zone::Graveyard,
            None,
        )
        .expect("recipient leaves");

        assert_eq!(
            resolve_chosen_power_damage(&mut engine, source, source_generation, recipient, true)
                .expect("departed recipient remains a no-op"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.objects[&recipient].damage, 0);
    }

    #[test]
    fn chosen_power_damage_keeps_a_current_same_generation_source_control() {
        let (mut engine, source, recipient) = fight_engine();
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);

        assert_eq!(
            resolve_chosen_power_damage(&mut engine, source, source_generation, recipient, true)
                .expect("same-generation source damage"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.objects[&recipient].damage, 2);
    }

    #[test]
    fn chosen_power_damage_projects_zero_for_same_generation_without_power() {
        let (mut engine, source, recipient) = fight_engine();
        let old_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        super::super::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("source leaves");
        super::super::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(0),
        )
        .expect("same object returns");
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let old_power = engine
            .state
            .last_known_information
            .power_toughness(&(source, old_generation))
            .expect("old generation power is retained")
            .0;
        assert_eq!(old_power, Some(2));
        let mut values = engine.copiable_values_for(source).expect("copiable values");
        values.face.types = vec!["Artifact".into()];
        values.face.power = None;
        values.face.toughness = None;
        engine
            .state
            .objects
            .get_mut(&source)
            .expect("source")
            .copiable_values = Some(values);
        let characteristics = engine.characteristics(source).expect("current source");
        assert!(!characteristics.is_creature());
        assert_eq!(characteristics.signed_power, None);

        assert_eq!(
            resolve_chosen_power_damage(&mut engine, source, source_generation, recipient, true)
                .expect("current exact generation projects zero"),
            EffectOutcome::Continue
        );

        assert_eq!(engine.state.objects[&recipient].damage, 0);
    }

    #[test]
    fn chosen_power_damage_clamps_signed_power_above_u32_max() {
        let (mut engine, source, recipient) = fight_engine();
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let oversized_power = i64::from(u32::MAX) + 1;
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer7bSetPower {
                power: oversized_power,
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
        assert_eq!(
            engine.object_power_toughness(source, source_generation).0,
            oversized_power
        );
        assert_eq!(
            resolve_chosen_power_damage(&mut engine, source, source_generation, recipient, true)
                .expect("clamped damage is representable"),
            EffectOutcome::Continue
        );
        assert_eq!(
            engine.state.objects[&recipient].damage,
            u32::MAX,
            "damage from power above u32::MAX must clamp to the maximum damage amount"
        );
    }
}
