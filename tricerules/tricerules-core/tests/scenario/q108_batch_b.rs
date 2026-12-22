//! Actual-card scenarios for the reviewed queue-v108 `Cycling {2}` spell family:
//! Beneath the Sands, Floodwaters and Greater Sandwurm.
//!
//! Expectations are printed Oracle values. CR 702.29a-b defines cycling as an activated ability
//! that costs the printed mana plus discarding this card from hand and draws one card on
//! resolution; it is not a spell cast (the reviewed 2008-10-01 ruling). CR 701.23/701.24a govern
//! the search and shuffle, 614.1c the tapped destination, 115.1a/115.3 the "up to two" targets,
//! 400.3 the owners' hands, and 509.1b/613.1g that a legal block is not undone by a later power
//! change.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{ContinuousEffectKind, EffectDuration};
use tricerules_core::{AffectedScope, ContinuousEffect, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, BlockPair, RuledCommand,
};

struct Case {
    id: &'static str,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "beneath_the_sands",
        },
        Case { id: "floodwaters" },
        Case {
            id: "greater_sandwurm",
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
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
    grant_pool(&mut e, 0);
    grant_pool(&mut e, 1);
    e
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn generation(e: &GameEngine, object_id: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

/// The hand-zone cycling activation, binding the card's current zone-change generation.
fn cycle_command(e: &GameEngine, source: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: generation(e, source),
            ability_index: 0,
            ..Default::default()
        })),
    }
}

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

fn drive_to_choice(e: &mut GameEngine) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..40 {
        answer_trigger_order_in_engine_order(e);
        let player = e.state.priority_player_id();
        let batch = semantic::accepted(e, player, &pass());
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
    }
    panic!("resolution never parked on a choice");
}

#[test]
fn q108_cycling_spells_cycle_for_two_discard_and_draw_one() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(108_010_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        let hand_before = e.state.players[0].hand.len();
        let top = put_on_top(&mut e, 0, "forest");
        grant_pool(&mut e, 0);
        let before = pool(&e, 0);

        let command = cycle_command(&e, card);
        semantic::accepted(&mut e, 0, &command);
        resolve_entire_stack_two_player(&mut e);

        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{}: cycling discards the card as a cost and it ends in the graveyard",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before - 1 + 1,
            "{}: cycling discards one card and draws one",
            case.id
        );
        assert!(
            e.state.players[0].hand.contains(&top),
            "{}: the drawn card is the top of the library",
            case.id
        );
        assert_eq!(
            pool(&e, 0),
            (
                before.0,
                before.1,
                before.2,
                before.3,
                before.4,
                before.5 - 2
            ),
            "{}: cycling costs exactly {{2}}",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q108_cycling_spells_reject_cycling_outside_the_hand() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(108_011_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        let slot = hand_index_for_card(&e, 0, case.id);
        grant_pool(&mut e, 0);
        // Cast it. A sorcery or creature leaves the stack for its own zone, never the hand, so the
        // same object may no longer be cycled from hand. Beneath the Sands parks a library-search
        // choice on resolution, so complete it first: otherwise a pending-choice guard would be
        // the reason the later activation is rejected and the test would pass for the wrong reason.
        semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
        // Drive passes until the search choice appears (Beneath the Sands only), then answer it.
        for _ in 0..40 {
            let priority = e.state.priority_player_id();
            let batch = semantic::accepted(&mut e, priority, &pass());
            if let Some(choice) = find_resolution_choice(&batch) {
                let pick = choice
                    .candidate_object_ids
                    .first()
                    .copied()
                    .into_iter()
                    .collect();
                semantic::accepted(&mut e, 0, &submit_resolution_choice(pick));
                break;
            }
            if e.state.stack.is_empty() && e.state.pending_resolution.is_none() {
                break;
            }
        }
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.state.pending_resolution.is_none(),
            "{}: no resolution is pending before the cycling attempt",
            case.id
        );
        let after_cast = e.state.objects[&card].zone;
        assert_ne!(
            after_cast,
            Zone::Hand,
            "{}: the cast leaves the hand",
            case.id
        );
        grant_pool(&mut e, 0);
        let command = cycle_command(&e, card);
        let rejected = e.apply_command(0, &command);
        assert!(
            rejected.is_err(),
            "{}: cycling is a hand-only ability",
            case.id
        );
        assert_eq!(
            e.state.objects[&card].zone, after_cast,
            "{}: the rejected activation does not move the card",
            case.id
        );
    }
}

#[test]
fn q108_cycling_spells_reject_cycling_without_the_printed_cost() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(108_012_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        // Empty the pool: {2} must be paid.
        {
            let pool = e.state.players[0].mana_pool.ordinary_mut();
            pool.white = 0;
            pool.blue = 0;
            pool.black = 0;
            pool.red = 0;
            pool.green = 0;
            pool.colorless = 0;
        }
        let command = cycle_command(&e, card);
        let rejected = e.apply_command(0, &command);
        assert!(
            rejected.is_err(),
            "{}: cycling cannot be activated for free",
            case.id
        );
        assert!(
            e.state.players[0].hand.contains(&card),
            "{}: the rejected activation leaves the card in hand",
            case.id
        );
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Hand,
            "{}: a rejected cycling cost does not discard",
            case.id
        );
    }
}

#[test]
fn q108_beneath_the_sands_searches_a_basic_land_onto_the_battlefield_tapped() {
    let mut e = engine(108_013_001);
    inject_card_into_hand(&mut e, 0, "beneath_the_sands");
    let slot = hand_index_for_card(&e, 0, "beneath_the_sands");
    grant_pool(&mut e, 0);
    // Seed a nonbasic land on top so the offered set is discriminating: only the basic land may
    // be found.
    let nonbasic = put_on_top(&mut e, 0, "evolving_wilds");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    let choice = drive_to_choice(&mut e);
    assert!(
        !choice.candidate_object_ids.contains(&nonbasic),
        "the nonbasic land is not a legal search result"
    );
    let land = *choice
        .candidate_object_ids
        .first()
        .expect("a basic land to find");
    let found = e.state.objects[&land].card_id.clone();
    assert!(
        tricerules_cards::registry::global()
            .get(&found)
            .expect("registered basic land")
            .primary_face()
            .supertypes
            .iter()
            .any(|s| s == "Basic"),
        "the found card is a basic land, not merely a land"
    );
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![land]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&land].zone,
        Zone::Battlefield,
        "Beneath the Sands puts the basic land onto the battlefield"
    );
    assert!(
        e.state.objects[&land].tapped,
        "Beneath the Sands puts the basic land onto the battlefield tapped"
    );
}

#[test]
fn q108_floodwaters_bounces_up_to_two_creatures_and_zero_is_legal() {
    let mut e = engine(108_014_001);
    let bears = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let lions = inject_creature_with_stats(&mut e, 1, "savannah_lions", 2, 1);
    inject_card_into_hand(&mut e, 0, "floodwaters");
    let slot = hand_index_for_card(&e, 0, "floodwaters");
    grant_pool(&mut e, 0);
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(slot, [target_object(bears), target_object(lions)].concat()),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Hand,
        "Floodwaters returns the first chosen creature to its owner's hand"
    );
    assert_eq!(
        e.state.objects[&lions].zone,
        Zone::Hand,
        "Floodwaters returns the second chosen creature to its owner's hand"
    );

    // "Up to two" admits zero targets.
    let mut e = engine(108_015_001);
    let card = inject_card_into_hand(&mut e, 0, "floodwaters");
    let slot = hand_index_for_card(&e, 0, "floodwaters");
    grant_pool(&mut e, 0);
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "Floodwaters with no targets still resolves and goes to the graveyard"
    );
}

fn advance_main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in beginning of combat");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes in beginning of combat");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
}

/// Puts the printed attacker onto the battlefield and drives to the declare-blockers step, the
/// same reviewed sequence `max_one_blocker_batch` uses for block-restriction fixtures.
fn reach_blockers(e: &mut GameEngine, card_id: &str) -> u32 {
    // The dev move requires the card to exist in a player zone first.
    inject_card_into_hand(e, 0, card_id);
    let attacker = move_ready_to_battlefield(e, 0, card_id);
    advance_main1_to_declare_attackers(e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after declaring attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes after attackers are declared");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers,
        "the fixture reached the declare-blockers step"
    );
    attacker
}

fn block_engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("forest", &[]), deck_with("island", &[])]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

#[test]
fn q108_greater_sandwurm_cannot_be_blocked_by_power_two_or_less() {
    // The rejected declaration gets its own engine: a rejected DeclareBlockers consumes the step's
    // window, exactly as the reviewed max_one_blocker fixture documents.
    let mut rejected_engine = block_engine(108_016_001);
    let small = inject_creature_with_stats(&mut rejected_engine, 1, "grizzly_bears", 2, 2);
    let wurm = reach_blockers(&mut rejected_engine, "greater_sandwurm");
    let error = rejected_engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: wurm,
                blocker_id: small,
            }]),
        )
        .expect_err("a power-2 creature cannot block Greater Sandwurm");
    assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
    assert!(
        rejected_engine
            .state
            .combat
            .as_ref()
            .expect("combat")
            .blockers
            .is_empty(),
        "no partial block is recorded for the rejected declaration"
    );

    // The accepted declaration: a 3/3 may block.
    let mut accepted_engine = block_engine(108_016_002);
    let large = inject_creature_with_stats(&mut accepted_engine, 1, "craw_wurm", 3, 3);
    let wurm = reach_blockers(&mut accepted_engine, "greater_sandwurm");
    accepted_engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: wurm,
                blocker_id: large,
            }]),
        )
        .expect("a power-3 creature may block Greater Sandwurm");
    assert!(
        accepted_engine
            .state
            .combat
            .as_ref()
            .expect("combat")
            .blockers
            .values()
            .any(|group| group.contains(&large)),
        "the power-3 blocker is recorded"
    );
}

#[test]
fn q108_greater_sandwurm_stays_blocked_after_the_blocker_shrinks() {
    // The pinned 2020-04-17 ruling: "Once a creature with power 3 or greater has blocked Greater
    // Sandwurm, changing the power of the blocking creature won't cause Greater Sandwurm to become
    // unblocked." The fixture shrinks a legal 3-power blocker to power 2 -- below the printed
    // restriction -- with a real layer-7b continuous effect, so the block would be illegal to
    // declare at that power but must survive the change.
    let mut e = block_engine(108_017_001);
    let blocker = inject_creature_with_stats(&mut e, 1, "craw_wurm", 3, 3);
    let wurm = reach_blockers(&mut e, "greater_sandwurm");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: wurm,
            blocker_id: blocker,
        }]),
    )
    .expect("a power-3 creature may block");
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .blockers
            .values()
            .any(|group| group.contains(&blocker)),
        "the block is recorded"
    );
    // Shrink the blocker below the restriction bound with a rules-level effect; the block must
    // stand. This mirrors the reviewed `blocked_by_power_two_batch` fixture.
    e.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(blocker),
        kind: ContinuousEffectKind::Layer7bSetPt {
            power: 2,
            toughness: 3,
        },
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: e.state.command_index,
    });
    assert_eq!(
        e.effective_power(blocker),
        Some(2),
        "the blocker's power is now below the printed restriction bound"
    );
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .blockers
            .values()
            .any(|group| group.contains(&blocker)),
        "changing the blocker's power does not undo the legal block"
    );
}
