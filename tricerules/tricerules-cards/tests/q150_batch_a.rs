//! Registry conformance for the queue-v150 protection-keyword cohort.
//!
//! Every name, cost, type line, body, keyword and protection below is printed data from the
//! pinned Scryfall bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is
//! asserted against the refreshed `oracle_fingerprints.tsv`. Expectations never derive from the
//! definition under test.
use tricerules_cards::primitives::{ProtectionCardType, ProtectionQuality};
use tricerules_cards::{registry, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost};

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

struct Identity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    protections: &'static [ProtectionQuality],
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "paladin_en-vec",
        face_id: "paladin_en_vec",
        name: "Paladin en-Vec",
        cost: "{1}{W}{W}",
        mana_value: 3,
        types: &["Creature", "Human", "Knight"],
        power: 2,
        toughness: 2,
        keywords: &[Keyword::FirstStrike],
        protections: &[
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Red),
        ],
        fingerprint: "b9339a9f93fef291fadf5301755f06cc28c1121f4b9a527c295f3e9fc122c889",
    },
    Identity {
        id: "mirran_crusader",
        face_id: "mirran_crusader",
        name: "Mirran Crusader",
        cost: "{1}{W}{W}",
        mana_value: 3,
        types: &["Creature", "Human", "Knight"],
        power: 2,
        toughness: 2,
        keywords: &[Keyword::DoubleStrike],
        protections: &[
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Green),
        ],
        fingerprint: "a4d7c20b6ed6408b5c3c53c8972a57c9b12a6f08ca21f7a48ab5f31a3ecaefed",
    },
    Identity {
        id: "commander_eesha",
        face_id: "commander_eesha",
        name: "Commander Eesha",
        cost: "{2}{W}{W}",
        mana_value: 4,
        types: &["Creature", "Bird", "Soldier"],
        power: 2,
        toughness: 4,
        keywords: &[Keyword::Flying],
        protections: &[ProtectionQuality::CardType(ProtectionCardType::Creature)],
        fingerprint: "21ac06bffb9f46d0f18c86f9de50041233d87ee6c92d0ed00a6b3d17ae3835f8",
    },
    Identity {
        id: "angelic_curator",
        face_id: "angelic_curator",
        name: "Angelic Curator",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Angel", "Spirit"],
        power: 1,
        toughness: 1,
        keywords: &[Keyword::Flying],
        protections: &[ProtectionQuality::CardType(ProtectionCardType::Artifact)],
        fingerprint: "c8196889cf0f93f941938eba8397d32f1e4664f3ecb90137bc66e108cd2428f4",
    },
];

#[test]
fn q150_protection_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 1, "{}: single face", expected.id);
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(f.name, expected.name, "{}", expected.id);
        assert_eq!(
            f.mana_cost,
            ManaCost::parse(expected.cost).expect("printed cost"),
            "{}: cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: MV",
            expected.id
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}: type line",
            expected.id
        );
        assert_eq!(f.power, Some(expected.power), "{}: power", expected.id);
        assert_eq!(
            f.toughness,
            Some(expected.toughness),
            "{}: toughness",
            expected.id
        );
        if expected.id == "commander_eesha" {
            assert_eq!(f.supertypes, ["Legendary"], "{}: legendary", expected.id);
        }
    }
}

#[test]
fn q150_protection_cards_carry_only_pristine_keywords_and_protections() {
    for expected in CASES {
        let f = face(expected.id);
        assert_eq!(f.keywords, expected.keywords, "{}: keywords", expected.id);
        assert_eq!(
            f.protections, expected.protections,
            "{}: protections",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: no spell effect",
            expected.id
        );
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no trigger",
            expected.id
        );
        assert!(
            f.activated_abilities.is_empty(),
            "{}: no activated ability",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability",
            expected.id
        );
    }
}

#[test]
fn q150_protection_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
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
