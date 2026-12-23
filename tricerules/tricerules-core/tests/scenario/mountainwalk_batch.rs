//! Actual-card scenarios for the reviewed Mountain landwalk creature family.
//!
//! Expectations are printed Oracle values. CR 702.14a-c define Mountain landwalk as an evasion ability: the creature can't be blocked while the defending player controls a Mountain. CR 509.1b requires every applicable blocking restriction to hold. The cards have no other abilities, costs, triggers or targets.
use super::helpers::advance_landwalk_attack_to_manual_blocks;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;

struct Case {
    id: &'static str,
}

fn cases() -> [Case; 12] {
    [
        Case {
            id: "canyon_wildcat",
        },
        Case {
            id: "cliff_threader",
        },
        Case {
            id: "dwarven_grunt",
        },
        Case {
            id: "glissas_courier",
        },
        Case {
            id: "goblin_mountaineer",
        },
        Case {
            id: "goblin_spelunkers",
        },
        Case {
            id: "hillcomber_giant",
        },
        Case {
            id: "mountain_goat",
        },
        Case { id: "rock_badger" },
        Case {
            id: "sokenzan_bruiser",
        },
        Case { id: "zodiac_dog" },
        Case { id: "zodiac_goat" },
    ]
}

fn game_start_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("mountain", &[])]);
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
fn mountainwalk_batch_cards_cannot_be_blocked_while_defender_controls_a_mountain() {
    for (case_index, case) in cases().into_iter().enumerate() {
        let mut e = game_start_engine(772_000 + case_index as u64);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        inject_permanent_on_battlefield(&mut e, 1, "mountain");
        let (attacker, _vanilla) = advance_landwalk_attack_to_manual_blocks(&mut e, case.id);
        let err = e
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: blocker,
                }]),
            )
            .expect_err(
                "landwalk attacker must reject a block while defender controls its land type",
            );
        assert!(
            err.to_string().contains("evasion"),
            "{}: unexpected error: {err}",
            case.id
        );
        assert!(
            !e.state.combat.as_ref().expect("combat").blockers_declared,
            "{}: rejected block",
            case.id
        );
    }
}

#[test]
fn mountainwalk_batch_cards_can_be_blocked_without_a_mountain() {
    for (case_index, case) in cases().into_iter().enumerate() {
        let mut e = game_start_engine(773_000 + case_index as u64);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        inject_permanent_on_battlefield(&mut e, 1, "forest");
        let (attacker, _vanilla) = advance_landwalk_attack_to_manual_blocks(&mut e, case.id);
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("Mountain landwalk is inactive without its land type");
    }
}
