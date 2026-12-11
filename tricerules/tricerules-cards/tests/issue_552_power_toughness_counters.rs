//! Issue #552: `CounterKind::PowerToughness`, the CR 122.1a +X/+Y and -X/-Y counters other than
//! +1/+1 and -1/-1, and its first complete cards: Lightning Serpent, Wall of Resistance and
//! Living Armor.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, CastTriggerPlayer, ConditionObjectRef, CountExpression, EffectSubject, GameCondition,
    ObjectCharacteristic, SpellEffectKind, StaticAbilityDef, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, CardRegistry, CounterKind, Keyword, PowerToughnessCounter,
};

fn pt(power: i8, toughness: i8) -> CounterKind {
    CounterKind::PowerToughness(PowerToughnessCounter::new(power, toughness).expect("valid"))
}

#[test]
fn issue_552_lightning_serpent_maps_x_plus_one_plus_zero_counters_and_end_step_sacrifice() {
    let face = FaceExpectation {
        id: "lightning_serpent",
        name: "Lightning Serpent",
        face_id: "lightning_serpent",
        mana_cost: "{X}{R}",
        types: &["Creature", "Elemental", "Serpent"],
        keywords: &[Keyword::Trample, Keyword::Haste],
        power_toughness: Some((2, 1)),
    }
    .check();
    let [entry] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &entry.definition,
        StaticAbilityDef::EntersWithCounters { counter, amount: Amount::X, .. }
            if *counter == pt(1, 0)
    ));
    let [sacrifice] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(
        sacrifice.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        sacrifice.trigger,
        TriggerCondition::AtBeginningOfEndStep {
            player: CastTriggerPlayer::AnyPlayer
        }
    );
    assert!(sacrifice.intervening_if.is_none());
    assert!(matches!(
        sacrifice.effect.as_slice(),
        [SpellEffectKind::Sacrifice {
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert!(face.activated_abilities.is_empty());
}

#[test]
fn issue_552_wall_of_resistance_maps_its_damage_conditioned_plus_zero_plus_one_counter() {
    let face = FaceExpectation {
        id: "wall_of_resistance",
        name: "Wall of Resistance",
        face_id: "wall_of_resistance",
        mana_cost: "{1}{W}",
        types: &["Creature", "Wall"],
        keywords: &[Keyword::Defender, Keyword::Flying],
        power_toughness: Some((0, 3)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        trigger.trigger,
        TriggerCondition::AtBeginningOfEndStep {
            player: CastTriggerPlayer::AnyPlayer
        }
    );
    assert_eq!(
        trigger.intervening_if,
        Some(GameCondition::ObjectWasDealtDamageThisTurn {
            object: ConditionObjectRef::Source
        })
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }] if *counter == pt(0, 1)
    ));
    assert!(face.static_abilities.is_empty());
    assert!(face.activated_abilities.is_empty());
}

#[test]
fn issue_552_living_armor_maps_target_mana_value_plus_zero_plus_one_counters() {
    let face = FaceExpectation {
        id: "living_armor",
        name: "Living Armor",
        face_id: "living_armor",
        mana_cost: "{4}",
        types: &["Artifact"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.costs,
        vec![AbilityCost::Tap, AbilityCost::SacrificeSelf]
    );
    let [SpellEffectKind::PutCounters {
        counter,
        count: Amount::Count(count),
        subject: EffectSubject::Chosen(target),
    }] = ability.effect.as_slice()
    else {
        panic!("one targeted PutCounters");
    };
    assert_eq!(*counter, pt(0, 1));
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(
        *count,
        CountExpression::ObjectCharacteristic {
            object: ConditionObjectRef::ChosenTarget {
                group_index: 0,
                target_index: 0
            },
            characteristic: ObjectCharacteristic::ManaValue,
        }
    );
    let targeting = ability.targeting.as_ref().expect("one target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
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

#[test]
fn issue_552_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("lightning_serpent", "Lightning Serpent"),
        ("wall_of_resistance", "Wall of Resistance"),
        ("living_armor", "Living Armor"),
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
