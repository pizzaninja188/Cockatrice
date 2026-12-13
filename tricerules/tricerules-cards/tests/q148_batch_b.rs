//! Registry conformance for the queue-v148 X-target damage family.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{Amount, SpellEffectKind, TargetKind};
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

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "heat_ray",
        name: "Heat Ray",
        cost: "{X}{R}",
        mana_value: 1,
        types: &["Instant"],
        fingerprint: "8f92e022bec40fc7b599b0122cd07ff992c8114fa45dd3246a34719685bbfbc6",
    },
    Identity {
        id: "death_grasp",
        name: "Death Grasp",
        cost: "{X}{W}{B}",
        mana_value: 2,
        types: &["Sorcery"],
        fingerprint: "c92047fa60a2b72fa59ea9cb6e4f7a38575ff2f77835fe0876483a01f2763905",
    },
    Identity {
        id: "swallowing_plague",
        name: "Swallowing Plague",
        cost: "{X}{B}{B}",
        mana_value: 2,
        types: &["Sorcery", "Arcane"],
        fingerprint: "7fc208d65094392009133ef32fe9d0032e0cf77999a30c9a3d963ee07d5fe33d",
    },
];

#[test]
fn q148_x_damage_identity_matches_the_pinned_bulk() {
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
            expected.id,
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
            "{}: X counts as 0 in the mana value (CR 202.3)",
            expected.id
        );
        assert!(card.supertypes.is_empty(), "{}: no supertype", expected.id);
        assert_eq!(
            card.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}: printed types",
            expected.id
        );
        assert_eq!(
            (card.power, card.toughness),
            (None, None),
            "{}: a spell has no body",
            expected.id
        );
        assert!(card.keywords.is_empty(), "{}: keywords", expected.id);
        assert!(
            card.activated_abilities.is_empty(),
            "{}: no activated ability",
            expected.id
        );
        assert!(
            card.triggered_abilities.is_empty(),
            "{}: no trigger",
            expected.id
        );
    }
}

#[test]
fn q148_x_damage_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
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
fn q148_x_damage_cards_match_the_printed_x_damage_shape() {
    struct Shape {
        id: &'static str,
        kind: TargetKind,
        gains_life: bool,
    }
    let shapes = [
        Shape {
            id: "heat_ray",
            kind: TargetKind::Creature,
            gains_life: false,
        },
        Shape {
            id: "death_grasp",
            kind: TargetKind::AnyTarget,
            gains_life: true,
        },
        Shape {
            id: "swallowing_plague",
            kind: TargetKind::Creature,
            gains_life: true,
        },
    ];
    for shape in shapes {
        let card = face(shape.id);
        let (damage, gain) = match card.spell_effect.as_slice() {
            [damage] => (damage, None),
            [damage, gain] => (damage, Some(gain)),
            other => panic!("{}: unexpected effect count {}", shape.id, other.len()),
        };
        let SpellEffectKind::DamageTarget { amount, target } = damage else {
            panic!("{}: expected DamageTarget", shape.id);
        };
        assert_eq!(*amount, Amount::X, "{}: printed X amount", shape.id);
        assert_eq!(target.kind, shape.kind, "{}: printed target kind", shape.id);
        assert!(
            target.any_of.is_none(),
            "{}: no alternative target",
            shape.id
        );

        if shape.gains_life {
            let Some(SpellEffectKind::GainLife { amount, .. }) = gain else {
                panic!("{}: expected the printed X life gain", shape.id);
            };
            assert_eq!(*amount, Amount::X, "{}: gains the same X", shape.id);
        } else {
            assert!(gain.is_none(), "{}: no rider", shape.id);
        }
    }
}
