//! Actual-card scenarios for the queue-v36 shrink-and-scry cohort.
//!
//! Expectations are printed Oracle values. CR 115.1a/601.2c choose the target as the
//! spell is cast; CR 613.4c applies the negative pump; CR 701.22a-b govern the printed
//! scry; CR 514.2 ends the shrink; CR 608.2b fizzles the spell with no scry when the
//! only target is illegal at resolution.
use super::helpers::{first_player_mana, move_permanent_to_graveyard, stack_library_top};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ChoiceKind;

struct Case {
    id: &'static str,
    mana: ManaGift,
    power: i32,
    toughness: i32,
    scry: u32,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "chain_to_memory",
            mana: ManaGift {
                u: 1,
                ..Default::default()
            },
            power: -4,
            toughness: 0,
            scry: 2,
        },
        Case {
            id: "cruel_finality",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            power: -2,
            toughness: -2,
            scry: 1,
        },
        Case {
            id: "lose_hope",
            mana: ManaGift {
                b: 1,
                ..Default::default()
            },
            power: -1,
            toughness: -1,
            scry: 2,
        },
        Case {
            id: "lost_in_a_labyrinth",
            mana: ManaGift {
                u: 1,
                ..Default::default()
            },
            power: -3,
            toughness: 0,
            scry: 1,
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("forest", &[])]),
    )
}

fn resolve_top_stack(e: &mut GameEngine) -> RuledEventBatch {
    let first = e.state.priority_player_id();
    let second = if first == e.state.players[0].id {
        e.state.players[1].id
    } else {
        e.state.players[0].id
    };
    e.apply_scenario_command(first, &pass())
        .expect("first pass");
    e.apply_scenario_command(second, &pass())
        .expect("second pass resolves stack item")
}

fn cast_at(e: &mut GameEngine, case: &Case, targets: Vec<TargetRef>) -> u32 {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    let card = e.state.players[0].hand[slot];
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    assert_eq!(
        first_player_mana(e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact cost",
        case.id
    );
    card
}

#[test]
fn q36_shrink_scry_canary_simplest() {
    let case = &cases()[2];
    let mut e = engine(36_020_001);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
    let top = stack_library_top(&mut e, 0, &["storm_crow", "hill_giant"]);
    let spell = cast_at(&mut e, case, target_object(bear));
    let parked = resolve_top_stack(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4)),
        "Lose Hope applies the printed -1/-1"
    );
    let choice = find_resolution_choice(&parked).expect("Lose Hope parks its scry");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 2));
    assert_eq!(choice.candidate_object_ids, top);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("bottom the first card");
    assert_eq!(*e.state.players[0].library.back().expect("library"), top[0]);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q36_shrink_scry_canary_hardest() {
    let case = &cases()[0];
    let mut e = engine(36_020_002);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let top = stack_library_top(&mut e, 0, &["storm_crow", "hill_giant"]);
    let spell = cast_at(&mut e, case, target_object(bear));
    let parked = resolve_top_stack(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(1), Some(5)),
        "Chain to Memory applies -4/-0 without changing toughness"
    );
    let choice = find_resolution_choice(&parked).expect("Chain to Memory parks its scry");
    assert_eq!((choice.min, choice.max), (0, 2));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[1]]))
        .expect("bottom one of the two cards");
    assert_eq!(*e.state.players[0].library.back().expect("library"), top[1]);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
}

#[test]
fn q36_shrink_scry_cards_apply_the_printed_shrink_and_scry_count() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(36_021_000 + index as u64);
        let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
        let bystander = inject_creature_with_stats(&mut e, 1, "savannah_lions", 5, 5);
        let top = stack_library_top(&mut e, 0, &["storm_crow", "hill_giant", "forest"]);
        cast_at(&mut e, case, target_object(bear));
        let parked = resolve_top_stack(&mut e);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (
                Some((5 + case.power) as u32),
                Some((5 + case.toughness) as u32)
            ),
            "{}: printed shrink",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(bystander),
                e.effective_toughness(bystander)
            ),
            (Some(5), Some(5)),
            "{}: an untargeted creature is unaffected",
            case.id
        );
        let choice = find_resolution_choice(&parked).expect("scry parks a choice");
        assert_eq!(
            (choice.min, choice.max),
            (0, case.scry),
            "{}: printed scry count",
            case.id
        );
        assert_eq!(
            choice.candidate_object_ids,
            top[..case.scry as usize].to_vec(),
            "{}: the offered cards are the top of the library",
            case.id
        );
        e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
            .expect("bottom the first scried card");
        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(5), Some(5)),
            "{}: the shrink ends with the turn",
            case.id
        );
    }
}

#[test]
fn q36_shrink_scry_cards_require_a_creature_target() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(36_022_000 + index as u64);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.mana);
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: a creature target is required",
            case.id
        );
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
                .is_err(),
            "{}: a player is not a legal target",
            case.id
        );
        assert_eq!(
            first_player_mana(&e),
            (
                case.mana.w,
                case.mana.u,
                case.mana.b,
                case.mana.r,
                case.mana.g,
                case.mana.c
            ),
            "{}: rejected casts do not pay mana",
            case.id
        );
    }
}

#[test]
fn q36_shrink_scry_cards_fizzle_without_scrying_when_the_target_is_gone() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(36_023_000 + index as u64);
        let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
        let top = stack_library_top(&mut e, 0, &["storm_crow", "hill_giant"]);
        let spell = cast_at(&mut e, case, target_object(bear));
        move_permanent_to_graveyard(&mut e, 0, bear);
        let parked = resolve_top_stack(&mut e);
        assert!(
            find_resolution_choice(&parked).is_none(),
            "{}: an illegal only target fizzles with no scry",
            case.id
        );
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
        assert_eq!(
            e.state.players[0].library.front().copied(),
            Some(top[0]),
            "{}: the library is unchanged",
            case.id
        );
    }
}
