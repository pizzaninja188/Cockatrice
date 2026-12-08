//! Issue #518: actual-card scenarios for the once-per-combat "Whenever this creature becomes
//! blocked, it gets +X/+Y until end of turn." cohort.
//!
//! Expectations are printed Oracle values. CR 509.3c: "becomes blocked" triggers once per combat
//! however many creatures block, unlike the per-blocker "becomes blocked by a creature" of
//! CR 509.3d (Cave Tiger). CR 509.1h: the creature stays blocked if its blockers leave. CR
//! 611.2a/514.2 and 613.4c apply the self pump until end of turn.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::BlockPair;

struct Case {
    id: &'static str,
    body: (u32, u32),
    pump: (u32, u32),
}

fn cases() -> [Case; 7] {
    [
        Case {
            id: "deeproot_warrior",
            body: (2, 2),
            pump: (1, 1),
        },
        Case {
            id: "snorting_gahr",
            body: (3, 3),
            pump: (2, 2),
        },
        Case {
            id: "razorclaw_bear",
            body: (3, 3),
            pump: (2, 2),
        },
        Case {
            id: "norwood_warrior",
            body: (2, 2),
            pump: (1, 1),
        },
        Case {
            id: "slashing_tiger",
            body: (3, 3),
            pump: (2, 2),
        },
        Case {
            id: "deepwood_wolverine",
            body: (1, 1),
            pump: (2, 0),
        },
        Case {
            id: "trained_cheetah",
            body: (2, 2),
            pump: (1, 1),
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with(
            "forest",
            &[card, "cave_tiger", "grizzly_bears", "lightning_bolt"],
        ),
        deck_with(
            "forest",
            &[
                "grizzly_bears",
                "grizzly_bears",
                "grizzly_bears",
                "grizzly_bears",
            ],
        ),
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
    advance_to_declare_attackers(&mut e);
    e
}

fn body(e: &GameEngine, object: u32) -> (Option<u32>, Option<u32>) {
    (e.effective_power(object), e.effective_toughness(object))
}

fn pumped(case: &Case, times: u32) -> (Option<u32>, Option<u32>) {
    (
        Some(case.body.0 + times * case.pump.0),
        Some(case.body.1 + times * case.pump.1),
    )
}

/// Puts one Grizzly Bears per `(attacker, blocker count)` onto P1's battlefield, declares
/// `attackers`, then declares those blocks. Returns the blockers in declaration order.
fn declare_blocks(e: &mut GameEngine, attackers: &[u32], blocks: &[(u32, usize)]) -> Vec<u32> {
    let mut pairs = Vec::new();
    let mut blockers = Vec::new();
    for (attacker, count) in blocks {
        for _ in 0..*count {
            let blocker = move_ready_to_battlefield(e, 1, "grizzly_bears");
            blockers.push(blocker);
            pairs.push(BlockPair {
                attacker_id: *attacker,
                blocker_id: blocker,
            });
        }
    }
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare the attackers");
    pass_both_players(e);
    e.apply_scenario_command(1, &declare_blockers(pairs))
        .expect("declare the blockers");
    blockers
}

#[test]
fn issue_518_cards_pump_once_when_blocked_by_one_creature() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(518_001_000 + index as u64, case.id);
        let attacker = move_ready_to_battlefield(&mut e, 0, case.id);
        let blockers = declare_blocks(&mut e, &[attacker], &[(attacker, 1)]);
        assert_eq!(e.state.stack.len(), 1, "{}: one trigger", case.id);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            body(&e, attacker),
            pumped(case, 1),
            "{}: printed pump",
            case.id
        );
        assert_eq!(
            body(&e, blockers[0]),
            (Some(2), Some(2)),
            "{}: the blocker is unaffected",
            case.id
        );
    }
}

#[test]
fn issue_518_cards_trigger_once_however_many_creatures_block() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(518_002_000 + index as u64, case.id);
        let attacker = move_ready_to_battlefield(&mut e, 0, case.id);
        let tiger = move_ready_to_battlefield(&mut e, 0, "cave_tiger");
        declare_blocks(&mut e, &[attacker, tiger], &[(attacker, 2), (tiger, 2)]);
        answer_trigger_order_in_engine_order(&mut e);
        let sources: Vec<Option<u32>> = e
            .state
            .stack
            .iter()
            .map(|item| item.source_permanent_id)
            .collect();
        assert_eq!(
            sources.iter().filter(|s| **s == Some(attacker)).count(),
            1,
            "{}: CR 509.3c one trigger for two blockers",
            case.id
        );
        assert_eq!(
            sources.iter().filter(|s| **s == Some(tiger)).count(),
            2,
            "{}: Cave Tiger's CR 509.3d trigger still fires per blocker",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(body(&e, attacker), pumped(case, 1), "{}: one pump", case.id);
        assert_eq!(
            body(&e, tiger),
            (Some(4), Some(4)),
            "{}: Cave Tiger gets +1/+1 per blocker",
            case.id
        );
    }
}

#[test]
fn issue_518_cards_do_not_trigger_when_unblocked_or_blocking() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(518_003_000 + index as u64, case.id);
        let attacker = move_ready_to_battlefield(&mut e, 0, case.id);
        let blocked_bears = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
        declare_blocks(&mut e, &[attacker, blocked_bears], &[(blocked_bears, 1)]);
        assert!(
            e.state.stack.is_empty(),
            "{}: another attacker becoming blocked does not trigger it",
            case.id
        );
        assert_eq!(
            body(&e, attacker),
            pumped(case, 0),
            "{}: unblocked",
            case.id
        );
    }

    // The card as a blocker does not become blocked.
    let case = &cases()[0];
    let decks = Some(vec![
        deck_with("forest", &["grizzly_bears"]),
        deck_with("forest", &[case.id]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        518_003_100,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    let attacker = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = move_ready_to_battlefield(&mut e, 1, case.id);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the blocker");
    assert!(e.state.stack.is_empty(), "blocking is not becoming blocked");
    assert_eq!(body(&e, blocker), pumped(case, 0));
}

#[test]
fn issue_518_trigger_resolves_and_attacker_stays_blocked_after_its_blocker_leaves() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(518_004_000 + index as u64, case.id);
        let attacker = move_ready_to_battlefield(&mut e, 0, case.id);
        let blockers = declare_blocks(&mut e, &[attacker], &[(attacker, 1)]);
        assert_eq!(e.state.stack.len(), 1, "{}: one trigger", case.id);

        ensure_in_hand(&mut e, 0, "lightning_bolt");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 0, "lightning_bolt");
        e.apply_scenario_command(0, &cast_spell(slot, target_object(blockers[0])))
            .unwrap_or_else(|error| panic!("{}: bolt the blocker: {error:?}", case.id));
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&blockers[0]].zone,
            Zone::Graveyard,
            "{}: the only blocker leaves before the trigger resolves",
            case.id
        );
        assert_eq!(e.state.stack.len(), 1, "{}: the trigger remains", case.id);

        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            body(&e, attacker),
            pumped(case, 1),
            "{}: the trigger needs no blocker to resolve",
            case.id
        );
        while e.state.turn_step != TurnStep::EndCombat {
            pass_priority_round(&mut e);
        }
        assert_eq!(
            e.state.players[1].life, 20,
            "{}: CR 509.1h a blocked creature with no blockers deals no damage",
            case.id
        );
    }
}

/// CR 702.19d: a blocked trampler whose blockers all left assigns all its damage to the defending
/// player, the exception to CR 510.1c covered by the cohort scenario above.
#[test]
fn issue_518_blocked_trampler_with_no_blockers_left_damages_the_defender() {
    let decks = Some(vec![
        deck_with("forest", &["colossal_dreadmaw", "lightning_bolt"]),
        deck_with("forest", &["grizzly_bears"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        518_005_000,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    let attacker = move_ready_to_battlefield(&mut e, 0, "colossal_dreadmaw");
    let blockers = declare_blocks(&mut e, &[attacker], &[(attacker, 1)]);
    assert!(
        e.state.stack.is_empty(),
        "Colossal Dreadmaw has no block trigger"
    );
    ensure_in_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(blockers[0])))
        .expect("bolt the blocker");
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&blockers[0]].zone, Zone::Graveyard);
    assert!(
        e.state
            .combat
            .as_ref()
            .is_some_and(|c| c.is_blocked(attacker)),
        "CR 509.1h: still blocked"
    );
    while e.state.turn_step != TurnStep::EndCombat {
        pass_priority_round(&mut e);
    }
    assert_eq!(
        e.state.players[1].life, 14,
        "all 6 trample damage to the player"
    );
}
