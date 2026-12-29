//! Issue #405: "each opponent may sacrifice a nonland permanent or discard a card", and later
//! instructions about the players who didn't or can't.
//!
//! Expected values come from the Oracle text of Osseous Sticktwister, Entropic Battlecruiser and
//! Susurian Dirgecraft and the Sticktwister rulings of 2024-09-20: opponents choose in turn order,
//! later opponents know the earlier choices but not the card, and then everything happens at once
//! (CR 101.4). Damage uses the source's power as the ability resolves or its last known power.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_card_model::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ruled_event::Ev, ChoiceKind, DeclareAttackers, ResolutionChoiceDecision,
    SubmitResolutionChoice,
};

const SACRIFICE: u32 = 0;
const DISCARD: u32 = 1;
const NEITHER: u32 = 2;

fn branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

/// Three players with empty hands; player 0 is active and has four card types in the graveyard.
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
    for card in ["ornithopter", "forest", "shock"] {
        inject_graveyard_card(&mut e, 0, card);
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

/// Pass to player 0's end step, where Sticktwister's ability is on the stack.
fn to_end_step_trigger(e: &mut GameEngine) {
    for _ in 0..12 {
        if !e.state.stack.is_empty() || e.state.active_player_id() != 0 {
            break;
        }
        all_pass(e);
    }
    assert_eq!(e.state.stack.len(), 1, "the Delirium ability triggered");
}

fn answer(e: &mut GameEngine, player: i32, command: RuledCommand) -> RuledEventBatch {
    let pending = e.state.pending_resolution.as_ref().expect("a choice");
    assert_eq!(pending.deciding_player, player, "turn order");
    e.apply_scenario_command(player, &command)
        .expect("legal answer")
}

fn asked(e: &GameEngine) -> Option<(i32, ChoiceKind)> {
    e.state
        .pending_resolution
        .as_ref()
        .map(|pending| (pending.deciding_player, pending.presentation.choice_kind))
}

fn zone(e: &GameEngine, object: u32) -> Zone {
    e.state.objects[&object].zone
}

fn life(e: &GameEngine) -> Vec<i32> {
    e.state.players.iter().map(|player| player.life).collect()
}

fn settled(e: &GameEngine) {
    assert_eq!(asked(e), None);
    let stack: Vec<_> = e.state.stack.iter().map(|item| &item.card_id).collect();
    assert!(stack.is_empty(), "still on the stack: {stack:?}");
}

fn selectable(batch: &RuledEventBatch) -> Vec<bool> {
    let choice = find_resolution_choice(batch).expect("a published choice");
    choice
        .resolution_branches
        .iter()
        .map(|option| option.selectable)
        .collect()
}

#[test]
fn issue_405_every_choice_is_made_before_anything_moves_and_only_the_refuser_is_damaged() {
    let mut e = three_players(405_001);
    inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let giant = inject_permanent_on_battlefield(&mut e, 1, "hill_giant");
    let land = inject_permanent_on_battlefield(&mut e, 1, "island");
    let kept = inject_card_into_hand(&mut e, 2, "serra_angel");
    let thrown = inject_card_into_hand(&mut e, 2, "shivan_dragon");
    to_end_step_trigger(&mut e);
    let offer = all_pass(&mut e);
    assert_eq!(asked(&e), Some((1, ChoiceKind::ResolutionBranch)));
    assert_eq!(
        selectable(&offer),
        [true, false, true],
        "no card to discard"
    );

    // An unavailable action, another player's answer and a target-style answer change nothing.
    for (player, command) in [
        (1, branch(DISCARD)),
        (1, branch(3)),
        (2, branch(NEITHER)),
        (1, submit_resolution_choice(vec![bears])),
    ] {
        assert!(e.apply_scenario_command(player, &command).is_err());
        assert_eq!(asked(&e), Some((1, ChoiceKind::ResolutionBranch)));
    }
    answer(&mut e, 1, branch(SACRIFICE));
    assert_eq!(asked(&e), Some((1, ChoiceKind::PermanentObjects)));
    for illegal in [vec![land], vec![], vec![bears, giant], vec![kept]] {
        assert!(
            e.apply_scenario_command(1, &submit_resolution_choice(illegal.clone()))
                .is_err(),
            "{illegal:?} of {bears} {giant} {land} {kept}"
        );
    }
    let offer = answer(&mut e, 1, submit_resolution_choice(vec![bears]));
    assert_eq!(zone(&e, bears), Zone::Battlefield, "nothing moves yet");
    assert_eq!(asked(&e), Some((2, ChoiceKind::ResolutionBranch)));
    assert_eq!(selectable(&offer), [false, true, true], "no permanent");

    answer(&mut e, 2, branch(DISCARD));
    assert_eq!(
        asked(&e),
        Some((2, ChoiceKind::HandCards)),
        "a private choice"
    );
    assert!(e
        .apply_scenario_command(2, &submit_resolution_choice(vec![giant]))
        .is_err());
    assert_eq!(zone(&e, bears), Zone::Battlefield);
    answer(&mut e, 2, submit_resolution_choice(vec![thrown]));
    settled(&e);
    assert_eq!(
        [bears, giant, land, kept, thrown].map(|object| zone(&e, object)),
        [
            Zone::Graveyard,
            Zone::Battlefield,
            Zone::Battlefield,
            Zone::Hand,
            Zone::Graveyard
        ]
    );
    assert_eq!(life(&e), [20, 20, 20], "both opponents acted");
}

#[test]
fn issue_405_refusing_or_having_nothing_costs_the_sources_power_with_lifelink() {
    let mut e = three_players(405_002);
    let source = inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
    e.state
        .objects
        .get_mut(&source)
        .expect("source")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    inject_card_into_hand(&mut e, 1, "grizzly_bears");
    // Player 2 controls only a land and has no hand, so they are never asked.
    inject_permanent_on_battlefield(&mut e, 2, "forest");
    to_end_step_trigger(&mut e);
    all_pass(&mut e);
    answer(&mut e, 1, branch(NEITHER));
    settled(&e);
    assert_eq!(life(&e), [26, 17, 17], "3 damage to each, and lifelink");
}

#[test]
fn issue_405_a_later_opponent_learns_the_action_but_not_the_card() {
    let mut e = three_players(405_003);
    inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
    let secret = inject_card_into_hand(&mut e, 1, "serra_angel");
    inject_card_into_hand(&mut e, 1, "hill_giant");
    inject_card_into_hand(&mut e, 2, "forest");
    to_end_step_trigger(&mut e);
    all_pass(&mut e);
    let chosen = answer(&mut e, 1, branch(DISCARD));
    assert!(format!("{chosen:?}").contains("P1 chooses to discard a card."));
    let next = answer(&mut e, 1, submit_resolution_choice(vec![secret]));
    let shown = find_resolution_choice(&next).expect("player 2's choice");
    assert_eq!(shown.deciding_player_id, 2);
    assert!(!format!("{shown:?}").contains("Serra Angel"));
    for event in &next.events {
        if let Some(Ev::Log(log)) = &event.ev {
            assert!(!format!("{log:?}").contains("Serra Angel"));
        }
    }
    assert_eq!(zone(&e, secret), Zone::Hand);
    answer(&mut e, 2, branch(NEITHER));
    settled(&e);
    assert_eq!(zone(&e, secret), Zone::Graveyard);
    assert_eq!(life(&e), [22, 20, 18]);
}

#[test]
fn issue_405_delirium_is_checked_again_and_a_departed_source_uses_its_last_power() {
    for lose_delirium in [true, false] {
        let mut e = three_players(405_004);
        let source = inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
        e.state
            .objects
            .get_mut(&source)
            .expect("source")
            .set_counter(CounterKind::PlusOnePlusOne, 2);
        to_end_step_trigger(&mut e);
        inject_card_into_hand(&mut e, 0, "murder");
        grant_pool(&mut e, 0);
        let slot = hand_index_for_card(&e, 0, "murder");
        e.apply_scenario_command(0, &cast_spell(slot, target_object(source)))
            .expect("respond with Murder");
        all_pass(&mut e);
        assert_eq!(zone(&e, source), Zone::Graveyard);
        if lose_delirium {
            for object in std::mem::take(&mut e.state.players[0].graveyard) {
                e.state.objects.get_mut(&object).expect("card").zone = Zone::Exile;
                e.state.players[0].exile.push(object);
            }
        }
        all_pass(&mut e);
        settled(&e);
        let expected = if lose_delirium {
            [20, 20, 20]
        } else {
            [28, 16, 16]
        };
        assert_eq!(life(&e), expected);
    }
}

/// CR 404.3: player 2 owns both cards that reach their graveyard in one event, one of them
/// sacrificed by player 1.
#[test]
fn issue_405_one_owner_orders_a_sacrificed_and_a_discarded_card_from_the_same_event() {
    let mut e = three_players(405_005);
    inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
    let borrowed = inject_creature_under_foreign_control(&mut e, 2, 1, "hill_giant");
    let thrown = inject_card_into_hand(&mut e, 2, "serra_angel");
    to_end_step_trigger(&mut e);
    all_pass(&mut e);
    answer(&mut e, 1, branch(SACRIFICE));
    answer(&mut e, 2, branch(DISCARD));
    let pending = e.state.pending_resolution.as_ref().expect("an order");
    assert_eq!(pending.deciding_player, 2);
    let mut offered = pending.presentation.candidates.clone();
    offered.sort_unstable();
    let mut both = vec![borrowed, thrown];
    both.sort_unstable();
    assert_eq!(offered, both);
    answer(&mut e, 2, submit_resolution_choice(vec![thrown, borrowed]));
    settled(&e);
    let graveyard = &e.state.players[2].graveyard;
    assert!(graveyard.contains(&thrown) && graveyard.contains(&borrowed));
    assert_eq!(life(&e), [20, 20, 20]);
}

/// CR 603.10a: discarding is not among the events whose triggers look back, so Megrim must still be
/// on the battlefield after the event.
#[test]
fn issue_405_a_discard_watcher_sacrificed_in_the_same_event_does_not_trigger() {
    for sacrificed in [true, false] {
        let mut e = three_players(405_006);
        inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
        inject_permanent_on_battlefield(&mut e, 1, "megrim");
        let ornithopter = inject_permanent_on_battlefield(&mut e, 1, "ornithopter");
        let megrim = battlefield_object_for_card(&e, 1, "megrim");
        inject_card_into_hand(&mut e, 2, "serra_angel");
        to_end_step_trigger(&mut e);
        all_pass(&mut e);
        answer(&mut e, 1, branch(SACRIFICE));
        let chosen = if sacrificed { megrim } else { ornithopter };
        answer(&mut e, 1, submit_resolution_choice(vec![chosen]));
        answer(&mut e, 2, branch(DISCARD));
        let waiting: Vec<_> = e.state.stack.iter().map(|item| &item.card_id).collect();
        assert_eq!(waiting.len(), usize::from(!sacrificed), "{waiting:?}");
        if !sacrificed {
            all_pass(&mut e);
        }
        settled(&e);
        assert_eq!(life(&e), [20, 20, if sacrificed { 20 } else { 18 }]);
    }
}

/// A discard put on top of the library is still a discard, and the sacrifice waits for it.
#[test]
fn issue_405_library_of_leng_still_counts_as_discarding() {
    let mut e = three_players(405_007);
    inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_permanent_on_battlefield(&mut e, 2, "library_of_leng");
    let thrown = inject_card_into_hand(&mut e, 2, "serra_angel");
    to_end_step_trigger(&mut e);
    all_pass(&mut e);
    answer(&mut e, 1, branch(SACRIFICE));
    answer(&mut e, 2, branch(DISCARD));
    assert_eq!(asked(&e), Some((2, ChoiceKind::PrivateReplacement)));
    assert_eq!(zone(&e, bears), Zone::Battlefield, "one event");
    answer(&mut e, 2, submit_resolution_choice(vec![1]));
    settled(&e);
    assert_eq!(zone(&e, bears), Zone::Graveyard);
    assert_eq!(e.state.players[2].library.front(), Some(&thrown));
    assert_eq!(life(&e), [20, 20, 20]);
}

/// CR 800.4a: departures at each prompt leave the remaining players' choices standing.
#[test]
fn issue_405_departures_keep_the_other_players_choices() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum At {
        Action,
        Hand,
        Leng,
    }
    for (at, leaver) in [
        (At::Action, 0),
        (At::Action, 1),
        (At::Action, 2),
        (At::Hand, 0),
        (At::Hand, 1),
        (At::Hand, 2),
        (At::Leng, 0),
        (At::Leng, 1),
        (At::Leng, 2),
    ] {
        let mut e = three_players(405_008);
        inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
        let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
        let thrown = inject_card_into_hand(&mut e, 2, "serra_angel");
        inject_card_into_hand(&mut e, 2, "hill_giant");
        inject_permanent_on_battlefield(&mut e, 2, "library_of_leng");
        to_end_step_trigger(&mut e);
        all_pass(&mut e);
        answer(&mut e, 1, branch(SACRIFICE));
        if at != At::Action {
            answer(&mut e, 2, branch(DISCARD));
        }
        if at == At::Leng {
            answer(&mut e, 2, submit_resolution_choice(vec![thrown]));
        }
        e.apply_scenario_command(leaver, &concede())
            .expect("a player may leave at any time");
        if leaver != 2 {
            if at == At::Action {
                answer(&mut e, 2, branch(DISCARD));
            }
            if at != At::Leng {
                answer(&mut e, 2, submit_resolution_choice(vec![thrown]));
            }
            answer(&mut e, 2, submit_resolution_choice(vec![0]));
            assert_eq!(zone(&e, thrown), Zone::Graveyard, "{at:?} {leaver}");
        }
        if leaver != 1 {
            assert_eq!(zone(&e, bears), Zone::Graveyard, "{at:?} {leaver}");
        }
        settled(&e);
        for player in 1..3 {
            if player != leaver as usize {
                assert_eq!(e.state.players[player].life, 20, "{at:?} {leaver}");
            }
        }
    }
}

/// The owner of an accepted permanent leaves and takes it along: its chooser then sacrificed
/// nothing (CR 800.4a), so Sticktwister damages them.
#[test]
fn issue_405_an_accepted_permanent_that_leaves_with_its_owner_was_not_sacrificed() {
    let mut e = three_players(405_009);
    inject_permanent_on_battlefield(&mut e, 0, "osseous_sticktwister");
    inject_creature_under_foreign_control(&mut e, 2, 1, "hill_giant");
    inject_card_into_hand(&mut e, 2, "serra_angel");
    to_end_step_trigger(&mut e);
    all_pass(&mut e);
    answer(&mut e, 1, branch(SACRIFICE));
    e.apply_scenario_command(2, &concede()).expect("leave");
    settled(&e);
    assert_eq!(life(&e)[..2], [22, 18]);
}

fn charged_battlecruiser(e: &mut GameEngine, charge: u32) -> u32 {
    inject_card_into_hand(e, 0, "entropic_battlecruiser");
    let cruiser = move_ready_to_battlefield(e, 0, "entropic_battlecruiser");
    e.state
        .objects
        .get_mut(&cruiser)
        .expect("cruiser")
        .set_counter(CounterKind::Charge, charge);
    cruiser
}

fn attack_player_two(e: &mut GameEngine, cruiser: u32) {
    e.state.turn_step = tricerules_core::TurnStep::DeclareAttackers;
    let assignment = e.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .iter()
        .find(|edge| edge.attacker_object_id == cruiser && edge.defending_player_id == 2)
        .cloned()
        .expect("the creature can attack");
    let declaration = RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
            assignments: vec![assignment],
        })),
    };
    e.apply_scenario_command(0, &declaration).expect("attack");
}

/// "Each opponent discards a card. Each opponent who can't loses 3 life." The 1+ ability triggers
/// separately for the opponent who did discard, so both end up losing 3.
#[test]
fn issue_405_battlecruiser_attack_punishes_only_an_empty_hand_and_then_each_discard() {
    let mut e = three_players(405_010);
    let cruiser = charged_battlecruiser(&mut e, 8);
    let first = inject_card_into_hand(&mut e, 2, "serra_angel");
    let second = inject_card_into_hand(&mut e, 2, "hill_giant");
    attack_player_two(&mut e, cruiser);
    assert_eq!(e.state.stack.len(), 1);
    all_pass(&mut e);
    answer(&mut e, 2, submit_resolution_choice(vec![first]));
    assert_eq!(life(&e), [20, 17, 20], "player 1 could not discard");
    assert_eq!(zone(&e, first), Zone::Graveyard);
    assert_eq!(zone(&e, second), Zone::Hand);
    assert_eq!(e.state.stack.len(), 1, "the 1+ ability for player 2");
    all_pass(&mut e);
    settled(&e);
    assert_eq!(life(&e), [20, 17, 17]);
}

/// The attack ability belongs to the 8+ level, so another animation does not provide it.
#[test]
fn issue_405_battlecruiser_animated_below_eight_has_no_attack_trigger() {
    for (charge, triggers) in [(7, 0), (8, 1)] {
        let mut e = three_players(405_013);
        let cruiser = charged_battlecruiser(&mut e, charge);
        inject_card_into_hand(&mut e, 0, "zoetic_glyph");
        grant_pool(&mut e, 0);
        let slot = hand_index_for_card(&e, 0, "zoetic_glyph");
        e.apply_scenario_command(0, &cast_spell(slot, target_object(cruiser)))
            .expect("enchant the artifact");
        all_pass(&mut e);
        attack_player_two(&mut e, cruiser);
        assert_eq!(e.state.stack.len(), triggers, "{charge} charge counters");
    }
}

#[test]
fn issue_405_battlecruiser_discard_trigger_needs_a_charge_counter() {
    for (charge, expected) in [(0, 20), (1, 17)] {
        let mut e = three_players(405_011);
        charged_battlecruiser(&mut e, charge);
        let card = inject_card_into_hand(&mut e, 1, "forest");
        inject_card_into_hand(&mut e, 0, "burglar_rat");
        grant_pool(&mut e, 0);
        let slot = hand_index_for_card(&e, 0, "burglar_rat");
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast Burglar Rat");
        all_pass(&mut e);
        all_pass(&mut e);
        answer(&mut e, 1, submit_resolution_choice(vec![card]));
        if charge > 0 {
            all_pass(&mut e);
        }
        settled(&e);
        assert_eq!(life(&e), [20, expected, 20], "player 2 had no card");
    }
}
