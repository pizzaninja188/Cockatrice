use super::*;

/// Shared pure materialization for normal statics and CR 614.12 entrant-owned statics.
pub(in crate::engine) fn materialize_early_static_components(
    source: ObjectId,
    controller: PlayerId,
    generation: u64,
    timestamp: u64,
    definition: &AbilityDefinitionId,
    ability: &StaticAbilityDef,
) -> Vec<ContinuousEffect> {
    let mut components = Vec::new();
    let mut emit = |affected, kind, condition| {
        components.push(ContinuousEffect {
            source_id: Some(source),
            affected,
            kind,
            condition,
            duration: EffectDuration::WhileSourceOnBattlefield,
            timestamp,
            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                source_id: source,
                source_zone_change: generation,
                definition: definition.clone(),
            }),
        })
    };
    match ability {
        // `GameEngine::bind_linked_type_addition` has moved a chosen creature type into `addition`.
        StaticAbilityDef::AddTypesToPermanents {
            filter,
            addition,
            chosen_creature_type: _,
            also_spells_and_owned_cards,
        } => {
            let filter = Box::new(filter.clone());
            emit(
                if *also_spells_and_owned_cards {
                    AffectedScope::PermanentsSpellsAndOwnedCards {
                        reference_player: controller,
                        filter,
                    }
                } else {
                    AffectedScope::PermanentsMatching {
                        reference_player: controller,
                        filter,
                        exclude: Some(source),
                    }
                },
                ContinuousEffectKind::Layer4AddTypes(addition.clone()),
                None,
            )
        }
        StaticAbilityDef::SetColorsOfPermanents { filter, colors } => emit(
            AffectedScope::PermanentsMatching {
                reference_player: controller,
                filter: Box::new(filter.clone()),
                exclude: Some(source),
            },
            ContinuousEffectKind::Layer5SetColors(colors.clone()),
            None,
        ),
        StaticAbilityDef::AllCardsSpellsAndPermanentsAreColorless => emit(
            AffectedScope::CardsSpellsAndPermanents,
            ContinuousEffectKind::Layer5SetColors(Vec::new()),
            None,
        ),
        StaticAbilityDef::PermanentTransformation {
            filter,
            condition,
            add_types,
            ..
        } => emit(
            AffectedScope::PermanentsMatching {
                reference_player: controller,
                filter: Box::new(filter.clone()),
                exclude: Some(source),
            },
            ContinuousEffectKind::Layer4AddTypes(add_types.clone()),
            condition.clone(),
        ),
        StaticAbilityDef::AttachedModifier {
            set_name,
            add_types,
            remove_planeswalker,
            set_types,
            set_colors,
            condition,
            ..
        } => {
            let affected = AffectedScope::AttachedTo(source);
            if let Some(name) = set_name {
                emit(
                    affected.clone(),
                    ContinuousEffectKind::Layer3SetName(name.clone()),
                    condition.clone(),
                );
            }
            if !add_types.is_empty() {
                emit(
                    affected.clone(),
                    ContinuousEffectKind::Layer4AddTypes(add_types.clone()),
                    condition.clone(),
                );
            }
            if *remove_planeswalker {
                emit(
                    affected.clone(),
                    ContinuousEffectKind::Layer4RemovePlaneswalker,
                    condition.clone(),
                );
            }
            if let Some(types) = set_types {
                emit(
                    affected.clone(),
                    ContinuousEffectKind::Layer4SetTypeLine(types.as_ref().clone()),
                    condition.clone(),
                );
            }
            if let Some(colors) = set_colors {
                emit(
                    affected,
                    ContinuousEffectKind::Layer5SetColors(colors.clone()),
                    condition.clone(),
                );
            }
        }
        StaticAbilityDef::ConditionalSelfModifier {
            remove_creature,
            set_types,
            add_types,
            condition,
            ..
        } => {
            let affected = AffectedScope::Single(source);
            if *remove_creature {
                emit(
                    affected.clone(),
                    ContinuousEffectKind::Layer4RemoveCreature,
                    Some(condition.clone()),
                );
            }
            if let Some(types) = set_types {
                emit(
                    affected.clone(),
                    ContinuousEffectKind::Layer4SetTypeLine(types.clone()),
                    Some(condition.clone()),
                );
            }
            if !add_types.is_empty() {
                emit(
                    affected,
                    ContinuousEffectKind::Layer4AddTypes(add_types.clone()),
                    Some(condition.clone()),
                );
            }
        }
        StaticAbilityDef::DuplicantImprint {
            producer_ability_id,
            linked_exile_id,
        } => {
            let affected = AffectedScope::Single(source);
            let producer_ability_id = producer_ability_id.clone();
            let linked_exile_id = linked_exile_id.clone();
            emit(
                affected.clone(),
                ContinuousEffectKind::DuplicantImprintCreatureTypes {
                    producer_ability_id: producer_ability_id.clone(),
                    linked_exile_id: linked_exile_id.clone(),
                },
                None,
            );
            emit(
                affected,
                ContinuousEffectKind::DuplicantImprintBasePowerToughness {
                    producer_ability_id,
                    linked_exile_id,
                },
                None,
            );
        }
        _ => {}
    }
    components
}
