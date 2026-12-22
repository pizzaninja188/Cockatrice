//! Registry conformance for the queue-v149 eternalize cohort.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. Expectations are independent of the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, SpellEffectKind,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, ManaCost,
};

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
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    eternalize: &'static str,
    token: &'static str,
    token_types: &'static [&'static str],
    token_keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "proven_combatant",
        face_id: "proven_combatant",
        name: "Proven Combatant",
        cost: "{U}",
        mana_value: 1,
        types: &["Creature", "Human", "Warrior"],
        power: 1,
        toughness: 1,
        keywords: &[],
        eternalize: "{4}{U}{U}",
        token: "proven_combatant_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Human", "Warrior", "Zombie"],
        token_keywords: &[],
        fingerprint: "096f7088c7b08f85a628834f4d6c01acff83c3828c6da7d7390c64ea6417fc5e",
    },
    Identity {
        id: "adorned_pouncer",
        face_id: "adorned_pouncer",
        name: "Adorned Pouncer",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Cat"],
        power: 1,
        toughness: 1,
        keywords: &[Keyword::DoubleStrike],
        eternalize: "{3}{W}{W}",
        token: "adorned_pouncer_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Cat", "Zombie"],
        token_keywords: &[Keyword::DoubleStrike],
        fingerprint: "8e7e68ab196bc8d5dbed26ff92e869a6a56b11bf4fc0b26d038da2e4b6498389",
    },
    Identity {
        id: "steadfast_sentinel",
        face_id: "steadfast_sentinel",
        name: "Steadfast Sentinel",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Creature", "Human", "Cleric"],
        power: 2,
        toughness: 3,
        keywords: &[Keyword::Vigilance],
        eternalize: "{4}{W}{W}",
        token: "steadfast_sentinel_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Human", "Cleric", "Zombie"],
        token_keywords: &[Keyword::Vigilance],
        fingerprint: "962f7d8c22ead0509329e40ffc0163d03a4d4a4abfbeaae21e958e2e94eb7e49",
    },
];

#[test]
fn q149_eternalize_identity_matches_the_pinned_bulk() {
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
        assert_eq!(face.power, Some(expected.power), "{}: power", expected.id);
        assert_eq!(
            face.toughness,
            Some(expected.toughness),
            "{}: toughness",
            expected.id
        );
        assert_eq!(
            face.keywords, expected.keywords,
            "{}: printed keywords",
            expected.id
        );
        assert_eq!(
            face.colors_override, None,
            "{}: printed color from mana cost",
            expected.id
        );
    }
}

#[test]
fn q149_eternalize_cards_match_the_printed_graveyard_ability_shape() {
    for expected in CARDS {
        let face = face(expected.id);
        assert!(
            face.static_abilities.is_empty(),
            "{}: no static ability",
            expected.id
        );
        assert!(
            face.triggered_abilities.is_empty(),
            "{}: no trigger",
            expected.id
        );
        assert!(
            face.spell_effect.is_empty(),
            "{}: a creature spell has no spell effect",
            expected.id
        );
        let [ability] = face.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", expected.id);
        };
        assert_eq!(
            ability.ability_id.as_str(),
            "activated_01",
            "{}",
            expected.id
        );
        assert_eq!(
            ability.source_zone,
            AbilitySourceZone::Graveyard,
            "{}: functions from the graveyard",
            expected.id
        );
        assert_eq!(
            ability.timing,
            ActivationTiming::SorcerySpeed,
            "{}: eternalize only as a sorcery",
            expected.id
        );
        assert_eq!(
            ability.costs,
            [
                AbilityCost::Mana(cost(expected.eternalize)),
                AbilityCost::ExileSelf
            ],
            "{}: eternalize cost",
            expected.id
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = ability.effect.as_slice() else {
            panic!("{}: one token creation", expected.id);
        };
        assert_eq!(token, expected.token, "{}: token id", expected.id);
        assert_eq!(*count, Amount::Fixed(1), "{}: one token", expected.id);
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![if expected.keywords.is_empty() {
                1
            } else {
                2
            }]),
            "{}: printed eternalize line",
            expected.id
        );
    }
}

#[test]
fn q149_eternalize_tokens_carry_exact_modified_copy_values() {
    for expected in CARDS {
        let token = definition(expected.token);
        assert_eq!(token.name, expected.name, "{}: token name", expected.id);
        assert_eq!(token.face_count(), 1, "{}: token single face", expected.id);
        let face = token.primary_face();
        assert_eq!(
            face.mana_cost.to_string(),
            "",
            "{}: token has no mana cost",
            expected.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            0,
            "{}: token MV 0",
            expected.id
        );
        assert_eq!(
            face.colors_override,
            Some(vec![Color::Black]),
            "{}: token is black",
            expected.id
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.token_types,
            "{}: token types",
            expected.id
        );
        assert_eq!(face.power, Some(4), "{}: token power", expected.id);
        assert_eq!(face.toughness, Some(4), "{}: token toughness", expected.id);
        assert_eq!(
            face.keywords, expected.token_keywords,
            "{}: token keywords",
            expected.id
        );
        let [ability] = face.activated_abilities.as_slice() else {
            panic!(
                "{}: token retains the printed graveyard ability",
                expected.id
            );
        };
        assert_eq!(
            ability.source_zone,
            AbilitySourceZone::Graveyard,
            "{}: token ability is graveyard-only",
            expected.id
        );
        assert_eq!(
            ability.costs,
            [
                AbilityCost::Mana(cost(expected.eternalize)),
                AbilityCost::ExileSelf
            ],
            "{}: token ability cost",
            expected.id
        );
        assert_eq!(
            ability.timing,
            ActivationTiming::SorcerySpeed,
            "{}: token ability timing",
            expected.id
        );
        assert_eq!(
            ability.presentation,
            AbilityPresentation::Fallback,
            "{}: token ability uses the documented fallback",
            expected.id
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = ability.effect.as_slice() else {
            panic!("{}: token ability creates a token", expected.id);
        };
        assert_eq!(
            token, expected.token,
            "{}: token ability target",
            expected.id
        );
        assert_eq!(
            *count,
            Amount::Fixed(1),
            "{}: token ability count",
            expected.id
        );
    }
}

#[test]
fn q149_eternalize_fingerprints_match_the_pinned_oracle_text() {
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
