use tricerules_cards::primitives::{BattlefieldPermanentFilter, GameCondition, RelativePlayerSet};

fn face(card_id: &str) -> &'static tricerules_cards::CardFace {
    let definition = tricerules_cards::registry::global()
        .get(card_id)
        .unwrap_or_else(|| panic!("{card_id} must be registered"));
    definition.primary_face()
}

fn battlefield_condition(card_id: &str) -> &GameCondition {
    let ability = &face(card_id).triggered_abilities[0];
    let Some(condition) = ability.intervening_if.as_ref() else {
        panic!("{card_id} must use the shared game condition")
    };
    condition
}

#[test]
fn issue_67_cards_use_one_validated_battlefield_condition_vocabulary() {
    for card_id in [
        "scholar_of_stars",
        "faerie_miscreant",
        "ornery_dilophosaur",
        "turret_ogre",
    ] {
        assert!(battlefield_condition(card_id).validate().is_ok());
    }

    assert!(matches!(
        battlefield_condition("scholar_of_stars"),
        GameCondition::Quantity { count: tricerules_cards::primitives::CountExpression::Cohort { cohort: tricerules_cards::primitives::Cohort::Battlefield(BattlefieldPermanentFilter {
                controllers: RelativePlayerSet::Controller,
                any_of: None,
                exclude_source: false,
                matching,
            }), aggregate: tricerules_cards::primitives::CohortAggregate::Count }, min: Some(1), max: None, .. } if **matching == tricerules_cards::primitives::ObjectFilter {
            kind: tricerules_cards::primitives::TargetKind::AnyPermanent,
            permanent_types: vec![tricerules_cards::primitives::PermanentTypeFilter::Artifact],
            ..Default::default()
        }
    ));
    assert!(matches!(
        battlefield_condition("faerie_miscreant"),
        GameCondition::Quantity { count: tricerules_cards::primitives::CountExpression::Cohort { cohort: tricerules_cards::primitives::Cohort::Battlefield(BattlefieldPermanentFilter {
                exclude_source: true,
                any_of: None,
                matching,
                ..
            }), aggregate: tricerules_cards::primitives::CohortAggregate::Count }, min: Some(1), max: None, .. } if **matching == tricerules_cards::primitives::ObjectFilter {
            kind: tricerules_cards::primitives::TargetKind::Creature,
            name: Some("Faerie Miscreant".into()),
            ..Default::default()
        }
    ));
    assert!(matches!(
        battlefield_condition("ornery_dilophosaur"),
        GameCondition::Quantity {
            count: tricerules_cards::primitives::CountExpression::Cohort {
                cohort: tricerules_cards::primitives::Cohort::Battlefield(
                    BattlefieldPermanentFilter {
                        exclude_source: false,
                        any_of: None,
                        ..
                    }
                ),
                aggregate: tricerules_cards::primitives::CohortAggregate::Maximum(_)
            },
            min: Some(4),
            max: None,
            ..
        }
    ));
    assert!(matches!(
        battlefield_condition("turret_ogre"),
        GameCondition::Quantity {
            count: tricerules_cards::primitives::CountExpression::Cohort {
                cohort: tricerules_cards::primitives::Cohort::Battlefield(
                    BattlefieldPermanentFilter {
                        exclude_source: true,
                        any_of: None,
                        ..
                    }
                ),
                aggregate: tricerules_cards::primitives::CohortAggregate::Maximum(_)
            },
            min: Some(4),
            max: None,
            ..
        }
    ));
}

#[test]
fn battlefield_aggregate_conditions_reject_invalid_bounds_and_names() {
    let condition = |name: Option<&str>, min, max| GameCondition::Quantity {
        count: tricerules_cards::primitives::CountExpression::Cohort {
            cohort: tricerules_cards::primitives::Cohort::Battlefield(BattlefieldPermanentFilter {
                any_of: None,
                controllers: RelativePlayerSet::Controller,
                exclude_source: false,
                matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                    kind: tricerules_cards::primitives::TargetKind::AnyPermanent,
                    name: name.map(str::to_string),
                    ..tricerules_cards::primitives::ObjectFilter::default()
                }),
            }),
            aggregate: tricerules_cards::primitives::CohortAggregate::Sum(
                tricerules_cards::primitives::ObjectCharacteristic::Power,
            ),
        },
        min,
        max,
    };
    assert!(condition(None, None, None).validate().is_err());
    assert!(condition(None, Some(2), Some(1)).validate().is_err());
    assert!(condition(Some("  "), Some(1), None).validate().is_err());
    assert!(condition(None, Some(1), None).validate().is_ok());
}
