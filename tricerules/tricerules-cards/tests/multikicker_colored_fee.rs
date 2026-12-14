//! Issue #556: Multikicker with a generic-plus-colored fee. Skitter of Lizards, Gnarlid Pack and
//! Apex Hawks link one repeated fee to an entry count of +1/+1 counters.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{Amount, CountExpression, ManaCostChoiceKind, StaticAbilityDef};
use tricerules_cards::{
    AbilityPresentation, CastCostOptionDef, ChoicePresentation, CounterKind, FixedMana, Keyword,
};

fn check(face: FaceExpectation, fee: &str, unit: FixedMana, entry_line: u16) {
    let face = face.check();
    let [group] = face.cast_cost_groups.as_slice() else {
        panic!("one Multikicker group");
    };
    assert_eq!((group.min, group.max), (0, 1));
    assert_eq!(
        group.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let [option] = group.options.as_slice() else {
        panic!("one repeated fee option");
    };
    let CastCostOptionDef::Mana {
        option_id,
        kind,
        cost,
        presentation,
    } = option
    else {
        panic!("typed repeated mana fee");
    };
    assert_eq!(*kind, ManaCostChoiceKind::Multikicker);
    assert_eq!(cost.to_string(), fee);
    assert_eq!(*presentation, ChoicePresentation::OracleLines(vec![1]));
    assert_eq!(option.multikicker_unit(), Some(unit));
    let [entry] = face.static_abilities.as_slice() else {
        panic!("one entry replacement");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![entry_line])
    );
    let StaticAbilityDef::EntersWithCounters {
        counter,
        amount: Amount::Count(CountExpression::CastCostPaymentCount { cost: link }),
        ..
    } = &entry.definition
    else {
        panic!("entry count linked to the Multikicker payments");
    };
    assert_eq!(*counter, CounterKind::PlusOnePlusOne);
    assert_eq!(link.group_id, group.group_id);
    assert_eq!(&link.option_id, option_id);
    assert!(face.spell_effect.is_empty());
    assert!(face.triggered_abilities.is_empty());
    assert!(face.activated_abilities.is_empty());
}

fn fee(color: usize) -> FixedMana {
    let mut typed = [0; 6];
    typed[color] = 1;
    FixedMana { typed, generic: 1 }
}

#[test]
fn issue_556_skitter_of_lizards_maps_haste_and_a_repeated_one_red_fee() {
    check(
        FaceExpectation {
            id: "skitter_of_lizards",
            name: "Skitter of Lizards",
            face_id: "skitter_of_lizards",
            mana_cost: "{R}",
            types: &["Creature", "Lizard"],
            keywords: &[Keyword::Haste],
            power_toughness: Some((1, 1)),
        },
        "{1}{R}",
        fee(3),
        3,
    );
}

#[test]
fn issue_556_gnarlid_pack_maps_a_repeated_one_green_fee() {
    check(
        FaceExpectation {
            id: "gnarlid_pack",
            name: "Gnarlid Pack",
            face_id: "gnarlid_pack",
            mana_cost: "{1}{G}",
            types: &["Creature", "Beast"],
            keywords: &[],
            power_toughness: Some((2, 2)),
        },
        "{1}{G}",
        fee(4),
        2,
    );
}

#[test]
fn issue_556_apex_hawks_maps_flying_and_a_repeated_one_white_fee() {
    check(
        FaceExpectation {
            id: "apex_hawks",
            name: "Apex Hawks",
            face_id: "apex_hawks",
            mana_cost: "{2}{W}",
            types: &["Creature", "Bird"],
            keywords: &[Keyword::Flying],
            power_toughness: Some((2, 2)),
        },
        "{1}{W}",
        fee(0),
        3,
    );
}

#[test]
fn issue_556_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("skitter_of_lizards", "Skitter of Lizards"),
        ("gnarlid_pack", "Gnarlid Pack"),
        ("apex_hawks", "Apex Hawks"),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
