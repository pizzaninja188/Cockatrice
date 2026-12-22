//! Registry conformance for the queue-v151 ETB library-reorder cohort.
//!
//! Sage Aven, Sage Owl and Spire Owl each carry flying plus one enters-the-battlefield trigger
//! that looks at the top four cards and puts them back in any order. Expectations come from the
//! pinned bulk, not from the definition under test.
use tricerules_cards::primitives::{
    Keyword, LibraryPartitionKind, SpellEffectKind, TriggerCondition,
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
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "sage_aven",
        name: "Sage Aven",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Bird", "Wizard"],
        power: 1,
        toughness: 3,
        fingerprint: "cfef035652b6276f18bdad0ed4318c9c3f59d4a4257556de4de61a4f49dc21fe",
    },
    Identity {
        id: "sage_owl",
        name: "Sage Owl",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Bird"],
        power: 1,
        toughness: 1,
        fingerprint: "21fb05a99dbf7d3abfd0be86e4a493c9d77093ce1f9f274bb194df70c8875415",
    },
    Identity {
        id: "spire_owl",
        name: "Spire Owl",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Bird"],
        power: 1,
        toughness: 1,
        fingerprint: "21fb05a99dbf7d3abfd0be86e4a493c9d77093ce1f9f274bb194df70c8875415",
    },
];

#[test]
fn q151_library_reorder_identity_matches_the_pinned_bulk() {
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
fn q151_library_reorder_cards_match_the_printed_flying_and_look_trigger() {
    for expected in CASES {
        let f = face(expected.id);
        assert_eq!(f.keywords, [Keyword::Flying], "{}: flying", expected.id);
        assert!(
            f.spell_effect.is_empty(),
            "{}: no spell effect",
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

        let [triggered] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one entry trigger", expected.id);
        };
        assert_eq!(
            triggered.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{}: entry trigger",
            expected.id
        );
        assert_eq!(
            triggered.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: printed trigger line",
            expected.id
        );
        assert!(
            matches!(
                triggered.effect.as_slice(),
                [SpellEffectKind::LibraryPartition {
                    count: 4,
                    top_min: 4,
                    top_max: Some(4),
                    kind: LibraryPartitionKind::Look,
                }]
            ),
            "{}: look at four, keep all four on top",
            expected.id
        );
    }
}

#[test]
fn q151_library_reorder_fingerprints_match_the_pinned_oracle_text() {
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
