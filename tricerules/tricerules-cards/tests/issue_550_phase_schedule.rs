//! Issue #550: "followed by an additional main phase", "after this main phase" and the
//! `CurrentPhase` condition, through Seize the Day, Genji Glove and Raph & Leo, Sibling Rivals.

use tricerules_cards::primitives::{AdditionalPhaseAnchor, CurrentPhaseCondition, SpellEffectKind};
use tricerules_cards::GameCondition;

const ADD_COMBAT_AFTER_THIS_PHASE: SpellEffectKind = SpellEffectKind::AdditionalCombatPhase {
    after: AdditionalPhaseAnchor::ThisPhase,
    followed_by_main_phase: false,
    only_attackers: None,
    count: 1,
    compels_removed_attackers: false,
};

#[test]
fn issue_550_additional_combat_shapes_round_trip_and_default_to_after_this_phase() {
    let plain: SpellEffectKind = ron::from_str("AdditionalCombatPhase()").expect("plain");
    assert_eq!(plain, ADD_COMBAT_AFTER_THIS_PHASE);
    assert_eq!(
        ron::to_string(&plain).expect("serialize"),
        "AdditionalCombatPhase()",
        "the defaults serialize as the bare shape"
    );
    let pair: SpellEffectKind =
        ron::from_str("AdditionalCombatPhase(after: ThisMainPhase, followed_by_main_phase: true)")
            .expect("combat then main");
    assert_eq!(
        ron::from_str::<SpellEffectKind>(&ron::to_string(&pair).expect("serialize"))
            .expect("round trip"),
        pair
    );
    for (condition, phase) in [
        (
            "CurrentPhase(phase: MainPhase)",
            CurrentPhaseCondition::MainPhase,
        ),
        (
            "CurrentPhase(phase: CombatPhase)",
            CurrentPhaseCondition::CombatPhase,
        ),
        (
            "CurrentPhase(phase: FirstCombatPhaseOfTurn)",
            CurrentPhaseCondition::FirstCombatPhaseOfTurn,
        ),
    ] {
        let parsed: GameCondition = ron::from_str(condition).expect(condition);
        assert_eq!(parsed, GameCondition::CurrentPhase { phase });
        assert!(parsed.validate().is_ok());
    }
    assert!(
        ron::from_str::<GameCondition>("CurrentPhase(phase: FirstMainPhase)").is_err(),
        "no card asks for the first main phase"
    );
}
