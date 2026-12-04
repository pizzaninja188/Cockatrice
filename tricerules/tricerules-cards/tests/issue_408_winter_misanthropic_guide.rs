//! Issue #408: Winter, Misanthropic Guide is registered as a complete card whose Delirium gate
//! and "seven minus" maximum read one graveyard quantity (CR 402.2, 613.11).
use tricerules_cards::primitives::{
    Cohort, CohortAggregate, CountExpression, GameCondition, MaximumHandSizeRule, PlayerRecipient,
    QuantityTerm, RelativePlayerSet, SpellEffectKind, StaticAbilityDef,
};
use tricerules_cards::{CastTriggerPlayer, Layout, ManaCost, TriggerCondition};

fn distinct_graveyard_types() -> CountExpression {
    CountExpression::Cohort {
        cohort: Cohort::Graveyard {
            owners: RelativePlayerSet::Controller,
            filter: None,
        },
        aggregate: CohortAggregate::DistinctCardTypes,
    }
}

#[test]
fn issue_408_winter_is_registered_as_a_complete_card() {
    let registry = tricerules_cards::registry::global();
    let id = registry
        .id_for_name("Winter, Misanthropic Guide")
        .expect("Winter is registered");
    let card = registry.get(id).expect("Winter definition");
    assert_eq!(card.layout, Layout::Normal);
    assert_eq!(card.face_count(), 1);

    let face = card.primary_face();
    assert_eq!(face.mana_cost, ManaCost::parse("{1}{B}{R}{G}").unwrap());
    assert_eq!(face.supertypes, ["Legendary"]);
    assert_eq!(face.types, ["Creature", "Human", "Warlock"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(4)));

    let [ward, upkeep] = face.triggered_abilities.as_slice() else {
        panic!("Ward and the upkeep draw are the only triggered abilities");
    };
    assert!(matches!(
        ward.trigger,
        TriggerCondition::WheneverSelfBecomesTarget { .. }
    ));
    assert_eq!(
        upkeep.trigger,
        TriggerCondition::AtBeginningOfUpkeep {
            player: CastTriggerPlayer::Controller,
        }
    );
    assert!(matches!(
        upkeep.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::EachPlayer,
            count: tricerules_cards::primitives::Amount::Fixed(2),
        }]
    ));

    let [delirium] = face.static_abilities.as_slice() else {
        panic!("one Delirium static ability");
    };
    assert_eq!(
        delirium.condition,
        Some(GameCondition::Quantity {
            count: distinct_graveyard_types(),
            min: Some(4),
            max: None,
        })
    );
    assert_eq!(
        delirium.definition,
        StaticAbilityDef::MaximumHandSize {
            players: RelativePlayerSet::Opponents,
            maximum: MaximumHandSizeRule::Count(CountExpression::Affine {
                constant: 7,
                terms: vec![QuantityTerm {
                    coefficient: -1,
                    quantity: distinct_graveyard_types(),
                }],
            }),
        }
    );
}
