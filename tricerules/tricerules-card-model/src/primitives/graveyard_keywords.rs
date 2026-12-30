//! Keyword abilities that effects grant to cards in graveyards. Flashback, harmonize and mayhem are
//! alternative ways to cast the card (CR 702.34a, 702.180a, 702.187b); embalm is an activated ability that
//! functions in the graveyard and is never a way to cast it (CR 702.128a).

use serde::{Deserialize, Serialize};

use super::{
    AbilityCost, AbilitySourceZone, ActivatedAbilityDef, ActivationTiming, Amount, Color,
    PlayerRecipient, SpellEffectKind, TokenCopyCreatureSubtypeChange, TokenCopyException,
    TokenCopySource, TokenCopySubtypeMode,
};
use crate::{AbilityId, AbilityPresentation, ManaCost};

/// The keyword a graveyard grant gives a card. Snapcaster Mage and Iroh, Grand Lotus grant
/// flashback, Songcrafter Mage grants harmonize, Cursecloth Wrappings grants embalm, and Green
/// Goblin grants mayhem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GraveyardKeyword {
    Flashback,
    Harmonize,
    Embalm,
    /// CR 702.187b: usable only on a card its owner discarded this turn.
    Mayhem,
}

impl GraveyardKeyword {
    pub fn label(self) -> &'static str {
        match self {
            Self::Flashback => "flashback",
            Self::Harmonize => "harmonize",
            Self::Embalm => "embalm",
            Self::Mayhem => "mayhem",
        }
    }
}

/// The cost of a granted graveyard keyword.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraveyardKeywordCost {
    /// "The flashback cost is equal to its mana cost." The value is read live from the card
    /// (CR 702.1b); a card with no mana cost has an unpayable cost (CR 118.6).
    ManaCost,
    /// A stated cost: Iroh's "flashback {1}", The Fugitive Doctor's "flashback {2}{R}{G}".
    Fixed(ManaCost),
}

impl GraveyardKeywordCost {
    /// The payable cost for a card or face with `mana_cost`, or `None` when it is unpayable.
    pub fn resolve(&self, mana_cost: &ManaCost) -> Option<ManaCost> {
        match self {
            Self::ManaCost => (!mana_cost.is_empty()).then(|| mana_cost.clone()),
            Self::Fixed(cost) => Some(cost.clone()),
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            // `{0}` is a payable stated cost (Archmage's Newt); an empty one is not a cost.
            Self::Fixed(cost) if cost.is_empty() => {
                Err("a fixed graveyard keyword cost must be a stated mana cost".into())
            }
            _ => Ok(()),
        }
    }
}

impl ActivatedAbilityDef {
    /// CR 702.128a: "[Cost], Exile this card from your graveyard: Create a token that's a copy of
    /// this card, except it's white, it has no mana cost, and it's a Zombie in addition to its
    /// other types. Activate only as a sorcery."
    pub fn embalm(cost: ManaCost) -> Self {
        Self {
            ability_id: AbilityId::new("embalm").expect("intrinsic embalm ability id"),
            presentation: AbilityPresentation::Fallback,
            keyword: None,
            intrinsic_land_mana: false,
            source_zone: AbilitySourceZone::Graveyard,
            costs: vec![AbilityCost::Mana(cost), AbilityCost::ExileSelf],
            cost_modifiers: Vec::new(),
            effect: vec![SpellEffectKind::CreateTokenCopies {
                sacrifice_timing: None,
                tapped_and_attacking: false,
                count: Amount::Fixed(1),
                source: TokenCopySource::SourceCard,
                who: PlayerRecipient::Controller,
                copy_exception: Some(TokenCopyException {
                    colors: Some(vec![Color::White]),
                    power: None,
                    toughness: None,
                    remove_legendary: false,
                    add_legendary: false,
                    no_mana_cost: true,
                    added_card_types: Vec::new(),
                    creature_subtypes: Some(TokenCopyCreatureSubtypeChange {
                        mode: TokenCopySubtypeMode::Add,
                        subtypes: vec!["Zombie".into()],
                    }),
                    added_keywords: Vec::new(),
                    added_triggered_abilities: Vec::new(),
                }),
            }],
            program: None,
            modal: None,
            targeting: None,
            timing: ActivationTiming::SorcerySpeed,
            conditions: Vec::new(),
            activation_limit: None,
        }
    }

    /// The embalm cost when this ability is exactly embalm in its expanded form.
    pub fn embalm_cost(&self) -> Option<&ManaCost> {
        let [AbilityCost::Mana(cost), AbilityCost::ExileSelf] = self.costs.as_slice() else {
            return None;
        };
        let expected = Self {
            ability_id: self.ability_id.clone(),
            presentation: self.presentation.clone(),
            ..Self::embalm(cost.clone())
        };
        (*self == expected).then_some(cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_366_embalm_is_the_cr_702_128a_expanded_form() {
        let ability = ActivatedAbilityDef::embalm(ManaCost::parse("{2}{W}").unwrap());
        ability.validate_shape().unwrap();
        assert_eq!(ability.embalm_cost().unwrap().to_string(), "{2}{W}");
        assert_eq!(ability.fallback_text("Sacred Cat"), "Embalm {2}{W}");
        assert!(ability.requires_sorcery_speed());

        let instant_speed = ActivatedAbilityDef {
            timing: ActivationTiming::Normal,
            ..ability.clone()
        };
        assert!(instant_speed.embalm_cost().is_none());
        // The card copy names a graveyard card exiled as a cost, so neither part is optional.
        for costs in [
            vec![AbilityCost::Mana(ManaCost::parse("{W}").unwrap())],
            vec![AbilityCost::ExileSelf],
        ] {
            let changed = ActivatedAbilityDef {
                costs: costs.clone(),
                ..ability.clone()
            };
            assert_eq!(
                changed.validate_shape().is_ok(),
                costs.contains(&AbilityCost::ExileSelf)
            );
        }
        let on_battlefield = ActivatedAbilityDef {
            source_zone: AbilitySourceZone::Battlefield,
            ..ability
        };
        assert!(on_battlefield.validate_shape().is_err());
    }

    #[test]
    fn issue_366_granted_costs_resolve_from_the_card_or_the_stated_cost() {
        let printed = ManaCost::parse("{X}{1}{R}").unwrap();
        assert_eq!(
            GraveyardKeywordCost::ManaCost.resolve(&printed),
            Some(printed.clone())
        );
        // CR 118.6: no mana cost is an unpayable cost, not a free one.
        assert_eq!(
            GraveyardKeywordCost::ManaCost.resolve(&ManaCost::default()),
            None
        );
        let one = ManaCost::parse("{1}").unwrap();
        assert_eq!(
            GraveyardKeywordCost::Fixed(one.clone()).resolve(&ManaCost::default()),
            Some(one)
        );
        assert!(GraveyardKeywordCost::Fixed(ManaCost::default())
            .validate()
            .is_err());
        assert!(GraveyardKeywordCost::Fixed(ManaCost::parse("{0}").unwrap())
            .validate()
            .is_ok());
    }
}
