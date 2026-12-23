use std::collections::BTreeSet;

use tricerules_cards::primitives::{
    AbilitySourceZone, ActivationTiming, CountExpression, GameCondition, StaticAbilityDef,
};
use tricerules_cards::{AbilityPresentation, CounterKind, Keyword};

const COHORT: [&str; 2] = ["debris_field_crusher", "uthros_scanship"];

#[test]
fn issue_309_registry_contains_exactly_the_reviewed_station_cohort() {
    let registry = tricerules_cards::registry::global();
    let matching = registry
        .definitions()
        .filter(|definition| {
            definition.faces_iter().any(|face| {
                face.types == ["Artifact", "Spacecraft"]
                    && face.activated_abilities.first().is_some_and(|ability| {
                        ability.presentation == AbilityPresentation::OracleLines(vec![2])
                            && ability.source_zone == AbilitySourceZone::Battlefield
                            && ability.timing == ActivationTiming::SorcerySpeed
                    })
                    && face.static_abilities.iter().any(|ability| {
                        matches!(
                            &ability.presentation,
                            AbilityPresentation::OracleLines(lines) if lines.first() == Some(&3)
                        ) && matches!(
                            &ability.definition,
                            StaticAbilityDef::ConditionalSelfModifier {
                                condition: GameCondition::Quantity { count: CountExpression::SourceCounterCount { counter: CounterKind::Charge }, min: Some(8), max: None },
                                keywords,
                                ..
                            } if *keywords == vec![Keyword::Flying]
                        )
                    })
            })
        })
        .map(|definition| definition.id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        matching,
        COHORT.into_iter().collect::<BTreeSet<_>>(),
        "only the two reviewed Station-8 Flying cards may enter this recipe"
    );
}
