//! Issue #397: "target permanent card in your graveyard that was put there from anywhere this turn"
//! (Night Nurse, Healer of Heroes).
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;

const NURSE: &str = "night_nurse,_healer_of_heroes";

fn main_phase() -> GameEngine {
    engine_at_main1(397, Some([forest_only_deck(), forest_only_deck()]))
}

fn cast(e: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    grant_pool(e, 0);
    let spell = inject_card_into_hand(e, 0, card);
    let command = cast_spell(hand_index_for_card(e, 0, card), targets);
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    spell
}

fn in_graveyard(card_id: u32) -> TargetRef {
    TargetRef {
        kind: TargetRefKind::Graveyard as i32,
        object_id: card_id,
        ..Default::default()
    }
}

#[test]
fn only_your_permanent_cards_put_there_this_turn_are_targets() {
    let mut e = main_phase();
    let old = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let last_turn = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast(&mut e, "lightning_bolt", target_object(last_turn));
    resolve_top_stack(&mut e);
    assert_eq!(e.state.objects[&last_turn].zone, Zone::Graveyard);
    advance_to_next_own_main1(&mut e);

    let elves = inject_creature_on_battlefield(&mut e, 0, "llanowar_elves");
    let theirs = inject_creature_on_battlefield(&mut e, 1, "llanowar_elves");
    let bolt = cast(&mut e, "lightning_bolt", target_object(elves));
    resolve_top_stack(&mut e);
    cast(&mut e, "lightning_bolt", target_object(theirs));
    resolve_top_stack(&mut e);
    cast(&mut e, NURSE, vec![]);
    resolve_top_stack(&mut e);
    for illegal in [old, last_turn, bolt, theirs] {
        reject_unchanged(&mut e, 0, &choose_graveyard_target(illegal));
    }
    reject_unchanged(&mut e, 0, &choose_trigger_targets(vec![]));
    e.apply_scenario_command(0, &choose_graveyard_target(elves))
        .unwrap();
    resolve_top_stack(&mut e);
    assert_eq!(e.state.objects[&elves].zone, Zone::Hand);
}

/// CR 400.7 / 608.2b: the target leaves and is put into the graveyard again in response. The new
/// object also arrived this turn, but it is not the one the trigger targeted.
#[test]
fn a_target_that_left_and_came_back_is_not_returned() {
    let mut e = main_phase();
    let elves = inject_creature_on_battlefield(&mut e, 0, "llanowar_elves");
    cast(&mut e, "lightning_bolt", target_object(elves));
    resolve_top_stack(&mut e);
    cast(&mut e, NURSE, vec![]);
    resolve_top_stack(&mut e);
    e.apply_scenario_command(0, &choose_graveyard_target(elves))
        .unwrap();
    cast(&mut e, "hazels_nocturne", vec![in_graveyard(elves)]);
    resolve_top_stack(&mut e);
    assert_eq!(e.state.objects[&elves].zone, Zone::Hand);
    cast(&mut e, "frantic_search", vec![]);
    resolve_top_stack(&mut e);
    let other = *e.state.players[0]
        .hand
        .iter()
        .find(|card| **card != elves)
        .unwrap();
    e.apply_scenario_command(0, &submit_resolution_choice(vec![elves, other]))
        .unwrap();
    assert_eq!(e.state.objects[&elves].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&elves].zone, Zone::Graveyard);
}
