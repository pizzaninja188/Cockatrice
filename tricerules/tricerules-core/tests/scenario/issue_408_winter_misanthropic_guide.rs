//! Issue #408: Winter, Misanthropic Guide's Delirium maximum-hand-size rule and upkeep draw.
//!
//! CR 402.2 and 514.1 check the maximum hand size only in the active player's cleanup step.
//! CR 613.11 applies rules-modifying effects in timestamp order, and CR 613.7a gives a static
//! ability's effect its source's timestamp, so Reliquary Tower and Winter resolve by entry order
//! regardless of when Delirium began (Winter ruling 2024-09-20). CR 107.1b turns a negative
//! "seven minus" result into zero. Expected values below are derived from those rules, not from
//! the card RON.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::TurnStep;

const WINTER: &str = "winter,_misanthropic_guide";

/// Cards contributing exactly one new card type each, in order: creature, instant, land,
/// artifact, enchantment, planeswalker, battle. `all_is_dust` adds kindred and sorcery.
const ONE_TYPE_EACH: [&str; 7] = [
    "grizzly_bears",
    "lightning_bolt",
    "forest",
    "spellbook",
    "pacifism",
    "ajani_steadfast",
    "invasion_of_ulgrotha_grandmother_ravi_sengir",
];

fn engine(seed: u64, players: &[i32]) -> GameEngine {
    // Every seat carries Winter and Reliquary Tower so the engine entry path can move them.
    let decks = Some(
        players
            .iter()
            .map(|_| deck_with("forest", &[WINTER, "reliquary_tower"]))
            .collect(),
    );
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn graveyard_with_types(engine: &mut GameEngine, player: usize, distinct_types: usize) {
    for card in ONE_TYPE_EACH.iter().take(distinct_types) {
        inject_graveyard_card(engine, player, card);
    }
}

fn fill_hand(engine: &mut GameEngine, player: usize, size: usize) {
    while engine.state.players[player].hand.len() < size {
        inject_card_into_hand(engine, player, "forest");
    }
}

/// Jump the active player to its end step and have every live player pass into cleanup.
fn pass_end_step(engine: &mut GameEngine) {
    engine.state.turn_step = TurnStep::EndStep;
    let order: Vec<i32> = (0..engine.state.players.len())
        .map(|offset| {
            let idx = (engine.state.active_player_idx + offset) % engine.state.players.len();
            engine.state.players[idx].id
        })
        .collect();
    for player in order {
        engine
            .apply_scenario_command(player, &pass())
            .expect("player passes the end step");
    }
}

/// End the current active player's turn with an empty-enough hand, so the next player is active.
fn finish_turn_without_discard(engine: &mut GameEngine) {
    let active = engine.state.active_player_idx;
    let next = (active + 1) % engine.state.players.len();
    let next_id = engine.state.players[next].id;
    pass_end_step(engine);
    assert_eq!(engine.state.cleanup_discard_player, None);
    assert_eq!(engine.state.active_player_id(), next_id);
}

/// Drive `player` (who must be active) through cleanup with `hand` (at least its current) cards and prove the exact
/// maximum: one discard too few is rejected, then discarding down to `expected` succeeds.
fn assert_cleanup_maximum(engine: &mut GameEngine, player: usize, hand: usize, expected: usize) {
    let player_id = engine.state.players[player].id;
    assert_eq!(engine.state.active_player_id(), player_id);
    fill_hand(engine, player, hand);
    pass_end_step(engine);
    if expected >= hand {
        assert_eq!(
            engine.state.cleanup_discard_player, None,
            "P{player_id} keeps {hand} cards under a maximum of {expected}"
        );
        assert_eq!(engine.state.players[player].hand.len(), hand);
        return;
    }
    assert_eq!(engine.state.turn_step, TurnStep::Cleanup);
    assert_eq!(engine.state.cleanup_discard_player, Some(player_id));
    let excess = hand - expected;
    if excess > 1 {
        assert!(
            engine
                .apply_scenario_command(
                    player_id,
                    &discard_cleanup_batch((0..(excess - 1) as u32).collect()),
                )
                .is_err(),
            "discarding to {} is not the maximum of {expected}",
            expected + 1
        );
    }
    engine
        .apply_scenario_command(
            player_id,
            &discard_cleanup_batch((0..excess as u32).collect()),
        )
        .expect("discard down to the maximum hand size");
    assert_eq!(engine.state.players[player].hand.len(), expected);
    assert_eq!(engine.state.cleanup_discard_player, None);
}

fn opponent_maximum_with_types(seed: u64, distinct_types: usize, kindred_sorcery: bool) -> usize {
    let mut engine = engine(seed, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    graveyard_with_types(&mut engine, 0, distinct_types);
    if kindred_sorcery {
        inject_graveyard_card(&mut engine, 0, "all_is_dust");
    }
    finish_turn_without_discard(&mut engine);
    fill_hand(&mut engine, 1, 10);
    pass_end_step(&mut engine);
    match engine.state.cleanup_discard_player {
        None => 10,
        Some(_) => {
            // Probe the maximum through the authoritative discard count check.
            (0..=10)
                .find(|maximum| {
                    let mut probe = engine.clone();
                    probe
                        .apply_scenario_command(
                            1,
                            &discard_cleanup_batch((0..(10 - maximum) as u32).collect()),
                        )
                        .is_ok()
                })
                .expect("one discard count matches the maximum")
        }
    }
}

#[test]
fn issue_408_winter_sets_opponent_maximum_only_with_delirium() {
    assert_eq!(
        opponent_maximum_with_types(408_001, 3, false),
        7,
        "three card types are below Delirium; the default maximum of seven applies"
    );
    assert_eq!(opponent_maximum_with_types(408_002, 4, false), 3);
    assert_eq!(opponent_maximum_with_types(408_003, 5, false), 2);
    assert_eq!(opponent_maximum_with_types(408_004, 7, false), 0);
    assert_eq!(
        opponent_maximum_with_types(408_005, 7, true),
        0,
        "nine card types give seven minus nine, which CR 107.1b clamps to zero"
    );
}

#[test]
fn issue_408_winter_opponent_discards_to_reduced_maximum_at_cleanup() {
    let mut engine = engine(408_010, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    graveyard_with_types(&mut engine, 0, 4);
    finish_turn_without_discard(&mut engine);
    assert_cleanup_maximum(&mut engine, 1, 10, 3);
}

#[test]
fn issue_408_winter_does_not_limit_its_controller() {
    let mut engine = engine(408_020, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    graveyard_with_types(&mut engine, 0, 5);
    assert_cleanup_maximum(&mut engine, 0, 9, 7);
}

#[test]
fn issue_408_winter_limits_each_opponent_in_multiplayer() {
    let mut engine = engine(408_030, &[0, 1, 2]);
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    graveyard_with_types(&mut engine, 0, 4);
    finish_turn_without_discard(&mut engine);
    assert_cleanup_maximum(&mut engine, 1, 10, 3);
    assert_cleanup_maximum(&mut engine, 2, 11, 3);
}

#[test]
fn issue_408_winter_rereads_the_graveyard_continuously() {
    let mut engine = engine(408_040, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    graveyard_with_types(&mut engine, 0, 3);
    finish_turn_without_discard(&mut engine);
    // A fourth and fifth card type arrive during the opponent's turn, before its cleanup.
    inject_graveyard_card(&mut engine, 0, ONE_TYPE_EACH[3]);
    inject_graveyard_card(&mut engine, 0, ONE_TYPE_EACH[4]);
    assert_cleanup_maximum(&mut engine, 1, 10, 2);
}

#[test]
fn issue_408_later_reliquary_tower_overrides_winter() {
    let mut engine = engine(408_050, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    move_ready_to_battlefield(&mut engine, 1, "reliquary_tower");
    graveyard_with_types(&mut engine, 0, 4);
    finish_turn_without_discard(&mut engine);
    assert_cleanup_maximum(&mut engine, 1, 12, 12);
}

#[test]
fn issue_408_later_winter_overrides_reliquary_tower_only_with_delirium() {
    let mut engine = engine(408_060, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 1, "reliquary_tower");
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    graveyard_with_types(&mut engine, 0, 3);
    finish_turn_without_discard(&mut engine);
    // Without Delirium, Winter's effect does not exist and Reliquary Tower applies.
    assert_cleanup_maximum(&mut engine, 1, 12, 12);

    let mut engine = engine_with_delirium_after_tower(408_061);
    assert_cleanup_maximum(&mut engine, 1, 12, 3);
}

fn engine_with_delirium_after_tower(seed: u64) -> GameEngine {
    let mut engine = engine(seed, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 1, "reliquary_tower");
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    graveyard_with_types(&mut engine, 0, 4);
    finish_turn_without_discard(&mut engine);
    engine
}

#[test]
fn issue_408_winter_upkeep_makes_each_player_draw_two() {
    let mut engine = engine(408_070, &[0, 1]);
    move_ready_to_battlefield(&mut engine, 0, WINTER);
    end_active_turn(&mut engine, 0);
    pass_priority_round(&mut engine); // P1 upkeep -> draw
    pass_priority_round(&mut engine); // P1 draw -> main 1
    assert_eq!(engine.state.turn_step, TurnStep::Main1);
    end_active_turn(&mut engine, 1);

    assert_eq!(engine.state.active_player_id(), 0);
    assert_eq!(engine.state.turn_step, TurnStep::Upkeep);
    assert_eq!(
        engine.state.stack.len(),
        1,
        "Winter's controller-upkeep trigger"
    );
    let before: Vec<usize> = engine
        .state
        .players
        .iter()
        .map(|player| player.hand.len())
        .collect();
    pass_priority_round(&mut engine);
    assert!(engine.state.stack.is_empty());
    for (index, player) in engine.state.players.iter().enumerate() {
        assert_eq!(player.hand.len(), before[index] + 2);
    }
}
