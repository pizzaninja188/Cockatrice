//! Registry conformance for the queue-v98 "deals N damage to any target" rider cohort: Puncture
//! Blast, Reality Hemorrhage and Stoke the Flames.
//!
//! Every card is a normal-layout instant whose only typed spell payload is
//! `SpellEffectKind::DamageTarget { target: AnyTarget }`, with a per-card printed amount, plus one
//! printed rider that is an independent typed entry: Wither (`Keyword::Wither`), Devoid (a face
//! `CharacteristicDefiningAbility`), or Convoke (`Keyword::Convoke`). Names, costs and numbers are
//! printed data; each fingerprint is SHA-256 of the exact pinned normalized Oracle text and is
//! asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{Amount, SpellEffectKind, TargetKind};
use tricerules_cards::{registry, CharacteristicDefiningAbility, Color, Keyword, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    /// The printed rider, which must be exactly one independent typed entry.
    rider: ExpectedRider,
    /// Printed damage amount.
    amount: u32,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy)]
enum ExpectedRider {
    Wither,
    Devoid,
    Convoke,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "puncture_blast",
        name: "Puncture Blast",
        mana_cost: "{2}{R}",
        mana_value: 3,
        rider: ExpectedRider::Wither,
        amount: 3,
        oracle_text_sha256: "92fe3ea808fb6be7fc00a62dccf2221d011953fe242f0390b14b0e7ee4f353a8",
    },
    ExpectedCard {
        id: "reality_hemorrhage",
        name: "Reality Hemorrhage",
        mana_cost: "{1}{R}",
        mana_value: 2,
        rider: ExpectedRider::Devoid,
        amount: 2,
        oracle_text_sha256: "e8efa3ed599f21aed4712640a42fd5f45751f5a07b8d55e0c9d1755eff16431b",
    },
    ExpectedCard {
        id: "stoke_the_flames",
        name: "Stoke the Flames",
        mana_cost: "{2}{R}{R}",
        mana_value: 4,
        rider: ExpectedRider::Convoke,
        amount: 4,
        oracle_text_sha256: "8dab181b07b20d5a78a63e853a16db81f758fa084642ffffa0841500d486c7cf",
    },
];

/// `id` is `slugify(name)`; `face_id` folds every non-alphanumeric run to one underscore.
fn expected_face_id(id: &str) -> String {
    id.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

#[test]
fn q98_any_target_damage_maps_definitions_and_their_one_payload() {
    for expected in CARDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}"
        );
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), expected_face_id(id), "{id}: face id");
        assert_eq!(face.name, expected.name, "{id}: name");
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: mana value"
        );
        assert_eq!(face.types, ["Instant"], "{id}: printed type line");
        assert!(!face.is_permanent(), "{id}: an instant is not a permanent");

        // The one payload.
        let [effect] = face.spell_effect.as_slice() else {
            panic!("{id}: exactly one spell effect");
        };
        assert!(
            matches!(
                effect,
                SpellEffectKind::DamageTarget { amount: a, target }
                    if *a == Amount::Fixed(expected.amount) && target.kind == TargetKind::AnyTarget
            ),
            "{id}: printed {}-damage any-target payload: {effect:?}",
            expected.amount
        );

        // The one printed rider, as its own typed entry.
        match expected.rider {
            ExpectedRider::Wither => {
                assert!(
                    face.keywords.contains(&Keyword::Wither),
                    "{id}: printed Wither"
                );
                assert_eq!(face.keywords.len(), 1, "{id}: Wither is the only keyword");
                assert!(
                    face.characteristic_defining_abilities.is_empty(),
                    "{id}: no CDA"
                );
            }
            ExpectedRider::Convoke => {
                assert!(
                    face.keywords.contains(&Keyword::Convoke),
                    "{id}: printed Convoke"
                );
                assert_eq!(face.keywords.len(), 1, "{id}: Convoke is the only keyword");
                assert!(
                    face.characteristic_defining_abilities.is_empty(),
                    "{id}: no CDA"
                );
            }
            ExpectedRider::Devoid => {
                assert!(
                    face.keywords.is_empty(),
                    "{id}: Devoid is a CDA, not a Keyword"
                );
                assert_eq!(
                    face.characteristic_defining_abilities.len(),
                    1,
                    "{id}: exactly one CDA"
                );
                assert_eq!(
                    face.characteristic_defining_abilities[0].definition,
                    CharacteristicDefiningAbility::Devoid,
                    "{id}: the printed CDA is Devoid"
                );
                // CR 702.114a: colorless in every zone though the mana cost is red.
                assert!(
                    face.colors().is_empty(),
                    "{id}: devoid makes the face colorless"
                );
                assert_eq!(
                    face.mana_cost.colors(),
                    vec![Color::Red],
                    "{id}: the printed red pip is still the colour identity"
                );
            }
        }
    }
}

#[test]
fn q98_any_target_damage_keeps_each_rider_separate_from_the_payload() {
    // The family's claim is that the payload is one typed effect and the rider is a *separate*
    // entry. Assert that separation directly: the same payload appears with three different riders,
    // and no card's rider leaks into the payload or vice versa.
    let payloads: Vec<(u32, &str)> = CARDS
        .iter()
        .map(|expected| {
            let face = registry::global()
                .get(expected.id)
                .unwrap_or_else(|| panic!("missing {}", expected.id))
                .primary_face();
            let [SpellEffectKind::DamageTarget { amount, .. }] = face.spell_effect.as_slice()
            else {
                panic!("{}: one damage effect", expected.id);
            };
            let Amount::Fixed(value) = amount else {
                panic!("{}: a fixed amount", expected.id);
            };
            // The rider never changes the damage amount.
            (*value, expected.id)
        })
        .collect();
    assert_eq!(
        payloads,
        vec![
            (3, "puncture_blast"),
            (2, "reality_hemorrhage"),
            (4, "stoke_the_flames"),
        ],
        "each card keeps its own printed amount"
    );

    // Exactly one card carries Wither, one Convoke, and one Devoid: the rider sets are disjoint.
    let with = |keyword: Keyword| -> Vec<&str> {
        CARDS
            .iter()
            .filter(|expected| {
                registry::global()
                    .get(expected.id)
                    .expect("definition")
                    .primary_face()
                    .keywords
                    .contains(&keyword)
            })
            .map(|expected| expected.id)
            .collect()
    };
    assert_eq!(with(Keyword::Wither), ["puncture_blast"]);
    assert_eq!(with(Keyword::Convoke), ["stoke_the_flames"]);

    let devoid: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .characteristic_defining_abilities
                .iter()
                .any(|ability| ability.definition == CharacteristicDefiningAbility::Devoid)
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(devoid, ["reality_hemorrhage"]);
}

#[test]
fn q98_any_target_damage_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(expected.id))
            .unwrap_or_else(|| panic!("{}: missing fingerprint row", expected.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}: fingerprint row shape", expected.id);
        assert_eq!(fields[1], expected.name, "{}: row name", expected.id);
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
