//! Registry conformance for the queue-v149 madness cohort.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition
//! under test.
use tricerules_cards::primitives::{
    Amount, ProtectionQuality, SpellEffectKind, StaticAbilityDef, TargetKind,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Color, ManaCost};

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
    fields
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

enum Body {
    Drain,
    Zombies,
    Aura {
        delta_power: i32,
        delta_toughness: i32,
        protection: ProtectionQuality,
    },
}

struct Identity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    madness_cost: &'static str,
    madness_line: u16,
    body: Body,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "alms_of_the_vein",
        face_id: "alms_of_the_vein",
        name: "Alms of the Vein",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Sorcery"],
        madness_cost: "{B}",
        madness_line: 2,
        body: Body::Drain,
        fingerprint: "e8d0088c143de5f2348edc593608c45ab2e06b66961a8cf89e63acb1c91a7fc3",
    },
    Identity {
        id: "gisas_bidding",
        face_id: "gisas_bidding",
        name: "Gisa's Bidding",
        cost: "{2}{B}{B}",
        mana_value: 4,
        types: &["Sorcery"],
        madness_cost: "{2}{B}",
        madness_line: 2,
        body: Body::Zombies,
        fingerprint: "f8b41cf0c9924e9d8d50a1ceec2a86211245c8a64e5a0ec17b07df82ce40e4dc",
    },
    Identity {
        id: "strength_of_isolation",
        face_id: "strength_of_isolation",
        name: "Strength of Isolation",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        madness_cost: "{W}",
        madness_line: 3,
        body: Body::Aura {
            delta_power: 1,
            delta_toughness: 2,
            protection: ProtectionQuality::Color(Color::Black),
        },
        fingerprint: "cd2eea6e6f5235362539ee180a0245af7daf4d06e1902cfccd5c92311ce305eb",
    },
    Identity {
        id: "strength_of_lunacy",
        face_id: "strength_of_lunacy",
        name: "Strength of Lunacy",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Enchantment", "Aura"],
        madness_cost: "{B}",
        madness_line: 3,
        body: Body::Aura {
            delta_power: 2,
            delta_toughness: 1,
            protection: ProtectionQuality::Color(Color::White),
        },
        fingerprint: "e7f3e047561cbc4df38f8f828948d93987ed9147aa6076cdaa684951a826dc47",
    },
];

#[test]
fn q149_madness_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.face_count(), 1, "{}: single face", expected.id);
        let face = face(expected.id);
        assert_eq!(face.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(face.name, expected.name, "{}", expected.id);
        assert_eq!(face.mana_cost, cost(expected.cost), "{}: cost", expected.id);
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{}: MV",
            expected.id
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}: type line",
            expected.id
        );
        assert_eq!(face.power, None, "{}: no printed power", expected.id);
        assert_eq!(
            face.toughness, None,
            "{}: no printed toughness",
            expected.id
        );
    }
}

#[test]
fn q149_madness_cards_match_the_printed_madness_static_and_body() {
    for expected in CARDS {
        let face = face(expected.id);
        let madness: Vec<_> = face
            .static_abilities
            .iter()
            .filter(|ability| ability.ability_id.as_str() == "madness")
            .collect();
        let [madness] = madness.as_slice() else {
            panic!("{}: exactly one madness static", expected.id);
        };
        assert_eq!(
            madness.presentation,
            AbilityPresentation::OracleLines(vec![expected.madness_line]),
            "{}: printed madness line",
            expected.id
        );
        let StaticAbilityDef::Madness { cost: madness_cost } = &madness.definition else {
            panic!("{}: madness definition", expected.id);
        };
        assert_eq!(
            *madness_cost,
            cost(expected.madness_cost),
            "{}",
            expected.id
        );

        match &expected.body {
            Body::Drain => {
                assert!(
                    face.static_abilities.len() == 1,
                    "{}: one static",
                    expected.id
                );
                let [SpellEffectKind::TargetPlayerLosesLife { amount, target }, SpellEffectKind::GainLife { amount: gain, .. }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{}: drain spell effects", expected.id);
                };
                assert_eq!(*amount, 3, "{}: life loss", expected.id);
                assert_eq!(target.kind, TargetKind::OpponentPlayer, "{}", expected.id);
                assert_eq!(*gain, Amount::Fixed(3), "{}: life gain", expected.id);
                let targeting = face.targeting.as_ref().expect("target group");
                let [group] = targeting.groups.as_slice() else {
                    panic!("{}: one target group", expected.id);
                };
                assert_eq!((group.min, group.max), (1, 1), "{}", expected.id);
                assert_eq!(group.effect_indices, [0], "{}", expected.id);
            }
            Body::Zombies => {
                assert!(
                    face.static_abilities.len() == 1,
                    "{}: one static",
                    expected.id
                );
                let [SpellEffectKind::CreateTokens { token, count, .. }] =
                    face.spell_effect.as_slice()
                else {
                    panic!("{}: token spell effect", expected.id);
                };
                assert_eq!(token, "zombie_b_2_2", "{}", expected.id);
                assert_eq!(*count, Amount::Fixed(2), "{}", expected.id);
            }
            Body::Aura {
                delta_power,
                delta_toughness,
                protection,
            } => {
                assert_eq!(
                    face.static_abilities.len(),
                    2,
                    "{}: aura modifier and madness are separate",
                    expected.id
                );
                let [SpellEffectKind::AuraAttach { .. }] = face.spell_effect.as_slice() else {
                    panic!("{}: Aura attach", expected.id);
                };
                let modifier = face
                    .static_abilities
                    .iter()
                    .find(|ability| ability.ability_id.as_str() == "static_01")
                    .expect("aura modifier");
                let StaticAbilityDef::AttachedModifier {
                    delta_power: power,
                    delta_toughness: toughness,
                    protections,
                    ..
                } = &modifier.definition
                else {
                    panic!("{}: attached modifier", expected.id);
                };
                assert_eq!(
                    (*power, *toughness),
                    (*delta_power, *delta_toughness),
                    "{}",
                    expected.id
                );
                assert_eq!(
                    protections.as_ref(),
                    std::slice::from_ref(protection),
                    "{}",
                    expected.id
                );
            }
        }
    }
}

#[test]
fn q149_madness_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2], expected.face_id,
            "{}: fingerprint face id",
            expected.id
        );
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
