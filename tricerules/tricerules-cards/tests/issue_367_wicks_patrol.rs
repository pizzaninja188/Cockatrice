//! Issue #367: Wick's Patrol mills three, then a reflexive "when you do" ability gives target
//! creature an opponent controls -X/-X, where X is the greatest mana value among cards in its
//! controller's graveyard. The gate is the generic `Performed` receipt of the bound Mill result
//! (CR 603.12, 609.3); X is `GraveyardCards(aggregate: Maximum(ManaValue))` read as the reflexive
//! ability resolves (CR 608.2h).

use tricerules_cards::primitives::{
    Cohort, CohortAggregate, CountExpression, EffectSubject, InstructionKind, ObjectCharacteristic,
    PtScale, PtScaleBasis, RelativePlayerSet, ResolutionReceiptCondition, TargetController,
    TargetKind,
};
use tricerules_cards::{Amount, CardRegistry, Layout, SpellEffectKind, TriggerCondition};

#[test]
fn issue_367_wicks_patrol_mills_then_creates_a_performed_gated_scaled_shrink() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("wicks_patrol").expect("Wick's Patrol");
    assert_eq!(definition.name, "Wick's Patrol");
    assert_eq!(registry.id_for_name("Wick's Patrol"), Some("wicks_patrol"));
    assert_eq!(definition.layout, Layout::Normal);
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{4}{B}{B}");
    assert_eq!(face.types, ["Creature", "Rat", "Warlock"]);
    assert_eq!((face.power, face.toughness), (Some(5), Some(3)));

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Wick's Patrol has one triggered ability");
    };
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let program = ability.program.as_ref().expect("an authored Program");
    let [mill, reflexive] = program.body.steps.as_slice() else {
        panic!("mill three, then the reflexive trigger");
    };
    assert_eq!(mill.bind, ["milled"]);
    assert!(matches!(
        &mill.kind,
        InstructionKind::Perform(effect)
            if matches!(**effect, SpellEffectKind::Mill { count: Amount::Fixed(3), .. })
    ));
    assert_eq!(reflexive.input.as_deref(), Some("milled"));
    let InstructionKind::Perform(effect) = &reflexive.kind else {
        panic!("the reflexive step performs an effect");
    };
    let SpellEffectKind::CreateReflexiveTrigger { when, ability } = effect.as_ref() else {
        panic!("the bound mill receipt feeds a reflexive trigger");
    };
    assert_eq!(*when, Some(ResolutionReceiptCondition::Performed));
    assert!(ability.intervening_if.is_none());
    let targeting = ability
        .targeting
        .as_ref()
        .expect("targeted as it goes on the stack");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));

    let [SpellEffectKind::PumpTarget {
        power: 0,
        toughness: 0,
        subject: EffectSubject::Chosen(filter),
        scale:
            Some(PtScale {
                basis: PtScaleBasis::Amount(amount),
                power_per_unit: -1,
                toughness_per_unit: -1,
            }),
    }] = ability.effect.as_slice()
    else {
        panic!("one scaled -X/-X pump: {:?}", ability.effect);
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::Opponent);
    assert_eq!(
        *amount,
        Amount::Count(CountExpression::Cohort {
            cohort: Cohort::Graveyard {
                owners: RelativePlayerSet::Controller,
                filter: None
            },
            aggregate: CohortAggregate::Maximum(ObjectCharacteristic::ManaValue)
        })
    );
}

#[test]
fn issue_367_wicks_patrol_shape_rejects_an_unbound_receipt_and_admits_a_power_maximum() {
    let base = include_str!("../data/wicks_patrol.ron");
    let unbound = base.replace(r#"input: Some("milled"), "#, "");
    assert_ne!(unbound, base);
    assert!(
        CardRegistry::from_chunks_and_tokens(&[&unbound], &[]).is_err(),
        "Performed needs the explicitly bound mill receipt"
    );

    // #546: graveyard power is a derived characteristic now, so a power maximum is admitted.
    let power = base.replace("characteristic: ManaValue", "characteristic: Power");
    assert_ne!(power, base);
    assert!(
        CardRegistry::from_chunks_and_tokens(&[&power], &[]).is_ok(),
        "a graveyard power maximum reads CDA-derived graveyard power (CR 604.3)"
    );
}
