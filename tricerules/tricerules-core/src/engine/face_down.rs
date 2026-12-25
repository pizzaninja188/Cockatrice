//! Face-down spells and permanents (CR 708): the characteristics a disguise spell is cast with
//! and the procedures that may turn a face-down permanent face up (CR 116.2b).

use super::*;
use std::sync::LazyLock;

/// CR 702.168b / 708.4: a card cast with disguise is turned face down before it is put onto the
/// stack, as a 2/2 creature with no name, no subtypes and no mana cost. Every cast-time rule
/// (timing, targets, additional costs, cost changes, emblem prohibitions) reads this face rather
/// than the printed one. Ward {2} is a triggered ability of the face-down permanent and comes from
/// the face-down rules definition, not from this face.
static FACE_DOWN_SPELL_FACE: LazyLock<CardFace> = LazyLock::new(|| {
    let mut face = CardFace {
        face_id: tricerules_card_model::CardFaceId::new("face_down").expect("valid face id"),
        types: vec!["Creature".to_string()],
        power: Some(2),
        toughness: Some(2),
        colors_override: Some(Vec::new()),
        ..Default::default()
    };
    face.derive_type_flags();
    face
});

pub(super) fn face_down_spell_face() -> &'static CardFace {
    &FACE_DOWN_SPELL_FACE
}

/// Public stack description of a concealed spell.
pub(super) const FACE_DOWN_SPELL_DESCRIPTION: &str = "Face-down spell";

/// One way the controller may currently turn a face-down permanent face up, and its cost.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct FaceUpOption {
    pub procedure: rv1::FaceUpProcedure,
    pub cost: ManaCost,
}

impl GameEngine {
    /// CR 116.2b: the special actions available to turn `object_id` face up, before priority,
    /// control and prohibition checks. CR 701.40b: a manifested creature card for its mana cost;
    /// CR 702.168d: any face-down permanent whose card has disguise, for its disguise cost
    /// (CR 701.40d: a manifested disguise card offers both).
    ///
    /// CR 107.3: a cost with `{X}` keeps the symbol while `x_value` is unannounced.
    pub(super) fn face_up_options(
        &self,
        object_id: ObjectId,
        x_value: Option<u32>,
    ) -> Vec<FaceUpOption> {
        let Some(object) = self
            .state
            .objects
            .get(&object_id)
            .filter(|object| object.zone == Zone::Battlefield && object.face_down)
        else {
            return Vec::new();
        };
        let Some(face) = self
            .registry
            .get(&object.card_id)
            .map(|definition| definition.primary_face())
        else {
            return Vec::new();
        };
        let mut options = Vec::new();
        if object
            .face_down_effect
            .is_some_and(FaceDownEffect::allows_mana_cost_face_up)
            && face.is_creature
            && !face.mana_cost.pips.is_empty()
        {
            options.push(FaceUpOption {
                procedure: rv1::FaceUpProcedure::ManaCost,
                cost: face.mana_cost.clone(),
            });
        }
        // An object that lost its abilities would have no disguise ability or cost once face up. Its
        // own printed mana cost (CR 701.40b) needs no ability.
        if let Some(cost) = face
            .disguise_cost
            .as_ref()
            .filter(|_| !self.object_has_lost_abilities(object_id))
        {
            let reduction = face.disguise_cost_reduction.as_ref().map_or(0, |amount| {
                self.resolve_amount(
                    amount,
                    AmountContext::from_condition(
                        self.static_source_condition_context(object_id, object.controller),
                    ),
                )
            });
            options.push(FaceUpOption {
                procedure: rv1::FaceUpProcedure::Disguise,
                cost: Self::cost_less_generic(cost, reduction),
            });
        }
        for option in &mut options {
            if let Some(x_value) = x_value {
                option.cost = option.cost.with_x(x_value);
            }
            option.cost = self.reduced_special_action_cost(
                object.controller,
                SpecialActionManaPurpose::TurnFaceUp,
                &option.cost,
            );
        }
        options
    }

    pub(super) fn face_up_option(
        &self,
        object_id: ObjectId,
        procedure: i32,
        x_value: u32,
    ) -> Result<FaceUpOption, EngineError> {
        let procedure = rv1::FaceUpProcedure::try_from(procedure)
            .ok()
            .filter(|procedure| *procedure != rv1::FaceUpProcedure::Unspecified)
            .ok_or(EngineError::Illegal("missing or invalid face-up procedure"))?;
        let unannounced = self
            .face_up_options(object_id, None)
            .into_iter()
            .find(|option| option.procedure == procedure)
            .ok_or(EngineError::Illegal(
                "that permanent cannot be turned face up this way",
            ))?;
        if !unannounced.cost.has_x() {
            return if x_value == 0 {
                Ok(unannounced)
            } else {
                Err(EngineError::Illegal("this cost has no X to choose"))
            };
        }
        self.face_up_options(object_id, Some(x_value))
            .into_iter()
            .find(|option| option.procedure == procedure)
            .ok_or(EngineError::Illegal(
                "that permanent cannot be turned face up this way",
            ))
    }
}

impl GameEngine {
    /// Triggered abilities listed by the effect that made `object_id` face down (CR 708.2), with
    /// their rules-definition identity. Empty for a face-up object or an effect that lists none.
    pub(super) fn face_down_listed_triggered_abilities(
        &self,
        object_id: ObjectId,
    ) -> Vec<(TriggeredAbilityDef, AbilityDefinitionId)> {
        let Some(definition_id) = self
            .state
            .objects
            .get(&object_id)
            .filter(|object| object.face_down)
            .and_then(|object| object.face_down_effect)
            .and_then(FaceDownEffect::listed_abilities_definition)
        else {
            return Vec::new();
        };
        let Some(face) = self
            .registry
            .get(definition_id)
            .map(|definition| definition.primary_face())
        else {
            return Vec::new();
        };
        face.triggered_abilities
            .iter()
            .map(|ability| {
                (
                    ability.clone(),
                    AbilityDefinitionId {
                        card_id: definition_id.to_string(),
                        face_id: face.face_id.clone(),
                        ability_path: vec![ability.ability_id.clone()],
                    },
                )
            })
            .collect()
    }
}

impl GameEngine {
    /// CR 708.5: the face-down creatures `viewer` may look at although another player controls
    /// them. Read live for each view, so it follows control, type and phasing changes and ends
    /// with the turn. A player already may look at every face-down permanent they control.
    pub(super) fn private_face_down_creatures(
        &self,
        viewer: PlayerId,
    ) -> Vec<rv1::PrivateFaceDownPermanent> {
        if !self.state.continuous_effects.iter().any(|effect| {
            effect.kind == ContinuousEffectKind::LookAtFaceDownCreatures
                && self.player_rule_effect_applies(effect, viewer)
        }) {
            return Vec::new();
        }
        self.state
            .players
            .iter()
            .filter(|player| player.id != viewer)
            .flat_map(|player| player.battlefield.iter().copied())
            .filter_map(|object_id| {
                let object = self
                    .state
                    .objects
                    .get(&object_id)
                    .filter(|object| object.face_down && object.phase_status.is_none())?;
                self.characteristics(object_id)
                    .filter(|characteristics| characteristics.is_creature())?;
                Some(rv1::PrivateFaceDownPermanent {
                    card_id: object.card_id.clone(),
                    object_id,
                    zone_change_generation: self
                        .state
                        .zone_change_generation
                        .get(&object_id)
                        .copied()
                        .unwrap_or(0),
                })
            })
            .collect()
    }
}
