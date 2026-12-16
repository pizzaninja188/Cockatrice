//! Issue #441: `SpellEffectKind::TurnFaceUp`, the CR 110.5 `face_down` status predicate on
//! `ObjectFilter`, the CR 101.2 `ProhibitPermanentChange` prohibition that now governs every way
//! of turning a permanent face up, and the first complete cards: Break Open, Ixidor, Reality
//! Sculptor and Skirk Alarmist.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    CreatureScopeFilter, EffectSubject, ObjectFilter, ProhibitedPermanentChange,
    ProhibitedPermanentScope, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{AbilityCost, AbilityPresentation, CardRegistry, Keyword};

fn face_down_creature(controller: TargetController) -> EffectSubject {
    EffectSubject::Chosen(Box::new(ObjectFilter {
        kind: TargetKind::Creature,
        controller,
        face_down: Some(true),
        ..ObjectFilter::default()
    }))
}

#[test]
fn issue_441_break_open_maps_turn_face_up_on_an_opponents_face_down_creature() {
    let face = FaceExpectation {
        id: "break_open",
        name: "Break Open",
        face_id: "break_open",
        mana_cost: "{1}{R}",
        types: &["Instant"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    assert_eq!(
        face.spell_effect,
        vec![SpellEffectKind::TurnFaceUp {
            subject: face_down_creature(TargetController::Opponent),
        }]
    );
    assert!(face.static_abilities.is_empty() && face.activated_abilities.is_empty());
}

#[test]
fn issue_441_ixidor_maps_a_face_down_anthem_and_a_paid_turn_face_up_ability() {
    let face = FaceExpectation {
        id: "ixidor,_reality_sculptor",
        name: "Ixidor, Reality Sculptor",
        face_id: "ixidor_reality_sculptor",
        mana_cost: "{3}{U}{U}",
        types: &["Creature", "Human", "Wizard"],
        keywords: &[],
        power_toughness: Some((3, 4)),
    }
    .check();
    assert_eq!(face.supertypes, vec!["Legendary".to_string()]);
    let [anthem] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        anthem.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        anthem.definition,
        StaticAbilityDef::AnthemPt {
            filter: CreatureScopeFilter {
                controller: None,
                exclude_self: false,
                matching: Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    face_down: Some(true),
                    ..ObjectFilter::default()
                }),
            },
            delta_power: 1,
            delta_toughness: 1,
            condition: None,
        }
    );
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ron::to_string(&ability.costs).expect("costs"),
        r#"[Mana("{2}{U}")]"#
    );
    assert_eq!(
        ability.effect,
        vec![SpellEffectKind::TurnFaceUp {
            subject: face_down_creature(TargetController::Any),
        }]
    );
}

#[test]
fn issue_441_skirk_alarmist_maps_turn_face_up_then_a_delayed_sacrifice_of_the_same_target() {
    let face = FaceExpectation {
        id: "skirk_alarmist",
        name: "Skirk Alarmist",
        face_id: "skirk_alarmist",
        mana_cost: "{1}{R}",
        types: &["Creature", "Human", "Wizard"],
        keywords: &[Keyword::Haste],
        power_toughness: Some((1, 2)),
    }
    .check();
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, vec![AbilityCost::Tap]);
    let target = face_down_creature(TargetController::You);
    let [SpellEffectKind::TurnFaceUp { subject }, SpellEffectKind::CreateDelayedTrigger {
        subject: Some(watched),
        affected_player: None,
        ability: delayed,
    }] = ability.effect.as_slice()
    else {
        panic!("turn face up, then a delayed trigger: {:?}", ability.effect);
    };
    assert_eq!((subject, watched), (&target, &target));
    assert_eq!(delayed.trigger, TriggerCondition::AtBeginningOfNextEndStep);
    assert_eq!(
        delayed.effect,
        vec![SpellEffectKind::Sacrifice {
            subject: EffectSubject::TriggerObject,
        }]
    );
    let targeting = ability.targeting.as_ref().expect("one target");
    let [group] = targeting.groups.as_slice() else {
        panic!("one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(
        group.effect_indices,
        vec![0, 1],
        "both instructions name it"
    );
}

#[test]
fn issue_441_unable_to_scream_prohibits_turning_face_up_by_any_means() {
    let face = tricerules_cards::registry::global()
        .get("unable_to_scream")
        .expect("Unable to Scream")
        .primary_face();
    assert!(face.static_abilities.iter().any(|ability| {
        ability.definition
            == StaticAbilityDef::ProhibitPermanentChange {
                change: ProhibitedPermanentChange::TurnFaceUp,
                affected: ProhibitedPermanentScope::AttachedPermanent,
            }
    }));
}

fn fixture(body: &str) -> String {
    format!(
        r#"(id: "face_up_fixture", name: "Face Up Fixture", face_id: "face_up_fixture",
            mana_cost: "{{1}}", {body})"#
    )
}

fn rejection(body: &str) -> String {
    match CardRegistry::from_chunks_and_tokens(&[&fixture(body)], &[]) {
        Ok(_) => panic!("must be rejected: {body}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn issue_441_face_down_filter_round_trips_and_is_omitted_when_unset() {
    let filter: ObjectFilter =
        ron::from_str("(kind: Creature, face_down: Some(false))").expect("face-up filter");
    assert_eq!(filter.face_down, Some(false));
    let written = ron::to_string(&filter).expect("serialize");
    assert!(written.contains("face_down:Some(false)"), "{written}");
    assert_eq!(
        ron::from_str::<ObjectFilter>(&written).expect("reparse"),
        filter
    );
    let unset = ron::to_string(&ObjectFilter::default_creature()).expect("serialize");
    assert!(
        !unset.contains("face_down"),
        "an unset status predicate keeps existing serialized filters unchanged: {unset}"
    );
}

#[test]
fn issue_441_registry_rejects_player_targets_and_spell_self_reference() {
    let player = rejection(
        r#"types: ["Instant"],
           spell_effect: [TurnFaceUp(subject: Chosen((kind: AnyPlayer)))]"#,
    );
    assert!(player.contains("cannot target players"), "{player}");

    let any_target = rejection(
        r#"types: ["Instant"],
           spell_effect: [TurnFaceUp(subject: Chosen((kind: AnyTarget, face_down: true)))]"#,
    );
    assert!(any_target.contains("permanent-only kind"), "{any_target}");

    let spell_source =
        rejection(r#"types: ["Instant"], spell_effect: [TurnFaceUp(subject: Source)]"#);
    assert!(spell_source.contains("source-bound"), "{spell_source}");
}

#[test]
fn issue_441_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, face_id, expected) in [
        (
            "break_open",
            "Break Open",
            "break_open",
            "2510eccd3c3f1e8c050b87560009bb2875426e09cee7431b3c3728b576f13600",
        ),
        (
            "ixidor,_reality_sculptor",
            "Ixidor, Reality Sculptor",
            "ixidor_reality_sculptor",
            "80b1437bd840e7c6029732d6df44561cce20536bfee9cad0094d531f3715415c",
        ),
        (
            "skirk_alarmist",
            "Skirk Alarmist",
            "skirk_alarmist",
            "e66902205435c083afdb8035e9ac7e75a9b284ece7a74fb4848cf9bec7ef6bec",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[..4], [id, name, face_id, name], "{id}");
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
