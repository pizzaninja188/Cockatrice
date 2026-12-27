//! Issue #552: `CounterKind::PowerToughness`, the CR 122.1a +X/+Y and -X/-Y counters other than
//! +1/+1 and -1/-1, and its first complete cards: Lightning Serpent, Wall of Resistance and
//! Living Armor.

use tricerules_cards::primitives::{EffectSubject, SpellEffectKind};
use tricerules_cards::{AbilityCost, CardRegistry, CounterKind, PowerToughnessCounter};

fn pt(power: i8, toughness: i8) -> CounterKind {
    CounterKind::PowerToughness(PowerToughnessCounter::new(power, toughness).expect("valid"))
}

fn fixture(body: &str) -> String {
    format!(
        r#"(id: "pt_counter_fixture", name: "PT Counter Fixture", face_id: "pt_counter_fixture",
            mana_cost: "{{1}}", types: ["Artifact"], {body})"#
    )
}

#[test]
fn issue_552_counter_kind_round_trips_through_removal_costs_and_target_filters() {
    // Balduvian Hydra's "Remove a +1/+0 counter" and a target that must carry a +0/+1 counter.
    let source = fixture(
        r#"activated_abilities: [(
            ability_id: "activated_01", presentation: Fallback,
            costs: [RemoveCounters(counter: Some(PowerToughness((power: 1, toughness: 0))), count: 1)],
            effect: [PutCounters(
                counter: PowerToughness((power: 0, toughness: -1)), count: 1,
                subject: Chosen((kind: Creature,
                    required_counter: Some(PowerToughness((power: 0, toughness: 1))))),
            )],
            targeting: Some((groups: [(min: 1, max: 1, effect_indices: [0])])),
        )]"#,
    );
    let registry = CardRegistry::from_chunks_and_tokens(&[&source], &[]).expect("registers");
    let face = registry
        .get("pt_counter_fixture")
        .expect("fixture")
        .primary_face();
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one ability");
    };
    let [AbilityCost::RemoveCounters {
        counter, count: 1, ..
    }] = ability.costs.as_slice()
    else {
        panic!("a counter removal cost");
    };
    assert_eq!(*counter, Some(pt(1, 0)));
    let [SpellEffectKind::PutCounters {
        counter,
        subject: EffectSubject::Chosen(target),
        ..
    }] = ability.effect.as_slice()
    else {
        panic!("a targeted counter placement");
    };
    assert_eq!(*counter, pt(0, -1));
    assert_eq!(counter.label(), "-0/-1");
    assert_eq!(target.required_counter, Some(pt(0, 1)));

    let written = ron::to_string(&ability.costs).expect("serialize");
    assert_eq!(
        written,
        "[RemoveCounters(counter:Some(PowerToughness((power:1,toughness:0))),count:1,payment_source:Source)]"
    );
}

#[test]
fn issue_552_registry_rejects_non_canonical_power_toughness_counters() {
    for (counter, reason) in [
        ("PowerToughness((power: 1, toughness: 1))", "PlusOnePlusOne"),
        (
            "PowerToughness((power: -1, toughness: -1))",
            "MinusOneMinusOne",
        ),
        (
            "PowerToughness((power: 0, toughness: 0))",
            "modifies nothing",
        ),
        ("PowerToughness((power: 2, toughness: -1))", "mixed signs"),
    ] {
        let source = fixture(&format!(
            r#"activated_abilities: [(
                ability_id: "activated_01", presentation: Fallback, costs: [Tap],
                effect: [PutCounters(counter: {counter}, count: 1, subject: Source)],
            )]"#
        ));
        let error = match CardRegistry::from_chunks_and_tokens(&[&source], &[]) {
            Ok(_) => panic!("{counter} must be rejected"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains(reason), "{counter}: {error}");
    }
}

fn admits(body: &str) -> Result<(), String> {
    let source = fixture(body);
    CardRegistry::from_chunks_and_tokens(&[&source], &[])
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
}

fn activated(effects: &str) -> String {
    format!(
        r#"activated_abilities: [(
            ability_id: "activated_01", presentation: Fallback, costs: [Tap], effect: [{effects}],
        )]"#
    )
}

#[test]
fn issue_552_prevented_damage_is_counted_only_right_after_its_shield() {
    let reader = r#"CreateDelayedTrigger(subject: Some(Source), ability: (
        ability_id: "delayed_01", presentation: Fallback, trigger: AtBeginningOfNextEndStep,
        effect: [PutCounters(counter: PowerToughness((power: 0, toughness: 1)),
            count: Count(DamagePreventedThisWay), subject: TriggerObject)],
    ))"#;
    let shield = "PreventNextDamage(amount: 3, subject: Source)";
    admits(&activated(&format!("{shield}, {reader}"))).expect("a shield, then its reader");
    for rejected in [
        reader.to_string(),
        format!("{shield}, Draw(count: 1), {reader}"),
        format!("{shield}, Draw(count: Count(DamagePreventedThisWay))"),
    ] {
        let error = admits(&activated(&rejected)).expect_err(&rejected);
        assert!(error.contains("DamagePreventedThisWay"), "{error}");
    }
    // A reader inside a mode is still a reader, and a Program has no shield to link.
    let modal = r#"CreateDelayedTrigger(ability: (
        ability_id: "delayed_01", presentation: Fallback, trigger: AtBeginningOfNextEndStep,
        effect: [], modal: Some((min_modes: 1, max_modes: 1, modes: [
            (mode_id: "draw", presentation: Fallback, effects: [Draw(count: Count(DamagePreventedThisWay))]),
            (mode_id: "gain", presentation: Fallback, effects: [GainLife(amount: 1)]),
        ])),
    ))"#;
    let error = admits(&activated(modal)).expect_err("a modal reader without a shield");
    assert!(error.contains("DamagePreventedThisWay"), "{error}");
    let program = r#"spell_program: Some((body: (steps: [
        (id: "schedule", kind: Perform(CreateDelayedTrigger(ability: (
            ability_id: "delayed_01", presentation: Fallback, trigger: AtBeginningOfNextTurnUpkeep,
            effect: [Draw(count: Count(DamagePreventedThisWay))],
        )))),
    ])))"#;
    let sorcery = fixture(program).replace("Artifact", "Sorcery");
    let error = CardRegistry::from_chunks_and_tokens(&[&sorcery], &[])
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
        .expect_err("a Program reader");
    assert!(error.contains("DamagePreventedThisWay"), "{error}");
    let upkeep = r#"triggered_abilities: [(
        ability_id: "triggered_01", presentation: Fallback,
        trigger: AtBeginningOfUpkeep(player: Controller),
        effect: [Draw(count: Count(DamagePreventedThisWay))],
    )]"#;
    let error = admits(upkeep).expect_err("an upkeep trigger has no shield");
    assert!(error.contains("DamagePreventedThisWay"), "{error}");
}

#[test]
fn issue_552_new_effects_reject_subjects_and_limits_they_cannot_honor() {
    let counter = "PowerToughness((power: 1, toughness: 0))";
    for (effect, reason) in [
        (
            "PreventNextDamage(amount: 1, subject: AttachedObject)".to_string(),
            "PreventNextDamage requires",
        ),
        (
            "PreventNextDamage(amount: 0, subject: Source)".to_string(),
            "PreventNextDamage requires",
        ),
        (
            "SubjectDealsDamageEqualToPower(subject: Source, to: EachOpponent)".to_string(),
            "SubjectDealsDamageEqualToPower requires",
        ),
        (
            format!("PutUpToCountersOnSource(counter: {counter}, count: 2, maximum_total: 0)"),
            "maximum",
        ),
        // The fixture is neither an Aura nor an Equipment.
        (
            format!(
                "Conditional(condition: Quantity(count: AttachedObjectCounterKindCount(counter: {counter}), min: Some(3)), effect: Draw(count: 1))"
            ),
            "AttachedObject requires",
        ),
    ] {
        let error = admits(&activated(&effect)).expect_err(&effect);
        assert!(error.contains(reason), "{effect}: {error}");
    }
}

#[test]
fn issue_552_attached_counter_conditions_need_a_host_and_a_resolution() {
    let count = "Quantity(count: AttachedObjectCounterKindCount(counter: PowerToughness((power: 1, toughness: 0))), min: Some(3))";
    // The fixture is neither an Aura nor an Equipment.
    let error = admits(&format!(
        r#"triggered_abilities: [(
            ability_id: "triggered_01", presentation: Fallback,
            trigger: AtBeginningOfUpkeep(player: Controller),
            intervening_if: Some({count}), effect: [Draw(count: 1)],
        )]"#
    ))
    .expect_err("an intervening-if with no host");
    assert!(error.contains("AttachedObject requires"), "{error}");
    // A continuous effect's condition has no evaluator for the count, so it would never hold.
    for (wrapper, definition) in [
        (
            String::new(),
            format!("AttachedModifier(condition: Some({count}), delta_power: 1)"),
        ),
        (
            format!("condition: Some({count}),"),
            "MayCastSelfAsThoughFlash".to_string(),
        ),
    ] {
        let aura = format!(
            r#"(id: "pt_aura_fixture", name: "PT Aura Fixture", face_id: "pt_aura_fixture",
                mana_cost: "{{R}}", types: ["Enchantment", "Aura"],
                spell_effect: [AuraAttach(target: (kind: Creature))],
                static_abilities: [(
                    ability_id: "static_01", presentation: Fallback, {wrapper}
                    definition: {definition},
                )])"#
        );
        let error = CardRegistry::from_chunks_and_tokens(&[&aura], &[])
            .map(|_| ())
            .map_err(|error| format!("{error:?}"))
            .expect_err("a continuous condition");
        assert!(error.contains("attached object's counters"), "{error}");
    }
}
