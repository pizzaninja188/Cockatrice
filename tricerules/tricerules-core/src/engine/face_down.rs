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
    pub(super) fn face_up_options(&self, object_id: ObjectId) -> Vec<FaceUpOption> {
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
        if let Some(cost) = &face.disguise_cost {
            options.push(FaceUpOption {
                procedure: rv1::FaceUpProcedure::Disguise,
                cost: cost.clone(),
            });
        }
        for option in &mut options {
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
    ) -> Result<FaceUpOption, EngineError> {
        let procedure = rv1::FaceUpProcedure::try_from(procedure)
            .ok()
            .filter(|procedure| *procedure != rv1::FaceUpProcedure::Unspecified)
            .ok_or(EngineError::Illegal("missing or invalid face-up procedure"))?;
        self.face_up_options(object_id)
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
