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
