//! Issue #312: a targeted graveyard return of an Aura, using Rescue Skiff.
//!
//! CR 303.4f: the player the Aura enters under chooses what it enchants, as it enters. The simple
//! choices and target limits are in `card_rows/aura_return.ron`; this file covers more than two
//! players, a Skiff its controller does not own, departures and replay.
use super::helpers::{append_third_player, generation_of};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{AttachmentRecipient, Zone};
use tricerules_proto::ruled::v1::{ruled_event::Ev, ChoiceKind};

struct Return {
    engine: GameEngine,
    skiff: u32,
    aura: u32,
    /// Creatures of players 0, 1 and 2.
    hosts: [u32; 3],
}

/// Player 1 controls a Skiff that player 0 owns, and its trigger targets player 1's Pacifism.
fn skiff_trigger_on_the_stack() -> Return {
    let mut engine = engine_at_main1(
        312_001,
        Some([deck_with("island", &["rescue_skiff"]), forest_only_deck()]),
    );
    append_third_player(&mut engine);
    let others_aura = inject_graveyard_card(&mut engine, 0, "pacifism");
    let aura = inject_graveyard_card(&mut engine, 1, "pacifism");
    let hosts =
        [0, 1, 2].map(|player| inject_creature_on_battlefield(&mut engine, player, "hill_giant"));
    let skiff = take_oid_from_library_or_hand(&mut engine, 0, "rescue_skiff");
    engine.state.players[1].hand.push(skiff);
    engine.state.objects.get_mut(&skiff).unwrap().zone = Zone::Hand;
    assert_eq!(
        move_ready_to_battlefield(&mut engine, 1, "rescue_skiff"),
        skiff
    );
    engine
        .apply_scenario_command(1, &choose_trigger_object(others_aura))
        .expect_err("your graveyard is the trigger controller's, not the Skiff owner's");
    engine
        .apply_scenario_command(1, &choose_trigger_object(aura))
        .expect("target your own Aura card");
    Return {
        engine,
        skiff,
        aura,
        hosts,
    }
}

fn pass_all(engine: &mut GameEngine) {
    for _ in 0..3 {
        let player = engine.state.priority_player_id();
        engine.apply_scenario_command(player, &pass()).unwrap();
    }
}

fn assert_offer(game: &Return, hosts: &[u32]) {
    let pending = game.engine.state.pending_resolution.as_ref().unwrap();
    assert_eq!(pending.deciding_player, 1);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::AuraPermanent);
    assert_eq!(pending.presentation.candidates, hosts);
    assert_eq!(
        game.engine.state.objects[&game.aura].zone,
        Zone::Graveyard,
        "the choice comes before the Aura enters"
    );
}

#[test]
fn aura_return_choice_belongs_to_the_trigger_controller_and_makes_a_new_object() {
    let mut game = skiff_trigger_on_the_stack();
    let generation = generation_of(&game.engine, game.aura);
    pass_all(&mut game.engine);
    assert_offer(&game, &game.hosts);

    let before = game.engine.diagnostic_snapshot().unwrap();
    for (player, chosen) in [
        (0, vec![game.hosts[0]]),
        (1, vec![]),
        (1, vec![game.skiff]),
        (1, vec![game.hosts[0], game.hosts[2]]),
    ] {
        game.engine
            .apply_scenario_command(player, &submit_resolution_choice(chosen.clone()))
            .expect_err("only one legal creature, chosen by player 1");
        assert_eq!(game.engine.diagnostic_snapshot().unwrap(), before);
    }

    game.engine
        .apply_scenario_command(1, &submit_resolution_choice(vec![game.hosts[2]]))
        .unwrap();
    let aura = &game.engine.state.objects[&game.aura];
    assert_eq!(aura.zone, Zone::Battlefield);
    assert_eq!((aura.owner, aura.controller), (1, 1));
    assert_eq!(
        aura.attached_to,
        Some(AttachmentRecipient::Object(game.hosts[2]))
    );
    assert_eq!(generation_of(&game.engine, game.aura), generation + 1);
    assert!(game.engine.state.stack.is_empty());
}

#[test]
fn aura_return_choice_drops_a_departed_players_creature_and_replays() {
    let play = || {
        let mut game = skiff_trigger_on_the_stack();
        pass_all(&mut game.engine);
        let refreshed = game.engine.apply_scenario_command(2, &concede()).unwrap();
        assert!(refreshed.events.iter().any(|event| matches!(
            &event.ev,
            Some(Ev::ResolutionChoiceRequired(choice))
                if choice.candidate_object_ids == game.hosts[..2]
        )));
        assert_offer(&game, &game.hosts[..2]);
        game.engine
            .apply_scenario_command(1, &submit_resolution_choice(vec![game.hosts[2]]))
            .expect_err("the departed player's creature is gone");
        game.engine
            .apply_scenario_command(1, &submit_resolution_choice(vec![game.hosts[0]]))
            .unwrap();
        assert_eq!(
            game.engine.state.objects[&game.aura].attached_to,
            Some(AttachmentRecipient::Object(game.hosts[0]))
        );
        game.engine.diagnostic_snapshot().unwrap()
    };
    assert_eq!(play(), play());
}

#[test]
fn aura_return_survives_the_skiff_and_its_owner_leaving() {
    // CR 113.7a: the ability is independent of its source. CR 800.4a: player 1 controls it.
    for concede_during_choice in [false, true] {
        let mut game = skiff_trigger_on_the_stack();
        if concede_during_choice {
            pass_all(&mut game.engine);
            assert_offer(&game, &game.hosts);
        }
        game.engine.apply_scenario_command(0, &concede()).unwrap();
        assert!(!game.engine.state.objects.contains_key(&game.skiff));
        while game.engine.state.pending_resolution.is_none() {
            let player = game.engine.state.priority_player_id();
            game.engine.apply_scenario_command(player, &pass()).unwrap();
        }
        assert_offer(&game, &game.hosts[1..]);
        game.engine
            .apply_scenario_command(1, &submit_resolution_choice(vec![game.hosts[2]]))
            .unwrap();
        assert_eq!(
            game.engine.state.objects[&game.aura].attached_to,
            Some(AttachmentRecipient::Object(game.hosts[2]))
        );
    }
}

#[test]
fn aura_return_ignores_a_card_that_left_and_came_back_to_the_graveyard() {
    let mut game = skiff_trigger_on_the_stack();
    *game
        .engine
        .state
        .zone_change_generation
        .entry(game.aura)
        .or_default() += 1;
    pass_all(&mut game.engine);
    assert!(game.engine.state.pending_resolution.is_none());
    assert!(game.engine.state.stack.is_empty());
    assert_eq!(game.engine.state.objects[&game.aura].zone, Zone::Graveyard);
}

/// Four players on player 0's turn. Player 3's Banishing Light holds player 2's Pacifism, and the
/// only creature is player 1's. Player 0 has passed, so player 1 has priority; then player 3
/// concedes, which makes player 2 choose what the returning Pacifism enchants.
fn pacifism_returns_after_a_pass() -> (GameEngine, u32, u32) {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        312_002,
        &[0, 1, 2, 3],
        20,
        Some(vec![deck_with("plains", &["banishing_light"]); 4]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut engine);
    let host = inject_creature_on_battlefield(&mut engine, 1, "hill_giant");
    let aura = inject_permanent_on_battlefield(&mut engine, 2, "pacifism");
    engine.state.objects.get_mut(&aura).unwrap().attached_to =
        Some(AttachmentRecipient::Object(host));
    move_ready_to_battlefield(&mut engine, 3, "banishing_light");
    engine
        .apply_scenario_command(3, &choose_trigger_object(aura))
        .unwrap();
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.objects[&aura].zone, Zone::Exile);
    assert_eq!(engine.state.priority_player_id(), 0);
    engine.apply_scenario_command(0, &pass()).unwrap();
    engine.apply_scenario_command(3, &concede()).unwrap();
    let pending = engine.state.pending_resolution.as_ref().unwrap();
    assert_eq!(pending.deciding_player, 2);
    assert_eq!(pending.presentation.candidates, [host]);
    (engine, aura, host)
}

#[test]
fn answering_an_independent_aura_return_starts_a_new_round_of_passes() {
    // CR 117.4: the step ends only when all players pass in succession.
    let (mut engine, aura, host) = pacifism_returns_after_a_pass();
    let step = engine.state.turn_step;
    engine
        .apply_scenario_command(2, &submit_resolution_choice(vec![host]))
        .unwrap();
    assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield);
    for player in [0, 1, 2] {
        assert_eq!(engine.state.turn_step, step);
        assert_eq!(engine.state.priority_player_id(), player);
        engine.apply_scenario_command(player, &pass()).unwrap();
    }
    assert_ne!(engine.state.turn_step, step);
}

#[test]
fn a_concession_that_skips_an_aura_return_leaves_priority_where_it_was() {
    // The Aura's owner leaves: player 1 still has the priority they were holding.
    let (mut engine, aura, _) = pacifism_returns_after_a_pass();
    engine.apply_scenario_command(2, &concede()).unwrap();
    assert!(engine.state.pending_resolution.is_none());
    assert!(!engine.state.objects.contains_key(&aura));
    assert_eq!(engine.state.priority_player_id(), 1);

    // The only creature leaves with its owner: priority goes on to player 2, not back to 0.
    let (mut engine, aura, _) = pacifism_returns_after_a_pass();
    engine.apply_scenario_command(1, &concede()).unwrap();
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.objects[&aura].zone, Zone::Exile);
    assert_eq!(engine.state.priority_player_id(), 2);
}
