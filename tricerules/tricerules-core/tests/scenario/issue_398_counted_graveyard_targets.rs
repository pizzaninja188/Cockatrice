//! Issue #398: "target nonland permanent card in your graveyard with mana value less than or equal to
//! the number of permanent cards in your graveyard" (Squirming Emergence).
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;

const EMERGENCE: &str = "squirming_emergence";

fn in_graveyard(card_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        kind: TargetRefKind::Graveyard as i32,
        object_id: card_id,
        ..Default::default()
    }]
}

fn cast(e: &mut GameEngine, card: &str, target: u32) -> u32 {
    grant_pool(e, 0);
    let spell = inject_card_into_hand(e, 0, card);
    let command = cast_spell(hand_index_for_card(e, 0, card), in_graveyard(target));
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    spell
}

/// Bears (2), Serra Angel (5) and `lands` Forests in player 0's graveyard, with cards that never
/// count: an instant card, and an opponent's permanent card.
fn graveyard(lands: usize) -> (GameEngine, u32, u32, Vec<u32>) {
    let mut e = engine_at_main1(398, Some([forest_only_deck(), forest_only_deck()]));
    let bears = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let angel = inject_graveyard_card(&mut e, 0, "serra_angel");
    let forests = (0..lands)
        .map(|_| inject_graveyard_card(&mut e, 0, "forest"))
        .collect();
    inject_graveyard_card(&mut e, 0, "lightning_bolt");
    inject_graveyard_card(&mut e, 1, "llanowar_elves");
    (e, bears, angel, forests)
}

fn offered(e: &mut GameEngine) -> Vec<u32> {
    let slot = hand_index_for_card(e, 0, EMERGENCE);
    e.initial_response_batch().legal_by_player[&0].valid_targets_by_hand_slot[&((slot as u32) << 8)]
        .groups[0]
        .valid_graveyard_ids
        .clone()
}

#[test]
fn a_card_is_a_target_up_to_the_number_of_permanent_cards_and_not_above() {
    for (lands, angel_is_legal) in [(2, false), (3, true)] {
        let (mut e, bears, angel, _) = graveyard(lands);
        grant_pool(&mut e, 0);
        inject_card_into_hand(&mut e, 0, EMERGENCE);
        let expected = if angel_is_legal {
            vec![bears, angel]
        } else {
            vec![bears]
        };
        assert_eq!(offered(&mut e), expected, "{lands} lands");
        if angel_is_legal {
            cast(&mut e, EMERGENCE, angel);
            resolve_top_stack(&mut e);
            assert_eq!(e.state.objects[&angel].zone, Zone::Battlefield);
        } else {
            let slot = hand_index_for_card(&e, 0, EMERGENCE);
            reject_unchanged(&mut e, 0, &cast_spell(slot, in_graveyard(angel)));
        }
    }
}

/// CR 608.2b and the card's ruling: the number is taken again as the spell tries to resolve.
#[test]
fn the_count_is_taken_again_on_resolution() {
    // (lands, returns) after one Forest is exiled in response: one spare card can go, the last needed one cannot.
    for (lands, returns) in [(4, true), (3, false)] {
        let (mut e, _, angel, forests) = graveyard(lands);
        let spell = cast(&mut e, EMERGENCE, angel);
        cast(&mut e, "cremate", forests[0]);
        resolve_top_stack(&mut e);
        assert_eq!(e.state.objects[&forests[0]].zone, Zone::Exile);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
        let expected = if returns {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(e.state.objects[&angel].zone, expected, "{lands} lands");
    }
}
