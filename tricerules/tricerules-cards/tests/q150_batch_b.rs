//! Registry conformance for the queue-v150 player-damage cohort.
//!
//! Sizzle and Breath of Malfegor deal fixed damage to each opponent; Flame Rift deals fixed
//! damage to each player. The only differences are the printed amount, scope and cost. Every
//! fingerprint is SHA-256 of the normalized Oracle text from the pinned bulk.
use tricerules_cards::primitives::{Amount, PlayerRecipient, SpellEffectKind};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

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
    amount: u32,
    who: PlayerRecipient,
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "sizzle",
        face_id: "sizzle",
        name: "Sizzle",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Sorcery"],
        amount: 3,
        who: PlayerRecipient::EachOpponent,
        fingerprint: "636d6ab21598fb07fe861671891a1989dcd1840f416e9e4f9a22d0d39b7776a8",
    },
    Identity {
        id: "breath_of_malfegor",
        face_id: "breath_of_malfegor",
        name: "Breath of Malfegor",
        cost: "{3}{B}{R}",
        mana_value: 5,
        types: &["Instant"],
        amount: 5,
        who: PlayerRecipient::EachOpponent,
        fingerprint: "8db176d3088056b22466f77ea520950fb35f5f8343af3c79f872641c3c8c5768",
    },
    Identity {
        id: "flame_rift",
        face_id: "flame_rift",
        name: "Flame Rift",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Sorcery"],
        amount: 4,
        who: PlayerRecipient::EachPlayer,
        fingerprint: "d1b4d389e0610f34013a0dfefbaa89054b96cf8e5b72dfbd1f95c4cbc9678c0d",
    },
];

#[test]
fn q150_player_damage_identity_matches_the_pinned_bulk() {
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
        assert_eq!(f.power, None, "{}: spell has no power", expected.id);
        assert_eq!(f.toughness, None, "{}: spell has no toughness", expected.id);
    }
}

#[test]
fn q150_player_damage_spells_have_only_the_printed_damage_instruction() {
    for expected in CASES {
        let f = face(expected.id);
        assert_eq!(
            f.spell_effect,
            [SpellEffectKind::DamagePlayer {
                amount: Amount::Fixed(expected.amount),
                who: expected.who,
            }],
            "{}: our only instruction",
            expected.id
        );
        assert!(f.keywords.is_empty(), "{}: no keyword", expected.id);
        assert!(f.protections.is_empty(), "{}: no protection", expected.id);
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
        assert!(
            f.targeting.is_none(),
            "{}: the printed spell has no target",
            expected.id
        );
    }
}

#[test]
fn q150_player_damage_fingerprints_match_the_pinned_oracle_text() {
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
