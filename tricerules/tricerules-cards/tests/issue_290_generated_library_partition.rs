use std::collections::BTreeSet;

use tricerules_cards::primitives::{LibraryPartitionKind, SpellEffectKind};
use tricerules_cards::{AbilityPresentation, TriggerCondition};

const ISSUE_290_CARD_IDS: [&str; 2] = ["sage_of_days", "gurmag_nightwatch"];

#[test]
fn issue_290_registers_exactly_the_reviewed_two_card_cohort() {
    let registry = tricerules_cards::registry::global();
    for id in ISSUE_290_CARD_IDS {
        registry
            .get(id)
            .unwrap_or_else(|| panic!("missing issue #290 card {id}"));
    }

    let matching_ids = registry
        .definitions()
        .filter(|card| {
            card.faces_iter().any(|face| {
                face.triggered_abilities.iter().any(|ability| {
                    ability.trigger == TriggerCondition::WhenSelfEntersBattlefield
                        && ability.presentation == AbilityPresentation::OracleLines(vec![1])
                        && !ability.may
                        && ability.modal.is_none()
                        && ability.targeting.is_none()
                        && ability.intervening_if.is_none()
                        && matches!(
                            ability.effect.as_slice(),
                            [SpellEffectKind::LibraryPartition {
                                count: 3,
                                top_min: 0,
                                top_max: Some(1),
                                kind: LibraryPartitionKind::Look,
                            }]
                        )
                })
            })
        })
        .map(|card| card.id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        matching_ids,
        ISSUE_290_CARD_IDS.into_iter().collect::<BTreeSet<_>>(),
        "the exact look recipe must have only its reviewed Oracle-ID cohort"
    );
}
