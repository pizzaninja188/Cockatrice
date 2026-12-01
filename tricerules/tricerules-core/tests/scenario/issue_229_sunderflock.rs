use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::state::Zone;

fn cast_sunderflock(engine: &mut GameEngine) -> u32 {
    let slot = hand_index_for_card(engine, 0, "sunderflock");
    let source = engine.state.players[0].hand[slot];
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
    source
}

fn resolve_top(engine: &mut GameEngine) -> RuledEventBatch {
    let count = engine.state.players.len();
    let mut batch = None;
    for _ in 0..count {
        batch = Some(
            engine
                .apply_scenario_command(engine.state.priority_player_id(), &pass())
                .unwrap(),
        );
    }
    batch.unwrap()
}

fn setup() -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        229_001,
        &[0, 1],
        20,
        Some(vec![
            deck_with("island", &["sunderflock"]),
            forest_only_deck(),
        ]),
        true,
    )
    .expect("Sunderflock is registered for scenario coverage");
    advance_to_main1_from_game_start(&mut engine);
    ensure_card_in_hand(&mut engine, 0, "sunderflock");
    engine.state.players[0].mana_pool.ordinary_mut().blue = 9;
    engine
}

fn grant_sacrifice_for_blue(engine: &mut GameEngine, source: u32) {
    use tricerules_cards::{ContinuousEffectKind, EffectDuration};
    use tricerules_core::state::{AffectedScope, ContinuousEffect};

    let fixture = r#"(id: "issue_239_mana_elemental", name: "Issue 239 Mana Elemental",
        face_id: "issue_239_mana_elemental", types: ["Creature"], power: 1, toughness: 1,
        activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
            costs: [SacrificeSelf], effect: [ProduceMana(options: [(u: 1)])])])"#;
    let registry = tricerules_cards::CardRegistry::from_chunks_and_tokens(&[fixture], &[])
        .expect("scenario mana ability is valid card data");
    let ability = registry
        .get("issue_239_mana_elemental")
        .unwrap()
        .primary_face()
        .activated_abilities[0]
        .clone();
    engine.state.add_activated_ability_grant(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(source),
        kind: ContinuousEffectKind::GrantActivatedAbility(Box::new(ability)),
        condition: None,
        duration: EffectDuration::WhileSourceOnBattlefield,
        timestamp: engine.state.command_index,
    });
    engine.initial_response_batch();
}

fn grant_nonmana_ability(engine: &mut GameEngine, source: u32) {
    use tricerules_cards::{ContinuousEffectKind, EffectDuration};
    use tricerules_core::state::{AffectedScope, ContinuousEffect};

    let fixture = r#"(id: "issue_239_life_elemental", name: "Issue 239 Life Elemental",
        face_id: "issue_239_life_elemental", types: ["Creature"], power: 1, toughness: 1,
        activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
            costs: [], effect: [GainLife(amount: 1)])])"#;
    let registry = tricerules_cards::CardRegistry::from_chunks_and_tokens(&[fixture], &[])
        .expect("scenario nonmana ability is valid card data");
    let ability = registry
        .get("issue_239_life_elemental")
        .unwrap()
        .primary_face()
        .activated_abilities[0]
        .clone();
    engine.state.add_activated_ability_grant(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(source),
        kind: ContinuousEffectKind::GrantActivatedAbility(Box::new(ability)),
        condition: None,
        duration: EffectDuration::WhileSourceOnBattlefield,
        timestamp: engine.state.command_index,
    });
    engine.initial_response_batch();
}

fn grant_any_creature_dies_life_trigger(engine: &mut GameEngine, source: u32) {
    use tricerules_cards::{ContinuousEffectKind, EffectDuration};
    use tricerules_core::state::{AffectedScope, ContinuousEffect};

    let fixture = r#"(id: "issue_239_death_watcher", name: "Issue 239 Death Watcher",
        face_id: "issue_239_death_watcher", types: ["Creature"], power: 1, toughness: 1,
        triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
            trigger: WheneverCreatureDies(controller: AnyPlayer, filter: (exclude_source: false)),
            effect: [GainLife(amount: 1)])])"#;
    let registry = tricerules_cards::CardRegistry::from_chunks_and_tokens(&[fixture], &[])
        .expect("scenario death trigger is valid card data");
    let ability = registry
        .get("issue_239_death_watcher")
        .unwrap()
        .primary_face()
        .triggered_abilities[0]
        .clone();
    engine.state.add_triggered_ability_grant(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(source),
        kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
        condition: None,
        duration: EffectDuration::WhileSourceOnBattlefield,
        timestamp: engine.state.command_index,
    });
}

fn begin_cast_transaction(engine: &mut GameEngine, player: i32, command: RuledCommand) -> u64 {
    use tricerules_proto::ruled::v1::{BeginSpellCast, SpellCastAnnouncement};

    let Some(Cmd::CastSpell(cast)) = command.cmd else {
        panic!("expected legacy cast fixture")
    };
    let announcement = SpellCastAnnouncement {
        as_foretold_source: None,
        targets: cast.targets,
        x_value: cast.x_value,
        flex_payments: cast.flex_payments,
        face_index: cast.face_index,
        selected_modes: cast.selected_modes,
        source: cast.source,
        prototyped: cast.prototyped,
        cost_selections: cast.cost_selections,
        cast_cost_group_selections: cast.cast_cost_group_selections,
        cast_method: cast.cast_method,
        casting_permission_id: cast.casting_permission_id,
    };
    engine
        .apply_scenario_command(
            player,
            &RuledCommand {
                cmd: Some(Cmd::BeginSpellCast(BeginSpellCast {
                    announcement: Some(announcement),
                })),
            },
        )
        .expect("begin cast transaction");
    engine
        .state
        .pending_spell_cast
        .as_ref()
        .unwrap()
        .transaction_id
}

fn begin_cast_command(command: RuledCommand) -> RuledCommand {
    use tricerules_proto::ruled::v1::{BeginSpellCast, SpellCastAnnouncement};

    let Some(Cmd::CastSpell(cast)) = command.cmd else {
        panic!("expected legacy cast fixture")
    };
    RuledCommand {
        cmd: Some(Cmd::BeginSpellCast(BeginSpellCast {
            announcement: Some(SpellCastAnnouncement {
                as_foretold_source: None,
                targets: cast.targets,
                x_value: cast.x_value,
                flex_payments: cast.flex_payments,
                face_index: cast.face_index,
                selected_modes: cast.selected_modes,
                source: cast.source,
                prototyped: cast.prototyped,
                cost_selections: cast.cost_selections,
                cast_cost_group_selections: cast.cast_cost_group_selections,
                cast_method: cast.cast_method,
                casting_permission_id: cast.casting_permission_id,
            }),
        })),
    }
}

#[test]
fn issue_239_sunderflock_cost_stays_locked_while_activating_mana_abilities() {
    use tricerules_proto::ruled::v1::{
        BeginSpellCast, CommitSpellCast, PaymentMana, PaymentSelection, PreviewPayment,
        SpellCastAnnouncement,
    };

    let mut engine = setup();
    let elemental = inject_creature_on_battlefield(&mut engine, 0, "air_elemental");
    grant_sacrifice_for_blue(&mut engine, elemental);
    engine.state.players[0].mana_pool.ordinary_mut().blue = 4;

    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let cast = cast_spell(slot, vec![]);
    let Some(Cmd::CastSpell(cast)) = cast.cmd else {
        unreachable!()
    };
    let announcement = SpellCastAnnouncement {
        as_foretold_source: None,
        targets: cast.targets,
        x_value: cast.x_value,
        flex_payments: cast.flex_payments,
        face_index: cast.face_index,
        selected_modes: cast.selected_modes,
        source: cast.source,
        prototyped: cast.prototyped,
        cost_selections: cast.cost_selections,
        cast_cost_group_selections: cast.cast_cost_group_selections,
        cast_method: cast.cast_method,
        casting_permission_id: cast.casting_permission_id,
    };
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::BeginSpellCast(BeginSpellCast {
                    announcement: Some(announcement),
                })),
            },
        )
        .expect("the Elemental determines Sunderflock's total cost at begin");
    let pending = engine.state.pending_spell_cast.as_ref().unwrap();
    assert_eq!(pending.locked_total_cost, "{2}{U}{U}");
    let transaction_id = pending.transaction_id;

    engine
        .apply_scenario_command(0, &activate_ability(elemental, 1, vec![]))
        .expect("the Elemental's mana ability resolves during payment");
    assert_eq!(engine.state.objects[&elemental].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().blue, 5);

    let proposed = CommitSpellCast {
        transaction_id,
        payment: Some(PaymentSelection {
            mana: Some(PaymentMana {
                u: 4,
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    let preview = engine.preview_payment_scenario(
        0,
        &PreviewPayment {
            transaction_id,
            revision: 1,
            commit_spell_cast: Some(proposed),
            ..Default::default()
        },
    );
    assert!(preview.valid && preview.complete, "{preview:?}");

    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CommitSpellCast(CommitSpellCast {
                    transaction_id,
                    payment: preview.selection,
                    restricted_mana: preview.restricted_mana,
                })),
            },
        )
        .expect("the four-mana total was locked before the Elemental was sacrificed");
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().blue, 1);
}

#[test]
fn issue_239_cancel_restores_exact_source_but_keeps_mana_ability_changes() {
    use tricerules_proto::ruled::v1::{CancelSpellCast, CommitSpellCast};

    let mut engine = setup();
    let elemental = inject_creature_on_battlefield(&mut engine, 0, "air_elemental");
    grant_sacrifice_for_blue(&mut engine, elemental);
    engine.state.players[0].mana_pool.ordinary_mut().blue = 4;
    let hand_before = engine.state.players[0].hand.clone();
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let source = hand_before[slot];
    let generation_before = engine
        .state
        .zone_change_generation
        .get(&source)
        .copied()
        .unwrap_or(0);
    let transaction_id = begin_cast_transaction(&mut engine, 0, cast_spell(slot, vec![]));
    assert_eq!(engine.state.objects[&source].zone, Zone::Stack);

    engine
        .apply_scenario_command(0, &activate_ability(elemental, 1, vec![]))
        .expect("mana ability during casting");
    let before_wrong_commit = format!("{:?}", engine.state);
    assert!(engine
        .apply_scenario_command(
            1,
            &RuledCommand {
                cmd: Some(Cmd::CommitSpellCast(CommitSpellCast {
                    transaction_id,
                    ..Default::default()
                })),
            },
        )
        .is_err());
    assert_eq!(format!("{:?}", engine.state), before_wrong_commit);

    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
            },
        )
        .expect("cancel cast transaction");
    assert_eq!(engine.state.players[0].hand, hand_before);
    assert_eq!(engine.state.objects[&source].zone, Zone::Hand);
    assert_eq!(
        engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0),
        generation_before
    );
    assert_eq!(engine.state.objects[&elemental].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().blue, 5);
    assert!(engine.state.pending_spell_cast.is_none());
}

#[test]
fn issue_239_pending_cast_rejects_unrelated_and_stale_commands_without_mutation() {
    use tricerules_proto::ruled::v1::{CancelSpellCast, CommitSpellCast};

    let mut engine = setup();
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let transaction_id = begin_cast_transaction(&mut engine, 0, cast_spell(slot, vec![]));
    for command in [
        pass(),
        cast_spell(0, vec![]),
        RuledCommand {
            cmd: Some(Cmd::CommitSpellCast(CommitSpellCast {
                transaction_id: transaction_id + 1,
                ..Default::default()
            })),
        },
    ] {
        let before = serde_json::to_value(&engine.state).unwrap();
        assert!(engine.apply_scenario_command(0, &command).is_err());
        assert_eq!(serde_json::to_value(&engine.state).unwrap(), before);
    }
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
            },
        )
        .unwrap();
}

#[test]
fn issue_239_pending_cast_rejects_nonmana_activation_without_mutation() {
    use tricerules_proto::ruled::v1::CancelSpellCast;

    let mut engine = setup();
    let elemental = inject_creature_on_battlefield(&mut engine, 0, "air_elemental");
    grant_nonmana_ability(&mut engine, elemental);
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let transaction_id = begin_cast_transaction(&mut engine, 0, cast_spell(slot, vec![]));
    let before = serde_json::to_value(&engine.state).unwrap();
    let error = engine
        .apply_scenario_command(0, &activate_ability(elemental, 1, vec![]))
        .expect_err("a nonmana ability cannot be activated while paying for a spell");
    assert!(error.to_string().contains("only mana abilities"));
    assert_eq!(serde_json::to_value(&engine.state).unwrap(), before);
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
            },
        )
        .unwrap();
}

#[test]
fn issue_239_incomplete_and_excess_payment_leave_transaction_open_and_unchanged() {
    use tricerules_proto::ruled::v1::{
        CancelSpellCast, CommitSpellCast, PaymentMana, PreviewPayment,
    };

    let mut engine = setup();
    engine.state.players[0].mana_pool.ordinary_mut().blue = 20;
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let transaction_id = begin_cast_transaction(&mut engine, 0, cast_spell(slot, vec![]));
    let base = engine.preview_payment_scenario(
        0,
        &PreviewPayment {
            transaction_id,
            revision: 1,
            commit_spell_cast: Some(CommitSpellCast {
                transaction_id,
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    assert!(base.valid && !base.complete, "{base:?}");

    for blue in [1, 20] {
        let mut selection = base.selection.clone().unwrap();
        selection.mana = Some(PaymentMana {
            u: blue,
            ..Default::default()
        });
        let before = serde_json::to_value(&engine.state).unwrap();
        let error = engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::CommitSpellCast(CommitSpellCast {
                        transaction_id,
                        payment: Some(selection),
                        ..Default::default()
                    })),
                },
            )
            .expect_err("an inexact payment cannot commit the spell");
        assert!(error.to_string().contains("incomplete or excessive"));
        assert_eq!(serde_json::to_value(&engine.state).unwrap(), before);
        assert_eq!(
            engine
                .state
                .pending_spell_cast
                .as_ref()
                .unwrap()
                .transaction_id,
            transaction_id
        );
    }

    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
            },
        )
        .unwrap();
}

#[test]
fn issue_239_serialized_begin_mana_cancel_retry_commit_replays_identically() {
    use prost::Message;
    use tricerules_proto::ruled::v1::{
        CancelSpellCast, CommitSpellCast, PaymentMana, PreviewPayment,
    };

    fn fresh() -> (GameEngine, u32) {
        let mut engine = setup();
        let elemental = inject_creature_on_battlefield(&mut engine, 0, "air_elemental");
        grant_sacrifice_for_blue(&mut engine, elemental);
        engine.state.players[0].mana_pool.ordinary_mut().blue = 20;
        (engine, elemental)
    }

    let (mut original, elemental) = fresh();
    let slot = hand_index_for_card(&original, 0, "sunderflock");
    let mut commands = Vec::new();
    let mut batches = Vec::new();
    let mut apply = |engine: &mut GameEngine, command: RuledCommand| {
        let encoded = command.encode_to_vec();
        let wire = RuledCommand::decode(encoded.as_slice()).unwrap();
        let batch = engine.apply_scenario_command(0, &wire).unwrap();
        commands.push(wire);
        batches.push(batch);
    };

    apply(&mut original, begin_cast_command(cast_spell(slot, vec![])));
    let first_transaction = original
        .state
        .pending_spell_cast
        .as_ref()
        .unwrap()
        .transaction_id;
    apply(&mut original, activate_ability(elemental, 1, vec![]));
    apply(
        &mut original,
        RuledCommand {
            cmd: Some(Cmd::CancelSpellCast(CancelSpellCast {
                transaction_id: first_transaction,
            })),
        },
    );
    apply(&mut original, begin_cast_command(cast_spell(slot, vec![])));
    let second_transaction = original
        .state
        .pending_spell_cast
        .as_ref()
        .unwrap()
        .transaction_id;
    let preview = original.preview_payment_scenario(
        0,
        &PreviewPayment {
            transaction_id: second_transaction,
            revision: 1,
            commit_spell_cast: Some(CommitSpellCast {
                transaction_id: second_transaction,
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    let mut payment = preview.selection.unwrap();
    payment.mana = Some(PaymentMana {
        u: 9,
        ..Default::default()
    });
    apply(
        &mut original,
        RuledCommand {
            cmd: Some(Cmd::CommitSpellCast(CommitSpellCast {
                transaction_id: second_transaction,
                payment: Some(payment),
                ..Default::default()
            })),
        },
    );

    let (mut replay, replay_elemental) = fresh();
    assert_eq!(replay_elemental, elemental);
    let replayed = commands
        .iter()
        .map(|command| replay.apply_scenario_command(0, command).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(replayed, batches);
    assert_eq!(replay.state.command_index, original.state.command_index);
    assert_eq!(replay.state.players[0].hand, original.state.players[0].hand);
    assert_eq!(
        replay.state.players[0].mana_pool.unrestricted().blue,
        original.state.players[0].mana_pool.unrestricted().blue
    );
    assert_eq!(replay.state.stack.len(), 1);
    assert_eq!(replay.state.stack[0].id, original.state.stack[0].id);
    assert_eq!(
        replay.state.zone_change_generation,
        original.state.zone_change_generation
    );
}

#[test]
fn issue_239_mana_ability_triggers_wait_until_cancel_then_stack_in_apnap_order() {
    use tricerules_proto::ruled::v1::CancelSpellCast;

    let mut engine = setup();
    let elemental = inject_creature_on_battlefield(&mut engine, 0, "air_elemental");
    grant_sacrifice_for_blue(&mut engine, elemental);
    let active_watcher = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let nonactive_watcher = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    grant_any_creature_dies_life_trigger(&mut engine, active_watcher);
    grant_any_creature_dies_life_trigger(&mut engine, nonactive_watcher);
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let transaction_id = begin_cast_transaction(&mut engine, 0, cast_spell(slot, vec![]));

    engine
        .apply_scenario_command(0, &activate_ability(elemental, 1, vec![]))
        .expect("sacrifice mana ability during payment");
    assert!(engine.state.stack.is_empty());
    assert!(engine.state.pending_triggers.is_empty());
    assert!(engine.state.pending_trigger_order.is_none());

    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
            },
        )
        .expect("cancel reaches the deferred trigger boundary");
    assert_eq!(engine.state.stack.len(), 2);
    assert_eq!(
        (
            engine.state.stack[0].controller,
            engine.state.stack[1].controller
        ),
        (0, 1),
        "the active player's waiting trigger is stacked before the nonactive player's"
    );
}

#[test]
fn issue_239_state_based_actions_wait_until_cast_cancellation() {
    use tricerules_proto::ruled::v1::CancelSpellCast;

    let mut engine = setup();
    let elemental = inject_creature_on_battlefield(&mut engine, 0, "air_elemental");
    grant_sacrifice_for_blue(&mut engine, elemental);
    let lethal = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.state.objects.get_mut(&lethal).unwrap().damage = 2;
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let transaction_id = begin_cast_transaction(&mut engine, 0, cast_spell(slot, vec![]));
    assert_eq!(engine.state.objects[&lethal].zone, Zone::Battlefield);

    engine
        .apply_scenario_command(0, &activate_ability(elemental, 1, vec![]))
        .expect("mana ability cannot open an SBA window mid-cast");
    assert_eq!(engine.state.objects[&lethal].zone, Zone::Battlefield);

    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
            },
        )
        .expect("cancel reaches the SBA boundary");
    assert_eq!(engine.state.objects[&lethal].zone, Zone::Graveyard);
}

#[test]
fn issue_229_sunderflock_cast_returns_non_elementals_to_owners() {
    let mut engine = setup();
    let ours = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let borrowed = inject_creature_on_battlefield(&mut engine, 0, "hill_giant");
    engine.state.objects.get_mut(&borrowed).unwrap().owner = 1;
    let elemental = inject_creature_on_battlefield(&mut engine, 1, "air_elemental");
    let land = inject_permanent_on_battlefield(&mut engine, 0, "island");
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    let source = engine.state.players[0].hand[slot];
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(engine.state.stack.len(), 1, "cast-conditioned ETB");
    assert!(engine.state.stack[0].targets.is_empty());
    assert_eq!(engine.state.objects[&ours].zone, Zone::Battlefield);
    pass_both_players(&mut engine);
    for (oid, owner) in [(ours, 0), (theirs, 1), (borrowed, 1)] {
        assert_eq!(engine.state.objects[&oid].zone, Zone::Hand);
        assert!(engine.state.players[owner].hand.contains(&oid));
    }
    for oid in [source, elemental, land] {
        assert_eq!(engine.state.objects[&oid].zone, Zone::Battlefield);
    }
}

#[test]
fn issue_229_sunderflock_reduction_cannot_pay_colored_mana() {
    let mut engine = setup();
    inject_creature_on_battlefield(&mut engine, 0, "air_elemental");
    let slot = hand_index_for_card(&engine, 0, "sunderflock");
    engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 10;
    let hand = engine.state.players[0].hand.clone();
    assert!(engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    assert_eq!(engine.state.players[0].hand, hand);
    assert!(engine.state.stack.is_empty());
    engine.state.players[0].mana_pool.ordinary_mut().blue = 2;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 2;
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("five mana reduction");
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().blue, 0);
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        0
    );
}

#[test]
fn issue_229_sunderflock_trigger_survives_source_removal() {
    let mut engine = setup();
    let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let source = cast_sunderflock(&mut engine);
    resolve_top(&mut engine);
    let source_generation = engine.state.zone_change_generation[&source];
    inject_card_into_hand(&mut engine, 0, "unsummon");
    engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
    let slot = hand_index_for_card(&engine, 0, "unsummon");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(source)))
        .unwrap();
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&source].zone, Zone::Hand);
    assert!(engine.state.zone_change_generation[&source] > source_generation);
    assert_eq!(engine.state.stack.len(), 1);
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Hand);
}

#[test]
fn issue_229_sunderflock_uses_actual_caster_not_spell_controller() {
    for restore_control in [false, true] {
        let mut engine = setup();
        let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        let source = cast_sunderflock(&mut engine);
        assert_eq!(engine.state.stack[0].cast_by, Some(0));
        engine.state.stack[0].controller = 1;
        if restore_control {
            engine.state.stack[0].controller = 0;
        }
        resolve_top(&mut engine);
        assert_eq!(
            engine.state.objects[&source].controller,
            if restore_control { 0 } else { 1 }
        );
        assert_eq!(engine.state.stack.len(), usize::from(restore_control));
        if restore_control {
            resolve_top(&mut engine);
        }
        assert_eq!(
            engine.state.objects[&bear].zone,
            if restore_control {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn issue_229_uncast_permanent_spell_copy_does_not_inherit_cast_entry() {
    let mut engine = setup();
    let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let source = cast_sunderflock(&mut engine);
    let mut copy = engine.state.stack[0].clone();
    copy.id = engine.state.next_object_id;
    engine.state.next_object_id += 1;
    copy.is_copy = true;
    let copied = copy.id;
    engine.state.stack.push(copy);
    resolve_top(&mut engine);
    assert!(engine.state.objects[&copied].is_token());
    assert_eq!(engine.state.stack.len(), 1, "only original spell remains");
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);
    assert_eq!(engine.state.stack[0].id, source);
    resolve_top(&mut engine);
    assert_eq!(engine.state.stack.len(), 1, "original cast does trigger");
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Hand);
}

#[test]
fn issue_229_reanimated_sunderflock_does_not_trigger() {
    let mut engine = setup();
    let source = inject_graveyard_card(&mut engine, 0, "sunderflock");
    let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "zombify");
    engine.state.players[0].mana_pool.ordinary_mut().black = 1;
    let slot = hand_index_for_card(&engine, 0, "zombify");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(source)))
        .unwrap();
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&source].zone, Zone::Battlefield);
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);
}

#[test]
fn issue_229_cast_clone_retains_caster_through_copy_entry_choice() {
    let mut engine = setup();
    let model = inject_creature_on_battlefield(&mut engine, 0, "sunderflock");
    let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let clone = inject_card_into_hand(&mut engine, 0, "clone");
    let slot = hand_index_for_card(&engine, 0, "clone");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&clone].zone, Zone::Stack);
    assert_eq!(
        engine
            .state
            .pending_resolution
            .as_ref()
            .unwrap()
            .presentation
            .choice_kind,
        ChoiceKind::CopySource
    );
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![model]))
        .unwrap();
    assert_eq!(engine.state.objects[&clone].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.stack.len(),
        1,
        "cast Clone becomes Sunderflock and triggers"
    );
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Hand);
}

#[test]
fn issue_229_mass_return_preserves_simultaneous_leave_observers() {
    let mut engine = setup();
    let scribe = inject_creature_on_battlefield(&mut engine, 0, "three_tree_scribe");
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let source = cast_sunderflock(&mut engine);
    resolve_top(&mut engine);
    resolve_top(&mut engine);
    for oid in [scribe, bear] {
        assert_eq!(engine.state.objects[&oid].zone, Zone::Hand);
    }
    for _ in 0..2 {
        answer_trigger_order_in_engine_order(&mut engine);
        assert!(
            !engine.state.pending_triggers.is_empty(),
            "observer sees both departures"
        );
        engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                        targets: target_object(source),
                        ..Default::default()
                    })),
                },
            )
            .unwrap();
    }
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&source].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn issue_229_mass_return_is_player_generic_and_publishes_owner_movements() {
    let mut engine = setup();
    // Exercise the engine's generic player sets below the current session-admission boundary.
    engine
        .state
        .players
        .push(tricerules_core::state::PlayerState::new(299, 20));
    let third = inject_creature_on_battlefield(&mut engine, 2, "grizzly_bears");
    let stolen = inject_creature_on_battlefield(&mut engine, 0, "hill_giant");
    engine.state.objects.get_mut(&stolen).unwrap().owner = 299;
    let token = inject_creature_on_battlefield(&mut engine, 2, "soldier_w_1_1");
    assert!(engine.state.objects[&token].is_token());
    cast_sunderflock(&mut engine);
    resolve_top(&mut engine);
    let batch = resolve_top(&mut engine);
    for oid in [third, stolen] {
        assert!(engine.state.players[2].hand.contains(&oid));
        assert!(batch.events.iter().any(|event| matches!(&event.ev,
            Some(Ev::PermanentMoved(moved)) if moved.object_id == oid && moved.controller_player_id == 299
        )));
    }
    assert!(!engine
        .state
        .players
        .iter()
        .any(|player| player.hand.contains(&token)));
    assert!(engine
        .state
        .objects
        .get(&token)
        .is_none_or(|object| object.zone != Zone::Hand));
}

#[test]
fn issue_229_blink_resets_entry_fact_without_changing_the_old_trigger() {
    use tricerules_proto::ruled::v1::{dev_command, DevCommand, DevMoveCard, DevZone};
    let mut engine = setup();
    let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let source = cast_sunderflock(&mut engine);
    resolve_top(&mut engine);
    let old_generation = engine.state.zone_change_generation[&source];
    engine.enable_dev_commands();
    for zone in [DevZone::Exile, DevZone::Battlefield] {
        engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::DevCommand(DevCommand {
                        target_player_id: 0,
                        dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                            zone: zone as i32,
                            card_name: "Sunderflock".into(),
                            ready: false,
                        })),
                    })),
                },
            )
            .unwrap();
    }
    assert_eq!(engine.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.zone_change_generation[&source],
        old_generation + 2
    );
    assert_eq!(
        engine.state.stack.len(),
        1,
        "noncast reentry adds no trigger"
    );
    assert_eq!(engine.state.stack[0].source_zone_change, old_generation);
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Hand);
}

fn copy_characteristics(engine: &mut GameEngine, oid: u32, card: &str) {
    let definition = tricerules_cards::registry::global().get(card).unwrap();
    engine.state.objects.get_mut(&oid).unwrap().copiable_values =
        Some(tricerules_core::state::CopiableValues {
            prototyped: false,
            source_card_id: card.into(),
            source_face_index: 0,
            face: definition.primary_face().clone(),
            room_faces: None,
            display_name: definition.name.clone(),
        });
}

#[test]
fn issue_229_mass_return_uses_resolution_types_and_ignores_target_protection() {
    use tricerules_cards::{ContinuousEffectKind, EffectDuration, Keyword};
    use tricerules_core::state::{AffectedScope, ContinuousEffect};
    let mut engine = setup();
    let becomes_elemental = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let loses_elemental = inject_creature_on_battlefield(&mut engine, 1, "air_elemental");
    let protected = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast_sunderflock(&mut engine);
    resolve_top(&mut engine);
    copy_characteristics(&mut engine, becomes_elemental, "air_elemental");
    copy_characteristics(&mut engine, loses_elemental, "grizzly_bears");
    for keyword in [Keyword::Hexproof, Keyword::Shroud] {
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(protected),
            kind: ContinuousEffectKind::Layer6AddKeyword(keyword),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
    }
    resolve_top(&mut engine);
    assert_eq!(
        engine.state.objects[&becomes_elemental].zone,
        Zone::Battlefield
    );
    assert_eq!(engine.state.objects[&loses_elemental].zone, Zone::Hand);
    assert_eq!(engine.state.objects[&protected].zone, Zone::Hand);
}

#[test]
fn issue_229_created_token_copy_does_not_copy_cast_history() {
    let mut engine = setup();
    let source = cast_sunderflock(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    let bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "cackling_counterpart");
    engine.state.players[0].mana_pool.ordinary_mut().blue = 3;
    let slot = hand_index_for_card(&engine, 0, "cackling_counterpart");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(source)))
        .unwrap();
    resolve_top(&mut engine);
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.players[0].battlefield.len(), 2);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Battlefield);
}

#[test]
fn issue_229_sunderflock_commands_replay_identically_and_reject_invalid_sources() {
    fn run() -> Vec<RuledEventBatch> {
        let mut engine = setup();
        inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        let slot = hand_index_for_card(&engine, 0, "sunderflock");
        let mut command = cast_spell(slot, vec![]);
        if let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() {
            cast.source.as_mut().unwrap().location =
                Some(tricerules_proto::ruled::v1::cast_source::Location::HandIndex(u32::MAX));
        }
        let before = serde_json::to_value(&engine.state).unwrap();
        assert!(engine.apply_scenario_command(0, &command).is_err());
        assert_eq!(serde_json::to_value(&engine.state).unwrap(), before);
        let cast = engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap();
        vec![cast, resolve_top(&mut engine), resolve_top(&mut engine)]
    }
    assert_eq!(run(), run());
}

#[test]
fn issue_229_exile_cast_uses_permission_caster_and_rejects_stale_generations() {
    use tricerules_core::state::{
        ActiveExilePlayPermission, ExilePermissionCastCost, ExilePlayPermissionOrigin,
        ExilePlayPermissionScope,
    };
    use tricerules_proto::ruled::v1::{cast_source, dev_command, DevCommand, DevMoveCard, DevZone};
    let mut engine = setup();
    let source = engine.state.players[0].hand[hand_index_for_card(&engine, 0, "sunderflock")];
    engine.enable_dev_commands();
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DevCommand(DevCommand {
                    target_player_id: 0,
                    dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                        zone: DevZone::Exile as i32,
                        card_name: "Sunderflock".into(),
                        ready: false,
                    })),
                })),
            },
        )
        .unwrap();
    let generation = engine.state.zone_change_generation[&source];
    engine
        .state
        .active_exile_play_permissions
        .push(ActiveExilePlayPermission {
            group_id: 1,
            player_id: 1,
            source_label: "cast permission fixture".into(),
            object_id: source,
            zone_change_generation: generation,
            scope: ExilePlayPermissionScope::CastCard,
            max_face_mana_value: None,
            cast_cost: ExilePermissionCastCost::AlternativeManaCost(
                tricerules_cards::mana::ManaCost::parse("{U}").unwrap(),
            ),
            origin: ExilePlayPermissionOrigin::Effect,
            available_after_turn_instance: None,
            expires_at_cleanup_turn_instance: None,
        });
    engine.state.active_player_idx = 1;
    engine.state.priority_idx = 1;
    engine.state.players[1].mana_pool.ordinary_mut().blue = 1;
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let mut cast = CastSpell {
        source: Some(CastSource {
            location: Some(cast_source::Location::ExileObjectId(source)),
            expected_zone_change_generation: Some(generation + 1),
        }),
        cast_method: CastMethod::Permission as i32,
        casting_permission_id: Some(1),
        ..Default::default()
    };
    let before = serde_json::to_value(&engine.state).unwrap();
    assert!(engine
        .apply_scenario_command(
            1,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(cast.clone()))
            }
        )
        .is_err());
    assert_eq!(serde_json::to_value(&engine.state).unwrap(), before);
    cast.source
        .as_mut()
        .unwrap()
        .expected_zone_change_generation = Some(generation);
    engine
        .apply_scenario_command(
            1,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(cast)),
            },
        )
        .unwrap();
    let fact = engine
        .state
        .turn_history
        .current
        .spell_casts
        .last()
        .unwrap();
    assert_eq!(fact.mana_value, 9);
    assert_eq!(fact.mana_spent, 1);
    assert_eq!(fact.caster, 1);
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&source].owner, 0);
    assert_eq!(engine.state.objects[&source].controller, 1);
    assert_eq!(engine.state.stack.len(), 1);
    resolve_top(&mut engine);
    assert_eq!(engine.state.objects[&bear].zone, Zone::Hand);
}
