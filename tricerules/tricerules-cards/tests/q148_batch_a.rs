//! Registry conformance for the queue-v148 activation-limited self-pump cohort.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{AbilityCost, ActivationLimit, EffectSubject, SpellEffectKind};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, CharacteristicDefiningAbility, Color,
    Keyword, Layout, ManaCost,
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
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "boreal_centaur",
        face_id: "boreal_centaur",
        name: "Boreal Centaur",
        cost: "{1}{G}",
        mana_value: 2,
        supertypes: &["Snow"],
        types: &["Creature", "Centaur", "Warrior"],
        power: 2,
        toughness: 2,
        keywords: &[],
        fingerprint: "5acceceb40e9843e98df149eaccd919d194cb816a9939c28a9049c6968eed895",
    },
    Identity {
        id: "frostwalla",
        face_id: "frostwalla",
        name: "Frostwalla",
        cost: "{2}{G}",
        mana_value: 3,
        supertypes: &["Snow"],
        types: &["Creature", "Lizard"],
        power: 2,
        toughness: 2,
        keywords: &[],
        fingerprint: "b5ba2f4fff7beba59a753517f05ad44dd3ebe828b6fa51a14d35edd79f8c51f9",
    },
    Identity {
        id: "stalking_drone",
        face_id: "stalking_drone",
        name: "Stalking Drone",
        cost: "{1}{G}",
        mana_value: 2,
        supertypes: &[],
        types: &["Creature", "Eldrazi", "Drone"],
        power: 2,
        toughness: 2,
        keywords: &[],
        fingerprint: "90bd097eaa8fc7dd156e3e06c005031b7190f590f0a465afa4f4cd783ddb28ce",
    },
    Identity {
        id: "roterothopter",
        face_id: "roterothopter",
        name: "Roterothopter",
        cost: "{1}",
        mana_value: 1,
        supertypes: &[],
        types: &["Artifact", "Creature", "Thopter"],
        power: 0,
        toughness: 2,
        keywords: &[Keyword::Flying],
        fingerprint: "743a2a3cf3efc0394b2dcc0d0395162c2b3e1b1758f22e2909c7ee0fed8fcbba",
    },
    Identity {
        id: "wild_aesthir",
        face_id: "wild_aesthir",
        name: "Wild Aesthir",
        cost: "{2}{W}",
        mana_value: 3,
        supertypes: &[],
        types: &["Creature", "Bird"],
        power: 1,
        toughness: 1,
        keywords: &[Keyword::Flying, Keyword::FirstStrike],
        fingerprint: "56cbfbdb5d06060aea548a75606ca145d912fbd8616134c8cfeff58e55c5662f",
    },
    Identity {
        id: "fire-belly_changeling",
        face_id: "fire_belly_changeling",
        name: "Fire-Belly Changeling",
        cost: "{1}{R}",
        mana_value: 2,
        supertypes: &[],
        types: &["Creature", "Shapeshifter"],
        power: 1,
        toughness: 1,
        keywords: &[],
        fingerprint: "8d252f98853f1d857f420833901008232eea80c059882803f2dd3970422d1a43",
    },
];

#[test]
fn q148_pump_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.face_id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(
            card.supertypes
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            expected.supertypes,
            "{}: printed supertypes",
            expected.id
        );
        assert_eq!(
            card.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}: printed types",
            expected.id
        );
        assert_eq!(
            (card.power, card.toughness),
            (Some(expected.power), Some(expected.toughness)),
            "{}: printed body",
            expected.id
        );
        assert_eq!(
            card.keywords, expected.keywords,
            "{}: keywords",
            expected.id
        );
    }
}

#[test]
fn q148_pump_fingerprints_match_the_pinned_oracle_text() {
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

#[test]
fn q148_pump_cards_match_the_printed_single_activation_shape() {
    struct Shape {
        id: &'static str,
        cost: &'static str,
        pump_power: u32,
        pump_toughness: u32,
        max_activations: u32,
        line: u16,
    }
    let shapes = [
        Shape {
            id: "boreal_centaur",
            cost: "{S}",
            pump_power: 1,
            pump_toughness: 1,
            max_activations: 1,
            line: 1,
        },
        Shape {
            id: "frostwalla",
            cost: "{S}",
            pump_power: 2,
            pump_toughness: 2,
            max_activations: 1,
            line: 1,
        },
        Shape {
            id: "stalking_drone",
            cost: "{C}",
            pump_power: 1,
            pump_toughness: 2,
            max_activations: 1,
            line: 2,
        },
        Shape {
            id: "roterothopter",
            cost: "{2}",
            pump_power: 1,
            pump_toughness: 0,
            max_activations: 2,
            line: 2,
        },
        Shape {
            id: "wild_aesthir",
            cost: "{W}{W}",
            pump_power: 2,
            pump_toughness: 0,
            max_activations: 1,
            line: 2,
        },
        Shape {
            id: "fire-belly_changeling",
            cost: "{R}",
            pump_power: 1,
            pump_toughness: 0,
            max_activations: 2,
            line: 2,
        },
    ];
    for shape in shapes {
        let card = face(shape.id);
        assert!(
            card.static_abilities.is_empty(),
            "{}: no static ability",
            shape.id
        );
        assert!(
            card.triggered_abilities.is_empty(),
            "{}: no trigger",
            shape.id
        );
        assert_eq!(
            card.spell_effect.len(),
            0,
            "{}: a creature spell has no spell effect",
            shape.id
        );
        let [ability] = card.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", shape.id);
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{}", shape.id);
        assert_eq!(
            ability.costs,
            [AbilityCost::Mana(cost(shape.cost))],
            "{}: printed activation cost",
            shape.id
        );
        let [SpellEffectKind::PumpTarget {
            power,
            toughness,
            scale,
            subject,
        }] = ability.effect.as_slice()
        else {
            panic!("{}: one self pump", shape.id);
        };
        assert_eq!(
            (*power, *toughness),
            (shape.pump_power as i32, shape.pump_toughness as i32),
            "{}: printed pump",
            shape.id
        );
        assert_eq!(*scale, None, "{}: no scaled pump", shape.id);
        assert_eq!(*subject, EffectSubject::Source, "{}: source only", shape.id);
        assert_eq!(
            ability.activation_limit,
            Some(ActivationLimit::PerTurn {
                max_activations: shape.max_activations
            }),
            "{}: printed per-turn limit",
            shape.id
        );
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![shape.line]),
            "{}: printed ability line",
            shape.id
        );
    }
}

#[test]
fn q148_pump_characteristic_defining_abilities_and_color_identity() {
    let changeling = definition("fire-belly_changeling");
    assert_eq!(
        changeling.primary_face().characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Changeling],
        "CR 702.73: changeling is a CDA"
    );
    assert!(
        changeling.primary_face().colors().contains(&Color::Red),
        "the printed red pip still colors the card"
    );

    let drone = definition("stalking_drone");
    assert_eq!(
        drone.primary_face().characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Devoid],
        "CR 702.114a: devoid is a CDA"
    );
    assert!(
        drone.primary_face().colors().is_empty(),
        "devoid is colorless in every zone"
    );
    assert_eq!(
        drone.color_identity(),
        vec![Color::Green],
        "CR 903.4: the green pip still defines commander identity"
    );
}
