//! Issue #411: "any number of target opponents each discard a card", and a draw for each of them
//! who didn't discard a card with mana value 4 or greater.
//!
//! Expected values come from Hollow Marauder's Oracle text and its ruling of 2024-04-12: the target
//! opponents choose in turn order without revealing, then all chosen cards are discarded at once.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::ChoiceKind;

/// Three players with empty hands; player 0 is active.
fn three_players(seed: u64) -> GameEngine {
    let mut e = engine_at_main1(
        seed,
        Some([deck_with("swamp", &[]), deck_with("forest", &[])]),
    );
    append_third_player(&mut e);
    for player in 0..3 {
        let hand = std::mem::take(&mut e.state.players[player].hand);
        for object in &hand {
            e.state.objects.get_mut(object).expect("card").zone = Zone::Library;
        }
        e.state.players[player].library.extend(hand);
    }
    e
}

fn all_pass(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = RuledEventBatch::default();
    for _ in e.state.passes_since_stack_change as usize
        ..e.state.players.iter().filter(|p| !p.has_lost).count()
    {
        let player = e.state.priority_player_id();
        last = e.apply_scenario_command(player, &pass()).expect("pass");
    }
    last
}

/// Player 0 casts and resolves the creature, which leaves its trigger waiting for targets if it has any.
fn enter(e: &mut GameEngine, card: &str) {
    inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast");
    all_pass(e);
}

fn opponents(players: &[i32]) -> RuledCommand {
    choose_trigger_targets(players.iter().flat_map(|&p| target_player(p)).collect())
}

fn marauder_targets(e: &mut GameEngine, players: &[i32]) {
    enter(e, "hollow_marauder");
    e.apply_scenario_command(0, &opponents(players))
        .expect("legal targets");
}

fn asked(e: &GameEngine) -> Option<(i32, ChoiceKind)> {
    e.state
        .pending_resolution
        .as_ref()
        .map(|pending| (pending.deciding_player, pending.presentation.choice_kind))
}

fn answer(e: &mut GameEngine, player: i32, chosen: u32) -> RuledEventBatch {
    assert_eq!(asked(e).map(|(player, _)| player), Some(player));
    e.apply_scenario_command(player, &submit_resolution_choice(vec![chosen]))
        .expect("legal answer")
}

fn zone(e: &GameEngine, object: u32) -> Zone {
    e.state.objects[&object].zone
}

/// The controller's hand is empty after casting, so it holds exactly the cards drawn.
fn drawn(e: &GameEngine) -> usize {
    assert_eq!(asked(e), None);
    assert!(e.state.stack.is_empty());
    e.state.players[0].hand.len()
}

#[test]
fn issue_411_targets_choose_in_turn_order_in_secret_and_discard_together() {
    let run = || {
        let mut e = three_players(411_001);
        let four = inject_card_into_hand(&mut e, 1, "hill_giant");
        let kept = inject_card_into_hand(&mut e, 1, "serra_angel");
        let three = inject_card_into_hand(&mut e, 2, "trained_armodon");
        enter(&mut e, "hollow_marauder");
        for illegal in [&[0][..], &[1, 1], &[0, 1], &[9]] {
            assert!(e.apply_scenario_command(0, &opponents(illegal)).is_err());
            assert_eq!(e.state.pending_triggers.len(), 1);
        }
        // Announcing the targets out of turn order doesn't change who chooses first.
        e.apply_scenario_command(0, &opponents(&[2, 1]))
            .expect("two target opponents");
        all_pass(&mut e);
        assert_eq!(asked(&e), Some((1, ChoiceKind::HandCards)));
        for (player, chosen) in [
            (2, vec![three]),
            (1, vec![]),
            (1, vec![three]),
            (1, vec![four, kept]),
        ] {
            assert!(e
                .apply_scenario_command(player, &submit_resolution_choice(chosen))
                .is_err());
        }
        let next = answer(&mut e, 1, four);
        assert_eq!(zone(&e, four), Zone::Hand, "nothing moves yet");
        let shown = find_resolution_choice(&next).expect("player 2's choice");
        assert_eq!(shown.deciding_player_id, 2);
        assert_eq!(shown.candidate_object_ids, [three]);
        for event in &next.events {
            if let Some(Ev::Log(log)) = &event.ev {
                assert!(!format!("{log:?}").contains("Hill Giant"));
            }
        }
        let last = answer(&mut e, 2, three);
        assert_eq!(
            [four, kept, three].map(|object| zone(&e, object)),
            [Zone::Graveyard, Zone::Hand, Zone::Graveyard]
        );
        assert_eq!(drawn(&e), 1, "only mana value 3 is below 4");
        format!("{next:?}{last:?}{:?}", e.state.players[0].hand)
    };
    assert_eq!(run(), run(), "the same commands replay identically");
}

#[test]
fn issue_411_draws_once_for_each_target_without_a_big_discard() {
    /// Targets, player 1's hand, player 2's hand, cards drawn.
    type Case = (
        &'static [i32],
        Option<&'static str>,
        Option<&'static str>,
        usize,
    );
    let cases: [Case; 6] = [
        (&[], Some("grizzly_bears"), Some("grizzly_bears"), 0),
        (&[2], Some("grizzly_bears"), Some("serra_angel"), 0),
        (&[2], Some("serra_angel"), Some("grizzly_bears"), 1),
        (&[1, 2], None, None, 2),
        (&[1, 2], None, Some("serra_angel"), 1),
        (&[1, 2], Some("hill_giant"), Some("serra_angel"), 0),
    ];
    for (targets, first, second, expected) in cases {
        let mut e = three_players(411_002);
        let mut hands = Vec::new();
        for (player, card) in [(1, first), (2, second)] {
            if let Some(card) = card {
                hands.push((player, inject_card_into_hand(&mut e, player as usize, card)));
            }
        }
        marauder_targets(&mut e, targets);
        all_pass(&mut e);
        for &(player, object) in &hands {
            if targets.contains(&player) {
                answer(&mut e, player, object);
            }
        }
        for &(player, object) in &hands {
            let discarded = targets.contains(&player);
            assert_eq!(zone(&e, object) == Zone::Graveyard, discarded);
        }
        assert_eq!(drawn(&e), expected, "{targets:?} {first:?} {second:?}");
    }
}

/// CR 701.9c: a card put into the library unrevealed has no mana value to be 4 or greater.
#[test]
fn issue_411_a_discard_hidden_by_library_of_leng_has_no_mana_value() {
    for (to_library, expected) in [(1, 1), (0, 0)] {
        let mut e = three_players(411_003);
        inject_permanent_on_battlefield(&mut e, 1, "library_of_leng");
        let angel = inject_card_into_hand(&mut e, 1, "serra_angel");
        marauder_targets(&mut e, &[1]);
        all_pass(&mut e);
        answer(&mut e, 1, angel);
        assert_eq!(asked(&e), Some((1, ChoiceKind::PrivateReplacement)));
        answer(&mut e, 1, to_library);
        assert_eq!(drawn(&e), expected);
    }
}

/// CR 608.2b: an opponent who became an illegal target neither discards nor is counted.
#[test]
fn issue_411_an_illegal_target_is_neither_asked_nor_counted() {
    let mut e = three_players(411_004);
    let safe = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    let thrown = inject_card_into_hand(&mut e, 2, "grizzly_bears");
    inject_card_into_hand(&mut e, 1, "dawns_truce");
    marauder_targets(&mut e, &[1, 2]);
    e.apply_scenario_command(0, &pass()).expect("pass");
    grant_pool(&mut e, 1);
    let slot = hand_index_for_card(&e, 1, "dawns_truce");
    e.apply_scenario_command(1, &cast_spell(slot, vec![]))
        .expect("respond with hexproof");
    all_pass(&mut e);
    all_pass(&mut e);
    answer(&mut e, 2, thrown);
    assert_eq!(zone(&e, safe), Zone::Hand);
    assert_eq!(drawn(&e), 1);
}

/// CR 608.2m, 800.4a and 800.4i: a departure at either prompt leaves the other players' discards
/// standing, and an opponent who left without discarding still didn't discard. Burglar Rat runs the
/// same multi-player discard from a flat effect list.
#[test]
fn issue_411_departures_keep_the_other_players_discards() {
    for card in ["hollow_marauder", "burglar_rat"] {
        for at_leng in [false, true] {
            for leaver in 0..3 {
                let case = format!("{card} leng={at_leng} leaver={leaver}");
                let mut e = three_players(411_005);
                inject_permanent_on_battlefield(&mut e, 2, "library_of_leng");
                let first = inject_card_into_hand(&mut e, 1, "serra_angel");
                let second = inject_card_into_hand(&mut e, 2, "hill_giant");
                enter(&mut e, card);
                let marauder = card == "hollow_marauder";
                if marauder {
                    e.apply_scenario_command(0, &opponents(&[1, 2]))
                        .expect("targets");
                }
                all_pass(&mut e);
                answer(&mut e, 1, first);
                if at_leng {
                    answer(&mut e, 2, second);
                    assert_eq!(asked(&e), Some((2, ChoiceKind::PrivateReplacement)));
                }
                e.apply_scenario_command(leaver, &concede())
                    .expect("a player may leave at any time");
                if leaver != 2 {
                    if !at_leng {
                        answer(&mut e, 2, second);
                    }
                    answer(&mut e, 2, 0);
                    assert_eq!(zone(&e, second), Zone::Graveyard, "{case}");
                }
                if leaver != 1 {
                    assert_eq!(zone(&e, first), Zone::Graveyard, "{case}");
                }
                assert_eq!(asked(&e), None, "{case}");
                if leaver != 0 {
                    assert_eq!(drawn(&e), usize::from(marauder), "{case}");
                }
            }
        }
    }
}

/// The same holds when only one player had a card to choose.
#[test]
fn issue_411_a_lone_discard_outlives_the_controller() {
    for card in ["hollow_marauder", "burglar_rat"] {
        let mut e = three_players(411_006);
        inject_permanent_on_battlefield(&mut e, 2, "library_of_leng");
        let thrown = inject_card_into_hand(&mut e, 2, "hill_giant");
        enter(&mut e, card);
        if card == "hollow_marauder" {
            e.apply_scenario_command(0, &opponents(&[1, 2]))
                .expect("targets");
        }
        all_pass(&mut e);
        answer(&mut e, 2, thrown);
        e.apply_scenario_command(0, &concede()).expect("leave");
        answer(&mut e, 2, 0);
        assert_eq!(zone(&e, thrown), Zone::Graveyard, "{card}");
        assert_eq!(asked(&e), None, "{card}");
    }
}
