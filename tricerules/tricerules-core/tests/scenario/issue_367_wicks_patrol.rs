//! Issue #367: Wick's Patrol through the authoritative command path.
//!
//! "When this creature enters, mill three cards. When you do, target creature an opponent
//! controls gets -X/-X until end of turn, where X is the greatest mana value among cards in your
//! graveyard." The reflexive ability triggers only if all three cards were milled (CR 603.12,
//! 609.3; Scryfall ruling 2024-07-26), is targeted as it goes on the stack (CR 603.3d), and reads
//! X once as it resolves (CR 608.2h) from outside-the-stack mana values of the controller's own
//! public graveyard (CR 202.3, 404.2). The -X/-X ends at cleanup (CR 514.2).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("swamp", &[]), deck_with("forest", &[])]);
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

/// Put `cards` on top of the player's library, first card on top.
fn stack_library_top(e: &mut GameEngine, player: usize, cards: &[&str]) -> Vec<u32> {
    let ids: Vec<u32> = cards
        .iter()
        .map(|card| inject_library_card(e, player, card))
        .collect();
    let library = &mut e.state.players[player].library;
    library.retain(|oid| !ids.contains(oid));
    for &oid in ids.iter().rev() {
        library.push_front(oid);
    }
    ids
}

/// Replace the player's library with exactly `cards`, first card on top.
fn replace_library(e: &mut GameEngine, player: usize, cards: &[&str]) -> Vec<u32> {
    let old: Vec<u32> = e.state.players[player].library.drain(..).collect();
    for oid in old {
        e.state.objects.remove(&oid);
    }
    cards
        .iter()
        .map(|card| inject_library_card(e, player, card))
        .collect()
}

/// Cast Wick's Patrol and resolve it and its enters trigger (the mill).
fn cast_and_resolve_enters_trigger(e: &mut GameEngine) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            b: 2,
            c: 4,
            ..Default::default()
        },
    );
    let patrol = inject_card_into_hand(e, 0, "wicks_patrol");
    let hand_slot = hand_index_for_card(e, 0, "wicks_patrol");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast Wick's Patrol: {error:?}"));
    pass_both_players(e);
    assert_eq!(e.state.objects[&patrol].zone, Zone::Battlefield);
    pass_both_players(e);
    patrol
}

fn choose_reflexive_target(e: &mut GameEngine, target: u32) {
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "milling three cards creates the reflexive trigger"
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: target_object(target),
            })),
        },
    )
    .expect("target an opponent's creature with the reflexive trigger");
}

fn stats(e: &GameEngine, oid: u32) -> (Option<u32>, Option<u32>) {
    (e.effective_power(oid), e.effective_toughness(oid))
}

#[test]
fn issue_367_wicks_patrol_shrinks_by_the_greatest_mana_value_after_the_mill() {
    let mut e = engine(367_010);
    let big = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 7, 7);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let milled = stack_library_top(
        &mut e,
        0,
        &["forest", "colossal_dreadmaw", "lightning_bolt"],
    );

    let patrol = cast_and_resolve_enters_trigger(&mut e);
    for oid in &milled {
        assert_eq!(e.state.objects[oid].zone, Zone::Graveyard, "mill three");
    }
    choose_reflexive_target(&mut e, big);
    pass_both_players(&mut e);

    assert_eq!(
        stats(&e, big),
        (Some(1), Some(1)),
        "X is 6: the milled Colossal Dreadmaw is the new greatest mana value"
    );
    assert_eq!(
        stats(&e, small),
        (Some(2), Some(2)),
        "only the target shrinks"
    );
    assert_eq!(stats(&e, patrol), (Some(5), Some(3)));

    end_active_turn(&mut e, 0);
    assert_eq!(
        stats(&e, big),
        (Some(7), Some(7)),
        "CR 514.2 ends the effect"
    );
}

#[test]
fn issue_367_wicks_patrol_kills_a_creature_shrunk_to_zero_toughness() {
    let mut e = engine(367_020);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    stack_library_top(&mut e, 0, &["forest", "fire_ice", "forest"]);

    cast_and_resolve_enters_trigger(&mut e);
    choose_reflexive_target(&mut e, target);
    pass_both_players(&mut e);

    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "Fire // Ice has mana value 4 in the graveyard (CR 709.4), so -4/-4 kills a 4/4"
    );
}

#[test]
fn issue_367_wicks_patrol_reads_x_as_the_reflexive_ability_resolves() {
    let mut e = engine(367_030);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    stack_library_top(&mut e, 0, &["forest", "lightning_bolt", "forest"]);

    cast_and_resolve_enters_trigger(&mut e);
    choose_reflexive_target(&mut e, target);
    // While the reflexive ability waits on the stack, a bigger card reaches the graveyard.
    inject_graveyard_card(&mut e, 0, "colossal_dreadmaw");
    pass_both_players(&mut e);

    assert_eq!(
        stats(&e, target),
        (Some(3), Some(3)),
        "X is calculated only once, as the reflexive ability resolves"
    );
}

#[test]
fn issue_367_wicks_patrol_ignores_the_opponents_graveyard_and_lands_count_zero() {
    let mut e = engine(367_040);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    inject_graveyard_card(&mut e, 1, "colossal_dreadmaw");
    stack_library_top(&mut e, 0, &["forest", "swamp", "forest"]);

    cast_and_resolve_enters_trigger(&mut e);
    choose_reflexive_target(&mut e, target);
    pass_both_players(&mut e);

    assert_eq!(
        stats(&e, target),
        (Some(3), Some(3)),
        "only lands (mana value 0) are in your graveyard; the opponent's Dreadmaw never counts"
    );
}

#[test]
fn issue_367_wicks_patrol_does_not_trigger_when_it_mills_fewer_than_three() {
    let mut e = engine(367_050);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 7, 7);
    let library = replace_library(&mut e, 0, &["colossal_dreadmaw", "forest"]);

    cast_and_resolve_enters_trigger(&mut e);

    for oid in &library {
        assert_eq!(
            e.state.objects[oid].zone,
            Zone::Graveyard,
            "you mill as many cards as you can"
        );
    }
    assert!(
        e.state.pending_triggers.is_empty() && e.state.stack.is_empty(),
        "the reflexive ability does not trigger after milling only two cards"
    );
    assert_eq!(stats(&e, target), (Some(7), Some(7)));
}

#[test]
fn issue_367_wicks_patrol_without_an_opposing_creature_shrinks_nothing() {
    let mut e = engine(367_060);
    let mine = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    stack_library_top(&mut e, 0, &["colossal_dreadmaw", "forest", "forest"]);

    let patrol = cast_and_resolve_enters_trigger(&mut e);
    resolve_entire_stack_two_player(&mut e);

    assert!(
        e.state.pending_triggers.is_empty() && e.state.stack.is_empty(),
        "a reflexive trigger with no legal target is removed (CR 603.3d)"
    );
    assert_eq!(stats(&e, mine), (Some(2), Some(2)));
    assert_eq!(stats(&e, patrol), (Some(5), Some(3)));
}
