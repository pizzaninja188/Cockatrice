//! Issue #545: Ambitious Dragonborn enters with X +1/+1 counters, where X is the greatest power
//! among creatures you control and creature cards in your graveyard. X is one `Maximum(Power)`
//! over a `Union` of the battlefield and graveyard cohorts (#548), read as the replacement
//! applies (CR 614.1c), before Ambitious Dragonborn is on the battlefield (ruling 2022-06-10).

use tricerules_cards::primitives::{
    BattlefieldPermanentFilter, CardTypeFilter, Cohort, CohortAggregate, CountExpression,
    EntersWithCountersAffected, ObjectCharacteristic, ObjectFilter, RelativePlayerSet,
    StaticAbilityDef, TargetKind, ZoneCardFilter,
};
use tricerules_cards::{Amount, CounterKind, Layout};

#[test]
fn issue_545_ambitious_dragonborn_enters_with_the_greatest_power_across_both_zones() {
    let registry = tricerules_cards::registry::global();
    let definition = registry
        .get("ambitious_dragonborn")
        .expect("Ambitious Dragonborn");
    assert_eq!(definition.name, "Ambitious Dragonborn");
    assert_eq!(
        registry.id_for_name("Ambitious Dragonborn"),
        Some("ambitious_dragonborn")
    );
    assert_eq!(definition.layout, Layout::Normal);
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{G}");
    assert_eq!(face.types, ["Creature", "Dragon", "Barbarian"]);
    assert_eq!((face.power, face.toughness), (Some(0), Some(0)));
    assert!(face.triggered_abilities.is_empty());
    assert!(face.activated_abilities.is_empty());

    let [static_ability] = face.static_abilities.as_slice() else {
        panic!("Ambitious Dragonborn has one static ability");
    };
    let creatures_you_control = Cohort::Battlefield(BattlefieldPermanentFilter {
        controllers: RelativePlayerSet::Controller,
        any_of: None,
        exclude_source: false,
        matching: Box::new(ObjectFilter {
            kind: TargetKind::Creature,
            ..ObjectFilter::default()
        }),
    });
    let creature_cards_in_your_graveyard = Cohort::Graveyard {
        owners: RelativePlayerSet::Controller,
        filter: Some(ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..Default::default()
        }),
    };
    let StaticAbilityDef::EntersWithCounters {
        affected,
        counter,
        amount,
        cast_cost_condition,
    } = &static_ability.definition
    else {
        panic!("Ambitious Dragonborn's ability is an entry replacement");
    };
    assert_eq!(*affected, EntersWithCountersAffected::default(), "itself");
    assert_eq!(*counter, CounterKind::PlusOnePlusOne);
    assert_eq!(*cast_cost_condition, None);
    assert_eq!(
        *amount,
        Amount::Count(CountExpression::Cohort {
            cohort: Cohort::Union(vec![
                creatures_you_control,
                creature_cards_in_your_graveyard,
            ]),
            aggregate: CohortAggregate::Maximum(ObjectCharacteristic::Power),
        })
    );
}
