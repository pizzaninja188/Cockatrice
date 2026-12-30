//! Issue #443 — copying the spell a cast trigger observed (CR 603.7b, 707.10). Jeong Jeong, the
//! Deserter copies the next Lesson cast this turn; Fire Lord Azula copies each spell cast while she
//! is attacking.
use super::helpers::*;
use super::issue_339_conditional_investigate::{apply, cast_from_hand, game, resolve_top, zone};
use tricerules_core::Zone;

const JEONG_JEONG: &str = "jeong_jeong,_the_deserter";
const AZULA: &str = "fire_lord_azula";

fn copies(e: &GameEngine) -> Vec<&str> {
    let copies = e.state.stack.iter().filter(|item| item.is_copy);
    copies.map(|item| item.card_id.as_str()).collect()
}

/// Jeong Jeong with the exhaust ability resolved.
fn exhausted(e: &mut GameEngine) -> u32 {
    let jeong = inject_creature_on_battlefield(e, 0, JEONG_JEONG);
    grant_pool(e, 0);
    apply(e, 0, &activate_ability_for(e, jeong, 0, vec![]));
    resolve_top(e);
    assert_eq!(plus_one_counters(e, jeong), 1);
    jeong
}

fn attack_with(e: &mut GameEngine, attacker: u32) {
    enter_combat(e);
    apply(e, 0, &declare_attackers(vec![attacker]));
    resolve_entire_stack_two_player(e);
}

// ---- Jeong Jeong, the Deserter ----

#[test]
fn jeong_jeong_copies_only_the_next_lesson_with_a_new_target() {
    let mut e = game(443_001, &[0, 1]);
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    exhausted(&mut e);

    // Neither a spell that isn't a Lesson nor an opponent's Lesson triggers it or uses it up.
    cast_from_hand(&mut e, 0, "lightning_bolt", target_player(1));
    assert_eq!(e.state.stack.len(), 1);
    resolve_top(&mut e);
    apply(&mut e, 0, &pass());
    let theirs = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(&mut e, 1, "zukos_exile", target_object(theirs));
    assert_eq!(e.state.stack.len(), 1);
    resolve_top(&mut e);
    assert_eq!(zone(&e, theirs), Zone::Exile);

    cast_from_hand(&mut e, 0, "zukos_exile", target_object(first));
    assert_eq!(e.state.stack.len(), 2, "the Lesson and the delayed trigger");
    let trigger = e.state.stack.last().unwrap().id;
    let shown = &e.state.stack_presentations[&trigger];
    let text = shown.primary.as_ref().expect("the printed ability");
    assert_eq!(text.card_id, JEONG_JEONG);
    assert_ne!(text.oracle_text_sha256, "");
    let choice = find_resolution_choice(&resolve_top(&mut e)).expect("new targets");
    assert_eq!(choice.deciding_player_id, 0);
    apply(&mut e, 0, &submit_resolution_choice(vec![second]));
    assert_eq!(copies(&e), ["zukos_exile"]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(zone(&e, first), Zone::Exile, "the original");
    assert_eq!(zone(&e, second), Zone::Exile, "the copy");

    let third = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(&mut e, 0, "zukos_exile", target_object(third));
    assert_eq!(e.state.stack.len(), 1, "it triggered only once");
}

#[test]
fn jeong_jeongs_trigger_outlasts_him_but_not_the_turn() {
    // CR 603.7: the delayed ability doesn't depend on its source.
    let mut e = game(443_002, &[0, 1]);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let jeong = exhausted(&mut e);
    move_permanent_to_graveyard(&mut e, 0, jeong);
    cast_from_hand(&mut e, 0, "zukos_exile", target_object(bears));
    assert_eq!(e.state.stack.len(), 2);

    let mut e = game(443_003, &[0, 1]);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    exhausted(&mut e);
    advance_to_end_step(&mut e, 0);
    assert_eq!(e.state.active_event_observers.len(), 1, "still this turn");
    advance_to_main1_for(&mut e, 1);
    assert!(e.state.active_event_observers.is_empty());
    apply(&mut e, 1, &pass());
    cast_from_hand(&mut e, 0, "zukos_exile", target_object(bears));
    assert_eq!(e.state.stack.len(), 1);
}

// ---- Fire Lord Azula ----

#[test]
fn azula_copies_her_controllers_spells_only_while_she_attacks() {
    let mut e = game(443_004, &[0, 1]);
    let azula = inject_creature_on_battlefield(&mut e, 0, AZULA);
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(&mut e, 0, "lightning_bolt", target_player(1));
    assert_eq!(e.state.stack.len(), 1, "not in combat");
    resolve_top(&mut e);

    enter_combat(&mut e);
    apply(&mut e, 0, &declare_attackers(vec![azula, other]));
    resolve_entire_stack_two_player(&mut e);
    // Every spell cast while she attacks is copied, each with new targets allowed.
    for life in [11, 5] {
        cast_from_hand(&mut e, 0, "lightning_bolt", target_player(1));
        assert_eq!(e.state.stack.len(), 2);
        let choice = find_resolution_choice(&resolve_top(&mut e)).expect("new targets");
        assert_eq!(choice.deciding_player_id, 0);
        apply(&mut e, 0, &submit_resolution_player_choice(vec![1]));
        assert_eq!(copies(&e), ["lightning_bolt"]);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.players[1].life, life);
    }
    apply(&mut e, 0, &pass());
    cast_from_hand(&mut e, 1, "lightning_bolt", target_player(0));
    assert_eq!(e.state.stack.len(), 1, "an opponent's spell");
}

#[test]
fn azula_ignores_spells_cast_while_only_another_creature_attacks() {
    let mut e = game(443_005, &[0, 1]);
    inject_creature_on_battlefield(&mut e, 0, AZULA);
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    attack_with(&mut e, other);
    cast_from_hand(&mut e, 0, "lightning_bolt", target_player(1));
    assert_eq!(e.state.stack.len(), 1);
}

#[test]
fn azulas_trigger_still_copies_after_she_dies_and_the_spell_is_countered() {
    // CR 603.2: "while attacking" is read once, as the spell is cast. The ruling copies the spell
    // even if it has been countered.
    let mut e = game(443_006, &[0, 1]);
    let azula = inject_creature_on_battlefield(&mut e, 0, AZULA);
    attack_with(&mut e, azula);
    cast_from_hand(&mut e, 0, "lightning_bolt", target_player(1));
    let bolt = e.state.stack[0].id;
    apply(&mut e, 0, &pass());
    cast_from_hand(&mut e, 1, "counterspell", target_object(bolt));
    resolve_top(&mut e);
    assert_eq!(zone(&e, bolt), Zone::Graveyard);
    move_permanent_to_graveyard(&mut e, 0, azula);
    resolve_top(&mut e);
    apply(&mut e, 0, &submit_resolution_player_choice(vec![1]));
    assert_eq!(copies(&e), ["lightning_bolt"]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
}

#[test]
fn azulas_copy_of_a_creature_spell_becomes_a_token() {
    let mut e = game(443_007, &[0, 1]);
    let azula = inject_creature_on_battlefield(&mut e, 0, AZULA);
    attack_with(&mut e, azula);
    // Ashcoat Bear: a creature spell with flash.
    let bear = cast_from_hand(&mut e, 0, "ashcoat_bear", vec![]);
    resolve_top(&mut e);
    assert_eq!(copies(&e), ["ashcoat_bear"]);
    let copy = e.state.stack.last().unwrap().id;
    let entered = resolve_top(&mut e);
    assert_eq!(token_created_events(&entered).len(), 1);
    assert_eq!(zone(&e, copy), Zone::Battlefield);
    assert_eq!(zone(&e, bear), Zone::Stack);
    resolve_top(&mut e);
    assert_eq!(zone(&e, bear), Zone::Battlefield);
    let record = e.state.turn_history.current.player(0);
    assert_eq!(record.spells_cast, 1, "the copy isn't cast");
}
