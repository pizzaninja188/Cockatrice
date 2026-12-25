use std::collections::BTreeSet;

use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardResultAction, CardResultFilter,
    CardResultSource, CardTypeFilter, CountExpression, EffectSubject, GameCondition,
    ObjectCharacteristic, ObjectFilter, ObjectPaymentConstraint, RelativePlayerSet,
    SpellEffectKind, StaticAbilityDef, TargetController, TargetKind, TypeLineAddition,
};
use tricerules_cards::{CounterKind, Keyword};

const COHORT: [&str; 2] = ["galvanizing_sawship", "wedgelight_rammer"];

fn station_cost() -> AbilityCost {
    AbilityCost::TapPermanents {
        constraint: ObjectPaymentConstraint::ExactCount(1),
        filter: ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            ..ObjectFilter::default()
        },
        exclude_source: true,
    }
}

fn station_effect() -> SpellEffectKind {
    SpellEffectKind::PutCounters {
        counter: CounterKind::Charge,
        count: Amount::Count(CountExpression::CardResultCharacteristicSum {
            filter: CardResultFilter {
                source: CardResultSource::Payment,
                action: CardResultAction::Tap,
                players: RelativePlayerSet::Controller,
                card_type: Some(CardTypeFilter::Creature),
                required_designations: Vec::new(),
            },
            characteristic: ObjectCharacteristic::Power,
        }),
        subject: EffectSubject::Source,
    }
}

#[test]
fn issue_310_registry_contains_exactly_the_reviewed_station_cohort() {
    let registry = tricerules_cards::registry::global();
    let matching = registry
        .definitions()
        .filter(|definition| {
            definition.faces_iter().any(|face| {
                face.types == ["Artifact", "Spacecraft"]
                    && face.activated_abilities.first().is_some_and(|ability| {
                        ability.source_zone == AbilitySourceZone::Battlefield
                            && ability.timing == ActivationTiming::SorcerySpeed
                            && ability.costs == [station_cost()]
                            && ability.effect == [station_effect()]
                    })
                    && face.static_abilities.iter().any(|ability| {
                        matches!(
                            &ability.definition,
                            StaticAbilityDef::ConditionalSelfModifier {
                                condition: GameCondition::Quantity { count: CountExpression::SourceCounterCount { counter: CounterKind::Charge }, min: Some(3 | 9), max: None },
                                add_types: TypeLineAddition { card_types, .. },
                                keywords,
                                ..
                            } if card_types == &[tricerules_cards::primitives::PermanentTypeFilter::Creature]
                                && (keywords == &[Keyword::Flying, Keyword::Haste]
                                    || keywords == &[Keyword::Flying, Keyword::FirstStrike])
                        )
                    })
            })
        })
        .map(|definition| definition.id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        matching,
        COHORT.into_iter().collect::<BTreeSet<_>>(),
        "only the two reviewed Station-3/9 keyword cards may enter this recipe"
    );
}
