//! Actual-card scenarios for `CountExpression::PlayersMatching`: "for each opponent who ..."
//! counts each opponent still in the game on their own (CR 102.2-102.3, 800.4a), when the
//! instruction resolves. Comparisons are strict, so a tie is never counted. Expectations are
//! printed Oracle values and the Voice of Many rulings (2019-08-23: opponents who left the game
//! aren't counted; the comparison happens on resolution and Voice counts itself).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_cards::Keyword;
use tricerules_core::{TurnStep, Zone};

const PLAYERS: [i32; 3] = [0, 1, 2];

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", &["birth_of_the_imperium", "voice_of_many"]),
        deck_with("island", &[]),
        deck_with("swamp", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &PLAYERS,
        20,
        decks,
        true,
    )
    .expect("three-player engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn set_hand_size(e: &mut GameEngine, player: usize, count: usize) {
    while e.state.players[player].hand.len() > count {
        let object = e.state.players[player].hand.pop().expect("card in hand");
        e.state.objects.get_mut(&object).unwrap().zone = Zone::Graveyard;
        e.state.players[player].graveyard.push(object);
    }
    while e.state.players[player].hand.len() < count {
        inject_card_into_hand(e, player, "plains");
    }
}

/// Pass priority rounds until `player`'s `step` has a triggered ability on the stack.
fn advance_to_trigger(e: &mut GameEngine, player: i32, step: TurnStep) {
    for _ in 0..200 {
        if e.state.active_player_id() == player
            && e.state.turn_step == step
            && !e.state.stack.is_empty()
        {
            return;
        }
        pass_priority_round(e);
    }
    panic!("player {player}'s {step:?} trigger never reached the stack");
}

fn settle(e: &mut GameEngine) {
    for _ in 0..50 {
        if e.state.stack.is_empty() && e.state.pending_resolution.is_none() {
            return;
        }
        pass_priority_round(e);
    }
    panic!("the stack did not settle");
}

fn clues(e: &GameEngine, player: usize) -> usize {
    battlefield_token_oids(e, player, "clue").len()
}

/// Wojek Investigator's upkeep trigger, with hand sizes set while it waits on the stack.
fn wojek_clues(seed: u64, hands: [usize; 3], concede_player_two: bool) -> usize {
    let mut e = engine(seed);
    inject_permanent_on_battlefield(&mut e, 0, "wojek_investigator");
    // Keep every hand small so nobody discards to hand size on the way round the table.
    for player in 0..3 {
        set_hand_size(&mut e, player, 1);
    }
    advance_to_trigger(&mut e, 0, TurnStep::Upkeep);
    for (player, count) in hands.into_iter().enumerate() {
        set_hand_size(&mut e, player, count);
    }
    if concede_player_two {
        e.apply_scenario_command(2, &concede())
            .expect("player 2 concedes");
        assert!(e.state.players[2].has_lost);
    }
    assert_eq!(clues(&e, 0), 0, "counted and created only on resolution");
    settle(&mut e);
    assert_eq!(
        clues(&e, 1) + clues(&e, 2),
        0,
        "only the controller investigates"
    );
    clues(&e, 0)
}

#[test]
fn wojek_investigator_investigates_once_per_opponent_with_more_cards_in_hand() {
    assert_eq!(wojek_clues(560_101, [2, 3, 4], false), 2);
    assert_eq!(
        wojek_clues(560_102, [2, 3, 2], false),
        1,
        "an opponent with as many cards as you is not counted"
    );
    assert_eq!(wojek_clues(560_103, [5, 3, 4], false), 0);
}

#[test]
fn wojek_investigator_does_not_count_an_opponent_who_left_the_game() {
    assert_eq!(wojek_clues(560_104, [2, 3, 4], true), 1);
}

#[test]
fn wojek_investigator_has_its_printed_body() {
    let mut e = engine(560_105);
    let wojek = inject_permanent_on_battlefield(&mut e, 0, "wojek_investigator");
    assert_eq!(
        (e.effective_power(wojek), e.effective_toughness(wojek)),
        (Some(2), Some(4))
    );
    assert!(e.effective_has_keyword(wojek, Keyword::Flying));
    assert!(e.effective_has_keyword(wojek, Keyword::Vigilance));
}

/// Voice of Many enters through the engine with `creatures[p]` creatures already under each
/// player's control; returns how many cards its controller drew.
fn voice_draws(seed: u64, creatures: [usize; 3]) -> usize {
    let mut e = engine(seed);
    for (player, count) in creatures.into_iter().enumerate() {
        for _ in 0..count {
            inject_creature_on_battlefield(&mut e, player, "grizzly_bears");
        }
    }
    move_ready_to_battlefield(&mut e, 0, "voice_of_many");
    assert_eq!(
        e.state.stack.len(),
        1,
        "the enters trigger waits on the stack"
    );
    // Measured after Voice left its zone, so the difference is exactly what the trigger drew.
    let hands = e
        .state
        .players
        .iter()
        .map(|player| player.hand.len())
        .collect::<Vec<_>>();
    settle(&mut e);
    assert_eq!(e.state.players[1].hand.len(), hands[1], "only you draw");
    assert_eq!(e.state.players[2].hand.len(), hands[2], "only you draw");
    e.state.players[0].hand.len() - hands[0]
}

#[test]
fn voice_of_many_counts_itself_and_draws_per_opponent_with_fewer_creatures() {
    assert_eq!(
        voice_draws(560_201, [0, 0, 1]),
        1,
        "Voice counts itself: the creatureless opponent has fewer, the tied one does not"
    );
    assert_eq!(voice_draws(560_202, [1, 0, 1]), 2);
    assert_eq!(voice_draws(560_203, [0, 1, 2]), 0);
}

#[test]
fn great_unclean_one_counts_opponents_below_your_life_after_the_drain() {
    let mut e = engine(560_301);
    inject_permanent_on_battlefield(&mut e, 0, "great_unclean_one");
    e.state.players[1].life = 22;
    e.state.players[2].life = 21;
    advance_to_trigger(&mut e, 0, TurnStep::EndStep);
    settle(&mut e);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(
        (e.state.players[1].life, e.state.players[2].life),
        (20, 19),
        "each opponent loses 2 life first"
    );
    let tokens = battlefield_token_oids(&e, 0, "plaguebearer_of_nurgle");
    assert_eq!(
        tokens.len(),
        1,
        "only the opponent now below 20 is counted; the tie at 20 is not"
    );
    let token = tokens[0];
    assert_eq!(
        (e.effective_power(token), e.effective_toughness(token)),
        (Some(1), Some(3))
    );
    let characteristics = e.characteristics(token).expect("token characteristics");
    assert!(characteristics.has_type("Demon"));
    assert_eq!(e.state.objects[&token].controller, 0);
}

#[test]
fn great_unclean_one_creates_nothing_when_no_opponent_is_below_you() {
    let mut e = engine(560_302);
    inject_permanent_on_battlefield(&mut e, 0, "great_unclean_one");
    e.state.players[0].life = 10;
    advance_to_trigger(&mut e, 0, TurnStep::EndStep);
    settle(&mut e);
    assert_eq!((e.state.players[1].life, e.state.players[2].life), (18, 18));
    assert!(battlefield_token_oids(&e, 0, "plaguebearer_of_nurgle").is_empty());
}

/// Put Birth of the Imperium at `lore` counters and let its controller's precombat main phase
/// add the next one (CR 714.3b), leaving that chapter on the stack.
fn birth_at_next_chapter(e: &mut GameEngine, lore: u32) -> u32 {
    let saga = relocate_to_battlefield(e, 0, "birth_of_the_imperium", false);
    e.state
        .objects
        .get_mut(&saga)
        .expect("Saga")
        .set_counter(CounterKind::Lore, lore);
    e.state.turn_step = TurnStep::Draw;
    e.state.priority_idx = 0;
    e.state.passes_since_stack_change = 0;
    pass_priority_round(e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    assert_eq!(
        e.state.objects[&saga].counter_count(CounterKind::Lore),
        lore + 1
    );
    assert_eq!(e.state.stack.len(), 1, "one chapter ability triggered");
    saga
}

#[test]
fn birth_of_the_imperium_chapter_one_creates_a_warrior_per_opponent() {
    let mut e = engine(560_401);
    let saga = move_ready_to_battlefield(&mut e, 0, "birth_of_the_imperium");
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 1);
    settle(&mut e);
    let warriors = battlefield_token_oids(&e, 0, "astartes_warrior_w_2_2_vigilance");
    assert_eq!(warriors.len(), 2, "one for each of two opponents");
    for warrior in warriors {
        assert_eq!(
            (e.effective_power(warrior), e.effective_toughness(warrior)),
            (Some(2), Some(2))
        );
        assert!(e.effective_has_keyword(warrior, Keyword::Vigilance));
    }
}

#[test]
fn birth_of_the_imperium_chapter_two_makes_each_opponent_sacrifice_a_creature() {
    let mut e = engine(560_402);
    let mine = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 2, "grizzly_bears");
    birth_at_next_chapter(&mut e, 1);
    settle(&mut e);
    assert_eq!(e.state.objects[&mine].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
}

#[test]
fn birth_of_the_imperium_chapter_three_draws_two_per_opponent_with_fewer_creatures() {
    let mut e = engine(560_403);
    for _ in 0..2 {
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    }
    inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    for _ in 0..2 {
        inject_creature_on_battlefield(&mut e, 2, "grizzly_bears");
    }
    let hand = e.state.players[0].hand.len();
    let saga = birth_at_next_chapter(&mut e, 2);
    settle(&mut e);
    assert_eq!(
        e.state.players[0].hand.len() - hand,
        2,
        "two cards for the one opponent with fewer creatures; the tied opponent is not counted"
    );
    assert_eq!(
        e.state.objects[&saga].zone,
        Zone::Graveyard,
        "sacrificed after chapter III (CR 714.4)"
    );
}
