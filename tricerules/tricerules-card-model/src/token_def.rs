//! Token definitions — the registry sub-namespace for objects created by effects (CR 111).
//!
//! A token has no Oracle card and no deck entry: its identity is minted at resolution by a
//! [`CreateTokens`](crate::primitives::SpellEffectKind::CreateTokens) effect. Tokens live in their
//! own RON namespace under `data/tokens/` and are loaded separately from deck cards, but the engine
//! must query a token's characteristics (types, P/T, colors, keywords) through the *same* path it
//! uses for cards. So at load each [`TokenDefinition`] is converted into a [`CardDefinition`]
//! (with `mana_cost` empty and `colors_override` carrying its printed colors) and stored in the
//! registry's token map — `CardRegistry::get` falls back to it, so the engine never branches on
//! token-ness for a characteristic lookup.

use crate::card_def::{CardDefinition, CardFace, IdentifiedStaticAbility};
use crate::primitives::{
    ActivatedAbilityDef, Color, Evasion, Keyword, ObjectFilter, SpellEffectKind,
    TriggeredAbilityDef,
};
use crate::CardFaceId;
use serde::{Deserialize, Serialize};

/// A token's printed characteristics, authored in `data/tokens/*.ron`. Mirrors the subset of
/// [`CardDefinition`] that a token can have — no mana cost, no spell effect (tokens are never cast).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenDefinition {
    /// Token id, referenced by [`CreateTokens.token`](crate::primitives::SpellEffectKind::CreateTokens).
    /// Because token identity (CR 111.4) is the full characteristic tuple — not just the name —
    /// the id is descriptive: `<name-slug>[_<characteristics...>]`, e.g. `soldier_w_1_1`,
    /// `soldier_w_1_1_lifelink`, `elephant_g_5_5`. A registry test requires `slugify(name)` to be
    /// the id's leading segment so it stays traceable to the name.
    pub id: String,
    /// Display name, e.g. `"Soldier"`. Tokens with the same name but different characteristics
    /// (CR 111.4) get distinct ids (see `id`).
    pub name: String,
    pub face_id: CardFaceId,
    /// Card types followed by subtypes, e.g. `["Creature", "Soldier"]`. Source of the type flags.
    #[serde(default)]
    pub types: Vec<String>,
    /// Supertypes (rare on tokens; e.g. Legendary for some emblem-adjacent tokens).
    #[serde(default)]
    pub supertypes: Vec<String>,
    /// Colors granted by the creating effect (CR 111.4) — *not* derived from a mana cost.
    /// Empty = colorless.
    #[serde(default)]
    pub colors: Vec<Color>,
    #[serde(default)]
    pub power: Option<i32>,
    #[serde(default)]
    pub toughness: Option<i32>,
    /// The enchant ability of an Aura token (CR 702.5a), such as a Role's "enchant creature".
    /// Every Aura token has one, and no other token does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enchant: Option<ObjectFilter>,
    /// Static keyword abilities printed on the token (e.g. Flying for a Spirit token).
    #[serde(default)]
    pub keywords: Vec<Keyword>,
    /// Parameterized evasion, such as a Squid token's islandwalk.
    #[serde(default)]
    pub evasions: Vec<Evasion>,
    /// Ordinary static abilities, including evasion and restrictions on what a token can block.
    #[serde(default)]
    pub static_abilities: Vec<IdentifiedStaticAbility>,
    /// Triggered abilities printed on the token. These use the same reusable trigger/effect
    /// vocabulary as ordinary permanent cards.
    #[serde(default)]
    pub triggered_abilities: Vec<TriggeredAbilityDef>,
    /// Activated abilities printed on the token. Gold and Treasure mana abilities use the same
    /// cost, choice, and mana-production pipeline as ordinary artifacts and lands.
    #[serde(default)]
    pub activated_abilities: Vec<ActivatedAbilityDef>,
}

impl TokenDefinition {
    /// Project this token into a single-face [`CardDefinition`] so the engine's characteristic
    /// queries (`is_creature`, P/T base, `keywords`, `colors`) work uniformly. The type flags are
    /// derived by the caller via [`CardDefinition::derive_type_flags`] after construction.
    pub fn to_card_def(&self) -> CardDefinition {
        CardDefinition {
            id: self.id.clone(),
            name: self.name.clone(),
            faces: vec![CardFace {
                face_id: self.face_id.clone(),
                name: self.name.clone(),
                types: self.types.clone(),
                supertypes: self.supertypes.clone(),
                power: self.power,
                toughness: self.toughness,
                spell_effect: self
                    .enchant
                    .iter()
                    .map(|target| SpellEffectKind::AuraAttach {
                        target: target.clone(),
                    })
                    .collect(),
                keywords: self.keywords.clone(),
                evasions: self.evasions.clone(),
                static_abilities: self.static_abilities.clone(),
                triggered_abilities: self.triggered_abilities.clone(),
                activated_abilities: self.activated_abilities.clone(),
                colors_override: Some(self.colors.clone()),
                ..Default::default()
            }],
            ..Default::default()
        }
    }
}
