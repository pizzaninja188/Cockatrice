//! Issue #293: a choice among the cards one mill put somewhere, and "If you don't".
//!
//! Expectations are the printed Oracle text. CR 701.17a-c: a mill moves what the library holds and
//! a milled card is found in whichever public zone it reached. CR 118.12: "If you don't" checks
//! whether the player chose to do it, regardless of what events actually occurred. CR 400.7: the
//! counter goes only on the creature that entered.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;

const HORSE: &str = "ostrich-horse";
const WAYFARER: &str = "ainok_wayfarer";
const BIRD: &str = "most_decrepit_old_bird_speak_secrets";

fn engine_for(seed: u64, players: &[i32]) -> GameEngine {
    let decks = Some(players.iter().map(|_| deck_with("island", &[])).collect());
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn engine(seed: u64) -> GameEngine {
    engine_for(seed, &[0, 1])
}

/// Player 0's whole library, top first.
fn set_library(e: &mut GameEngine, cards: &[&str]) -> Vec<u32> {
    let old = std::mem::take(&mut e.state.players[0].library);
    for object in old {
        e.state.objects.remove(&object);
    }
    cards
        .iter()
        .map(|card| inject_library_card(e, 0, card))
        .collect()
}

/// Cast `card` (face `face`) from player 0's hand and resolve only that spell.
fn cast_face(e: &mut GameEngine, card: &str, face: u32) -> (u32, RuledEventBatch) {
    let object = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell_face(slot, vec![], face))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    let batch = pass_all(e);
    (object, batch)
}

/// Everyone passes until the top stack object resolves or asks for a choice.
fn pass_all(e: &mut GameEngine) -> RuledEventBatch {
    let top = e.state.stack.last().expect("a stack object").id;
    loop {
        let player = e.state.priority_player_id();
        let batch = e.apply_scenario_command(player, &pass()).expect("pass");
        let waiting = e.state.stack.iter().any(|item| item.id == top);
        if !waiting || e.state.pending_resolution.is_some() {
            return batch;
        }
    }
}

/// The creature enters and its trigger starts to resolve.
fn enter(e: &mut GameEngine, card: &str) -> (u32, RuledEventBatch) {
    let (creature, _) = cast_face(e, card, 0);
    assert_eq!(zone(e, creature), Zone::Battlefield);
    assert_eq!(e.state.stack.len(), 1, "one enters trigger");
    let batch = pass_all(e);
    (creature, batch)
}

fn choose(e: &mut GameEngine, cards: Vec<u32>) {
    e.apply_scenario_command(0, &submit_resolution_choice(cards))
        .expect("legal choice");
}

fn zone(e: &GameEngine, object: u32) -> Zone {
    e.state.objects[&object].zone
}

fn plus_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn finished(e: &GameEngine) {
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn taking_a_milled_land_puts_no_counter() {
    for (seed, card) in [(293_001, HORSE), (293_002, WAYFARER)] {
        let mut e = engine(seed);
        let old_land = inject_graveyard_card(&mut e, 0, "forest");
        let milled = set_library(
            &mut e,
            &["forest", "grizzly_bears", "mountain", "swamp", "island"],
        );
        let (creature, batch) = enter(&mut e, card);
        let offer = find_resolution_choice(&batch).expect("land choice");
        assert_eq!(offer.deciding_player_id, 0);
        assert_eq!((offer.min, offer.max), (0, 1), "you may");
        assert_eq!(
            offer.candidate_object_ids,
            [milled[0], milled[2]],
            "{card}: only lands milled this way, not land {old_land} or the next library card"
        );
        assert_eq!(e.state.players[0].library.len(), 2, "exactly three milled");
        assert_eq!(plus_counters(&e, creature), 0, "not before the choice");
        choose(&mut e, vec![milled[2]]);
        assert_eq!(zone(&e, milled[2]), Zone::Hand);
        assert!(e.state.players[0].hand.contains(&milled[2]));
        for rest in [milled[0], milled[1]] {
            assert_eq!(zone(&e, rest), Zone::Graveyard);
        }
        assert_eq!(plus_counters(&e, creature), 0, "{card}");
        finished(&e);
    }
}

#[test]
fn declining_the_land_puts_one_counter() {
    for (seed, card, power) in [(293_003, HORSE, 3), (293_004, WAYFARER, 1)] {
        let mut e = engine(seed);
        let milled = set_library(&mut e, &["forest", "forest", "mountain", "swamp"]);
        let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let (creature, _) = enter(&mut e, card);
        choose(&mut e, vec![]);
        for land in &milled[..3] {
            assert_eq!(zone(&e, *land), Zone::Graveyard);
        }
        assert_eq!(plus_counters(&e, creature), 1, "{card}");
        assert_eq!(e.effective_power(creature), Some(power + 1));
        assert_eq!(plus_counters(&e, bystander), 0);
        finished(&e);
    }
}

#[test]
fn no_milled_land_puts_the_counter_without_asking() {
    // Lands elsewhere do not count: only cards milled this way do.
    let libraries: [&[&str]; 4] = [
        &["grizzly_bears", "lightning_bolt", "divination", "forest"],
        &["grizzly_bears", "lightning_bolt"],
        &["grizzly_bears"],
        &[],
    ];
    for (index, library) in libraries.into_iter().enumerate() {
        let mut e = engine(293_010 + index as u64);
        inject_graveyard_card(&mut e, 0, "forest");
        set_library(&mut e, library);
        let (creature, batch) = enter(&mut e, HORSE);
        assert!(find_resolution_choice(&batch).is_none(), "{library:?}");
        assert_eq!(plus_counters(&e, creature), 1, "{library:?}");
        assert!(!e.state.players[0].has_lost, "a mill is not a draw");
        finished(&e);
    }
}

#[test]
fn a_short_library_still_offers_its_land() {
    let mut e = engine(293_020);
    let milled = set_library(&mut e, &["divination", "forest"]);
    let (creature, batch) = enter(&mut e, WAYFARER);
    let offer = find_resolution_choice(&batch).expect("land choice");
    assert_eq!(offer.candidate_object_ids, [milled[1]]);
    choose(&mut e, vec![milled[1]]);
    assert_eq!(zone(&e, milled[1]), Zone::Hand);
    assert_eq!(plus_counters(&e, creature), 0);
    finished(&e);
}

#[test]
fn illegal_answers_change_nothing() {
    let mut e = engine(293_021);
    let old_land = inject_graveyard_card(&mut e, 0, "forest");
    let milled = set_library(&mut e, &["forest", "grizzly_bears", "mountain", "swamp"]);
    let (creature, _) = enter(&mut e, HORSE);
    let prompt = e
        .state
        .pending_resolution
        .as_ref()
        .unwrap()
        .resolution_prompt_id
        .get();
    let answer = |id: u64, cards: Vec<u32>| rv1::RuledCommand {
        cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
            rv1::SubmitResolutionChoice {
                resolution_prompt_id: id,
                chosen_object_ids: cards,
                ..Default::default()
            },
        )),
    };
    let before = format!("{:?}", e.state);
    for (player, command, why) in [
        (0, answer(prompt, vec![milled[1]]), "a milled nonland"),
        (0, answer(prompt, vec![old_land]), "a land not milled now"),
        (0, answer(prompt, vec![milled[3]]), "a land in the library"),
        (0, answer(prompt, vec![milled[0], milled[2]]), "two lands"),
        (1, answer(prompt, vec![milled[0]]), "another player"),
        (0, answer(prompt + 1, vec![milled[0]]), "an unknown prompt"),
        (0, answer(0, vec![]), "a missing prompt"),
    ] {
        assert!(e.apply_command(player, &command).is_err(), "{why}");
        assert_eq!(format!("{:?}", e.state), before, "{why}");
    }
    let take = answer(prompt, vec![milled[0]]);
    e.apply_command(0, &take).expect("the legal answer");
    assert_eq!(zone(&e, milled[0]), Zone::Hand);
    assert_eq!(plus_counters(&e, creature), 0);
    let done = format!("{:?}", e.state);
    assert!(e.apply_command(0, &take).is_err(), "answered twice");
    assert!(e.apply_command(0, &answer(prompt, vec![])).is_err());
    assert_eq!(format!("{:?}", e.state), done);
}

#[test]
fn a_land_that_left_and_returned_is_not_the_milled_card() {
    let mut e = engine(293_022);
    let milled = set_library(&mut e, &["forest", "grizzly_bears", "mountain", "swamp"]);
    let (creature, _) = enter(&mut e, HORSE);
    // Fixture: the offered forest is now a new object (CR 400.7).
    *e.state.zone_change_generation.entry(milled[0]).or_default() += 2;
    assert!(e
        .apply_scenario_command(0, &submit_resolution_choice(vec![milled[0]]))
        .is_err());
    assert_eq!(zone(&e, milled[0]), Zone::Graveyard);
    choose(&mut e, vec![milled[2]]);
    assert_eq!(zone(&e, milled[2]), Zone::Hand);
    assert_eq!(plus_counters(&e, creature), 0);
}

#[test]
fn cards_milled_into_exile_can_still_be_taken() {
    for (seed, take) in [(293_023, true), (293_024, false)] {
        let mut e = engine(seed);
        inject_permanent_on_battlefield(&mut e, 0, "rest_in_peace");
        let milled = set_library(&mut e, &["forest", "grizzly_bears", "mountain", "swamp"]);
        let (creature, batch) = enter(&mut e, HORSE);
        assert_eq!(zone(&e, milled[0]), Zone::Exile);
        let offer = find_resolution_choice(&batch).expect("CR 701.17c finds them in exile");
        assert_eq!(offer.candidate_object_ids, [milled[0], milled[2]]);
        choose(&mut e, if take { vec![milled[0]] } else { vec![] });
        let expected = if take { Zone::Hand } else { Zone::Exile };
        assert_eq!(zone(&e, milled[0]), expected);
        assert_eq!(plus_counters(&e, creature), u32::from(!take));
        finished(&e);
    }
}

#[test]
fn choosing_a_commander_that_goes_to_the_command_zone_still_counts() {
    // CR 903.9b replaces the move; CR 118.12 looks only at the choice.
    for (seed, branch, expected) in [(293_025, 0, Zone::Command), (293_026, 1, Zone::Hand)] {
        let mut e = engine(seed);
        let milled = set_library(&mut e, &["forest", "grizzly_bears", "divination", "swamp"]);
        e.state.players[0]
            .declared_commander_object_ids
            .push(milled[0]);
        let (creature, _) = enter(&mut e, HORSE);
        choose(&mut e, vec![milled[0]]);
        assert_eq!(plus_counters(&e, creature), 0);
        e.apply_scenario_command(
            0,
            &rv1::RuledCommand {
                cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                    rv1::SubmitResolutionChoice {
                        decision: rv1::ResolutionChoiceDecision::SelectBranch as i32,
                        selected_branch_index: branch,
                        ..Default::default()
                    },
                )),
            },
        )
        .expect("the owner places the commander");
        assert_eq!(zone(&e, milled[0]), expected);
        assert_eq!(plus_counters(&e, creature), 0);
        finished(&e);
    }
}

#[test]
fn the_counter_never_reaches_a_later_incarnation() {
    for (seed, returns) in [(293_027, false), (293_028, true)] {
        let mut e = engine(seed);
        let milled = set_library(&mut e, &["forest", "grizzly_bears", "mountain", "swamp"]);
        let (creature, _) = cast_face(&mut e, HORSE, 0);
        // Fixture: the creature leaves (and maybe comes back) while its trigger is on the stack.
        e.state.players[0].battlefield.retain(|id| *id != creature);
        *e.state.zone_change_generation.entry(creature).or_default() += 1;
        if returns {
            e.state.players[0].battlefield.push(creature);
            *e.state.zone_change_generation.entry(creature).or_default() += 1;
        } else {
            e.state.players[0].graveyard.push(creature);
            e.state.objects.get_mut(&creature).unwrap().zone = Zone::Graveyard;
        }
        pass_all(&mut e);
        assert_eq!(
            zone(&e, milled[0]),
            Zone::Graveyard,
            "the mill still happens"
        );
        choose(&mut e, vec![]);
        assert_eq!(plus_counters(&e, creature), 0);
        finished(&e);
    }
}

#[test]
fn each_trigger_reads_its_own_mill_and_choice() {
    let mut e = engine_for(293_029, &[0, 1, 2]);
    let before: Vec<_> = [1, 2]
        .map(|player| e.state.players[player].library.clone())
        .into();
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let milled = set_library(
        &mut e,
        &[
            "forest",
            "divination",
            "divination",
            "mountain",
            "divination",
            "divination",
            "swamp",
        ],
    );
    let (first, _) = enter(&mut e, HORSE);
    choose(&mut e, vec![milled[0]]);
    let (second, batch) = enter(&mut e, WAYFARER);
    let offer = find_resolution_choice(&batch).expect("second choice");
    assert_eq!(offer.candidate_object_ids, [milled[3]]);
    assert_eq!(offer.deciding_player_id, 0);
    choose(&mut e, vec![]);
    assert_eq!(plus_counters(&e, first), 0);
    assert_eq!(plus_counters(&e, second), 1);
    assert_eq!(plus_counters(&e, other), 0);
    for (player, library) in [1, 2].into_iter().zip(before) {
        assert_eq!(e.state.players[player].library, library, "player {player}");
        assert!(e.state.players[player].graveyard.is_empty());
    }
    finished(&e);
}

#[test]
fn the_choosing_player_can_leave_the_game() {
    let mut e = engine_for(293_030, &[0, 1, 2]);
    set_library(&mut e, &["forest", "divination", "divination", "mountain"]);
    let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    enter(&mut e, HORSE);
    assert!(e.state.pending_resolution.is_some());
    e.apply_scenario_command(0, &concede()).expect("concede");
    finished(&e);
    assert_eq!(plus_counters(&e, bystander), 0);
    assert_eq!(e.state.players.iter().filter(|p| !p.has_lost).count(), 2);
}

#[test]
fn speak_secrets_must_take_a_milled_instant_or_sorcery() {
    let mut e = engine(293_040);
    inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let milled = set_library(
        &mut e,
        &["divination", BIRD, "forest", "lightning_bolt", "divination"],
    );
    let (card, batch) = cast_face(&mut e, BIRD, 1);
    let offer = find_resolution_choice(&batch).expect("card choice");
    assert_eq!((offer.min, offer.max), (1, 1), "not \"you may\"");
    assert_eq!(
        offer.candidate_object_ids,
        [milled[0], milled[3]],
        "an adventurer creature card is not a sorcery card in the graveyard"
    );
    assert!(e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .is_err());
    choose(&mut e, vec![milled[3]]);
    assert_eq!(zone(&e, milled[3]), Zone::Hand);
    for rest in [milled[0], milled[1], milled[2]] {
        assert_eq!(zone(&e, rest), Zone::Graveyard);
    }
    assert_eq!(zone(&e, milled[4]), Zone::Library, "exactly four milled");
    assert_eq!(zone(&e, card), Zone::Exile, "on an adventure");
    assert!(e.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .any(|action| action.object_id == card && action.card_name == "Most Decrepit Old Bird"));
    finished(&e);
}

#[test]
fn speak_secrets_with_nothing_to_take_only_mills() {
    for (seed, library) in [
        (293_041, &["forest", BIRD, "grizzly_bears"][..]),
        (293_042, &[][..]),
    ] {
        let mut e = engine(seed);
        let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
        let milled = set_library(&mut e, library);
        let (card, batch) = cast_face(&mut e, BIRD, 1);
        assert!(find_resolution_choice(&batch).is_none());
        assert_eq!(zone(&e, bolt), Zone::Graveyard);
        for object in milled {
            assert_eq!(zone(&e, object), Zone::Graveyard);
        }
        assert_eq!(zone(&e, card), Zone::Exile);
        finished(&e);
    }
}

#[test]
fn most_decrepit_old_bird_grows_at_seven_cards_in_your_graveyard() {
    let mut e = engine(293_043);
    let (bird, _) = cast_face(&mut e, BIRD, 0);
    for _ in 0..9 {
        inject_graveyard_card(&mut e, 1, "forest");
    }
    for count in 1..=8 {
        inject_graveyard_card(&mut e, 0, "forest");
        e.initial_response_batch();
        let expected = if count >= 7 { 2 } else { 1 };
        let value = e.characteristics(bird).expect("on the battlefield");
        assert_eq!(
            (value.power, value.toughness),
            (Some(expected), Some(expected)),
            "{count} cards"
        );
    }
    let last = e.state.players[0].graveyard.split_off(6);
    for object in last {
        e.state.objects.get_mut(&object).unwrap().zone = Zone::Exile;
        e.state.players[0].exile.push(object);
    }
    e.initial_response_batch();
    assert_eq!(e.characteristics(bird).unwrap().power, Some(1));
}
