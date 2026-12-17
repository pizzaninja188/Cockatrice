//! Issue #355: "End the turn" (CR 725.1) through Time Stop, Ultima and Sundial of the Infinite.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    ActivationTiming, ObjectFilter, PermanentTypeFilter, RelativePlayerSet, SpellEffectKind,
    TargetKind,
};
use tricerules_cards::{AbilityCost, AbilityPresentation, GameCondition};

#[test]
fn issue_355_registers_complete_time_stop() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name("Time Stop"), Some("time_stop"));
    let face = FaceExpectation {
        id: "time_stop",
        name: "Time Stop",
        face_id: "time_stop",
        mana_cost: "{4}{U}{U}",
        types: &["Instant"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    assert_eq!(face.spell_effect, [SpellEffectKind::EndTheTurn]);
    assert!(face.targeting.is_none(), "ending the turn targets nothing");
}

#[test]
fn issue_355_registers_complete_ultima() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name("Ultima"), Some("ultima"));
    let face = FaceExpectation {
        id: "ultima",
        name: "Ultima",
        face_id: "ultima",
        mana_cost: "{3}{W}{W}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    assert_eq!(
        face.spell_effect,
        [
            SpellEffectKind::DestroyAll {
                kind: ObjectFilter {
                    kind: TargetKind::AnyPermanent,
                    permanent_types: vec![
                        PermanentTypeFilter::Artifact,
                        PermanentTypeFilter::Creature,
                    ],
                    ..ObjectFilter::default()
                },
                prevent_regeneration: false,
            },
            SpellEffectKind::EndTheTurn,
        ],
        "destroy every artifact and creature, then end the turn"
    );
    assert!(face.targeting.is_none());
}

#[test]
fn issue_355_registers_complete_sundial_of_the_infinite() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(
        registry.id_for_name("Sundial of the Infinite"),
        Some("sundial_of_the_infinite")
    );
    let face = FaceExpectation {
        id: "sundial_of_the_infinite",
        name: "Sundial of the Infinite",
        face_id: "sundial_of_the_infinite",
        mana_cost: "{2}",
        types: &["Artifact"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(
        matches!(
            ability.costs.as_slice(),
            [AbilityCost::Mana(cost), AbilityCost::Tap] if cost.to_string() == "{1}"
        ),
        "{:?}",
        ability.costs
    );
    assert_eq!(
        ability.conditions,
        [GameCondition::ActivePlayer {
            players: RelativePlayerSet::Controller
        }],
        "activate only during your turn"
    );
    assert_eq!(
        ability.timing,
        ActivationTiming::Normal,
        "any time you have priority in your turn, upkeep included"
    );
    assert_eq!(ability.effect, [SpellEffectKind::EndTheTurn]);
    assert!(!ability.is_mana_ability());
}

#[test]
fn issue_355_end_the_turn_round_trips_as_a_bare_instruction() {
    let parsed: SpellEffectKind = ron::from_str("EndTheTurn").expect("parse");
    assert_eq!(parsed, SpellEffectKind::EndTheTurn);
    assert_eq!(ron::to_string(&parsed).expect("serialize"), "EndTheTurn");
}
