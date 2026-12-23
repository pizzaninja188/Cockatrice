//! Actual-card scenarios for the reviewed Swampwalk creature family.
//!
//! Expectations are printed Oracle values. CR 702.14a-c define Swampwalk as an
//! evasion ability: the creature can't be blocked while the defending player
//! controls a Swamp. CR 509.1b requires every applicable blocking restriction.
use super::helpers::advance_landwalk_attack_to_manual_blocks;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;

struct Case {
    id: &'static str,
}

fn cases() -> [Case; 21] {
    [
        Case { id: "anaconda" },
        Case {
            id: "anurid_murkdiver",
        },
        Case { id: "bog_raiders" },
        Case {
            id: "bog_smugglers",
        },
        Case { id: "bog_tatters" },
        Case { id: "bog_wraith" },
        Case {
            id: "farbog_explorer",
        },
        Case { id: "lost_soul" },
        Case { id: "marsh_boa" },
        Case {
            id: "marsh_goblins",
        },
        Case {
            id: "marsh_threader",
        },
        Case { id: "moor_fiend" },
        Case {
            id: "plague_beetle",
        },
        Case {
            id: "pygmy_allosaurus",
        },
        Case {
            id: "raiding_nightstalker",
        },
        Case { id: "warthog" },
        Case { id: "wild_ox" },
        Case { id: "zodiac_ox" },
        Case { id: "zodiac_pig" },
        Case { id: "zodiac_rat" },
        Case { id: "zodiac_snake" },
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
fn swampwalk_batch_cards_cannot_be_blocked_while_defender_controls_a_swamp() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = game_start_engine(772_000 + index as u64);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        inject_permanent_on_battlefield(&mut e, 1, "swamp");
        let (attacker, _vanilla) = advance_landwalk_attack_to_manual_blocks(&mut e, case.id);
        let err = e
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: blocker,
                }]),
            )
            .expect_err("Swampwalk attacker must reject a block while defender controls a Swamp");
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
fn swampwalk_batch_cards_can_be_blocked_without_a_swamp() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = game_start_engine(773_000 + index as u64);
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
        .unwrap_or_else(|error| panic!("{}: legal block rejected: {error}", case.id));
        assert!(
            e.state.combat.as_ref().expect("combat").blockers_declared,
            "{}: block accepted",
            case.id
        );
    }
}
