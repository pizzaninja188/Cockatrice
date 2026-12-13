//! Issue #357: `StaticAbilityDef::ReplaceCounterPlacement` and its first new complete cards:
//! Loading Zone, Hardened Scales, Branching Evolution, Corpsejack Menace, Winding Constrictor and
//! Optimization Annex.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::StaticAbilityDef;
use tricerules_cards::{AbilityPresentation, CardFace};

const CREATURES_YOU_CONTROL: &str = "permanents: Some((controllers: Controller, \
     filter: (permanent_type: Some(Creature))))";

fn replacement(fields: &str) -> StaticAbilityDef {
    ron::from_str(&format!("ReplaceCounterPlacement(({fields}))"))
        .unwrap_or_else(|error| panic!("{fields}: {error}"))
}

/// Each static is one printed line, in order, with exactly the expected replacement.
fn assert_statics(face: &CardFace, expected: &[(u16, StaticAbilityDef)]) {
    assert_eq!(face.static_abilities.len(), expected.len(), "{}", face.name);
    for (ability, (line, definition)) in face.static_abilities.iter().zip(expected) {
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![*line]),
            "{}",
            face.name
        );
        assert_eq!(&ability.definition, definition, "{}", face.name);
    }
    assert!(face.activated_abilities.is_empty(), "{}", face.name);
    assert!(face.triggered_abilities.is_empty(), "{}", face.name);
}

#[test]
fn issue_357_loading_zone_doubles_counters_on_creatures_spacecraft_and_planets_and_has_warp() {
    let face = FaceExpectation {
        id: "loading_zone",
        name: "Loading Zone",
        face_id: "loading_zone",
        mana_cost: "{3}{G}",
        types: &["Enchantment"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    assert_eq!(
        face.warp_cost.as_ref().map(ToString::to_string).as_deref(),
        Some("{G}")
    );
    assert_statics(
        face,
        &[(
            1,
            replacement(
                "permanents: Some((controllers: Controller, filter: (any_of: Some([\
                 (permanent_type: Some(Creature)), (required_subtypes: [\"Spacecraft\"]), \
                 (required_subtypes: [\"Planet\"])])))), modification: Double",
            ),
        )],
    );
}

#[test]
fn issue_357_plus_one_plus_one_replacements_map_their_kind_scope_and_modification() {
    for (id, name, mana_cost, types, power_toughness, modification) in [
        (
            "hardened_scales",
            "Hardened Scales",
            "{G}",
            &["Enchantment"][..],
            None,
            "PlusOne",
        ),
        (
            "branching_evolution",
            "Branching Evolution",
            "{2}{G}",
            &["Enchantment"][..],
            None,
            "Double",
        ),
        (
            "corpsejack_menace",
            "Corpsejack Menace",
            "{2}{B}{G}",
            &["Creature", "Fungus"][..],
            Some((4, 4)),
            "Double",
        ),
    ] {
        let face = FaceExpectation {
            id,
            name,
            face_id: id,
            mana_cost,
            types,
            keywords: &[],
            power_toughness,
        }
        .check();
        assert_statics(
            face,
            &[(
                1,
                replacement(&format!(
                    "{CREATURES_YOU_CONTROL}, counter_kind: Some(PlusOnePlusOne), \
                     modification: {modification}"
                )),
            )],
        );
    }
}

#[test]
fn issue_357_winding_constrictor_maps_its_permanent_and_player_replacements_separately() {
    let face = FaceExpectation {
        id: "winding_constrictor",
        name: "Winding Constrictor",
        face_id: "winding_constrictor",
        mana_cost: "{B}{G}",
        types: &["Creature", "Snake"],
        keywords: &[],
        power_toughness: Some((2, 3)),
    }
    .check();
    assert_statics(
        face,
        &[
            (
                1,
                replacement(
                    "permanents: Some((controllers: Controller, filter: (any_of: Some([\
                     (permanent_type: Some(Artifact)), (permanent_type: Some(Creature))])))), \
                     modification: PlusOne",
                ),
            ),
            (
                2,
                replacement("players: Some(Controller), modification: PlusOne"),
            ),
        ],
    );
}

#[test]
fn issue_357_optimization_annex_adds_one_charge_counter_to_artifacts_you_control() {
    let face = FaceExpectation {
        id: "optimization_annex",
        name: "Optimization Annex",
        face_id: "optimization_annex",
        mana_cost: "{1}{U}",
        types: &["Artifact", "Creature", "Borg"],
        keywords: &[],
        power_toughness: Some((1, 3)),
    }
    .check();
    assert_statics(
        face,
        &[(
            1,
            replacement(
                "permanents: Some((controllers: Controller, filter: (permanent_type: \
                 Some(Artifact)))), counter_kind: Some(Charge), modification: PlusOne",
            ),
        )],
    );
}

#[test]
fn issue_357_registry_rejects_unscoped_or_targeted_counter_replacements() {
    for (body, reason) in [
        (
            "(modification: Double)",
            "must name permanent or player recipients",
        ),
        (
            "(placer: TargetedPlayer(group_index: 0, kind: AnyPlayer), players: Some(All), \
             modification: Double)",
            "cannot select a target",
        ),
    ] {
        let card = format!(
            r#"(id: "counter_replacement_fixture", name: "Counter Replacement Fixture",
                face_id: "counter_replacement_fixture", mana_cost: "{{1}}", types: ["Artifact"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: ReplaceCounterPlacement({body}))])"#
        );
        let error = tricerules_cards::CardRegistry::from_chunks_and_tokens(&[card.as_str()], &[])
            .err()
            .unwrap_or_else(|| panic!("{body} must be rejected"))
            .to_string();
        assert!(error.contains(reason), "{body}: {error}");
    }
}

#[test]
fn issue_357_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("loading_zone", "Loading Zone"),
        ("hardened_scales", "Hardened Scales"),
        ("branching_evolution", "Branching Evolution"),
        ("corpsejack_menace", "Corpsejack Menace"),
        ("winding_constrictor", "Winding Constrictor"),
        ("optimization_annex", "Optimization Annex"),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
