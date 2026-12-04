//! Issue #546: Carrion Grub gets +X/+0, where X is the greatest power among creature cards in its
//! controller's graveyard, and mills four as it enters. X is
//! `GraveyardCards(filter: creature, aggregate: Maximum(Power))`: each card's derived graveyard
//! power, a characteristic-defining ability included (CR 604.3).

use tricerules_cards::primitives::{
    CardTypeFilter, Cohort, CohortAggregate, CountExpression, ObjectCharacteristic,
    RelativePlayerSet, StaticAbilityDef, ZoneCardFilter,
};
use tricerules_cards::{Amount, CardRegistry, Layout, SpellEffectKind, TriggerCondition};

#[test]
fn issue_546_carrion_grub_scales_power_by_the_greatest_graveyard_creature_power() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("carrion_grub").expect("Carrion Grub");
    assert_eq!(definition.name, "Carrion Grub");
    assert_eq!(registry.id_for_name("Carrion Grub"), Some("carrion_grub"));
    assert_eq!(definition.layout, Layout::Normal);
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{B}");
    assert_eq!(face.types, ["Creature", "Insect"]);
    assert_eq!((face.power, face.toughness), (Some(0), Some(5)));

    let [static_ability] = face.static_abilities.as_slice() else {
        panic!("Carrion Grub has one static ability");
    };
    assert_eq!(
        static_ability.definition,
        StaticAbilityDef::CountScaledSelfPt {
            count: CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: Some(ZoneCardFilter {
                        card_type: Some(CardTypeFilter::Creature),
                        ..Default::default()
                    })
                },
                aggregate: CohortAggregate::Maximum(ObjectCharacteristic::Power)
            },
            power_per_match: 1,
            toughness_per_match: 0,
        }
    );

    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("Carrion Grub has one triggered ability");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Mill {
            count: Amount::Fixed(4),
            ..
        }]
    ));
}

#[test]
fn issue_546_a_cda_cannot_read_graveyard_power() {
    let cda = r#"(id: "gy_power_cda", name: "Gy Power Cda", face_id: "gy_power_cda",
        types: ["Creature"],
        characteristic_defining_abilities: [(ability_id: "characteristic_01", presentation: Fallback,
            definition: CountScaledPowerToughness(
                count: GraveyardCards(owners: Controller, aggregate: Maximum(characteristic: Power)),
                power_per_match: 1, toughness_per_match: 1))])"#;
    let error = CardRegistry::from_chunks_and_tokens(&[cda], &[])
        .expect_err("a graveyard power CDA could read itself in the graveyard")
        .to_string();
    assert!(error.contains("CR 604.3"), "{error}");

    let mana_value = cda.replace("characteristic: Power", "characteristic: ManaValue");
    assert!(
        CardRegistry::from_chunks_and_tokens(&[&mana_value], &[]).is_ok(),
        "a graveyard mana value CDA stays valid (Monstrous War-Leech)"
    );
}
