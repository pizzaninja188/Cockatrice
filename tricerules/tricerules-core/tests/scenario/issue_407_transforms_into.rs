//! Issue #407: "whenever this creature transforms into [this face]" (CR 701.27f).
//!
//! `card_rows/issue_407_trystan.ron` covers each printed ability. These cover what a row cannot say:
//! a double-faced token that enters with its back face up, and an ability whose source has already
//! transformed.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::state::TurnStep;
use tricerules_proto::ruled::v1::ResolutionChoiceDecision;

const TRYSTAN: &str = "trystan,_callous_cultivator_trystan,_penitent_culler";

fn engine_with_trystan(seed: u64, face: usize) -> (GameEngine, u32) {
    let mut e = engine_at_main1(seed, Some([forest_only_deck(), forest_only_deck()]));
    let trystan = inject_permanent_on_battlefield(&mut e, 0, TRYSTAN);
    e.state.objects.get_mut(&trystan).unwrap().face_up_index = face;
    e.initial_response_batch();
    (e, trystan)
}

/// Passes until player 0's next first main phase begins, with its triggers on the stack.
fn next_own_first_main(e: &mut GameEngine) {
    let turn = e.state.turn_instance;
    for _ in 0..200 {
        if e.state.turn_instance != turn
            && e.state.active_player_id() == 0
            && e.state.turn_step == TurnStep::Main1
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass()).expect("pass");
    }
    panic!("player 0's first main phase never came");
}

/// Resolves the first-main ability on top of the stack and pays for it.
fn pay_to_transform(e: &mut GameEngine, mana: ManaGift) {
    pass_both_players(e);
    e.apply_scenario_command(0, &select_resolution_branch(0))
        .expect("choose to pay");
    give_mana(e, 0, mana);
    submit_mana_resolution_decision(e, 0, ResolutionChoiceDecision::PayMana).expect("pay");
}

#[test]
fn a_token_copy_entering_back_face_up_has_not_transformed_until_it_does() {
    let (mut e, trystan) = engine_with_trystan(407_001, 1);
    inject_card_into_hand(&mut e, 0, "cackling_counterpart");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "cackling_counterpart");
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(trystan)))
        .expect("cast Cackling Counterpart");
    pass_both_players(&mut e);
    let token = *e.state.players[0]
        .battlefield
        .iter()
        .find(|id| e.state.objects[id].is_token())
        .expect("token copy");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![token]))
        .expect("keep the token under the legend rule");
    assert_eq!(e.state.objects[&token].face_up_index, 1);
    assert!(e.state.players[0].battlefield.contains(&token));
    assert!(e.state.stack.is_empty(), "entering is not transforming");

    // The original is the Elf card in the graveyard.
    assert!(e.state.players[0].graveyard.contains(&trystan));
    next_own_first_main(&mut e);
    pay_to_transform(
        &mut e,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    assert_eq!(e.state.objects[&token].face_up_index, 0);
    assert_eq!(e.state.stack.len(), 1, "only the new face's ability");
    pass_both_players(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (22, 20));
}

/// 2025-11-17 ruling: "even if you pay mana as the triggered ability resolves, this permanent won't
/// transform because it already transformed while the triggered ability was on the stack."
#[test]
fn paying_for_a_trystan_that_already_transformed_neither_transforms_nor_triggers() {
    let (mut e, trystan) = engine_with_trystan(407_002, 0);
    next_own_first_main(&mut e);
    assert_eq!(e.state.stack.len(), 1);
    // Stands in for another instruction that transformed it while the ability waited.
    e.state.objects.get_mut(&trystan).unwrap().face_up_index = 1;
    *e.state.face_change_generation.entry(trystan).or_insert(0) += 1;

    pay_to_transform(
        &mut e,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    assert!(
        e.state.players[0].mana_pool.is_empty(),
        "the mana was spent"
    );
    assert_eq!(e.state.objects[&trystan].face_up_index, 1);
    assert!(e.state.stack.is_empty(), "nothing transformed");
}
