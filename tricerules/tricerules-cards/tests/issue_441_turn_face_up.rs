//! Issue #441: `SpellEffectKind::TurnFaceUp`, the CR 110.5 `face_down` status predicate on
//! `ObjectFilter`, the CR 101.2 `ProhibitPermanentChange` prohibition that now governs every way
//! of turning a permanent face up, and the first complete cards: Break Open, Ixidor, Reality
//! Sculptor and Skirk Alarmist.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{
    CreatureScopeFilter, EffectSubject, ObjectFilter, SpellEffectKind, StaticAbilityDef,
    TargetController, TargetKind,
};
use tricerules_cards::{AbilityPresentation, CardRegistry};

fn face_down_creature(controller: TargetController) -> EffectSubject {
    EffectSubject::Chosen(Box::new(ObjectFilter {
        kind: TargetKind::Creature,
        controller,
        face_down: Some(true),
        ..ObjectFilter::default()
    }))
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
            count: None,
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
