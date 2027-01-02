use crate::card_def::{CardDefinition, CardFace, Layout, RawCardDefinition};
use crate::presentation_visit::{visit_face_presentations, PresentationSubject};
use crate::primitives::{
    program_effect_target_roles, AbilityCost, ActivatedCostModifier, AdditionalCost, Amount,
    CardResultAction, CardResultSource, CastCostGroupDef, CastCostOptionDef, CastCostOptionRef,
    CastCostReceiptCondition, CharacteristicLayer, CompiledProgram, CopiedObject,
    DamagePreventionDirection, DamagePreventionSubject, EffectContext, EnteringTriggerCause,
    FaceChangeAction, GameCondition, LifeGainModification, LinkedChoiceQuality,
    MaximumHandSizeRule, ObjectContributionKind, ObjectFilter, PermanentEventFilter,
    ProgramCastPaymentProfile, ProgramRequiredInput, ProhibitedPermanentScope, RelativePlayerSet,
    SpellCostModifier, SpellEffectKind, SpellKeyword, StaticAbilityDef, TargetController,
    TargetKind, TargetSchema, TargetingDef, TokenCopySource, TriggerCondition, UnpaidTargets,
    ZoneCardFilter,
};
use crate::token_def::TokenDefinition;
use crate::{normalize_name, AbilityDefinitionId, ManaSymbol, ProgramOwnerId};
use crate::{OracleFragmentPart, PresentationFaceMetadata};
use once_cell::sync::Lazy;
use ron::extensions::Extensions;
use ron::Options;
use std::collections::{HashMap, HashSet};
use thiserror::Error;

/// `(card_id, face_id, one-based line, selector)` of one generated fragment offset.
pub type PresentationFragmentKey = (String, String, u16, OracleFragmentPart);

/// `Option` fields need `IMPLICIT_SOME` so bare values (e.g. `2` for `Option<u32>`) deserialize.
pub(crate) static RON_OPTS: Lazy<Options> =
    Lazy::new(|| Options::default().with_default_extension(Extensions::IMPLICIT_SOME));

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("ron parse: {0}")]
    Ron(#[from] ron::error::SpannedError),
    #[error("invalid card data for '{id}': {reason}")]
    InvalidCard { id: String, reason: String },
}

#[derive(Debug, Default)]
pub struct CardRegistry {
    by_id: HashMap<String, CardDefinition>,
    /// Trimmed, lowercased Oracle name -> card id (see [`Self::id_for_name`]).
    by_name: HashMap<String, String>,
    /// Token namespace: token id -> the [`CardDefinition`] synthesized from its
    /// [`TokenDefinition`] (CR 111). Kept apart from `by_id` so tokens are never deck cards
    /// or counted as implemented Oracle cards, but [`Self::get`] falls back here so the engine's
    /// characteristic queries work uniformly for token objects.
    tokens: HashMap<String, CardDefinition>,
    presentation_faces: HashMap<(String, String), PresentationFaceMetadata>,
    /// Refresh-resolved Unicode-scalar offsets of `OracleFragment` selectors, keyed by
    /// `(card_id, face_id, line, part)`. Offsets only; no Oracle prose.
    presentation_fragments: HashMap<PresentationFragmentKey, (u32, u32)>,
    /// Immutable, startup-validated execution forms kept apart from Oracle face data.
    compiled_programs: HashMap<ProgramOwnerId, CompiledProgram>,
}

fn face_can_reference_attached_object(face: &CardFace) -> bool {
    if face.types.iter().any(|card_type| card_type == "Equipment") {
        return true;
    }
    face.is_aura
        && face.spell_effect.iter().any(|effect| {
            matches!(
                effect,
                SpellEffectKind::AuraAttach { target } if !target.is_player()
            )
        })
}

fn face_activated_abilities(
    face: &CardFace,
) -> impl Iterator<Item = &crate::ActivatedAbilityDef> + '_ {
    face.activated_abilities.iter().chain(
        face.class_level_bars
            .iter()
            .flat_map(|bar| &bar.activated_abilities),
    )
}

fn face_triggered_abilities(
    face: &CardFace,
) -> impl Iterator<Item = &crate::TriggeredAbilityDef> + '_ {
    face.triggered_abilities.iter().chain(
        face.class_level_bars
            .iter()
            .flat_map(|bar| &bar.triggered_abilities),
    )
}

fn face_static_abilities(
    face: &CardFace,
) -> impl Iterator<Item = &crate::IdentifiedStaticAbility> + '_ {
    face.static_abilities.iter().chain(
        face.class_level_bars
            .iter()
            .flat_map(|bar| &bar.static_abilities),
    )
}

fn validate_spell_program_cast_snapshot_references(
    program: &crate::primitives::CardProgram,
    cast_condition_count: usize,
) -> Result<(), String> {
    fn visit_block(
        block: &crate::primitives::AuthoredBlock,
        cast_condition_count: usize,
    ) -> Result<(), String> {
        for instruction in &block.steps {
            match &instruction.kind {
                crate::primitives::InstructionKind::If {
                    condition, yes, no, ..
                } => {
                    if matches!(condition.as_ref(), GameCondition::CastSnapshot { .. }) {
                        condition.validate_cast_snapshot_reference(cast_condition_count)?;
                    }
                    visit_block(yes, cast_condition_count)?;
                    visit_block(no, cast_condition_count)?;
                }
                crate::primitives::InstructionKind::Choose {
                    branches,
                    otherwise,
                    ..
                } => {
                    for branch in branches {
                        visit_block(&branch.body, cast_condition_count)?;
                    }
                    visit_block(otherwise, cast_condition_count)?;
                }
                crate::primitives::InstructionKind::IfResult { yes, no, .. } => {
                    visit_block(yes, cast_condition_count)?;
                    visit_block(no, cast_condition_count)?;
                }
                crate::primitives::InstructionKind::DrawCountChoice { .. }
                | crate::primitives::InstructionKind::Endure { .. } => {}
                crate::primitives::InstructionKind::ImportCastPayment
                | crate::primitives::InstructionKind::Perform(_) => {}
            }
        }
        Ok(())
    }

    visit_block(&program.body, cast_condition_count)
}

/// Validate invariants that can only be checked on the immutable compiled form. Both authored
/// programs and legacy-lowered owners pass through this walk so target binding and token
/// references cannot be skipped by choosing a different authoring path.
fn visit_compiled_program_effects(
    block: &crate::primitives::CompiledBlock,
    visit: &mut impl FnMut(
        &crate::primitives::CompiledInstruction,
        &SpellEffectKind,
    ) -> Result<(), String>,
) -> Result<(), String> {
    for instruction in &block.steps {
        match &instruction.kind {
            crate::primitives::CompiledInstructionKind::Perform(effect) => {
                visit(instruction, effect)?;
            }
            crate::primitives::CompiledInstructionKind::If { yes, no, .. } => {
                visit_compiled_program_effects(yes, visit)?;
                visit_compiled_program_effects(no, visit)?;
            }
            crate::primitives::CompiledInstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    visit_compiled_program_effects(&branch.body, visit)?;
                }
                visit_compiled_program_effects(otherwise, visit)?;
            }
            crate::primitives::CompiledInstructionKind::ImportCastPayment => {}
        }
    }
    Ok(())
}

/// Every token an effect creates exists, and a creation-defined size names a creature token.
/// The Endure Spirit's printed 0/0 is never meaningful, so it is created only with a size.
fn validate_created_tokens(
    effect: &SpellEffectKind,
    tokens: &HashMap<String, CardDefinition>,
) -> Result<(), String> {
    for token in effect.referenced_token_ids() {
        if !tokens.contains_key(token) {
            return Err(format!("CreateTokens references unknown token '{token}'"));
        }
    }
    if let SpellEffectKind::CreateAttachedTokens { token, .. } = effect {
        if !tokens
            .get(token)
            .is_some_and(|definition| definition.primary_face().is_aura)
        {
            return Err(format!(
                "CreateAttachedTokens requires an Aura token, not '{token}'"
            ));
        }
    }
    if let SpellEffectKind::CreateTokens {
        token,
        power_toughness,
        ..
    } = effect
    {
        if power_toughness.is_some()
            && !tokens
                .get(token)
                .is_some_and(|definition| definition.primary_face().is_creature)
        {
            return Err(format!(
                "CreateTokens power_toughness requires a creature token, not '{token}'"
            ));
        }
        if power_toughness.is_none() && token == crate::primitives::ENDURE_SPIRIT_TOKEN_ID {
            return Err(format!(
                "CreateTokens of '{token}' requires power_toughness: the creating effect sets its size"
            ));
        }
    }
    Ok(())
}

fn validate_compiled_program_admission(
    program: &CompiledProgram,
    tokens: &HashMap<String, CardDefinition>,
) -> Result<(), String> {
    let mut consumed_bindings = vec![false; program.target_bindings.len()];
    visit_compiled_program_effects(&program.body, &mut |instruction, effect| {
        validate_created_tokens(effect, tokens)?;
        let roles = program_effect_target_roles(effect);
        for role_index in 0..roles.len() {
            let binding_index = program
                .target_bindings
                .iter()
                .enumerate()
                .find_map(|(index, binding)| {
                    (!consumed_bindings[index]
                        && binding.instruction_address == instruction.instruction_address
                        && usize::try_from(binding.role_index).ok() == Some(role_index))
                        .then_some(index)
                })
                .ok_or_else(|| {
                    format!(
                        "targeted resolution operation {effect:?} role {role_index} has no matching compiled target binding"
                    )
                })?;
            consumed_bindings[binding_index] = true;
        }
        Ok(())
    })?;
    if consumed_bindings.iter().any(|consumed| !consumed) {
        return Err("compiled program contains an unused owner-local target binding".into());
    }
    Ok(())
}

struct ProgramOwnerInputs<'a> {
    targeting: Option<&'a TargetingDef>,
    cast_cost_groups: &'a [CastCostGroupDef],
    captured_trigger_object_ref: bool,
    captured_delayed_affected_player: bool,
}

fn compile_authored_program_owner(
    registry: &mut CardRegistry,
    card_id: &str,
    owner: ProgramOwnerId,
    program: &crate::CardProgram,
    inputs: ProgramOwnerInputs<'_>,
    source_path: &str,
    trigger: Option<&TriggerCondition>,
) -> Result<(), RegistryError> {
    if trigger.is_some()
        || matches!(
            owner,
            ProgramOwnerId::Face(_) | ProgramOwnerId::FaceMode { .. }
        )
    {
        TargetingDef::validate_nonactivated_program(inputs.targeting).map_err(|reason| {
            RegistryError::InvalidCard {
                id: card_id.to_owned(),
                reason: format!("resolution program owner {owner:?} at {source_path}: {reason}"),
            }
        })?;
    }
    let compiled = CompiledProgram::compile_with_targeting_and_cast_cost_groups(
        owner.clone(),
        owner.effect_context(),
        program,
        inputs.targeting,
        inputs.cast_cost_groups,
    )
    .map_err(|reason| RegistryError::InvalidCard {
        id: card_id.to_owned(),
        reason: format!("resolution program owner {owner:?} at {source_path}: {reason}"),
    })?;
    TargetSchema::compile_program(&compiled, inputs.targeting).map_err(|reason| {
        RegistryError::InvalidCard {
            id: card_id.to_owned(),
            reason: format!(
                "resolution program target schema {owner:?} at {source_path}: {reason}"
            ),
        }
    })?;
    validate_compiled_program_admission(&compiled, &registry.tokens).map_err(|reason| {
        RegistryError::InvalidCard {
            id: card_id.to_owned(),
            reason: format!("resolution program owner {owner:?} at {source_path}: {reason}"),
        }
    })?;
    for required in &compiled.required_inputs {
        let supplied = match required {
            ProgramRequiredInput::TriggerAffectedPlayer => {
                inputs.captured_delayed_affected_player
                    || trigger.is_some_and(TriggerCondition::supplies_affected_player)
            }
            ProgramRequiredInput::TriggerObservedObject => {
                trigger.is_some_and(TriggerCondition::observes_permanent_entry)
            }
            ProgramRequiredInput::CapturedTriggerObjectRef => inputs.captured_trigger_object_ref,
            ProgramRequiredInput::TriggerLinkedExileObject => {
                inputs.captured_trigger_object_ref
                    || trigger.is_some_and(TriggerCondition::supplies_trigger_object)
            }
            ProgramRequiredInput::TriggerTargetingStackObject => {
                trigger.is_some_and(TriggerCondition::supplies_targeting_stack_object)
            }
            ProgramRequiredInput::TriggerBattlefieldObject
            | ProgramRequiredInput::TriggerPermanentObject => trigger.is_some_and(|trigger| {
                trigger.observes_permanent_entry() || trigger.supplies_battlefield_event_object()
            }),
            ProgramRequiredInput::TriggerObjectGroup => {
                trigger.is_some_and(TriggerCondition::supplies_trigger_object_group)
            }
            ProgramRequiredInput::TriggerActivatedStackObject => {
                matches!(
                    trigger,
                    Some(TriggerCondition::WheneverControllerActivatesNonManaAbility)
                )
            }
        };
        if !supplied {
            return Err(RegistryError::InvalidCard {
                id: card_id.to_owned(),
                reason: format!(
                    "resolution program owner {owner:?} at {source_path} requires {required:?}, but its trigger does not supply that input"
                ),
            });
        }
    }
    if registry
        .compiled_programs
        .insert(owner.clone(), compiled.clone())
        .is_some()
    {
        return Err(RegistryError::InvalidCard {
            id: card_id.to_owned(),
            reason: format!("multiple programs resolve to exact owner {owner:?}"),
        });
    }
    compile_authored_program_children(
        registry,
        card_id,
        &owner,
        &compiled,
        inputs.cast_cost_groups,
        source_path,
    )
}

fn compile_authored_program_children(
    registry: &mut CardRegistry,
    card_id: &str,
    parent_owner: &ProgramOwnerId,
    parent: &CompiledProgram,
    cast_cost_groups: &[CastCostGroupDef],
    source_path: &str,
) -> Result<(), RegistryError> {
    let mut children = Vec::new();
    visit_compiled_program_effects(&parent.body, &mut |instruction, effect| {
        let SpellEffectKind::CreateDelayedTrigger {
            subject,
            affected_player,
            ability,
        } = effect
        else {
            return Ok(());
        };
        if ability.program.is_none() {
            return Ok(());
        }
        let captures_object =
            subject == &Some(crate::primitives::EffectSubject::PreviousEffectObject)
                && affected_player.is_none();
        let captures_targeted_player = subject.is_none()
            && affected_player
                == &Some(crate::primitives::PlayerRecipient::ProgramInputPlayer);
        // An end of combat child reads its source and captures nothing.
        if subject.is_none()
            && affected_player.is_none()
            && ability.trigger == TriggerCondition::AtEndOfCombat
        {
            children.push((instruction.id.clone(), ability.clone(), false, false));
            return Ok(());
        }
        if !captures_object && !captures_targeted_player {
            return Err(format!(
                "nested delayed Program child at {source_path}.program.instruction={} has no supported typed object or player capture",
                instruction.id
            ));
        }
        let Some(input) = instruction.input else {
            return Err(format!(
                "nested delayed Program child at {source_path}.program.instruction={} has no typed producer input",
                instruction.id
            ));
        };
        let captured_input = parent.slot(input).is_some_and(|slot| {
            if captures_object {
                matches!(
                    &slot.result_type,
                    crate::primitives::ResultType::ExiledObject { cardinality }
                        if cardinality.min == 0 && cardinality.max == Some(1)
                )
            } else {
                matches!(
                    &slot.result_type,
                    crate::primitives::ResultType::TargetedSpellController
                )
            }
        });
        if !captured_input {
            return Err(format!(
                "nested delayed Program child at {source_path}.program.instruction={} requires its exact typed object or TargetedSpellController producer",
                instruction.id
            ));
        }
        children.push((
            instruction.id.clone(),
            ability.clone(),
            captures_object,
            captures_targeted_player,
        ));
        Ok(())
    })
    .map_err(|reason| RegistryError::InvalidCard {
        id: card_id.to_owned(),
        reason: format!("resolution program owner {parent_owner:?} at {source_path}: {reason}"),
    })?;

    for (instruction_id, ability, captures_object, captures_targeted_player) in children {
        let program = ability
            .program
            .as_ref()
            .expect("only delayed abilities with programs were collected");
        let owner = child_ability_owner(parent_owner, &ability.ability_id).map_err(|reason| {
            RegistryError::InvalidCard {
                id: card_id.to_owned(),
                reason: format!(
                    "resolution program owner {parent_owner:?} at {source_path}.program.instruction={instruction_id}: {reason}"
                ),
            }
        })?;
        compile_authored_program_owner(
            registry,
            card_id,
            owner,
            program,
            ProgramOwnerInputs {
                targeting: ability.targeting.as_ref(),
                cast_cost_groups,
                captured_trigger_object_ref: captures_object,
                captured_delayed_affected_player: captures_targeted_player,
            },
            &format!("{source_path}.program.instruction={instruction_id}.ability"),
            Some(&ability.trigger),
        )?;
    }
    Ok(())
}

fn child_ability_owner(
    parent: &ProgramOwnerId,
    child_id: &crate::AbilityId,
) -> Result<ProgramOwnerId, String> {
    let definition = match parent {
        ProgramOwnerId::Face(face) => AbilityDefinitionId {
            card_id: face.card_id.clone(),
            face_id: face.face_id.clone(),
            ability_path: vec![child_id.clone()],
        },
        ProgramOwnerId::Ability(definition) => {
            let mut child_path = definition.ability_path.clone();
            child_path.push(child_id.clone());
            AbilityDefinitionId {
                card_id: definition.card_id.clone(),
                face_id: definition.face_id.clone(),
                ability_path: child_path,
            }
        }
        ProgramOwnerId::FaceMode { .. } | ProgramOwnerId::AbilityMode { .. } => {
            return Err(
                "nested delayed Program children under mode-owned Programs are unsupported".into(),
            );
        }
    };
    Ok(ProgramOwnerId::ability(definition))
}

fn compile_authored_face_programs(
    registry: &mut CardRegistry,
    card: &CardDefinition,
    face: &CardFace,
) -> Result<(), RegistryError> {
    if let Some(modal) = &face.modal_spell {
        if modal.modes.iter().any(|mode| mode.program.is_some()) {
            if modal.modes.iter().any(|mode| mode.program.is_none()) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "a modal spell with authored programs requires a program for every sibling mode"
                        .into(),
                });
            }
            for mode in &modal.modes {
                let owner = ProgramOwnerId::face_mode(
                    card.id.clone(),
                    face.face_id.clone(),
                    mode.mode_id.clone(),
                );
                compile_authored_program_owner(
                    registry,
                    &card.id,
                    owner,
                    mode.program
                        .as_ref()
                        .expect("all modal siblings were checked"),
                    ProgramOwnerInputs {
                        targeting: mode.targeting.as_ref(),
                        cast_cost_groups: &face.cast_cost_groups,
                        captured_trigger_object_ref: false,
                        captured_delayed_affected_player: false,
                    },
                    &format!("modal_spell.mode_id={}", mode.mode_id),
                    None,
                )?;
            }
        }
    }

    for ability in face_activated_abilities(face) {
        let path = vec![ability.ability_id.clone()];
        if ability.program.is_some() {
            compile_authored_ability_program(
                registry,
                card,
                face,
                &path,
                ability,
                &format!("activated ability path {path:?}"),
            )?;
        }
    }
    for ability in face_triggered_abilities(face) {
        let path = vec![ability.ability_id.clone()];
        compile_authored_triggered_program(
            registry,
            card,
            face,
            &path,
            ability,
            &format!("triggered ability path {path:?}"),
        )?;
    }
    for bar in &face.class_level_bars {
        let path = vec![bar.level_ability.ability_id.clone()];
        if bar.level_ability.program.is_some() {
            compile_authored_ability_program(
                registry,
                card,
                face,
                &path,
                &bar.level_ability,
                &format!("class level {} ability path {path:?}", bar.level),
            )?;
        }
    }

    for parent in face_static_abilities(face) {
        let parent_id = parent.ability_id.clone();
        let (activated, triggered) = parent.definition.granted_abilities();
        for ability in activated {
            let path = vec![parent_id.clone(), ability.ability_id.clone()];
            if ability.program.is_some() {
                compile_authored_ability_program(
                    registry,
                    card,
                    face,
                    &path,
                    ability,
                    &format!("static grant ability path {path:?}"),
                )?;
            }
        }
        for ability in triggered {
            let path = vec![parent_id.clone(), ability.ability_id.clone()];
            compile_authored_triggered_program(
                registry,
                card,
                face,
                &path,
                ability,
                &format!("static grant ability path {path:?}"),
            )?;
        }
    }
    Ok(())
}

fn compile_authored_ability_program(
    registry: &mut CardRegistry,
    card: &CardDefinition,
    face: &CardFace,
    ability_path: &[crate::AbilityId],
    ability: &crate::ActivatedAbilityDef,
    source_path: &str,
) -> Result<(), RegistryError> {
    let owner = ProgramOwnerId::ability(AbilityDefinitionId {
        card_id: card.id.clone(),
        face_id: face.face_id.clone(),
        ability_path: ability_path.to_vec(),
    });
    compile_authored_program_owner(
        registry,
        &card.id,
        owner.clone(),
        ability
            .program
            .as_ref()
            .expect("authored ability program owner"),
        ProgramOwnerInputs {
            targeting: ability.targeting.as_ref(),
            cast_cost_groups: &face.cast_cost_groups,
            captured_trigger_object_ref: false,
            captured_delayed_affected_player: false,
        },
        source_path,
        None,
    )?;
    let compiled = registry
        .compiled_program_for_owner(&owner)
        .expect("authored ability program was just inserted");
    TargetingDef::validate_activation_program(
        ability.targeting.as_ref(),
        compiled,
        ability.source_zone,
        &ability.costs,
    )
    .map_err(|reason| RegistryError::InvalidCard {
        id: card.id.clone(),
        reason: format!("activated ability program target schema at {source_path}: {reason}"),
    })
}

fn compile_authored_triggered_program(
    registry: &mut CardRegistry,
    card: &CardDefinition,
    face: &CardFace,
    ability_path: &[crate::AbilityId],
    ability: &crate::TriggeredAbilityDef,
    source_path: &str,
) -> Result<(), RegistryError> {
    if let Some(modal) = &ability.modal {
        if modal.modes.iter().any(|mode| mode.program.is_some()) {
            if modal.modes.iter().any(|mode| mode.program.is_none()) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: format!(
                        "triggered modal ability at {source_path} with authored programs requires a program for every sibling mode"
                    ),
                });
            }
            let definition = AbilityDefinitionId {
                card_id: card.id.clone(),
                face_id: face.face_id.clone(),
                ability_path: ability_path.to_vec(),
            };
            for mode in &modal.modes {
                let owner = ProgramOwnerId::ability_mode(definition.clone(), mode.mode_id.clone());
                compile_authored_program_owner(
                    registry,
                    &card.id,
                    owner,
                    mode.program
                        .as_ref()
                        .expect("all modal siblings were checked"),
                    ProgramOwnerInputs {
                        targeting: mode.targeting.as_ref(),
                        cast_cost_groups: &face.cast_cost_groups,
                        captured_trigger_object_ref: false,
                        captured_delayed_affected_player: false,
                    },
                    &format!("{source_path}.modal.mode_id={}", mode.mode_id),
                    Some(&ability.trigger),
                )?;
            }
        }
    } else if let Some(program) = &ability.program {
        let owner = ProgramOwnerId::ability(AbilityDefinitionId {
            card_id: card.id.clone(),
            face_id: face.face_id.clone(),
            ability_path: ability_path.to_vec(),
        });
        compile_authored_program_owner(
            registry,
            &card.id,
            owner,
            program,
            ProgramOwnerInputs {
                targeting: ability.targeting.as_ref(),
                cast_cost_groups: &face.cast_cost_groups,
                captured_trigger_object_ref: false,
                captured_delayed_affected_player: false,
            },
            source_path,
            Some(&ability.trigger),
        )?;
    }
    Ok(())
}

// This traversal belongs to the new scoped grant boundary. Existing grant families retain
// their validation contracts; recipient-dependent metadata cannot be checked on the grantor.
fn visit_scoped_grant_effect(
    effect: &SpellEffectKind,
    visit: &mut impl FnMut(&SpellEffectKind) -> Result<(), String>,
) -> Result<(), String> {
    visit(effect)?;
    match effect {
        SpellEffectKind::Conditional { effect, .. }
        | SpellEffectKind::ConditionalCastCost { effect, .. } => {
            visit_scoped_grant_effect(effect, visit)?
        }
        SpellEffectKind::MayBehold { if_beheld, .. } => {
            for nested in if_beheld {
                visit_scoped_grant_effect(nested, visit)?;
            }
        }
        SpellEffectKind::ApplyPermanentModifier {
            modifier: crate::primitives::ResolvingPermanentModifier::GrantActivatedAbility(ability),
            ..
        } => {
            for nested in &ability.effect {
                visit_scoped_grant_effect(nested, visit)?;
            }
        }
        SpellEffectKind::CreateReflexiveTrigger { ability, .. } => {
            for nested in &ability.effect {
                visit_scoped_grant_effect(nested, visit)?;
            }
        }
        SpellEffectKind::GrantTriggeredAbility { ability, .. }
        | SpellEffectKind::CreateTriggeredEmblem { ability, .. }
        | SpellEffectKind::CreateDelayedTrigger { ability, .. } => {
            for nested in ability.effect.iter().chain(
                ability
                    .modal
                    .iter()
                    .flat_map(|modal| &modal.modes)
                    .flat_map(|mode| &mode.effects),
            ) {
                visit_scoped_grant_effect(nested, visit)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_scoped_granted_activation_metadata(
    ability: &crate::ActivatedAbilityDef,
) -> Result<(), String> {
    if ability.source_zone != crate::AbilitySourceZone::Battlefield {
        return Err("scoped granted activation requires a battlefield source".into());
    }
    if ability.intrinsic_land_mana {
        return Err("intrinsic land mana cannot be an independently granted ability".into());
    }
    ability.validate_shape()?;
    validate_effect_list_metadata(&ability.effect)?;
    if ability.cost_modifiers.iter().any(|modifier| {
        matches!(
            modifier,
            ActivatedCostModifier::ConditionalSourceManaCostReduction { .. }
        )
    }) {
        return Err(
            "scoped grants do not support recipient-dependent source mana cost reduction".into(),
        );
    }
    validate_scoped_grant_targeting(ability.targeting.as_ref())?;
    let allowed = ability_cost_result_actions(&ability.costs);
    validate_scoped_grant_payment_effects(&ability.effect, &allowed)?;
    Ok(())
}

/// CR 702.29c: "When you cycle this card" needs a cycling ability on the same face to trigger it.
fn validate_cycled_triggers(face: &CardFace) -> Result<(), String> {
    let cycles = face
        .activated_abilities
        .iter()
        .any(|ability| ability.is_cycling());
    let triggers = face
        .triggered_abilities
        .iter()
        .any(|ability| ability.trigger == TriggerCondition::WhenSelfCycled);
    if triggers && !cycles {
        return Err("a when-you-cycle-this trigger needs a cycling ability on its face".into());
    }
    Ok(())
}

/// `TargetGroupDef::count_from_x` reads the X its spell announces. That and an X total-mana-value
/// limit may also read the X announced while turning their own source face up. A reflexive ability's
/// targeting is checked by the program that pays X.
fn validate_x_target_groups(face: &CardFace) -> Result<(), String> {
    let uses_x = |targeting: Option<&TargetingDef>| {
        targeting.is_some_and(|targeting| {
            targeting
                .groups
                .iter()
                .any(crate::primitives::TargetGroupDef::reads_x)
        })
    };
    let turned_face_up_with_x = face.disguise_cost.as_ref().is_some_and(|cost| cost.has_x());
    let announces_x = face.mana_cost.has_x()
        || face
            .cast_cost_groups
            .iter()
            .filter(|group| group.min > 0)
            .flat_map(|group| &group.options)
            .any(CastCostOptionDef::announces_x);
    let spell_misplaced = |targeting: Option<&TargetingDef>| {
        uses_x(targeting)
            && !(announces_x
                && targeting.is_some_and(|targeting| {
                    targeting.groups.iter().all(|group| {
                        group.total_mana_value_at_most
                            != Some(crate::primitives::TotalManaValueLimit::X)
                            && (group.count_from_x.is_none()
                                || (group.min == 0 && group.cast_cost_expansion.is_none()))
                    })
                }))
    };
    let misplaced = spell_misplaced(face.targeting.as_ref())
        || face
            .modal_spell
            .iter()
            .flat_map(|modal| &modal.modes)
            .any(|mode| uses_x(mode.targeting.as_ref()))
        || face
            .activated_abilities
            .iter()
            .any(|ability| uses_x(ability.targeting.as_ref()))
        || face.triggered_abilities.iter().any(|ability| {
            uses_x(ability.targeting.as_ref())
                && !(turned_face_up_with_x
                    && ability.trigger == TriggerCondition::WhenSelfTurnedFaceUp
                    && ability.targeting.as_ref().is_some_and(|targeting| {
                        targeting.groups.iter().all(|group| {
                            !group.reads_x()
                                || (group.min == 0 && group.cast_cost_expansion.is_none())
                        })
                    }))
        });
    if misplaced {
        return Err(
            "an \"X targets\" group needs min 0 on a spell that always announces X or a turned-face-up trigger whose disguise cost has {X}"
                .into(),
        );
    }
    Ok(())
}

fn validate_scoped_grant_targeting(targeting: Option<&TargetingDef>) -> Result<(), String> {
    if targeting
        .iter()
        .flat_map(|targeting| &targeting.groups)
        .any(|group| group.cast_cost_expansion.is_some())
    {
        return Err("scoped grants cannot reference cast-cost target expansion".into());
    }
    Ok(())
}

fn validate_scoped_grant_condition(condition: &GameCondition) -> Result<(), String> {
    if condition.any_node_matches(|condition| matches!(condition, GameCondition::CastOrigin { .. }))
    {
        return Err("CastOrigin is available only as a face cast condition".into());
    }
    Ok(())
}

fn validate_scoped_grant_amount(
    amount: &Amount,
    allowed: &[CardResultAction],
) -> Result<(), String> {
    if amount.card_result_filter().is_some_and(|filter| {
        filter.source == CardResultSource::Payment && !allowed.contains(&filter.action)
    }) {
        return Err("Payment card result requires a compatible card cost".into());
    }
    if let Some(conditional) = amount.cast_cost_amount() {
        validate_cast_cost_condition(&[], &conditional.condition)?;
    }
    match amount {
        Amount::Conditional { condition, .. } => validate_scoped_grant_condition(condition)?,
        Amount::DivideRoundedDown { amount, .. } => validate_scoped_grant_amount(amount, allowed)?,
        _ => {}
    }
    Ok(())
}

fn validate_scoped_grant_payment_effects(
    effects: &[SpellEffectKind],
    allowed: &[CardResultAction],
) -> Result<(), String> {
    for effect in effects {
        validate_effect_payment_results(allowed, effect)?;
        for amount in effect.amounts() {
            validate_scoped_grant_amount(amount, allowed)?;
        }
        match effect {
            SpellEffectKind::Conditional { effect, .. }
            | SpellEffectKind::ConditionalCastCost { effect, .. } => {
                validate_scoped_grant_payment_effects(
                    std::slice::from_ref(effect.as_ref()),
                    allowed,
                )?
            }
            SpellEffectKind::MayBehold { if_beheld, .. } => {
                validate_scoped_grant_payment_effects(if_beheld, allowed)?
            }
            SpellEffectKind::ApplyPermanentModifier {
                modifier:
                    crate::primitives::ResolvingPermanentModifier::GrantActivatedAbility(ability),
                ..
            } => {
                validate_scoped_grant_payment_effects(
                    &ability.effect,
                    &ability_cost_result_actions(&ability.costs),
                )?;
            }
            SpellEffectKind::CreateReflexiveTrigger { ability, .. } => {
                validate_scoped_grant_payment_effects(&ability.effect, &[])?
            }
            SpellEffectKind::GrantTriggeredAbility { ability, .. }
            | SpellEffectKind::CreateTriggeredEmblem { ability, .. }
            | SpellEffectKind::CreateDelayedTrigger { ability, .. } => {
                validate_scoped_grant_payment_effects(&ability.effect, &[])?;
                for mode in ability.modal.iter().flat_map(|modal| &modal.modes) {
                    validate_scoped_grant_payment_effects(&mode.effects, &[])?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn validate_scoped_granted_activation(ability: &crate::ActivatedAbilityDef) -> Result<(), String> {
    validate_scoped_granted_activation_metadata(ability)?;
    for effect in &ability.effect {
        visit_scoped_grant_effect(effect, &mut |effect| {
            validate_effect_cast_cost_conditions(&[], effect)?;
            match effect {
                SpellEffectKind::Conditional { condition, .. }
                | SpellEffectKind::WinGameIf { condition } => {
                    validate_scoped_grant_condition(condition)?
                }
                SpellEffectKind::SearchLibrary {
                    conditional_destination: Some(conditional),
                    ..
                } => validate_scoped_grant_condition(&conditional.condition)?,
                SpellEffectKind::ProduceMana {
                    conditional: Some(conditional),
                    ..
                } => validate_scoped_grant_condition(&conditional.condition)?,
                _ => {}
            }
            if matches!(
                effect,
                SpellEffectKind::ChangeSourceFace { .. }
                    | SpellEffectKind::ExileSourceThenReturnTransformed { .. }
                    | SpellEffectKind::ReturnCraftedSource
                    | SpellEffectKind::AttachSource { .. }
                    | SpellEffectKind::AuraAttach { .. }
            ) || effect.uses_attached_object_subject()
                || matches!(
                    effect,
                    SpellEffectKind::Sacrifice {
                        subject: crate::primitives::EffectSubject::AttachedObject
                    } | SpellEffectKind::RemoveAllAbilities {
                        subject: crate::primitives::EffectSubject::AttachedObject,
                        ..
                    } | SpellEffectKind::GrantProtection {
                        subject: crate::primitives::EffectSubject::AttachedObject,
                        ..
                    }
                )
            {
                return Err(
                    "scoped grants do not support recipient layout or attachment dependencies"
                        .into(),
                );
            }
            if matches!(
                effect,
                SpellEffectKind::SiegeDefeat | SpellEffectKind::CastMadness { .. }
            ) {
                return Err(
                    "scoped grants cannot use engine-synthesized defeat or madness context".into(),
                );
            }
            if let SpellEffectKind::ApplyPermanentModifier {
                modifier:
                    crate::primitives::ResolvingPermanentModifier::GrantActivatedAbility(nested),
                ..
            } = effect
            {
                validate_scoped_granted_activation_metadata(nested)?;
            }
            if let SpellEffectKind::CreateReflexiveTrigger { ability, .. } = effect {
                if let Some(condition) = &ability.intervening_if {
                    validate_scoped_grant_condition(condition)?;
                }
                validate_scoped_grant_targeting(ability.targeting.as_ref())?;
            }
            if let SpellEffectKind::GrantTriggeredAbility { ability, .. }
            | SpellEffectKind::CreateTriggeredEmblem { ability, .. }
            | SpellEffectKind::CreateDelayedTrigger { ability, .. } = effect
            {
                if let Some(condition) = &ability.intervening_if {
                    validate_scoped_grant_condition(condition)?;
                }
                validate_scoped_grant_targeting(ability.targeting.as_ref())?;
                if let Some(modal) = &ability.modal {
                    if modal.all_modes_cast_cost.is_some()
                        || modal
                            .modes
                            .iter()
                            .any(|mode| mode.linked_cast_cost.is_some())
                    {
                        return Err("scoped grants cannot reference modal cast-cost links".into());
                    }
                    for mode in &modal.modes {
                        validate_scoped_grant_targeting(mode.targeting.as_ref())?;
                    }
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn validate_scoped_grant_tokens(
    face: &CardFace,
    tokens: &HashMap<String, CardDefinition>,
) -> Result<(), String> {
    for static_ability in face_static_abilities(face) {
        let activated_abilities = match &static_ability.definition {
            StaticAbilityDef::GrantActivatedAbilityToPermanents {
                activated_abilities,
                ..
            }
            | StaticAbilityDef::PermanentTransformation {
                activated_abilities,
                ..
            } => activated_abilities,
            _ => continue,
        };
        for effect in activated_abilities
            .iter()
            .flat_map(|ability| &ability.effect)
        {
            visit_scoped_grant_effect(effect, &mut |effect| {
                validate_created_tokens(effect, tokens)?;
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn validate_saga_face(card: &CardDefinition, face: &CardFace) -> Result<(), RegistryError> {
    let is_saga = face
        .types
        .iter()
        .any(|card_type| card_type == "Enchantment")
        && face.types.iter().any(|card_type| card_type == "Saga");
    let chapter_abilities: Vec<_> = face_triggered_abilities(face)
        .filter(|ability| matches!(ability.trigger, TriggerCondition::SagaChapter { .. }))
        .collect();
    if !chapter_abilities.is_empty() && !is_saga {
        return Err(RegistryError::InvalidCard {
            id: card.id.clone(),
            reason: "Saga chapter triggers require an Enchantment Saga face".into(),
        });
    }
    if face
        .keywords
        .contains(&crate::primitives::Keyword::ReadAhead)
        && (!is_saga || chapter_abilities.is_empty())
    {
        return Err(RegistryError::InvalidCard {
            id: card.id.clone(),
            reason: "Read ahead requires an Enchantment Saga face with chapter abilities".into(),
        });
    }
    Ok(())
}

fn face_can_reference_attached_player(face: &CardFace) -> bool {
    face.is_aura
        && face.spell_effect.iter().any(
            |effect| matches!(effect, SpellEffectKind::AuraAttach { target } if target.is_player()),
        )
}

fn validate_cast_cost_condition(
    groups: &[CastCostGroupDef],
    condition: &CastCostReceiptCondition,
) -> Result<(), String> {
    validate_cast_cost_option(
        groups,
        &CastCostOptionRef {
            group_id: condition.group_id.clone(),
            option_id: condition.option_id.clone(),
        },
    )
}

fn validate_cast_cost_option(
    groups: &[CastCostGroupDef],
    condition: &CastCostOptionRef,
) -> Result<(), String> {
    let group = groups
        .iter()
        .find(|group| group.group_id == condition.group_id)
        .ok_or_else(|| "cast-cost condition references an unknown group".to_string())?;
    if !group
        .options
        .iter()
        .any(|option| option.option_id() == &condition.option_id)
    {
        return Err("cast-cost condition references an unknown option".into());
    }
    Ok(())
}

fn validate_effect_cast_cost_conditions(
    groups: &[CastCostGroupDef],
    effect: &SpellEffectKind,
) -> Result<(), String> {
    for value in effect.amounts().filter_map(Amount::cast_cost_amount) {
        validate_cast_cost_condition(groups, &value.condition)?;
    }
    match effect {
        SpellEffectKind::ConditionalCastCost { condition, effect } => {
            validate_cast_cost_condition(groups, condition)?;
            validate_effect_cast_cost_conditions(groups, effect)
        }
        SpellEffectKind::MoveGraveyardCards {
            one_to_battlefield: Some(alternative),
            ..
        } => validate_cast_cost_condition(groups, &alternative.condition),
        SpellEffectKind::CastExiledSearchCardOrPutInHand { condition, .. }
        | SpellEffectKind::ChooseHandCards {
            cast_permission:
                Some(crate::primitives::ExiledCardCastPermission {
                    cast_cost: Some(condition),
                    ..
                }),
            ..
        } => validate_cast_cost_condition(groups, condition),
        SpellEffectKind::CounterTargetSpell {
            unless_controller_pays_by_cast_cost: Some(conditional),
            ..
        } => validate_cast_cost_condition(groups, &conditional.condition),
        SpellEffectKind::SearchLibrary { slots, .. } => {
            for condition in slots
                .iter()
                .filter_map(|slot| slot.enabled_by_cast_cost.as_ref())
            {
                validate_cast_cost_condition(groups, condition)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// One amount of an enters-with-counters replacement: an entry has no resolving effect list, and
/// only the entering object's own ability can read its cast.
fn validate_entry_counter_amount(
    face: &CardFace,
    amount: &Amount,
    intrinsic: bool,
) -> Result<(), String> {
    if let Some(reference) = amount.entry_cast_cost_reference() {
        let linked = face
            .cast_cost_groups
            .iter()
            .find(|group| group.group_id == reference.group_id)
            .and_then(|group| {
                group
                    .options
                    .iter()
                    .find(|option| option.option_id() == &reference.option_id)
            });
        if linked
            .and_then(CastCostOptionDef::multikicker_unit)
            .is_none()
        {
            return Err("entry cast-payment count requires its linked Multikicker option".into());
        }
    }
    if amount.card_result_filter().is_some() {
        return Err("card result counts are valid only in a resolving effect list".into());
    }
    amount.validate_entry(intrinsic)?;
    amount.validate_source_context(false)
}

fn validate_effect_payment_results(
    allowed: &[CardResultAction],
    effect: &SpellEffectKind,
) -> Result<(), String> {
    let amount = effect.result_consuming_amount();
    if let Some(filter) = amount.and_then(Amount::card_result_filter) {
        if filter.source == CardResultSource::Payment && !allowed.contains(&filter.action) {
            return Err("Payment card result requires a compatible card cost".into());
        }
    }
    Ok(())
}

fn additional_cost_result_actions(costs: &[AdditionalCost]) -> Vec<CardResultAction> {
    costs
        .iter()
        .filter_map(|cost| match cost {
            AdditionalCost::DiscardCard | AdditionalCost::DiscardMatchingCard { .. } => {
                Some(CardResultAction::Discard)
            }
            AdditionalCost::ExileGraveyardCards { .. } | AdditionalCost::ExileHandCard { .. } => {
                Some(CardResultAction::Exile)
            }
            AdditionalCost::SacrificePermanent { .. } => Some(CardResultAction::Sacrifice),
            AdditionalCost::TapPermanents { .. } => Some(CardResultAction::Tap),
            AdditionalCost::Blight { .. } => None,
        })
        .collect()
}

fn spell_payment_result_actions(
    costs: &[AdditionalCost],
    groups: &[CastCostGroupDef],
) -> Vec<CardResultAction> {
    let mut actions = additional_cost_result_actions(costs);
    for action in groups
        .iter()
        .flat_map(|group| &group.options)
        .filter_map(|option| match option {
            CastCostOptionDef::DiscardCard { .. } => Some(CardResultAction::Discard),
            CastCostOptionDef::TapPermanents { .. } => Some(CardResultAction::Tap),
            CastCostOptionDef::SacrificePermanent { .. }
            | CastCostOptionDef::SacrificeAnyNumber { .. } => Some(CardResultAction::Sacrifice),
            CastCostOptionDef::ExileGraveyardCards { .. }
            | CastCostOptionDef::CollectEvidence { .. }
            | CastCostOptionDef::ExilePermanent { .. }
            | CastCostOptionDef::Behold { exile: true, .. } => Some(CardResultAction::Exile),
            CastCostOptionDef::Blight { .. }
            | CastCostOptionDef::ChooseObject { .. }
            | CastCostOptionDef::ReturnPermanent { .. }
            | CastCostOptionDef::Waterbend { .. }
            | CastCostOptionDef::PayXLife { .. }
            | CastCostOptionDef::BlightX { .. }
            | CastCostOptionDef::Mana { .. }
            | CastCostOptionDef::Behold { .. }
            | CastCostOptionDef::PayLife { .. }
            | CastCostOptionDef::Gift { .. } => None,
        })
    {
        if !actions.contains(&action) {
            actions.push(action);
        }
    }
    actions
}

fn ability_cost_result_actions(costs: &[AbilityCost]) -> Vec<CardResultAction> {
    costs
        .iter()
        .filter_map(|cost| match cost {
            AbilityCost::Discard | AbilityCost::DiscardCard { .. } | AbilityCost::DiscardSelf => {
                Some(CardResultAction::Discard)
            }
            AbilityCost::ExileSelf
            | AbilityCost::CraftMaterials(_)
            | AbilityCost::CollectEvidence { .. }
            | AbilityCost::ExileGraveyardCards { .. } => Some(CardResultAction::Exile),
            AbilityCost::SacrificeSelf | AbilityCost::SacrificePermanent { .. } => {
                Some(CardResultAction::Sacrifice)
            }
            AbilityCost::Tap
            | AbilityCost::Untap
            | AbilityCost::UntapPermanents { .. }
            | AbilityCost::PayLife { .. }
            | AbilityCost::PayXLife
            | AbilityCost::PayCommanderColorIdentityLife
            | AbilityCost::ReturnUnblockedAttacker
            | AbilityCost::ReturnTappedCreature
            | AbilityCost::Blight { .. }
            | AbilityCost::RemoveCounters { .. }
            | AbilityCost::RemoveCountersFromPermanents { .. }
            | AbilityCost::RemoveXStorageCountersFromSource
            | AbilityCost::TapPermanents { .. }
            | AbilityCost::Mana(_)
            | AbilityCost::Waterbend(_)
            | AbilityCost::Loyalty(_)
            | AbilityCost::LoyaltyX => {
                matches!(cost, AbilityCost::TapPermanents { .. }).then_some(CardResultAction::Tap)
            }
        })
        .collect()
}

// Shared by deck cards and fixed tokens, so token abilities cannot bypass authoring checks.
/// A maximum-hand-size rule reads only public state whenever cleanup checks it (CR 514.1), so
/// its players, condition and computed maximum cannot depend on a resolving stack item.
fn validate_maximum_hand_size(
    players: &RelativePlayerSet,
    maximum: &MaximumHandSizeRule,
) -> Result<(), String> {
    if matches!(players, RelativePlayerSet::TargetedPlayer { .. }) {
        return Err("MaximumHandSize cannot select a targeted player".into());
    }
    if let MaximumHandSizeRule::Count(count) = maximum {
        count.validate_condition_quantity()?;
    }
    Ok(())
}

/// The suppressing static is evaluated per trigger at the trigger-check boundary, with no
/// targets and no linked choice of its own, so it accepts only a fixed relative player scope.
/// No printed suppressor singles out itself ("other") or a linked chosen type, so filters that
/// read the source fail closed rather than acquiring an unreviewed meaning.
fn validate_entering_trigger_suppression(
    entering: &PermanentEventFilter,
    ability_controllers: RelativePlayerSet,
) -> Result<(), String> {
    if matches!(
        ability_controllers,
        RelativePlayerSet::TargetedPlayer { .. }
    ) {
        return Err("EnteringDoesntCauseTriggers cannot select a targeted player".into());
    }
    if entering.reads_source() {
        return Err(
            "EnteringDoesntCauseTriggers entering filter cannot read its source permanent".into(),
        );
    }
    entering.validate_entering()
}

fn validate_static_abilities(card: &CardDefinition, face: &CardFace) -> Result<(), RegistryError> {
    let attachment_source = face.is_aura || face.types.iter().any(|t| t == "Equipment");
    for identified in face.static_abilities.iter().chain(
        face.class_level_bars
            .iter()
            .flat_map(|bar| &bar.static_abilities),
    ) {
        identified
            .validate_metadata()
            .map_err(|reason| RegistryError::InvalidCard {
                id: card.id.clone(),
                reason,
            })?;
        let ability = &identified.definition;
        if let Some(condition) = &identified.condition {
            if !ability.accepts_ability_condition() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "a static ability wrapper condition is only for layer-free \"as long as\" statics; layer-dependent conditions stay on their variant (CR 613.8)".into(),
                });
            }
            condition
                .validate_live()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if condition.reads_attached_object_counters() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason:
                        "a static ability condition cannot count the attached object's counters"
                            .into(),
                });
            }
        }
        if let StaticAbilityDef::BeginGameOnBattlefield(entry) = ability {
            // A card in an opening hand has only its front face's characteristics (CR 712.8a),
            // and only a permanent card can be put onto the battlefield (CR 103.6a, 110.1).
            let reason = if !std::ptr::eq(face, card.primary_face()) {
                Some("BeginGameOnBattlefield must be on the card's front face".to_string())
            } else if !face.is_permanent() {
                Some("BeginGameOnBattlefield requires a permanent card".to_string())
            } else if !face
                .static_abilities
                .iter()
                .any(|direct| std::ptr::eq(direct, identified))
            {
                Some("BeginGameOnBattlefield cannot be granted by a Class level".to_string())
            } else {
                entry.validate().err()
            };
            if let Some(reason) = reason {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                });
            }
        }
        if matches!(
            ability,
            StaticAbilityDef::SourceLoyaltyAbilitiesAtInstantTiming
        ) && !face_activated_abilities(face).any(|activated| activated.is_loyalty_ability())
        {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "SourceLoyaltyAbilitiesAtInstantTiming requires an authored loyalty-cost activated ability on the same face".into(),
            });
        }
        if let StaticAbilityDef::ControllerSpellsCannotBeCountered { spell_filter } = ability {
            spell_filter
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::GrantSpellKeyword { filter, keyword } = ability {
            if matches!(keyword, SpellKeyword::Rebound | SpellKeyword::Paradigm) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "static Rebound and Paradigm spell keyword grants are not supported"
                        .into(),
                });
            }
            filter
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::GrantGraveyardKeyword { filter, cost, .. } = ability {
            filter
                .validate()
                .and_then(|()| cost.validate())
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::HasActivatedAbilitiesOfGraveyardCards { players, filter } = ability
        {
            if matches!(players, RelativePlayerSet::TargetedPlayer { .. }) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "HasActivatedAbilitiesOfGraveyardCards cannot select a targeted player"
                        .into(),
                });
            }
            filter
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if matches!(ability, StaticAbilityDef::MayCastSelfFromGraveyard)
            && (face.is_land
                || face.mana_cost.is_empty()
                || !std::ptr::eq(face, card.primary_face()))
        {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason:
                    "casting this card from a graveyard requires a nonland primary face with a mana cost"
                        .into(),
            });
        }
        if matches!(ability, StaticAbilityDef::MayCastSelfAsThoughFlash) && face.is_land {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "casting this spell as though it had flash requires a nonland face".into(),
            });
        }
        if let StaticAbilityDef::LibraryTopPermission(permission) = ability {
            permission
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::LinkedExileCastPermission(permission) = ability {
            permission
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::GraveyardPlayPermission(permission) = ability {
            permission
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::ControllerMaySpendManaAsThoughAnyTypeOnSpells { spell_filter } =
            ability
        {
            spell_filter
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::UntapControlledPermanentsDuringOtherPlayersUntapSteps {
            permanent_types,
        } = ability
        {
            let unique: std::collections::HashSet<_> = permanent_types.iter().collect();
            if unique.len() != permanent_types.len() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "group untap permanent types cannot contain duplicates".into(),
                });
            }
        }
        if let StaticAbilityDef::MultiplyManaFromTappedPermanents { multiplier } = ability {
            if *multiplier < 2 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "static replacement multiplier must be at least 2".into(),
                });
            }
        }
        if let StaticAbilityDef::AttackTax {
            generic_per_attacker,
            ..
        } = ability
        {
            if *generic_per_attacker == 0 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AttackTax requires a nonzero generic mana amount".into(),
                });
            }
        }
        if let StaticAbilityDef::AdditionalTriggeredAbilityInstances {
            source_filter,
            caused_by_entering,
            additional_count,
            ..
        } = ability
        {
            if *additional_count == 0 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AdditionalTriggeredAbilityInstances additional_count must be nonzero"
                        .into(),
                });
            }
            source_filter
                .validate()
                .and_then(|()| {
                    caused_by_entering
                        .as_ref()
                        .map_or(Ok(()), EnteringTriggerCause::validate)
                })
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::EnteringDoesntCauseTriggers {
            entering,
            ability_controllers,
        } = ability
        {
            validate_entering_trigger_suppression(entering, *ability_controllers).map_err(
                |reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                },
            )?;
        }
        if let StaticAbilityDef::ReplaceCounterPlacement(replacement) = ability {
            replacement
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::ExileInsteadOfGraveyard(replacement) = ability {
            replacement
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::ContributesToKeywordCosts(contribution) = ability {
            contribution
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::ProhibitSpellCasts(prohibition) = ability {
            prohibition
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::MaximumHandSize { players, maximum } = ability {
            validate_maximum_hand_size(players, maximum).map_err(|reason| {
                RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                }
            })?;
        }
        if let StaticAbilityDef::SelfDoesntUntapDuringUntapStepUnless { condition } = ability {
            condition
                .validate_live()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::AddTypesToPermanents {
            filter,
            addition,
            chosen_creature_type,
            also_spells_and_owned_cards,
        } = ability
        {
            let invalid = |reason: String| RegistryError::InvalidCard {
                id: card.id.clone(),
                reason,
            };
            if !(addition.is_empty() && chosen_creature_type.is_some()) {
                addition.validate().map_err(invalid)?;
            }
            // Off the battlefield a card type also decides timing, permanents and play permissions,
            // which read the printed card. (Discard triggers and linked-exile filters still read
            // printed subtypes too; no card combines either with a creature type.)
            if *also_spells_and_owned_cards
                && !(addition.card_types.is_empty()
                    && addition.land_types.is_empty()
                    && addition.artifact_types.is_empty())
            {
                return Err(invalid(
                    "also_spells_and_owned_cards adds only creature types".into(),
                ));
            }
            // Nothing else about a permanent carries over to spells and cards.
            let creatures_you_control = ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..Default::default()
            };
            if *also_spells_and_owned_cards && *filter != creatures_you_control {
                return Err(invalid(
                    "also_spells_and_owned_cards requires the filter \"creatures you control\""
                        .into(),
                ));
            }
        }
        let permanent_scope = match ability {
            StaticAbilityDef::GrantKeywordToPermanents { filter, .. }
            | StaticAbilityDef::GrantActivatedAbilityToPermanents { filter, .. } => {
                Some((filter, CharacteristicLayer::Ability))
            }
            StaticAbilityDef::AddTypesToPermanents { filter, .. } => {
                Some((filter, CharacteristicLayer::Type))
            }
            StaticAbilityDef::SetColorsOfPermanents { filter, colors } => {
                let unique: std::collections::HashSet<_> = colors.iter().collect();
                if unique.len() != colors.len() {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "SetColorsOfPermanents repeats a color".into(),
                    });
                }
                Some((filter, CharacteristicLayer::Color))
            }
            StaticAbilityDef::SetBasePowerToughnessOfPermanents { filter, .. } => {
                Some((filter, CharacteristicLayer::PowerToughness))
            }
            _ => None,
        };
        if let Some((filter, writes)) = permanent_scope {
            filter
                .validate_characteristic_constraints()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if !filter.all_terminal_filters_match(|leaf| {
                matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                    && !leaf.controller.requires_trigger_player()
                    && leaf.tapped.is_none()
                    && leaf.excluded_objects.iter().all(|excluded| {
                        *excluded == crate::primitives::TargetObjectExclusion::Source
                    })
            }) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "live static permanent effects require a creature or permanent scope without tapped, trigger-player or attached-object constraints".into(),
                });
            }
            filter
                .validate_layered_scope(writes)
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::GrantActivatedAbilityToPermanents {
            activated_abilities,
            ..
        } = ability
        {
            if activated_abilities.is_empty() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "GrantActivatedAbilityToPermanents requires at least one ability"
                        .into(),
                });
            }
            for granted in activated_abilities {
                validate_scoped_granted_activation(granted).map_err(|reason| {
                    RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    }
                })?;
            }
        }
        if let StaticAbilityDef::GrantTriggeredAbilityToPermanents {
            filter,
            condition,
            triggered_abilities,
        } = ability
        {
            filter
                .validate_characteristic_constraints()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if !filter.is_permanent_only() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "GrantTriggeredAbilityToPermanents requires a permanent-only filter"
                        .into(),
                });
            }
            filter
                .validate_layered_scope(CharacteristicLayer::Ability)
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if triggered_abilities.is_empty() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "GrantTriggeredAbilityToPermanents requires at least one ability"
                        .into(),
                });
            }
            if let Some(condition) = condition {
                condition
                    .validate_live()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                condition
                    .validate_continuous_evaluation()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            for granted in triggered_abilities {
                if granted.trigger.is_delayed_only()
                    || matches!(granted.trigger, TriggerCondition::SagaChapter { .. })
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "GrantTriggeredAbilityToPermanents requires an ordinary non-Saga trigger"
                            .into(),
                    });
                }
                granted
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if let StaticAbilityDef::PermanentTransformation {
            filter,
            condition,
            add_types,
            base_power,
            base_toughness,
            activated_abilities,
            triggered_abilities,
            ..
        } = ability
        {
            if condition.as_ref().is_some_and(|condition| {
                *condition
                    != GameCondition::ActivePlayer {
                        players: crate::primitives::RelativePlayerSet::Controller,
                    }
            }) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "PermanentTransformation currently supports only an active-controller-turn condition".into(),
                });
            }
            filter
                .validate_characteristic_constraints()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if !filter.is_permanent_only()
                || !filter.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                        && !leaf.controller.requires_trigger_player()
                        && leaf.tapped.is_none()
                        && leaf.excluded_objects.iter().all(|excluded| {
                            *excluded == crate::primitives::TargetObjectExclusion::Source
                        })
                })
            {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "PermanentTransformation requires a permanent-only filter without tapped, trigger-player or attached-object constraints".into(),
                });
            }
            // CR 613.6: the transformation fixes its recipients when its layer-4 part applies.
            filter
                .validate_layered_scope(CharacteristicLayer::Type)
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            add_types
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if base_power.is_some() != base_toughness.is_some() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason:
                        "PermanentTransformation requires both base power and toughness or neither"
                            .into(),
                });
            }
            for granted in activated_abilities {
                validate_scoped_granted_activation(granted).map_err(|reason| {
                    RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    }
                })?;
            }
            for granted in triggered_abilities {
                if granted.trigger.is_delayed_only()
                    || matches!(granted.trigger, TriggerCondition::SagaChapter { .. })
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason:
                            "PermanentTransformation requires ordinary non-Saga triggered abilities"
                                .into(),
                    });
                }
                granted
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if let StaticAbilityDef::EntersTapped {
            affected,
            condition,
            unless_cost,
        } = ability
        {
            if let Some(condition) = condition {
                condition
                    .validate_live()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            if let Some(cost) = unless_cost {
                if affected != &crate::primitives::EntersTappedAffected::Self_ {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "entry costs require an intrinsic EntersTapped ability".into(),
                    });
                }
                match cost {
                    crate::primitives::EntryCost::PayLife { amount }
                        if *amount == 0 || *amount > i32::MAX as u32 =>
                    {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "entry life payment requires a positive i32 amount".into(),
                        });
                    }
                    crate::primitives::EntryCost::RevealFromHand { filter } => {
                        filter
                            .validate()
                            .map_err(|reason| RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            })?;
                    }
                    _ => {}
                }
            }
        }
        if let StaticAbilityDef::EntersWithChosenBasicLandType { untapped_cost } = ability {
            let crate::primitives::EntryCost::PayLife { amount } = untapped_cost else {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "chosen basic land type entry requires life payment".into(),
                });
            };
            if *amount == 0 || *amount > i32::MAX as u32 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "entry life payment requires a positive i32 amount".into(),
                });
            }
            if !face.types.iter().any(|value| value == "Land") {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "EntersWithChosenBasicLandType requires a Land".into(),
                });
            }
        }
        if let StaticAbilityDef::TargetingCostIncrease {
            protected, amount, ..
        } = ability
        {
            if *amount == 0 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "TargetingCostIncrease amount must be nonzero".into(),
                });
            }
            if let crate::primitives::TargetingCostProtected::Creatures(filter) = protected {
                filter
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if let StaticAbilityDef::AnthemPt {
            filter, condition, ..
        }
        | StaticAbilityDef::AnthemKeyword {
            filter, condition, ..
        } = ability
        {
            filter
                .validate_linked()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if let Some(condition) = condition {
                condition
                    .validate_live()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                condition
                    .validate_layered_effect_reads(ability.condition_gated_layers())
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if let StaticAbilityDef::AnthemPt {
            delta_power,
            delta_toughness,
            count,
            ..
        } = ability
        {
            if let Some(count) = count {
                count
                    .validate_anthem_count()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            if *delta_power == 0 && *delta_toughness == 0 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AnthemPt must modify power or toughness".into(),
                });
            }
        }
        let creature_scope = match ability {
            StaticAbilityDef::AnthemPt { filter, .. } => {
                Some((filter, CharacteristicLayer::PowerToughness))
            }
            StaticAbilityDef::AnthemKeyword { filter, .. } => {
                Some((filter, CharacteristicLayer::Ability))
            }
            _ => None,
        };
        if let Some((filter, writes)) = creature_scope {
            filter
                .validate_layered_scope(writes)
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::CreatureScopeCombatRestriction { filter, .. } = ability {
            if filter.reads_power_or_toughness() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "continuous creature scopes cannot depend on power or toughness until CR 613.8 layer-7 dependency ordering is implemented".into(),
                });
            }
        }
        if matches!(
            ability,
            StaticAbilityDef::SpecialActionGenericReduction { amount: 0, .. }
        ) {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "a special action cost reduction must be positive".into(),
            });
        }
        if let StaticAbilityDef::ActivatedAbilityGenericReduction { filter, amount } = ability {
            if *amount == 0 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "an activated ability cost reduction must be positive".into(),
                });
            }
            filter
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::ControllerFirstEquipAlternativeCost { cost } = ability {
            if cost.fixed_mana().is_none() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "an alternative equip cost requires fixed mana symbols".into(),
                });
            }
        }
        if let StaticAbilityDef::SpellGenericReduction {
            amount,
            spell_filter,
            cast_from,
            ..
        } = ability
        {
            if (1..cast_from.len()).any(|index| cast_from[..index].contains(&cast_from[index])) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "SpellGenericReduction repeats a cast_from zone".into(),
                });
            }
            amount
                .validate_cost(true)
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if let Some(filter) = spell_filter {
                if filter.is_unrestricted() {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "SpellGenericReduction spell_filter must constrain the spell"
                            .into(),
                    });
                }
                filter
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if let StaticAbilityDef::SpellManaReduction {
            mana, spell_filter, ..
        } = ability
        {
            let invalid = |reason: String| RegistryError::InvalidCard {
                id: card.id.clone(),
                reason,
            };
            if !mana.fixed_mana().is_some_and(|mana| mana.has_typed()) {
                return Err(invalid(
                    "SpellManaReduction requires fixed mana with a typed symbol; use SpellGenericReduction for generic mana"
                        .into(),
                ));
            }
            if let Some(filter) = spell_filter {
                if filter.is_unrestricted() {
                    return Err(invalid(
                        "SpellManaReduction spell_filter must constrain the spell".into(),
                    ));
                }
                filter.validate().map_err(invalid)?;
            }
        }
        if let StaticAbilityDef::ControllerSpellAlternativeCost { cost, spell_filter } = ability {
            let invalid = |reason: String| RegistryError::InvalidCard {
                id: card.id.clone(),
                reason,
            };
            // A cost of {0} is written out: an empty cost cannot be paid (CR 118.6).
            if cost.is_empty() || cost.has_x() {
                return Err(invalid(
                    "ControllerSpellAlternativeCost requires a printed cost without {X}".into(),
                ));
            }
            if let Some(filter) = spell_filter {
                if filter.is_unrestricted() {
                    return Err(invalid(
                        "ControllerSpellAlternativeCost spell_filter must constrain the spell"
                            .into(),
                    ));
                }
                filter.validate().map_err(invalid)?;
            }
        }
        if matches!(
            ability,
            StaticAbilityDef::ReplaceControllerLifeGain(LifeGainModification::Plus(0))
        ) {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "a life gain increase must add at least 1".into(),
            });
        }
        if matches!(
            ability,
            StaticAbilityDef::ReplaceMill {
                modification: crate::primitives::MillModification::Plus(0),
                ..
            } | StaticAbilityDef::ReplaceMill {
                players: crate::primitives::RelativePlayerSet::TargetedPlayer { .. },
                ..
            }
        ) {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "ReplaceMill must add at least 1 card and cannot select a target".into(),
            });
        }
        if let StaticAbilityDef::ConditionalSelfModifier {
            condition,
            remove_creature,
            set_types,
            add_types,
            base_power,
            base_toughness,
            delta_power,
            delta_toughness,
            keywords,
            activated_abilities,
            triggered_abilities,
            can_attack_as_though_without_defender,
        } = ability
        {
            condition
                .validate_live()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            // An attack permission alone changes no characteristic, so it gates no layer.
            condition
                .validate_layered_effect_reads(ability.condition_gated_layers())
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if *delta_power == 0
                && *delta_toughness == 0
                && set_types.is_none()
                && !remove_creature
                && add_types.is_empty()
                && base_power.is_none()
                && base_toughness.is_none()
                && keywords.is_empty()
                && activated_abilities.is_empty()
                && triggered_abilities.is_empty()
                && !can_attack_as_though_without_defender
            {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "ConditionalSelfModifier must modify at least one value".into(),
                });
            }
            if base_power.is_some() != base_toughness.is_some() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason:
                        "ConditionalSelfModifier base power and toughness must be provided together"
                            .into(),
                });
            }
            if !add_types.is_empty() {
                add_types
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            if let Some(set_types) = set_types {
                set_types
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            for ability in activated_abilities {
                ability
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                let allowed = ability_cost_result_actions(&ability.costs);
                for effect in &ability.effect {
                    validate_effect_payment_results(&allowed, effect).map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        }
                    })?;
                }
            }
            for ability in triggered_abilities {
                ability
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if let StaticAbilityDef::CountScaledSelfPt {
            count,
            power_per_match,
            toughness_per_match,
        } = ability
        {
            count
                .validate_static_count(crate::primitives::StaticReadConsumer::BattlefieldPtModifier)
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if *power_per_match == 0 && *toughness_per_match == 0 {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "CountScaledSelfPt must modify power or toughness".into(),
                });
            }
        }
        if let StaticAbilityDef::EntersAsCopy { add_types, .. } = ability {
            if !add_types.is_empty() {
                add_types
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            // CR 707.9b writes the addition into copiable values, whose face has no such flag.
            if add_types.all_creature_types {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "EntersAsCopy cannot add all creature types".into(),
                });
            }
        }
        if let StaticAbilityDef::EntersAsCopy { filter, .. }
        | StaticAbilityDef::EntersAsCopyWithHasteUntilEndOfTurn { filter } = ability
        {
            filter
                .validate_characteristic_constraints()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
            if !filter.all_terminal_filters_match(|leaf| {
                matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                    && matches!(
                        leaf.controller,
                        TargetController::Any | TargetController::You
                    )
                    && leaf.owner == crate::primitives::TargetOwner::Any
                    && leaf.excluded_objects.is_empty()
            }) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "entry copy requires an untargeted Creature or AnyPermanent filter"
                        .into(),
                });
            }
        }
        if let StaticAbilityDef::EntersWithCounters {
            affected,
            counter,
            amount,
            also,
            cast_cost_condition,
        } = ability
        {
            let invalid = |reason: String| RegistryError::InvalidCard {
                id: card.id.clone(),
                reason,
            };
            if let Some(condition) = cast_cost_condition {
                validate_cast_cost_condition(&face.cast_cost_groups, condition).map_err(invalid)?;
            }
            if let crate::primitives::EntersWithCountersAffected::Creatures(filter) = affected {
                filter.validate().map_err(invalid)?;
                if filter.reads_keywords() || filter.reads_power_or_toughness() {
                    return Err(invalid("EntersWithCounters creature scopes cannot depend on current keywords, power or toughness before layer 6 is applied".into()));
                }
            }
            let intrinsic = matches!(
                affected,
                crate::primitives::EntersWithCountersAffected::Self_
            );
            let mut kinds = Vec::new();
            for (counter, amount) in std::iter::once((counter, amount))
                .chain(also.iter().map(|more| (&more.counter, &more.amount)))
            {
                if kinds.contains(&counter) {
                    return Err(invalid(
                        "EntersWithCounters names each counter kind once".into(),
                    ));
                }
                kinds.push(counter);
                counter.validate().map_err(invalid)?;
                validate_entry_counter_amount(face, amount, intrinsic).map_err(invalid)?;
            }
        }
        if let StaticAbilityDef::TurnedFaceUpWithCounters { counter, amount } = ability {
            counter
                .validate()
                .and_then(|()| amount.validate_cost(false))
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if matches!(
            ability,
            StaticAbilityDef::ModifyDamage {
                modification: crate::primitives::DamageModification::Plus(0),
                ..
            }
        ) {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "a damage increase must add at least 1".into(),
            });
        }
        if let StaticAbilityDef::PreventDamage {
            subject,
            direction,
            dealt_by,
            damage,
            ..
        } = ability
        {
            let invalid = |reason: String| RegistryError::InvalidCard {
                id: card.id.clone(),
                reason,
            };
            subject.validate().map_err(invalid)?;
            if let Some(dealt_by) = dealt_by {
                dealt_by.validate(*damage).map_err(invalid)?;
            }
            if dealt_by.is_some() && *direction != DamagePreventionDirection::DealtTo {
                return Err(invalid(
                    "a prevention source filter narrows only damage dealt to the subject".into(),
                ));
            }
            if *subject == DamagePreventionSubject::AttachedObject && !attachment_source {
                return Err(invalid(
                    "AttachedObject prevention requires an Aura or Equipment face".into(),
                ));
            }
        }
        if let StaticAbilityDef::PreventDamage {
            additional_effect:
                Some(crate::primitives::DamagePreventionAdditionalEffect::PutCounters {
                    counter, ..
                }),
            ..
        } = ability
        {
            counter
                .validate()
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::AttachedModifier {
            condition,
            add_types,
            set_types,
            remove_planeswalker,
            set_name,
            set_colors,
            delta_power,
            delta_toughness,
            count,
            power_per_match,
            toughness_per_match,
            set_power,
            set_toughness,
            remove_all_abilities,
            remove_keywords,
            keywords,
            protections,
            triggered_abilities,
            activated_abilities,
            restriction,
            doesnt_untap_during_untap_step,
            cant_untap,
        } = ability
        {
            if !attachment_source {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AttachedModifier requires an Aura or Equipment source".into(),
                });
            }
            if *delta_power == 0
                && *delta_toughness == 0
                && count.is_none()
                && set_power.is_none()
                && set_toughness.is_none()
                && !remove_all_abilities
                && remove_keywords.is_empty()
                && add_types.is_empty()
                && set_types.is_none()
                && !remove_planeswalker
                && set_name.is_none()
                && set_colors.is_none()
                && keywords.is_empty()
                && protections.is_empty()
                && triggered_abilities.is_empty()
                && activated_abilities.is_empty()
                && restriction.is_empty()
                && !doesnt_untap_during_untap_step
                && !cant_untap
            {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AttachedModifier must modify at least one value".into(),
                });
            }
            // One modifier's removals and grants share a timestamp, so their order would be
            // undefined for a keyword that is both; losing every ability covers each keyword.
            if (*remove_all_abilities && !remove_keywords.is_empty())
                || remove_keywords.iter().enumerate().any(|(index, keyword)| {
                    keywords.contains(keyword) || remove_keywords[..index].contains(keyword)
                })
            {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AttachedModifier remove_keywords must be distinct, not also granted, \
                             and not combined with remove_all_abilities"
                        .into(),
                });
            }
            if set_power.is_some() != set_toughness.is_some() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AttachedModifier must set both power and toughness".into(),
                });
            }
            if let Some(expression) = count {
                expression
                    .validate_attached_static_count()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                if *power_per_match == 0 && *toughness_per_match == 0 {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "AttachedModifier count scaling must modify power or toughness"
                            .into(),
                    });
                }
            }
            if !add_types.is_empty() && set_types.is_some() {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AttachedModifier cannot both add and replace types".into(),
                });
            }
            if set_types.is_some() && *remove_planeswalker {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason:
                        "AttachedModifier cannot combine type replacement with planeswalker removal"
                            .into(),
                });
            }
            if !add_types.is_empty() {
                add_types
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            if let Some(replacement) = set_types {
                replacement
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            if set_name.as_ref().is_some_and(|name| name.trim().is_empty()) {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "AttachedModifier set_name cannot be empty".into(),
                });
            }
            if let Some(colors) = set_colors {
                let unique: std::collections::HashSet<_> = colors.iter().copied().collect();
                if unique.len() != colors.len() {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "AttachedModifier set_colors repeats a color".into(),
                    });
                }
            }
            if let Some(condition) = condition {
                condition
                    .validate_live()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                condition
                    .validate_layered_effect_reads(ability.condition_gated_layers())
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                if !triggered_abilities.is_empty()
                    || !activated_abilities.is_empty()
                    || !restriction.is_empty()
                    || *doesnt_untap_during_untap_step
                    || *cant_untap
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason:
                            "conditioned AttachedModifier only supports characteristic modifiers"
                                .into(),
                    });
                }
            }
            if !restriction.is_empty() {
                restriction
                    .validate()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            for granted in triggered_abilities {
                if granted.trigger.is_delayed_only() {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "AttachedModifier cannot grant a delayed trigger".into(),
                    });
                }
                granted
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
            for granted in activated_abilities {
                granted
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if matches!(
            ability,
            StaticAbilityDef::ProhibitActivatedAbilitiesOfAttachedPermanent
        ) && !face.is_aura
        {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "ProhibitActivatedAbilitiesOfAttachedPermanent requires an Aura source"
                    .into(),
            });
        }
        if let StaticAbilityDef::ProhibitPermanentChange { affected, .. } = ability {
            if matches!(affected, ProhibitedPermanentScope::AttachedPermanent) && !attachment_source
            {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason:
                        "attached permanent-change prohibition requires an Aura or Equipment source"
                            .into(),
                });
            }
            if let ProhibitedPermanentScope::Permanents(filter) = affected {
                if filter.any_terminal_filter_matches(|leaf| !leaf.excluded_objects.is_empty()) {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "permanent-change prohibition scopes do not bind object exclusions"
                            .into(),
                    });
                }
                filter
                    .validate_characteristic_constraints()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
            }
        }
        if let StaticAbilityDef::SelfCombatRestriction {
            restriction,
            condition,
        } = ability
        {
            restriction
                .validate()
                .and_then(|()| {
                    condition
                        .as_ref()
                        .map_or(Ok(()), GameCondition::validate_live)
                })
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if let StaticAbilityDef::CreatureScopeCombatRestriction {
            filter,
            restriction,
        } = ability
        {
            filter
                .validate()
                .and_then(|()| restriction.validate())
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
        }
        if matches!(ability, StaticAbilityDef::ControlsAttached) && !face.is_aura {
            return Err(RegistryError::InvalidCard {
                id: card.id.clone(),
                reason: "ControlsAttached requires an Aura source".into(),
            });
        }
    }
    Ok(())
}

fn insert_ability_id(ids: &mut HashSet<String>, id: &crate::AbilityId) -> Result<(), String> {
    id.validate()?;
    if !ids.insert(id.as_str().to_owned()) {
        return Err(format!("duplicate sibling ability id '{}'", id));
    }
    Ok(())
}

fn validate_nested_effect_metadata(effect: &SpellEffectKind) -> Result<(), String> {
    validate_nested_effect_metadata_with_delayed_child_program(effect, false)
}

fn validate_nested_effect_metadata_with_delayed_child_program(
    effect: &SpellEffectKind,
    allow_delayed_child_program: bool,
) -> Result<(), String> {
    match effect {
        SpellEffectKind::SetClassLevel { .. } => {
            Err("SetClassLevel may only be the sole effect of a Class level-up ability".into())
        }
        SpellEffectKind::Conditional { effect, .. }
        | SpellEffectKind::ConditionalCastCost { effect, .. } => {
            validate_nested_effect_metadata(effect)
        }
        SpellEffectKind::MayBehold { if_beheld, .. } => validate_effect_list_metadata(if_beheld),
        SpellEffectKind::CreateReflexiveTrigger { ability, .. } => {
            ability.validate_shape()?;
            validate_effect_list_metadata(&ability.effect)
        }
        SpellEffectKind::GrantTriggeredAbility { ability, .. } => {
            ability.reject_unowned_authored_program()?;
            ability.validate_shape()?;
            validate_triggered_ability_effect_tree(ability)
        }
        SpellEffectKind::CreateTriggeredEmblem { ability, .. } => {
            ability.reject_unowned_authored_program()?;
            ability.validate_shape()?;
            validate_triggered_ability_effect_tree(ability)
        }
        SpellEffectKind::CreateDelayedTrigger {
            subject, ability, ..
        } => {
            if allow_delayed_child_program {
                if ability.modal.is_some() {
                    return Err("delayed child programs cannot use modal owners".into());
                }
            } else {
                ability.reject_unowned_authored_program()?;
            }
            if effect.is_delayed_planeswalker_phase_out() {
                ability.validate_delayed_phase_out_child()?;
            } else if matches!(
                subject,
                Some(crate::primitives::EffectSubject::PreviousEffectObjects)
            ) {
                ability.validate_token_copy_cohort_shape()?;
            } else {
                ability.validate_shape()?;
            }
            validate_triggered_ability_effect_tree(ability)
        }
        SpellEffectKind::CreateRepeatingDelayedTrigger { ability, .. }
        | SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { ability, .. } => {
            ability.ability_id.validate()?;
            ability.validate_shape()?;
            validate_triggered_ability_effect_tree(ability)
        }
        SpellEffectKind::ApplyPermanentModifier {
            modifier: crate::primitives::ResolvingPermanentModifier::GrantActivatedAbility(ability),
            ..
        } => {
            ability.reject_unowned_authored_program()?;
            ability.validate_shape()?;
            validate_effect_list_metadata(&ability.effect)
        }
        _ => Ok(()),
    }
}

fn validate_triggered_ability_effect_tree(
    ability: &crate::TriggeredAbilityDef,
) -> Result<(), String> {
    validate_effect_list_metadata(&ability.effect)?;
    if let Some(modal) = &ability.modal {
        for mode in &modal.modes {
            validate_effect_list_metadata(&mode.effects)?;
        }
    }
    Ok(())
}

/// Authored programs inside a delayed ability have an immutable owner only when the delayed
/// observer is created immediately after the exact one-object Exile(Chosen) result it captures.
/// The target group belongs to the parent ability and must prove the captured object count is at
/// most one. Other resolving-created abilities continue to reject authored programs.
fn validate_triggered_effect_list_metadata(
    effects: &[SpellEffectKind],
    targeting: Option<&TargetingDef>,
) -> Result<(), String> {
    for (index, effect) in effects.iter().enumerate() {
        let is_program_delayed_child = matches!(
            effect,
            SpellEffectKind::CreateDelayedTrigger { ability, .. }
                if ability.program.is_some()
        );
        if is_program_delayed_child {
            let supported_source = index > 0
                && matches!(
                    &effects[index - 1],
                    SpellEffectKind::Exile {
                        subject: crate::primitives::EffectSubject::Chosen(_),
                        ..
                    }
                )
                && matches!(
                    effect,
                    SpellEffectKind::CreateDelayedTrigger {
                        subject: Some(crate::primitives::EffectSubject::PreviousEffectObject),
                        ability,
                        ..
                    } if matches!(ability.trigger, TriggerCondition::AtBeginningOfNextEndStep)
                        && ability.modal.is_none()
                        && ability.targeting.is_none()
                        && !ability.may
                        && ability.intervening_if.is_none()
                        && ability.while_condition.is_none()
                        && !ability.triggers_only_once
                        && ability.max_triggers_per_turn.is_none()
                        && !ability.once_each_turn_action
                )
                && targeting.is_some_and(|targeting| {
                    let index = u32::try_from(index - 1).ok();
                    targeting.groups.iter().any(|group| {
                        group.max == 1
                            && index.is_some_and(|index| group.effect_indices.contains(&index))
                    })
                });
            if !supported_source {
                return Err(
                    "authored delayed child programs require an immediately preceding targeted Exile(Chosen) with an owner-local maximum-one group and PreviousEffectObject capture".into(),
                );
            }
            validate_nested_effect_metadata_with_delayed_child_program(effect, true)?;
        } else {
            validate_nested_effect_metadata(effect)?;
        }
    }
    Ok(())
}

/// Keep delayed-trigger child IDs unique within the face and prevent child Program owners from
/// colliding with runtime ability owners on that face.
fn validate_face_spell_effect_metadata(face: &CardFace) -> Result<(), String> {
    let runtime_owner_ids = face_activated_abilities(face)
        .map(|ability| ability.ability_id.as_str().to_owned())
        .chain(face_triggered_abilities(face).map(|ability| ability.ability_id.as_str().to_owned()))
        .chain(
            face.class_level_bars
                .iter()
                .map(|bar| bar.level_ability.ability_id.as_str().to_owned()),
        )
        .collect::<HashSet<_>>();
    let mut direct_delayed_ids = HashSet::new();

    for effect in &face.spell_effect {
        if let SpellEffectKind::CreateDelayedTrigger { ability, .. } = effect {
            ability.ability_id.validate()?;
            let id = ability.ability_id.as_str().to_owned();
            if !direct_delayed_ids.insert(id.clone()) {
                return Err(format!("duplicate direct delayed child ability id '{id}'"));
            }
        }
        validate_nested_effect_metadata(effect)?;
    }
    for effect in face_activated_abilities(face).flat_map(|ability| &ability.effect) {
        if let SpellEffectKind::CreateDelayedTrigger { ability, .. }
        | SpellEffectKind::CreateRepeatingDelayedTrigger { ability, .. }
        | SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { ability, .. } = effect
        {
            ability.ability_id.validate()?;
            let id = ability.ability_id.as_str().to_owned();
            if runtime_owner_ids.contains(&id) {
                return Err(format!(
                    "delayed child ability id '{id}' conflicts with a face-local runtime ability owner"
                ));
            }
            if !direct_delayed_ids.insert(id.clone()) {
                return Err(format!("duplicate direct delayed child ability id '{id}'"));
            }
        }
    }
    if let Some(program) = &face.spell_program {
        let mut program_delayed_ids = HashSet::new();
        visit_authored_program_effects(&program.body, &mut |effect| {
            let SpellEffectKind::CreateDelayedTrigger { ability, .. } = effect else {
                return Ok(());
            };
            ability.ability_id.validate()?;
            let id = ability.ability_id.as_str().to_owned();
            if !program_delayed_ids.insert(id.clone()) {
                return Err(format!(
                    "duplicate spell_program delayed child ability id '{id}'"
                ));
            }
            if ability.program.is_some() && runtime_owner_ids.contains(&id) {
                return Err(format!(
                    "delayed child Program owner '{id}' conflicts with a face-local runtime ability owner"
                ));
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn validate_effect_list_metadata(effects: &[SpellEffectKind]) -> Result<(), String> {
    for effect in effects {
        validate_nested_effect_metadata(effect)?;
    }
    Ok(())
}

fn reject_repeating_combat_observer_effects(effects: &[SpellEffectKind]) -> Result<(), String> {
    if effects
        .iter()
        .any(SpellEffectKind::contains_repeating_combat_observer_profile)
    {
        return Err(
            "repeating combat observer is supported only as a direct legacy activated effect"
                .into(),
        );
    }
    Ok(())
}

fn reject_repeating_combat_observer_program(program: &crate::CardProgram) -> Result<(), String> {
    let mut contains_profile = false;
    visit_authored_program_effects(&program.body, &mut |effect| {
        contains_profile |= effect.contains_repeating_combat_observer_profile();
        Ok(())
    })?;
    if contains_profile {
        return Err(
            "repeating combat observer is not supported through an authored Program".into(),
        );
    }
    Ok(())
}

fn reject_repeating_combat_observer_activated_ability(
    ability: &crate::ActivatedAbilityDef,
) -> Result<(), String> {
    let contains_profile = ability
        .effect
        .iter()
        .any(SpellEffectKind::contains_repeating_combat_observer_profile);
    if contains_profile && (ability.program.is_some() || ability.modal.is_some()) {
        return Err(
            "repeating combat observer requires a nonmodal activated legacy effect list".into(),
        );
    }
    for (effect_index, effect) in ability.effect.iter().enumerate() {
        if effect.contains_repeating_combat_observer_profile() {
            if !matches!(
                effect,
                SpellEffectKind::CreateRepeatingDelayedTrigger { .. }
                    | SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { .. }
            ) {
                return Err(
                    "repeating combat observer must be a direct legacy activated effect".into(),
                );
            }
            effect.validate_direct_activated_legacy_effect()?;
            if matches!(
                effect,
                SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { .. }
            ) {
                let schema = crate::primitives::TargetSchema::compile(
                    &ability.effect,
                    ability.targeting.as_ref(),
                )?;
                let groups = schema
                    .groups
                    .iter()
                    .filter(|group| {
                        group.bindings.iter().any(|binding| {
                            binding.effect_index == effect_index && binding.role_index == 0
                        })
                    })
                    .collect::<Vec<_>>();
                if groups.len() != 1 || groups[0].min != 0 || groups[0].max != 2 {
                    return Err("watched combat draw requires one up-to-two target group".into());
                }
            }
        }
    }
    if let Some(program) = &ability.program {
        reject_repeating_combat_observer_program(program)?;
    }
    if let Some(modal) = &ability.modal {
        for mode in &modal.modes {
            reject_repeating_combat_observer_effects(&mode.effects)?;
            if let Some(program) = &mode.program {
                reject_repeating_combat_observer_program(program)?;
            }
        }
    }
    Ok(())
}

fn reject_delayed_trigger_this_turn_triggered_ability(
    ability: &crate::TriggeredAbilityDef,
) -> Result<(), String> {
    reject_repeating_combat_observer_effects(&ability.effect)?;
    if let Some(program) = &ability.program {
        reject_repeating_combat_observer_program(program)?;
    }
    if let Some(modal) = &ability.modal {
        for mode in &modal.modes {
            reject_repeating_combat_observer_effects(&mode.effects)?;
            if let Some(program) = &mode.program {
                reject_repeating_combat_observer_program(program)?;
            }
        }
    }
    Ok(())
}

fn reject_delayed_trigger_this_turn_in_nested_abilities(face: &CardFace) -> Result<(), String> {
    for ability in face_static_abilities(face) {
        let (activated, triggered) = ability.definition.granted_abilities();
        for nested in activated {
            reject_repeating_combat_observer_effects(&nested.effect)?;
            if let Some(program) = &nested.program {
                reject_repeating_combat_observer_program(program)?;
            }
            if let Some(modal) = &nested.modal {
                for mode in &modal.modes {
                    reject_repeating_combat_observer_effects(&mode.effects)?;
                    if let Some(program) = &mode.program {
                        reject_repeating_combat_observer_program(program)?;
                    }
                }
            }
        }
        for nested in triggered {
            reject_delayed_trigger_this_turn_triggered_ability(nested)?;
        }
    }
    Ok(())
}

fn validate_delayed_trigger_this_turn_admission(face: &CardFace) -> Result<(), String> {
    reject_repeating_combat_observer_effects(&face.spell_effect)?;
    if let Some(program) = &face.spell_program {
        reject_repeating_combat_observer_program(program)?;
    }
    if let Some(modal) = &face.modal_spell {
        for mode in &modal.modes {
            reject_repeating_combat_observer_effects(&mode.effects)?;
            if let Some(program) = &mode.program {
                reject_repeating_combat_observer_program(program)?;
            }
        }
    }
    for ability in face_activated_abilities(face) {
        reject_repeating_combat_observer_activated_ability(ability)?;
    }
    for ability in face_triggered_abilities(face) {
        reject_delayed_trigger_this_turn_triggered_ability(ability)?;
    }
    for bar in &face.class_level_bars {
        reject_repeating_combat_observer_effects(&bar.level_ability.effect)?;
        if let Some(program) = &bar.level_ability.program {
            reject_repeating_combat_observer_program(program)?;
        }
        if let Some(modal) = &bar.level_ability.modal {
            for mode in &modal.modes {
                reject_repeating_combat_observer_effects(&mode.effects)?;
                if let Some(program) = &mode.program {
                    reject_repeating_combat_observer_program(program)?;
                }
            }
        }
    }
    reject_delayed_trigger_this_turn_in_nested_abilities(face)
}

/// The linked-exile ids one instruction itself uses: the link it exiles under, then the link it
/// reads. Nested abilities are visited by the callers.
fn linked_exile_use(
    effect: &SpellEffectKind,
) -> (Option<&crate::AbilityLinkId>, Option<&crate::AbilityLinkId>) {
    match effect {
        SpellEffectKind::MoveGraveyardCards {
            linked_exile_id, ..
        }
        | SpellEffectKind::Exile {
            linked_exile_id, ..
        }
        | SpellEffectKind::ChooseCard {
            linked_exile_id, ..
        }
        | SpellEffectKind::ExileGraveyards {
            linked_exile_id, ..
        } => (linked_exile_id.as_ref(), None),
        SpellEffectKind::ExilePermanentsOrGraveyardCards {
            linked_exile_id, ..
        }
        | SpellEffectKind::Hideaway {
            linked_exile_id, ..
        } => (Some(linked_exile_id), None),
        SpellEffectKind::ChooseLinkedExiledCard {
            linked_exile_id, ..
        }
        | SpellEffectKind::BecomeCopy {
            copied:
                CopiedObject::LinkedExiledCard {
                    linked_exile_id, ..
                },
            ..
        }
        | SpellEffectKind::PlayLinkedExiledCard {
            linked_exile_id, ..
        }
        | SpellEffectKind::CastLinkedExiledCard {
            linked_exile_id, ..
        }
        | SpellEffectKind::ReturnLinkedExiledCards {
            linked_exile_id, ..
        }
        | SpellEffectKind::ReturnOtherLinkedExiledCards {
            linked_exile_id, ..
        } => (None, Some(linked_exile_id)),
        _ => (None, None),
    }
}

fn count_linked_exile_use(effect: &SpellEffectKind, uses: &mut HashMap<String, (u32, u32)>) {
    let (produced, consumed) = linked_exile_use(effect);
    if let Some(link) = produced {
        uses.entry(link.as_str().to_owned()).or_default().0 += 1;
    }
    if let Some(link) = consumed {
        uses.entry(link.as_str().to_owned()).or_default().1 += 1;
    }
}

fn collect_linked_exile_uses(effect: &SpellEffectKind, uses: &mut HashMap<String, (u32, u32)>) {
    count_linked_exile_use(effect, uses);
    match effect {
        SpellEffectKind::Conditional { effect, .. }
        | SpellEffectKind::ConditionalCastCost { effect, .. } => {
            collect_linked_exile_uses(effect, uses)
        }
        SpellEffectKind::CreateReflexiveTrigger { ability, .. } => {
            for effect in &ability.effect {
                collect_linked_exile_uses(effect, uses);
            }
        }
        SpellEffectKind::GrantTriggeredAbility { ability, .. }
        | SpellEffectKind::CreateTriggeredEmblem { ability, .. }
        | SpellEffectKind::CreateDelayedTrigger { ability, .. } => {
            for effect in &ability.effect {
                collect_linked_exile_uses(effect, uses);
            }
        }
        SpellEffectKind::ApplyPermanentModifier {
            modifier: crate::primitives::ResolvingPermanentModifier::GrantActivatedAbility(ability),
            ..
        } => {
            for effect in &ability.effect {
                collect_linked_exile_uses(effect, uses);
            }
        }
        _ => {}
    }
}

fn face_linked_exile_abilities(
    face: &CardFace,
) -> Vec<(
    &crate::AbilityId,
    &[SpellEffectKind],
    Option<&crate::CardProgram>,
)> {
    let mut abilities = Vec::new();
    for ability in face_activated_abilities(face) {
        abilities.push((
            &ability.ability_id,
            ability.effect.as_slice(),
            ability.program.as_ref(),
        ));
    }
    for ability in face_triggered_abilities(face) {
        abilities.push((
            &ability.ability_id,
            ability.effect.as_slice(),
            ability.program.as_ref(),
        ));
    }
    for ability in face_static_abilities(face) {
        let (activated, triggered) = ability.definition.granted_abilities();
        for granted in activated {
            abilities.push((
                &granted.ability_id,
                granted.effect.as_slice(),
                granted.program.as_ref(),
            ));
        }
        for granted in triggered {
            abilities.push((
                &granted.ability_id,
                granted.effect.as_slice(),
                granted.program.as_ref(),
            ));
        }
    }
    abilities
}

fn visit_authored_program_effects(
    block: &crate::primitives::AuthoredBlock,
    visit: &mut impl FnMut(&SpellEffectKind) -> Result<(), String>,
) -> Result<(), String> {
    for instruction in &block.steps {
        match &instruction.kind {
            crate::primitives::InstructionKind::Perform(effect) => visit(effect)?,
            crate::primitives::InstructionKind::If { yes, no, .. }
            | crate::primitives::InstructionKind::IfResult { yes, no, .. } => {
                visit_authored_program_effects(yes, visit)?;
                visit_authored_program_effects(no, visit)?;
            }
            crate::primitives::InstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    visit_authored_program_effects(&branch.body, visit)?;
                }
                visit_authored_program_effects(otherwise, visit)?;
            }
            crate::primitives::InstructionKind::DrawCountChoice {
                who, alternatives, ..
            } => {
                for alternative in alternatives {
                    visit(&SpellEffectKind::Draw {
                        who: *who,
                        count: crate::primitives::Amount::Fixed(alternative.count),
                    })?;
                }
            }
            crate::primitives::InstructionKind::Endure { subject, amount } => {
                for alternative in subject.alternatives(amount) {
                    visit(&alternative)?;
                }
            }
            crate::primitives::InstructionKind::ImportCastPayment => {}
        }
    }
    Ok(())
}

fn visit_linked_exile_ability_effects(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    visit: &mut impl FnMut(&SpellEffectKind) -> Result<(), String>,
) -> Result<(), String> {
    for effect in effects {
        visit_scoped_grant_effect(effect, visit)?;
    }
    if let Some(program) = program {
        visit_authored_program_effects(&program.body, &mut |effect| {
            visit_scoped_grant_effect(effect, visit)
        })?;
    }
    Ok(())
}

fn collect_program_linked_exile_uses(
    program: &crate::CardProgram,
    uses: &mut HashMap<String, (u32, u32)>,
) -> Result<(), String> {
    visit_authored_program_effects(&program.body, &mut |effect| {
        collect_linked_exile_uses(effect, uses);
        Ok(())
    })
}

fn collect_return_linked_exile_uses(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    returns: &mut Vec<(crate::AbilityId, crate::AbilityLinkId)>,
) -> Result<(), String> {
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        if let SpellEffectKind::ReturnLinkedExiledCards {
            producer_ability_id,
            linked_exile_id,
            ..
        } = effect
        {
            returns.push((producer_ability_id.clone(), linked_exile_id.clone()));
        }
        Ok(())
    })
}

fn collect_return_other_linked_exile_uses(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    returns: &mut Vec<(crate::AbilityId, crate::AbilityLinkId)>,
) -> Result<(), String> {
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        if let SpellEffectKind::ReturnOtherLinkedExiledCards {
            producer_ability_id,
            linked_exile_id,
        } = effect
        {
            returns.push((producer_ability_id.clone(), linked_exile_id.clone()));
        }
        Ok(())
    })
}

fn collect_choose_linked_exile_uses(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    choices: &mut Vec<(crate::AbilityId, crate::AbilityLinkId)>,
) -> Result<(), String> {
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        if let SpellEffectKind::ChooseLinkedExiledCard {
            producer_ability_id,
            linked_exile_id,
            ..
        }
        | SpellEffectKind::PlayLinkedExiledCard {
            producer_ability_id,
            linked_exile_id,
            ..
        } = effect
        {
            choices.push((producer_ability_id.clone(), linked_exile_id.clone()));
        }
        Ok(())
    })
}

fn ability_has_linked_graveyard_exile_producer(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    linked_exile_id: &crate::AbilityLinkId,
) -> Result<bool, String> {
    let mut found = false;
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        if let SpellEffectKind::MoveGraveyardCards {
            destination: crate::primitives::GraveyardDestination::Exile,
            linked_exile_id: Some(effect_link_id),
            ..
        } = effect
        {
            found |= effect_link_id == linked_exile_id;
        }
        Ok(())
    })?;
    Ok(found)
}

/// The link under which a static "exile it instead" replacement records the cards it exiles.
fn replacement_exile_link(definition: &StaticAbilityDef) -> Option<&crate::AbilityLinkId> {
    match definition {
        StaticAbilityDef::ExileInsteadOfGraveyard(
            crate::primitives::ExileInsteadOfGraveyard::Dies {
                linked_exile_id, ..
            },
        ) => linked_exile_id.as_ref(),
        _ => None,
    }
}

fn validate_linked_exile_return_producers(face: &CardFace) -> Result<(), String> {
    let abilities = face_linked_exile_abilities(face);
    let mut returns = Vec::new();
    let mut other_returns = Vec::new();
    for (_, effects, program) in &abilities {
        collect_return_linked_exile_uses(effects, *program, &mut returns)?;
        collect_return_other_linked_exile_uses(effects, *program, &mut other_returns)?;
    }
    for (producer_ability_id, linked_exile_id) in returns {
        let mut matching_producers = face_static_abilities(face)
            .filter(|ability| {
                ability.ability_id == producer_ability_id
                    && replacement_exile_link(&ability.definition) == Some(&linked_exile_id)
            })
            .count();
        for (ability_id, effects, program) in &abilities {
            if **ability_id == producer_ability_id
                && ability_has_linked_graveyard_exile_producer(effects, *program, &linked_exile_id)?
            {
                matching_producers += 1;
            }
        }
        if matching_producers != 1 {
            return Err(
                "linked exile return must name the linked-exile producer with matching ability and link ids"
                    .into(),
            );
        }
    }
    for (producer_ability_id, linked_exile_id) in other_returns {
        let mut matching_producers = 0;
        for (ability_id, effects, program) in &abilities {
            if **ability_id == producer_ability_id
                && ability_has_trigger_object_linked_exile_producer(
                    effects,
                    *program,
                    &linked_exile_id,
                )?
            {
                matching_producers += 1;
            }
        }
        if matching_producers != 1 {
            return Err(
                "returning other linked exile objects must name the matching TriggerObject Exile producer"
                    .into(),
            );
        }
    }
    Ok(())
}

fn ability_has_trigger_object_linked_exile_producer(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    linked_exile_id: &crate::AbilityLinkId,
) -> Result<bool, String> {
    let mut found = false;
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        if let SpellEffectKind::Exile {
            subject: crate::primitives::EffectSubject::TriggerObject,
            linked_exile_id: Some(effect_link_id),
        } = effect
        {
            found |= effect_link_id == linked_exile_id;
        }
        Ok(())
    })?;
    Ok(found)
}

fn ability_has_linked_exile_choice_producer(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    linked_exile_id: &crate::AbilityLinkId,
) -> Result<bool, String> {
    let mut found = false;
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        match effect {
            SpellEffectKind::Exile {
                subject: crate::primitives::EffectSubject::TriggerObject,
                linked_exile_id: Some(effect_link_id),
            }
            | SpellEffectKind::ExileGraveyards {
                linked_exile_id: Some(effect_link_id),
                ..
            }
            | SpellEffectKind::Hideaway {
                linked_exile_id: effect_link_id,
                ..
            } => found |= effect_link_id == linked_exile_id,
            _ => {}
        }
        Ok(())
    })?;
    Ok(found)
}

fn ability_has_hideaway_linked_exile_producer(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    linked_exile_id: &crate::AbilityLinkId,
) -> Result<bool, String> {
    let mut found = false;
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        if let SpellEffectKind::Hideaway {
            linked_exile_id: effect_link_id,
            ..
        } = effect
        {
            found |= effect_link_id == linked_exile_id;
        }
        Ok(())
    })?;
    Ok(found)
}

fn collect_mandatory_program_owner_graveyard_linked_choices(
    program: &crate::CardProgram,
    choices: &mut Vec<(crate::AbilityId, crate::AbilityLinkId)>,
) -> Result<(), String> {
    visit_authored_program_effects(&program.body, &mut |effect| {
        if let SpellEffectKind::ChooseLinkedExiledCard {
            producer_ability_id,
            linked_exile_id,
            destination: crate::primitives::LinkedExiledCardDestination::OwnerGraveyard,
            optional: false,
            ..
        } = effect
        {
            choices.push((producer_ability_id.clone(), linked_exile_id.clone()));
        }
        Ok(())
    })
}

fn validate_linked_exile_choice_producers(face: &CardFace) -> Result<(), String> {
    let abilities = face_linked_exile_abilities(face);
    for (_, _, program) in &abilities {
        let Some(program) = program else {
            continue;
        };
        let mut restricted_choices = Vec::new();
        collect_mandatory_program_owner_graveyard_linked_choices(program, &mut restricted_choices)?;
        for (producer_ability_id, linked_exile_id) in restricted_choices {
            for (ability_id, effects, producer_program) in &abilities {
                if **ability_id == producer_ability_id
                    && ability_has_hideaway_linked_exile_producer(
                        effects,
                        *producer_program,
                        &linked_exile_id,
                    )?
                {
                    return Err(
                        "mandatory Program OwnerGraveyard linked Exile choices cannot use Hideaway producers"
                            .into(),
                    );
                }
            }
        }
    }
    let mut choices = Vec::new();
    for (_, effects, program) in &abilities {
        collect_choose_linked_exile_uses(effects, *program, &mut choices)?;
    }
    for (producer_ability_id, linked_exile_id) in choices {
        let mut matching_producers = 0;
        for (ability_id, effects, program) in &abilities {
            if **ability_id == producer_ability_id
                && ability_has_linked_exile_choice_producer(effects, *program, &linked_exile_id)?
            {
                matching_producers += 1;
            }
        }
        if matching_producers != 1 {
            return Err(
                "linked Exile choice must name its matching TriggerObject or graveyard-exile producer ability and link ids"
                    .into(),
            );
        }
    }
    Ok(())
}

/// How many of one ability's instructions exile under this link.
fn linked_exile_producer_count(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    link_id: &str,
) -> Result<u32, String> {
    let mut count = 0;
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        let (produced, _) = linked_exile_use(effect);
        count += u32::from(produced.is_some_and(|link| link.as_str() == link_id));
        Ok(())
    })?;
    Ok(count)
}

/// CR 607.2a: "cards exiled with this" that may be cast are the ones the named ability exiled.
fn validate_linked_exile_cast_producers(face: &CardFace) -> Result<(), String> {
    let abilities = face_linked_exile_abilities(face);
    let mut readers = Vec::new();
    for (_, effects, program) in &abilities {
        visit_linked_exile_ability_effects(effects, *program, &mut |effect| {
            if let SpellEffectKind::CastLinkedExiledCard {
                producer_ability_id,
                linked_exile_id,
                ..
            } = effect
            {
                readers.push((producer_ability_id.clone(), linked_exile_id.clone()));
            }
            Ok(())
        })?;
    }
    for ability in face_static_abilities(face) {
        if let StaticAbilityDef::LinkedExileCastPermission(permission) = &ability.definition {
            readers.push((
                permission.producer_ability_id.clone(),
                permission.linked_exile_id.clone(),
            ));
        }
    }
    for (producer_ability_id, linked_exile_id) in readers {
        let mut named = false;
        for (ability_id, effects, program) in &abilities {
            named |= **ability_id == producer_ability_id
                && linked_exile_producer_count(effects, *program, linked_exile_id.as_str())? > 0;
        }
        if !named {
            return Err(
                "casting linked exiled cards must name the ability that exiles them and its link"
                    .into(),
            );
        }
    }
    Ok(())
}

fn ability_has_linked_exile_copy_producer(
    effects: &[SpellEffectKind],
    program: Option<&crate::CardProgram>,
    linked_exile_id: &crate::AbilityLinkId,
) -> Result<bool, String> {
    let mut matches = 0;
    visit_linked_exile_ability_effects(effects, program, &mut |effect| {
        match effect {
            SpellEffectKind::MoveGraveyardCards {
                destination: crate::primitives::GraveyardDestination::Exile,
                linked_exile_id: Some(effect_link_id),
                ..
            }
            | SpellEffectKind::Exile {
                linked_exile_id: Some(effect_link_id),
                ..
            } if effect_link_id == linked_exile_id => matches += 1,
            _ => {}
        }
        Ok(())
    })?;
    Ok(matches == 1)
}

fn validate_linked_exile_copy_sources(face: &CardFace) -> Result<(), String> {
    let abilities = face_linked_exile_abilities(face);
    let mut copy_sources = Vec::new();
    for (_, effects, program) in &abilities {
        visit_linked_exile_ability_effects(effects, *program, &mut |effect| {
            if let SpellEffectKind::CreateTokenCopies {
                source:
                    TokenCopySource::LinkedExile {
                        producer_ability_id,
                        linked_exile_id,
                    },
                ..
            } = effect
            {
                copy_sources.push((producer_ability_id.clone(), linked_exile_id.clone()));
            }
            if let SpellEffectKind::BecomeCopy {
                copied:
                    CopiedObject::LinkedExiledCard {
                        producer_ability_id,
                        linked_exile_id,
                        ..
                    },
                ..
            } = effect
            {
                copy_sources.push((producer_ability_id.clone(), linked_exile_id.clone()));
            }
            Ok(())
        })?;
    }

    for (producer_ability_id, linked_exile_id) in copy_sources {
        let mut matching = 0;
        for (ability_id, effects, program) in &abilities {
            if **ability_id == producer_ability_id
                && ability_has_linked_exile_copy_producer(effects, *program, &linked_exile_id)?
            {
                matching += 1;
            }
        }
        if matching != 1 {
            return Err(
                "linked-exile copy source must name exactly one Exile producer with matching ability and link ids"
                    .into(),
            );
        }
    }
    Ok(())
}

/// CR 607.2d: a printed "as enters, choose" ability and the printed abilities of the same face
/// that read it. Each link has one choice and one or more readers, each able to use that quality.
/// The engine binds only abilities printed directly on the face, so a choice or reader anywhere
/// else (granted, delayed, emblem or Class-level) would never work and is rejected.
fn validate_linked_choices(face: &CardFace) -> Result<(), String> {
    fn printed<T>(abilities: &[T], ability: &T) -> bool {
        abilities.iter().any(|other| std::ptr::eq(other, ability))
    }
    let mut choices: Vec<(&crate::AbilityLinkId, LinkedChoiceQuality)> = Vec::new();
    let mut readers = Vec::new();
    let mut misplaced = false;
    visit_face_presentations(face, |node| {
        let (found, is_printed) = match node.subject {
            PresentationSubject::Static(ability) => {
                let is_printed = printed(&face.static_abilities, ability);
                if let StaticAbilityDef::AsEntersChoose { quality, link_id } = &ability.definition {
                    choices.push((link_id, *quality));
                    misplaced |= !is_printed;
                }
                (ability.definition.linked_choice_readers(), is_printed)
            }
            PresentationSubject::Triggered(ability) => (
                ability.trigger.linked_choice_readers(),
                printed(&face.triggered_abilities, ability),
            ),
            PresentationSubject::Activated(ability) => (
                ability.linked_choice_readers(),
                printed(&face.activated_abilities, ability),
            ),
            _ => return,
        };
        misplaced |= !found.is_empty() && !is_printed;
        readers.extend(found);
    });
    if misplaced {
        return Err(
            "a linked choice and its readers must be printed directly on the same face".into(),
        );
    }
    for (index, (link_id, _)) in choices.iter().enumerate() {
        link_id.validate()?;
        if choices[..index].iter().any(|(other, _)| other == link_id) {
            return Err(format!("linked choice {link_id:?} is made more than once"));
        }
        if !readers.iter().any(|reader| reader.link_id == *link_id) {
            return Err(format!("linked choice {link_id:?} has no reader"));
        }
    }
    for reader in readers {
        let Some((_, quality)) = choices
            .iter()
            .find(|(link_id, _)| *link_id == reader.link_id)
        else {
            return Err(format!(
                "linked choice reader {:?} has no matching printed choice",
                reader.link_id
            ));
        };
        if !reader.readable.contains(quality) {
            return Err(format!(
                "linked choice reader {:?} cannot read a chosen {quality:?}",
                reader.link_id
            ));
        }
    }
    Ok(())
}

/// CR 702.174a-b, 702.174j: a gift is one optional "choose an opponent" cost together with the
/// one effect that gives the gift. An instant or sorcery gives it as its first effect; a
/// permanent gives it from an enters trigger whose intervening "if" is that same gift cost. A
/// `GiveGift` anywhere else, or a gift cost nothing gives, is rejected.
fn validate_gift_links(face: &CardFace) -> Result<(), String> {
    let gift_options = face
        .cast_cost_groups
        .iter()
        .flat_map(|group| {
            group.options.iter().filter_map(move |option| match option {
                CastCostOptionDef::Gift { option_id, .. } => Some(CastCostReceiptCondition {
                    group_id: group.group_id.clone(),
                    option_id: option_id.clone(),
                    expected_selected: true,
                }),
                _ => None,
            })
        })
        .collect::<Vec<_>>();
    let is_gift = |effect: &SpellEffectKind| matches!(effect, SpellEffectKind::GiveGift { .. });
    let program_gifts = |program: Option<&crate::primitives::CardProgram>| {
        let mut count = 0;
        if let Some(program) = program {
            visit_authored_program_effects(&program.body, &mut |effect| {
                count += usize::from(is_gift(effect));
                Ok(())
            })?;
        }
        Ok::<usize, String>(count)
    };
    let spell_gifts = face
        .spell_effect
        .iter()
        .filter(|effect| is_gift(effect))
        .count()
        + program_gifts(face.spell_program.as_ref())?;
    let first_program_step_is_gift = face.spell_program.as_ref().is_some_and(|program| {
        program.body.steps.first().is_some_and(|step| {
            matches!(&step.kind, crate::primitives::InstructionKind::Perform(effect) if is_gift(effect))
        })
    });
    let trigger_gifts = face_triggered_abilities(face)
        .filter(|ability| ability.effect.iter().any(is_gift))
        .collect::<Vec<_>>();
    let elsewhere = face_activated_abilities(face)
        .any(|ability| ability.effect.iter().any(is_gift))
        || face.modal_spell.iter().any(|modal| {
            modal
                .modes
                .iter()
                .any(|mode| mode.effects.iter().any(is_gift))
        });
    // An ability program rejects GiveGift itself; a mode's program shares the spell context.
    let mut mode_program_gifts = 0;
    for mode in face.modal_spell.iter().flat_map(|modal| &modal.modes) {
        mode_program_gifts += program_gifts(mode.program.as_ref())?;
    }
    let elsewhere = elsewhere || mode_program_gifts != 0;
    if gift_options.is_empty() {
        return if spell_gifts == 0 && trigger_gifts.is_empty() && !elsewhere {
            Ok(())
        } else {
            Err("GiveGift requires the face's own Gift cast-cost option".into())
        };
    }
    let [gift] = gift_options.as_slice() else {
        return Err("a face has at most one Gift cast-cost option".into());
    };
    if elsewhere {
        return Err("GiveGift is given only by a gift spell or its enters trigger".into());
    }
    if face.is_permanent() {
        let [ability] = trigger_gifts.as_slice() else {
            return Err("a gift permanent gives its gift from exactly one enters trigger".into());
        };
        if spell_gifts != 0
            || ability.trigger != TriggerCondition::WhenSelfEntersBattlefield
            || ability.intervening_if.as_ref()
                != Some(&GameCondition::SelfCastCostPaid(gift.clone()))
            || ability.effect.len() != 1
            || ability.program.is_some()
            || ability.modal.is_some()
            || ability.targeting.is_some()
            || ability.may
        {
            return Err(
                "a gift permanent's trigger is \"When this enters, if its gift cost was paid\" and gives only the gift"
                    .into(),
            );
        }
    } else if !trigger_gifts.is_empty()
        || spell_gifts != 1
        || !(face.spell_effect.first().is_some_and(is_gift) || first_program_step_is_gift)
    {
        return Err(
            "a gift instant or sorcery gives its gift as its first spell effect (CR 702.174j)"
                .into(),
        );
    }
    Ok(())
}

fn validate_linked_exile_pairs(face: &CardFace) -> Result<(), String> {
    let mut uses = HashMap::new();
    let collect = |effects: &[SpellEffectKind], uses: &mut HashMap<String, (u32, u32)>| {
        for effect in effects {
            collect_linked_exile_uses(effect, uses);
        }
    };
    collect(&face.spell_effect, &mut uses);
    if let Some(program) = &face.spell_program {
        collect_program_linked_exile_uses(program, &mut uses)?;
    }
    for mode in face.modal_spell.iter().flat_map(|modal| &modal.modes) {
        collect(&mode.effects, &mut uses);
        if let Some(program) = &mode.program {
            collect_program_linked_exile_uses(program, &mut uses)?;
        }
    }
    for ability in face_activated_abilities(face) {
        collect(&ability.effect, &mut uses);
    }
    for ability in face_triggered_abilities(face) {
        collect(&ability.effect, &mut uses);
    }
    for (_, _, program) in face_linked_exile_abilities(face) {
        if let Some(program) = program {
            collect_program_linked_exile_uses(program, &mut uses)?;
        }
    }
    for ability in face_static_abilities(face) {
        if let Some(link) = replacement_exile_link(&ability.definition) {
            uses.entry(link.as_str().to_owned()).or_default().0 += 1;
        }
        match &ability.definition {
            StaticAbilityDef::LinkedExileCastPermission(permission) => {
                uses.entry(permission.linked_exile_id.as_str().to_owned())
                    .or_default()
                    .1 += 1;
            }
            StaticAbilityDef::DuplicantImprint {
                producer_ability_id,
                linked_exile_id,
            } => {
                producer_ability_id.validate()?;
                linked_exile_id.validate()?;
                if !has_duplicant_imprint_producer(face, producer_ability_id, linked_exile_id) {
                    return Err(
                        "DuplicantImprint must match exactly one targeted self-entry exile producer"
                            .into(),
                    );
                }
                uses.entry(linked_exile_id.as_str().to_owned())
                    .or_default()
                    .1 += 1;
            }
            StaticAbilityDef::AttachedModifier {
                activated_abilities,
                triggered_abilities,
                ..
            }
            | StaticAbilityDef::ConditionalSelfModifier {
                activated_abilities,
                triggered_abilities,
                ..
            }
            | StaticAbilityDef::PermanentTransformation {
                activated_abilities,
                triggered_abilities,
                ..
            } => {
                for ability in activated_abilities {
                    collect(&ability.effect, &mut uses);
                }
                for ability in triggered_abilities {
                    collect(&ability.effect, &mut uses);
                }
            }
            StaticAbilityDef::GrantActivatedAbilityToPermanents {
                activated_abilities,
                ..
            } => {
                for ability in activated_abilities {
                    // Scoped traversal also includes MayBehold and nested triggered modes.
                    // Collect direct leaves exactly once instead of recursively collecting twice.
                    for effect in &ability.effect {
                        visit_scoped_grant_effect(effect, &mut |effect| {
                            count_linked_exile_use(effect, &mut uses);
                            Ok(())
                        })?;
                    }
                }
            }
            StaticAbilityDef::GrantTriggeredAbilityToPermanents {
                triggered_abilities,
                ..
            } => {
                for ability in triggered_abilities {
                    collect(&ability.effect, &mut uses);
                }
            }
            _ => {}
        }
    }
    // "Each card exiled with it" consumes every link this source produces, cast costs included.
    let mut returns_every_link = false;
    for (_, effects, program) in face_linked_exile_abilities(face) {
        visit_linked_exile_ability_effects(effects, program, &mut |effect| {
            returns_every_link |=
                matches!(effect, SpellEffectKind::ReturnCardsExiledWithSourceToHand);
            Ok(())
        })?;
    }
    for (link_id, (producers, consumers)) in uses {
        // One ability may exile under its link in several instructions (Azula, Cunning Usurper).
        let mut one_producer = producers == 1;
        for (_, effects, program) in face_linked_exile_abilities(face) {
            one_producer |= producers > 1
                && linked_exile_producer_count(effects, program, &link_id)? == producers;
        }
        if !one_producer || (consumers != 1 && !(returns_every_link && consumers == 0)) {
            return Err(format!(
                "linked exile id '{link_id}' requires exactly one producer and one consumer"
            ));
        }
    }
    Ok(())
}

fn has_duplicant_imprint_producer(
    face: &CardFace,
    producer_ability_id: &crate::AbilityId,
    linked_exile_id: &crate::AbilityLinkId,
) -> bool {
    let expected_filter = ObjectFilter {
        kind: TargetKind::Creature,
        token: Some(false),
        ..ObjectFilter::default()
    };
    face_triggered_abilities(face)
        .filter(|ability| {
            let effect_ok = matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::Exile {
                    subject: crate::primitives::EffectSubject::Chosen(filter),
                    linked_exile_id: Some(effect_link_id),
                }] if **filter == expected_filter
                    && effect_link_id.as_str() == linked_exile_id.as_str()
            );
            let targeting_ok = ability.targeting.as_ref().is_some_and(|targeting| {
                matches!(targeting.groups.as_slice(), [group]
                    if group.min == 1
                        && group.max == 1
                        && group.effect_indices == [0]
                        && group.chooser == crate::primitives::TargetChooser::Controller
                        && group.distinct_from.is_empty()
                        && group.relation.is_none()
                        && group.cast_cost_expansion.is_none())
            });
            ability.ability_id == *producer_ability_id
                && ability.trigger == TriggerCondition::WhenSelfEntersBattlefield
                && ability.may
                && ability.modal.is_none()
                && effect_ok
                && targeting_ok
        })
        .count()
        == 1
}

fn effect_returns_source_transformed(effect: &SpellEffectKind) -> bool {
    match effect {
        SpellEffectKind::ExileSourceThenReturnTransformed { .. }
        | SpellEffectKind::ReturnCraftedSource => true,
        SpellEffectKind::Conditional { effect, .. }
        | SpellEffectKind::ConditionalCastCost { effect, .. } => {
            effect_returns_source_transformed(effect)
        }
        SpellEffectKind::CreateReflexiveTrigger { ability, .. } => {
            ability.effect.iter().any(effect_returns_source_transformed)
        }
        SpellEffectKind::GrantTriggeredAbility { ability, .. }
        | SpellEffectKind::CreateTriggeredEmblem { ability, .. }
        | SpellEffectKind::CreateDelayedTrigger { ability, .. } => {
            ability.effect.iter().any(effect_returns_source_transformed)
        }
        _ => false,
    }
}

fn face_returns_source_transformed(face: &CardFace) -> bool {
    face.spell_effect
        .iter()
        .chain(
            face.modal_spell
                .iter()
                .flat_map(|modal| &modal.modes)
                .flat_map(|mode| &mode.effects),
        )
        .chain(face_activated_abilities(face).flat_map(|ability| &ability.effect))
        .chain(face_triggered_abilities(face).flat_map(|ability| &ability.effect))
        .any(effect_returns_source_transformed)
}

fn fixed_source_reduction_cost(cost: &crate::ManaCost) -> bool {
    cost.pips.iter().all(|symbol| {
        matches!(
            symbol,
            ManaSymbol::W
                | ManaSymbol::U
                | ManaSymbol::B
                | ManaSymbol::R
                | ManaSymbol::G
                | ManaSymbol::C
                | ManaSymbol::Generic(_)
        )
    })
}

fn validate_source_mana_cost_reduction(
    face: &CardFace,
    ability: &crate::primitives::ActivatedAbilityDef,
) -> Result<(), String> {
    if !ability.cost_modifiers.iter().any(|modifier| {
        matches!(
            modifier,
            ActivatedCostModifier::ConditionalSourceManaCostReduction { .. }
        )
    }) {
        return Ok(());
    }
    if !fixed_source_reduction_cost(&face.mana_cost) {
        return Err(
            "source mana cost reduction requires a source cost containing only fixed mana symbols"
                .into(),
        );
    }
    let ability_mana_cost = ability.costs.iter().find_map(|cost| match cost {
        AbilityCost::Mana(cost) | AbilityCost::Waterbend(cost) => Some(cost),
        _ => None,
    });
    if ability_mana_cost.is_none_or(|cost| !fixed_source_reduction_cost(cost)) {
        return Err(
            "source mana cost reduction requires an ability cost containing only fixed mana symbols"
                .into(),
        );
    }
    Ok(())
}

fn validate_retained_exile_cohorts(
    effects: &[SpellEffectKind],
    direct_spell: bool,
) -> Result<(), String> {
    let mut producers = HashSet::new();
    let mut consumers = HashSet::new();
    for effect in effects {
        let binding = match effect {
            SpellEffectKind::ExileGraveyards {
                capture_exile_cohort: Some(id),
                ..
            } => Some((id, true)),
            SpellEffectKind::ReturnExiledCohortToOwnersBattlefield { cohort_id } => {
                Some((cohort_id, false))
            }
            _ => None,
        };
        if let Some((id, producer)) = binding {
            if !direct_spell {
                return Err(
                    "retained exile cohorts require a direct nonmodal spell effect list".into(),
                );
            }
            if producer {
                if !producers.insert(id.as_str()) {
                    return Err(format!("duplicate retained exile cohort producer '{id}'"));
                }
            } else if !producers.contains(id.as_str()) || !consumers.insert(id.as_str()) {
                return Err(format!(
                    "retained exile cohort '{id}' requires one earlier producer and one consumer"
                ));
            }
        }
        match effect {
            SpellEffectKind::Conditional { effect, .. }
            | SpellEffectKind::ConditionalCastCost { effect, .. } => {
                validate_retained_exile_cohorts(std::slice::from_ref(effect), false)?;
            }
            SpellEffectKind::MayBehold { if_beheld, .. } => {
                validate_retained_exile_cohorts(if_beheld, false)?
            }
            _ => {}
        }
    }
    if producers != consumers {
        return Err("every retained exile cohort requires one later consumer".into());
    }
    Ok(())
}

fn validate_face_identity(face: &CardFace) -> Result<(), String> {
    validate_delayed_trigger_this_turn_admission(face)?;
    validate_retained_exile_cohorts(&face.spell_effect, face.modal_spell.is_none())?;
    if let Some(modal) = &face.modal_spell {
        for mode in &modal.modes {
            validate_retained_exile_cohorts(&mode.effects, false)?;
        }
    }
    face.face_id.validate()?;
    if face
        .activated_abilities
        .iter()
        .filter(|ability| ability.intrinsic_land_mana)
        .count()
        > 1
    {
        return Err("a face may have only one intrinsic land mana bundle".into());
    }
    let mut siblings = HashSet::new();
    for ability in &face.activated_abilities {
        insert_ability_id(&mut siblings, &ability.ability_id)?;
        ability.validate_shape()?;
        if ability.intrinsic_land_mana {
            let expected = crate::BasicLandType::ALL
                .into_iter()
                .filter(|land_type| face.types.iter().any(|value| value == land_type.as_str()))
                .map(crate::BasicLandType::mana)
                .collect::<Vec<_>>();
            let matching_output = matches!(ability.effect.as_slice(),
                [SpellEffectKind::ProduceMana { options, commander_color_identity: false, restriction: None, conditional: None }]
                if options.len() == expected.len() && expected.iter().all(|mana| options.contains(mana)));
            if !face.types.iter().any(|value| value == "Land")
                || expected.is_empty()
                || !matching_output
                || ability.source_zone != crate::AbilitySourceZone::Battlefield
                || ability.costs.as_slice() != [AbilityCost::Tap]
                || !ability.cost_modifiers.is_empty()
                || ability.targeting.is_some()
                || ability.timing != crate::ActivationTiming::Normal
                || !ability.conditions.is_empty()
                || ability.activation_limit.is_some()
            {
                return Err("intrinsic land mana must be the unrestricted tap-only bundle of the face's basic land subtypes".into());
            }
        }
        validate_source_mana_cost_reduction(face, ability)?;
        validate_effect_list_metadata(&ability.effect)?;
    }
    for ability in &face.triggered_abilities {
        insert_ability_id(&mut siblings, &ability.ability_id)?;
        ability.validate_shape()?;
        if matches!(
            ability.trigger,
            TriggerCondition::WhenThisClassBecomesLevel { .. }
        ) {
            return Err(
                "Class-level transition triggers must appear in their matching level bar".into(),
            );
        }
        validate_triggered_effect_list_metadata(&ability.effect, ability.targeting.as_ref())?;
    }
    validate_class_level_bars(face, &mut siblings)?;
    for ability in face.static_abilities.iter().chain(
        face.class_level_bars
            .iter()
            .flat_map(|bar| &bar.static_abilities),
    ) {
        insert_ability_id(&mut siblings, &ability.ability_id)?;
        ability.validate_metadata()?;
        let mut nested = HashSet::new();
        match &ability.definition {
            StaticAbilityDef::AttachedModifier {
                activated_abilities,
                triggered_abilities,
                ..
            } => {
                for nested_ability in activated_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    if nested_ability.intrinsic_land_mana {
                        return Err(
                            "intrinsic land mana cannot be an independently granted ability".into(),
                        );
                    }
                    nested_ability.validate_shape()?;
                    validate_effect_list_metadata(&nested_ability.effect)?;
                }
                for nested_ability in triggered_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    nested_ability.validate_shape()?;
                    validate_effect_list_metadata(&nested_ability.effect)?;
                }
            }
            StaticAbilityDef::ConditionalSelfModifier {
                activated_abilities,
                triggered_abilities,
                ..
            } => {
                for nested_ability in activated_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    if nested_ability.intrinsic_land_mana {
                        return Err(
                            "intrinsic land mana cannot be an independently granted ability".into(),
                        );
                    }
                    nested_ability.validate_shape()?;
                    validate_effect_list_metadata(&nested_ability.effect)?;
                }
                for nested_ability in triggered_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    nested_ability.validate_shape()?;
                    validate_effect_list_metadata(&nested_ability.effect)?;
                }
            }
            StaticAbilityDef::GrantActivatedAbilityToPermanents {
                activated_abilities,
                ..
            } => {
                for nested_ability in activated_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    validate_scoped_granted_activation(nested_ability)?;
                }
            }
            StaticAbilityDef::GrantTriggeredAbilityToPermanents {
                triggered_abilities,
                ..
            } => {
                for nested_ability in triggered_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    nested_ability.validate_shape()?;
                    validate_effect_list_metadata(&nested_ability.effect)?;
                }
            }
            StaticAbilityDef::PermanentTransformation {
                activated_abilities,
                triggered_abilities,
                ..
            } => {
                for nested_ability in activated_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    validate_scoped_granted_activation(nested_ability)?;
                }
                for nested_ability in triggered_abilities {
                    insert_ability_id(&mut nested, &nested_ability.ability_id)?;
                    nested_ability.validate_shape()?;
                    validate_effect_list_metadata(&nested_ability.effect)?;
                }
            }
            _ => {}
        }
    }
    let mut defines_colors = false;
    for ability in &face.characteristic_defining_abilities {
        insert_ability_id(&mut siblings, &ability.ability_id)?;
        ability.validate_metadata()?;
        ability.definition.validate()?;
        if matches!(
            &ability.definition,
            crate::CharacteristicDefiningAbility::Devoid
                | crate::CharacteristicDefiningAbility::DefinesColors { .. }
        ) {
            if defines_colors {
                return Err("a face may have only one color-defining CDA".into());
            }
            defines_colors = true;
        }
    }
    validate_linked_exile_pairs(face)?;
    validate_linked_exile_copy_sources(face)?;
    validate_linked_exile_cast_producers(face)?;
    validate_linked_choices(face)?;
    let mut cast_cost_group_ids = HashSet::new();
    for group in &face.cast_cost_groups {
        group.validate()?;
        if !cast_cost_group_ids.insert(group.group_id.as_str()) {
            return Err(format!("duplicate cast cost group id '{}'", group.group_id));
        }
    }
    validate_gift_links(face)?;
    // CR 607.2i: "if its [cost] was paid" is linked to this face's own announced cost.
    for ability in face_triggered_abilities(face) {
        let inline = ability.effect.iter().filter_map(|effect| match effect {
            SpellEffectKind::Conditional { condition, .. } => Some(condition),
            _ => None,
        });
        for condition in ability
            .intervening_if
            .iter()
            .chain(inline)
            .flat_map(GameCondition::self_cast_cost_conditions)
        {
            validate_cast_cost_condition(&face.cast_cost_groups, condition)?;
        }
    }
    let mut linked_costs = HashSet::new();
    if let Some(modal) = &face.modal_spell {
        if let Some(link) = &modal.all_modes_cast_cost {
            link.validate()?;
            validate_cast_cost_condition(
                &face.cast_cost_groups,
                &CastCostReceiptCondition {
                    group_id: link.group_id.clone(),
                    option_id: link.option_id.clone(),
                    expected_selected: true,
                },
            )?;
            linked_costs.insert((link.group_id.as_str(), link.option_id.as_str()));
        }
        for mode in &modal.modes {
            let Some(link) = &mode.linked_cast_cost else {
                continue;
            };
            link.validate()?;
            let condition = CastCostReceiptCondition {
                group_id: link.group_id.clone(),
                option_id: link.option_id.clone(),
                expected_selected: true,
            };
            validate_cast_cost_condition(&face.cast_cost_groups, &condition)?;
            if !linked_costs.insert((link.group_id.as_str(), link.option_id.as_str())) {
                return Err(format!(
                    "cast-cost option '{}.{}' is linked more than once by modal rules",
                    link.group_id, link.option_id
                ));
            }
        }
    }
    for targeting in std::iter::once(face.targeting.as_ref())
        .chain(
            face.modal_spell
                .iter()
                .flat_map(|modal| modal.modes.iter().map(|mode| mode.targeting.as_ref())),
        )
        .flatten()
    {
        for expansion in targeting
            .groups
            .iter()
            .filter_map(|group| group.cast_cost_expansion.as_ref())
        {
            if matches!(
                expansion.unpaid,
                UnpaidTargets::None | UnpaidTargets::Count { .. }
            ) && face.modal_spell.is_some()
            {
                return Err(
                    "a modal spell cannot have a target group whose size depends on its cast cost"
                        .into(),
                );
            }
            if !expansion.condition.expected_selected {
                return Err(
                    "cast-cost target expansion must require its linked option to be selected"
                        .into(),
                );
            }
            validate_cast_cost_condition(&face.cast_cost_groups, &expansion.condition)?;
        }
    }
    validate_face_spell_effect_metadata(face)?;
    Ok(())
}

fn validate_class_level_bars(
    face: &CardFace,
    siblings: &mut HashSet<String>,
) -> Result<(), String> {
    let is_class = face.types.iter().any(|kind| kind == "Class");
    if is_class == face.class_level_bars.is_empty() {
        return Err(if is_class {
            "a Class face must define its level bars"
        } else {
            "class level bars require a Class face"
        }
        .into());
    }
    if is_class && !face.types.iter().any(|kind| kind == "Enchantment") {
        return Err("Class faces must be enchantments".into());
    }
    if is_class
        && face
            .class_level_bars
            .first()
            .is_some_and(|bar| bar.level != 2)
    {
        return Err("Class level bars must begin at level 2".into());
    }
    if is_class && face.class_level_bars.len() != 2 {
        return Err("a Class face requires level bars 2 and 3".into());
    }

    let mut expected_level = 2u32;
    for bar in &face.class_level_bars {
        if bar.level != expected_level {
            return Err(if expected_level == 2 {
                "Class level bars must begin at level 2"
            } else {
                "Class level bars must be consecutive"
            }
            .into());
        }
        let level_ability = &bar.level_ability;
        insert_ability_id(siblings, &level_ability.ability_id)?;
        level_ability.validate_shape()?;
        if level_ability.source_zone != crate::AbilitySourceZone::Battlefield
            || level_ability.intrinsic_land_mana
            || level_ability.timing != crate::ActivationTiming::SorcerySpeed
            || level_ability.targeting.is_some()
            || !level_ability.conditions.is_empty()
            || !matches!(
                level_ability.effect.as_slice(),
                [SpellEffectKind::SetClassLevel { level }] if *level == bar.level
            )
        {
            return Err(format!(
                "Class level {} ability must be an untargeted sorcery-speed battlefield ability whose sole effect sets that level",
                bar.level
            ));
        }

        for ability in &bar.activated_abilities {
            insert_ability_id(siblings, &ability.ability_id)?;
            ability.validate_shape()?;
            if ability.source_zone != crate::AbilitySourceZone::Battlefield
                || ability.intrinsic_land_mana
            {
                return Err(
                    "Class section activated abilities require a battlefield source".into(),
                );
            }
            validate_source_mana_cost_reduction(face, ability)?;
            validate_effect_list_metadata(&ability.effect)?;
        }
        for ability in &bar.triggered_abilities {
            insert_ability_id(siblings, &ability.ability_id)?;
            ability.validate_shape()?;
            if matches!(
                &ability.trigger,
                TriggerCondition::WhenThisClassBecomesLevel { level }
                    if *level != bar.level
            ) {
                return Err(format!(
                    "Class-level transition trigger in the level {} bar must name level {}",
                    bar.level, bar.level
                ));
            }
            validate_effect_list_metadata(&ability.effect)?;
            if let Some(modal) = &ability.modal {
                for mode in &modal.modes {
                    validate_effect_list_metadata(&mode.effects)?;
                }
            }
        }
        if bar.static_abilities.iter().any(|ability| {
            matches!(
                &ability.definition,
                StaticAbilityDef::EntersPrepared
                    | StaticAbilityDef::EntersAsCopy { .. }
                    | StaticAbilityDef::EntersAsCopyWithHasteUntilEndOfTurn { .. }
                    | StaticAbilityDef::EntersWithChosenBasicLandType { .. }
                    | StaticAbilityDef::AsEntersChoose { .. }
                    | StaticAbilityDef::Compleated
                    | StaticAbilityDef::EntersTapped { .. }
                    | StaticAbilityDef::EntersWithCounters { .. }
                    | StaticAbilityDef::TurnedFaceUpWithCounters { .. }
                    | StaticAbilityDef::SpellCannotBeCountered
                    | StaticAbilityDef::SpellCannotBeCopied
                    | StaticAbilityDef::Madness { .. }
                    | StaticAbilityDef::GraveyardAnthemKeyword { .. }
            )
        }) {
            return Err(
                "Class section static ability must function while the Class level is active on the battlefield"
                    .into(),
            );
        }

        expected_level = bar
            .level
            .checked_add(1)
            .ok_or_else(|| "Class level exceeds the supported level range".to_string())?;
    }
    Ok(())
}

impl CardRegistry {
    /// Load and validate a complete RON corpus, including its separate token namespace.
    /// Embedded startup and isolated engine fixtures use the same validation path.
    pub fn from_chunks_and_tokens(
        chunks: &[&str],
        token_chunks: &[&str],
    ) -> Result<Self, RegistryError> {
        let mut reg = CardRegistry::default();
        // Tokens first: card effects (CreateTokens) are validated against the token namespace.
        // The CR 708.2 face-down characteristic definitions and the CR 702.179d speed ability
        // share that never-a-deck-card namespace and its validation; every registry carries them
        // (see `face_down` and `speed`).
        for chunk in token_chunks.iter().copied().chain([
            crate::face_down::FACE_DOWN_WARD_2_RON,
            crate::speed::SPEED_RULE_RON,
        ]) {
            let token: TokenDefinition = RON_OPTS.from_str(chunk)?;
            let mut def = token.to_card_def();
            def.derive_type_flags();
            let id = token.id.clone();
            if reg.tokens.insert(id.clone(), def).is_some() {
                return Err(RegistryError::InvalidCard {
                    id,
                    reason: "duplicate token id".into(),
                });
            }
        }
        // Token definitions use the same ability vocabulary as permanent cards. Validate after
        // the complete token namespace is loaded so a token trigger may create another token
        // regardless of file ordering.
        for (id, token) in &reg.tokens {
            let face = token.primary_face();
            // CR 303.4: an Aura token's enchant ability decides what it can enter attached to.
            if face.is_aura == face.spell_effect.is_empty() {
                return Err(RegistryError::InvalidCard {
                    id: id.clone(),
                    reason: "a token has `enchant` if and only if it is an Aura".into(),
                });
            }
            validate_face_identity(face).map_err(|reason| RegistryError::InvalidCard {
                id: id.clone(),
                reason,
            })?;
            validate_static_abilities(token, face)?;
            validate_scoped_grant_tokens(face, &reg.tokens).map_err(|reason| {
                RegistryError::InvalidCard {
                    id: id.clone(),
                    reason,
                }
            })?;
            validate_saga_face(token, face)?;
            let can_reference_attached_object = face_can_reference_attached_object(face);
            let can_reference_attached_player = face_can_reference_attached_player(face);
            for ability in face.activated_abilities.iter().chain(
                face.class_level_bars
                    .iter()
                    .flat_map(|bar| &bar.activated_abilities),
            ) {
                ability
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: id.clone(),
                        reason,
                    })?;
                for effect in &ability.effect {
                    validate_created_tokens(effect, &reg.tokens).map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: id.clone(),
                            reason,
                        }
                    })?;
                }
            }
            for ability in face.triggered_abilities.iter().chain(
                face.class_level_bars
                    .iter()
                    .flat_map(|bar| &bar.triggered_abilities),
            ) {
                if ability.trigger.is_delayed_only() {
                    return Err(RegistryError::InvalidCard {
                        id: id.clone(),
                        reason: "delayed trigger conditions require CreateDelayedTrigger".into(),
                    });
                }
                if ability.trigger == TriggerCondition::InherentSpeed
                    && id != crate::speed::SPEED_RULE_ID
                {
                    return Err(RegistryError::InvalidCard {
                        id: id.clone(),
                        reason: crate::speed::INHERENT_SPEED_IS_RULES_OWNED.into(),
                    });
                }
                ability
                    .trigger
                    .validate()
                    .and_then(|()| ability.validate_trigger_limit())
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: id.clone(),
                        reason,
                    })?;
                match &ability.trigger {
                    TriggerCondition::WheneverAttachedObjectAttacks
                    | TriggerCondition::WheneverAttachedObjectBecomesTapped
                    | TriggerCondition::WheneverAttachedObjectDies
                        if !can_reference_attached_object =>
                    {
                        return Err(RegistryError::InvalidCard {
                            id: id.clone(),
                            reason: "attached-object trigger requires an object-attaching Aura or Equipment source"
                                .into(),
                        });
                    }
                    TriggerCondition::WheneverAttachedPlayerIsAttacked
                        if !can_reference_attached_player =>
                    {
                        return Err(RegistryError::InvalidCard {
                            id: id.clone(),
                            reason:
                                "attached-player trigger requires a player-attaching Aura source"
                                    .into(),
                        });
                    }
                    _ => {}
                }
                ability
                    .validate_shape()
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: id.clone(),
                        reason,
                    })?;
                // Program-bearing abilities (e.g. ward) are compiled with the token namespace below.
                if ability.effect.is_empty() && ability.program.is_none() {
                    return Err(RegistryError::InvalidCard {
                        id: id.clone(),
                        reason: "token triggered ability must contain at least one effect".into(),
                    });
                }
                if let Some(condition) = ability.intervening_if.as_ref() {
                    condition.validate_trigger_condition().map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: id.clone(),
                            reason,
                        }
                    })?;
                    if condition.requires_observed_object_context()
                        && !ability.trigger.observes_permanent_entry()
                    {
                        return Err(RegistryError::InvalidCard {
                            id: id.clone(),
                            reason: "event-observed condition requires a permanent-entry observer"
                                .into(),
                        });
                    }
                }
                for effect in &ability.effect {
                    if effect.uses_trigger_object_reference()
                        && !ability.trigger.supplies_trigger_object()
                    {
                        return Err(RegistryError::InvalidCard {
                            id: id.clone(),
                            reason: "trigger-object effect requires a trigger that supplies an observed object"
                                .into(),
                        });
                    }
                    if effect.uses_defending_player_reference()
                        && !ability.trigger.supplies_defending_player()
                    {
                        return Err(RegistryError::InvalidCard {
                            id: id.clone(),
                            reason: "defending-player target requires an attack trigger that supplies a defender"
                                .into(),
                        });
                    }
                    if effect.uses_attached_object_subject() && !can_reference_attached_object {
                        return Err(RegistryError::InvalidCard {
                            id: id.clone(),
                            reason: "AttachedObject requires an Aura enchanting an object or an Equipment source"
                                .into(),
                        });
                    }
                    ability.validate_effect(effect).map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: id.clone(),
                            reason,
                        }
                    })?;
                    validate_created_tokens(effect, &reg.tokens).map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: id.clone(),
                            reason,
                        }
                    })?;
                }
                SpellEffectKind::validate_list(&ability.effect).map_err(|reason| {
                    RegistryError::InvalidCard {
                        id: id.clone(),
                        reason,
                    }
                })?;
            }
        }
        // Authored resolution owners use the same exact face and ability identities as
        // ordinary registry programs. Compile token faces only after their complete token
        // namespace and source contracts have been validated.
        let token_definitions: Vec<_> = reg.tokens.values().cloned().collect();
        for token in &token_definitions {
            for face in token.faces_iter() {
                compile_authored_face_programs(&mut reg, token, face)?;
            }
        }
        for chunk in chunks {
            // Authored RON (flat for single-face cards) is normalized into the faces-only runtime
            // shape here — the one place that knows about the flat authoring schema.
            let raw: RawCardDefinition = RON_OPTS.from_str(chunk)?;
            let id = raw.id.clone();
            let mut card = raw
                .into_definition()
                .map_err(|reason| RegistryError::InvalidCard { id, reason })?;
            // Type flags are derived from `types`/`supertypes`, not authored in RON (per face).
            card.derive_type_flags();
            if matches!(card.layout, Layout::Adventure | Layout::Preparation) {
                let valid_roles = card.faces.len() == 2
                    && card.faces[0].is_permanent()
                    && (card.faces[1].is_instant || card.faces[1].is_sorcery)
                    && !card.faces[1].is_permanent();
                if !valid_roles {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: format!("{:?} requires exactly two faces: permanent face 0 and instant/sorcery face 1", card.layout),
                    });
                }
            }
            if card.layout == Layout::Omen {
                let valid_roles = card.faces.len() == 2
                    && card.faces[0].is_permanent()
                    && (card.faces[1].is_instant || card.faces[1].is_sorcery)
                    && !card.faces[1].is_permanent()
                    && card.faces[1].types.iter().any(|value| value == "Omen");
                if !valid_roles {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "Omen requires exactly two faces: permanent face 0 and instant/sorcery Omen face 1"
                            .into(),
                    });
                }
            }
            if card.faces_iter().any(face_returns_source_transformed)
                && !(card.layout == Layout::Transform
                    && card.faces.len() == 2
                    && card.faces[1].is_permanent())
            {
                return Err(RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason: "transformed source return requires a two-face Transform card with a permanent back face"
                        .into(),
                });
            }
            // Validate every face's effects at startup — multi-face cards (CR 709/712/715/720)
            // validate each face uniformly. Spell effects have no source permanent, so `Source`
            // subjects are rejected here (EffectContext::Spell); activated/triggered
            // effects bind to a source (Ability).
            let mut face_ids = HashSet::new();
            for face in card.faces_iter() {
                validate_face_identity(face).map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
                if !face_ids.insert(face.face_id.as_str()) {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: format!("duplicate face id '{}'", face.face_id),
                    });
                }
                if face.warp_cost.is_some() && (!face.is_permanent() || face.is_land) {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "Warp requires a permanent spell face".into(),
                    });
                }
                // CR 702.187b: Mayhem with a cost casts the card, and lands are never cast.
                if face.mayhem_cost.is_some() && face.is_land {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "Mayhem with a cost requires a nonland face".into(),
                    });
                }
                if face.is_land && (face.alternative_cost.is_some() || face.retrace) {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "an alternative cost or retrace requires a nonland face".into(),
                    });
                }
                if let Some(alternative) = &face.alternative_cost {
                    let reason = if alternative.mana_cost.has_x() {
                        Some("a printed alternative cost cannot contain {X}".to_owned())
                    } else if alternative.mana_cost.is_empty() && alternative.costs.is_empty() {
                        Some("a printed alternative cost must cost something".to_owned())
                    } else if face.instant_speed_cast_cost.is_some() {
                        Some(
                            "a printed alternative cost cannot combine with an instant-speed cast cost"
                                .to_owned(),
                        )
                    } else {
                        alternative
                            .condition
                            .as_ref()
                            .and_then(|condition| condition.validate_unbound().err())
                    };
                    if let Some(reason) = reason {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        });
                    }
                }
                // CR 702.170a / 702.170d: Plot exiles the card to be cast later, and lands are
                // never cast, so a land face cannot carry a plot cost.
                if face.plot_cost.is_some() && face.is_land {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "Plot requires a nonland face".into(),
                    });
                }
                // CR 702.168: Disguise appears only on permanent cards (lands included: Branch
                // of Vitu-Ghazi), and only on the face a card is cast with from its owner's hand.
                if face.disguise_cost.is_some()
                    && (!face.is_permanent() || card.layout != Layout::Normal)
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "Disguise requires a single-face permanent card".into(),
                    });
                }
                if let Err(reason) =
                    validate_cycled_triggers(face).and_then(|()| validate_x_target_groups(face))
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    });
                }
                if let Some(amount) = &face.disguise_cost_reduction {
                    let reason = if face.disguise_cost.is_none() {
                        Some("a disguise cost reduction requires a disguise cost".to_string())
                    } else if face.disguise_cost.as_ref().is_some_and(|cost| cost.has_x()) {
                        // The offer is published before X is announced, so it can't show how much
                        // of the reduction X would absorb.
                        Some(
                            "a disguise cost reduction doesn't support {X} in the disguise cost"
                                .to_string(),
                        )
                    } else {
                        amount.validate_cost(false).err()
                    };
                    if let Some(reason) = reason {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        });
                    }
                }
                if let Some(condition) = &face.cast_only_if {
                    condition.validate_cast_window().map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: format!("cast_only_if: {reason}"),
                        }
                    })?;
                }
                for condition in &face.cast_conditions {
                    condition.validate_cast_condition().map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        }
                    })?;
                }
                for effect in face.spell_effect.iter().chain(
                    face.modal_spell
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects),
                ) {
                    effect
                        .validate_cast_snapshot_references(face.cast_conditions.len())
                        .map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                }
                for modifier in &face.cost_modifiers {
                    modifier
                        .validate()
                        .map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                    if let SpellCostModifier::CastCostGenericReduction { option, .. }
                    | SpellCostModifier::CastCostObjectGenericReduction { option, .. } = modifier
                    {
                        validate_cast_cost_option(&face.cast_cost_groups, option).map_err(
                            |reason| RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            },
                        )?;
                    }
                }
                if let Some(condition) = &face.instant_speed_cast_cost {
                    if !condition.expected_selected {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason:
                                "instant-speed cast-cost permission must require a selected option"
                                    .into(),
                        });
                    }
                    validate_cast_cost_condition(&face.cast_cost_groups, condition).map_err(
                        |reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        },
                    )?;
                }
                // `custom_effect` remains a recognized legacy RON field so old/imported data
                // receives an actionable error instead of being silently treated as a no-op.
                // It has no admitted runtime owner: reject it before this definition enters the
                // registry and before any engine can put it on the stack.
                if let Some(key) = &face.custom_effect {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: format!(
                            "custom_effect `{key}` is unsupported; use typed spell_program, modal_spell, or spell_effect data"
                        ),
                    });
                }

                // One supported resolution owner per face (CR 608).
                let resolution_owners = usize::from(!face.spell_effect.is_empty())
                    + usize::from(face.modal_spell.is_some())
                    + usize::from(face.spell_program.is_some());
                if resolution_owners > 1 {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "face has more than one of spell_effect, spell_program, and \
                                 modal_spell (one resolution owner allowed)"
                            .into(),
                    });
                }
                if let Some(program) = &face.spell_program {
                    if !face.is_instant && !face.is_sorcery {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "spell_program requires an instant or sorcery face".into(),
                        });
                    }
                    validate_spell_program_cast_snapshot_references(
                        program,
                        face.cast_conditions.len(),
                    )
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: format!("spell_program: {reason}"),
                    })?;
                    let owner = ProgramOwnerId::face(card.id.clone(), face.face_id.clone());
                    let cast_payment_profile = if face.modal_spell.is_none()
                        && matches!(
                            face.additional_costs.as_slice(),
                            [AdditionalCost::DiscardCard]
                        )
                        && face.cast_cost_groups.is_empty()
                        && face.prototype.is_none()
                        && face.flashback_cost.is_none()
                        && face.harmonize_cost.is_none()
                        && face.mayhem_cost.is_none()
                        && face.warp_cost.is_none()
                        && face.sneak_cost.is_none()
                        && face.alternative_cost.is_none()
                        && !face.retrace
                        && face.disguise_cost.is_none()
                        && face.instant_speed_cast_cost.is_none()
                        && face.cost_modifiers.is_empty()
                    {
                        Some(ProgramCastPaymentProfile::MandatorySingleDiscard)
                    } else {
                        None
                    };
                    let compiled = CompiledProgram::compile_with_targeting_cast_cost_groups_and_payment_profile(
                        owner.clone(),
                        EffectContext::Spell,
                        program,
                        face.targeting.as_ref(),
                        &face.cast_cost_groups,
                        cast_payment_profile,
                    )
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: format!("spell_program: {reason}"),
                    })?;
                    TargetSchema::compile_program(&compiled, face.targeting.as_ref()).map_err(
                        |reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: format!("spell_program target schema: {reason}"),
                        },
                    )?;
                    validate_compiled_program_admission(&compiled, &reg.tokens).map_err(
                        |reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: format!("spell_program: {reason}"),
                        },
                    )?;
                    compile_authored_program_children(
                        &mut reg,
                        &card.id,
                        &owner,
                        &compiled,
                        &face.cast_cost_groups,
                        "spell_program",
                    )?;
                    if reg.compiled_programs.insert(owner, compiled).is_some() {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "multiple programs resolve to the same exact owner".into(),
                        });
                    }
                }
                let payment_actions =
                    spell_payment_result_actions(&face.additional_costs, &face.cast_cost_groups);
                for effect in &face.spell_effect {
                    validate_effect_payment_results(&payment_actions, effect).map_err(
                        |reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        },
                    )?;
                    validate_effect_cast_cost_conditions(&face.cast_cost_groups, effect).map_err(
                        |reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        },
                    )?;
                    if effect.uses_defending_player_reference() {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "spell effects cannot reference a trigger's defending player"
                                .into(),
                        });
                    }
                    effect.validate_direct_spell_effect().map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        }
                    })?;
                }
                SpellEffectKind::validate_distribution_owner(
                    &face.spell_effect,
                    face.targeting.as_ref(),
                    face.is_instant || face.is_sorcery,
                )
                .map_err(|reason| RegistryError::InvalidCard {
                    id: card.id.clone(),
                    reason,
                })?;
                // Rules that depend on sibling effects (e.g. an amount read from another
                // effect's target) can only be checked over the whole list.
                SpellEffectKind::validate_list(&face.spell_effect).map_err(|reason| {
                    RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    }
                })?;
                if face.spell_program.is_none() {
                    TargetingDef::validate_optional(face.targeting.as_ref(), &face.spell_effect)
                        .map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                }
                if let Some(modal) = &face.modal_spell {
                    for mode in &modal.modes {
                        for effect in &mode.effects {
                            validate_effect_payment_results(&payment_actions, effect).map_err(
                                |reason| RegistryError::InvalidCard {
                                    id: card.id.clone(),
                                    reason,
                                },
                            )?;
                            validate_effect_cast_cost_conditions(&face.cast_cost_groups, effect)
                                .map_err(|reason| RegistryError::InvalidCard {
                                    id: card.id.clone(),
                                    reason,
                                })?;
                        }
                    }
                    modal.validate(EffectContext::Spell).map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        }
                    })?;
                }
                validate_linked_exile_return_producers(face).map_err(|reason| {
                    RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    }
                })?;
                validate_linked_exile_choice_producers(face).map_err(|reason| {
                    RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    }
                })?;
                // CR 113.6g is the stack-active exception to CR 604.2. Every other static ability
                // here requires a permanent source on the battlefield; an instant/sorcery anthem,
                // for example, belongs in `spell_effect` as a one-shot `PumpAll`.
                if (face.is_instant || face.is_sorcery)
                    && face.static_abilities.iter().any(|ability| {
                        !matches!(
                            ability.definition,
                            StaticAbilityDef::SpellCannotBeCountered
                                | StaticAbilityDef::SpellCannotBeCopied
                                | StaticAbilityDef::Madness { .. }
                        )
                    })
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "only stack-active or madness static abilities are valid on instant/sorcery"
                            .into(),
                    });
                }
                let spell_aura_attach_count = face
                    .spell_effect
                    .iter()
                    .filter(|effect| matches!(effect, SpellEffectKind::AuraAttach { .. }))
                    .count();
                let nonspell_aura_attach = face
                    .activated_abilities
                    .iter()
                    .flat_map(|ability| &ability.effect)
                    .chain(
                        face.triggered_abilities
                            .iter()
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.activated_abilities)
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.triggered_abilities)
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(
                        face.modal_spell
                            .iter()
                            .flat_map(|modal| &modal.modes)
                            .flat_map(|mode| &mode.effects),
                    )
                    .any(|effect| matches!(effect, SpellEffectKind::AuraAttach { .. }));
                if face.is_aura && (spell_aura_attach_count != 1 || nonspell_aura_attach) {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "an Aura face requires exactly one AuraAttach in spell_effect"
                            .into(),
                    });
                }
                if !face.is_aura && (spell_aura_attach_count != 0 || nonspell_aura_attach) {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "AuraAttach is only valid on an Aura face".into(),
                    });
                }
                let uses_attach_source = face
                    .activated_abilities
                    .iter()
                    .flat_map(|ability| &ability.effect)
                    .chain(
                        face.triggered_abilities
                            .iter()
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.activated_abilities)
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.triggered_abilities)
                            .flat_map(|ability| &ability.effect),
                    )
                    .any(|effect| matches!(effect, SpellEffectKind::AttachSource { .. }));
                if uses_attach_source
                    && !face.types.iter().any(|card_type| card_type == "Equipment")
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "AttachSource requires an Equipment source".into(),
                    });
                }
                let can_reference_attached_object = face_can_reference_attached_object(face);
                let can_reference_attached_player = face_can_reference_attached_player(face);
                let uses_attached_object = face
                    .activated_abilities
                    .iter()
                    .flat_map(|ability| &ability.effect)
                    .chain(
                        face.triggered_abilities
                            .iter()
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.activated_abilities)
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.triggered_abilities)
                            .flat_map(|ability| &ability.effect),
                    )
                    .any(SpellEffectKind::uses_attached_object_subject)
                    || face
                        .activated_abilities
                        .iter()
                        .chain(
                            face.class_level_bars
                                .iter()
                                .flat_map(|bar| &bar.activated_abilities),
                        )
                        .flat_map(|ability| &ability.conditions)
                        .chain(
                            face.triggered_abilities
                                .iter()
                                .chain(
                                    face.class_level_bars
                                        .iter()
                                        .flat_map(|bar| &bar.triggered_abilities),
                                )
                                .filter_map(|ability| ability.intervening_if.as_ref()),
                        )
                        .any(GameCondition::reads_attached_object_counters);
                if uses_attached_object && !can_reference_attached_object {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "AttachedObject requires an Aura enchanting an object or an Equipment source"
                            .into(),
                    });
                }
                validate_static_abilities(&card, face)?;
                validate_scoped_grant_tokens(face, &reg.tokens).map_err(|reason| {
                    RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    }
                })?;
                validate_saga_face(&card, face)?;
                for ability in face.triggered_abilities.iter().chain(
                    face.class_level_bars
                        .iter()
                        .flat_map(|bar| &bar.triggered_abilities),
                ) {
                    if ability.trigger.is_delayed_only() {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "delayed trigger conditions require CreateDelayedTrigger"
                                .into(),
                        });
                    }
                    if ability.trigger == TriggerCondition::InherentSpeed {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: crate::speed::INHERENT_SPEED_IS_RULES_OWNED.into(),
                        });
                    }
                    ability
                        .trigger
                        .validate()
                        .and_then(|()| ability.validate_trigger_limit())
                        .map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                    match &ability.trigger {
                        TriggerCondition::WheneverAttachedObjectAttacks
                        | TriggerCondition::WheneverAttachedObjectBecomesTapped
                        | TriggerCondition::WheneverAttachedObjectDies
                        | TriggerCondition::WheneverAttachedObjectDealsCombatDamageToPlayer
                        | TriggerCondition::WheneverAttachedObjectIsDealtDamage
                            if !can_reference_attached_object =>
                        {
                            return Err(RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason: "attached-object trigger requires an object-attaching Aura or Equipment source"
                                    .into(),
                            });
                        }
                        TriggerCondition::WheneverAttachedPlayerIsAttacked
                            if !can_reference_attached_player =>
                        {
                            return Err(RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason: "attached-player trigger requires a player-attaching Aura source"
                                    .into(),
                            });
                        }
                        _ => {}
                    }
                    if ability
                        .effect
                        .iter()
                        .any(SpellEffectKind::uses_trigger_object_reference)
                        && !ability.trigger.supplies_trigger_object()
                    {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "trigger-object effect requires a trigger that supplies an observed object"
                                .into(),
                        });
                    }
                    if ability
                        .effect
                        .iter()
                        .any(SpellEffectKind::uses_defending_player_reference)
                        && !ability.trigger.supplies_defending_player()
                    {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "defending-player target requires an attack trigger that supplies a defender"
                                .into(),
                        });
                    }
                    if let Some(condition) = ability.intervening_if.as_ref() {
                        condition.validate_trigger_condition().map_err(|reason| {
                            RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            }
                        })?;
                        if condition.requires_observed_object_context()
                            && !ability.trigger.observes_permanent_entry()
                        {
                            return Err(RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason:
                                    "event-observed condition requires a permanent-entry observer"
                                        .into(),
                            });
                        }
                    }
                }
                // An ability's effect list gets the same two checks a spell's does: each effect
                // against its context, then the list as a whole (CR 608.2 — the effects resolve
                // together, so a cross-effect requirement like `LoseLife(TargetManaValue)` must
                // find its object-targeting sibling inside this one ability).
                for ability in face_activated_abilities(face) {
                    ability
                        .validate_shape()
                        .map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                    let allowed = ability_cost_result_actions(&ability.costs);
                    for effect in &ability.effect {
                        validate_effect_payment_results(&allowed, effect).map_err(|reason| {
                            RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            }
                        })?;
                    }
                }
                for ability in face_triggered_abilities(face) {
                    for effect in &ability.effect {
                        validate_effect_payment_results(&[], effect).map_err(|reason| {
                            RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            }
                        })?;
                    }
                }
                let alternative_costs = face
                    .alternative_cost
                    .iter()
                    .flat_map(|alternative| &alternative.costs);
                for cost in face.additional_costs.iter().chain(alternative_costs) {
                    if matches!(cost, AdditionalCost::Blight { count: 0 }) {
                        return Err(RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason: "additional tap or Blight cost requires a positive count"
                                .into(),
                        });
                    }
                    if let AdditionalCost::TapPermanents {
                        constraint, filter, ..
                    } = cost
                    {
                        constraint
                            .validate_for(ObjectContributionKind::CurrentPower, "additional tap")
                            .map_err(|reason| RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            })?;
                        filter
                            .validate_characteristic_constraints()
                            .map_err(|reason| RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            })?;
                    }
                    if let AdditionalCost::ExileHandCard { filter } = cost {
                        filter
                            .validate()
                            .map_err(|reason| RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            })?;
                    }
                    if let AdditionalCost::ExileGraveyardCards {
                        constraint, filter, ..
                    } = cost
                    {
                        constraint
                            .validate_graveyard_exile()
                            .and_then(|_| {
                                // The default filter reads "cards": any card may pay.
                                if filter == &ZoneCardFilter::default() {
                                    Ok(())
                                } else {
                                    filter.validate()
                                }
                            })
                            .map_err(|reason| RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            })?;
                    }
                    if let AdditionalCost::SacrificePermanent { filter }
                    | AdditionalCost::TapPermanents { filter, .. } = cost
                    {
                        filter
                            .validate_characteristic_constraints()
                            .map_err(|reason| RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            })?;
                        if !filter.all_terminal_filters_match(|leaf| {
                            matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                                && leaf.controller == TargetController::You
                                && leaf.excluded_objects.is_empty()
                        }) {
                            return Err(RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason: "additional selected-permanent cost filter requires Creature or AnyPermanent, controller: You, and may include its source".into(),
                            });
                        }
                    }
                }
                let announced_x_options = face
                    .cast_cost_groups
                    .iter()
                    .flat_map(|group| &group.options)
                    .filter(|option| option.announces_x())
                    .count();
                if announced_x_options + usize::from(face.mana_cost.has_x()) > 1 {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: "a spell announces at most one X".into(),
                    });
                }
                for group in &face.cast_cost_groups {
                    group
                        .validate()
                        .map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                }
                for (effects, direct_activated, trigger) in face
                    .activated_abilities
                    .iter()
                    .map(|a| (&a.effect, true, None))
                    .chain(
                        face.triggered_abilities
                            .iter()
                            .map(|t| (&t.effect, false, Some(t))),
                    )
                    .chain(face.class_level_bars.iter().flat_map(|bar| {
                        std::iter::once((&bar.level_ability.effect, false, None))
                            .chain(
                                bar.activated_abilities
                                    .iter()
                                    .map(|a| (&a.effect, true, None)),
                            )
                            .chain(
                                bar.triggered_abilities
                                    .iter()
                                    .map(|t| (&t.effect, false, Some(t))),
                            )
                    }))
                {
                    for effect in effects {
                        let validation = if direct_activated {
                            effect.validate_direct_activated_legacy_effect()
                        } else if let Some(trigger) = trigger {
                            trigger.validate_effect(effect)
                        } else {
                            effect.validate(EffectContext::Ability)
                        };
                        validation.map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                    }
                    SpellEffectKind::validate_list(effects).map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        }
                    })?;
                }
                // Activated groups were checked by validate_shape, including CR 602.3 chooser
                // authority. Triggers retain the ordinary controller-owned target contract.
                for ability in face.triggered_abilities.iter().chain(
                    face.class_level_bars
                        .iter()
                        .flat_map(|bar| bar.triggered_abilities.iter()),
                ) {
                    if ability.program.is_some() {
                        continue;
                    }
                    TargetingDef::validate_optional(ability.targeting.as_ref(), &ability.effect)
                        .map_err(|reason| RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        })?;
                }
                // Every CreateTokens effect must name a loaded token (an uncreatable id is a bug).
                let all_effects = face
                    .spell_effect
                    .iter()
                    .chain(face.activated_abilities.iter().flat_map(|a| &a.effect))
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.activated_abilities)
                            .flat_map(|ability| &ability.effect),
                    )
                    .chain(face.triggered_abilities.iter().flat_map(|t| &t.effect))
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.triggered_abilities)
                            .flat_map(|ability| &ability.effect),
                    );
                // CR 701.27a: only double-faced permanents transform.
                if !matches!(card.layout, Layout::Transform | Layout::ModalDfc)
                    && face_triggered_abilities(face).any(|ability| {
                        ability.trigger == TriggerCondition::WhenSelfTransformsIntoThisFace
                    })
                {
                    return Err(RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason: format!(
                            "WhenSelfTransformsIntoThisFace is incompatible with {:?} layout",
                            card.layout
                        ),
                    });
                }
                let validate_face_change = |effect: &SpellEffectKind| {
                    let SpellEffectKind::ChangeSourceFace { action } = effect else {
                        return Ok(());
                    };
                    let valid_layout = match action {
                        FaceChangeAction::Transform => {
                            matches!(card.layout, Layout::Transform | Layout::ModalDfc)
                        }
                        FaceChangeAction::Flip => card.layout == Layout::Flip,
                    };
                    if valid_layout {
                        Ok(())
                    } else {
                        Err(format!(
                            "ChangeSourceFace({action:?}) is incompatible with {:?} layout",
                            card.layout
                        ))
                    }
                };
                for program in face_triggered_abilities(face)
                    .filter_map(|ability| ability.program.as_ref())
                    .chain(
                        face_activated_abilities(face)
                            .filter_map(|ability| ability.program.as_ref()),
                    )
                {
                    visit_authored_program_effects(&program.body, &mut |effect| {
                        validate_face_change(effect)
                    })
                    .map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                }
                for effect in all_effects {
                    validate_face_change(effect).map_err(|reason| RegistryError::InvalidCard {
                        id: card.id.clone(),
                        reason,
                    })?;
                    validate_created_tokens(effect, &reg.tokens).map_err(|reason| {
                        RegistryError::InvalidCard {
                            id: card.id.clone(),
                            reason,
                        }
                    })?;
                }
                for modal in face
                    .modal_spell
                    .iter()
                    .chain(
                        face.triggered_abilities
                            .iter()
                            .filter_map(|ability| ability.modal.as_ref()),
                    )
                    .chain(
                        face.class_level_bars
                            .iter()
                            .flat_map(|bar| &bar.triggered_abilities)
                            .filter_map(|ability| ability.modal.as_ref()),
                    )
                {
                    for effect in modal.modes.iter().flat_map(|mode| &mode.effects) {
                        validate_created_tokens(effect, &reg.tokens).map_err(|reason| {
                            RegistryError::InvalidCard {
                                id: card.id.clone(),
                                reason,
                            }
                        })?;
                    }
                }
            }
            let id = card.id.clone();
            // Only physical-card aliases belong in deck admission. Inset spell names may
            // collide with separately printed cards and must not claim those cards' support.
            for name in card.deck_input_names() {
                if reg
                    .by_name
                    .insert(normalize_name(name), id.clone())
                    .is_some()
                {
                    return Err(RegistryError::InvalidCard {
                        id,
                        reason: format!("duplicate name '{name}'"),
                    });
                }
            }
            for face in card.faces_iter() {
                compile_authored_face_programs(&mut reg, &card, face)?;
            }
            if reg.by_id.insert(id.clone(), card).is_some() {
                return Err(RegistryError::InvalidCard {
                    id,
                    reason: "duplicate id".into(),
                });
            }
        }
        Ok(reg)
    }

    /// Look up a definition by id. Falls back to the token namespace so the engine queries a
    /// token object's characteristics (types, P/T, keywords, colors) the same way as a card.
    pub fn get(&self, id: &str) -> Option<&CardDefinition> {
        self.by_id.get(id).or_else(|| self.tokens.get(id))
    }

    /// True if `id` names a token (created by an effect), not a deck card.
    pub fn is_token(&self, id: &str) -> bool {
        self.tokens.contains_key(id)
    }

    /// Resolves an Oracle card name (trimmed, case-insensitive) to a card id.
    /// This is the only supported name->id path; deck lists cross IPC as names.
    pub fn id_for_name(&self, name: &str) -> Option<&str> {
        self.by_name.get(&normalize_name(name)).map(String::as_str)
    }

    /// Iterate over every loaded card definition (order is unspecified).
    pub fn definitions(&self) -> impl Iterator<Item = &CardDefinition> {
        self.by_id.values()
    }

    pub fn presentation_face(
        &self,
        card_id: &str,
        face_id: &str,
    ) -> Option<&PresentationFaceMetadata> {
        self.presentation_faces
            .get(&(card_id.to_string(), face_id.to_string()))
    }

    /// Refresh-resolved `[start, end)` scalar offsets for one fragment selector on one face.
    pub fn presentation_fragment(
        &self,
        card_id: &str,
        face_id: &str,
        line: u16,
        part: OracleFragmentPart,
    ) -> Option<(u32, u32)> {
        self.presentation_fragments
            .get(&(card_id.to_string(), face_id.to_string(), line, part))
            .copied()
    }

    /// Compatibility lookup for an exact face-owned program.
    ///
    /// This preserves the original public API while delegating to the typed owner key. It does
    /// not fall back if the exact face is absent.
    pub fn compiled_program(&self, card_id: &str, face_id: &str) -> Option<&CompiledProgram> {
        let face_id = crate::CardFaceId::new(face_id.to_owned()).ok()?;
        self.compiled_program_for_owner(&ProgramOwnerId::face(card_id.to_owned(), face_id))
    }

    /// Immutable, startup-compiled program for one exact authored owner.
    ///
    /// Face, face-mode, ability, and ability-mode owners remain distinct exact lookup keys; this
    /// method never falls back to a parent owner or sibling mode.
    pub fn compiled_program_for_owner(&self, owner: &ProgramOwnerId) -> Option<&CompiledProgram> {
        self.compiled_programs.get(owner)
    }

    /// Attach the embedded corpus's external-presentation compatibility metadata.
    /// Metadata is descriptive only; it does not participate in rules resolution.
    pub fn with_presentation_faces(
        mut self,
        faces: impl IntoIterator<Item = ((String, String), PresentationFaceMetadata)>,
    ) -> Self {
        self.presentation_faces.extend(faces);
        self
    }

    /// Attach the embedded corpus's generated fragment offsets. Descriptive only.
    pub fn with_presentation_fragments(
        mut self,
        fragments: impl IntoIterator<Item = (PresentationFragmentKey, (u32, u32))>,
    ) -> Self {
        self.presentation_fragments.extend(fragments);
        self
    }
}

#[cfg(test)]
mod tidebinder_program_owner_tests {
    use super::*;
    use crate::primitives::{InstructionKind, ProgramResultCondition, ProgramTargetRole};

    const TIDEBINDER_RON: &str =
        include_str!("../../tricerules-cards/data/tishanas_tidebinder.ron");

    fn tidebinder_owner() -> ProgramOwnerId {
        ProgramOwnerId::ability(AbilityDefinitionId {
            card_id: "tishanas_tidebinder".into(),
            face_id: crate::CardFaceId::new("tishanas_tidebinder").unwrap(),
            ability_path: vec![crate::AbilityId::new("triggered_01").unwrap()],
        })
    }

    fn assert_tidebinder_owner_shape(card: &CardDefinition) -> Result<(), &'static str> {
        if card.id != "tishanas_tidebinder" {
            return Err("card identity");
        }
        let [face] = card.faces.as_slice() else {
            return Err("single printed face");
        };
        if face.face_id.as_str() != "tishanas_tidebinder" {
            return Err("face identity");
        }
        let [ability] = face.triggered_abilities.as_slice() else {
            return Err("single printed trigger");
        };
        if ability.ability_id.as_str() != "triggered_01"
            || ability.trigger != TriggerCondition::WhenSelfEntersBattlefield
            || !ability.effect.is_empty()
        {
            return Err("printed trigger owner and empty legacy effect list");
        }
        let Some(program) = ability.program.as_ref() else {
            return Err("authored Program");
        };
        let Some(targeting) = ability.targeting.as_ref() else {
            return Err("explicit target group");
        };
        let [group] = targeting.groups.as_slice() else {
            return Err("one target group");
        };
        if group.min != 0 || group.max != 1 || !group.effect_indices.is_empty() {
            return Err("optional-single group with no legacy effect indices");
        }
        let [binding] = program.target_bindings.as_slice() else {
            return Err("one target binding");
        };
        if binding.role != ProgramTargetRole::StackAbility || binding.target_group_index != 0 {
            return Err("StackAbility binding in group zero");
        }
        let [counter, condition] = program.body.steps.as_slice() else {
            return Err("counter followed by source-result condition");
        };
        let [receipt] = counter.bind.as_slice() else {
            return Err("single optional counter receipt");
        };
        if counter.id != binding.instruction_id
            || counter.input.is_some()
            || !matches!(
                &counter.kind,
                InstructionKind::Perform(effect)
                    if matches!(effect.as_ref(), SpellEffectKind::CounterTargetAbility)
            )
        {
            return Err("bound CounterTargetAbility first");
        }
        let InstructionKind::IfResult {
            condition: ProgramResultCondition::CounteredAbilitySourceMatches { result },
            yes,
            no,
        } = &condition.kind
        else {
            return Err("exact source-result condition second");
        };
        if result != receipt || condition.input.is_some() || !condition.bind.is_empty() {
            return Err("source-result condition consumes counter receipt");
        }
        let [remove] = yes.steps.as_slice() else {
            return Err("one true-branch ability-removal operation");
        };
        if !yes.yields.is_empty()
            || !no.steps.is_empty()
            || !no.yields.is_empty()
            || remove.input.as_deref() != Some(receipt.as_str())
            || !remove.bind.is_empty()
            || !matches!(
                &remove.kind,
                InstructionKind::Perform(effect)
                    if matches!(
                        effect.as_ref(),
                        SpellEffectKind::RemoveAllAbilities {
                            subject: crate::primitives::EffectSubject::PreviousEffectObject,
                            duration: crate::primitives::ResolvingEffectDuration::WhileSourceOnBattlefield,
                        }
                    )
            )
            || !program.body.yields.is_empty()
        {
            return Err("typed source input to the exact RemoveAllAbilities operation");
        }
        Ok(())
    }

    #[test]
    fn registered_tidebinder_has_the_complete_printed_typed_program_shape() {
        let registry = CardRegistry::from_chunks_and_tokens(&[TIDEBINDER_RON], &[])
            .expect("the actual Tidebinder RON compiles under generic operation contracts");
        let card = registry
            .get("tishanas_tidebinder")
            .expect("the exact card loads");
        assert_tidebinder_owner_shape(card)
            .expect("the actual card data retains its full printed counter-and-disable sequence");
        let compiled = registry
            .compiled_program_for_owner(&tidebinder_owner())
            .expect("the exact triggered ability owner has a compiled Program");
        assert_eq!(compiled.slots.len(), 1);
    }

    #[test]
    fn tidebinder_owner_conformance_rejects_a_legacy_target_group() {
        let registry = CardRegistry::from_chunks_and_tokens(&[TIDEBINDER_RON], &[])
            .expect("the authored fixture itself is valid");
        let mut card = registry
            .get("tishanas_tidebinder")
            .expect("the exact card loads")
            .clone();
        card.faces[0].triggered_abilities[0]
            .targeting
            .as_mut()
            .expect("printed trigger targeting")
            .groups[0]
            .effect_indices
            .push(0);
        assert_eq!(
            assert_tidebinder_owner_shape(&card)
                .expect_err("owner conformance rejects legacy target-group ownership"),
            "optional-single group with no legacy effect indices"
        );
    }
}

#[cfg(test)]
mod scoped_grant_linked_exile_validation_tests {
    use super::*;

    fn scoped_grant_face(children: &str) -> CardFace {
        let ron = format!(
            r#"(id: "grant_probe", name: "Grant Probe", face_id: "grant_probe",
                types: ["Artifact"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: GrantActivatedAbilityToPermanents(
                        filter: (kind: AnyPermanent), activated_abilities: [{children}],
                    ))])"#
        );
        let raw: RawCardDefinition = RON_OPTS
            .from_str(&ron)
            .expect("scoped grant fixture parses");
        let card = raw
            .into_definition()
            .expect("scoped grant fixture converts to a card definition");
        card.faces
            .into_iter()
            .next()
            .expect("normal card has one face")
    }

    fn child(ability_id: &str, effect: &str) -> String {
        format!(
            r#"(ability_id: "{ability_id}", presentation: Fallback, costs: [], effect: [{effect}])"#
        )
    }

    #[test]
    fn linked_exile_walker_visits_behold_and_nested_trigger_modes_once() {
        let consumer = r#"ReturnLinkedExiledCards(
            producer_ability_id: "producer_01", linked_exile_id: "linked_01",
            filter: (card_type: Creature),
        )"#;
        let behold = format!(
            r#"MayBehold(choice_id: "behold_01", criterion: (required_subtype: "Elf"),
                if_beheld: [{consumer}])"#
        );
        let behold_only = scoped_grant_face(&child("consumer_01", &behold));
        let error = validate_linked_exile_pairs(&behold_only)
            .expect_err("the visitor counts a consumer nested in MayBehold");
        assert!(
            error.contains("exactly one producer and one consumer"),
            "{error}"
        );

        let nested_mode = format!(
            r#"GrantTriggeredAbility(subject: Source, ability: (
                ability_id: "nested_01", presentation: Fallback,
                trigger: WhenSelfEntersBattlefield,
                modal: Some((min_modes: 1, max_modes: 1, modes: [
                    (mode_id: "mode_01", presentation: Fallback, effects: [{consumer}]),
                    (mode_id: "mode_02", presentation: Fallback, effects: [GainLife(amount: 1)]),
                ])),
            ))"#
        );
        let nested_mode_only = scoped_grant_face(&child("outer_01", &nested_mode));
        let error = validate_linked_exile_pairs(&nested_mode_only)
            .expect_err("the visitor counts a consumer in a nested triggered mode");
        assert!(
            error.contains("exactly one producer and one consumer"),
            "{error}"
        );

        let producer = child(
            "producer_01",
            r#"MoveGraveyardCards(filter: (owner: AnyPlayer), destination: Exile,
                linked_exile_id: "linked_01")"#,
        );
        let second_consumer = child("consumer_01", &behold);
        let matching_pair = scoped_grant_face(&format!("{producer}, {second_consumer}"));
        validate_linked_exile_pairs(&matching_pair)
            .expect("the scoped grant visitor counts the exact producer and wrapped consumer once");
    }
}

#[cfg(test)]
mod kaya_intangible_schema_tests {
    use super::*;

    const DIRECT_LEGACY_EFFECTS: &str = r#"
        (id: "schema_probe", name: "Schema Probe", face_id: "schema_probe",
         types: ["Planeswalker"], loyalty: Some(4),
         activated_abilities: [
           (ability_id: "minus_03", presentation: Fallback, costs: [Loyalty(-3)],
            effect: [ExileTargetAndCopyUnlessAura(
              subject: Chosen((kind: AnyPermanent, permanent_types: [Creature, Enchantment]))
            )],
            targeting: Some((groups: [(min: 1, max: 1,
              prompt: "Choose target creature or enchantment", effect_indices: [0])]))),
           (ability_id: "zero", presentation: Fallback, costs: [Loyalty(0)],
            effect: [Draw(who: Controller, count: 2), EachOpponentMayScry(count: 1)]),
           (ability_id: "plus_01", presentation: Fallback, costs: [Loyalty(1)],
            effect: [CreateTokenCopies(count: 1, source: Source,
              copy_exception: Some((colors: Some([White]), power: Some(1), toughness: Some(1),
                added_card_types: [Creature],
                creature_subtypes: Some((mode: Add, subtypes: ["Spirit"])),
                added_keywords: [Flying])))]),
           (ability_id: "plus_02", presentation: Fallback, costs: [Loyalty(1)],
            effect: [CreateTokenCopies(count: 1, source: Source,
              copy_exception: Some((colors: Some([Black]), power: Some(4), toughness: Some(4),
                creature_subtypes: Some((mode: Replace, subtypes: ["Zombie"])))))]),
         ])
    "#;

    #[test]
    fn direct_legacy_ability_effects_accept_the_kaya_and_scarab_god_shapes() {
        let result = CardRegistry::from_chunks_and_tokens(&[DIRECT_LEGACY_EFFECTS], &[]);
        assert!(
            result.is_ok(),
            "the direct legacy ability schema should validate both copy exception shapes and both Kaya leaves: {:?}",
            result.err()
        );
    }

    fn registry_for(ron: &str) -> Result<CardRegistry, RegistryError> {
        CardRegistry::from_chunks_and_tokens(&[ron], &[])
    }

    fn rejection_debug(ron: &str) -> String {
        match registry_for(ron) {
            Err(error) => format!("{error:?}"),
            Ok(_) => panic!("schema fixture unexpectedly registered: {ron}"),
        }
    }

    fn direct_ability_card(effect: &str) -> String {
        format!(
            r#"(id: "frame_probe", name: "Frame Probe", face_id: "frame_probe", types: ["Artifact"],
              activated_abilities: [(ability_id: "ability_01", presentation: Fallback,
                costs: [Tap], effect: [{effect}])])"#
        )
    }

    #[test]
    fn unsupported_wrappers_programs_and_modal_frames_reject_kaya_schema_effects() {
        let wrapper = direct_ability_card(
            "Conditional(condition: ActivePlayer(players: Controller), effect: EachOpponentMayScry(count: 1))",
        );
        assert!(
            registry_for(&wrapper).is_err(),
            "effect wrappers are not admitted"
        );

        let program = r#"(id: "program_probe", name: "Program Probe", face_id: "program_probe", types: ["Artifact"],
          activated_abilities: [(ability_id: "ability_01", presentation: Fallback,
            costs: [Tap], effect: [], program: Some((body: (steps: [
              (id: "scry", bind: [], input: None,
                kind: Perform(EachOpponentMayScry(count: 1)))], yields: []),
              target_bindings: [])))])"#;
        assert!(rejection_debug(program).contains(
            "EachOpponentMayScry requires its direct ability opponent-choice continuation"
        ));

        let program_branch = r#"(id: "program_branch_probe", name: "Program Branch Probe", face_id: "program_branch_probe", types: ["Artifact"],
          activated_abilities: [(ability_id: "ability_01", presentation: Fallback,
            costs: [Tap], effect: [], program: Some((body: (steps: [
              (id: "branch", bind: [], input: None,
                kind: If(condition: ActivePlayer(players: Controller),
                  yes: (steps: [(id: "scry", bind: [], input: None,
                    kind: Perform(EachOpponentMayScry(count: 1)))], yields: []),
                  no: (steps: [], yields: [])))], yields: []),
              target_bindings: [])))])"#;
        assert!(rejection_debug(program_branch).contains(
            "EachOpponentMayScry requires its direct ability opponent-choice continuation"
        ));

        let modal_spell = r#"(id: "modal_spell_probe", name: "Modal Spell Probe", face_id: "modal_spell_probe", types: ["Sorcery"],
          modal_spell: Some((min_modes: 1, max_modes: 1, modes: [
            (mode_id: "mode_01", presentation: Fallback,
              effects: [EachOpponentMayScry(count: 1)])])))"#;
        assert!(
            registry_for(modal_spell).is_err(),
            "modal spell modes are deferred"
        );

        let modal_ability = r#"(id: "modal_ability_probe", name: "Modal Ability Probe", face_id: "modal_ability_probe", types: ["Artifact"],
          activated_abilities: [(ability_id: "ability_01", presentation: Fallback,
            costs: [Tap], effect: [], modal: Some((min_modes: 1, max_modes: 1, modes: [
              (mode_id: "mode_01", presentation: Fallback,
                effects: [CreateTokenCopies(count: 1, source: Source,
                  copy_exception: Some((colors: Some([White]), power: Some(1), toughness: Some(1),
                    added_card_types: [Creature],
                    creature_subtypes: Some((mode: Add, subtypes: ["Spirit"])),
                    added_keywords: [Flying])))])]))])"#;
        assert!(
            registry_for(modal_ability).is_err(),
            "activated modal frames are deferred"
        );
    }

    #[test]
    fn copy_exception_shape_and_exile_target_binding_fail_closed() {
        let invalid_copy_effect = "CreateTokenCopies(count: 1, source: Source, copy_exception: Some((colors: Some([White, White]), power: Some(1), toughness: Some(1), added_card_types: [Creature], creature_subtypes: Some((mode: Add, subtypes: [\"Spirit\"])), added_keywords: [Flying])))";
        let parsed_copy: SpellEffectKind = RON_OPTS
            .from_str(invalid_copy_effect)
            .expect("copy exception fixture parses");
        assert!(
            parsed_copy.validate(EffectContext::Ability).is_err(),
            "duplicate colors fail at effect validation: {parsed_copy:?}"
        );
        let invalid_copy = direct_ability_card(invalid_copy_effect);
        assert!(rejection_debug(&invalid_copy).contains("colors must be distinct"));

        let missing_target = direct_ability_card(
            "ExileTargetAndCopyUnlessAura(subject: Chosen((kind: AnyPermanent, permanent_types: [Creature, Enchantment])))",
        );
        assert!(rejection_debug(&missing_target).contains("explicit singleton target group"));

        let wrong_target = r#"(id: "wrong_target_probe", name: "Wrong Target Probe", face_id: "wrong_target_probe", types: ["Artifact"],
          activated_abilities: [(ability_id: "ability_01", presentation: Fallback, costs: [Tap],
            effect: [ExileTargetAndCopyUnlessAura(subject: Chosen((kind: Creature)))],
            targeting: Some((groups: [(min: 1, max: 1,
              prompt: "Choose target creature", effect_indices: [0])])))])"#;
        assert!(rejection_debug(wrong_target).contains("Creature-or-Enchantment target filter"));

        let ambiguous_target = r#"(id: "ambiguous_target_probe", name: "Ambiguous Target Probe", face_id: "ambiguous_target_probe", types: ["Artifact"],
          activated_abilities: [(ability_id: "ability_01", presentation: Fallback, costs: [Tap],
            effect: [ExileTargetAndCopyUnlessAura(subject: Chosen((kind: AnyPermanent,
              permanent_types: [Creature, Enchantment])))],
            targeting: Some((groups: [
              (min: 1, max: 1, prompt: "Choose target", effect_indices: [0]),
              (min: 1, max: 1, prompt: "Choose target", effect_indices: [0])])) )])"#;
        assert!(rejection_debug(ambiguous_target).contains("exactly one target group"));
    }
}

#[cfg(test)]
mod delayed_trigger_this_turn_profile_tests {
    use super::*;

    fn registry_for(ron: &str) -> Result<CardRegistry, RegistryError> {
        CardRegistry::from_chunks_and_tokens(&[ron], &[])
    }

    fn rejection_debug(ron: &str) -> String {
        format!(
            "{:?}",
            registry_for(ron).expect_err("fixture should be rejected")
        )
    }

    fn profile_effect(trigger: &str, body: &str) -> String {
        format!(
            r#"CreateRepeatingDelayedTrigger(ability: (
                ability_id: "observer_01", presentation: Fallback,
                trigger: {trigger}, effect: [{body}]))"#
        )
    }

    fn grouped_combat_trigger() -> &'static str {
        "WheneverCreatureDealsCombatDamageToPlayer(source_controller: Controller, damaged_player: AnyPlayer, cardinality: OneOrMorePerDamagedPlayer)"
    }

    fn draw_then_discard_body() -> &'static str {
        "Draw(who: Controller, count: 1), Discard(who: Controller, quantity: Exact(1))"
    }

    fn direct_card(effect: &str) -> String {
        format!(
            r#"(id: "observer_profile_probe", name: "Observer Profile Probe",
                face_id: "observer_profile_probe", types: ["Planeswalker"], loyalty: Some(3),
                activated_abilities: [(ability_id: "plus_01", presentation: Fallback,
                    costs: [Loyalty(1)], effect: [{effect}])])"#
        )
    }

    fn assert_rejected_card(source: &str) {
        let _: RawCardDefinition = RON_OPTS
            .from_str(source)
            .expect("negative profile fixture parses before admission is checked");
        assert!(
            registry_for(source).is_err(),
            "profile bypass must be rejected: {source}"
        );
    }

    #[test]
    fn direct_activated_legacy_effect_accepts_grouped_combat_observer_profile() {
        let effect = profile_effect(grouped_combat_trigger(), draw_then_discard_body());
        let card = direct_card(&effect);
        let result = CardRegistry::from_chunks_and_tokens(&[&card], &[]);
        assert!(
            result.is_ok(),
            "the direct activated profile should validate with a captured grouped combat observer: {:?}",
            result.err()
        );
    }

    #[test]
    fn direct_activated_profile_is_closed_to_other_triggers_and_bodies() {
        let wrong_trigger = profile_effect(
            "WheneverCreatureDealsCombatDamageToPlayer(source_controller: Controller, damaged_player: AnyPlayer, cardinality: EachCreature)",
            draw_then_discard_body(),
        );
        let wrong_body = profile_effect(
            grouped_combat_trigger(),
            "Draw(who: Controller, count: 2), Discard(who: Controller, quantity: Exact(1))",
        );
        let optional_child = format!(
            "CreateRepeatingDelayedTrigger(ability: (ability_id: \"observer_01\", presentation: Fallback, trigger: {}, may: true, effect: [{}]))",
            grouped_combat_trigger(),
            draw_then_discard_body()
        );

        for effect in [wrong_trigger, wrong_body, optional_child] {
            let card = direct_card(&effect);
            assert_rejected_card(&card);
        }
    }

    #[test]
    fn profile_rejects_spell_trigger_program_wrapper_and_modal_bypasses() {
        let effect = profile_effect(grouped_combat_trigger(), draw_then_discard_body());
        let spell = format!(
            r#"(id: "observer_spell_probe", name: "Observer Spell Probe",
                face_id: "observer_spell_probe", types: ["Sorcery"], spell_effect: [{effect}])"#
        );
        let triggered = format!(
            r#"(id: "observer_trigger_probe", name: "Observer Trigger Probe",
                face_id: "observer_trigger_probe", types: ["Creature"], power: 1, toughness: 1,
                triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
                    trigger: WhenSelfEntersBattlefield, effect: [{effect}])])"#
        );
        let program = format!(
            r#"(id: "observer_program_probe", name: "Observer Program Probe",
                face_id: "observer_program_probe", types: ["Artifact"],
                activated_abilities: [(ability_id: "plus_01", presentation: Fallback,
                    costs: [Tap], effect: [], program: Some((body: (steps: [
                        (id: "observer", bind: [], input: None, kind: Perform({effect}))
                    ], yields: []), target_bindings: [])))])"#
        );
        let wrapped = direct_card(&format!(
            "Conditional(condition: ActivePlayer(players: Controller), effect: {effect})"
        ));
        let modal = format!(
            r#"(id: "observer_modal_probe", name: "Observer Modal Probe",
                face_id: "observer_modal_probe", types: ["Artifact"],
                activated_abilities: [(ability_id: "plus_01", presentation: Fallback,
                    costs: [Tap], effect: [], modal: Some((min_modes: 1, max_modes: 1,
                        modes: [(mode_id: "mode_01", presentation: Fallback, effects: [{effect}])])))] )"#
        );

        for source in [spell, triggered, program, wrapped, modal] {
            assert_rejected_card(&source);
        }
    }

    #[test]
    fn profile_child_ability_ids_are_validated_and_unique() {
        let effect = profile_effect(grouped_combat_trigger(), draw_then_discard_body());
        let duplicate = format!(
            r#"(id: "observer_duplicate_probe", name: "Observer Duplicate Probe",
                face_id: "observer_duplicate_probe", types: ["Planeswalker"], loyalty: Some(3),
                activated_abilities: [
                    (ability_id: "plus_01", presentation: Fallback, costs: [Loyalty(1)], effect: [{effect}]),
                    (ability_id: "plus_02", presentation: Fallback, costs: [Loyalty(1)], effect: [{effect}])
                ])"#
        );
        let collides_with_parent = effect.replace("observer_01", "plus_01");
        let collision = direct_card(&collides_with_parent);

        let _: RawCardDefinition = RON_OPTS
            .from_str(&duplicate)
            .expect("duplicate-child fixture parses before identity validation");
        assert!(
            rejection_debug(&duplicate).contains("duplicate direct delayed child ability id"),
            "duplicate child ids fail closed"
        );
        assert!(
            rejection_debug(&collision)
                .contains("conflicts with a face-local runtime ability owner"),
            "the child id cannot reuse its parent activation id: {}",
            rejection_debug(&collision)
        );
    }
}

#[cfg(test)]
mod watched_combat_draw_profile_tests {
    use super::*;

    const EFFECT: &str = r#"CreateWatchedCombatDamageDrawUntilNextTurn(
        target: (kind: Creature), ability: (
            ability_id: "delayed_01", presentation: Fallback,
            trigger: WheneverWatchedObjectDealsCombatDamage,
            effect: [Draw(who: Controller, count: 1)]))"#;

    fn direct(effect: &str) -> String {
        format!(
            r#"(id: "tamiyo_observer_probe", name: "Tamiyo Observer Probe", face_id: "tamiyo_observer_probe",
            types: ["Planeswalker"], loyalty: 4,
            activated_abilities: [(ability_id: "plus_01", presentation: Fallback, costs: [Loyalty(1)],
                effect: [{effect}], targeting: Some((groups: [(min: 0,max: 2,prompt: "Choose up to two creatures",effect_indices: [0])])) )])"#
        )
    }

    fn accepted(source: &str) -> bool {
        CardRegistry::from_chunks_and_tokens(&[source], &[]).is_ok()
    }

    fn assert_rejected(source: &str) {
        let _: RawCardDefinition = RON_OPTS
            .from_str(source)
            .expect("negative watched-profile fixture parses");
        assert!(
            !accepted(source),
            "closed watched profile rejects: {source}"
        );
    }

    #[test]
    fn tamiyo_watched_combat_draw_requires_its_bounded_target_group() {
        let card = direct(EFFECT);
        for wrong in [
            card.replace("max: 2", "max: 3"),
            card.replace("min: 0", "min: 1"),
        ] {
            let _: RawCardDefinition = RON_OPTS
                .from_str(&wrong)
                .expect("target-boundary fixture parses");
            assert!(
                !accepted(&wrong),
                "the specialized watch is exactly up to two targets"
            );
        }
    }

    #[test]
    fn tamiyo_watched_combat_draw_accepts_only_its_direct_activated_profile() {
        let card = direct(EFFECT);
        let parsed = CardRegistry::from_chunks_and_tokens(&[&card], &[]);
        assert!(
            parsed.is_ok(),
            "exact targeted repeating profile: {:?}",
            parsed.err()
        );
        for invalid in [
            EFFECT.replace("kind: Creature", "kind: AnyPermanent"),
            EFFECT.replace("count: 1", "count: 2"),
            EFFECT.replace("who: Controller", "who: EachOpponent"),
            EFFECT.replace(
                "WheneverWatchedObjectDealsCombatDamage",
                "WheneverSelfDealsCombatDamageToPlayer",
            ),
            EFFECT.replace(
                "trigger: WheneverWatchedObjectDealsCombatDamage,",
                "trigger: WheneverWatchedObjectDealsCombatDamage, may: true,",
            ),
            EFFECT.replace("effect: [Draw", "triggers_only_once: true, effect: [Draw"),
            format!("Conditional(condition: ActivePlayer(players: Controller), effect: {EFFECT})"),
        ] {
            assert_rejected(&direct(&invalid));
        }
        let spell = format!(
            r#"(id: "spell_probe", name: "Spell Probe", face_id: "spell_probe",types: ["Sorcery"],spell_effect: [{EFFECT}])"#
        );
        assert_rejected(&spell);
        let trigger = format!(
            r#"(id: "trigger_probe", name: "Trigger Probe",face_id: "trigger_probe",types: ["Creature"],power:1,toughness:1,
            triggered_abilities: [(ability_id:"triggered_01",presentation:Fallback,trigger:WhenSelfEntersBattlefield,effect:[{EFFECT}])])"#
        );
        assert_rejected(&trigger);
        let generic = r#"CreateDelayedTrigger(subject: Some(Chosen((kind:Creature))), ability: (
            ability_id:"delayed_01",presentation:Fallback,trigger:WheneverWatchedObjectDealsCombatDamage,
            effect:[Draw(count:1)]))"#;
        assert_rejected(&direct(generic));
        let printed = r#"(id:"printed_probe",name:"Printed Probe",face_id:"printed_probe",types:["Artifact"],
            triggered_abilities:[(ability_id:"triggered_01",presentation:Fallback,
                trigger:WheneverWatchedObjectDealsCombatDamage,effect:[Draw(count:1)])])"#;
        assert_rejected(printed);
    }

    #[test]
    fn tamiyo_watched_combat_draw_rejects_program_modal_and_child_identity_bypasses() {
        let program = direct(EFFECT).replace(
            &format!("effect: [{EFFECT}],"),
            &format!(r#"effect: [], program: Some((body: (steps:[(id:"watch",bind:[],input:None,kind:Perform({EFFECT}))],yields:[]),target_bindings:[])),"#));
        assert_rejected(&program);
        let modal = format!(
            r#"(id:"modal_probe",name:"Modal Probe",face_id:"modal_probe",types:["Artifact"],
            activated_abilities:[(ability_id:"ability_01",presentation:Fallback,costs:[Tap],effect:[],
                modal:Some((min_modes:1,max_modes:1,modes:[
                    (mode_id:"mode_01",presentation:Fallback,effects:[{EFFECT}]),
                    (mode_id:"mode_02",presentation:Fallback,effects:[Draw(count:1)])])))])"#
        );
        assert_rejected(&modal);
        assert_rejected(&direct(&EFFECT.replace("delayed_01", "plus_01")));
        let duplicate = direct(&format!("{EFFECT},{EFFECT}"))
            .replace("effect_indices: [0]", "effect_indices: [0,1]");
        assert_rejected(&duplicate);
    }
}

#[cfg(test)]
mod source_loyalty_permission_tests {
    use super::*;

    fn permission_card(activated_abilities: &str) -> String {
        format!(
            r#"(id: "source_loyalty_permission_probe", name: "Source Loyalty Permission Probe",
                face_id: "source_loyalty_permission_probe", types: ["Planeswalker"], loyalty: Some(3),
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: SourceLoyaltyAbilitiesAtInstantTiming)],
                {activated_abilities})"#
        )
    }

    #[test]
    fn serialized_unit_variant_is_recognized() {
        let definition: StaticAbilityDef = RON_OPTS
            .from_str("SourceLoyaltyAbilitiesAtInstantTiming")
            .expect("the serialized self-source timing definition is recognized");
        assert_eq!(
            format!("{definition:?}"),
            "SourceLoyaltyAbilitiesAtInstantTiming"
        );
    }

    #[test]
    fn permission_requires_an_authored_loyalty_ability_on_the_same_face() {
        let valid = permission_card(
            r#"activated_abilities: [(ability_id: "plus_01", presentation: Fallback,
                costs: [Loyalty(1)], effect: [GainLife(amount: 1)])]"#,
        );
        let _: RawCardDefinition = RON_OPTS
            .from_str(&valid)
            .expect("raw valid face parses before registry admission");
        CardRegistry::from_chunks_and_tokens(&[&valid], &[])
            .expect("a face with its own authored loyalty ability is a valid owner");

        for activated_abilities in [
            "",
            r#"activated_abilities: [(ability_id: "tap_01", presentation: Fallback,
                costs: [Tap], effect: [])]"#,
        ] {
            let unowned = permission_card(activated_abilities);
            let _: RawCardDefinition = RON_OPTS
                .from_str(&unowned)
                .expect("raw owner-negative face parses before registry admission");
            assert!(
                CardRegistry::from_chunks_and_tokens(&[&unowned], &[]).is_err(),
                "a face without its own authored loyalty-cost activation must be rejected"
            );
        }
    }
}

#[cfg(test)]
mod luxior_model_contract_tests {
    use super::*;

    const LUXIOR_MODEL_FIXTURE: &str = r#"(
        id: "luxior_model_fixture",
        name: "Luxior Model Fixture",
        face_id: "luxior_model_fixture",
        mana_cost: "{1}",
        types: ["Artifact", "Equipment"],
        supertypes: ["Legendary"],
        static_abilities: [
            (ability_id: "static_01", presentation: Fallback,
                definition: AttachedModifier(
                    count: Some(AttachedObjectCounterCount),
                    power_per_match: 1, toughness_per_match: 1)),
            (ability_id: "static_02", presentation: Fallback,
                definition: AttachedModifier(
                    add_types: (card_types: [Creature]), remove_planeswalker: true)),
        ],
        activated_abilities: [
            (ability_id: "activated_01", presentation: Fallback,
                costs: [Mana("{3}")],
                effect: [Equip(target: (kind: Creature, controller: You))]),
            (ability_id: "activated_02", presentation: Fallback,
                costs: [Mana("{1}")],
                effect: [EquipPlaneswalker(target:
                    (kind: AnyPermanent, controller: You, permanent_types: [Planeswalker]))]),
        ],
    )"#;

    fn raw_fixture() -> RawCardDefinition {
        RON_OPTS
            .from_str(LUXIOR_MODEL_FIXTURE)
            .expect("the approved isolated fixture parses as RawCardDefinition")
    }

    fn admit_raw(raw: &RawCardDefinition) -> Result<CardRegistry, String> {
        let serialized =
            ron::ser::to_string(raw).expect("typed fixture mutations remain serializable");
        CardRegistry::from_chunks_and_tokens(&[serialized.as_str()], &[])
            .map_err(|error| error.to_string())
    }

    fn expect_rejected(raw: &RawCardDefinition, case: &str) {
        let result = admit_raw(raw);
        assert!(result.is_err(), "registry accepted {case}");
    }

    fn activated<'a>(
        raw: &'a RawCardDefinition,
        ability_id: &str,
    ) -> &'a crate::ActivatedAbilityDef {
        raw.activated_abilities
            .iter()
            .find(|ability| ability.ability_id.as_str() == ability_id)
            .unwrap_or_else(|| panic!("fixture has activated ability {ability_id}"))
    }

    fn activated_mut<'a>(
        raw: &'a mut RawCardDefinition,
        ability_id: &str,
    ) -> &'a mut crate::ActivatedAbilityDef {
        raw.activated_abilities
            .iter_mut()
            .find(|ability| ability.ability_id.as_str() == ability_id)
            .unwrap_or_else(|| panic!("fixture has activated ability {ability_id}"))
    }

    fn static_definition_mut<'a>(
        raw: &'a mut RawCardDefinition,
        ability_id: &str,
    ) -> &'a mut StaticAbilityDef {
        &mut raw
            .static_abilities
            .iter_mut()
            .find(|ability| ability.ability_id.as_str() == ability_id)
            .unwrap_or_else(|| panic!("fixture has static ability {ability_id}"))
            .definition
    }

    fn equip_planeswalker_effect(raw: &RawCardDefinition) -> SpellEffectKind {
        activated(raw, "activated_02").effect[0].clone()
    }

    fn mutate_planeswalker_target(
        raw: &mut RawCardDefinition,
        update: impl FnOnce(&mut ObjectFilter),
    ) {
        let effect = activated_mut(raw, "activated_02")
            .effect
            .iter_mut()
            .find_map(|effect| match effect {
                SpellEffectKind::EquipPlaneswalker { target } => Some(target),
                _ => None,
            })
            .expect("the direct EquipPlaneswalker effect is present");
        update(effect);
    }

    fn target_group(
        chooser: crate::primitives::TargetChooser,
        min: u32,
        max: u32,
        effect_indices: Vec<u32>,
    ) -> crate::primitives::TargetGroupDef {
        crate::primitives::TargetGroupDef {
            controlled_by_chooser: false,
            chooser,
            for_each_opponent: false,
            min,
            max,
            count_from_x: None,
            total_mana_value_at_most: None,
            prompt: "Choose a planeswalker you control".into(),
            effect_indices,
            distinct_from: Vec::new(),
            relation: None,
            cast_cost_expansion: None,
        }
    }

    fn set_target_groups(
        raw: &mut RawCardDefinition,
        groups: Vec<crate::primitives::TargetGroupDef>,
    ) {
        activated_mut(raw, "activated_02").targeting = Some(TargetingDef { groups });
    }

    #[test]
    fn luxior_model_fixture_parses_and_admits() {
        let raw: RawCardDefinition = RON_OPTS
            .from_str(LUXIOR_MODEL_FIXTURE)
            .expect("the complete Luxior model fixture should parse");
        assert_eq!(
            raw.static_abilities
                .iter()
                .map(|ability| ability.ability_id.as_str())
                .collect::<Vec<_>>(),
            ["static_01", "static_02"],
            "counter P/T and type change/removal retain separate static identities"
        );
        assert_eq!(
            raw.activated_abilities
                .iter()
                .map(|ability| ability.ability_id.as_str())
                .collect::<Vec<_>>(),
            ["activated_01", "activated_02"]
        );
        assert_eq!(
            raw.activated_abilities[0].costs,
            [RON_OPTS.from_str::<AbilityCost>(r#"Mana("{3}")"#).unwrap()]
        );
        assert_eq!(
            raw.activated_abilities[1].costs,
            [RON_OPTS.from_str::<AbilityCost>(r#"Mana("{1}")"#).unwrap()]
        );
        assert!(matches!(
            &raw.static_abilities[0].definition,
            StaticAbilityDef::AttachedModifier {
                count: Some(crate::primitives::CountExpression::AttachedObjectCounterCount),
                power_per_match: 1,
                toughness_per_match: 1,
                ..
            }
        ));
        assert!(matches!(
            &raw.static_abilities[1].definition,
            StaticAbilityDef::AttachedModifier {
                add_types,
                remove_planeswalker: true,
                count: None,
                ..
            } if add_types.card_types.as_slice()
                == [crate::primitives::PermanentTypeFilter::Creature]
        ));

        let registry = CardRegistry::from_chunks_and_tokens(&[LUXIOR_MODEL_FIXTURE], &[])
            .expect("the complete Luxior model fixture should pass registry admission");
        let card = registry
            .get("luxior_model_fixture")
            .expect("the fixture card is registered");
        let ability = &card.faces[0].activated_abilities[1];
        assert_eq!(ability.timing, crate::primitives::ActivationTiming::Normal);
        assert!(ability.is_equip());
        assert!(ability.requires_sorcery_speed());
        let roles = ability.effect[0].target_roles();
        assert!(matches!(
            roles.as_slice(),
            [crate::primitives::TargetRole::Filtered(_)]
        ));
        let schema = TargetSchema::compile(&ability.effect, None)
            .expect("omitted targeting infers the required singleton group");
        assert_eq!(schema.groups.len(), 1);
        assert_eq!(schema.groups[0].min, 1);
        assert_eq!(schema.groups[0].max, 1);
        assert_eq!(
            schema.groups[0].chooser,
            crate::primitives::TargetChooser::Controller
        );
        assert_eq!(schema.groups[0].bindings.len(), 1);
        assert_eq!(schema.groups[0].bindings[0].effect_index, 0);
        assert_eq!(schema.groups[0].bindings[0].role_index, 0);

        let serialized = ron::ser::to_string(&raw).expect("new fields serialize");
        let roundtrip: RawCardDefinition = RON_OPTS
            .from_str(&serialized)
            .expect("new fields roundtrip through RON");
        assert!(matches!(
            &roundtrip.static_abilities[0].definition,
            StaticAbilityDef::AttachedModifier {
                count: Some(crate::primitives::CountExpression::AttachedObjectCounterCount),
                ..
            }
        ));
        assert!(matches!(
            &roundtrip.static_abilities[1].definition,
            StaticAbilityDef::AttachedModifier {
                remove_planeswalker: true,
                ..
            }
        ));
    }

    #[test]
    fn equip_planeswalker_target_profile_and_schema_reject_near_misses() {
        let base = raw_fixture();

        let mut wrong_kind = base.clone();
        mutate_planeswalker_target(&mut wrong_kind, |target| {
            target.kind = TargetKind::Creature;
        });
        expect_rejected(&wrong_kind, "a Creature target kind");

        let mut player = base.clone();
        mutate_planeswalker_target(&mut player, |target| {
            target.kind = TargetKind::AnyPlayer;
        });
        expect_rejected(&player, "a player target kind");

        let mut wrong_controller = base.clone();
        mutate_planeswalker_target(&mut wrong_controller, |target| {
            target.controller = TargetController::Opponent;
        });
        expect_rejected(&wrong_controller, "an opponent-controlled target");

        let mut missing_type = base.clone();
        mutate_planeswalker_target(&mut missing_type, |target| {
            target.permanent_types.clear();
        });
        expect_rejected(&missing_type, "a missing permanent type restriction");

        let mut wrong_type = base.clone();
        mutate_planeswalker_target(&mut wrong_type, |target| {
            target.permanent_types = vec![crate::primitives::PermanentTypeFilter::Creature];
        });
        expect_rejected(&wrong_type, "a Creature type restriction");

        let mut broad_types = base.clone();
        mutate_planeswalker_target(&mut broad_types, |target| {
            target.permanent_types = vec![
                crate::primitives::PermanentTypeFilter::Planeswalker,
                crate::primitives::PermanentTypeFilter::Creature,
            ];
        });
        expect_rejected(
            &broad_types,
            "an OR-combined Creature and Planeswalker restriction",
        );

        let mut repeated_type = base.clone();
        mutate_planeswalker_target(&mut repeated_type, |target| {
            target.permanent_types = vec![
                crate::primitives::PermanentTypeFilter::Planeswalker,
                crate::primitives::PermanentTypeFilter::Planeswalker,
            ];
        });
        expect_rejected(&repeated_type, "a repeated Planeswalker type restriction");

        let mut disjunction = base.clone();
        mutate_planeswalker_target(&mut disjunction, |target| {
            target.any_of = Some(vec![ObjectFilter {
                kind: TargetKind::AnyPermanent,
                controller: TargetController::You,
                permanent_types: vec![crate::primitives::PermanentTypeFilter::Planeswalker],
                ..ObjectFilter::default()
            }]);
        });
        expect_rejected(&disjunction, "an any_of target branch");

        let mut extra_tap_filter = base.clone();
        mutate_planeswalker_target(&mut extra_tap_filter, |target| {
            target.tapped = Some(true);
        });
        expect_rejected(&extra_tap_filter, "an extra tapped restriction");

        let mut extra_subtype = base.clone();
        mutate_planeswalker_target(&mut extra_subtype, |target| {
            target.required_subtypes.push("Human".into());
        });
        expect_rejected(&extra_subtype, "an extra subtype restriction");

        let valid_explicit =
            target_group(crate::primitives::TargetChooser::Controller, 1, 1, vec![0]);
        let mut explicit_singleton = base.clone();
        set_target_groups(&mut explicit_singleton, vec![valid_explicit.clone()]);
        assert!(
            admit_raw(&explicit_singleton).is_ok(),
            "the authored mandatory controller-chosen singleton remains valid"
        );

        let cases = vec![
            (
                "optional target group",
                vec![target_group(
                    crate::primitives::TargetChooser::Controller,
                    0,
                    1,
                    vec![0],
                )],
            ),
            (
                "multiple-target group",
                vec![target_group(
                    crate::primitives::TargetChooser::Controller,
                    1,
                    2,
                    vec![0],
                )],
            ),
            (
                "opponent-chosen target group",
                vec![target_group(
                    crate::primitives::TargetChooser::ChosenOpponent,
                    1,
                    1,
                    vec![0],
                )],
            ),
            (
                "missing target binding",
                vec![target_group(
                    crate::primitives::TargetChooser::Controller,
                    1,
                    1,
                    vec![],
                )],
            ),
            (
                "unknown target binding",
                vec![target_group(
                    crate::primitives::TargetChooser::Controller,
                    1,
                    1,
                    vec![1],
                )],
            ),
            (
                "duplicate target binding",
                vec![target_group(
                    crate::primitives::TargetChooser::Controller,
                    1,
                    1,
                    vec![0, 0],
                )],
            ),
        ];
        for (label, groups) in cases {
            let mut raw = base.clone();
            set_target_groups(&mut raw, groups);
            expect_rejected(&raw, label);
        }

        let mut graveyard_constraint =
            target_group(crate::primitives::TargetChooser::Controller, 1, 1, vec![0]);
        graveyard_constraint.relation = Some(crate::primitives::TargetGroupRelation::SameGraveyard);
        let mut same_graveyard = base.clone();
        set_target_groups(&mut same_graveyard, vec![graveyard_constraint]);
        expect_rejected(&same_graveyard, "a graveyard-only group constraint");

        let mut self_distinct =
            target_group(crate::primitives::TargetChooser::Controller, 1, 1, vec![0]);
        self_distinct.distinct_from = vec![0];
        let mut distinct_group = base.clone();
        set_target_groups(&mut distinct_group, vec![self_distinct]);
        expect_rejected(&distinct_group, "an irrelevant distinctness constraint");

        let mut extra_group = base.clone();
        set_target_groups(
            &mut extra_group,
            vec![
                valid_explicit.clone(),
                target_group(crate::primitives::TargetChooser::Controller, 1, 1, vec![0]),
            ],
        );
        expect_rejected(&extra_group, "an extra target group");

        let mut mixed_group = base.clone();
        activated_mut(&mut mixed_group, "activated_02")
            .effect
            .push(SpellEffectKind::GainLife {
                who: crate::primitives::PlayerRecipient::Controller,
                amount: crate::primitives::Amount::Fixed(1),
            });
        set_target_groups(
            &mut mixed_group,
            vec![target_group(
                crate::primitives::TargetChooser::Controller,
                1,
                1,
                vec![0, 1],
            )],
        );
        expect_rejected(
            &mixed_group,
            "a target group that also binds an unrelated effect",
        );
    }

    #[test]
    fn equip_planeswalker_is_direct_battlefield_activated_only() {
        let base = raw_fixture();

        for zone in [
            crate::primitives::AbilitySourceZone::Hand,
            crate::primitives::AbilitySourceZone::Graveyard,
        ] {
            let mut raw = base.clone();
            activated_mut(&mut raw, "activated_02").source_zone = zone;
            expect_rejected(&raw, "a nonbattlefield EquipPlaneswalker source");
        }

        let effect = equip_planeswalker_effect(&base);
        assert!(
            effect.validate(EffectContext::Ability).is_err(),
            "generic Ability context includes triggers and cannot prove activated ownership"
        );
        assert!(
            effect.validate_activated_modal_mode_effect().is_err(),
            "activated modal modes use generic validation and cannot admit EquipPlaneswalker"
        );

        let mut spell = base.clone();
        spell.spell_effect.push(effect.clone());
        expect_rejected(&spell, "EquipPlaneswalker on a spell");

        let mut trigger = base.clone();
        trigger
            .triggered_abilities
            .push(crate::primitives::TriggeredAbilityDef {
                ability_id: crate::AbilityId::new("trigger_01").unwrap(),
                presentation: crate::AbilityPresentation::Fallback,
                trigger: crate::primitives::TriggerCondition::AtBeginningOfNextTurnUpkeep,
                effect: vec![effect.clone()],
                program: None,
                modal: None,
                targeting: None,
                may: false,
                while_condition: None,
                intervening_if: None,
                triggers_only_once: false,
                max_triggers_per_turn: None,
                once_each_turn_action: false,
                source_zone: Default::default(),
            });
        expect_rejected(&trigger, "EquipPlaneswalker in a triggered ability");

        let mut nested = base.clone();
        activated_mut(&mut nested, "activated_02").effect[0] = SpellEffectKind::Conditional {
            condition: crate::primitives::GameCondition::ControllerLibraryEmpty,
            effect: Box::new(effect.clone()),
        };
        expect_rejected(&nested, "EquipPlaneswalker nested in a conditional effect");

        let mut modal = base.clone();
        let modal_ability = activated_mut(&mut modal, "activated_02");
        modal_ability.effect.clear();
        modal_ability.modal = Some(crate::card_def::ModalDef {
            min_modes: 1,
            max_modes: 1,
            all_modes_cast_cost: None,
            mode_limit: None,
            mode_budget: None,
            repeatable_modes: false,
            unchosen_modes: None,
            modes: vec![
                crate::card_def::ModeDef {
                    mode_id: crate::ModeId::new("planeswalker_mode").unwrap(),
                    presentation: crate::AbilityPresentation::Fallback,
                    linked_cast_cost: None,
                    budget_cost: 0,
                    effects: vec![effect.clone()],
                    program: None,
                    targeting: None,
                },
                crate::card_def::ModeDef {
                    mode_id: crate::ModeId::new("life_mode").unwrap(),
                    presentation: crate::AbilityPresentation::Fallback,
                    linked_cast_cost: None,
                    budget_cost: 0,
                    effects: vec![SpellEffectKind::GainLife {
                        who: crate::primitives::PlayerRecipient::Controller,
                        amount: crate::primitives::Amount::Fixed(1),
                    }],
                    program: None,
                    targeting: None,
                },
            ],
        });
        expect_rejected(&modal, "EquipPlaneswalker in an activated modal mode");

        let mut program = base.clone();
        let program_ability = activated_mut(&mut program, "activated_02");
        program_ability.effect.clear();
        program_ability.program = Some(crate::CardProgram {
            body: crate::primitives::AuthoredBlock {
                steps: vec![crate::primitives::Instruction {
                    id: "equip_01".into(),
                    bind: Vec::new(),
                    input: None,
                    kind: crate::primitives::InstructionKind::Perform(Box::new(effect)),
                }],
                yields: Vec::new(),
            },
            target_bindings: Vec::new(),
            target_aliases: Vec::new(),
        });
        expect_rejected(&program, "EquipPlaneswalker in an authored Program");
    }

    #[test]
    fn attached_counter_and_planeswalker_modifier_validation_is_narrow() {
        let base = raw_fixture();

        let mut affine = base.clone();
        if let StaticAbilityDef::AttachedModifier {
            count,
            power_per_match,
            toughness_per_match,
            ..
        } = static_definition_mut(&mut affine, "static_01")
        {
            *count = Some(crate::primitives::CountExpression::Affine {
                constant: 0,
                terms: vec![crate::primitives::QuantityTerm {
                    coefficient: 1,
                    quantity: crate::primitives::CountExpression::AttachedObjectCounterCount,
                }],
            });
            *power_per_match = 1;
            *toughness_per_match = 1;
        } else {
            panic!("static_01 is an AttachedModifier");
        }
        expect_rejected(
            &affine,
            "an affine wrapper around AttachedObjectCounterCount",
        );

        let mut self_static = base.clone();
        *static_definition_mut(&mut self_static, "static_01") =
            StaticAbilityDef::CountScaledSelfPt {
                count: crate::primitives::CountExpression::AttachedObjectCounterCount,
                power_per_match: 1,
                toughness_per_match: 0,
            };
        expect_rejected(
            &self_static,
            "AttachedObjectCounterCount on CountScaledSelfPt",
        );

        let mut cda = base.clone();
        cda.static_abilities.clear();
        cda.types = vec!["Creature".into()];
        cda.characteristic_defining_abilities.push(
            crate::IdentifiedAbility::fallback(
                "cda_01",
                crate::card_def::CharacteristicDefiningAbility::CountScaledPowerToughness {
                    count: crate::primitives::CountExpression::AttachedObjectCounterCount,
                    power_per_match: 1,
                    toughness_per_match: 0,
                },
            )
            .unwrap(),
        );
        expect_rejected(
            &cda,
            "AttachedObjectCounterCount on a characteristic-defining ability",
        );

        let mut no_op = base.clone();
        if let StaticAbilityDef::AttachedModifier {
            count,
            power_per_match,
            toughness_per_match,
            ..
        } = static_definition_mut(&mut no_op, "static_01")
        {
            *count = None;
            *power_per_match = 0;
            *toughness_per_match = 0;
        } else {
            panic!("static_01 is an AttachedModifier");
        }
        expect_rejected(&no_op, "an attached modifier with no changes");

        let mut removal_only = base.clone();
        if let StaticAbilityDef::AttachedModifier { add_types, .. } =
            static_definition_mut(&mut removal_only, "static_02")
        {
            *add_types = crate::primitives::TypeLineAddition::default();
        } else {
            panic!("static_02 is an AttachedModifier");
        }
        assert!(
            admit_raw(&removal_only).is_ok(),
            "selective planeswalker removal alone counts as a real modification"
        );

        let mut replacement_and_removal = base.clone();
        if let StaticAbilityDef::AttachedModifier {
            add_types,
            set_types,
            remove_planeswalker,
            ..
        } = static_definition_mut(&mut replacement_and_removal, "static_02")
        {
            *add_types = crate::primitives::TypeLineAddition::default();
            *set_types = Some(Box::new(crate::primitives::TypeLineReplacement {
                artifact_types: Vec::new(),
                card_types: vec![crate::primitives::PermanentTypeFilter::Creature],
                creature_types: Vec::new(),
                land_types: Vec::new(),
            }));
            *remove_planeswalker = true;
        } else {
            panic!("static_02 is an AttachedModifier");
        }
        expect_rejected(
            &replacement_and_removal,
            "type replacement combined with selective removal",
        );
    }

    #[test]
    fn attached_counter_count_is_rejected_outside_attached_static_count() {
        const COUNT_REJECTION: &str =
            "AttachedObjectCounterCount is only valid as an attached static modifier count";

        let base = raw_fixture();
        let count = crate::primitives::CountExpression::AttachedObjectCounterCount;
        let amount = Amount::Count(count.clone());

        assert_eq!(count.validate().unwrap_err(), COUNT_REJECTION);
        assert_eq!(amount.validate().unwrap_err(), COUNT_REJECTION);
        assert_eq!(
            Amount::DivideRoundedDown {
                amount: Box::new(amount.clone()),
                divisor: 2,
            }
            .validate()
            .unwrap_err(),
            COUNT_REJECTION,
            "the generic Amount wrapper must not admit the attached-only leaf"
        );
        assert_eq!(
            crate::primitives::ActivatedCostModifier::GenericReduction {
                amount: amount.clone(),
            }
            .validate()
            .unwrap_err(),
            COUNT_REJECTION,
            "generic activated cost reductions reject the attached-only leaf"
        );
        assert_eq!(
            amount.validate_entry(true).unwrap_err(),
            COUNT_REJECTION,
            "entry validation rejects the attached-only leaf"
        );

        let gain_life = || SpellEffectKind::GainLife {
            amount: Amount::Count(count.clone()),
            who: crate::primitives::PlayerRecipient::Controller,
        };
        assert_eq!(
            gain_life().validate(EffectContext::Ability).unwrap_err(),
            COUNT_REJECTION,
            "generic ability effects reject the attached-only leaf"
        );

        let assert_registry_rejection = |raw: &RawCardDefinition, case: &str| {
            let error = match admit_raw(raw) {
                Ok(_) => panic!("registry accepted {case}"),
                Err(error) => error,
            };
            assert!(
                error.contains(COUNT_REJECTION),
                "registry rejected {case} before the attached-count boundary: {error}"
            );
        };

        let mut effect = base.clone();
        let ability = activated_mut(&mut effect, "activated_01");
        ability.effect = vec![gain_life()];
        ability.targeting = None;
        assert_registry_rejection(&effect, "an activated GainLife amount");

        let mut cost = base.clone();
        activated_mut(&mut cost, "activated_01").cost_modifiers =
            vec![crate::primitives::ActivatedCostModifier::GenericReduction {
                amount: amount.clone(),
            }];
        assert_registry_rejection(&cost, "an activated generic cost reduction");

        let mut entry = base.clone();
        *static_definition_mut(&mut entry, "static_01") = StaticAbilityDef::EntersWithCounters {
            affected: crate::primitives::EntersWithCountersAffected::Self_,
            counter: crate::primitives::CounterKind::PlusOnePlusOne,
            amount: amount.clone(),
            also: Vec::new(),
            cast_cost_condition: None,
        };
        assert_registry_rejection(&entry, "an EntersWithCounters replacement");

        let mut program = base.clone();
        let ability = activated_mut(&mut program, "activated_01");
        ability.effect.clear();
        ability.targeting = None;
        ability.program = Some(crate::CardProgram {
            body: crate::primitives::AuthoredBlock {
                steps: vec![crate::primitives::Instruction {
                    id: "gain_01".into(),
                    bind: Vec::new(),
                    input: None,
                    kind: crate::primitives::InstructionKind::Perform(Box::new(gain_life())),
                }],
                yields: Vec::new(),
            },
            target_bindings: Vec::new(),
            target_aliases: Vec::new(),
        });
        assert_registry_rejection(&program, "a Program GainLife amount");

        assert!(
            RON_OPTS
                .from_str::<crate::primitives::CountExpression>(
                    "AttachedObjectCounterCount(count: 1)"
                )
                .is_err(),
            "the parameterless count leaf rejects parameterized RON syntax"
        );
        assert!(
            RON_OPTS
                .from_str::<GameCondition>("AttachedObjectCounterCount")
                .is_err(),
            "GameCondition does not gain an AttachedObjectCounterCount tag"
        );
    }

    #[test]
    fn legacy_attached_modifier_defaults_and_omits_remove_planeswalker() {
        let legacy_ron = r#"(
            id: "legacy_attached_fixture",
            name: "Legacy Attached Fixture",
            face_id: "legacy_attached_fixture",
            types: ["Artifact", "Equipment"],
            static_abilities: [
                (ability_id: "static_01", presentation: Fallback,
                    definition: AttachedModifier(add_types: (card_types: [Creature]))),
            ],
        )"#;
        let legacy: RawCardDefinition = RON_OPTS
            .from_str(legacy_ron)
            .expect("legacy AttachedModifier RON without the new field parses");
        assert!(matches!(
            &legacy.static_abilities[0].definition,
            StaticAbilityDef::AttachedModifier {
                remove_planeswalker: false,
                ..
            }
        ));
        assert!(admit_raw(&legacy).is_ok());
        let serialized = ron::ser::to_string(&legacy).unwrap();
        assert!(
            !serialized.contains("remove_planeswalker"),
            "the default false field stays omitted from serialized legacy RON"
        );
        let roundtrip: RawCardDefinition = RON_OPTS.from_str(&serialized).unwrap();
        assert!(matches!(
            &roundtrip.static_abilities[0].definition,
            StaticAbilityDef::AttachedModifier {
                remove_planeswalker: false,
                ..
            }
        ));
    }
}

#[cfg(test)]
mod aggregate_counter_cost_registry_tests {
    use super::*;

    const AGGREGATE_COUNTER_COST_FIXTURE: &str = r#"(
        id: "aggregate_counter_cost_fixture",
        name: "Aggregate Counter Cost Fixture",
        face_id: "aggregate_counter_cost_fixture",
        types: ["Creature"],
        activated_abilities: [
            (ability_id: "activated_01", presentation: Fallback,
                costs: [RemoveCountersFromPermanents(
                    count: 3, counter: None,
                    filter: (kind: AnyPermanent, controller: You,
                        permanent_types: [Artifact, Creature, Planeswalker],
                        excluded_objects: [Source]))],
                effect: [GainLife(amount: 1)]),
        ],
    )"#;

    #[test]
    fn aggregate_counter_costs_register_without_result_actions() {
        let raw: RawCardDefinition = RON_OPTS
            .from_str(AGGREGATE_COUNTER_COST_FIXTURE)
            .expect("the local raw fixture parses before registry admission");
        let serialized =
            ron::ser::to_string(&raw).expect("the local raw fixture serializes after parsing");
        let registry = CardRegistry::from_chunks_and_tokens(&[serialized.as_str()], &[])
            .expect("the aggregate cost and ordinary effect register");
        let ability = &registry
            .get("aggregate_counter_cost_fixture")
            .expect("the fixture is present in the validated registry")
            .primary_face()
            .activated_abilities[0];

        assert_eq!(ability.ability_id.as_str(), "activated_01");
        assert!(
            ability_cost_result_actions(&ability.costs).is_empty(),
            "aggregate counter removal has no discard, exile, sacrifice or tap result action"
        );
    }
}

#[cfg(test)]
mod maximum_hand_size_validation_tests {
    use super::*;

    /// Validates one static ability entry; `entry` is the wrapper body after `presentation`.
    fn validate_entry(entry: &str) -> Result<(), RegistryError> {
        let ron = format!(
            r#"(id: "hand_size_probe", name: "Hand Size Probe", face_id: "hand_size_probe",
                types: ["Artifact"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, {entry})])"#
        );
        let raw: RawCardDefinition = RON_OPTS.from_str(&ron).expect("fixture parses");
        let card = raw.into_definition().expect("fixture converts");
        validate_static_abilities(&card, &card.faces[0])
    }

    fn validate(definition: &str) -> Result<(), RegistryError> {
        validate_entry(&format!("definition: {definition}"))
    }

    #[test]
    fn issue_408_accepts_public_conditional_computed_maximum() {
        validate_entry(
            "condition: Some(Quantity(count: GraveyardCards(owners: Controller,
                aggregate: DistinctCardTypes), min: Some(4))),
            definition: MaximumHandSize(players: Opponents,
                maximum: Count(Affine(constant: 7, terms: [(coefficient: -1,
                    quantity: GraveyardCards(owners: Controller, aggregate: DistinctCardTypes))])))",
        )
        .expect("Winter's public graveyard quantity is a valid continuous maximum");
        validate("MaximumHandSize(players: All, maximum: Unlimited)").expect("Anvil shape");
        validate("MaximumHandSize(players: Controller, maximum: Fixed(20))").expect("Toad shape");
    }

    #[test]
    fn issue_408_rejects_resolution_only_maximum_and_targeted_players() {
        let error =
            validate("MaximumHandSize(players: Opponents, maximum: Count(ProgramInputCount))")
                .expect_err("a resolution input does not exist when cleanup checks hand size");
        assert!(error.to_string().contains("resolution input"), "{error}");

        let error = validate(
            "MaximumHandSize(players: TargetedPlayer(group_index: 0, kind: AnyPlayer),
                maximum: Unlimited)",
        )
        .expect_err("a static ability has no targets");
        assert!(error.to_string().contains("targeted player"), "{error}");
    }

    #[test]
    fn issue_408_rejects_resolution_only_condition() {
        let error = validate_entry(
            "condition: Some(Quantity(count: ProgramInputCount, min: Some(1))),
            definition: MaximumHandSize(players: Opponents, maximum: Fixed(3))",
        )
        .expect_err("the gate must read public state");
        assert!(error.to_string().contains("resolution input"), "{error}");
    }

    #[test]
    fn issue_544_layer_free_statics_take_the_wrapper_condition() {
        for definition in [
            "SpellGenericReduction(casters: Controller, amount: 1)",
            "AdditionalTriggeredAbilityInstances(controllers: Controller, additional_count: 1)",
            "LibraryTopPermission((look_at_top: true))",
            "GraveyardPlayPermission((play_lands: true))",
            "MaximumHandSize(players: Controller, maximum: Unlimited)",
        ] {
            validate_entry(&format!(
                "condition: Some(ActivePlayer(players: Opponents)), definition: {definition}"
            ))
            .unwrap_or_else(|error| panic!("{definition}: {error}"));
        }
    }

    #[test]
    fn issue_544_rejects_wrapper_condition_on_layer_dependent_or_non_as_long_as_statics() {
        for definition in [
            "AnthemPt(delta_power: 1, delta_toughness: 1)",
            "EntersTapped(affected: Self_)",
            "SelfDoesntUntapDuringUntapStepUnless(condition: ActivePlayer(players: Controller))",
        ] {
            let error = validate_entry(&format!(
                "condition: Some(ActivePlayer(players: Opponents)), definition: {definition}"
            ))
            .expect_err(definition);
            assert!(error.to_string().contains("wrapper condition"), "{error}");
        }
    }

    #[test]
    fn issue_544_layer_free_variants_no_longer_carry_their_own_condition() {
        let parsed = ron::from_str::<StaticAbilityDef>(
            "MaximumHandSize(players: Opponents, condition: Some(ActivePlayer(players: Opponents)),
                maximum: Fixed(3))",
        );
        assert!(
            parsed.is_err(),
            "the condition lives on the static ability wrapper"
        );
    }
}

#[cfg(test)]
mod effect_amount_vocabulary_tests {
    use super::*;
    use crate::primitives::tests::{amount_effect_variants_observing, EFFECT_LIST_AMOUNT_VARIANTS};

    const UNKNOWN_CAST_COST: &str = r#"CastCost(cast_cost: (group_id: "missing", option_id: "missing"), when_true: 2, otherwise: 1)"#;

    #[test]
    fn effect_cast_cost_conditions_check_every_amount() {
        // Previously TargetPlayerGainsLife, PutCountersAll, PutCountersAllPlaneswalkers and
        // SetSourceBasePower skipped the cast-cost receipt reference check.
        assert_eq!(
            amount_effect_variants_observing(UNKNOWN_CAST_COST, |effect| {
                validate_effect_cast_cost_conditions(&[], effect).is_err()
            }),
            EFFECT_LIST_AMOUNT_VARIANTS.to_vec()
        );
    }

    #[test]
    fn scoped_grant_amount_checks_cover_every_amount() {
        // Previously SetSourceBasePower skipped the scoped-grant amount checks.
        assert_eq!(
            amount_effect_variants_observing(UNKNOWN_CAST_COST, |effect| {
                validate_scoped_grant_payment_effects(std::slice::from_ref(effect), &[]).is_err()
            }),
            EFFECT_LIST_AMOUNT_VARIANTS.to_vec()
        );
    }
}

#[cfg(test)]
mod linked_exile_cast_tests {
    use super::*;

    const RIOTER: &str = include_str!("../../tricerules-cards/data/boiling_rock_rioter.ron");
    const AZULA: &str = include_str!("../../tricerules-cards/data/azula,_cunning_usurper.ron");

    fn rejects(card: &str, from: &str, to: &str, reason: &str) {
        assert!(card.contains(from), "{from}");
        let error = CardRegistry::from_chunks_and_tokens(&[&card.replacen(from, to, 1)], &[])
            .err()
            .unwrap_or_else(|| panic!("accepted {to}"))
            .to_string();
        assert!(error.contains(reason), "{to}: {error}");
    }

    /// CR 607.2a: a reader names the ability that exiles its cards.
    #[test]
    fn a_linked_cast_names_its_producer() {
        for card in [RIOTER, AZULA] {
            CardRegistry::from_chunks_and_tokens(&[card], &[]).expect("the printed card");
        }
        let producer = "producer_ability_id: \"";
        let wrong = "producer_ability_id: \"firebending\", linked_exile_id: \"exiled_cards\"";
        let rioter =
            format!("{producer}exile_graveyard_card\",\n      linked_exile_id: \"exiled_cards\"");
        rejects(
            RIOTER,
            &rioter,
            wrong,
            "must name the ability that exiles them",
        );
        let azula =
            format!("{producer}opponent_exiles\",\n      linked_exile_id: \"exiled_cards\"");
        rejects(
            AZULA,
            &azula,
            wrong,
            "must name the ability that exiles them",
        );
        // One ability may exile twice under its link; two abilities may not share one.
        rejects(
            AZULA,
            "effect: [Firebending(amount: 2)]",
            "effect: [Exile(subject: Source, linked_exile_id: Some(\"exiled_cards\"))]",
            "exactly one producer",
        );
    }

    #[test]
    fn linked_casts_and_opponent_card_choices_reject_what_the_engine_cannot_do() {
        rejects(
            RIOTER,
            "(required_subtypes: [\"Ally\"]),\n    )],\n  )],",
            "(max_mana_value: Some(3)),\n    )],\n  )],",
            "cannot limit mana value",
        );
        rejects(
            AZULA,
            "source: WholeCurrentGraveyard",
            "source: EveryGraveyard",
            "ChooseCard.chooser",
        );
        rejects(
            AZULA,
            "destination: Exile,",
            "destination: Exile, count: 2,",
            "requires exiling exactly one card",
        );
        rejects(
            AZULA,
            "(instruction_id: \"exile_graveyard_card\", role: Target, target_group_index: 0),",
            "",
            "ChooseCard",
        );
    }
}
