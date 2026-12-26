//! Return the Favor and the other remaining Spree cards (#359): copied and retargeted abilities,
//! published events, three-player games and players leaving mid-choice. `card_rows/spree.ron`
//! covers the rest.
//!
//! CR 115.5 and 115.7a (changing targets), 702.21 (ward), 707.10 (copies), 800.4a (leaving).
use super::helpers::semantic::{accepted, main_phase};
use super::helpers::*;
use tricerules_core::{EngineDeck, TurnStep, Zone};

const FAVOR: &str = "return_the_favor";
const COPY: u32 = 0;
const CHANGE: u32 = 1;

fn three_players(seed: u64) -> GameEngine {
    let deck = || EngineDeck {
        mainboard: deck_with("forest", &[]),
        commanders: Vec::new(),
    };
    let mut engine = GameEngine::new_with_commander_decks(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        Some(vec![deck(), deck(), deck()]),
        true,
    )
    .expect("three-player game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

/// Give `player` the card and mana, pass until they have priority, and cast it with these modes.
fn cast_spree(
    engine: &mut GameEngine,
    player: i32,
    card: &str,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> (u32, RuledEventBatch) {
    let object = inject_card_into_hand(engine, player as usize, card);
    while engine.state.priority_player_id() != player {
        let actor = engine.state.priority_player_id();
        accepted(engine, actor, &pass());
    }
    give_mana(engine, player, mana_gift(3, 3, 3, 3, 3, 9));
    let slot = hand_index_for_card(engine, player as usize, card);
    let options = modes.iter().map(|(mode, _)| spree_option(*mode)).collect();
    let mut command = cast_modal_spell(slot, modes);
    if let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() {
        cast.cast_cost_group_selections = options;
    }
    let batch = accepted(engine, player, &command);
    engine.state.players[player as usize].mana_pool = Default::default();
    (object, batch)
}

fn favor(engine: &mut GameEngine, player: i32, modes: &[u32], target: u32) {
    let modes = modes.iter().map(|mode| (*mode, stack_target(target)));
    cast_spree(engine, player, FAVOR, modes.collect());
}

/// Everyone passes once; returns what was published.
fn resolve_one(engine: &mut GameEngine) -> Vec<Ev> {
    let mut events = Vec::new();
    let players = engine.state.players.iter().filter(|p| !p.has_lost).count();
    for _ in 0..players {
        let actor = engine.state.priority_player_id();
        let batch = accepted(engine, actor, &pass());
        events.extend(batch.events.into_iter().filter_map(|event| event.ev));
    }
    events
}

fn answer(engine: &mut GameEngine, objects: Vec<u32>) -> Vec<Ev> {
    let actor = pending(engine).deciding_player;
    let batch = accepted(engine, actor, &submit_resolution_choice(objects));
    batch
        .events
        .into_iter()
        .filter_map(|event| event.ev)
        .collect()
}

fn pending(engine: &GameEngine) -> &tricerules_core::state::PendingResolution {
    engine
        .state
        .pending_resolution
        .as_ref()
        .expect("a choice is pending")
}

fn choice(events: &[Ev]) -> &ResolutionChoiceRequired {
    events
        .iter()
        .rev()
        .find_map(|event| match event {
            Ev::ResolutionChoiceRequired(choice) => Some(choice),
            _ => None,
        })
        .expect("a published choice")
}

fn top(engine: &GameEngine) -> u32 {
    engine.state.stack.last().expect("nonempty stack").id
}

fn top_target(engine: &GameEngine) -> u32 {
    engine.state.stack.last().expect("nonempty stack").targets[0].object_id
}

fn zone(engine: &GameEngine, object: u32) -> Zone {
    engine.state.objects[&object].zone
}

#[test]
fn copying_a_targeted_trigger_publishes_a_triggered_copy_with_its_new_target() {
    let mut engine = main_phase(359_001);
    let giant = put_ready(&mut engine, 1, "hill_giant");
    let knight = put_ready(&mut engine, 1, "white_knight");
    cast_named(
        &mut engine,
        0,
        "flametongue_kavu",
        mana_gift(0, 0, 0, 1, 0, 3),
        vec![],
    );
    resolve_one(&mut engine);
    accepted(&mut engine, 0, &choose_trigger_permanent(giant));
    let original = top(&engine);
    favor(&mut engine, 0, &[COPY], original);
    let offered = resolve_one(&mut engine);
    assert_eq!((choice(&offered).min, choice(&offered).max), (0, 1));
    let events = answer(&mut engine, vec![knight]);
    let copy = events
        .iter()
        .find_map(|event| match event {
            Ev::StackPushed(pushed) => Some(pushed),
            _ => None,
        })
        .expect("the copy is published");
    assert!(copy.is_copy && copy.is_triggered && copy.card_id.is_empty());
    assert_eq!(copy.copy_source_object_id, original);
    assert_eq!(copy.targets[0].object_id, knight);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(zone(&engine, giant), Zone::Graveyard);
    assert_eq!(zone(&engine, knight), Zone::Graveyard);
}

#[test]
fn a_modal_trigger_keeps_its_mode_when_copied_and_when_its_target_changes() {
    let mut engine = main_phase(359_002);
    let creatures =
        ["grizzly_bears", "hill_giant", "white_knight"].map(|card| put_ready(&mut engine, 0, card));
    cast_named(
        &mut engine,
        0,
        "charming_scoundrel",
        mana_gift(0, 0, 0, 1, 0, 1),
        vec![],
    );
    resolve_one(&mut engine);
    let command = RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: vec![SelectedSpellMode {
                mode_index: 2,
                targets: permanent_target(creatures[0]),
            }],
            targets: Vec::new(),
        })),
    };
    accepted(&mut engine, 0, &command);
    let trigger = top(&engine);
    favor(&mut engine, 0, &[COPY, CHANGE], trigger);
    resolve_one(&mut engine);
    answer(&mut engine, vec![creatures[1]]);
    let events = answer(&mut engine, vec![creatures[2]]);
    let changed = events.iter().find_map(|event| match event {
        Ev::StackTargetsChanged(changed) => Some(changed),
        _ => None,
    });
    let changed = changed.expect("the new target is published");
    assert_eq!(changed.object_id, trigger);
    assert_eq!(changed.targets.len(), 1);
    assert_eq!(changed.targets[0].object_id, creatures[2]);
    resolve_entire_stack_two_player(&mut engine);
    // Each Wicked Role gives +1/+1 to the creature its own ability named.
    let powers = creatures.map(|id| engine.characteristics(id).unwrap().power);
    assert_eq!(powers, [Some(2), Some(4), Some(3)]);
}

#[test]
fn a_copied_program_trigger_asks_its_new_target() {
    let mut engine = main_phase(359_003);
    cast_named(
        &mut engine,
        0,
        "thornplate_intimidator",
        mana_gift(0, 0, 1, 0, 0, 3),
        vec![],
    );
    resolve_one(&mut engine);
    accepted(&mut engine, 0, &choose_trigger_targets(target_player(1)));
    let trigger = top(&engine);
    favor(&mut engine, 1, &[COPY], trigger);
    resolve_one(&mut engine);
    accepted(&mut engine, 1, &submit_resolution_player_choice(vec![0]));
    let decline = submit_resolution_decision(ResolutionChoiceDecision::Decline);
    for (player, lives) in [(0, [17, 20]), (1, [17, 17])] {
        resolve_one(&mut engine);
        assert_eq!(pending(&engine).deciding_player, player);
        accepted(&mut engine, player, &decline);
        assert_eq!([0, 1].map(|p| engine.state.players[p].life), lives);
    }
    assert!(engine.state.stack.is_empty());
}

#[test]
fn a_copied_copy_trigger_keeps_its_own_receipt_of_the_activation() {
    let mut engine = main_phase(359_004);
    put_ready(&mut engine, 0, "rings_of_brighthearth");
    let key = put_ready(&mut engine, 0, "voltaic_key");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 1));
    apply_ability(&mut engine, 0, key, 0, target_object(key)).expect("activate");
    assert_eq!(engine.state.stack.len(), 2);
    let rings = top(&engine);
    favor(&mut engine, 0, &[COPY], rings);
    resolve_one(&mut engine);
    assert_eq!(
        engine.state.stack.len(),
        3,
        "an untargeted copy needs no choice"
    );
    // The copy and then the original each copy the activated ability once.
    for _ in 0..2 {
        resolve_one(&mut engine);
        accepted(&mut engine, 0, &select_resolution_branch(0));
        give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 0, 2));
        submit_mana_resolution_decision(&mut engine, 0, ResolutionChoiceDecision::PayMana)
            .expect("pay for the copy");
        answer(&mut engine, vec![]);
        assert!(engine.state.stack.last().unwrap().is_copy);
        resolve_one(&mut engine);
    }
    assert_eq!(
        engine.state.stack.len(),
        1,
        "only the activated ability is left"
    );
}

#[test]
fn a_copied_memory_jar_trigger_shares_the_exiled_hands() {
    let mut engine = main_phase(359_005);
    let hands = [0, 1].map(|p: usize| engine.state.players[p].hand.clone());
    let jar = put_ready(&mut engine, 0, "memory_jar");
    apply_ability(&mut engine, 0, jar, 0, vec![]).expect("activate the Jar");
    resolve_one(&mut engine);
    while engine.state.turn_step != TurnStep::EndStep {
        pass_priority_round(&mut engine);
    }
    let trigger = top(&engine);
    favor(&mut engine, 1, &[COPY], trigger);
    resolve_one(&mut engine);
    assert_eq!(engine.state.stack.len(), 2);
    resolve_one(&mut engine);
    for (player, hand) in hands.iter().enumerate() {
        assert_eq!(engine.state.players[player].hand.len(), hand.len());
        assert!(hand.iter().all(|card| zone(&engine, *card) == Zone::Hand));
    }
    // The original then discards the returned hands and has nothing left to return.
    resolve_one(&mut engine);
    assert!(engine.state.stack.is_empty());
    assert!([0, 1]
        .iter()
        .all(|p: &usize| engine.state.players[*p].hand.is_empty()));
}

#[test]
fn a_changed_target_is_legal_for_the_affected_controller_and_triggers_ward() {
    let mut engine = main_phase(359_006);
    let bears = put_ready(&mut engine, 0, "grizzly_bears");
    let own_hexproof = put_ready(&mut engine, 0, "gladecover_scout");
    let their_hexproof = put_ready(&mut engine, 1, "gladecover_scout");
    let ward = put_ready(&mut engine, 0, "cackling_prowler");
    accepted(&mut engine, 0, &pass());
    let bolt = cast_named(
        &mut engine,
        1,
        "lightning_bolt",
        mana_gift(0, 0, 0, 1, 0, 0),
        permanent_target(bears),
    );
    favor(&mut engine, 0, &[CHANGE], bolt);
    let offered = resolve_one(&mut engine);
    let offer = choice(&offered);
    assert_eq!((offer.min, offer.max), (1, 1));
    assert_eq!(offer.deciding_player_id, 0);
    assert_eq!(offer.candidate_player_ids, [0, 1]);
    let offers = |id| offer.candidate_object_ids.contains(&id);
    assert!(offers(ward) && offers(their_hexproof));
    assert!(!offers(own_hexproof) && !offers(bears));
    reject_unchanged(&mut engine, 0, &submit_resolution_player_choice(vec![0, 1]));

    let events = answer(&mut engine, vec![ward]);
    assert!(!events
        .iter()
        .any(|event| matches!(event, Ev::StackPushed(pushed) if pushed.object_id == bolt)));
    let state = &engine.state;
    assert_eq!(state.stack.len(), 2, "ward triggers for the new target");
    assert_eq!(state.stack[0].targets[0].object_id, ward);
    resolve_one(&mut engine);
    accepted(
        &mut engine,
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
    assert!(engine.state.stack.is_empty());
    assert_eq!(zone(&engine, bolt), Zone::Graveyard);
    assert_eq!(engine.state.objects[&ward].damage, 0);
}

/// CR 608.2n: Return the Favor is still on the stack as the copy's targets are chosen.
#[test]
fn a_copied_counterspell_can_target_the_resolving_spell_that_copied_it() {
    let mut engine = main_phase(359_013);
    let counter = |engine: &mut GameEngine, target| {
        cast_named(
            engine,
            0,
            "counterspell",
            mana_gift(0, 2, 0, 0, 0, 0),
            stack_target(target),
        )
    };
    let bolt = cast_named(
        &mut engine,
        0,
        "lightning_bolt",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_player(1),
    );
    let original = counter(&mut engine, bolt);
    favor(&mut engine, 0, &[COPY], original);
    let resolving = top(&engine);
    let offered = resolve_one(&mut engine);
    assert!(choice(&offered).candidate_object_ids.contains(&resolving));
    answer(&mut engine, vec![resolving]);
    assert_eq!(top_target(&engine), resolving);
    // Return the Favor has left the stack by then, so the copy does nothing (CR 608.2b).
    resolve_one(&mut engine);
    assert_eq!(engine.state.stack.len(), 2);
    assert_eq!(top(&engine), original);
}

#[test]
fn changing_a_target_is_not_casting_a_spell_that_targets() {
    let mut engine = main_phase(359_007);
    let heroic = put_ready(&mut engine, 0, "akroan_skyguard");
    let shock = cast_named(
        &mut engine,
        0,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_player(1),
    );
    favor(&mut engine, 0, &[CHANGE], shock);
    resolve_one(&mut engine);
    answer(&mut engine, vec![heroic]);
    assert_eq!(engine.state.stack.len(), 1, "heroic didn't trigger");
    resolve_one(&mut engine);
    assert_eq!(zone(&engine, heroic), Zone::Graveyard);
}

#[test]
fn a_player_leaving_during_a_target_choice_finishes_or_refreshes_it() {
    // The chooser, the affected spell's controller, and a player offered as the new target.
    for leaver in 0..3 {
        let mut engine = three_players(359_010 + leaver as u64);
        while engine.state.priority_player_id() != 1 {
            let actor = engine.state.priority_player_id();
            accepted(&mut engine, actor, &pass());
        }
        let shock = cast_named(
            &mut engine,
            1,
            "shock",
            mana_gift(0, 0, 0, 1, 0, 0),
            target_player(0),
        );
        favor(&mut engine, 0, &[CHANGE], shock);
        resolve_one(&mut engine);
        assert_eq!(pending(&engine).deciding_player, 0);
        accepted(&mut engine, leaver, &concede());
        match leaver {
            0 => {
                assert!(engine.state.pending_resolution.is_none());
                assert_eq!(engine.state.stack.len(), 1);
                assert_eq!(engine.state.stack[0].targets[0].object_id, 0);
            }
            1 => {
                assert!(engine.state.pending_resolution.is_none());
                assert!(engine.state.stack.is_empty());
            }
            _ => {
                reject_unchanged(&mut engine, 0, &submit_resolution_player_choice(vec![2]));
                accepted(&mut engine, 0, &submit_resolution_player_choice(vec![1]));
                resolve_one(&mut engine);
                assert_eq!(engine.state.players[1].life, 18);
            }
        }
        resolve_entire_stack_three_player(&mut engine);
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn a_player_leaving_during_the_copy_choice_still_lets_the_spell_finish() {
    for leaver in 0..3 {
        let mut engine = three_players(359_020 + leaver as u64);
        while engine.state.priority_player_id() != 1 {
            let actor = engine.state.priority_player_id();
            accepted(&mut engine, actor, &pass());
        }
        let shock = cast_named(
            &mut engine,
            1,
            "shock",
            mana_gift(0, 0, 0, 1, 0, 0),
            target_player(0),
        );
        favor(&mut engine, 0, &[COPY, CHANGE], shock);
        resolve_one(&mut engine);
        accepted(&mut engine, leaver, &concede());
        if leaver == 0 {
            assert!(engine.state.pending_resolution.is_none());
        } else {
            answer(&mut engine, vec![]);
            if leaver == 2 {
                accepted(&mut engine, 0, &submit_resolution_player_choice(vec![1]));
            }
            assert!(engine.state.pending_resolution.is_none());
        }
        resolve_entire_stack_three_player(&mut engine);
        assert!(engine.state.stack.is_empty());
        let life = |p: usize| engine.state.players[p].life;
        match leaver {
            1 => assert_eq!(
                life(0),
                18,
                "the copy stays after the shock's controller left"
            ),
            2 => assert_eq!((life(0), life(1)), (18, 18)),
            _ => {}
        }
    }
}

#[test]
fn rush_of_dread_reads_each_modes_own_opponent() {
    let mut engine = three_players(359_030);
    engine.state.players[2].life = 7;
    let bears = put_ready(&mut engine, 1, "grizzly_bears");
    let hand = engine.state.players[1].hand.len();
    let library_top = put_on_library_top(&mut engine, 1, "forest");
    engine.state.players[1]
        .library
        .retain(|id| *id != library_top);
    engine.state.players[1].hand.push(library_top);
    engine.state.objects.get_mut(&library_top).unwrap().zone = Zone::Hand;
    cast_spree(
        &mut engine,
        0,
        "rush_of_dread",
        vec![
            (0, target_player(2)),
            (1, target_player(1)),
            (2, target_player(2)),
        ],
    );
    resolve_one(&mut engine);
    // Player 2 has no creature to sacrifice; player 1 discards half their hand, rounded up.
    assert_eq!(pending(&engine).deciding_player, 1);
    let discarded = (hand + 1).div_ceil(2);
    let cards = engine.state.players[1].hand[..discarded].to_vec();
    answer(&mut engine, cards);
    assert!(engine.state.stack.is_empty());
    assert_eq!(zone(&engine, bears), Zone::Battlefield);
    assert_eq!(engine.state.players[1].hand.len(), hand + 1 - discarded);
    assert_eq!(engine.state.players[1].life, 20);
    assert_eq!(engine.state.players[2].life, 3);
}

#[test]
fn great_train_heist_makes_treasure_only_for_damage_to_the_chosen_opponent() {
    let mut engine = three_players(359_040);
    let attackers = ["grizzly_bears", "hill_giant"].map(|card| put_ready(&mut engine, 0, card));
    cast_spree(
        &mut engine,
        0,
        "great_train_heist",
        vec![(0, vec![]), (2, target_player(2))],
    );
    resolve_one(&mut engine);
    while engine.state.turn_step != TurnStep::DeclareAttackers {
        pass_priority_round(&mut engine);
    }
    let assignments = attackers
        .iter()
        .zip([1, 2])
        .map(|(attacker, defender)| AttackAssignment {
            attacker_object_id: *attacker,
            attacker_zone_change_generation: generation_of(&engine, *attacker),
            defender: Some(TargetRef {
                object_id: defender as u32,
                kind: TargetRefKind::Player as i32,
                ..Default::default()
            }),
            defending_player_id: defender,
            ..Default::default()
        });
    let assignments = assignments.collect();
    let declare = RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers { assignments })),
    };
    accepted(&mut engine, 0, &declare);
    let mut combats = 1;
    while engine.state.turn_step != TurnStep::Main2 {
        let before = engine.state.turn_step;
        pass_priority_round(&mut engine);
        if engine.state.turn_step == TurnStep::DeclareAttackers
            && before != TurnStep::DeclareAttackers
        {
            combats += 1;
        }
    }
    assert_eq!(
        combats, 1,
        "the untap mode adds no combat outside a combat phase"
    );
    assert_eq!(
        [1, 2].map(|p: usize| engine.state.players[p].life),
        [18, 17]
    );
    let treasures = engine.state.players[0]
        .battlefield
        .iter()
        .map(|id| &engine.state.objects[id])
        .filter(|object| object.card_id == "treasure")
        .map(|object| object.tapped)
        .collect::<Vec<_>>();
    assert_eq!(treasures, [true]);
}

#[test]
fn great_train_heist_adds_one_combat_during_its_controllers_combat() {
    let mut engine = main_phase(359_041);
    let bears = put_ready(&mut engine, 0, "grizzly_bears");
    advance_main1_to_declare_attackers(&mut engine);
    accepted(&mut engine, 0, &declare_attackers(vec![bears]));
    cast_spree(&mut engine, 0, "great_train_heist", vec![(0, vec![])]);
    resolve_one(&mut engine);
    assert!(!engine.state.objects[&bears].tapped);
    while engine.state.turn_step == TurnStep::DeclareAttackers {
        pass_priority_round(&mut engine);
    }
    for _ in 0..40 {
        if engine.state.turn_step == TurnStep::DeclareAttackers {
            break;
        }
        pass_priority_round(&mut engine);
    }
    assert_eq!(engine.state.active_player_id(), 0);
    accepted(&mut engine, 0, &declare_attackers(vec![bears]));
    while engine.state.turn_step != TurnStep::Main2 {
        pass_priority_round(&mut engine);
    }
    assert_eq!(engine.state.players[1].life, 16);
}
