//! Actual-card scenarios for the queue-v151 ETB library-reorder cohort.
//!
//! Sage Aven, Sage Owl and Spire Owl each print flying plus one enters-the-battlefield trigger:
//! look at the top four cards of your library, then put them back in any order. Expectations are
//! printed Oracle values.
//!
//! CR 603.6a (entry trigger), 702.9a-b (flying), 701.20e (look privately at the top cards),
//! 401.4 (library order) and 609.3 (a short library is looked at as far as possible). No card has a
//! pinned ruling.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ChoiceKind, ResolutionChoiceRequired};

struct OwlCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
}

const fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cases() -> [OwlCase; 3] {
    [
        OwlCase {
            id: "sage_aven",
            mana: gift(0, 1, 0, 0, 0, 3),
            power: 1,
            toughness: 3,
        },
        OwlCase {
            id: "sage_owl",
            mana: gift(0, 1, 0, 0, 0, 1),
            power: 1,
            toughness: 1,
        },
        OwlCase {
            id: "spire_owl",
            mana: gift(0, 1, 0, 0, 0, 1),
            power: 1,
            toughness: 1,
        },
    ]
}

fn case(id: &str) -> OwlCase {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("island", &[])]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e.state.players[0].library.clear();
    e
}

fn seat_on_top(e: &mut GameEngine, cards: &[&str]) -> Vec<u32> {
    let ids: Vec<u32> = cards
        .iter()
        .map(|card| inject_library_card(e, 0, card))
        .collect();
    e.state.players[0]
        .library
        .retain(|object| !ids.contains(object));
    for id in ids.iter().rev() {
        e.state.players[0].library.push_front(*id);
    }
    ids
}

fn cast_owl_and_park(e: &mut GameEngine, case: &OwlCase) -> ResolutionChoiceRequired {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    let mut batch = e
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    for _ in 0..4 {
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
        batch = pass_both_players_with_batch(e);
    }
    panic!("{}: the ETB look choice never parked", case.id);
}

#[test]
fn q151_library_reorder_canary_simplest_spire_owl_keeps_all_four_and_orders_them() {
    let case = case("spire_owl");
    let mut e = engine(151_030_001);
    let top = seat_on_top(&mut e, &["island", "forest", "swamp", "mountain"]);
    let choice = cast_owl_and_park(&mut e, &case);
    let owl = battlefield_object_for_card(&e, 0, case.id);
    assert_eq!(e.effective_power(owl), Some(1));
    assert_eq!(e.effective_toughness(owl), Some(1));
    assert!(e.effective_has_keyword(owl, tricerules_cards::Keyword::Flying));

    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!((choice.min, choice.max), (0, 0));
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, top);
    assert!(
        choice.public_reveal.is_none(),
        "the look is private, not a reveal"
    );

    let order = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep all four cards on top");
    let order_choice = find_resolution_choice(&order).expect("top-order choice");
    assert_eq!(order_choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!((order_choice.min, order_choice.max), (4, 4));
    assert!(order_choice.ordered);
    assert_eq!(order_choice.candidate_object_ids, top);

    e.apply_scenario_command(
        0,
        &submit_resolution_choice(vec![top[3], top[2], top[1], top[0]]),
    )
    .expect("submit the reverse order");
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    assert_eq!(
        e.state.players[0]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        top,
        "the last submitted card ends on top, so the reverse submission restores the original order"
    );
    assert_eq!(e.state.players[0].graveyard.len(), 0);
}

#[test]
fn q151_library_reorder_hardest_sage_aven_uses_the_printed_body_and_cost() {
    let case = case("sage_aven");
    let mut e = engine(151_030_002);
    let top = seat_on_top(&mut e, &["island", "forest", "swamp", "mountain"]);
    let choice = cast_owl_and_park(&mut e, &case);
    let owl = battlefield_object_for_card(&e, 0, case.id);
    assert_eq!(e.effective_power(owl), Some(1));
    assert_eq!(e.effective_toughness(owl), Some(3));
    assert!(e.effective_has_keyword(owl, tricerules_cards::Keyword::Flying));
    assert_eq!(choice.candidate_object_ids, top);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().blue, 0);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
}

#[test]
fn q151_library_reorder_cards_have_the_printed_bodies_and_private_look() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(151_031_000 + index as u64);
        let top = seat_on_top(&mut e, &["island", "forest", "swamp", "mountain"]);
        let choice = cast_owl_and_park(&mut e, case);
        let owl = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(e.effective_power(owl), Some(case.power), "{}", case.id);
        assert_eq!(
            e.effective_toughness(owl),
            Some(case.toughness),
            "{}",
            case.id
        );
        assert!(e.effective_has_keyword(owl, tricerules_cards::Keyword::Flying));
        assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
        assert_eq!((choice.min, choice.max), (0, 0), "{}", case.id);
        assert_eq!(choice.candidate_object_ids, top, "{}", case.id);
        assert!(choice.public_reveal.is_none(), "{}", case.id);
        e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .expect("keep all four");
        e.apply_scenario_command(
            0,
            &submit_resolution_choice(vec![top[0], top[1], top[2], top[3]]),
        )
        .expect("submit a new order");
        assert_eq!(
            e.state.players[0]
                .library
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![top[3], top[2], top[1], top[0]],
            "{}: the printed any-order choice is applied",
            case.id
        );
    }
}

#[test]
fn q151_library_reorder_short_library_looks_at_only_available_cards() {
    let case = case("sage_owl");
    let mut e = engine(151_032_000);
    let top = seat_on_top(&mut e, &["island", "forest"]);
    let choice = cast_owl_and_park(&mut e, &case);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!((choice.min, choice.max), (0, 0));
    assert_eq!(choice.candidate_object_ids, top);
    let order = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep both available cards");
    let order_choice = find_resolution_choice(&order).expect("two-card order choice");
    assert_eq!(order_choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!((order_choice.min, order_choice.max), (2, 2));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[1], top[0]]))
        .expect("submit the two-card order");
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(
        e.state.players[0]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![top[0], top[1]]
    );
    assert_eq!(e.state.players[0].graveyard.len(), 0);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
}
