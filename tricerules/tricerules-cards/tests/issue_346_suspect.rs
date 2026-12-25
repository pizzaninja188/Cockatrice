//! Issue #346: the suspected designation (CR 701.60), the `PermanentDesignation` filter predicates,
//! `SetSuspected` and `ClearSuspectedAll`, and the first complete suspect cards. Expectations are
//! printed Oracle values; scenario behaviour lives in tricerules-core's issue_346 suite.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{
    ConditionObjectRef, GameCondition, SpellEffectKind, TargetKind,
};
use tricerules_cards::{AbilityCost, CardRegistry, PermanentDesignation};

const SUSPECTED: &[PermanentDesignation] = &[PermanentDesignation::Suspected];

#[test]
fn issue_346_rubblebelt_braggart_triggers_only_while_unsuspected() {
    let face = FaceExpectation {
        id: "rubblebelt_braggart",
        name: "Rubblebelt Braggart",
        face_id: "rubblebelt_braggart",
        mana_cost: "{4}{R}",
        types: &["Creature", "Lizard", "Warrior"],
        keywords: &[],
        power_toughness: Some((5, 5)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert!(trigger.may, "you may suspect it");
    let Some(GameCondition::ObjectMatches {
        object: ConditionObjectRef::Source,
        filter,
    }) = &trigger.intervening_if
    else {
        panic!("CR 603.4 intervening if on its own designation");
    };
    assert_eq!(filter.excluded_designations, SUSPECTED);
    assert!(filter.required_designations.is_empty());
}

#[test]
fn issue_346_rune_brand_juggler_sacrifices_only_a_suspected_creature() {
    let face = FaceExpectation {
        id: "rune-brand_juggler",
        name: "Rune-Brand Juggler",
        face_id: "rune_brand_juggler",
        mana_cost: "{B}{R}",
        types: &["Creature", "Human", "Shaman"],
        keywords: &[],
        power_toughness: Some((2, 2)),
    }
    .check();
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    let [AbilityCost::Mana(_), AbilityCost::SacrificePermanent { filter, .. }] =
        ability.costs.as_slice()
    else {
        panic!("mana and a sacrifice");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.required_designations, SUSPECTED);
}

fn fixture(body: &str) -> String {
    format!(
        r#"(id: "suspect_fixture", name: "Suspect Fixture", face_id: "suspect_fixture",
            mana_cost: "{{1}}", types: ["Creature"], power: 1, toughness: 1, {body})"#
    )
}

fn registers(body: &str) -> Result<(), String> {
    CardRegistry::from_chunks_and_tokens(&[&fixture(body)], &[])
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[test]
fn issue_346_designation_predicates_round_trip_and_reject_contradictions() {
    let written = ron::to_string(&tricerules_cards::primitives::ObjectFilter {
        kind: TargetKind::Creature,
        excluded_designations: SUSPECTED.to_vec(),
        ..Default::default()
    })
    .expect("serialize");
    assert!(
        written.contains("excluded_designations:[Suspected]")
            && !written.contains("required_designations"),
        "{written}"
    );

    let activated = |filter: &str| {
        format!(
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
                costs: [Tap], effect: [SetSuspected(subject: Chosen({filter}), suspected: true)],
                targeting: Some((groups: [(min: 1, max: 1, effect_indices: [0])])))]"#
        )
    };
    registers(&activated(
        "(kind: Creature, excluded_designations: [Suspected])",
    ))
    .expect("suspect target creature that isn't suspected");
    let error = registers(&activated(
        "(kind: Creature, required_designations: [Suspected], excluded_designations: [Suspected])",
    ))
    .expect_err("contradiction");
    assert!(
        error.contains("both require and exclude designation"),
        "{error}"
    );
    let error = registers(&activated(
        "(kind: Creature, required_designations: [Suspected, Suspected])",
    ))
    .expect_err("duplicate");
    assert!(error.contains("repeat a designation"), "{error}");
}

#[test]
fn issue_346_ability_source_conditions_admit_designations_but_no_other_characteristics() {
    let program = |filter: &str| {
        format!(
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
                costs: [Tap], effect: [],
                program: Some((body: (steps: [(id: "check", kind: If(
                    condition: ObjectMatches(object: Source, filter: {filter}),
                    yes: (steps: [(id: "suspect", kind: Perform(SetSuspected(subject: Source, suspected: false)))]),
                    no: (steps: []),
                ))]))))]"#
        )
    };
    registers(&program(
        "(kind: AnyPermanent, required_designations: [Suspected])",
    ))
    .expect("its own designation");
    registers(&program("(kind: AnyPermanent)")).expect("still on the battlefield");
    let error = registers(&program(
        "(kind: AnyPermanent, required_designations: [Suspected], required_keywords: [Flying])",
    ))
    .expect_err("a source characteristic stays outside the family");
    assert!(
        error.contains("If condition uses context outside"),
        "{error}"
    );
}

#[test]
fn issue_346_generated_prompts_name_the_designation() {
    use tricerules_cards::primitives::{TargetSchema, TargetingDef};
    for (filter, max, expected) in [
        (
            "(kind: Creature, required_designations: [Suspected])",
            1,
            "Choose target suspected creature",
        ),
        (
            "(kind: Creature, excluded_designations: [Suspected])",
            1,
            "Choose target creature that isn't suspected",
        ),
        (
            "(kind: Creature, excluded_designations: [Suspected])",
            2,
            "Choose up to two target creatures that aren't suspected",
        ),
    ] {
        let effects: Vec<SpellEffectKind> = ron::from_str(&format!(
            "[SetSuspected(subject: Chosen({filter}), suspected: true)]"
        ))
        .expect("effects");
        let targeting: TargetingDef = ron::from_str(&format!(
            "(groups: [(min: {min}, max: {max}, effect_indices: [0])])",
            min = if max == 1 { 1 } else { 0 }
        ))
        .expect("targeting");
        let schema = TargetSchema::compile(&effects, Some(&targeting)).expect("schema");
        assert_eq!(
            schema.groups[0].prompt.as_ref(),
            expected,
            "{filter} max {max}"
        );
    }
}

/// Facts an ability can't have are rejected when the card loads, not read as empty in play.
#[test]
fn issue_346_new_vocabulary_is_rejected_where_nothing_supplies_it() {
    let triggered = |trigger: &str, body: &str| {
        format!(
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
                trigger: {trigger}, {body})]"#
        )
    };
    let entry = |cardinality: &str| {
        format!("WheneverPermanentEntersBattlefield(controller: Controller, cardinality: {cardinality})")
    };
    let choose = "ChoosePermanents(filter: (kind: Creature), min: 0, max: 1, constraints: [AmongTriggerObjects])";
    let program =
        format!(r#"program: Some((body: (steps: [(id: "choose", kind: Perform({choose}))])))"#);
    let flat = format!("effect: [{choose}]");
    let lose = r#"effect: [TargetPlayerLosesLife(amount: EventCount, target: (kind: OpponentPlayer))],
        targeting: Some((groups: [(min: 1, max: 1, effect_indices: [0])]))"#;
    let counted = |source: &str, action: &str| {
        format!(
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
                costs: [SacrificePermanent(filter: (kind: Creature, controller: You))],
                effect: [Draw(count: Count(CardsMatchingResult(filter: (source: {source},
                    action: {action}, players: Controller, required_designations: [Suspected]))))])]"#
        )
    };
    let returned = |destination: &str| {
        triggered(
            "WhenSelfDies",
            &format!(
                "effect: [ReturnTriggeredCard(reference: AbilitySource, from: [Graveyard], destination: {destination}, suspected: true)]"
            ),
        )
    };
    for accepted in [
        triggered(&entry("OneOrMore"), &program),
        triggered("WheneverSelfIsDealtDamage(minimum: 1)", lose),
        counted("Payment", "Sacrifice"),
        returned("Battlefield"),
    ] {
        registers(&accepted).unwrap_or_else(|error| panic!("{accepted}: {error}"));
    }
    for (rejected, expected) in [
        (
            triggered(&entry("EachObject"), &program),
            "TriggerObjectGroup",
        ),
        (
            triggered(&entry("OneOrMore"), &flat),
            "requires an authored Program",
        ),
        (
            triggered("WhenSelfEntersBattlefield", lose),
            "trigger-event count",
        ),
        (
            counted("PreviousEffect", "Sacrifice"),
            "recorded only by a sacrifice or tap",
        ),
        (returned("Hand"), "owner-hand return"),
        (
            triggered(
                "WheneverPermanentEntersBattlefield(controller: Controller, filter: (required_designations: [Suspected]))",
                "effect: [Draw(count: 1)]",
            ),
            "no designation yet",
        ),
        (
            triggered(
                "WheneverCardsLeaveGraveyard(filter: (required_designations: [Suspected]))",
                "effect: [Draw(count: 1)]",
            ),
            "cannot read counters or designations",
        ),
    ] {
        let error = registers(&rejected).expect_err(&rejected);
        assert!(error.contains(expected), "{expected}: {error}");
    }
}
