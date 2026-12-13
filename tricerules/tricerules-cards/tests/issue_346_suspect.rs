//! Issue #346: the suspected designation (CR 701.60), the `PermanentDesignation` filter predicates,
//! `SetSuspected` and `ClearSuspectedAll`, and the first complete suspect cards. Expectations are
//! printed Oracle values; scenario behaviour lives in tricerules-core's issue_346 suite.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    ConditionObjectRef, EffectSubject, GameCondition, InstructionKind, MassPlayerSet,
    SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{AbilityCost, CardRegistry, Keyword, PermanentDesignation};

const SUSPECTED: &[PermanentDesignation] = &[PermanentDesignation::Suspected];

fn suspects(effect: &SpellEffectKind, expected: fn(&EffectSubject) -> bool) -> bool {
    matches!(
        effect,
        SpellEffectKind::SetSuspected { subject, suspected: true } if expected(subject)
    )
}

#[test]
fn issue_346_person_of_interest_suspects_itself_and_creates_a_detective() {
    let face = FaceExpectation {
        id: "person_of_interest",
        name: "Person of Interest",
        face_id: "person_of_interest",
        mana_cost: "{3}{R}",
        types: &["Creature", "Human", "Rogue"],
        keywords: &[],
        power_toughness: Some((2, 2)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let [suspect, SpellEffectKind::CreateTokens { token, .. }] = trigger.effect.as_slice() else {
        panic!("suspect, then create a token");
    };
    assert!(suspects(suspect, |subject| *subject == EffectSubject::Source));
    assert_eq!(token, "detective_wu_2_2");
}

#[test]
fn issue_346_repeat_offender_branches_on_its_own_designation() {
    let face = FaceExpectation {
        id: "repeat_offender",
        name: "Repeat Offender",
        face_id: "repeat_offender",
        mana_cost: "{1}{B}",
        types: &["Creature", "Human", "Assassin"],
        keywords: &[],
        power_toughness: Some((2, 1)),
    }
    .check();
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    let program = ability.program.as_ref().expect("a resolution program");
    let [step] = program.body.steps.as_slice() else {
        panic!("one If step");
    };
    let InstructionKind::If { condition, yes, no } = &step.kind else {
        panic!("If");
    };
    let GameCondition::ObjectMatches {
        object: ConditionObjectRef::Source,
        filter,
    } = condition.as_ref()
    else {
        panic!("a source designation check");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.required_designations, SUSPECTED);
    assert!(matches!(
        &yes.steps[0].kind,
        InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::PutCounters { subject: EffectSubject::Source, .. })
    ));
    assert!(matches!(
        &no.steps[0].kind,
        InstructionKind::Perform(effect)
            if suspects(effect, |subject| *subject == EffectSubject::Source)
    ));
}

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

#[test]
fn issue_346_mass_clears_scope_by_controller() {
    for (id, name, players) in [
        (
            "eliminate_the_impossible",
            "Eliminate the Impossible",
            MassPlayerSet::Opponents,
        ),
        ("absolving_lammasu", "Absolving Lammasu", MassPlayerSet::All),
    ] {
        let face = tricerules_cards::registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("{name} registered"))
            .primary_face();
        let effects = face.spell_effect.iter().chain(
            face.triggered_abilities
                .iter()
                .flat_map(|t| t.effect.iter()),
        );
        let clears: Vec<_> = effects
            .filter_map(|effect| match effect {
                SpellEffectKind::ClearSuspectedAll { players, filter } => Some((*players, filter)),
                _ => None,
            })
            .collect();
        let [(scope, filter)] = clears.as_slice() else {
            panic!("{name}: one mass clear, got {clears:?}");
        };
        assert_eq!(*scope, players, "{name}");
        assert_eq!(filter.kind, TargetKind::Creature, "{name}");
    }
}

#[test]
fn issue_346_agrus_kos_binds_both_branches_to_its_one_target() {
    let face = FaceExpectation {
        id: "agrus_kos,_spirit_of_justice",
        name: "Agrus Kos, Spirit of Justice",
        face_id: "agrus_kos_spirit_of_justice",
        mana_cost: "{2}{R}{W}",
        types: &["Creature", "Spirit", "Detective"],
        keywords: &[Keyword::DoubleStrike, Keyword::Vigilance],
        power_toughness: Some((2, 4)),
    }
    .check();
    let triggers: Vec<_> = face
        .triggered_abilities
        .iter()
        .map(|t| &t.trigger)
        .collect();
    assert_eq!(
        triggers,
        [
            &TriggerCondition::WhenSelfEntersBattlefield,
            &TriggerCondition::WheneverSelfAttacks {
                minimum_other_attackers: 0,
                first_time_each_turn: false,
            },
        ]
    );
    for trigger in &face.triggered_abilities {
        let program = trigger.program.as_ref().expect("program");
        assert_eq!(program.target_bindings.len(), 2);
        assert!(program
            .target_bindings
            .iter()
            .all(|binding| binding.target_group_index == 0));
        let targeting = trigger.targeting.as_ref().expect("targeting");
        assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (0, 1));
    }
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
fn issue_346_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, face_id, name) in [
        (
            "person_of_interest",
            "person_of_interest",
            "Person of Interest",
        ),
        ("repeat_offender", "repeat_offender", "Repeat Offender"),
        (
            "rubblebelt_braggart",
            "rubblebelt_braggart",
            "Rubblebelt Braggart",
        ),
        ("reasonable_doubt", "reasonable_doubt", "Reasonable Doubt"),
        (
            "caught_red-handed",
            "caught_red_handed",
            "Caught Red-Handed",
        ),
        (
            "eliminate_the_impossible",
            "eliminate_the_impossible",
            "Eliminate the Impossible",
        ),
        (
            "absolving_lammasu",
            "absolving_lammasu",
            "Absolving Lammasu",
        ),
        (
            "rune-brand_juggler",
            "rune_brand_juggler",
            "Rune-Brand Juggler",
        ),
        (
            "agrus_kos,_spirit_of_justice",
            "agrus_kos_spirit_of_justice",
            "Agrus Kos, Spirit of Justice",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, face_id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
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
