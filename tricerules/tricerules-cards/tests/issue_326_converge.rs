//! Issue #326: converge reads one cast receipt of the distinct colors of mana spent to cast an
//! object, wherever that cast is in scope: the entering object's own replacement (Rancorous
//! Archaic), the resolving spell itself (Together as One) and, through
//! `CountExpression::TriggeringSpellManaColorsSpent`, a cast trigger (Magmablood Archaic).
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, CountExpression, PtScaleBasis, SpellEffectKind, StaticAbilityDef,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{CardRegistry, CounterKind, Keyword};

const FINGERPRINTS: &[(&str, &str, &str)] = &[
    (
        "rancorous_archaic",
        "Rancorous Archaic",
        "1d290bc0aa07df906bc0740fd899967767d5fc29c2bc145f755474e8c26f51b5",
    ),
    (
        "together_as_one",
        "Together as One",
        "9c4c13d5fe20f0b3aeafca5bde9b934d63ed243d403a263b03c581af9b13aa76",
    ),
    (
        "magmablood_archaic",
        "Magmablood Archaic",
        "c52803a0eb357e523570c96143bc07abee002508a4ce9a935be921183cac023a",
    ),
];

fn converge() -> Amount {
    Amount::Count(CountExpression::ManaColorsSpentToCast)
}

fn assert_converge_entry(face: &tricerules_cards::CardFace) {
    assert_eq!(face.static_abilities.len(), 1);
    assert!(matches!(
        &face.static_abilities[0].definition,
        StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::PlusOnePlusOne,
            amount,
            cast_cost_condition: None,
            ..
        } if *amount == converge()
    ));
}

#[test]
fn issue_326_rancorous_archaic_enters_with_a_counter_per_color_spent() {
    let face = FaceExpectation {
        id: "rancorous_archaic",
        name: "Rancorous Archaic",
        face_id: "rancorous_archaic",
        mana_cost: "{5}",
        types: &["Creature", "Avatar"],
        keywords: &[Keyword::Reach, Keyword::Trample],
        power_toughness: Some((2, 2)),
    }
    .check();
    assert_converge_entry(face);
    assert!(face.triggered_abilities.is_empty() && face.activated_abilities.is_empty());
}

#[test]
fn issue_326_together_as_one_reads_its_own_receipt_in_three_clauses() {
    let face = FaceExpectation {
        id: "together_as_one",
        name: "Together as One",
        face_id: "together_as_one",
        mana_cost: "{6}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [SpellEffectKind::TargetPlayerDraws {
        count: draw,
        target: player,
    }, SpellEffectKind::DamageTarget {
        amount: damage,
        target: any,
    }, SpellEffectKind::GainLife { amount: life, who }] = face.spell_effect.as_slice()
    else {
        panic!("draw, damage, gain life: {:?}", face.spell_effect);
    };
    assert_eq!([draw, damage, life], [&converge(); 3]);
    assert_eq!(player.kind, TargetKind::AnyPlayer);
    assert_eq!(any.kind, TargetKind::AnyTarget);
    assert_eq!(
        *who,
        tricerules_cards::primitives::PlayerRecipient::Controller
    );
    let groups = &face.targeting.as_ref().expect("targets").groups;
    assert_eq!(
        groups
            .iter()
            .map(|group| (group.min, group.max, group.effect_indices.clone()))
            .collect::<Vec<_>>(),
        [(1, 1, vec![0]), (1, 1, vec![1])]
    );
}

#[test]
fn issue_326_magmablood_archaic_pumps_by_the_triggering_spells_colors() {
    let face = FaceExpectation {
        id: "magmablood_archaic",
        name: "Magmablood Archaic",
        face_id: "magmablood_archaic",
        mana_cost: "{2/R}{2/R}{2/R}",
        types: &["Creature", "Avatar"],
        keywords: &[Keyword::Reach, Keyword::Trample],
        power_toughness: Some((2, 2)),
    }
    .check();
    assert_converge_entry(face);
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one cast trigger");
    };
    let TriggerCondition::WheneverPlayerCastsSpell { filter, .. } = &trigger.trigger else {
        panic!("a spell-cast trigger: {:?}", trigger.trigger);
    };
    assert_eq!(filter.card_type, Some(CardTypeFilter::InstantOrSorcery));
    assert!(trigger.intervening_if.is_none() && !trigger.may);
    let [SpellEffectKind::PumpAll {
        filter,
        power: 0,
        toughness: 0,
        scale: Some(scale),
    }] = trigger.effect.as_slice()
    else {
        panic!("one scaled PumpAll: {:?}", trigger.effect);
    };
    assert!(filter.controller.is_some() && !filter.exclude_self);
    assert_eq!(
        scale.basis,
        PtScaleBasis::Amount(Amount::Count(
            CountExpression::TriggeringSpellManaColorsSpent
        ))
    );
    assert_eq!((scale.power_per_unit, scale.toughness_per_unit), (1, 0));
}

#[test]
fn issue_326_registry_rejects_cast_colors_where_no_cast_is_in_scope() {
    let card = |abilities: &str| {
        format!(
            r#"(id: "test", name: "Test", face_id: "test", types: ["Creature"], power: 1, toughness: 1, {abilities})"#
        )
    };
    for (abilities, reason) in [
        (
            r#"static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: EntersWithCounters(affected: Creatures((who: Controller)), counter: PlusOnePlusOne, amount: Count(ManaColorsSpentToCast)))]"#,
            "another creature's entry is not this object's cast",
        ),
        (
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: Count(TriggeringSpellManaColorsSpent))])]"#,
            "an entry trigger has no triggering spell",
        ),
        (
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback, costs: [Tap], effect: [GainLife(amount: Count(TriggeringSpellManaColorsSpent))])]"#,
            "an activated ability has no triggering spell",
        ),
    ] {
        assert!(
            CardRegistry::from_chunks_and_tokens(&[&card(abilities)], &[]).is_err(),
            "{reason}"
        );
    }
    let ability_reads_own_cast = card(
        r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: Count(ManaColorsSpentToCast))])]"#,
    );
    CardRegistry::from_chunks_and_tokens(&[&ability_reads_own_cast], &[])
        .expect("a permanent's ability reads the receipt of the cast that became it");
}

#[test]
fn issue_326_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, expected) in FINGERPRINTS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[..4], [id, name, id, name]);
        assert_eq!(fields[4].trim_end(), expected, "fingerprint drift for {id}");
    }
}
