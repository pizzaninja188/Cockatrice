//! Registry conformance for Torpor Orb and Doorkeeper Thrull (#354).
//!
//! Each card's suppression is one `EnteringDoesntCauseTriggers` static that applies to every
//! player's triggered abilities (CR 603.2 / 603.6a); only the entering-permanent filter differs.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    PermanentEventFilter, PermanentTypeFilter, RelativePlayerSet, StaticAbilityDef,
};
use tricerules_cards::{AbilityPresentation, Keyword, Layout};

fn of_type(permanent_type: PermanentTypeFilter) -> PermanentEventFilter {
    PermanentEventFilter {
        permanent_type: Some(permanent_type),
        ..PermanentEventFilter::default()
    }
}

fn suppression(entering: PermanentEventFilter) -> StaticAbilityDef {
    StaticAbilityDef::EnteringDoesntCauseTriggers {
        entering,
        ability_controllers: RelativePlayerSet::All,
    }
}

#[test]
fn entering_trigger_suppression_maps_torpor_orb() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("torpor_orb").expect("Torpor Orb");
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(registry.id_for_name("Torpor Orb"), Some("torpor_orb"));
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "torpor_orb");
    assert_eq!(face.mana_cost.to_string(), "{2}");
    assert_eq!(face.types, ["Artifact"]);
    assert!(face.supertypes.is_empty());
    assert_eq!((face.power, face.toughness), (None, None));
    assert!(face.keywords.is_empty());
    assert!(face.triggered_abilities.is_empty());
    assert!(face.activated_abilities.is_empty());
    let [ability] = face.static_abilities.as_slice() else {
        panic!("Torpor Orb has exactly one static ability");
    };
    assert_eq!(ability.ability_id.as_str(), "static_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(ability.condition.is_none());
    assert_eq!(
        ability.definition,
        suppression(of_type(PermanentTypeFilter::Creature))
    );
}

#[test]
fn entering_trigger_suppression_maps_doorkeeper_thrull() {
    let registry = tricerules_cards::registry::global();
    let definition = registry
        .get("doorkeeper_thrull")
        .expect("Doorkeeper Thrull");
    assert_eq!(definition.layout, Layout::Normal);
    assert_eq!(
        registry.id_for_name("Doorkeeper Thrull"),
        Some("doorkeeper_thrull")
    );
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "doorkeeper_thrull");
    assert_eq!(face.mana_cost.to_string(), "{1}{W}");
    assert_eq!(face.types, ["Creature", "Thrull"]);
    assert!(face.supertypes.is_empty());
    assert_eq!((face.power, face.toughness), (Some(1), Some(2)));
    assert_eq!(face.keywords, [Keyword::Flash, Keyword::Flying]);
    assert!(face.triggered_abilities.is_empty());
    assert!(face.activated_abilities.is_empty());
    let [ability] = face.static_abilities.as_slice() else {
        panic!("Doorkeeper Thrull has exactly one static ability");
    };
    assert_eq!(ability.ability_id.as_str(), "static_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(ability.condition.is_none());
    assert_eq!(
        ability.definition,
        suppression(PermanentEventFilter {
            any_of: Some(vec![
                of_type(PermanentTypeFilter::Artifact),
                of_type(PermanentTypeFilter::Creature),
            ]),
            ..PermanentEventFilter::default()
        })
    );
}

#[test]
fn entering_trigger_suppression_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in [
        (
            "torpor_orb",
            "Torpor Orb",
            "2fdc036d01c447f59200422b338ea773eed9f8dc7bf87dddacabe7b733708680",
        ),
        (
            "doorkeeper_thrull",
            "Doorkeeper Thrull",
            "73ee3e26f19dd090f9d0dade40a74f83416a107febde236af48af4bc144c3e4f",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields, [id, name, id, name, fingerprint], "{id}");
    }
}
