//! Actual-card scenarios for the queue-v100 tutor cohort: Diabolic Tutor, Razaketh's Rite and
//! Diabolic Intent.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 701.23a-b: a search of a hidden zone (the library) may find zero or one card; the found card is
//! put into the named zone and the library is shuffled. CR 701.23e: a card found this way is not
//! revealed when its destination is a hidden zone. CR 701.24a: the library is shuffled afterwards.
//! CR 118.8 and 601.2f-h: Diabolic Intent's sacrifice is paid while casting, before the spell is on
//! the stack. CR 702.29a-b: Razaketh's Rite's cycling is a hand-zone activated ability costing the
//! printed mana and the card itself. CR 121.1: cycling draws one card.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ruled_event::Ev, AbilitySourceZone, ActivateAbility, RuledCommand,
    RuledEventBatch,
};

/// One cohort member: printed id, printed mana gift, printed mana value, and whether it carries the
/// mandatory sacrifice cost.
struct Case {
    id: &'static str,
    mana: ManaGift,
    mana_value: u32,
    sacrifices: bool,
}

fn cases() -> [Case; 3] {
    [
        Case {
            // {2}{B}{B}
            id: "diabolic_tutor",
            mana: ManaGift {
                b: 2,
                c: 2,
                ..Default::default()
            },
            mana_value: 4,
            sacrifices: false,
        },
        Case {
            // {3}{B}{B}
            id: "razakeths_rite",
            mana: ManaGift {
                b: 2,
                c: 3,
                ..Default::default()
            },
            mana_value: 5,
            sacrifices: false,
        },
        Case {
            // {1}{B}
            id: "diabolic_intent",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            mana_value: 2,
            sacrifices: true,
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("swamp", &[card, "grizzly_bears"]),
        deck_with("forest", &["grizzly_bears"]),
    ]);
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
    e
}

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

fn put_at_bottom(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_back(object);
    object
}

fn shuffle_count(batch: &RuledEventBatch) -> usize {
    batch
        .events
        .iter()
        .filter(|event| {
            matches!(&event.ev, Some(Ev::Log(log)) if log.text == "P0 shuffles their library.")
        })
        .count()
}

fn hand_ability(e: &GameEngine, source: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index: 0,
            ..Default::default()
        })),
    }
}

/// Cast `case` for its printed cost, optionally paying the mandatory sacrifice with `fodder`, and
/// resolve it. The library search's private choice is answered with `card_id` (a stacked top card).
/// Every assertion the cohort shares lives here so each member's own test adds only its delta.
fn cast_and_search(e: &mut GameEngine, case: &Case, fodder: Option<u32>, card_id: &str) {
    ensure_in_hand(e, 0, case.id);
    let known = put_on_top(e, 0, card_id);
    give_mana(e, 0, case.mana);
    let hand = hand_index_for_card(e, 0, case.id);
    let cast = match fodder {
        Some(permanent) => {
            cast_spell_with_costs(hand, vec![], vec![permanent_cost_selection(0, permanent)])
        }
        None => cast_spell(hand, vec![]),
    };
    e.apply_scenario_command(0, &cast)
        .unwrap_or_else(|error| panic!("{}: cast: {error}", case.id));
    e.apply_scenario_command(0, &pass()).expect("caster pass");
    let batch = e.apply_scenario_command(1, &pass()).expect("opponent pass");
    let choice = find_resolution_choice(&batch)
        .unwrap_or_else(|| panic!("{}: the search offers a private choice", case.id));
    assert!(
        choice.candidate_object_ids.contains(&known),
        "{}: the seeded card is a legal search candidate",
        case.id
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![known]))
        .unwrap_or_else(|error| panic!("{}: submit the search: {error}", case.id));
    assert!(
        e.state.players[0].hand.contains(&known),
        "{}: the chosen card is the one the search found",
        case.id
    );
}
#[test]
fn q100_tutor_canary_diabolic_tutor_finds_any_card_and_shuffles() {
    let case = &cases()[0];
    let mut e = engine(100_020_001, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    // The chosen card is stacked at the BOTTOM and a different card is on top, so an
    // implementation that ignored the submitted choice and took the top card would fail here.
    let known = put_at_bottom(&mut e, 0, "grizzly_bears");
    let decoy = put_on_top(&mut e, 0, "crusade");
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand, vec![]))
        .expect("cast Diabolic Tutor");
    e.apply_scenario_command(0, &pass()).expect("caster pass");
    let batch = e.apply_scenario_command(1, &pass()).expect("opponent pass");
    let choice =
        find_resolution_choice(&batch).expect("the library search offers a private choice");
    assert!(
        choice.candidate_object_ids.contains(&known),
        "the chosen card is a legal search candidate"
    );
    assert_eq!(choice.max, 1, "the printed search finds exactly one card");
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![known]))
        .expect("submit the search");
    assert!(
        !completion
            .events
            .iter()
            .any(|event| matches!(&event.ev, Some(Ev::CardsRevealed(_)))),
        "a card found into a hidden zone is not revealed (CR 701.23e)"
    );
    assert_eq!(
        e.state.objects[&known].zone,
        Zone::Hand,
        "the found card is in its owner's hand (CR 701.23d)"
    );
    assert!(
        e.state.players[0].hand.contains(&known),
        "the found card is in its owner's hand"
    );
    assert_eq!(
        e.state.objects[&decoy].zone,
        Zone::Library,
        "the top card was not taken, so the search honoured the submitted choice"
    );
    assert_eq!(
        shuffle_count(&completion),
        1,
        "the library is shuffled once after a search (CR 701.24a)"
    );
}

#[test]
fn q100_tutor_each_member_finds_the_chosen_card() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(100_021_000 + index as u64, case.id);
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(
            definition.primary_face().mana_cost.mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        let fodder = if case.sacrifices {
            Some(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"))
        } else {
            None
        };
        cast_and_search(&mut e, case, fodder, "grizzly_bears");
        if case.sacrifices {
            let fodder = fodder.expect("Diabolic Intent sacrifices a creature");
            assert!(
                e.state.players[0].graveyard.contains(&fodder),
                "{}: the additional sacrifice cost was paid",
                case.id
            );
        }
    }
}

#[test]
fn q100_tutor_diabolic_intent_requires_exactly_one_sacrifice() {
    // Pinned 2013-04-15 / 2022-10-14 rulings: exactly one creature, never zero, never two.
    let case = &cases()[2];
    let mut e = engine(100_022_001, case.id);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    ensure_in_hand(&mut e, 0, case.id);
    put_on_top(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, vec![]))
            .is_err(),
        "the spell cannot be cast without sacrificing a creature"
    );
    let two = cast_spell_with_costs(
        hand,
        vec![],
        vec![
            permanent_cost_selection(0, first),
            permanent_cost_selection(1, second),
        ],
    );
    assert!(
        e.apply_scenario_command(0, &two).is_err(),
        "there is exactly one additional cost, so a second selection is rejected"
    );
    assert!(
        e.state.players[0].battlefield.contains(&first)
            && e.state.players[0].battlefield.contains(&second),
        "both rejected casts left the board untouched"
    );
}

#[test]
fn q100_tutor_diabolic_intent_sacrifice_is_paid_before_the_spell_resolves() {
    // Pinned 2013-04-15 / 2022-10-14: players can respond only once all costs are paid.
    let case = &cases()[2];
    let mut e = engine(100_023_001, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    ensure_in_hand(&mut e, 0, case.id);
    put_on_top(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    let hand_before = e.state.players[0].hand.len();
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, vec![], vec![permanent_cost_selection(0, fodder)]),
    )
    .expect("cast Diabolic Intent");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice is already in the graveyard while the spell is on the stack"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1,
        "the search has not resolved yet, so nothing has been found"
    );
}

#[test]
fn q100_tutor_hardest_razakeths_rite_cycles_from_hand() {
    // The hardest member: an unrestricted tutor plus a hand-zone cycling ability at its own printed
    // cost. Cycling costs {B} and the card itself (CR 702.29a) and draws one (CR 121.1).
    let case = &cases()[1];
    let mut e = engine(100_024_001, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    let card = e.state.players[0].hand[hand_index_for_card(&e, 0, case.id)];
    let drawn = put_on_top(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &hand_ability(&e, card))
        .expect("activate cycling from the hand");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling discards the card itself as a cost (CR 702.29a)"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1 + 1,
        "cycling draws exactly one card (CR 121.1)"
    );
    assert!(
        e.state.players[0].hand.contains(&drawn),
        "the drawn card is the one that was on top"
    );
}
