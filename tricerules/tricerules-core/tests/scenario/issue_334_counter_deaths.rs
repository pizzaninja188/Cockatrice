//! Issue #334: "whenever a creature you control with a +1/+1 counter on it dies" (CR 603.10a) and
//! moving a counter from an ability's source (CR 122.5).
//!
//! Expected values come from the cards' Oracle text and rulings.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind::{self, Finality, MinusOneMinusOne, PlusOnePlusOne};
use tricerules_core::Zone;

const EULOGIST: &str = "meltstrider_eulogist";
const CACHE: &str = "explorers_cache";
const TROOPER: &str = "rayblade_trooper";
const BEARS: &str = "grizzly_bears";

fn with_counters(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    counters: &[(CounterKind, u32)],
) -> u32 {
    let object = inject_permanent_on_battlefield(e, player, card);
    set_counters(e, object, counters);
    object
}

fn set_counters(e: &mut GameEngine, object: u32, counters: &[(CounterKind, u32)]) {
    let object = e.state.objects.get_mut(&object).unwrap();
    for (kind, count) in counters {
        object.set_counter(*kind, *count);
    }
}

fn counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object].counter_count(PlusOnePlusOne)
}

fn cast_and_resolve(e: &mut GameEngine, card: &str, cost: &str, targets: Vec<TargetRef>) {
    cast_named(e, 0, card, gift_for(cost), targets);
    resolve_entire_stack_two_player(e);
}

fn library(e: &GameEngine) -> usize {
    e.state.players[0].library.len()
}

#[test]
fn simultaneous_deaths_trigger_for_each_counted_creature_and_the_source_itself() {
    for (source_counters, draws) in [(0, 2), (1, 3)] {
        let mut e = engine_at_main1(334_001, None);
        with_counters(&mut e, 0, EULOGIST, &[(PlusOnePlusOne, source_counters)]);
        with_counters(&mut e, 0, BEARS, &[(PlusOnePlusOne, 1)]);
        with_counters(&mut e, 0, BEARS, &[(PlusOnePlusOne, 3)]);
        with_counters(&mut e, 0, BEARS, &[]);
        with_counters(&mut e, 0, BEARS, &[(MinusOneMinusOne, 1)]);
        with_counters(&mut e, 1, BEARS, &[(PlusOnePlusOne, 1)]);
        let before = library(&e);
        cast_and_resolve(&mut e, "wrath_of_god", "{2}{W}{W}", vec![]);
        assert_eq!(before - library(&e), draws);
    }
}

/// Resolves Instill Infection (a -1/-1 counter, then draw a card) on Grizzly Bears that get
/// `counters` once both players hold off responding, so no state-based action sees them sooner.
fn infect(e: &mut GameEngine, bears: u32, counters: &[(CounterKind, u32)]) {
    let infection = gift_for("{3}{B}");
    cast_named(e, 0, "instill_infection", infection, target_object(bears));
    e.apply_scenario_command(0, &pass()).expect("pass");
    set_counters(e, bears, counters);
    e.apply_scenario_command(1, &pass()).expect("resolve");
    resolve_entire_stack_two_player(e);
}

#[test]
fn a_death_reads_counters_cancelled_by_the_same_state_based_actions() {
    let mut e = engine_at_main1(334_002, None);
    with_counters(&mut e, 0, EULOGIST, &[]);
    let bears = with_counters(&mut e, 0, BEARS, &[]);
    let start = library(&e);
    // 2/2 with one +1/+1 and three -1/-1 counters is 0/0. CR 704.3: it dies as the pair cancels.
    infect(&mut e, bears, &[(PlusOnePlusOne, 1), (MinusOneMinusOne, 2)]);
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(
        start - library(&e),
        2,
        "the spell and the Eulogist each draw"
    );
}

#[test]
fn a_death_after_the_last_counter_was_cancelled_does_not_trigger() {
    let mut e = engine_at_main1(334_008, None);
    with_counters(&mut e, 0, EULOGIST, &[]);
    let bears = with_counters(&mut e, 0, BEARS, &[]);
    infect(&mut e, bears, &[(PlusOnePlusOne, 1)]);
    assert_eq!(counters(&e, bears), 0, "the pair is cancelled");
    let start = library(&e);
    cast_and_resolve(&mut e, "murder", "{1}{B}{B}", target_object(bears));
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(library(&e), start);
}

#[test]
fn a_creature_exiled_instead_of_dying_or_that_is_not_a_creature_does_not_trigger() {
    let mut e = engine_at_main1(334_003, None);
    with_counters(&mut e, 0, EULOGIST, &[]);
    let bears = with_counters(&mut e, 0, BEARS, &[(PlusOnePlusOne, 1), (Finality, 1)]);
    let ring = with_counters(&mut e, 0, "sol_ring", &[(PlusOnePlusOne, 1)]);
    let start = library(&e);
    cast_and_resolve(&mut e, "murder", "{1}{B}{B}", target_object(bears));
    assert_eq!(e.state.objects[&bears].zone, Zone::Exile);
    cast_and_resolve(&mut e, "naturalize", "{1}{G}", target_object(ring));
    assert_eq!(e.state.objects[&ring].zone, Zone::Graveyard);
    assert_eq!(library(&e), start);
}

#[test]
fn a_creature_sacrificed_for_a_cost_triggers_before_the_spell_resolves() {
    let mut e = engine_at_main1(334_004, None);
    with_counters(&mut e, 0, EULOGIST, &[]);
    let bears = with_counters(&mut e, 0, BEARS, &[(PlusOnePlusOne, 1)]);
    inject_card_into_hand(&mut e, 0, "village_rites");
    give_mana(&mut e, 0, gift_for("{B}"));
    let slot = hand_index_for_card(&e, 0, "village_rites");
    let start = library(&e);
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(slot, vec![], vec![permanent_cost_selection(0, bears)]),
    )
    .expect("sacrifice the creature");
    assert_eq!(e.state.stack.len(), 2);
    resolve_top_stack(&mut e);
    assert_eq!(start - library(&e), 1);
}

#[test]
fn rayblade_trooper_ignores_tokens_with_counters() {
    let mut e = engine_at_main1(334_005, None);
    with_counters(&mut e, 0, TROOPER, &[(PlusOnePlusOne, 1)]);
    with_counters(&mut e, 0, BEARS, &[(PlusOnePlusOne, 1)]);
    cast_and_resolve(&mut e, "raise_the_alarm", "{1}{W}", vec![]);
    let tokens: Vec<u32> = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .filter(|id| e.state.objects[id].is_token())
        .collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        set_counters(&mut e, token, &[(PlusOnePlusOne, 1)]);
    }
    cast_and_resolve(&mut e, "wrath_of_god", "{2}{W}{W}", vec![]);
    // The Trooper and the Bears, not the two tokens.
    assert_eq!(
        battlefield_token_oids(&e, 0, "human_soldier_w_1_1").len(),
        2
    );
}

fn move_counter(e: &mut GameEngine, cache: u32, target: u32) {
    let command = activate_ability_for(e, cache, 0, target_object(target));
    e.apply_scenario_command(0, &command)
        .expect("move a counter");
}

#[test]
fn explorers_cache_moves_nothing_without_a_legal_move() {
    for case in ["empty", "source left", "prohibited", "itself"] {
        let mut e = engine_at_main1(334_006, None);
        let count = u32::from(case != "empty");
        let cache = with_counters(&mut e, 0, CACHE, &[(PlusOnePlusOne, count)]);
        let target = match case {
            "prohibited" => inject_permanent_on_battlefield(&mut e, 0, "tatterkite"),
            "itself" => {
                let animist = inject_permanent_on_battlefield(&mut e, 0, "alloy_animist");
                give_mana(&mut e, 0, gift_for("{2}{G}"));
                let animate = activate_ability_for(&e, animist, 0, target_object(cache));
                e.apply_scenario_command(0, &animate).expect("animate");
                resolve_entire_stack_two_player(&mut e);
                cache
            }
            _ => inject_permanent_on_battlefield(&mut e, 0, BEARS),
        };
        // Doubling Season would give the moved counter back twice if it were removed and put.
        inject_permanent_on_battlefield(&mut e, 0, "doubling_season");
        move_counter(&mut e, cache, target);
        if case == "source left" {
            cast_named(
                &mut e,
                0,
                "naturalize",
                gift_for("{1}{G}"),
                target_object(cache),
            );
        }
        resolve_entire_stack_two_player(&mut e);
        if case == "source left" {
            assert_eq!(e.state.objects[&cache].zone, Zone::Graveyard);
        } else {
            assert_eq!(counters(&e, cache), count, "{case}");
        }
        if target != cache {
            assert_eq!(counters(&e, target), 0, "{case}");
        }
    }
}

#[test]
fn explorers_cache_counter_placement_can_be_replaced() {
    // CR 122.5: the counter is put on the creature, so replacements for putting counters apply.
    // Each order of Hardened Scales and Doubling Season, then the source leaving meanwhile.
    for (first, expected) in [("hardened_scales", 4), ("doubling_season", 3), ("stale", 0)] {
        let mut e = engine_at_main1(334_007, None);
        let cache = with_counters(&mut e, 0, CACHE, &[(PlusOnePlusOne, 2)]);
        let target = inject_permanent_on_battlefield(&mut e, 0, BEARS);
        inject_permanent_on_battlefield(&mut e, 0, "hardened_scales");
        inject_permanent_on_battlefield(&mut e, 0, "doubling_season");
        move_counter(&mut e, cache, target);
        pass_both_players(&mut e);
        let prompt = e
            .state
            .pending_resolution
            .clone()
            .expect("order the replacements");
        assert_eq!(prompt.presentation.candidates.len(), 2);
        assert_eq!((counters(&e, cache), counters(&e, target)), (2, 0));
        if first == "stale" {
            *e.state.zone_change_generation.entry(cache).or_default() += 1;
        }
        // Hardened Scales entered first, so it is offered first.
        let choice = prompt.presentation.candidates[usize::from(first == "doubling_season")];
        e.apply_scenario_command(0, &submit_resolution_choice(vec![choice]))
            .expect("choose the first replacement");
        assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
        let left = if first == "stale" { 2 } else { 1 };
        assert_eq!(
            (counters(&e, cache), counters(&e, target)),
            (left, expected),
            "{first}"
        );
    }
}
