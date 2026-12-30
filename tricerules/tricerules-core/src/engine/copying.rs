//! Owned copy values and token construction identity (CR 707 / 608.2h).
use super::*;
use tricerules_card_model::CardFaceDefinitionId;

pub(super) fn double_faced_values(definition: &CardDefinition) -> Option<Box<DoubleFacedToken>> {
    if !matches!(definition.layout, Layout::Transform | Layout::ModalDfc) {
        return None;
    }
    let face_values = |index| {
        Some(CopiableValues {
            source_card_id: definition.id.clone(),
            source_face_index: index,
            display_name: definition.face_display_name(index)?.to_string(),
            face: definition.face(index)?.clone(),
            prototyped: false,
            room_faces: None,
        })
    };
    Some(Box::new(DoubleFacedToken {
        layout: definition.layout,
        faces: [face_values(0)?, face_values(1)?],
    }))
}

/// Apply a closed copy exception to the owned active values and each intrinsic DFC face.
/// The physical source is never mutated; later copies read these modified owned values.
pub(super) fn apply_token_copy_exception(
    snapshot: &mut TokenCopySnapshot,
    applied: &AppliedCopyException,
) -> Result<(), EngineError> {
    apply_token_copy_exception_to_face(&mut snapshot.values.face, applied)?;
    if let Some(faces) = snapshot.faces.as_mut() {
        for face in &mut faces.faces {
            apply_token_copy_exception_to_face(&mut face.face, applied)?;
        }
    }
    Ok(())
}

impl AppliedCopyException {
    /// The exception as the resolving `item` applies it.
    pub(super) fn by(
        registry: &CardRegistry,
        item: &StackItem,
        exception: tricerules_card_model::TokenCopyException,
    ) -> Self {
        let granting_face = item
            .ability_program_owner()
            .and_then(|owner| match owner {
                tricerules_card_model::ProgramOwnerId::Ability(ability) => {
                    Some(CardFaceDefinitionId::new(ability.card_id, ability.face_id))
                }
                _ => None,
            })
            .or_else(|| {
                let face = registry.get(&item.card_id)?.face(item.face_index)?;
                Some(CardFaceDefinitionId::new(
                    item.card_id.clone(),
                    face.face_id.clone(),
                ))
            });
        Self {
            exception,
            granting_face,
        }
    }
}

fn apply_token_copy_exception_to_face(
    face: &mut CardFace,
    applied: &AppliedCopyException,
) -> Result<(), EngineError> {
    let exception = &applied.exception;
    if exception.power.is_some() != exception.toughness.is_some() {
        return Err(EngineError::Illegal(
            "token copy exception power and toughness must be specified together",
        ));
    }
    if exception.power.is_some_and(i32::is_negative) {
        return Err(EngineError::Illegal("negative token copy exception power"));
    }
    if exception.toughness.is_some_and(i32::is_negative) {
        return Err(EngineError::Illegal(
            "negative token copy exception toughness",
        ));
    }
    let (power, toughness) = (exception.power, exception.toughness);
    if exception.no_mana_cost {
        face.mana_cost = ManaCost::default();
    }

    face.characteristic_defining_abilities.retain(|ability| {
        let remove_color_cda = exception.colors.is_some()
            && matches!(
                &ability.definition,
                CharacteristicDefiningAbility::Devoid
                    | CharacteristicDefiningAbility::DefinesColors { .. }
            );
        let remove_pt_cda = power.is_some()
            && matches!(
                &ability.definition,
                CharacteristicDefiningAbility::CountScaledPowerToughness { .. }
            );
        !(remove_color_cda || remove_pt_cda)
    });
    if let Some(colors) = &exception.colors {
        face.color_indicator = None;
        face.colors_override = Some(colors.clone());
    }
    if let (Some(power), Some(toughness)) = (power, toughness) {
        face.power = Some(power);
        face.toughness = Some(toughness);
    }

    for card_type in exception.added_card_types.iter().copied() {
        let card_type = card_type.as_str().to_string();
        if !face.types.contains(&card_type) {
            face.types.push(card_type);
        }
    }
    if let Some(change) = &exception.creature_subtypes {
        if change.mode == tricerules_card_model::TokenCopySubtypeMode::Replace {
            face.types.retain(|subtype| !is_creature_type(subtype));
            face.characteristic_defining_abilities.retain(|ability| {
                !matches!(
                    &ability.definition,
                    CharacteristicDefiningAbility::Changeling
                )
            });
        }
        for subtype in &change.subtypes {
            if !face.types.contains(subtype) {
                face.types.push(subtype.clone());
            }
        }
    }
    for keyword in &exception.added_keywords {
        if !face.keywords.contains(keyword) {
            face.keywords.push(*keyword);
        }
    }
    for ability in &exception.added_triggered_abilities {
        let owner = applied
            .granting_face
            .as_ref()
            .ok_or(EngineError::ProgramInvariant(
                "a copy exception that adds an ability needs the face that grants it",
            ))?;
        face.added_triggered_abilities
            .push(tricerules_card_model::AddedTriggeredAbility {
                definition: AbilityDefinitionId {
                    card_id: owner.card_id.clone(),
                    face_id: owner.face_id.clone(),
                    ability_path: vec![ability.ability_id.clone()],
                },
                ability: ability.clone(),
            });
    }
    if exception.remove_legendary {
        face.supertypes.retain(|supertype| supertype != "Legendary");
    }
    if exception.add_legendary && !face.supertypes.iter().any(|value| value == "Legendary") {
        face.supertypes.push("Legendary".into());
    }
    face.derive_type_flags();
    Ok(())
}

/// Capture both faces only when the physical source actually is double-faced. Copy-layer
/// provenance alone cannot make a Clone double-faced, and face-down identity stays anonymous.
pub(super) fn token_copy_snapshot_from(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<TokenCopySnapshot> {
    let object = state.objects.get(&oid)?;
    let values = copiable_values_from(state, registry, oid)?;
    let token_id = if object.face_down {
        "anonymous_creature_token".to_string()
    } else {
        object.card_id.clone()
    };
    let intrinsic_faces = if object.face_down {
        None
    } else if object.is_token() {
        object.token_faces.clone()
    } else {
        registry.get(&object.card_id).and_then(double_faced_values)
    };
    let faces = intrinsic_faces.map(|mut faces| {
        // A copy effect on the double-faced source applies to both of its faces (707.8a).
        // The resulting token freezes those modified values as its own intrinsic faces.
        if object.copiable_values.is_some() {
            faces.faces = [values.clone(), values.clone()];
        }
        faces
    });
    let face_up_index = if faces.is_some() {
        object.face_up_index
    } else {
        0
    };
    Some(TokenCopySnapshot {
        token_id,
        values,
        faces,
        face_up_index,
    })
}

/// Resolve one battlefield incarnation's copy snapshot, applying CR 608.2h when the object later
/// leaves. A later incarnation with the same relay-facing ObjectId is never substituted.
pub(super) fn token_copy_snapshot_for_incarnation(
    state: &GameState,
    registry: &'static CardRegistry,
    object_id: ObjectId,
    zone_change_generation: u64,
) -> Option<TokenCopySnapshot> {
    let same_battlefield_incarnation = state
        .objects
        .get(&object_id)
        .is_some_and(|object| object.zone == Zone::Battlefield)
        && state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0)
            == zone_change_generation;
    if same_battlefield_incarnation {
        return token_copy_snapshot_from(state, registry, object_id);
    }
    state
        .last_known_information
        .copy_snapshot(&(object_id, zone_change_generation))
        .cloned()
}

/// Resolve the generation-bound object observed by a trigger. The wrapper keeps trigger identity
/// metadata separate from the copy snapshot lookup used by targeted resolution effects.
pub(super) fn observed_token_copy_snapshot(
    state: &GameState,
    registry: &'static CardRegistry,
    observed: crate::state::TriggerObjectRef,
) -> Option<TokenCopySnapshot> {
    token_copy_snapshot_for_incarnation(
        state,
        registry,
        observed.object_id,
        observed.zone_change_generation,
    )
}

/// CR 702.128a: "a copy of this card" for a card its own ability's cost exiled. The copy has the
/// printed values, so nothing the card did before or after the activation matters.
pub(super) fn printed_card_copy_snapshot(
    registry: &'static CardRegistry,
    card_id: &str,
) -> Option<TokenCopySnapshot> {
    let definition = registry.get(card_id)?;
    Some(TokenCopySnapshot {
        token_id: definition.id.clone(),
        values: CopiableValues {
            source_card_id: definition.id.clone(),
            source_face_index: 0,
            display_name: definition.face_display_name(0)?.to_string(),
            face: definition.face(0)?.clone(),
            prototyped: false,
            room_faces: (definition.layout == Layout::Room).then(|| definition.faces.clone()),
        },
        faces: double_faced_values(definition),
        face_up_index: 0,
    })
}

/// "[This] becomes a copy ..., except it has this ability" (CR 707.9a): the resolving activated
/// ability joins the copied values, under the identity it was printed with.
pub(super) fn retain_resolving_ability(values: &mut CopiableValues, item: &StackItem) {
    let (Some(ability), Some(definition)) = (
        item.activated_ability.as_ref(),
        item.activated_ability_occurrence
            .as_ref()
            .and_then(ActivatedAbilityOccurrence::definition),
    ) else {
        return;
    };
    let retained = &mut values.face.retained_activated_abilities;
    if !retained.iter().any(|kept| kept.definition == *definition) {
        retained.push(tricerules_card_model::RetainedActivatedAbility {
            definition: definition.clone(),
            ability: ability.clone(),
        });
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopyEffectDuration {
    Indefinite,
    UntilEndOfTurn,
}

impl GameEngine {
    /// CR 707.12: create a copy of one face of a card in `controller`'s exile. It is an object but
    /// not a card, and ceases to exist outside the stack (CR 704.5e) unless `origin` exempts it.
    pub(super) fn create_card_copy_in_exile(
        &mut self,
        controller: PlayerId,
        definition: &CardDefinition,
        face_index: usize,
        origin: crate::state::CardCopyOrigin,
    ) -> TriggerObjectRef {
        let object_id = self.state.next_object_id;
        self.state.next_object_id += 1;
        let face = definition.face(face_index).expect("the copied face exists");
        let mut copy =
            new_object_from_card(object_id, controller, &definition.id, Zone::Exile, face);
        copy.face_up_index = face_index;
        self.state.objects.insert(object_id, copy);
        self.state.zone_change_generation.insert(object_id, 0);
        self.state.card_copies.insert(object_id, origin);
        let index = self
            .state
            .player_idx(controller)
            .expect("the copy's controller is in the game");
        self.state.players[index].exile.push(object_id);
        TriggerObjectRef {
            object_id,
            zone_change_generation: 0,
            controller_at_event: controller,
        }
    }

    /// Apply a layer-1 copy effect to a permanent already on the battlefield (CR 707.2, 613.2a).
    /// Physical identity, counters, attachments and tapped status stay with the object.
    pub(super) fn install_copy_effect(
        &mut self,
        object_id: ObjectId,
        values: CopiableValues,
        duration: CopyEffectDuration,
    ) {
        let generation = self.payment_object_ref(object_id).zone_change_generation;
        let turn_instance = self.state.turn_instance;
        // The copied abilities are new ones, even when the permanent copies the same object again:
        // a once-each-turn ability can be activated again (Likeness Looter ruling). A loyalty
        // activation counts for the permanent (CR 606.3), and granted abilities are untouched.
        self.state.activation_uses_this_turn.retain(|key, _| {
            key.object_id != object_id
                || key.zone_change_generation != generation
                || !matches!(
                    key.identity,
                    ActivationUseIdentity::Ability(ActivatedAbilityOccurrence::Printed(_))
                        | ActivationUseIdentity::Resolution(ActivatedAbilityOccurrence::Printed(_))
                )
        });
        let printed_ability_uses = self.take_printed_ability_uses(object_id, generation);
        let object = self
            .state
            .objects
            .get_mut(&object_id)
            .expect("the copying permanent was checked by its caller");
        let previous_revision = object.copy_revision;
        let mut baseline = crate::state::TemporaryCopyBaseline {
            copiable_values: object.copiable_values.take(),
            active_copy_occurrence: object.active_copy_occurrence,
            printed_ability_uses,
        };
        object.copiable_values = Some(values);
        object.copy_revision = object.copy_revision.saturating_add(1);
        object.active_copy_occurrence = Some(object.copy_revision);
        let installed_copy_revision = object.copy_revision;
        if duration == CopyEffectDuration::UntilEndOfTurn {
            // A temporary copy directly on top of another one ends with it (CR 514.2), so both
            // give way to the values beneath the first. Any later permanent copy effect stays.
            if let Some(index) = self.state.active_temporary_copies.iter().position(|copy| {
                copy.object_id == object_id
                    && copy.zone_change_generation == generation
                    && copy.installed_copy_revision == previous_revision
            }) {
                baseline = self.state.active_temporary_copies.remove(index).baseline;
            }
            self.state
                .active_temporary_copies
                .push(crate::state::ActiveTemporaryCopy {
                    object_id,
                    zone_change_generation: generation,
                    expires_at_cleanup_turn_instance: turn_instance,
                    installed_copy_revision,
                    baseline,
                });
        }
        self.refresh_static_abilities(object_id);
    }

    /// Clears and returns the once-per-object uses of this permanent's printed abilities.
    pub(super) fn take_printed_ability_uses(
        &mut self,
        object_id: ObjectId,
        generation: u64,
    ) -> Vec<(ActivatedAbilityOccurrence, u32)> {
        let mut taken = Vec::new();
        self.state.activation_uses_per_object.retain(|key, uses| {
            let printed = key.object_id == object_id
                && key.zone_change_generation == generation
                && matches!(key.occurrence, ActivatedAbilityOccurrence::Printed(_));
            if printed {
                taken.push((key.occurrence.clone(), *uses));
            }
            !printed
        });
        taken
    }

    pub(super) fn source_token_copy_snapshot(&self, item: &StackItem) -> Option<TokenCopySnapshot> {
        let source = item.source_permanent_id?;
        token_copy_snapshot_for_incarnation(
            &self.state,
            self.registry,
            source,
            item.source_zone_change,
        )
    }

    pub(super) fn trigger_object_token_copy_snapshot(
        &self,
        item: &StackItem,
    ) -> Option<TokenCopySnapshot> {
        let observed = item.trigger_context.observed_object?;
        observed_token_copy_snapshot(&self.state, self.registry, observed)
    }
}

/// CR 707.2 / 708.2: what a copy of a face-down creature copies: only what the effect that turned it
/// face down lists, a 2/2 with no name and, for disguise and cloak, ward {2}.
fn face_down_values(
    registry: &'static CardRegistry,
    effect: Option<crate::state::FaceDownEffect>,
) -> CopiableValues {
    let listed = effect
        .and_then(crate::state::FaceDownEffect::listed_abilities_definition)
        .and_then(|definition_id| registry.get(definition_id));
    let face = match listed {
        Some(definition) => CardFace {
            name: String::new(),
            ..definition.primary_face().clone()
        },
        None => CardFace {
            types: vec!["Creature".into()],
            is_creature: true,
            power: Some(2),
            toughness: Some(2),
            ..Default::default()
        },
    };
    CopiableValues {
        source_card_id: listed.map_or_else(String::new, |definition| definition.id.clone()),
        source_face_index: 0,
        face,
        prototyped: false,
        room_faces: None,
        display_name: "Face-down creature".into(),
    }
}

/// The characteristics a spell on the stack has before continuous effects: the face it was cast as
/// or copies, the choice to cast it prototyped or face down (CR 708.4), and what the effects that
/// copied it changed (CR 707.9).
pub(super) fn stack_spell_face(
    registry: &'static CardRegistry,
    item: &StackItem,
) -> Option<Cow<'static, CardFace>> {
    let printed = if item.cast_method == crate::state::SpellCastMethod::Disguise {
        super::face_down::face_down_spell_face()
    } else {
        registry.get(&item.card_id)?.face(item.face_index)?
    };
    let mut face = if item.prototyped {
        Cow::Owned(printed.prototyped_face()?)
    } else {
        Cow::Borrowed(printed)
    };
    for applied in &item.copy_exceptions {
        apply_token_copy_exception_to_face(face.to_mut(), applied).ok()?;
    }
    Some(face)
}

/// The values of a permanent spell copy and the token it becomes, with every change the effects
/// that copied it made. CR 707.10g: a copy of a double-faced spell has both faces.
pub(super) fn permanent_spell_copy_snapshot(
    registry: &'static CardRegistry,
    item: &StackItem,
) -> Result<Option<TokenCopySnapshot>, EngineError> {
    let Some(definition) = registry.get(&item.card_id) else {
        return Ok(None);
    };
    let Some(mut values) = cast_face_values(registry, item) else {
        return Ok(None);
    };
    if item.cast_method == crate::state::SpellCastMethod::Disguise {
        // CR 707.2 / 708.2: the copied values are the face-down ones, which include no name.
        values.face.name.clear();
        values.display_name = "Face-down creature".into();
    }
    let mut snapshot = TokenCopySnapshot {
        token_id: item.card_id.clone(),
        values,
        faces: double_faced_values(definition),
        face_up_index: item.face_index,
    };
    for applied in &item.copy_exceptions {
        apply_token_copy_exception(&mut snapshot, applied)?;
    }
    Ok(Some(snapshot))
}

/// The card values of the face a spell was cast as, with the choice to cast it prototyped.
fn cast_face_values(registry: &'static CardRegistry, item: &StackItem) -> Option<CopiableValues> {
    let definition = registry.get(&item.card_id)?;
    let face = definition.face(item.face_index)?;
    Some(CopiableValues {
        source_card_id: item.card_id.clone(),
        source_face_index: item.face_index,
        face: if item.prototyped {
            face.prototyped_face().unwrap_or_else(|| face.clone())
        } else {
            face.clone()
        },
        prototyped: item.prototyped,
        room_faces: (definition.layout == Layout::Room).then(|| definition.faces.clone()),
        display_name: face.name.clone(),
    })
}

/// What a permanent that becomes a copy of this spell copies (CR 707.2): the printed values of the
/// face it was cast as and the choices made while casting it, or only the public face-down values.
pub(super) fn spell_copy_snapshot(
    registry: &'static CardRegistry,
    item: &StackItem,
) -> Option<TokenCopySnapshot> {
    let values = if item.cast_method == crate::state::SpellCastMethod::Disguise {
        face_down_values(registry, Some(crate::state::FaceDownEffect::Disguise))
    } else {
        cast_face_values(registry, item)?
    };
    Some(TokenCopySnapshot {
        token_id: values.source_card_id.clone(),
        values,
        faces: None,
        face_up_index: 0,
    })
}

pub(super) fn copiable_values_from(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<CopiableValues> {
    let object = state.objects.get(&oid)?;
    // CR 707.2: layer 1b values are public and copied even when the underlying card is not.
    if object.face_down && object.zone == Zone::Battlefield {
        return Some(face_down_values(registry, object.face_down_effect));
    }
    if let Some(values) = object
        .copiable_values
        .as_ref()
        .or(object.token_origin.as_ref())
    {
        return Some(values.clone());
    }
    let definition = registry.get(&object.card_id)?;
    let mut face = definition.face(object.face_up_index)?.clone();
    if object.prototyped && matches!(object.zone, Zone::Stack | Zone::Battlefield) {
        face = face.prototyped_face()?;
    }
    if definition.layout == Layout::Flip && object.face_up_index > 0 {
        // Flipping replaces only the alternative characteristics; mana cost is retained.
        face.mana_cost = definition.primary_face().mana_cost.clone();
        face.colors_override = Some(definition.primary_face().colors());
    }
    Some(CopiableValues {
        source_card_id: object.card_id.clone(),
        source_face_index: object.face_up_index,
        face,
        prototyped: object.prototyped,
        room_faces: (definition.layout == Layout::Room).then(|| definition.faces.clone()),
        display_name: definition
            .face_display_name(object.face_up_index)?
            .to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{CopiableValues, TokenCopySnapshot, TriggerObjectRef};

    fn snapshot(card_id: &str) -> TokenCopySnapshot {
        let definition = tricerules_cards::registry::global()
            .get(card_id)
            .expect("copy snapshot fixture is registered");
        TokenCopySnapshot {
            token_id: card_id.into(),
            values: CopiableValues {
                prototyped: false,
                source_card_id: card_id.into(),
                source_face_index: 0,
                face: definition.primary_face().clone(),
                room_faces: None,
                display_name: definition.name.clone(),
            },
            faces: None,
            face_up_index: 0,
        }
    }

    /// CR 702.128a / 712.8: "it has no mana cost" holds for both faces of a transforming token.
    #[test]
    fn issue_366_no_mana_cost_applies_to_every_printed_face() {
        let registry = tricerules_cards::registry::global();
        let definition = registry
            .definitions()
            .find(|card| {
                card.layout == Layout::Transform
                    && card.primary_face().is_creature
                    && card.primary_face().mana_cost != ManaCost::default()
            })
            .expect("a transforming creature card");
        let ability = tricerules_card_model::primitives::ActivatedAbilityDef::embalm(
            definition.primary_face().mana_cost.clone(),
        );
        let [SpellEffectKind::CreateTokenCopies {
            copy_exception: Some(exception),
            ..
        }] = ability.effect.as_slice()
        else {
            panic!("embalm creates a token copy");
        };
        let mut copy = printed_card_copy_snapshot(registry, &definition.id).expect("printed copy");
        assert_eq!(
            copy.values.face.mana_cost,
            definition.primary_face().mana_cost
        );
        apply_token_copy_exception(
            &mut copy,
            &AppliedCopyException {
                exception: exception.clone(),
                granting_face: None,
            },
        )
        .expect("embalm exceptions");
        assert_eq!(copy.values.face.mana_cost, ManaCost::default());
        let faces = copy.faces.expect("both faces");
        assert_eq!(faces.faces[0].face.mana_cost, ManaCost::default());
        assert_eq!(faces.faces[1].face.mana_cost, ManaCost::default());
    }

    #[test]
    fn observed_copy_lookup_never_substitutes_a_later_object_generation() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            70_701,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new game");
        let object_id = engine.state.players[0]
            .library
            .front()
            .copied()
            .expect("starting library has a card");
        engine.state.players[0]
            .library
            .retain(|candidate| *candidate != object_id);
        engine.state.players[0].battlefield.push(object_id);
        let object = engine.state.objects.get_mut(&object_id).unwrap();
        object.card_id = "mirrorworks".into();
        object.zone = Zone::Battlefield;
        engine.state.zone_change_generation.insert(object_id, 8);
        engine
            .state
            .last_known_information
            .record_copy_snapshot((object_id, 7), snapshot("sol_ring"));

        let old_incarnation = observed_token_copy_snapshot(
            &engine.state,
            engine.registry,
            TriggerObjectRef {
                object_id,
                zone_change_generation: 7,
                controller_at_event: 0,
            },
        )
        .expect("the old public-zone incarnation has LKI");
        assert_eq!(old_incarnation.token_id, "sol_ring");
        assert_eq!(old_incarnation.values.source_card_id, "sol_ring");

        let current_incarnation = observed_token_copy_snapshot(
            &engine.state,
            engine.registry,
            TriggerObjectRef {
                object_id,
                zone_change_generation: 8,
                controller_at_event: 0,
            },
        )
        .expect("the matching current battlefield incarnation uses current values");
        assert_eq!(current_incarnation.token_id, "mirrorworks");
        assert_eq!(current_incarnation.values.source_card_id, "mirrorworks");

        engine
            .state
            .last_known_information
            .forget_copy_snapshot(&(object_id, 7));
        assert!(
            observed_token_copy_snapshot(
                &engine.state,
                engine.registry,
                TriggerObjectRef {
                    object_id,
                    zone_change_generation: 7,
                    controller_at_event: 0,
                },
            )
            .is_none(),
            "missing LKI fails closed instead of using the new incarnation"
        );
    }

    #[test]
    fn malformed_copy_exception_pt_pair_fails_before_changing_snapshot() {
        let mut snapshot = snapshot("grizzly_bears");
        snapshot.values.face.color_indicator =
            Some(vec![tricerules_card_model::primitives::Color::Blue]);
        snapshot.values.face.colors_override =
            Some(vec![tricerules_card_model::primitives::Color::Blue]);
        snapshot.values.face.supertypes = vec!["Legendary".into()];
        let original_indicator = snapshot.values.face.color_indicator.clone();
        let original_colors = snapshot.values.face.colors_override.clone();
        let original_power = snapshot.values.face.power;
        let original_toughness = snapshot.values.face.toughness;
        let original_supertypes = snapshot.values.face.supertypes.clone();
        let exception = tricerules_card_model::TokenCopyException {
            colors: Some(Vec::new()),
            power: Some(1),
            toughness: None,
            remove_legendary: true,
            add_legendary: false,
            no_mana_cost: false,
            added_card_types: Vec::new(),
            creature_subtypes: None,
            added_keywords: Vec::new(),
            added_triggered_abilities: Vec::new(),
        };
        let applied = AppliedCopyException {
            exception,
            granting_face: None,
        };

        assert!(matches!(
            apply_token_copy_exception(&mut snapshot, &applied),
            Err(EngineError::Illegal(
                "token copy exception power and toughness must be specified together"
            ))
        ));
        assert_eq!(snapshot.values.face.color_indicator, original_indicator);
        assert_eq!(snapshot.values.face.colors_override, original_colors);
        assert_eq!(snapshot.values.face.power, original_power);
        assert_eq!(snapshot.values.face.toughness, original_toughness);
        assert_eq!(snapshot.values.face.supertypes, original_supertypes);
    }
}
