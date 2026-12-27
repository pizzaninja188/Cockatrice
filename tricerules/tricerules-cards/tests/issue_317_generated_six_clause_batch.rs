//! Registry and presentation conformance for issue #317.
//!
//! The six exact generator templates must register the six reviewed Standard identities with
//! their complete typed payloads: CR 508/603 attack triggers, CR 111/701.16 Treasure and Clue
//! tokens, CR 404/115 graveyard-card return targeting, CR 605/601.2h tap-creature mana costs, CR
//! 509.1b power-bounded blocking restrictions, CR 113.6/602 graveyard-zone activations, and the
//! Adventure two-face structure.

use tricerules_cards::primitives::{
    ObjectContributionKind, ObjectFilter, ObjectPaymentConstraint, PlayerRecipient,
    SpellEffectKind, TargetKind,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, AbilitySourceZone, Amount, TriggerCondition,
};

#[test]
fn issue_317_careening_mine_cart_keeps_crew_and_attacks_for_treasure() {
    let definition = tricerules_cards::registry::global()
        .get("careening_mine_cart")
        .expect("Careening Mine Cart");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "careening_mine_cart");
    assert_eq!(face.mana_cost.to_string(), "{3}");
    assert_eq!(face.types, ["Artifact", "Vehicle"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(3)));
    assert!(face.colors().is_empty());
    assert!(face.keywords.is_empty());

    let [crew] = face.activated_abilities.as_slice() else {
        panic!("Careening Mine Cart must keep exactly one Crew ability");
    };
    assert_eq!(crew.ability_id.as_str(), "activated_01");
    assert_eq!(crew.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(crew.source_zone, AbilitySourceZone::Battlefield);
    assert_eq!(
        crew.costs,
        [AbilityCost::TapPermanents {
            constraint: ObjectPaymentConstraint::AggregateMinimum {
                minimum: 1,
                contribution: ObjectContributionKind::CurrentPower,
            },
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                controller: tricerules_cards::primitives::TargetController::You,
                ..ObjectFilter::default()
            },
            exclude_source: true,
        }]
    );
    assert!(crew.targeting.is_none());

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Careening Mine Cart must have exactly one attack trigger");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert!(!ability.may);
    assert!(ability.intervening_if.is_none());
    assert_eq!(
        ability.effect,
        [SpellEffectKind::CreateTokens {
            token: "treasure".into(),
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }]
    );
    assert!(ability.targeting.is_none());
}
