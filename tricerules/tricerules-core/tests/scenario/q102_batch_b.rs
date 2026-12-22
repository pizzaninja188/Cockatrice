//! Actual-card scenarios for the queue-v102 "raid counters" cohort: Rigging Runner, Storm Fleet
//! Aerialist and War-Name Aspirant.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value read
//! back from the engine.
//!
//! CR 603.4/508.1: raid evaluates the whole turn — it remembers any creature that attacked, whether
//! or not it is still on the battlefield, and counts the fact of an attack rather than attackers.
//! CR 614.1c/614.12: the +1/+1 counter is applied by the entry replacement. CR 509.1b/613.1g: a
//! declared blocker must satisfy the attacker's restriction using current power, and once a block
//! is legal it stays legal even if the blocker's power later drops.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::{TurnStep, Zone};

struct Case {
    id: &'static str,
    /// Printed mana value.
    mana_value: u32,
    /// Printed body.
    body: (i32, i32),
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "rigging_runner",
            // {R}
            mana_value: 1,
            body: (1, 1),
        },
        Case {
            id: "storm_fleet_aerialist",
            // {1}{U}
            mana_value: 2,
            body: (1, 2),
        },
        Case {
            id: "war-name_aspirant",
            // {1}{R}
            mana_value: 2,
            body: (2, 1),
        },
    ]
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[deck_card]),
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

/// Resolve to main phase 2 of the current turn after declaring one attacker, so raid is true.
fn to_raid_main2(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    let attacker = battlefield_object_for_card(e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare an attacker for raid");
    for _ in 0..20 {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass through combat");
        if e.state.turn_step == TurnStep::Main2 {
            return;
        }
    }
    panic!("combat did not reach main2");
}

fn move_to_battlefield(e: &mut GameEngine, card: &str) -> u32 {
    move_ready_to_battlefield(e, 0, card)
}

fn counter_count(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object].counter_count(CounterKind::PlusOnePlusOne)
}

fn printed_mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

#[test]
fn q102_raid_counters_canary_rigging_runner_enters_with_a_counter_after_attacking() {
    let case = &cases()[0];
    let mut e = engine(102_020_001, case.id);
    inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    to_raid_main2(&mut e);
    let runner = move_to_battlefield(&mut e, case.id);
    assert_eq!(
        counter_count(&e, runner),
        1,
        "raid adds exactly one +1/+1 counter after an attack (CR 614.1c)"
    );
    assert_eq!(
        (e.effective_power(runner), e.effective_toughness(runner)),
        (Some(2), Some(2)),
        "the printed 1/1 plus one +1/+1 counter is a 2/2"
    );
    assert_eq!(
        printed_mana_value(case.id),
        case.mana_value,
        "the printed mana value is 1"
    );
}

#[test]
fn q102_raid_counters_canary_hardest_war_name_aspirant_legal_block_persists_when_the_blocker_shrinks(
) {
    // The hardest member: two printed statics, and the pinned 2014-09-20 ruling fixes the
    // post-block power change. A power-2 blocker is legal against the "power 1 or less" restriction;
    // shrinking it to power 1 afterwards must not undo the block.
    let case = &cases()[2];
    let mut e = engine(102_020_002, case.id);
    let aspirant = move_to_battlefield(&mut e, case.id);
    assert_eq!(
        counter_count(&e, aspirant),
        0,
        "no attack this turn, so no raid counter"
    );
    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("begin combat");
    e.apply_scenario_command(0, &pass()).expect("ap");
    e.apply_scenario_command(1, &pass()).expect("nap");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![aspirant]))
        .expect("attack with a 2/1");
    // The engine prompts for blockers; a power-2 blocker satisfies "can't be blocked by power 1
    // or less" because the compared power is 2.
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes priority");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![tricerules_proto::ruled::v1::BlockPair {
            attacker_id: aspirant,
            blocker_id: blocker,
        }]),
    )
    .expect("a power-2 blocker is legal");
    assert_eq!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .blockers
            .get(&aspirant)
            .cloned(),
        Some(vec![blocker]),
        "the engine records the legal block"
    );
    // Shrink the blocker to power 1 through the same layer-7 pipeline `can_block` reads. Writing
    // the raw `GameObject::power` field would be invisible to a broken implementation that compared
    // printed power, so the continuous effect is what makes the later state a real recheck.
    e.state
        .continuous_effects
        .push(tricerules_core::ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: tricerules_core::AffectedScope::Single(blocker),
            kind: tricerules_cards::ContinuousEffectKind::Layer7bSetPt {
                power: 1,
                toughness: 2,
            },
            condition: None,
            duration: tricerules_cards::EffectDuration::UntilEndOfTurn,
            timestamp: e.state.command_index,
        });
    assert_eq!(
        e.effective_power(blocker),
        Some(1),
        "the blocker's current power is now 1"
    );
    // Let one command boundary pass, then recheck: the block must survive the characteristic
    // change (pinned 2014-09-20). A combat participant that was dropped by a power recheck fails
    // here even though it passed the first read.
    e.apply_scenario_command(0, &pass())
        .expect("priority passes after the block");
    assert_eq!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .blockers
            .get(&aspirant)
            .cloned(),
        Some(vec![blocker]),
        "the legal block is not undone by the later power change (pinned 2014-09-20)"
    );
    assert_eq!(
        e.effective_power(blocker),
        Some(1),
        "the blocker is still power 1 after the boundary"
    );
}

#[test]
fn q102_raid_counters_members_apply_the_printed_counter() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(102_020_100 + index as u64, case.id);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        to_raid_main2(&mut e);
        // The pinned ruling: the attacker itself need not remain; the fact of the attack is enough.
        e.state.players[0]
            .battlefield
            .retain(|oid| *oid != attacker);
        e.state.objects.get_mut(&attacker).expect("attacker").zone = Zone::Graveyard;
        e.state.players[0].graveyard.push(attacker);
        let permanent = move_to_battlefield(&mut e, case.id);
        assert_eq!(
            counter_count(&e, permanent),
            1,
            "{}: one +1/+1 counter after an attack, even though the attacker has left",
            case.id
        );
        let (power, toughness) = (
            e.effective_power(permanent),
            e.effective_toughness(permanent),
        );
        assert_eq!(
            (power, toughness),
            (
                Some(u32::try_from(case.body.0 + 1).expect("power")),
                Some(u32::try_from(case.body.1 + 1).expect("toughness")),
            ),
            "{}: the printed body plus one counter",
            case.id
        );
        assert_eq!(
            printed_mana_value(case.id),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
    }
}

#[test]
fn q102_raid_counters_without_an_attack_does_not_add_the_counter() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(102_020_200 + index as u64, case.id);
        let permanent = move_to_battlefield(&mut e, case.id);
        assert_eq!(
            counter_count(&e, permanent),
            0,
            "{}: raid is false in a turn with no attack (CR 508.1)",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (
                Some(u32::try_from(case.body.0).expect("power")),
                Some(u32::try_from(case.body.1).expect("toughness")),
            ),
            "{}: the printed body with no counter",
            case.id
        );
    }
}

#[test]
fn q102_raid_counters_adds_exactly_one_counter_regardless_of_attacker_count() {
    // The pinned ruling: raid cares only that a creature attacked, not how many. Two attackers must
    // still add one counter, so a per-attacker implementation fails.
    let case = &cases()[0];
    let mut e = engine(102_020_003, case.id);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass()).expect("ap");
    e.apply_scenario_command(1, &pass()).expect("nap");
    e.apply_scenario_command(0, &declare_attackers(vec![first, second]))
        .expect("attack with two creatures");
    for _ in 0..20 {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass()).expect("pass");
        if e.state.turn_step == TurnStep::Main2 {
            break;
        }
    }
    let permanent = move_to_battlefield(&mut e, case.id);
    assert_eq!(
        counter_count(&e, permanent),
        1,
        "two attackers still add exactly one counter"
    );
}

#[test]
fn q102_raid_counters_war_name_aspirant_rejects_a_power_one_blocker() {
    // The printed restriction is "can't be blocked by creatures with power 1 or less", so a 1/1
    // blocker is illegal while the attacker's own power is 2. The published legal-block pair list is
    // the authoritative signal: with a legal power-2 blocker also present, the engine still offers
    // the strong pair and withholds the weak one, which a bare error from an auto-declined step
    // cannot establish.
    let case = &cases()[2];
    let mut e = engine(102_020_004, case.id);
    let aspirant = move_to_battlefield(&mut e, case.id);
    let weak = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 1);
    let strong = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("begin combat");
    e.apply_scenario_command(0, &pass()).expect("ap");
    e.apply_scenario_command(1, &pass()).expect("nap");
    e.apply_scenario_command(0, &declare_attackers(vec![aspirant]))
        .expect("attack");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    // The defender's own pass advances the step; the legal-pair offer is read after that, exactly
    // as the shipped blocked_by_power_two_batch cohort does.
    e.apply_scenario_command(1, &pass())
        .expect("defender passes priority");
    assert_eq!(
        e.state.turn_step,
        TurnStep::DeclareBlockers,
        "the engine is in the declare-blockers step"
    );
    let pairs = &e.initial_response_batch().legal_by_player[&1].legal_block_pairs;
    assert!(
        pairs
            .iter()
            .any(|pair| pair.attacker_id == aspirant && pair.blocker_id == strong),
        "a power-2 creature is a legal blocker"
    );
    assert!(
        !pairs
            .iter()
            .any(|pair| pair.attacker_id == aspirant && pair.blocker_id == weak),
        "a power-1 creature is not a legal blocker (CR 509.1b)"
    );
    let attempt = e.apply_scenario_command(
        1,
        &declare_blockers(vec![tricerules_proto::ruled::v1::BlockPair {
            attacker_id: aspirant,
            blocker_id: weak,
        }]),
    );
    assert!(
        attempt.is_err(),
        "the engine rejects the weak pair that it already withheld from the legal list"
    );
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .blockers
            .get(&aspirant)
            .is_none_or(|blockers| !blockers.contains(&weak)),
        "the weak creature never becomes a declared blocker"
    );
}
