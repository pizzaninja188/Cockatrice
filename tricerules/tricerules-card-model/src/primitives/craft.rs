//! Craft (CR 702.167): an activated ability that exiles its source and materials as a cost, then
//! returns the source card to the battlefield transformed.

use serde::{Deserialize, Serialize};

use super::costs::{default_one, is_one};
use super::{
    AbilityCost, AbilitySourceZone, ActivatedAbilityDef, ActivationTiming, CardTypeFilter,
    ObjectFilter, PermanentTypeFilter, SpellEffectKind, TargetController, TargetKind,
    ZoneCardFilter,
};
use crate::{AbilityId, AbilityPresentation, ManaCost};

/// The [materials] of a craft ability. CR 702.167b: a card type or subtype named without the word
/// "card" means a permanent you control or a card in your graveyard, so this one description is
/// checked in both zones. Waterlogged Hulk names an Island, Clay-Fired Bricks an artifact and
/// Visage of Dread two creatures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraftMaterials {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_type: Option<PermanentTypeFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_subtype: Option<String>,
    /// How many materials are exiled together. They may come from both zones.
    #[serde(default = "default_one", skip_serializing_if = "is_one")]
    pub count: u32,
}

impl CraftMaterials {
    /// The materials among permanents the activating player controls.
    pub fn permanent_filter(&self) -> ObjectFilter {
        ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            permanent_types: self.card_type.into_iter().collect(),
            required_subtypes: self.required_subtype.iter().cloned().collect(),
            ..ObjectFilter::default()
        }
    }

    /// The materials among cards in the activating player's graveyard.
    pub fn graveyard_filter(&self) -> ZoneCardFilter {
        ZoneCardFilter {
            card_type: self.card_type.map(|card_type| match card_type {
                PermanentTypeFilter::Creature => CardTypeFilter::Creature,
                PermanentTypeFilter::Artifact => CardTypeFilter::Artifact,
                PermanentTypeFilter::Enchantment => CardTypeFilter::Enchantment,
                PermanentTypeFilter::Land => CardTypeFilter::Land,
                PermanentTypeFilter::Planeswalker => CardTypeFilter::Planeswalker,
                PermanentTypeFilter::Battle => CardTypeFilter::Battle,
            }),
            required_subtypes: self.required_subtype.iter().cloned().collect(),
            ..ZoneCardFilter::default()
        }
    }

    /// The materials as the ability names them: "Island", "2 Creature".
    pub fn label(&self) -> String {
        let named = [
            self.required_subtype.as_deref(),
            self.card_type.map(PermanentTypeFilter::as_str),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
        if self.count == 1 {
            named
        } else {
            format!("{} {named}", self.count)
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.count == 0 {
            return Err("craft materials require a positive count".into());
        }
        if self.card_type.is_none() && self.required_subtype.is_none() {
            return Err("craft materials must name a card type or subtype".into());
        }
        self.graveyard_filter().validate()?;
        self.permanent_filter()
            .validate_characteristic_constraints()
    }
}

impl ActivatedAbilityDef {
    /// CR 702.167a: "[Cost], Exile this permanent, Exile [materials] from among permanents you
    /// control and/or cards in your graveyard: Return this card to the battlefield transformed
    /// under its owner's control. Activate only as a sorcery."
    pub fn craft(materials: CraftMaterials, cost: ManaCost) -> Self {
        Self {
            ability_id: AbilityId::new("craft").expect("intrinsic craft ability id"),
            presentation: AbilityPresentation::Fallback,
            keyword: None,
            intrinsic_land_mana: false,
            source_zone: AbilitySourceZone::Battlefield,
            costs: vec![
                AbilityCost::Mana(cost),
                AbilityCost::ExileSelf,
                AbilityCost::CraftMaterials(materials),
            ],
            cost_modifiers: Vec::new(),
            effect: vec![SpellEffectKind::ReturnCraftedSource],
            program: None,
            modal: None,
            targeting: None,
            timing: ActivationTiming::SorcerySpeed,
            conditions: Vec::new(),
            activation_limit: None,
        }
    }

    /// The materials and mana cost when this ability is exactly craft in its expanded form.
    pub fn craft_parts(&self) -> Option<(&CraftMaterials, &ManaCost)> {
        let [AbilityCost::Mana(cost), AbilityCost::ExileSelf, AbilityCost::CraftMaterials(materials)] =
            self.costs.as_slice()
        else {
            return None;
        };
        let expected = Self {
            ability_id: self.ability_id.clone(),
            presentation: self.presentation.clone(),
            ..Self::craft(materials.clone(), cost.clone())
        };
        (*self == expected).then_some((materials, cost))
    }

    /// The material cost and the return each mean nothing outside the exact craft ability.
    pub(crate) fn validate_craft(&self) -> Result<(), String> {
        let uses_craft = self
            .costs
            .iter()
            .any(|cost| matches!(cost, AbilityCost::CraftMaterials(_)))
            || self.effect.contains(&SpellEffectKind::ReturnCraftedSource);
        if uses_craft && self.craft_parts().is_none() {
            return Err(
                "craft must be exactly mana, ExileSelf and CraftMaterials costs that return the \
                 crafted source at sorcery speed"
                    .into(),
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island() -> CraftMaterials {
        CraftMaterials {
            card_type: None,
            required_subtype: Some("Island".into()),
            count: 1,
        }
    }

    #[test]
    fn issue_391_craft_is_the_cr_702_167a_expanded_form() {
        let ability = ActivatedAbilityDef::craft(island(), ManaCost::parse("{3}{U}").unwrap());
        ability.validate_shape().unwrap();
        assert_eq!(
            ability.fallback_text("Waterlogged Hulk"),
            "Craft with Island {3}{U}."
        );
        assert!(ability.requires_sorcery_speed());

        let without = |index: usize| {
            let mut changed = ability.clone();
            changed.costs.remove(index);
            changed
        };
        let instant_speed = ActivatedAbilityDef {
            timing: ActivationTiming::Normal,
            ..ability.clone()
        };
        let other_effect = ActivatedAbilityDef {
            effect: vec![SpellEffectKind::RevealTopCardToHand],
            ..ability.clone()
        };
        for changed in [
            without(0),
            without(1),
            without(2),
            instant_speed,
            other_effect,
        ] {
            let error = changed.validate_shape().unwrap_err();
            assert!(error.contains("craft must be exactly"), "{error}");
        }
    }

    #[test]
    fn issue_391_craft_materials_name_a_type_or_subtype_and_a_positive_count() {
        island().validate().unwrap();
        for materials in [
            CraftMaterials {
                required_subtype: None,
                ..island()
            },
            CraftMaterials {
                count: 0,
                ..island()
            },
        ] {
            assert!(materials.validate().is_err(), "{materials:?}");
        }
    }
}
