//! Registry conformance for the queue-v151 flash-Equipment cohort.
//!
//! Twin Blades, Bladed Battle-Fan, Stolen Stark Tech, Celestial Armor and Silver Shroud Costume
//! share Flash, one entry-attach trigger with an until-end-of-turn keyword grant, one
//! `AttachedModifier`, and one printed `Equip` ability. Every name, cost, type line and
//! fingerprint below comes from the pinned Scryfall bulk; no expectation derives from the
//! definition under test.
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
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "twin_blades",
        name: "Twin Blades",
        cost: "{2}{R}",
        mana_value: 3,
        fingerprint: "49c34ce467cbe5c553734a2a690cbacfdbaa692737a2de8e7450407665ba793a",
    },
    Identity {
        id: "bladed_battle-fan",
        name: "Bladed Battle-Fan",
        cost: "{1}{B}",
        mana_value: 2,
        fingerprint: "2a4676dc40a67bc2888bdfaca9deb364863f73075e4b23d4b736598c7d0a44c0",
    },
    Identity {
        id: "stolen_stark_tech",
        name: "Stolen Stark Tech",
        cost: "{1}{B}",
        mana_value: 2,
        fingerprint: "db12c42a1de07d0a13d68e934bed528e044461b4808ed677fffb26e7552536b8",
    },
    Identity {
        id: "celestial_armor",
        name: "Celestial Armor",
        cost: "{2}{W}",
        mana_value: 3,
        fingerprint: "b6eae23aa4fd513dfb8a32a7939a3b59bae765906a4fd11ab6fcd2c3a755588e",
    },
    Identity {
        id: "silver_shroud_costume",
        name: "Silver Shroud Costume",
        cost: "{2}",
        mana_value: 2,
        fingerprint: "c7cbb418d4ee60c43beb77c015d9a05ab2f513a75c73aa282507f5adb948f798",
    },
];

#[test]
fn q151_flash_equipment_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 1, "{}: single face", expected.id);
        let f = face(expected.id);
        let expected_face_id = expected.id.replace('-', "_");
        assert_eq!(f.face_id.as_str(), expected_face_id, "{}", expected.id);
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
            ["Artifact", "Equipment"],
            "{}: type line",
            expected.id
        );
        assert_eq!(f.power, None, "{}: no power", expected.id);
        assert_eq!(f.toughness, None, "{}: no toughness", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
    }
}

#[test]
fn q151_flash_equipment_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2],
            expected.id.replace('-', "_"),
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
