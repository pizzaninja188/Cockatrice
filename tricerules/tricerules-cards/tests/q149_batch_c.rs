//! Registry conformance for the queue-v149 protection-Aura cohort.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition
//! under test.
use tricerules_cards::primitives::{
    ProtectionCardType, ProtectionQuality, SpellEffectKind, StaticAbilityDef,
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

struct Identity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    delta_power: i32,
    delta_toughness: i32,
    protections: &'static [ProtectionQuality],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "green_ward",
        face_id: "green_ward",
        name: "Green Ward",
        cost: "{W}",
        mana_value: 1,
        delta_power: 0,
        delta_toughness: 0,
        protections: &[ProtectionQuality::Color(Color::Green)],
        fingerprint: "3e3fc83ab4d89703115311d4050e8cadaf29a5084279710987dccdcdd784150e",
    },
    Identity {
        id: "red_ward",
        face_id: "red_ward",
        name: "Red Ward",
        cost: "{W}",
        mana_value: 1,
        delta_power: 0,
        delta_toughness: 0,
        protections: &[ProtectionQuality::Color(Color::Red)],
        fingerprint: "37cba49ff58f9be6c4c7633ec92b00e746f0696b0ddd44f2630c1fe9bf9d9b43",
    },
    Identity {
        id: "mask_of_law_and_grace",
        face_id: "mask_of_law_and_grace",
        name: "Mask of Law and Grace",
        cost: "{W}",
        mana_value: 1,
        delta_power: 0,
        delta_toughness: 0,
        protections: &[
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Red),
        ],
        fingerprint: "1fd9279176853f730c5e1e981f0df1f6ff3a2c3252292228d643d420f1baebf6",
    },
    Identity {
        id: "shield_of_duty_and_reason",
        face_id: "shield_of_duty_and_reason",
        name: "Shield of Duty and Reason",
        cost: "{W}",
        mana_value: 1,
        delta_power: 0,
        delta_toughness: 0,
        protections: &[
            ProtectionQuality::Color(Color::Green),
            ProtectionQuality::Color(Color::Blue),
        ],
        fingerprint: "5f70b5b42275044ade317f87f6bd90eeabdeab2f57d869efeb24d1ad67f402b5",
    },
    Identity {
        id: "holy_mantle",
        face_id: "holy_mantle",
        name: "Holy Mantle",
        cost: "{2}{W}{W}",
        mana_value: 4,
        delta_power: 2,
        delta_toughness: 2,
        protections: &[ProtectionQuality::CardType(ProtectionCardType::Creature)],
        fingerprint: "f3183ea2c4013f44d7311a847be0ac3c5f00e384e0f0c560f1126f01a6bbb6c9",
    },
    Identity {
        id: "spirit_mantle",
        face_id: "spirit_mantle",
        name: "Spirit Mantle",
        cost: "{1}{W}",
        mana_value: 2,
        delta_power: 1,
        delta_toughness: 1,
        protections: &[ProtectionQuality::CardType(ProtectionCardType::Creature)],
        fingerprint: "6f14ce1e2380fb5f8d4052319b120562c4e8e9ec7f688e99e32dff1c3a218249",
    },
];

#[test]
fn q149_protection_aura_identity_matches_the_pinned_bulk() {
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
            ["Enchantment", "Aura"],
            "{}: type line",
            expected.id
        );
        assert_eq!(face.power, None, "{}: no power", expected.id);
        assert_eq!(face.toughness, None, "{}: no toughness", expected.id);
    }
}

#[test]
fn q149_protection_auras_match_the_printed_attached_modifier_shape() {
    for expected in CARDS {
        let face = face(expected.id);
        assert!(
            face.triggered_abilities.is_empty(),
            "{}: no trigger",
            expected.id
        );
        assert!(
            face.activated_abilities.is_empty(),
            "{}: no activated ability",
            expected.id
        );
        let [SpellEffectKind::AuraAttach { .. }] = face.spell_effect.as_slice() else {
            panic!("{}: Aura attach spell", expected.id);
        };
        let [static_ability] = face.static_abilities.as_slice() else {
            panic!("{}: one static ability", expected.id);
        };
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: printed protection line",
            expected.id
        );
        let StaticAbilityDef::AttachedModifier {
            delta_power,
            delta_toughness,
            protections,
            ..
        } = &static_ability.definition
        else {
            panic!("{}: attached modifier definition", expected.id);
        };
        assert_eq!(*delta_power, expected.delta_power, "{}", expected.id);
        assert_eq!(
            *delta_toughness, expected.delta_toughness,
            "{}",
            expected.id
        );
        assert_eq!(
            protections.as_ref(),
            expected.protections,
            "{}",
            expected.id
        );
    }
}

#[test]
fn q149_protection_aura_fingerprints_match_the_pinned_oracle_text() {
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
