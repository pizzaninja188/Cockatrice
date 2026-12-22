//! Issue #295: "Draw three cards. You may put a land card from your hand onto the battlefield
//! tapped."
//!
//! Expectations are the printed Oracle text and its ruling. CR 608.2c: the draws finish before the
//! choice. CR 110.2a/110.5b: the land enters under its controller, tapped. CR 305.4: it isn't
//! played. CR 614.12: its own entry replacements still apply.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::{GameEngine, Zone};

const LESSONS: &str = "lessons_from_life";
const EMBRACE: &str = "embrace_the_paradox";
const CARDS: [&str; 2] = [LESSONS, EMBRACE];
/// A modal double-faced card whose front is an instant and whose back is a land.
const LAND_BACK: &str = "khalni_ambush_khalni_territory";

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

/// Replace `player`'s hand and library. Returns the new (hand, library) objects.
fn set_cards(
    e: &mut GameEngine,
    player: usize,
    hand: &[&str],
    library: &[&str],
) -> (Vec<u32>, Vec<u32>) {
    let mut old: Vec<u32> = std::mem::take(&mut e.state.players[player].library).into();
    old.append(&mut e.state.players[player].hand);
    for object in old {
        e.state.objects.remove(&object);
    }
    let hand = hand
        .iter()
        .map(|card| inject_card_into_hand(e, player, card))
        .collect();
    let library = library
        .iter()
        .map(|card| inject_library_card(e, player, card))
        .collect();
    (hand, library)
}

/// Cast `card` from `player`'s hand and resolve it up to its choice.
fn cast(e: &mut GameEngine, player: usize, card: &str) -> (u32, RuledEventBatch) {
    let object = inject_card_into_hand(e, player, card);
    grant_pool(e, player);
    let slot = hand_index_for_card(e, player, card);
    e.apply_scenario_command(player as i32, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    (object, pass_all(e))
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

fn offer(batch: &RuledEventBatch) -> ResolutionChoiceRequired {
    find_resolution_choice(batch).expect("optional land choice")
}

fn selectable(offer: &ResolutionChoiceRequired) -> Vec<u32> {
    assert_eq!(
        offer.candidate_object_ids.len(),
        offer.candidate_selectable.len()
    );
    offer
        .candidate_object_ids
        .iter()
        .zip(&offer.candidate_selectable)
        .filter_map(|(object, selectable)| selectable.then_some(*object))
        .collect()
}

fn choose(e: &mut GameEngine, player: i32, cards: Vec<u32>) -> RuledEventBatch {
    e.apply_scenario_command(player, &submit_resolution_choice(cards))
        .expect("legal choice")
}

fn zone(e: &GameEngine, object: u32) -> Zone {
    e.state.objects[&object].zone
}

fn finished(e: &GameEngine) {
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn a_drawn_land_enters_tapped_after_all_three_draws() {
    for (index, card) in CARDS.into_iter().enumerate() {
        let mut e = engine_for(295_001 + index as u64, &[0, 1]);
        let (hand, library) = set_cards(
            &mut e,
            0,
            &["island", "divination"],
            &["grizzly_bears", "divination", "forest", "swamp"],
        );
        // The one land for the turn is already used.
        e.apply_scenario_command(0, &play_land(0))
            .expect("land for the turn");
        let played = e.state.lands_played_this_turn;
        assert_eq!(played, 1);
        let (spell, batch) = cast(&mut e, 0, card);
        let offer = offer(&batch);
        assert_eq!(offer.choice_kind(), ChoiceKind::HandCards);
        assert_eq!(offer.deciding_player_id, 0);
        assert_eq!((offer.min, offer.max), (0, 1), "{card}: you may put a land");
        assert!(offer.prompt_text.contains("tapped"), "{card}");
        assert_eq!(
            offer.candidate_object_ids,
            [hand[1], library[0], library[1], library[2]],
            "{card}: the hand after exactly three draws"
        );
        assert_eq!(selectable(&offer), [library[2]], "{card}: only the land");
        assert_eq!(e.state.players[0].library, [library[3]]);

        choose(&mut e, 0, vec![library[2]]);
        let land = &e.state.objects[&library[2]];
        assert_eq!(land.zone, Zone::Battlefield, "{card}");
        assert_eq!((land.owner, land.controller), (0, 0));
        assert!(land.tapped, "{card}: onto the battlefield tapped");
        assert!(!e.state.objects[&hand[0]].tapped, "only that land");
        assert_eq!(e.state.lands_played_this_turn, played, "{card}: not played");
        assert_eq!(e.state.players[0].hand, [hand[1], library[0], library[1]]);
        assert_eq!(zone(&e, spell), Zone::Graveyard);
        finished(&e);
    }
}

#[test]
fn declining_or_having_no_land_moves_nothing() {
    for (index, card) in CARDS.into_iter().enumerate() {
        let seed = 295_010 + 10 * index as u64;
        let mut e = engine_for(seed, &[0, 1]);
        let spare = ["divination"; 4];
        let (hand, _) = set_cards(&mut e, 0, &["forest"], &spare);
        let (spell, batch) = cast(&mut e, 0, card);
        assert_eq!(selectable(&offer(&batch)), [hand[0]]);
        let before = e.state.players[0].battlefield.clone();
        choose(&mut e, 0, vec![]);
        assert_eq!(zone(&e, hand[0]), Zone::Hand, "{card}: declined");
        assert_eq!(e.state.players[0].hand.len(), 4);
        assert_eq!(e.state.players[0].battlefield, before);
        assert_eq!(zone(&e, spell), Zone::Graveyard);
        finished(&e);

        // The public bounds are the same, so opponents can't tell that no land was held.
        let mut e = engine_for(seed + 1, &[0, 1]);
        let (hand, _) = set_cards(&mut e, 0, &["grizzly_bears"], &spare);
        let (_, batch) = cast(&mut e, 0, card);
        let no_land = offer(&batch);
        assert_eq!((no_land.min, no_land.max), (0, 1));
        assert!(selectable(&no_land).is_empty(), "{card}");
        assert!(e
            .apply_scenario_command(0, &submit_resolution_choice(vec![hand[0]]))
            .is_err());
        choose(&mut e, 0, vec![]);
        assert_eq!(e.state.players[0].hand.len(), 4);
        finished(&e);

        // An empty hand and library: the choice completes before the failed draws lose the game.
        let mut e = engine_for(seed + 2, &[0, 1]);
        set_cards(&mut e, 0, &[], &[]);
        let (_, batch) = cast(&mut e, 0, card);
        assert!(offer(&batch).candidate_object_ids.is_empty(), "{card}");
        assert!(!e.state.players[0].has_lost, "CR 704.3: not mid-resolution");
        choose(&mut e, 0, vec![]);
        assert!(e.state.players[0].has_lost, "CR 704.5b");
    }
}

#[test]
fn illegal_answers_change_nothing() {
    for (index, card) in CARDS.into_iter().enumerate() {
        let mut e = engine_for(295_030 + index as u64, &[0, 1]);
        let (hand, library) = set_cards(
            &mut e,
            0,
            &["forest", "swamp", "grizzly_bears", LAND_BACK],
            &["divination", "divination", "divination", "forest"],
        );
        let in_graveyard = inject_graveyard_card(&mut e, 0, "forest");
        let theirs = inject_card_into_hand(&mut e, 1, "forest");
        let (_, batch) = cast(&mut e, 0, card);
        assert_eq!(
            selectable(&offer(&batch)),
            [hand[0], hand[1]],
            "{card}: a card with only a land back isn't a land card"
        );
        // Fixture: the Forest left and came back, so it is a new object (CR 400.7).
        *e.state.zone_change_generation.entry(hand[0]).or_default() += 2;
        let before = format!("{:?}", e.state);
        for (player, answer) in [
            (0, vec![hand[0]]),
            (0, vec![hand[2]]),
            (0, vec![hand[3]]),
            (0, vec![in_graveyard]),
            (0, vec![library[3]]),
            (0, vec![theirs]),
            (0, vec![hand[1], hand[1]]),
            (0, vec![hand[1], hand[2]]),
            (1, vec![hand[1]]),
            (1, vec![]),
        ] {
            assert!(
                e.apply_scenario_command(player, &submit_resolution_choice(answer.clone()))
                    .is_err(),
                "{card}: P{player} {answer:?}"
            );
            assert_eq!(format!("{:?}", e.state), before, "{card}: {answer:?}");
        }
        choose(&mut e, 0, vec![hand[1]]);
        assert_eq!(zone(&e, hand[1]), Zone::Battlefield);
        assert!(e.state.objects[&hand[1]].tapped);
        finished(&e);
        assert!(
            e.apply_scenario_command(0, &submit_resolution_choice(vec![hand[1]]))
                .is_err(),
            "{card}: no second land"
        );
    }
}

#[test]
fn entry_replacements_still_apply_but_the_land_stays_tapped() {
    for (index, card) in CARDS.into_iter().enumerate() {
        for (offset, decision, life) in [
            (0, ResolutionChoiceDecision::SelectBranch, 18),
            (1, ResolutionChoiceDecision::Decline, 20),
        ] {
            let mut e = engine_for(295_040 + 2 * index as u64 + offset, &[0, 1]);
            let (hand, _) = set_cards(&mut e, 0, &["watery_grave"], &["divination"; 4]);
            cast(&mut e, 0, card);
            let batch = choose(&mut e, 0, vec![hand[0]]);
            assert_eq!(offer(&batch).resolution_branches.len(), 1, "pay 2 life");
            assert_eq!(zone(&e, hand[0]), Zone::Hand, "CR 614.12a: chosen first");
            e.apply_scenario_command(0, &submit_resolution_decision(decision))
                .expect("life payment choice");
            assert_eq!(e.state.players[0].life, life, "{card}: {decision:?}");
            assert_eq!(zone(&e, hand[0]), Zone::Battlefield);
            assert!(e.state.objects[&hand[0]].tapped, "{card}: {decision:?}");
            finished(&e);
        }
    }
}

#[test]
fn enters_and_landfall_abilities_trigger_after_the_spell() {
    for (index, card) in CARDS.into_iter().enumerate() {
        let mut e = engine_for(295_050 + 2 * index as u64, &[0, 1]);
        inject_permanent_on_battlefield(&mut e, 0, "tatyova,_benthic_druid");
        let (hand, library) = set_cards(&mut e, 0, &["forest"], &["divination"; 5]);
        let (spell, _) = cast(&mut e, 0, card);
        choose(&mut e, 0, vec![hand[0]]);
        assert_eq!(zone(&e, spell), Zone::Graveyard, "{card}: finished first");
        assert_eq!(e.state.stack.len(), 1, "{card}: one landfall trigger");
        assert_eq!(
            (e.state.players[0].life, e.state.players[0].hand.len()),
            (20, 3)
        );
        pass_all(&mut e);
        assert_eq!(
            (e.state.players[0].life, e.state.players[0].hand.len()),
            (21, 4)
        );
        assert_eq!(e.state.players[0].library, [library[4]]);
        finished(&e);

        // Simic Growth Chamber's own enters ability returns a land, here itself.
        let mut e = engine_for(295_051 + 2 * index as u64, &[0, 1]);
        let (hand, _) = set_cards(&mut e, 0, &["simic_growth_chamber"], &["divination"; 4]);
        cast(&mut e, 0, card);
        choose(&mut e, 0, vec![hand[0]]);
        assert_eq!(zone(&e, hand[0]), Zone::Battlefield);
        assert!(e.state.objects[&hand[0]].tapped);
        assert_eq!(e.state.stack.len(), 1, "{card}: one enters trigger");
        pass_all(&mut e);
        if e.state.pending_resolution.is_some() {
            choose(&mut e, 0, vec![hand[0]]);
        }
        assert_eq!(zone(&e, hand[0]), Zone::Hand, "{card}");
        finished(&e);
    }
}

#[test]
fn another_player_puts_a_land_under_their_own_control() {
    let mut e = engine_for(295_060, &[0, 1, 2]);
    let (mine, _) = set_cards(&mut e, 0, &["forest"], &["divination"; 4]);
    let (theirs, _) = set_cards(&mut e, 1, &["swamp"], &["divination"; 4]);
    e.apply_scenario_command(0, &pass()).expect("pass to P1");
    let (_, batch) = cast(&mut e, 1, EMBRACE);
    let offer = offer(&batch);
    assert_eq!(
        offer.deciding_player_id, 1,
        "the spell's controller chooses"
    );
    assert_eq!(selectable(&offer), [theirs[0]]);
    for player in [0, 2] {
        assert!(e
            .apply_scenario_command(player, &submit_resolution_choice(vec![theirs[0]]))
            .is_err());
    }
    let batch = choose(&mut e, 1, vec![theirs[0]]);
    let land = &e.state.objects[&theirs[0]];
    assert_eq!(
        (land.zone, land.controller, land.tapped),
        (Zone::Battlefield, 1, true)
    );
    assert!(e.state.players[1].battlefield.contains(&theirs[0]));
    assert!(batch.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::PermanentMoved(moved)) if moved.object_id == theirs[0]
    )));
    assert_eq!(zone(&e, mine[0]), Zone::Hand);
    finished(&e);
}

#[test]
fn the_choosing_player_can_leave_the_game() {
    for (index, card) in CARDS.into_iter().enumerate() {
        let mut e = engine_for(295_070 + index as u64, &[0, 1, 2]);
        let before = e.state.players[1].battlefield.clone();
        set_cards(&mut e, 0, &["forest"], &["divination"; 4]);
        cast(&mut e, 0, card);
        assert!(e.state.pending_resolution.is_some());
        e.apply_scenario_command(0, &concede()).expect("concede");
        finished(&e);
        assert_eq!(e.state.players[1].battlefield, before);
        assert_eq!(e.state.players.iter().filter(|p| !p.has_lost).count(), 2);
    }
}
