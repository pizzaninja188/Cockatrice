//! Issue #489: "Choose another player. That player gains control of target Treasure you control. You
//! draw a card" (Discerning Financier). The player is chosen as the ability resolves and is not a
//! target (CR 608.2d), so only several other players bring a prompt.
//! `card_rows/issue_489_discerning_financier.ron` covers the two-player game and the lost target.
use super::helpers::*;

/// Player 10's Financier is giving away a Treasure from `owner`'s deck and awaits the player.
fn treasure_awaits_a_player(seed: u64, owner: usize) -> (GameEngine, u32) {
    let cards = tricerules_cards::registry::global();
    let mut engine = GameEngine::new(cards, seed, &[10, 20, 30], 20, None, true).expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    let financier = inject_permanent_on_battlefield(&mut engine, 0, "discerning_financier");
    let treasure = if owner == 0 {
        inject_permanent_on_battlefield(&mut engine, 0, "goldhound")
    } else {
        inject_creature_under_foreign_control(&mut engine, owner, 0, "goldhound")
    };
    give_mana(&mut engine, 10, gift_for("{2}{W}"));
    let give = activate_ability_for(&engine, financier, 0, target_object(treasure));
    semantic::accepted(&mut engine, 10, &give);
    assert!(engine.state.pending_resolution.is_none());
    let hand = engine.state.players[0].hand.len();
    pass_priority_round(&mut engine);
    let pending = engine.state.pending_resolution.as_ref();
    let pending = pending.expect("two other players need a choice");
    assert_eq!(pending.deciding_player, 10);
    assert_eq!(engine.state.objects[&treasure].controller, 10);
    assert_eq!(engine.state.players[0].hand.len(), hand);
    (engine, treasure)
}

/// Cards in each hand.
fn hands(engine: &GameEngine) -> Vec<usize> {
    let players = engine.state.players.iter();
    players.map(|player| player.hand.len()).collect()
}

#[test]
fn the_chosen_player_gains_control_before_the_controller_draws_one_card() {
    let (mut engine, treasure) = treasure_awaits_a_player(20_264_890, 0);
    let before = hands(&engine);
    reject_unchanged(&mut engine, 20, &select_resolution_branch(0));
    reject_unchanged(&mut engine, 10, &select_resolution_branch(2));
    reject_unchanged(&mut engine, 10, &submit_resolution_player_choice(vec![30]));
    semantic::accepted(&mut engine, 10, &select_resolution_branch(1));
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.objects[&treasure].controller, 30);
    assert_eq!(engine.state.objects[&treasure].owner, 10);
    assert!(engine.state.players[2].battlefield.contains(&treasure));
    assert_eq!(hands(&engine), [before[0] + 1, before[1], before[2]]);
}

#[test]
fn the_last_other_player_gets_the_treasure_when_one_leaves_during_the_choice() {
    let (mut engine, treasure) = treasure_awaits_a_player(20_264_891, 0);
    let before = hands(&engine);
    semantic::accepted(&mut engine, 20, &concede());
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.objects[&treasure].controller, 30);
    assert_eq!(hands(&engine)[0], before[0] + 1);
}

/// The target was legal as the ability began to resolve, so the draw still happens (CR 608.2b).
#[test]
fn the_controller_still_draws_when_the_treasure_leaves_with_its_owner_during_the_choice() {
    let (mut engine, treasure) = treasure_awaits_a_player(20_264_892, 1);
    let before = hands(&engine);
    semantic::accepted(&mut engine, 20, &concede());
    assert!(engine.state.pending_resolution.is_none());
    let mut players = engine.state.players.iter();
    assert!(players.all(|player| !player.battlefield.contains(&treasure)));
    assert_eq!(hands(&engine)[0], before[0] + 1);
}

/// CR 800.4a: the ability's controller leaves, and the ability with them.
#[test]
fn nobody_gets_the_treasure_when_the_chooser_leaves() {
    let (mut engine, treasure) = treasure_awaits_a_player(20_264_893, 0);
    let before = hands(&engine);
    semantic::accepted(&mut engine, 10, &concede());
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.stack.is_empty());
    let mut players = engine.state.players.iter();
    assert!(players.all(|player| !player.battlefield.contains(&treasure)));
    assert_eq!(hands(&engine)[1..], before[1..]);
}
