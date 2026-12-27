//! Issue #404: Fear of Missing Out and Aurelia, the Warleader, the first consumers of the
//! `AdditionalCombatPhase` instruction (CR 500.8) and of the "attacks for the first time each
//! turn" qualifier on `WheneverSelfAttacks`.

use tricerules_cards::TriggerCondition;

const FIRST_ATTACK_EACH_TURN: TriggerCondition = TriggerCondition::WheneverSelfAttacks {
    minimum_other_attackers: 0,
    first_time_each_turn: true,
    others_have_greater_power: false,
};

#[test]
fn issue_404_first_attack_qualifier_round_trips_and_defaults_off() {
    let ordinary: TriggerCondition =
        ron::from_str("WheneverSelfAttacks(minimum_other_attackers: 0)").expect("ordinary");
    assert_eq!(
        ordinary,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert_eq!(
        ron::to_string(&ordinary).expect("serialize"),
        "WheneverSelfAttacks(minimum_other_attackers:0)",
        "existing definitions serialize unchanged"
    );
    let first: TriggerCondition = ron::from_str(
        "WheneverSelfAttacks(minimum_other_attackers: 0, first_time_each_turn: true)",
    )
    .expect("first attack each turn");
    assert_eq!(first, FIRST_ATTACK_EACH_TURN);
}
