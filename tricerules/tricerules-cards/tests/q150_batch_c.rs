//! Registry conformance for the queue-v150 counter-keyword-anthem cohort.
//!
//! Each card grants one printed keyword to creatures you control with a +1/+1 counter. The
//! printed parameter is the keyword, the source-inclusion rule ("each" vs "each other"), and
//! Hagra's two-counter entry replacement. Expectations come from the pinned bulk.
use tricerules_cards::primitives::{CounterKind, CreatureScopeController, StaticAbilityDef};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Keyword, Layout, ManaCost,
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

struct Identity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keyword: Keyword,
    exclude_self: bool,
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "crowned_ceratok",
        face_id: "crowned_ceratok",
        name: "Crowned Ceratok",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Creature", "Rhino"],
        power: 4,
        toughness: 3,
        keyword: Keyword::Trample,
        exclude_self: false,
        fingerprint: "f49584dace6dce63781a1cda28d48a75cf713c12ea3d0dd0bb34d110553a2f29",
    },
    Identity {
        id: "bushmaster,_coiled_henchman",
        face_id: "bushmaster_coiled_henchman",
        name: "Bushmaster, Coiled Henchman",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Snake", "Human", "Villain"],
        power: 2,
        toughness: 1,
        keyword: Keyword::Deathtouch,
        exclude_self: true,
        fingerprint: "3a5ac67d0869ade7ea2f588dec1596d9d9aff1bef1bd8fb589ec67cdeed265c7",
    },
    Identity {
        id: "hagra_constrictor",
        face_id: "hagra_constrictor",
        name: "Hagra Constrictor",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Snake"],
        power: 0,
        toughness: 0,
        keyword: Keyword::Menace,
        exclude_self: false,
        fingerprint: "b58d8d2543382a50f3dad50a86bc9ac29e5336220c389389699b7277cd9a940e",
    },
];

#[test]
fn q150_counter_anthem_identity_matches_the_pinned_bulk() {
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
        if expected.id == "bushmaster,_coiled_henchman" {
            assert_eq!(
                f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
                ["Legendary"],
                "{}: legendary",
                expected.id
            );
        }
    }
}

#[test]
fn q150_counter_anthem_cards_have_the_printed_counter_scoped_keyword_static() {
    for expected in CASES {
        let f = face(expected.id);
        assert_eq!(
            f.keywords,
            if expected.id == "hagra_constrictor" {
                vec![]
            } else {
                vec![expected.keyword]
            },
            "{}: only the printed face keyword",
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

        let anthem_index = if expected.id == "hagra_constrictor" {
            1
        } else {
            0
        };
        let anthem = f
            .static_abilities
            .get(anthem_index)
            .unwrap_or_else(|| panic!("{}: anthem static", expected.id));
        assert_eq!(
            anthem.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: printed anthem line",
            expected.id
        );
        let StaticAbilityDef::AnthemKeyword {
            filter, keyword, ..
        } = &anthem.definition
        else {
            panic!("{}: AnthemKeyword definition", expected.id);
        };
        assert_eq!(
            *keyword, expected.keyword,
            "{}: granted keyword",
            expected.id
        );
        assert_eq!(
            filter.controller,
            Some(CreatureScopeController::YouControl),
            "{}: creatures you control",
            expected.id
        );
        assert_eq!(
            filter.exclude_self, expected.exclude_self,
            "{}: each vs each other",
            expected.id
        );
        assert_eq!(
            filter.matching.required_counter,
            Some(CounterKind::PlusOnePlusOne),
            "{}: +1/+1 counter scope",
            expected.id
        );
        assert_eq!(
            filter.matching.kind,
            tricerules_cards::primitives::TargetKind::Creature,
            "{}: creature scope",
            expected.id
        );

        if expected.id == "hagra_constrictor" {
            assert_eq!(
                f.static_abilities.len(),
                2,
                "Hagra: entry replacement and anthem"
            );
            let entry = &f.static_abilities[0];
            assert_eq!(
                entry.presentation,
                AbilityPresentation::OracleLines(vec![1]),
                "Hagra: printed entry line"
            );
            let StaticAbilityDef::EntersWithCounters {
                counter, amount, ..
            } = &entry.definition
            else {
                panic!("Hagra: EntersWithCounters definition");
            };
            assert_eq!(*counter, CounterKind::PlusOnePlusOne);
            assert_eq!(*amount, tricerules_cards::Amount::Fixed(2));
        } else {
            assert_eq!(
                f.static_abilities.len(),
                1,
                "{}: only the anthem static",
                expected.id
            );
        }
    }
}

#[test]
fn q150_counter_anthem_fingerprints_match_the_pinned_oracle_text() {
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
