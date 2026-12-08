//! Registry conformance for Red Herring (#349) and the Oracle-identity pin that separates it
//! from the same-name Mystery Booster 2 playtest card. Expectations are the printed Oracle
//! values of f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29: CR 702.10 (haste), 508.1d (must attack),
//! 602.2 / 701.21a (sacrifice as an activation cost) and 121.1 (draw).

use tricerules_cards::primitives::{
    AbilityCost, ActivationTiming, Amount, Keyword, PlayerRecipient, SpellEffectKind,
};
use tricerules_cards::{AbilityPresentation, Layout};

const ORACLE_ID: &str = "f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29";
const FINGERPRINT: &str = "c91268c36d1bdd76c6f670f77e00ba9f2a65e5c06559c47daadc37dd1c9547d0";

#[test]
fn issue_349_red_herring_maps_its_printed_lines_and_pins_its_oracle_identity() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("red_herring").expect("Red Herring");
    assert_eq!(registry.id_for_name("Red Herring"), Some("red_herring"));
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(
        definition.oracle_id.as_ref().map(|id| id.as_str()),
        Some(ORACLE_ID),
        "the name is shared with playtest Oracle 0e99efaf-…, so the identity is pinned"
    );
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "red_herring");
    assert_eq!(face.name, "Red Herring");
    assert_eq!(face.mana_cost.to_string(), "{1}{R}");
    assert_eq!(face.types, ["Artifact", "Creature", "Clue", "Fish"]);
    assert!(face.supertypes.is_empty());
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    assert_eq!(face.keywords, [Keyword::Haste], "Oracle line 1");

    let [must_attack] = face.static_abilities.as_slice() else {
        panic!("exactly the printed must-attack static");
    };
    assert!(
        crate::common::has_printed_must_attack(face),
        "Oracle line 2"
    );
    assert_eq!(
        must_attack.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );

    let [ability] = face.activated_abilities.as_slice() else {
        panic!("exactly the printed sacrifice ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(tricerules_cards::ManaCost::parse("{2}").expect("printed {2}")),
            AbilityCost::SacrificeSelf,
        ],
        "exactly {{2}} and the sacrifice, with no {{T}}"
    );
    assert_eq!(ability.timing, ActivationTiming::Normal);
    assert!(ability.conditions.is_empty() && ability.activation_limit.is_none());
    assert!(ability.targeting.is_none());
    assert_eq!(
        ability.effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    );
    assert!(face.triggered_abilities.is_empty() && face.spell_effect.is_empty());
}

#[test]
fn issue_349_red_herring_fingerprints_the_pinned_identity_not_the_playtest_card() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| line.starts_with("red_herring\t"))
        .expect("a fingerprint row exists once the pinned identity resolves");
    assert_eq!(
        row.split('\t').collect::<Vec<_>>(),
        [
            "red_herring",
            "Red Herring",
            "red_herring",
            "Red Herring",
            FINGERPRINT
        ]
    );
}
