//! Registry conformance for the queue-v151 bloodrush cohort.
//!
//! Each card prints one ability-word line and one hand-zone activated pump. The ability word has
//! no rules meaning (CR 207.2c); its typed content is the `source_zone: Hand` activation, the
//! printed mana cost plus `DiscardSelf`, and a target attacking creature. Expectations come from
//! the pinned bulk, not from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, CombatRole, EffectSubject, SpellEffectKind, TargetController,
    TargetKind,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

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
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    activation: &'static str,
    pump_power: i32,
    pump_toughness: i32,
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "rubblebelt_maaka",
        name: "Rubblebelt Maaka",
        cost: "{3}{R}",
        mana_value: 4,
        types: &["Creature", "Cat"],
        power: 3,
        toughness: 3,
        activation: "{R}",
        pump_power: 3,
        pump_toughness: 3,
        fingerprint: "8c5ec06c78fa912da72899a63a34699c1704f53b4545c109ecdb5bfe052e5ac7",
    },
    Identity {
        id: "skinbrand_goblin",
        name: "Skinbrand Goblin",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Goblin", "Warrior"],
        power: 2,
        toughness: 1,
        activation: "{R}",
        pump_power: 2,
        pump_toughness: 1,
        fingerprint: "781ebb534764d88f1ff24b29fe5990e5f2aba097cc30dc354e148a615f3afd33",
    },
    Identity {
        id: "slaughterhorn",
        name: "Slaughterhorn",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Beast"],
        power: 3,
        toughness: 2,
        activation: "{G}",
        pump_power: 3,
        pump_toughness: 2,
        fingerprint: "c2ff16c91dd1b95370953b0fe4189ece20cf591d7f71c24e364df22b2e6e409d",
    },
];

#[test]
fn q151_bloodrush_identity_matches_the_pinned_bulk() {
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
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
    }
}

#[test]
fn q151_bloodrush_cards_match_the_printed_hand_ability_and_pump() {
    for expected in CASES {
        let f = face(expected.id);
        assert!(
            f.keywords.is_empty(),
            "{}: no keyword-only text",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: no spell effect",
            expected.id
        );
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no triggered ability",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability",
            expected.id
        );

        let [activated] = f.activated_abilities.as_slice() else {
            panic!("{}: exactly one printed hand ability", expected.id);
        };
        assert_eq!(
            activated.source_zone,
            AbilitySourceZone::Hand,
            "{}: functions only from hand",
            expected.id
        );
        let [AbilityCost::Mana(mana), AbilityCost::DiscardSelf] = activated.costs.as_slice() else {
            panic!("{}: printed mana and discard costs", expected.id);
        };
        assert_eq!(
            mana.to_string(),
            expected.activation,
            "{}: activation cost",
            expected.id
        );
        assert_eq!(
            activated.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{}: the printed ability line",
            expected.id
        );
        let [SpellEffectKind::PumpTarget {
            power,
            toughness,
            subject,
            ..
        }] = activated.effect.as_slice()
        else {
            panic!("{}: one pump effect", expected.id);
        };
        assert_eq!(
            (*power, *toughness),
            (expected.pump_power, expected.pump_toughness),
            "{}: printed pump",
            expected.id
        );
        let EffectSubject::Chosen(filter) = subject else {
            panic!("{}: the pumped creature is the chosen target", expected.id);
        };
        assert_eq!(
            filter.kind,
            TargetKind::Creature,
            "{}: creature target",
            expected.id
        );
        assert_eq!(
            filter.controller,
            TargetController::Any,
            "{}: any player's attacking creature",
            expected.id
        );
        assert_eq!(
            filter.combat_role,
            Some(CombatRole::Attacking),
            "{}: attacking only",
            expected.id
        );
    }
}

#[test]
fn q151_bloodrush_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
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
