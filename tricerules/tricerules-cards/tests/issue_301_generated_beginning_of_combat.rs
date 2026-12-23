use std::collections::BTreeSet;

use tricerules_cards::primitives::{
    CastTriggerPlayer, GraveyardDestination, GraveyardOwner, SpellEffectKind, TriggerCondition,
};

const ISSUE_301_CARD_IDS: [&str; 2] = ["ascendant_dustspeaker", "startled_relic_sloth"];

#[test]
fn issue_301_registers_exactly_the_reviewed_two_card_cohort() {
    let registry = tricerules_cards::registry::global();
    let matching_ids = registry
        .definitions()
        .filter(|card| {
            card.faces_iter().any(|face| {
                face.triggered_abilities.iter().any(|ability| {
                    ability.trigger
                        == TriggerCondition::AtBeginningOfCombat {
                            player: CastTriggerPlayer::Controller,
                        }
                        && matches!(
                            ability.effect.as_slice(),
                            [SpellEffectKind::MoveGraveyardCards {
                                filter,
                                destination: GraveyardDestination::Exile,
                                linked_exile_id: None,
                                ..
                            }] if filter.owner == GraveyardOwner::AnyPlayer
                                && filter.card.is_none()
                                && filter.excluded_objects.is_empty()
                        )
                        && matches!(
                            ability.targeting.as_ref().map(|targeting| targeting.groups.as_slice()),
                            Some([group]) if group.min == 0
                                && group.max == 1
                                && group.effect_indices == [0]
                                && group.distinct_from.is_empty()
                                && group.relation.is_none()
                                && group.cast_cost_expansion.is_none()
                                && crate::common::compiled_legacy_target_prompt(
                                    &ability.effect, ability.targeting.as_ref(), 0
                                ) == "Choose up to one target card from a graveyard"
                        )
                })
            })
        })
        .map(|card| card.id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        matching_ids,
        ISSUE_301_CARD_IDS.into_iter().collect::<BTreeSet<_>>(),
        "the exact beginning-of-combat graveyard exile recipe must have only its reviewed cohort"
    );
}
