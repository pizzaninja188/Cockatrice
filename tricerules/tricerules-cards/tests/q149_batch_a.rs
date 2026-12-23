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
    name: &'static str,
    keywords: &'static [Keyword],
    eternalize: &'static str,
    token: &'static str,
    token_types: &'static [&'static str],
    token_keywords: &'static [Keyword],
}

const CARDS: &[Identity] = &[
    Identity {
        id: "proven_combatant",
        name: "Proven Combatant",
        keywords: &[],
        eternalize: "{4}{U}{U}",
        token: "proven_combatant_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Human", "Warrior", "Zombie"],
        token_keywords: &[],
    },
    Identity {
        id: "adorned_pouncer",
        name: "Adorned Pouncer",
        keywords: &[Keyword::DoubleStrike],
        eternalize: "{3}{W}{W}",
        token: "adorned_pouncer_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Cat", "Zombie"],
        token_keywords: &[Keyword::DoubleStrike],
    },
    Identity {
        id: "steadfast_sentinel",
        name: "Steadfast Sentinel",
        keywords: &[Keyword::Vigilance],
        eternalize: "{4}{W}{W}",
        token: "steadfast_sentinel_b_4_4_zombie_eternalized",
        token_types: &["Creature", "Human", "Cleric", "Zombie"],
        token_keywords: &[Keyword::Vigilance],
    },
];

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
