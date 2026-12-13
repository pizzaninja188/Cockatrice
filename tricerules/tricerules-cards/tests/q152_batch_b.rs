//! Registry conformance for the queue-v152 split cohort.
//!
//! Each card is one physical card with two independently castable faces. Identity and typed face
//! effects come from the pinned bulk, not the definition under test.
use tricerules_cards::primitives::{Keyword, PermanentTypeFilter, SpellEffectKind, TargetKind};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect()
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str, index: usize) -> &'static CardFace {
    &definition(id).faces[index]
}

struct FaceIdentity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
}

struct Identity {
    id: &'static str,
    name: &'static str,
    faces: [FaceIdentity; 2],
    fingerprints: [&'static str; 2],
}

const CASES: &[Identity] = &[
    Identity {
        id: "pain_suffering",
        name: "Pain // Suffering",
        faces: [
            FaceIdentity {
                id: "pain",
                name: "Pain",
                cost: "{B}",
                mana_value: 1,
                types: &["Sorcery"],
            },
            FaceIdentity {
                id: "suffering",
                name: "Suffering",
                cost: "{3}{R}",
                mana_value: 4,
                types: &["Sorcery"],
            },
        ],
        fingerprints: [
            "d61f8f9fcfda96780cf37d530fd951f26d3f9c14449cec32b35d53835640989d",
            "20d68ff49f253d20ede1c56ab0e8b8d718f94108b791fde0e30922bab4e2c070",
        ],
    },
    Identity {
        id: "wax_wane",
        name: "Wax // Wane",
        faces: [
            FaceIdentity {
                id: "wax",
                name: "Wax",
                cost: "{G}",
                mana_value: 1,
                types: &["Instant"],
            },
            FaceIdentity {
                id: "wane",
                name: "Wane",
                cost: "{W}",
                mana_value: 1,
                types: &["Instant"],
            },
        ],
        fingerprints: [
            "2ce12040b02982bed3be3596d752055206196900b3edef6408ea34ec2d0237af",
            "61285fdb4d05d32de93fc8ae58649794ef4ca9ae64a0b0a202243658b4619afb",
        ],
    },
    Identity {
        id: "rough_tumble",
        name: "Rough // Tumble",
        faces: [
            FaceIdentity {
                id: "rough",
                name: "Rough",
                cost: "{1}{R}",
                mana_value: 2,
                types: &["Sorcery"],
            },
            FaceIdentity {
                id: "tumble",
                name: "Tumble",
                cost: "{5}{R}",
                mana_value: 6,
                types: &["Sorcery"],
            },
        ],
        fingerprints: [
            "41010c1b07c0751904f049d67293bd00b865f7b0579808de747021eaf0f490c9",
            "99609e53e9a67e05807bd6735f14179917e14411a51ad5b6c1042bfab7fcc1a1",
        ],
    },
    Identity {
        id: "night_day",
        name: "Night // Day",
        faces: [
            FaceIdentity {
                id: "night",
                name: "Night",
                cost: "{B}",
                mana_value: 1,
                types: &["Instant"],
            },
            FaceIdentity {
                id: "day",
                name: "Day",
                cost: "{2}{W}",
                mana_value: 3,
                types: &["Instant"],
            },
        ],
        fingerprints: [
            "948b7cb3f0b54167f93d663144c9abce1c1454a2a786092c1977e4a769d40e87",
            "232bc112b7665c3e40528e990f098ac8ebec1423f0184053c34e29ef4e26c11e",
        ],
    },
    Identity {
        id: "assault_battery",
        name: "Assault // Battery",
        faces: [
            FaceIdentity {
                id: "assault",
                name: "Assault",
                cost: "{R}",
                mana_value: 1,
                types: &["Sorcery"],
            },
            FaceIdentity {
                id: "battery",
                name: "Battery",
                cost: "{3}{G}",
                mana_value: 4,
                types: &["Sorcery"],
            },
        ],
        fingerprints: [
            "33426a65e0605dba0adc65872e01dadacc9d3f492f6b2d14b77d6129898831ec",
            "e9be8f606e162496ee25e7608636f16266c10118c8d92d7d2f5a22e00858f779",
        ],
    },
];

#[test]
fn q152_split_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Split, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 2, "{}: two faces", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        for (index, expected_face) in expected.faces.iter().enumerate() {
            let f = face(expected.id, index);
            assert_eq!(
                f.face_id.as_str(),
                expected_face.id,
                "{}: face id",
                expected.id
            );
            assert_eq!(f.name, expected_face.name, "{}: face name", expected.id);
            assert_eq!(
                f.mana_cost,
                ManaCost::parse(expected_face.cost).expect("printed face cost"),
                "{}: {} face cost",
                expected.id,
                expected_face.name
            );
            assert_eq!(
                f.mana_cost.mana_value(),
                expected_face.mana_value,
                "{}: {} face MV",
                expected.id,
                expected_face.name
            );
            assert_eq!(
                f.types.iter().map(String::as_str).collect::<Vec<_>>(),
                expected_face.types,
                "{}: {} type line",
                expected.id,
                expected_face.name
            );
        }
    }
}

#[test]
fn q152_split_cards_match_the_printed_single_face_effects() {
    assert!(matches!(
        face("pain_suffering", 0).spell_effect.as_slice(),
        [SpellEffectKind::ChooseHandCards { count, .. }] if *count == 1
    ));
    assert!(matches!(
        face("pain_suffering", 1).spell_effect.as_slice(),
        [SpellEffectKind::Destroy { subject }]
            if matches!(
                subject,
                tricerules_cards::primitives::EffectSubject::Chosen(filter)
                    if filter.kind == TargetKind::AnyPermanent
                        && filter.permanent_types == [PermanentTypeFilter::Land]
            )
    ));

    assert!(matches!(
        face("wax_wane", 0).spell_effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            ..
        }]
    ));
    assert!(matches!(
        face("wax_wane", 1).spell_effect.as_slice(),
        [SpellEffectKind::Destroy { subject }]
            if matches!(
                subject,
                tricerules_cards::primitives::EffectSubject::Chosen(filter)
                    if filter.permanent_types == [PermanentTypeFilter::Enchantment]
            )
    ));

    assert!(matches!(
        face("rough_tumble", 0).spell_effect.as_slice(),
        [SpellEffectKind::DamageAll { amount, kind, .. }]
            if matches!(amount, tricerules_cards::primitives::Amount::Fixed(2))
                && kind.excluded_keywords == [Keyword::Flying]
    ));
    assert!(matches!(
        face("rough_tumble", 1).spell_effect.as_slice(),
        [SpellEffectKind::DamageAll { amount, kind, .. }]
            if matches!(amount, tricerules_cards::primitives::Amount::Fixed(6))
                && kind.required_keywords == [Keyword::Flying]
    ));

    assert!(matches!(
        face("night_day", 0).spell_effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: -1,
            toughness: -1,
            ..
        }]
    ));
    assert!(matches!(
        face("night_day", 1).spell_effect.as_slice(),
        [SpellEffectKind::PumpAll {
            power: 1,
            toughness: 1,
            ..
        }]
    ));

    assert!(matches!(
        face("assault_battery", 0).spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget { amount, target }]
            if matches!(amount, tricerules_cards::primitives::Amount::Fixed(2))
                && target.kind == TargetKind::AnyTarget
    ));
    assert!(matches!(
        face("assault_battery", 1).spell_effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count, .. }]
            if token == "elephant_g_3_3"
                && matches!(count, tricerules_cards::primitives::Amount::Fixed(1))
    ));
}

#[test]
fn q152_split_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
        let rows = fingerprint_rows(expected.id);
        assert_eq!(rows.len(), 2, "{}: two face rows", expected.id);
        for (index, expected_face) in expected.faces.iter().enumerate() {
            assert_eq!(rows[index][1], expected.name, "{}: card name", expected.id);
            assert_eq!(rows[index][2], expected_face.id, "{}: face id", expected.id);
            assert_eq!(
                rows[index][3], expected_face.name,
                "{}: face name",
                expected.id
            );
            assert_eq!(
                rows[index][4], expected.fingerprints[index],
                "{}: {} fingerprint",
                expected.id, expected_face.name
            );
        }
    }
}
