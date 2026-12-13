//! Registry conformance for the queue-v152 prototype cohort.
//!
//! Each card is one normal face with a printed prototype inset. Identity, inset values and the
//! printed keyword or ability shape come from the pinned bulk, not the definition under test.
use tricerules_cards::primitives::{Keyword, SpellEffectKind, TriggerCondition};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost,
    PrototypeCharacteristics,
};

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

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    prototype_cost: &'static str,
    prototype_power: i32,
    prototype_toughness: i32,
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "goring_warplow",
        name: "Goring Warplow",
        cost: "{6}",
        mana_value: 6,
        types: &["Artifact", "Creature", "Construct"],
        power: 5,
        toughness: 4,
        keywords: &[Keyword::Deathtouch],
        prototype_cost: "{1}{B}",
        prototype_power: 1,
        prototype_toughness: 1,
        fingerprint: "2e9ddf2b8a3193a1ff2ee028032e42fdf4c7f3fc55d9257a8c09697735a456cf",
    },
    Identity {
        id: "combat_thresher",
        name: "Combat Thresher",
        cost: "{7}",
        mana_value: 7,
        types: &["Artifact", "Creature", "Construct"],
        power: 3,
        toughness: 3,
        keywords: &[Keyword::DoubleStrike],
        prototype_cost: "{2}{W}",
        prototype_power: 1,
        prototype_toughness: 1,
        fingerprint: "368f339cde52a2a2f9df40e23b75fc2c49f7a333ef1b648a6908974844a6769e",
    },
    Identity {
        id: "blitz_automaton",
        name: "Blitz Automaton",
        cost: "{7}",
        mana_value: 7,
        types: &["Artifact", "Creature", "Construct"],
        power: 6,
        toughness: 4,
        keywords: &[Keyword::Haste],
        prototype_cost: "{2}{R}",
        prototype_power: 3,
        prototype_toughness: 2,
        fingerprint: "12b941cfcf242ff1b29572233f563065b17e0b0cfb61452677afad3714546e6a",
    },
    Identity {
        id: "rust_goliath",
        name: "Rust Goliath",
        cost: "{10}",
        mana_value: 10,
        types: &["Artifact", "Creature", "Construct"],
        power: 10,
        toughness: 10,
        keywords: &[Keyword::Reach, Keyword::Trample],
        prototype_cost: "{3}{G}{G}",
        prototype_power: 3,
        prototype_toughness: 5,
        fingerprint: "4d9561a18a43bf4eb399fae532d372d9cf7736c1d0bebf8c7c23c2ef5ca35058",
    },
    Identity {
        id: "frogmyr_enforcer",
        name: "Frogmyr Enforcer",
        cost: "{7}",
        mana_value: 7,
        types: &["Artifact", "Creature", "Frog", "Myr"],
        power: 4,
        toughness: 4,
        keywords: &[],
        prototype_cost: "{3}{R}",
        prototype_power: 2,
        prototype_toughness: 2,
        fingerprint: "a8d2d387b4e24a7b50f5fa191c0bfe16f27d757efb08484937b6e5496fe6cf1a",
    },
    Identity {
        id: "fallaji_dragon_engine",
        name: "Fallaji Dragon Engine",
        cost: "{8}",
        mana_value: 8,
        types: &["Artifact", "Creature", "Dragon"],
        power: 5,
        toughness: 5,
        keywords: &[Keyword::Flying],
        prototype_cost: "{2}{R}",
        prototype_power: 1,
        prototype_toughness: 3,
        fingerprint: "2d2699b44302865773e0e6c2c3321feb551dfcbc8212698a5c94963f20bfdb50",
    },
];

#[test]
fn q152_prototype_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 1, "{}: single face", expected.id);
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.id, "{}", expected.id);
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
        assert_eq!(f.keywords, expected.keywords, "{}: keywords", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
    }
}

#[test]
fn q152_prototype_cards_match_the_printed_inset_and_ability_shape() {
    for expected in CASES {
        let f = face(expected.id);
        let prototype = f
            .prototype
            .as_ref()
            .unwrap_or_else(|| panic!("{}: prototype inset", expected.id));
        assert_eq!(
            prototype,
            &PrototypeCharacteristics {
                mana_cost: ManaCost::parse(expected.prototype_cost).expect("inset cost"),
                power: expected.prototype_power,
                toughness: expected.prototype_toughness,
            },
            "{}: printed prototype inset",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: no spell effect",
            expected.id
        );
        assert!(
            f.triggered_abilities.is_empty() || expected.id == "combat_thresher",
            "{}: only Combat Thresher prints a trigger",
            expected.id
        );
        assert!(
            f.activated_abilities.is_empty() || expected.id == "fallaji_dragon_engine",
            "{}: only Fallaji prints an activation",
            expected.id
        );
    }

    let thresher = face("combat_thresher");
    let [trigger] = thresher.triggered_abilities.as_slice() else {
        panic!("Combat Thresher: one entry trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Draw { count, .. }]
            if matches!(count, tricerules_cards::primitives::Amount::Fixed(1))
    ));

    let fallaji = face("fallaji_dragon_engine");
    let [activated] = fallaji.activated_abilities.as_slice() else {
        panic!("Fallaji Dragon Engine: one activation");
    };
    assert_eq!(
        activated.costs,
        [tricerules_cards::primitives::AbilityCost::Mana(
            ManaCost::parse("{2}").unwrap()
        )]
    );
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        activated.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            subject: tricerules_cards::primitives::EffectSubject::Source,
            ..
        }]
    ));

    let frogmyr = face("frogmyr_enforcer");
    assert_eq!(frogmyr.cost_modifiers.len(), 1);
    assert!(matches!(
        frogmyr.cost_modifiers[0],
        tricerules_cards::primitives::SpellCostModifier::BattlefieldCountGenericReduction {
            amount_per_match: 1,
            ..
        }
    ));
}

#[test]
fn q152_prototype_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
        let rows = fingerprint_rows(expected.id);
        assert_eq!(rows.len(), 1, "{}: one face row", expected.id);
        assert_eq!(
            rows[0][1], expected.name,
            "{}: fingerprint name",
            expected.id
        );
        assert_eq!(
            rows[0][2], expected.id,
            "{}: fingerprint face id",
            expected.id
        );
        assert_eq!(
            rows[0][3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            rows[0][4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
