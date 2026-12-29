//! Issue #403: Fear of Burning Alive and damage triggers that name the damaged player.
//!
//! Expected values come from the Oracle text and the 2024-09-20 rulings. The card rows cover two
//! players; these cover each opponent's own trigger and the checks on resolution (CR 603.4, 608.2b).
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;

/// Two opponents with one Hill Giant each and End the Festivities (1 damage to each opponent)
/// resolved by player 0, who has four card types in the graveyard.
fn festivities(seed: u64) -> (GameEngine, u32, u32) {
    let mut e = engine_at_main1(
        seed,
        Some([
            deck_with("mountain", &["end_the_festivities"]),
            deck_with("forest", &[]),
        ]),
    );
    append_third_player(&mut e);
    inject_permanent_on_battlefield(&mut e, 0, "fear_of_burning_alive");
    let first = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let second = inject_creature_with_stats(&mut e, 2, "hill_giant", 3, 3);
    for card in ["ornithopter", "forest", "shock"] {
        inject_graveyard_card(&mut e, 0, card);
    }
    ensure_in_hand(&mut e, 0, "end_the_festivities");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "end_the_festivities");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast End the Festivities");
    all_pass(&mut e);
    (e, first, second)
}

fn all_pass(e: &mut GameEngine) {
    for _ in 0..3 {
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass()).expect("pass");
    }
}

fn marked(e: &GameEngine, creature: u32) -> u32 {
    e.state.objects[&creature].damage
}

fn only_offer(e: &mut GameEngine) -> u32 {
    let batch = e.initial_response_batch();
    let targets = &batch.legal_by_player[&0].valid_targets_by_ability;
    let offers: Vec<_> = targets.values().flat_map(|target| &target.groups).collect();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].valid_permanent_ids.len(), 1);
    offers[0].valid_permanent_ids[0]
}

/// Chooses each trigger's only legal target and returns them in the order they were offered.
fn choose_both(e: &mut GameEngine) -> Vec<u32> {
    answer_trigger_order_in_engine_order(e);
    (0..2)
        .map(|_| {
            let target = only_offer(e);
            e.apply_scenario_command(0, &choose_trigger_permanent(target))
                .expect("choose the damaged player's creature");
            target
        })
        .collect()
}

#[test]
fn damage_to_two_opponents_triggers_once_for_each_and_names_that_player() {
    let (mut e, first, second) = festivities(403_001);
    assert_eq!((marked(&e, first), marked(&e, second)), (1, 1));
    let mut chosen = choose_both(&mut e);
    chosen.sort_unstable();
    assert_eq!(chosen, [first, second]);
    assert_eq!(e.state.stack.len(), 2);
    all_pass(&mut e);
    all_pass(&mut e);
    assert_eq!((marked(&e, first), marked(&e, second)), (2, 2));
}

#[test]
fn a_target_that_player_no_longer_controls_is_not_damaged() {
    let (mut e, first, second) = festivities(403_002);
    choose_both(&mut e);
    // The other opponent takes the first creature, so it is illegal for its own trigger.
    let taken = e.state.objects.get_mut(&first).unwrap();
    taken.base_controller = 2;
    taken.controller = 2;
    e.state.players[1].battlefield.retain(|id| *id != first);
    e.state.players[2].battlefield.push(first);
    all_pass(&mut e);
    all_pass(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!((marked(&e, first), marked(&e, second)), (1, 2));
}

#[test]
fn delirium_is_checked_again_on_resolution() {
    let (mut e, first, second) = festivities(403_003);
    choose_both(&mut e);
    // End the Festivities has resolved, so the graveyard has five card types: remove two.
    for card in e.state.players[0].graveyard.clone() {
        if ["forest", "shock"].contains(&e.state.objects[&card].card_id.as_str()) {
            move_graveyard_object_to_exile(&mut e, 0, card);
            assert_eq!(e.state.objects[&card].zone, Zone::Exile);
        }
    }
    all_pass(&mut e);
    all_pass(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!((marked(&e, first), marked(&e, second)), (1, 1));
}
