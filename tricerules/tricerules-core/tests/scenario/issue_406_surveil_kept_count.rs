//! Issue #406: "surveil 2. Then for each card you put on top of your library, you draw a card and
//! you lose 3 life" (Starving Revenant).
//!
//! The card rows cover zero, one and two cards kept with a full library. These cover what a row
//! cannot say: a short or empty library, and a separate life loss after each draw.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;

/// Player 0's library is exactly `library`, top card first. Starving Revenant's enters trigger has
/// resolved up to its first choice, if there is one.
fn enter_with_library(seed: u64, library: &[&str]) -> (GameEngine, Vec<u32>, RuledEventBatch) {
    let mut e = engine_at_main1(
        seed,
        Some([
            deck_with("swamp", &["starving_revenant"]),
            deck_with("forest", &[]),
        ]),
    );
    ensure_in_hand(&mut e, 0, "starving_revenant");
    let cards = stack_library_top(&mut e, 0, library);
    e.state.players[0].library.truncate(library.len());
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "starving_revenant");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Starving Revenant");
    pass_both_players(&mut e);
    let batch = pass_both_players_with_batch(&mut e);
    (e, cards, batch)
}

fn own_life_changes(batch: &RuledEventBatch) -> Vec<i32> {
    batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::LifeChanged(change)) if change.player_id == 0 => Some(change.delta),
            _ => None,
        })
        .collect()
}

#[test]
fn each_card_kept_is_its_own_draw_and_life_loss_in_the_chosen_order() {
    let (mut e, cards, _) = enter_with_library(406_001, &["shock", "grizzly_bears", "hill_giant"]);
    let hand = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep both on top");
    assert_eq!(
        (e.state.players[0].life, e.state.players[0].hand.len()),
        (20, hand),
        "nothing is drawn or lost before the kept cards are ordered"
    );
    // The last card chosen is the top card.
    let batch = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![cards[0], cards[1]]))
        .expect("order both");
    assert_eq!(
        own_life_changes(&batch),
        [-3, -3],
        "two losses, not one of 6"
    );
    assert_eq!(
        e.state.players[0].hand[hand..],
        [cards[1], cards[0]],
        "drawn from the top down"
    );
    assert_eq!(e.state.players[0].life, 14);
    assert!(e.state.players[0].library.iter().eq(&cards[2..]));
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
}

#[test]
fn a_short_library_counts_only_the_cards_there_were() {
    let (mut e, cards, batch) = enter_with_library(406_002, &["shock"]);
    let choice = find_resolution_choice(&batch).expect("surveil choice");
    assert_eq!(choice.candidate_object_ids, cards);
    let batch = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep the only card");
    assert_eq!(own_life_changes(&batch), [-3]);
    assert!(e.state.players[0].hand.contains(&cards[0]));
    assert!(e.state.players[0].library.is_empty());
    assert!(e.state.stack.is_empty());
    assert!(e.state.outcome.is_none(), "no draw from an empty library");

    let (e, _, batch) = enter_with_library(406_003, &[]);
    assert!(find_resolution_choice(&batch).is_none());
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert!(e.state.outcome.is_none(), "no draw from an empty library");
}

#[test]
fn each_of_the_two_draws_triggers_descend_eight() {
    let (mut e, cards, _) = enter_with_library(406_004, &["shock", "grizzly_bears", "hill_giant"]);
    for _ in 0..8 {
        inject_graveyard_card(&mut e, 0, "forest");
    }
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep both on top");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![cards[1], cards[0]]))
        .expect("order both");
    assert_eq!(e.state.players[0].life, 14, "both losses come first");
    for _ in 0..2 {
        answer_trigger_order_in_engine_order(&mut e);
        e.apply_scenario_command(0, &choose_trigger_targets(target_player(1)))
            .expect("target the opponent");
    }
    assert_eq!(e.state.stack.len(), 2);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (16, 18));
}
