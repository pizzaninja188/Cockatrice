use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_proto::ruled::v1::{DevCommand, DevMoveCard, DevZone};

// Issue #129: both existing special actions share restricted-mana planning. Use a real mana
// ability so these scenarios cover the card definition, contribution identity, and publication.
fn special_action_payment_fixture(
    kind: PermanentActionKind,
) -> (GameEngine, u32, ExecutePermanentAction) {
    special_action_payment_fixture_for_players(kind, &[0, 1])
}

fn special_action_payment_fixture_for_players(
    kind: PermanentActionKind,
    players: &[i32],
) -> (GameEngine, u32, ExecutePermanentAction) {
    // Session creation is currently two-seat-only; extend the state like existing multiplayer
    // scenarios, without widening session creation as part of this payment change.
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        129_001,
        &players[..2],
        20,
        None,
        true,
    )
    .expect("new");
    while engine.state.turn_step != tricerules_core::TurnStep::Main1 {
        engine
            .apply_scenario_command(engine.state.priority_player_id(), &pass())
            .expect("advance to main");
    }
    for &player in &players[2..] {
        engine
            .state
            .players
            .push(tricerules_core::state::PlayerState::new(player, 20));
        engine.state.next_object_id = engine.state.next_object_id.max(player as u32 + 1);
    }
    let peeper = inject_permanent_on_battlefield(&mut engine, 0, "creeping_peeper");
    let object_id = match kind {
        PermanentActionKind::TurnFaceUp => {
            let oid = inject_permanent_on_battlefield(&mut engine, 0, "coral_merfolk");
            manifest_face_down(&mut engine, oid);
            oid
        }
        PermanentActionKind::UnlockRoomDoor => {
            let oid = inject_permanent_on_battlefield(&mut engine, 0, "glassworks_shattered_yard");
            engine
                .state
                .room_states
                .insert(oid, tricerules_core::state::RoomState::default());
            engine.state.players[0].mana_pool.ordinary_mut().red = 1;
            oid
        }
        _ => unreachable!(),
    };
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    engine
        .apply_scenario_command(players[0], &activate_ability(peeper, 0, vec![]))
        .expect("produce restricted blue");
    let group =
        engine.state.players[0].mana_pool.restricted_contributions()[0].restriction_group_id;
    let action = ExecutePermanentAction {
        kind: kind as i32,
        object_id,
        expected_zone_change_generation: 0,
        face_index: (kind == PermanentActionKind::UnlockRoomDoor).then_some(0),
        face_up_procedure: if kind == PermanentActionKind::TurnFaceUp {
            FaceUpProcedure::ManaCost as i32
        } else {
            FaceUpProcedure::Unspecified as i32
        },
        restricted_mana: vec![ManaSpendSelection {
            restriction_group_id: group,
            u: 1,
            ..Default::default()
        }],
        ..Default::default()
    };
    (engine, peeper, action)
}

fn execute_special_action(action: ExecutePermanentAction) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ExecutePermanentAction(action)),
    }
}

fn special_action_payment_snapshot(engine: &GameEngine) -> String {
    // Undo history is intentionally invalidated by existing command dispatch, even on rejection.
    // Compare resources, identities and command-log position rather than that UI convenience.
    let objects = engine
        .state
        .objects
        .iter()
        .map(|(id, object)| {
            (
                *id,
                (
                    object.zone,
                    object.tapped,
                    object.face_down,
                    object.controller,
                ),
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    format!(
        "{:?}",
        (
            &engine.state.players,
            objects,
            &engine.state.room_states,
            engine.state.command_index,
            engine.state.priority_idx,
            engine.state.stack.len()
        )
    )
}

#[test]
fn special_action_restricted_mana_is_published_and_spent_for_both_purposes() {
    for kind in [
        PermanentActionKind::TurnFaceUp,
        PermanentActionKind::UnlockRoomDoor,
    ] {
        let (mut engine, _, action) = special_action_payment_fixture(kind);
        let legal = engine.initial_response_batch();
        let published = legal.legal_by_player[&0]
            .permanent_actions
            .iter()
            .find(|candidate| {
                candidate.object_id == action.object_id && candidate.face_index == action.face_index
            })
            .expect("published action");
        assert_eq!(
            published.eligible_restricted_mana_group_ids,
            vec![action.restricted_mana[0].restriction_group_id]
        );
        assert!(legal.legal_by_player[&1].permanent_actions.is_empty());
        let oid = action.object_id;
        let batch =
            execute_permanent_action_with_payment(&mut engine, 0, execute_special_action(action))
                .expect("special action payment");
        assert!(engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .is_empty());
        assert_eq!(engine.state.players[0].mana_pool, Default::default());
        assert_eq!(engine.state.priority_player_id(), 0);
        assert_eq!(
            engine.state.objects[&oid].zone,
            tricerules_core::Zone::Battlefield
        );
        assert_eq!(
            engine
                .state
                .zone_change_generation
                .get(&oid)
                .copied()
                .unwrap_or(0),
            0
        );
        match kind {
            PermanentActionKind::TurnFaceUp => {
                assert!(!engine.state.objects[&oid].face_down);
                assert!(engine.state.stack.is_empty());
                assert!(batch.events.iter().any(|event| matches!(&event.ev,
                    Some(Ev::FaceChanged(face)) if face.object_id == oid && !face.face_down)));
            }
            PermanentActionKind::UnlockRoomDoor => {
                assert_eq!(engine.state.room_states[&oid].unlocked, [true, false])
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn special_action_restricted_mana_invalid_selections_are_atomic() {
    for kind in [
        PermanentActionKind::TurnFaceUp,
        PermanentActionKind::UnlockRoomDoor,
    ] {
        for invalid in 0..7 {
            let (mut engine, _, mut action) = special_action_payment_fixture(kind);
            match invalid {
                0 => action.restricted_mana[0].restriction_group_id = 999,
                1 => action.restricted_mana.push(action.restricted_mana[0]),
                2 => action.restricted_mana[0].u = 0,
                3 => action.restricted_mana[0].u = 2,
                4 => {
                    let pool = &mut engine.state.players[0].mana_pool;
                    for contribution in pool.restricted_contributions() {
                        pool.remove_exact(
                            contribution.provenance(),
                            tricerules_core::state::ManaCounts::from_amount(contribution.amount),
                        );
                    }
                }
                5 => action.expected_zone_change_generation += 1,
                6 => engine.state.players[0].mana_pool.ordinary_mut().colorless = 0,
                _ => unreachable!(),
            }
            let before = special_action_payment_snapshot(&engine);
            assert!(
                matches!(
                    engine.apply_scenario_command(0, &execute_special_action(action)),
                    Err(tricerules_core::EngineError::Illegal(_))
                ),
                "case {invalid}"
            );
            assert_eq!(
                special_action_payment_snapshot(&engine),
                before,
                "case {invalid}"
            );
        }
    }
}

#[test]
fn special_action_restricted_mana_does_not_depend_on_the_mana_source_remaining() {
    let (mut engine, peeper, action) =
        special_action_payment_fixture(PermanentActionKind::TurnFaceUp);
    engine.enable_dev_commands();
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DevCommand(DevCommand {
                    target_player_id: 0,
                    dev: Some(tricerules_proto::ruled::v1::dev_command::Dev::MoveCard(
                        DevMoveCard {
                            card_name: "Creeping Peeper".into(),
                            zone: DevZone::Graveyard as i32,
                            ready: false,
                        },
                    )),
                })),
            },
        )
        .expect("remove mana source");
    assert_eq!(
        engine.state.objects[&peeper].zone,
        tricerules_core::Zone::Graveyard
    );
    execute_permanent_action_with_payment(&mut engine, 0, execute_special_action(action))
        .expect("mana retains its permission");
}

#[test]
fn special_action_restricted_mana_does_not_expand_spell_or_ability_permissions() {
    let (mut engine, peeper, _) = special_action_payment_fixture(PermanentActionKind::TurnFaceUp);
    let group =
        engine.state.players[0].mana_pool.restricted_contributions()[0].restriction_group_id;
    let creature = inject_card_into_hand(&mut engine, 0, "coral_merfolk");
    let mut command = cast_spell(
        engine.state.players[0]
            .hand
            .iter()
            .position(|oid| *oid == creature)
            .unwrap(),
        vec![],
    );
    if let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() {
        cast.restricted_mana.push(ManaSpendSelection {
            restriction_group_id: group,
            u: 1,
            ..Default::default()
        });
    }
    let before = special_action_payment_snapshot(&engine);
    assert!(engine.apply_scenario_command(0, &command).is_err());
    assert_eq!(special_action_payment_snapshot(&engine), before);
    let tome = inject_permanent_on_battlefield(&mut engine, 0, "jayemdae_tome");
    let legal = engine.initial_response_batch();
    assert!(
        legal.legal_by_player[&0].mana_payment_by_ability[&((tome as u64) << 32)]
            .eligible_restricted_mana_group_ids
            .is_empty()
    );
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 3;
    let mut activation = activate_ability(tome, 0, vec![]);
    if let Some(Cmd::ActivateAbility(ability)) = activation.cmd.as_mut() {
        ability.restricted_mana.push(ManaSpendSelection {
            restriction_group_id: group,
            u: 1,
            ..Default::default()
        });
    }
    let before = special_action_payment_snapshot(&engine);
    assert!(engine.apply_scenario_command(0, &activation).is_err());
    assert_eq!(special_action_payment_snapshot(&engine), before);
    let flight = inject_card_into_hand(&mut engine, 0, "flight");
    let mut command = cast_spell(
        engine.state.players[0]
            .hand
            .iter()
            .position(|oid| *oid == flight)
            .unwrap(),
        target_object(peeper),
    );
    if let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() {
        cast.restricted_mana.push(ManaSpendSelection {
            restriction_group_id: group,
            u: 1,
            ..Default::default()
        });
    }
    engine
        .apply_scenario_command(0, &command)
        .expect("Peeper mana casts enchantments");
}

#[test]
fn special_action_restricted_mana_permissions_are_specific_and_refresh_after_changes() {
    use tricerules_cards::SpecialActionManaPurpose;
    for kind in [
        PermanentActionKind::TurnFaceUp,
        PermanentActionKind::UnlockRoomDoor,
    ] {
        for allowed in [
            vec![],
            vec![if kind == PermanentActionKind::TurnFaceUp {
                SpecialActionManaPurpose::UnlockRoomDoor
            } else {
                SpecialActionManaPurpose::TurnFaceUp
            }],
        ] {
            let (mut engine, _, action) = special_action_payment_fixture(kind);
            let group = action.restricted_mana[0].restriction_group_id;
            // Spell-only mana, or mana for the other special action, cannot pay this action.
            engine
                .state
                .mana_restriction_groups
                .get_mut(group)
                .unwrap()
                .restriction
                .special_actions = allowed;
            let legal = engine.initial_response_batch();
            assert!(legal.legal_by_player[&0]
                .permanent_actions
                .iter()
                .filter(|candidate| candidate.object_id == action.object_id)
                .all(|candidate| candidate.eligible_restricted_mana_group_ids.is_empty()));
            let before = special_action_payment_snapshot(&engine);
            assert!(engine
                .apply_scenario_command(0, &execute_special_action(action))
                .is_err());
            assert_eq!(special_action_payment_snapshot(&engine), before);
        }
    }
}

#[test]
fn special_action_restricted_mana_obeys_controller_timing_and_action_state() {
    for kind in [
        PermanentActionKind::TurnFaceUp,
        PermanentActionKind::UnlockRoomDoor,
    ] {
        for invalid in 0..4 {
            let (mut engine, _, action) = special_action_payment_fixture(kind);
            match invalid {
                0 => engine.state.priority_idx = 1,
                1 => {
                    engine
                        .state
                        .objects
                        .get_mut(&action.object_id)
                        .unwrap()
                        .controller = 1
                }
                2 if kind == PermanentActionKind::TurnFaceUp => {
                    engine
                        .state
                        .objects
                        .get_mut(&action.object_id)
                        .unwrap()
                        .face_down = false
                }
                2 => {
                    engine
                        .state
                        .room_states
                        .get_mut(&action.object_id)
                        .unwrap()
                        .unlocked[0] = true
                }
                3 if kind == PermanentActionKind::TurnFaceUp => {
                    engine
                        .state
                        .objects
                        .get_mut(&action.object_id)
                        .unwrap()
                        .card_id = "lightning_bolt".into();
                }
                3 => engine.state.turn_step = tricerules_core::TurnStep::Upkeep,
                _ => unreachable!(),
            }
            let before = special_action_payment_snapshot(&engine);
            assert!(engine
                .apply_scenario_command(0, &execute_special_action(action))
                .is_err());
            assert_eq!(special_action_payment_snapshot(&engine), before);
        }
    }
}

#[test]
fn special_action_restricted_mana_supports_multiplayer_and_owner_controller_divergence() {
    for kind in [
        PermanentActionKind::TurnFaceUp,
        PermanentActionKind::UnlockRoomDoor,
    ] {
        let (mut engine, _, action) =
            special_action_payment_fixture_for_players(kind, &[7, 19, 2_000_000]);
        engine
            .state
            .objects
            .get_mut(&action.object_id)
            .unwrap()
            .owner = 2_000_000;
        let legal = engine.initial_response_batch();
        assert!(!legal.legal_by_player[&7].permanent_actions.is_empty());
        assert!(legal.legal_by_player[&19].permanent_actions.is_empty());
        assert!(legal.legal_by_player[&2_000_000]
            .permanent_actions
            .is_empty());
        let before = special_action_payment_snapshot(&engine);
        assert!(engine
            .apply_scenario_command(2_000_000, &execute_special_action(action.clone()))
            .is_err());
        assert_eq!(special_action_payment_snapshot(&engine), before);
        execute_permanent_action_with_payment(&mut engine, 7, execute_special_action(action))
            .expect("controller pays with own mana");
        assert!(engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .is_empty());
        assert_eq!(engine.state.priority_player_id(), 7);
    }
}

#[test]
fn special_action_restricted_mana_can_pay_the_entire_cost_and_replay_deterministically() {
    let run = || {
        let (mut engine, _, mut action) =
            special_action_payment_fixture(PermanentActionKind::TurnFaceUp);
        let second = inject_permanent_on_battlefield(&mut engine, 0, "creeping_peeper");
        engine
            .apply_scenario_command(0, &activate_ability(second, 0, vec![]))
            .unwrap();
        *engine.state.players[0].mana_pool.ordinary_mut() = Default::default();
        action.restricted_mana[0].u = 2;
        let legal = engine.initial_response_batch();
        assert_eq!(
            legal.legal_by_player[&0].permanent_actions[0]
                .eligible_restricted_mana_group_ids
                .len(),
            1,
            "multiple contributions of the same group publish one eligibility id"
        );
        let batch =
            execute_permanent_action_with_payment(&mut engine, 0, execute_special_action(action))
                .expect("restricted mana pays colored and generic pips");
        assert!(engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .is_empty());
        (special_action_payment_snapshot(&engine), batch)
    };
    assert_eq!(run(), run());
}

/// CR 605: a basic land's `{T}: Add {C}` mana ability is engine-owned. Activating it taps the
/// source and adds the mana immediately — no stack, no priority change (CR 605.3a–b) — and the
/// engine emits the authoritative pool.
#[test]
fn mana_ability_taps_land_and_fills_pool() {
    let decks = Some(vec![
        {
            let mut d = vec!["mountain".to_string(), "lightning_bolt".to_string()];
            d.extend(std::iter::repeat_n("mountain".to_string(), 10));
            d
        },
        vec!["forest".into(); 12],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        7,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);

    let mountain_idx = hand_index_for_card(&e, 0, "mountain");
    e.apply_scenario_command(0, &play_land(mountain_idx))
        .expect("play mountain");
    let land = *e.state.players[0].battlefield.last().expect("land on bf");
    assert!(!e.state.objects[&land].tapped, "land starts untapped");

    let priority_before = e.state.priority_player_id();
    let batch = apply_ability(&mut e, 0, land, 0, vec![]).expect("activate mountain mana ability");

    // Mana produced into the pool; source tapped.
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "produced {{R}}"
    );
    assert!(e.state.objects[&land].tapped, "source tapped as cost");
    // CR 605.3a–b: no stack, no priority change.
    assert!(
        e.state.stack.is_empty(),
        "mana ability never uses the stack"
    );
    assert_eq!(
        e.state.priority_player_id(),
        priority_before,
        "priority unchanged by a mana ability"
    );
    assert!(
        !batch
            .events
            .iter()
            .any(|ev| matches!(ev.ev, Some(Ev::StackPushed(_)))),
        "no StackPushed for a mana ability"
    );
    let pool_ev = batch
        .events
        .iter()
        .find_map(|ev| match &ev.ev {
            Some(Ev::ManaPoolUpdated(m)) if m.player_id == 0 => Some(m),
            _ => None,
        })
        .expect("ManaPoolUpdated for the active player");
    assert_eq!(pool_ev.r, 1, "pool event reflects produced red");

    // The produced mana actually pays for a spell.
    let bolt_idx = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(bolt_idx, target_player(1)))
        .expect("cast bolt off the tapped land's mana");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        0,
        "pool drained by cast"
    );
}

/// CR 605.1a: a tapped source can't pay its own {T} cost again (CR 602.5 / 302.6); a second
/// activation in the same turn is illegal and produces no extra mana.
#[test]
fn cannot_activate_mana_ability_when_already_tapped() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        8,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let land = inject_permanent_on_battlefield(&mut e, 0, "mountain");
    e.apply_scenario_command(0, &activate_ability(land, 0, vec![]))
        .expect("first tap produces mana");
    assert_eq!(e.state.players[0].mana_pool.unrestricted().red, 1);
    let err = e
        .apply_scenario_command(0, &activate_ability(land, 0, vec![]))
        .expect_err("already-tapped land cannot tap again");
    assert!(
        format!("{err:?}").contains("already tapped"),
        "unexpected error: {err:?}"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "no extra mana"
    );
}

/// CR 601.2h: an activated ability's cost is paid atomically. Activating a mana-plus-tap ability
/// (Jayemdae Tome's "{4}, {T}: Draw a card.") whose source is already tapped must be rejected
/// *without* draining the mana — `apply_command` does not roll back partial state mutations on an
/// Illegal result, so paying the {4} first and then failing the tap would burn the player's pool.
#[test]
fn tap_and_mana_ability_rejected_when_tapped_leaves_pool_intact() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        11,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let tome = inject_permanent_on_battlefield(&mut e, 0, "jayemdae_tome");
    // Source already tapped (e.g. used earlier this turn); the player has the {4} ready in pool.
    e.state.objects.get_mut(&tome).unwrap().tapped = true;
    e.state.players[0].mana_pool.ordinary_mut().colorless = 4;

    let err = e
        .apply_scenario_command(0, &activate_ability(tome, 0, vec![]))
        .expect_err("cannot activate a mana-plus-tap ability on an already-tapped source");
    assert!(
        format!("{err:?}").contains("already tapped"),
        "unexpected error: {err:?}"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        4,
        "mana pool must be untouched when the tap precondition fails"
    );
}

/// CR 602.2b / 601.2h: every component of a composite activated cost is paid as one atomic
/// transaction. Explosive Apparatus pays {3}, taps, and sacrifices itself before its ability is
/// put on the stack; a failed tap precondition must leave both the mana and permanent untouched.
#[test]
fn composite_mana_tap_sacrifice_cost_is_atomic() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        52,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let apparatus = inject_permanent_on_battlefield(&mut e, 0, "explosive_apparatus");
    e.state.objects.get_mut(&apparatus).unwrap().tapped = true;
    e.state.players[0].mana_pool.ordinary_mut().colorless = 3;

    let err = e
        .apply_scenario_command(0, &activate_ability(apparatus, 0, target_player(1)))
        .expect_err("a tapped Apparatus cannot pay its tap cost");

    assert!(format!("{err:?}").contains("already tapped"));
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 3);
    let object = e.state.objects.get(&apparatus).expect("apparatus remains");
    assert_eq!(object.zone, tricerules_core::Zone::Battlefield);
}

/// CR 605 float courtesy: a freshly activated pure-`{T}` mana ability is undoable while still
/// inconsequential. `UndoManaAbility` untaps the source and removes exactly the produced mana, and
/// the controller's `LegalActions` advertises the undoable count.
#[test]
fn undo_mana_ability_untaps_source_and_removes_float() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        31,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let land = inject_permanent_on_battlefield(&mut e, 0, "mountain");

    let batch = e
        .apply_scenario_command(0, &activate_ability(land, 0, vec![]))
        .expect("tap mountain for {R}");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "floated {{R}}"
    );
    assert!(
        e.state.objects[&land].tapped,
        "source tapped as the {{T}} cost"
    );
    assert_eq!(
        batch.legal_by_player[&0].undoable_mana_abilities, 1,
        "one undoable float advertised to the controller"
    );

    let undo = e
        .apply_scenario_command(0, &undo_mana_ability())
        .expect("undo the float");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        0,
        "floated mana removed"
    );
    assert!(
        !e.state.objects[&land].tapped,
        "source untapped by the undo"
    );
    assert_eq!(
        undo.legal_by_player[&0].undoable_mana_abilities, 0,
        "nothing left to undo after rewinding"
    );

    let err = e
        .apply_scenario_command(0, &undo_mana_ability())
        .expect_err("no float remains to undo");
    assert!(
        format!("{err:?}").contains("no mana ability to undo"),
        "unexpected error: {err:?}"
    );
}

/// The undo courtesy ends the instant the float is spent: casting a spell off the floated mana
/// clears the undo history, so a later `UndoManaAbility` is rejected (it would otherwise let a
/// player re-float spent mana / untap a land that paid for a spell on the stack).
#[test]
fn undo_mana_ability_cleared_once_float_is_spent() {
    let decks = Some(vec![
        {
            let mut d = vec!["mountain".to_string(), "lightning_bolt".to_string()];
            d.extend(std::iter::repeat_n("mountain".to_string(), 10));
            d
        },
        vec!["forest".into(); 12],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        13,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let mountain_idx = hand_index_for_card(&e, 0, "mountain");
    e.apply_scenario_command(0, &play_land(mountain_idx))
        .expect("play mountain");
    let land = *e.state.players[0].battlefield.last().expect("land on bf");
    apply_ability(&mut e, 0, land, 0, vec![]).expect("tap mountain for {R}");

    let bolt_idx = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(bolt_idx, target_player(1)))
        .expect("cast bolt off the floated red");

    let err = e
        .apply_scenario_command(0, &undo_mana_ability())
        .expect_err("float was spent on the bolt; nothing to undo");
    assert!(
        format!("{err:?}").contains("no mana ability to undo"),
        "unexpected error: {err:?}"
    );
}

/// Passing priority makes a float consequential (the opponent gets a window), so the undo history
/// is dropped: the floated mana stays in the pool but can no longer be rewound.
#[test]
fn undo_mana_ability_cleared_by_passing_priority() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        14,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let land = inject_permanent_on_battlefield(&mut e, 0, "mountain");
    e.apply_scenario_command(0, &activate_ability(land, 0, vec![]))
        .expect("tap mountain for {R}");

    e.apply_scenario_command(0, &pass()).expect("pass priority");
    // Stack cleared by the pass and it is no longer player 0's priority.
    let err = e
        .apply_scenario_command(0, &undo_mana_ability())
        .expect_err("cannot undo after passing priority");
    assert!(
        format!("{err:?}").contains("not your priority"),
        "unexpected error: {err:?}"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "floated mana persists (only the undo affordance is gone)"
    );
}

/// Issue #55 / CR 605.3b: a mana ability whose effect says "instead" evaluates its live
/// battlefield condition as it resolves immediately. Leafkin Druid counts itself, so three
/// additional creatures cross the four-creature threshold and replace {G} with {G}{G}.
#[test]
fn leafkin_druid_uses_live_creature_count_for_mana_output() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        5501,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let leafkin = inject_permanent_on_battlefield(&mut e, 0, "leafkin_druid");

    e.apply_scenario_command(0, &activate_ability(leafkin, 0, vec![]))
        .expect("activate below threshold");
    assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 1);
    e.apply_scenario_command(0, &undo_mana_ability())
        .expect("rewind first activation");

    for _ in 0..3 {
        inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    }
    e.apply_scenario_command(0, &activate_ability(leafkin, 0, vec![]))
        .expect("activate at four creatures");
    assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 2);
}

/// Issue #55 / CR 106.6 and 601.2h: restricted mana stays outside the ordinary pool, is exposed
/// as a labeled group, and may be spent only when the command names that group for a matching
/// spell. An illegal mixed payment is atomic.
#[test]
fn embercat_restricted_mana_requires_matching_explicit_payment() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        5502,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let embercat = inject_permanent_on_battlefield(&mut e, 0, "chandras_embercat");

    let produced = e
        .apply_scenario_command(0, &activate_ability(embercat, 0, vec![]))
        .expect("activate Embercat");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        0,
        "not unrestricted"
    );
    assert_eq!(
        e.state.players[0]
            .mana_pool
            .restricted_contributions()
            .len(),
        1
    );
    let group = produced
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ManaPoolUpdated(pool)) if pool.player_id == 0 => {
                pool.restricted_groups.first()
            }
            _ => None,
        })
        .expect("restricted pool group");
    assert_eq!(group.r, 1);
    assert!(group.display_label.contains("Elemental"));
    let presentation = group
        .presentation
        .as_ref()
        .expect("restricted mana presentation identity");
    assert_eq!(presentation.card_id, "chandras_embercat");
    assert_eq!(presentation.face_id, "chandra_s_embercat");
    assert_eq!(presentation.whole_oracle_lines(), [1]);
    assert_eq!(presentation.path.last().unwrap().id, "restriction_01");
    let group_id = group.restriction_group_id;

    inject_card_into_hand(&mut e, 0, "hill_giant");
    e.state.players[0].mana_pool.ordinary_mut().colorless = 3;
    let hill_slot = hand_index_for_card(&e, 0, "hill_giant");
    let mut illegal = cast_spell(hill_slot, vec![]);
    let Some(Cmd::CastSpell(command)) = illegal.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group_id,
        r: 1,
        ..Default::default()
    });
    let error = e
        .apply_scenario_command(0, &illegal)
        .expect_err("Embercat mana cannot cast Hill Giant");
    assert!(format!("{error:?}").contains("ineligible"));
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 3);
    assert_eq!(
        e.state.players[0]
            .mana_pool
            .restricted_contributions()
            .len(),
        1
    );

    inject_card_into_hand(&mut e, 0, "fire_elemental");
    e.state.players[0].mana_pool.ordinary_mut().red = 1;
    let elemental_slot = hand_index_for_card(&e, 0, "fire_elemental");
    let mut legal = cast_spell(elemental_slot, vec![]);
    let Some(Cmd::CastSpell(command)) = legal.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group_id,
        r: 1,
        ..Default::default()
    });
    e.apply_scenario_command(0, &legal)
        .expect("Embercat mana casts an Elemental spell");
    assert!(e.state.players[0]
        .mana_pool
        .restricted_contributions()
        .is_empty());
    assert_eq!(e.state.players[0].mana_pool.unrestricted().red, 0);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
}

/// Issue #55 / CR 106.6: a restriction can preserve colorless identity while constraining spell
/// types. Vodalian Arcanist's {C} pays the generic portion of a sorcery, but not a creature with
/// the same printed mana value.
#[test]
fn vodalian_arcanist_colorless_mana_only_pays_for_instant_or_sorcery_spells() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        5503,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);
    let arcanist = inject_permanent_on_battlefield(&mut e, 0, "vodalian_arcanist");
    let produced = e
        .apply_scenario_command(0, &activate_ability(arcanist, 0, vec![]))
        .expect("activate Arcanist");
    let group_id = produced
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ManaPoolUpdated(pool)) if pool.player_id == 0 => {
                pool.restricted_groups.first()
            }
            _ => None,
        })
        .expect("restricted pool group")
        .restriction_group_id;
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
    assert_eq!(
        e.state.players[0].mana_pool.restricted_contributions()[0]
            .amount
            .c,
        1
    );

    inject_card_into_hand(&mut e, 0, "coral_merfolk");
    e.state.players[0].mana_pool.ordinary_mut().blue = 1;
    let creature_slot = hand_index_for_card(&e, 0, "coral_merfolk");
    let mut illegal = cast_spell(creature_slot, vec![]);
    let Some(Cmd::CastSpell(command)) = illegal.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group_id,
        c: 1,
        ..Default::default()
    });
    e.apply_scenario_command(0, &illegal)
        .expect_err("Arcanist mana cannot cast a creature");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().blue,
        1,
        "failed cast is atomic"
    );
    assert_eq!(
        e.state.players[0].mana_pool.restricted_contributions()[0]
            .amount
            .c,
        1
    );

    inject_card_into_hand(&mut e, 0, "mind_sculpt");
    let sorcery_slot = hand_index_for_card(&e, 0, "mind_sculpt");
    let mut legal = cast_spell(sorcery_slot, target_player(1));
    let Some(Cmd::CastSpell(command)) = legal.cmd.as_mut() else {
        unreachable!()
    };
    command.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group_id,
        c: 1,
        ..Default::default()
    });
    e.apply_scenario_command(0, &legal)
        .expect("Arcanist mana pays the generic part of a sorcery");
    assert!(e.state.players[0]
        .mana_pool
        .restricted_contributions()
        .is_empty());
    assert_eq!(e.state.players[0].mana_pool.unrestricted().blue, 0);
}

/// CR 605: a multi-option mana ability (Tropical Island, "{T}: Add {G} or {U}") produces the
/// option the player chose via `mana_option_index`; an out-of-range index is rejected.
#[test]
fn dual_land_produces_chosen_color_option() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        9,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);

    // Option index 1 is {U}.
    let land = inject_permanent_on_battlefield(&mut e, 0, "tropical_island");
    let cmd = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: land,
            ability_index: 0,
            mana_option_index: 1,
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &cmd)
        .expect("produce blue option");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().blue,
        1,
        "chose {{U}}"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().green,
        0,
        "did not make {{G}}"
    );

    // An out-of-range option on a fresh source is illegal and produces nothing.
    let land2 = inject_permanent_on_battlefield(&mut e, 0, "tropical_island");
    let bad = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: land2,
            ability_index: 0,
            mana_option_index: 5,
            ..Default::default()
        })),
    };
    let err = e
        .apply_scenario_command(0, &bad)
        .expect_err("bad option index");
    assert!(
        format!("{err:?}").contains("invalid mana option"),
        "unexpected error: {err:?}"
    );
    assert!(!e.state.objects[&land2].tapped, "rejected: source untapped");
}

#[test]
fn cast_1u_creature_pays_from_mana_pool_without_tapping_extra_island() {
    let decks = Some(vec![
        vec![
            "island".into(),
            "island".into(),
            "mountain".into(),
            "coral_merfolk".into(),
            "island".into(),
            "island".into(),
            "island".into(),
        ],
        vec!["mountain".into(); 7],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        202,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);

    // Two islands + mountain on the battlefield (no land drop this turn).
    for _ in 0..2 {
        let idx = hand_index_for_card(&e, 0, "island");
        let oid = e.state.players[0].hand.remove(idx);
        e.state.players[0].battlefield.push(oid);
        e.state.objects.get_mut(&oid).expect("obj").zone = tricerules_core::Zone::Battlefield;
    }
    {
        let idx = hand_index_for_card(&e, 0, "mountain");
        let oid = e.state.players[0].hand.remove(idx);
        e.state.players[0].battlefield.push(oid);
        e.state.objects.get_mut(&oid).expect("obj").zone = tricerules_core::Zone::Battlefield;
    }
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            r: 1,
            ..Default::default()
        },
    );
    let merfolk_idx = hand_index_for_card(&e, 0, "coral_merfolk");
    e.apply_scenario_command(0, &cast_spell(merfolk_idx, vec![]))
        .expect("cast");
    let tapped_islands = e.state.players[0]
        .battlefield
        .iter()
        .filter(|oid| {
            e.state
                .objects
                .get(*oid)
                .map(|o| o.card_id == "island" && o.tapped)
                .unwrap_or(false)
        })
        .count();
    assert_eq!(
        tapped_islands, 0,
        "1U paid from pool; no extra island should auto-tap"
    );
    let mountain_oid = battlefield_object_for_card(&e, 0, "mountain");
    assert!(
        !e.state.objects.get(&mountain_oid).expect("mountain").tapped,
        "mountain should not be tapped by engine payment"
    );
}

#[test]
fn cast_grizzly_bears_resolves_to_battlefield_and_taps_two_forests() {
    let decks = Some(vec![
        vec![
            "forest".into(),
            "forest".into(),
            "grizzly_bears".into(),
            "forest".into(),
            "forest".into(),
            "forest".into(),
            "forest".into(),
        ],
        vec![
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
        ],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        22,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);

    // Simulate one untapped Forest that was played on a previous turn.
    let seeded_forest_idx = hand_index_for_card(&e, 0, "forest");
    let seeded_forest_oid = e.state.players[0].hand.remove(seeded_forest_idx);
    e.state.players[0].battlefield.push(seeded_forest_oid);
    e.state
        .objects
        .get_mut(&seeded_forest_oid)
        .expect("seeded forest")
        .zone = tricerules_core::Zone::Battlefield;

    // Play the second Forest this turn.
    let forest_to_play_idx = hand_index_for_card(&e, 0, "forest");
    e.apply_scenario_command(0, &play_land(forest_to_play_idx))
        .expect("play second forest");

    // Tap both forests to pay for grizzly bears (simulating player tapping lands for mana).
    for &oid in &e.state.players[0].battlefield.clone() {
        if e.state.objects.get(&oid).map(|o| o.card_id.as_str()) == Some("forest") {
            e.state.objects.get_mut(&oid).expect("forest").tapped = true;
        }
    }
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bears_idx = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bears_idx, vec![]))
        .expect("cast bears");
    let bears_oid = e.state.stack.first().expect("bears stack item").id;

    let untapped_before_resolve = e.state.players[0]
        .battlefield
        .iter()
        .filter(|oid| e.state.objects.get(oid).map(|o| !o.tapped).unwrap_or(false))
        .count();
    assert_eq!(untapped_before_resolve, 0, "both forests are tapped for 1G");

    e.apply_scenario_command(0, &pass()).expect("p0 pass");
    let resolved = e.apply_scenario_command(1, &pass()).expect("p1 pass");

    assert!(e.state.players[0].battlefield.contains(&bears_oid));
    assert!(resolved.events.iter().any(|ev| {
        matches!(
            ev.ev,
            Some(Ev::StackResolved(ref r))
                if r.object_id == bears_oid
                    && r.destination
                        == tricerules_proto::ruled::v1::StackResolveDestination::Battlefield as i32
        )
    }));
}

/// CR 107.4d: a hybrid card ({R/W} Boros Recruit) casts identically whether the pip is paid
/// with red or with white — both runs resolve the creature onto the battlefield.
#[test]
fn hybrid_creature_castable_with_either_color() {
    for (red, white) in [(1, 0), (0, 1)] {
        let decks = Some(vec![
            vec![
                "boros_recruit".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
            ],
            vec!["forest".into(); 7],
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            71,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("new");
        advance_to_main1_from_game_start(&mut e);

        // Add exactly one R (first run) or one W (second run) — the {R/W} pip takes whichever.
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: red,
                w: white,
                ..Default::default()
            },
        );

        let idx = hand_index_for_card(&e, 0, "boros_recruit");
        e.apply_scenario_command(0, &cast_spell(idx, vec![]))
            .expect("cast Boros Recruit");
        let oid = e.state.stack.last().expect("on stack").id;
        pass_both_players(&mut e);
        assert!(
            e.state.players[0].battlefield.contains(&oid),
            "Boros Recruit resolves to battlefield (red={red}, white={white})"
        );
    }
}

/// CR 107.4e: Flame Javelin ({2/R}{2/R}{2/R}) paid entirely with generic mana (6 colorless)
/// deals 4 damage to a player.
#[test]
fn mono_hybrid_flame_javelin_paid_with_generic() {
    let decks = Some(vec![
        vec![
            "flame_javelin".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
            "mountain".into(),
        ],
        vec!["forest".into(); 7],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        72,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);

    // Six generic (colorless) mana covers three {2/R} pips at two generic each.
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 6,
            ..Default::default()
        },
    );
    let idx = hand_index_for_card(&e, 0, "flame_javelin");
    e.apply_scenario_command(0, &cast_spell(idx, target_player(1)))
        .expect("cast Flame Javelin");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 16,
        "Flame Javelin deals 4 to the targeted player"
    );
}

/// CR 107.4f: Mutagenic Growth ({G/P}) cast by paying 2 life pumps the target +2/+2 and
/// reduces the caster's life by 2 without using any mana.
#[test]
fn phyrexian_mutagenic_growth_paid_with_life() {
    let decks = Some(vec![
        vec![
            "mutagenic_growth".into(),
            "grizzly_bears".into(),
            "forest".into(),
            "forest".into(),
            "forest".into(),
            "forest".into(),
            "forest".into(),
        ],
        vec!["forest".into(); 7],
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        73,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new");
    advance_to_main1_from_game_start(&mut e);

    let bear = put_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let life_before = e.state.players[0].life;
    let idx = hand_index_for_card(&e, 0, "mutagenic_growth");
    // No mana added: pay the {G/P} pip (pip index 0) with 2 life.
    let batch = e
        .apply_scenario_command(
            0,
            &cast_spell_flex(
                idx,
                vec![TargetRef {
                    counter_amount: 0,
                    expected_zone_change_generation: None,
                    object_id: bear,
                    damage_amount: 0,
                    group_index: 0,
                    kind: 0,
                }],
                vec![FlexPipPayment {
                    pip_index: 0,
                    pay_life: true,
                    mana_color: 0,
                }],
            ),
        )
        .expect("cast Mutagenic Growth paying life");
    assert_eq!(
        e.state.players[0].life,
        life_before - 2,
        "paying Phyrexian mana costs 2 life"
    );
    // The life payment must be surfaced as a LifeChanged event so the client updates the total.
    let life_events = life_changes_in(&batch);
    assert!(
        life_events
            .iter()
            .any(|lc| lc.player_id == 0 && lc.delta == -2 && lc.new_total == life_before - 2),
        "casting with Phyrexian life emits a LifeChanged event: {life_events:?}"
    );
    pass_both_players(&mut e);
    assert_eq!(e.effective_power(bear), Some(4), "2/2 + 2/2 = 4/4");
    assert_eq!(e.effective_toughness(bear), Some(4));
}
