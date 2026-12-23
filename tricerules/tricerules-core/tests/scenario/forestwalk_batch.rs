//! Actual-card scenarios for the reviewed forestwalk creature family.
//!
//! Expectations are printed Oracle values. CR 702.14a-c define landwalk as an evasion ability:
//! a creature with forestwalk can't be blocked while the defending player controls a Forest.
//! CR 509.1b requires every applicable blocking restriction to hold. The cards have no other
//! abilities, costs, triggers or targets.
use super::helpers::advance_landwalk_attack_to_manual_blocks;
use super::helpers::*;

struct Case {
    id: &'static str,
}

fn cases() -> Vec<Case> {
    vec![
        Case { id: "cat_warriors" },
        Case {
            id: "elite_cat_warrior",
        },
        Case { id: "emerald_oryx" },
        Case {
            id: "heartwood_treefolk",
        },
        Case {
            id: "jukai_messenger",
        },
        Case {
            id: "koths_courier",
        },
        Case { id: "leaf_dancer" },
        Case { id: "lynx" },
        Case {
            id: "rushwood_dryad",
        },
        Case {
            id: "slinking_serpent",
        },
        Case {
            id: "somberwald_dryad",
        },
        Case { id: "willow_dryad" },
        Case {
            id: "zendikar_farguide",
        },
        Case {
            id: "zodiac_monkey",
        },
        Case {
            id: "zodiac_rabbit",
        },
        Case { id: "zodiac_tiger" },
    ]
}

fn game_start_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
    GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine")
}

#[test]
fn forestwalk_batch_cards_cannot_be_blocked_while_defender_controls_a_forest() {
    for (case_index, case) in cases().into_iter().enumerate() {
        let mut e = game_start_engine(761_000 + case_index as u64);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        inject_permanent_on_battlefield(&mut e, 1, "forest");
        let (attacker, vanilla) = advance_landwalk_attack_to_manual_blocks(&mut e, case.id);
        let err = e
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: blocker,
                }]),
            )
            .expect_err("forestwalk attacker must reject a block while defender controls Forest");
        assert!(
            err.to_string().contains("evasion"),
            "{}: unexpected error: {err}",
            case.id
        );
        assert!(
            !e.state.combat.as_ref().expect("combat").blockers_declared,
            "{}: rejected block leaves blockers undeclared",
            case.id
        );
        let _ = vanilla;
    }
}

#[test]
fn forestwalk_batch_cards_can_be_blocked_without_a_forest() {
    for (case_index, case) in cases().into_iter().enumerate() {
        let mut e = game_start_engine(762_000 + case_index as u64);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        inject_permanent_on_battlefield(&mut e, 1, "island");
        let (attacker, _vanilla) = advance_landwalk_attack_to_manual_blocks(&mut e, case.id);
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("forestwalk is inactive without a defending Forest");
    }
}
