//! Spell and continuous-effect vocabulary plus shared effect parameters.

use super::{
    AbilitySourceZone, ActivatedAbilityDef, Amount, BasePowerToughnessValue, BasicLandType,
    BattlefieldPermanentFilter, CardTypeFilter, CastCostReceiptCondition, CastTriggerPlayer, Color,
    CombatDamageTriggerCardinality, ConditionObjectRef, CountExpression, CreatureScopeFilter,
    DamageDivision, EventZone, GameCondition, GraveyardDestination, GraveyardFilter,
    GraveyardKeyword, GraveyardKeywordCost, Keyword, LifeAmount, ObjectCharacteristic,
    ObjectFilter, PermanentTypeFilter, PowerComparison, PowerToughnessCharacteristic,
    ProhibitedPermanentChange, ProtectionQuality, ReflexiveTriggeredAbilityDef, ResultType,
    SpellKeyword, StackSpellFilter, TargetController, TargetKind, TargetRole, TriggerCondition,
    TriggeredAbilityDef, TypeLineAddition, TypeLineReplacement,
};
#[cfg(test)]
use super::{BattlefieldCreatureCountFilter, PermanentEventFilter};
use crate::{
    choice_fallback, AbilityId, AbilityLinkId, ChoiceId, ChoicePresentation, ExiledCohortId,
    ManaCost,
};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

static ANY_PLAYER_MASS_TARGET: LazyLock<ObjectFilter> = LazyLock::new(|| ObjectFilter {
    kind: TargetKind::AnyPlayer,
    ..ObjectFilter::default()
});
static OPPONENT_PLAYER_MASS_TARGET: LazyLock<ObjectFilter> = LazyLock::new(|| ObjectFilter {
    kind: TargetKind::OpponentPlayer,
    ..ObjectFilter::default()
});

fn mass_player_target(kind: TargetKind) -> Option<&'static ObjectFilter> {
    match kind {
        TargetKind::AnyPlayer => Some(&ANY_PLAYER_MASS_TARGET),
        TargetKind::OpponentPlayer => Some(&OPPONENT_PLAYER_MASS_TARGET),
        _ => None,
    }
}

fn default_one() -> u32 {
    1
}

fn default_amount_one() -> Amount {
    Amount::Fixed(1)
}

/// One persistent static effect carried by an emblem marker. Kaito demonstrates the creature
/// modifier form; Ral demonstrates a spell-keyword grant. Emblems have no zone or permanent
/// characteristics, so these effects live on the marker rather than in battlefield layers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StaticEmblemEffect {
    CreaturePt {
        #[serde(default)]
        filter: CreatureScopeFilter,
        power: i32,
        toughness: i32,
    },
    /// Garruk's emblem grants an ordinary layer-6 keyword to a live creature scope.
    CreatureKeyword {
        #[serde(default)]
        filter: CreatureScopeFilter,
        keyword: Keyword,
    },
    GrantSpellKeyword {
        #[serde(default)]
        filter: super::SpellCastFilter,
        keyword: SpellKeyword,
    },
    /// Ajani Steadfast's emblem protects its controller and their controlled planeswalkers.
    PreventAllButOneDamageToYouAndYourPlaneswalkers,
    /// Teferi, Temporal Archmage and Teferi's Talent grant their controller the permission to
    /// activate planeswalker loyalty abilities at instant timing. The permission lives on the
    /// controller-owned command-zone emblem marker.
    PlaneswalkerLoyaltyInstantTiming,
    /// CR 114.4: an emblem's spell-cast prohibition functions from the command zone. Narset
    /// Transcendent's emblem prohibits its controller's opponents from casting noncreature spells.
    ProhibitSpellCasts(super::SpellCastProhibition),
    /// Tamiyo, Field Researcher's persistent hand-only alternative casting permission.
    /// The casting method also matches Omniscience's mechanic; this provider is an emblem.
    CastSpellsFromHandWithoutPayingManaCost,
}
/// A kind of counter that can sit on a permanent or player (CR 122.1). `Ord` is required so
/// [`crate`] consumers can store counters in a `BTreeMap` for deterministic iteration/serialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CounterKind {
    /// CR 122 +1/+1 counter — adds 1 to power and toughness each (layer 7c). CR 122.3 makes
    /// +1/+1 and -1/-1 counters annihilate, so they keep their own kinds.
    PlusOnePlusOne,
    /// CR 122 -1/-1 counter — subtracts 1 from power and toughness each (layer 7c).
    MinusOneMinusOne,
    /// CR 122.1a: any other +X/+Y or -X/-Y counter, such as Lightning Serpent's +1/+0 counters,
    /// Wall of Resistance's +0/+1 counters and Wall of Roots' -0/-1 counters (layer 7c).
    PowerToughness(PowerToughnessCounter),
    /// CR 122.1b / 613.1f: grants the carried keyword while at least one remains.
    Keyword(Keyword),
    /// CR 122.1d: replaces an untap event by removing one stun counter.
    Stun,
    /// CR 306.5: loyalty counters on planeswalkers.
    Loyalty,
    /// CR 310.4: defense counters on battles.
    Defense,
    /// CR 714: lore counters advance Saga chapter abilities.
    Lore,
    /// CR 702.184: charge counters track Station progress on Spacecraft.
    Charge,
    /// Storage counters on Dreadship Reef, Calciform Pools, and Saltcrusted Steppe.
    Storage,
    /// Quest counters are ordinary named counters used by quest-style threshold cards such as
    /// Earthbender Ascension and Overseer of Vault 76.
    Quest,
    /// Ominous Seas uses this distinct named counter for its draw trigger and Kraken cost.
    Foreshadow,
    /// CR 122.1h: if a permanent with one or more finality counters would go from the
    /// battlefield to a graveyard, it is exiled instead. This is not a keyword counter.
    Finality,
    /// CR 122.1 / 704.5c: a player with ten or more poison counters loses the game.
    Poison,
    /// Replicating Ring's ordinary named upkeep counter.
    Night,
    /// Doom counters used by Lavabrink Floodgates.
    Doom,
    /// Named time counters used by The Millennium Calendar and suspend cards such as Riftwing
    /// Cloudskate (CR 702.62). The name carries no additional behavior by itself.
    Time,
    /// Gemstone Caverns' ordinary named counter; its mana ability interprets the count.
    Luck,
    /// Kaya the Inexorable's reminder counter. The granted ability has an independent lifetime.
    Ghostform,
    /// Bounty Hunter's ordinary named counter (CR 122.1). It has no rules of its own; only
    /// targeting filters such as `ObjectFilter.required_counter` read it.
    Bounty,
    /// The Mercadian depletion lands' ordinary named counter (CR 122.1). It has no rules of its
    /// own; the lands' untap restriction, upkeep removal and mana-ability riders read it.
    Depletion,
    /// Rottenmouth Viper's ordinary named counter (CR 122.1); its own ability counts them. It is
    /// unrelated to the blight keyword action (CR 701.68), which puts -1/-1 counters.
    Blight,
}

impl CounterKind {
    /// Short human-readable label for client display (e.g. in card annotations).
    /// Matches the conventional MTG counter naming ("+1/+1", "-1/-1").
    pub fn label(self) -> String {
        match self {
            CounterKind::PlusOnePlusOne => "+1/+1".into(),
            CounterKind::MinusOneMinusOne => "-1/-1".into(),
            CounterKind::PowerToughness(counter) => counter.label(),
            CounterKind::Keyword(keyword) => keyword.as_str().to_ascii_lowercase(),
            CounterKind::Stun => "stun".into(),
            CounterKind::Loyalty => "loyalty".into(),
            CounterKind::Defense => "defense".into(),
            CounterKind::Lore => "lore".into(),
            CounterKind::Charge => "charge".into(),
            CounterKind::Storage => "storage".into(),
            CounterKind::Quest => "quest".into(),
            CounterKind::Foreshadow => "foreshadow".into(),
            CounterKind::Finality => "finality".into(),
            CounterKind::Poison => "poison".into(),
            CounterKind::Night => "night".into(),
            CounterKind::Doom => "doom".into(),
            CounterKind::Time => "time".into(),
            CounterKind::Luck => "luck".into(),
            CounterKind::Ghostform => "ghostform".into(),
            CounterKind::Bounty => "bounty".into(),
            CounterKind::Depletion => "depletion".into(),
            CounterKind::Blight => "blight".into(),
        }
    }

    /// The power and toughness this counter adds in layer 7c (CR 122.1a, 613.4c), or `None` for
    /// a counter that does not modify power and toughness.
    pub fn power_toughness_delta(self) -> Option<(i32, i32)> {
        match self {
            CounterKind::PlusOnePlusOne => Some((1, 1)),
            CounterKind::MinusOneMinusOne => Some((-1, -1)),
            CounterKind::PowerToughness(counter) => {
                Some((counter.power().into(), counter.toughness().into()))
            }
            _ => None,
        }
    }

    pub fn validate(self) -> Result<(), String> {
        match self {
            CounterKind::Keyword(keyword) if !keyword.can_be_keyword_counter() => Err(format!(
                "{} is not a legal keyword-counter kind under CR 122.1b",
                keyword.as_str()
            )),
            _ => Ok(()),
        }
    }
}

/// A CR 122.1a +X/+Y or -X/-Y counter other than +1/+1 and -1/-1. Both components share a
/// sign, at least one is nonzero, and +1/+1 and -1/-1 are spelled `PlusOnePlusOne` and
/// `MinusOneMinusOne` because CR 122.3 gives those two kinds an extra rule. Deserialization
/// enforces these invariants, so every loaded counter has exactly one spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "PowerToughnessCounterFields")]
pub struct PowerToughnessCounter {
    power: i8,
    toughness: i8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PowerToughnessCounterFields {
    power: i8,
    toughness: i8,
}

impl TryFrom<PowerToughnessCounterFields> for PowerToughnessCounter {
    type Error = String;

    fn try_from(fields: PowerToughnessCounterFields) -> Result<Self, Self::Error> {
        Self::new(fields.power, fields.toughness)
    }
}

impl PowerToughnessCounter {
    pub fn new(power: i8, toughness: i8) -> Result<Self, String> {
        match (power, toughness) {
            (0, 0) => Err("a 0/0 power/toughness counter modifies nothing".into()),
            (1, 1) => Err("a +1/+1 counter is spelled PlusOnePlusOne".into()),
            (-1, -1) => Err("a -1/-1 counter is spelled MinusOneMinusOne".into()),
            _ if (power > 0 && toughness < 0) || (power < 0 && toughness > 0) => Err(format!(
                "CR 122.1a power/toughness counters are +X/+Y or -X/-Y, not mixed signs \
                 ({power}/{toughness})"
            )),
            _ => Ok(Self { power, toughness }),
        }
    }

    pub fn power(self) -> i8 {
        self.power
    }

    pub fn toughness(self) -> i8 {
        self.toughness
    }

    /// The conventional printed name, such as "+1/+0" or "-0/-1".
    pub fn label(self) -> String {
        if self.power < 0 || self.toughness < 0 {
            format!(
                "-{}/-{}",
                self.power.unsigned_abs(),
                self.toughness.unsigned_abs()
            )
        } else {
            format!("+{}/+{}", self.power, self.toughness)
        }
    }
}

/// Counters applied as part of a battlefield-entry event. Keeping these on the proposed entry
/// composes with replacement effects before the permanent exists on the battlefield (CR 122.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterPlacement {
    pub counter: CounterKind,
    pub count: u32,
}

/// Counters a permanent enters with: valid kinds, positive counts and one entry per kind.
fn validate_entry_counters(entry_counters: &[CounterPlacement]) -> Result<(), String> {
    let mut kinds = std::collections::HashSet::new();
    for placement in entry_counters {
        placement.counter.validate()?;
        if placement.count == 0 {
            return Err("entry counter placement count must be positive".into());
        }
        if !kinds.insert(placement.counter) {
            return Err("entry counter placements cannot repeat a counter kind".into());
        }
    }
    Ok(())
}

/// Departure LKI used by Dockworker Drone (Source) and The Ozolith (TriggerObject).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CounterSnapshotSource {
    Source,
    TriggerObject,
}

/// The permanent a [`SpellEffectKind::MoveCounter`] takes its counter from: the ability's source
/// (Explorer's Cache, Simic Fluxmage) or a target (Nesting Grounds, Combine Guildmage).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CounterMoveSource {
    Source,
    Chosen(Box<ObjectFilter>),
}

/// Where an effect is being resolved from. Controls validation that depends on context —
/// e.g. [`EffectSubject::Source`] is only meaningful for an ability bound to a source permanent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectContext {
    /// A spell's `spell_effect` list (no source permanent to self-reference).
    Spell,
    /// An activated or triggered ability bound to a source permanent.
    Ability,
}

/// Battlefield scope for a choice operation that sacrifices the unchosen complement.
/// Liliana, Dreadhorde General uses all permanents; Cataclysmic Gearhulk uses nonland permanents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermanentSacrificeScope {
    AllPermanents,
    NonlandPermanents,
}

/// The bounded relative-power clause shared by Professor Onyx and Crackling Doom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SacrificeRestriction {
    #[default]
    None,
    GreatestPower,
}

impl SacrificeRestriction {
    fn is_none(&self) -> bool {
        *self == Self::None
    }
}

/// The phase that an [`SpellEffectKind::AdditionalCombatPhase`] instruction's phases follow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdditionalPhaseAnchor {
    /// "After this phase": whichever phase is current as the instruction resolves.
    #[default]
    ThisPhase,
    /// "After this main phase": the current phase, only if it is a main phase. Resolving in any
    /// other phase adds nothing; the rest of the stack item still happens (Seize the Day and
    /// Relentless Assault rulings).
    ThisMainPhase,
    /// "After the second main phase this turn" (World at War): the phases wait for that main phase
    /// if it has not begun, and follow it if it is current. Nothing is added once it has ended.
    /// Specialized: no other card this engine can hold names a later phase.
    SecondMainPhase,
}

fn one_combat() -> u32 {
    1
}

fn is_one_combat(count: &u32) -> bool {
    *count == 1
}

impl AdditionalPhaseAnchor {
    pub fn is_this_phase(&self) -> bool {
        *self == Self::ThisPhase
    }
}

/// The permanent affected by an effect that can either refer to its own source or target a
/// chosen permanent. `Source` is auto-bound and does not target in the CR 115 sense;
/// `Chosen` carries the filter for a genuine chosen target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectSubject {
    Source,
    /// The object the source Aura or Equipment is currently attached to. This is an untargeted
    /// rules reference ("enchanted creature" / "equipped creature"), not a CR 115 target.
    AttachedObject,
    /// The distinct permanent named by the trigger event. This is an untargeted rules reference
    /// (for example, the blocking creature affected by flanking), not a CR 115 target.
    TriggerObject,
    /// The exact generation-bound object published by the immediately preceding compatible
    /// single-object instruction. This is an untargeted CR 608 reference and may name an object
    /// outside the battlefield; battlefield-only consumers still require it to remain there.
    PreviousEffectObject,
    /// The complete exact-generation receipt cohort from the bound compatible instruction: the
    /// tokens it created, for counters and Equipment, or a token-copy batch, for the approved Haste
    /// modifier and one delayed cohort Exile. Single-object references keep using
    /// `PreviousEffectObject`.
    PreviousEffectObjects,
    Chosen(Box<ObjectFilter>),
    /// Source-only name resolved against the declaring CardProgram's target-alias table.
    /// The Program compiler consumes this marker before producing executable instructions.
    TargetAlias(String),
}

/// What the tokens of one [`SpellEffectKind::CreateAttachedTokens`] instruction enter attached to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachedTokenHosts {
    /// "attached to target creature", "attached to it": one token for each permanent the subject
    /// names, so a target group of several creatures gets one each (Become Brutes).
    Subject(EffectSubject),
    /// "For each creature your opponents control, create a ... attached to that creature": one
    /// token for each creature matching as the instruction is performed (Asinine Antics, Twisted
    /// Sewer-Witch). Untargeted.
    Each(CreatureScopeFilter),
}

/// Which exact permanents one turn-scoped exile-instead replacement watches (CR 614.1a).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExileInsteadSubject {
    /// The CR 115 target this effect shares with its targeting group ("that creature"). The
    /// replacement exists even if the paired damage is prevented. Cards: Lava Coil, Scorching
    /// Dragonfire.
    Target(ObjectFilter),
    /// Each exact permanent incarnation in the bound `DamagedPermanents` Program receipt that
    /// matches this filter ("a creature dealt damage this way"). Not a target: a player or a
    /// permanent dealt no damage (prevented, or a stale target) gains nothing, and a redirected
    /// recipient is watched because the receipt records the actual recipients. Cards:
    /// Annihilating Fire, Pillar of Flame, Anger of the Gods, Underworld Fires.
    DealtDamageThisWay(ObjectFilter),
}

impl ExileInsteadSubject {
    /// A damage receipt names battlefield permanents only, so its filter selects among them;
    /// players and non-permanent kinds have no receipt meaning.
    pub(crate) fn validate_receipt_filter(filter: &ObjectFilter) -> Result<(), String> {
        filter.validate_characteristic_constraints()?;
        if !filter.all_terminal_filters_match(|leaf| {
            matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
        }) {
            return Err("DealtDamageThisWay filter must select Creature or AnyPermanent".into());
        }
        Ok(())
    }
}

/// CR 707: Colorstorm Stallion copies its ability source, Cackling Counterpart copies one chosen
/// permanent, and Mirrorworks copies the exact permanent observed by its entry trigger. Keep these
/// distinct so event and source references never acquire targets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenCopySource {
    Source,
    /// CR 702.128a / 702.129a: "a copy of this card" for a graveyard ability whose cost exiled the
    /// card. The copy has the card's printed values, never those of an object it was before.
    /// Embalm and eternalize share this source.
    SourceCard,
    /// The exact single permanent supplied by a compatible trigger event. Mirrorworks needs the
    /// entering artifact, including its event-time generation if it later leaves or blinks.
    TriggerObject,
    /// The current permanent card linked to a paired Exile ability on this exact source
    /// incarnation and copy occurrence. Mimic Vat, Prototype Portal, and Soul Foundry all read
    /// their linked Exile card when the activated copy ability resolves.
    LinkedExile {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
    },
    /// The one permanent the bound instruction returned or chose, when `matching` holds for it as
    /// the copy is made. Coiling Rebirth: "if that creature isn't legendary, create a token
    /// that's a copy of that creature". Program-only: the result needs a named input.
    PreviousEffectObject {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        matching: Option<Box<ObjectFilter>>,
    },
    /// "For each card exiled this way, create a token that's a copy of it": every card the bound
    /// instruction exiled that is still in exile. Each token has its card's printed values, and
    /// all of them enter together. Program-only. Foggy Swamp Visions.
    ExiledCards,
    Chosen(Box<ObjectFilter>),
}

/// What a [`SpellEffectKind::BecomeCopy`] copies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CopiedObject {
    /// A target permanent (The Mycosynth Gardens, Shuri, Wakandan Inventor).
    Permanent(Box<ObjectFilter>),
    /// A target card in a graveyard (Likeness Looter, Shifting Woodland). It has its printed
    /// values, whatever it was before it was put there.
    GraveyardCard(Box<GraveyardFilter>),
    /// "You may have [this] become a copy of a card exiled with it": one matching card of the
    /// source's linked Exile set, chosen as this resolves (CR 607.2a). The cards stay linked.
    /// Lazav, Wearer of Faces.
    LinkedExiledCard {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
        filter: ZoneCardFilter,
    },
    /// "You may choose a creature card from among them": one matching card the trigger event put
    /// into exile and that is still there, chosen as this resolves. Kaya, Spirits' Justice.
    TriggerExiledCard { filter: ZoneCardFilter },
    /// "that spell": the spell whose cast triggered this ability, as it is on the stack or as it
    /// last was there (CR 608.2h). The Myriad Pools.
    TriggeringSpell,
}

/// Which finite creature-subtype operation a copy exception applies after copying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenCopySubtypeMode {
    /// Add these creature subtypes while preserving existing ones (Kaya's Spirit copy).
    Add,
    /// Replace all copied creature subtypes with these (The Scarab God's Zombie copy).
    Replace,
}

/// One closed creature-subtype adjustment for token copies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenCopyCreatureSubtypeChange {
    pub mode: TokenCopySubtypeMode,
    pub subtypes: Vec<String>,
}

/// Fixed, copiable-characteristic exceptions applied while constructing a token copy.
///
/// This intentionally excludes arbitrary type-line changes, continuous modifiers, and general
/// effect programs. Omitted color and P/T overrides preserve the source's copied values; an
/// explicit empty color override means colorless. Kaya, Intangible Slayer uses White 1/1 Creature
/// Spirit with Flying, and The Scarab God establishes a Black 4/4 Zombie replacement shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenCopyException {
    /// Exact color override. `None` preserves copied color values; `Some([])` means colorless.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<Color>>,
    /// Nonnegative fixed base power; pair both values to replace copied P/T and its CDA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<i32>,
    /// Nonnegative fixed base toughness; pair both values to replace copied P/T and its CDA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toughness: Option<i32>,
    /// Remove only the Legendary supertype while retaining all other copied values.
    #[serde(default)]
    pub remove_legendary: bool,
    /// "except it's legendary" (Adagia, Windswept Bastion): add only the Legendary supertype.
    #[serde(default, skip_serializing_if = "is_false")]
    pub add_legendary: bool,
    /// CR 702.128a / 707.9b: the copy has no mana cost, so its mana value is 0.
    #[serde(default, skip_serializing_if = "is_false")]
    pub no_mana_cost: bool,
    /// Card types added to the copied type line.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_card_types: Vec<PermanentTypeFilter>,
    /// Optional creature-subtype operation. `None` preserves copied creature subtypes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creature_subtypes: Option<TokenCopyCreatureSubtypeChange>,
    /// Copiable keyword abilities added to the copy.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_keywords: Vec<Keyword>,
    /// Copiable triggered abilities added to the copy (CR 707.9a), as in "The copy gains haste and
    /// 'At the beginning of the end step, sacrifice this token.'" (Choreographed Sparks). Each
    /// publishes on the face that authored the exception, like one of that face's own abilities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_triggered_abilities: Vec<TriggeredAbilityDef>,
}

impl TokenCopyException {
    pub(crate) fn validate(&self) -> Result<(), String> {
        match (self.power, self.toughness) {
            (Some(power), Some(toughness)) if power < 0 || toughness < 0 => {
                return Err("token copy exception power and toughness must be nonnegative".into());
            }
            (Some(_), None) | (None, Some(_)) => {
                return Err(
                    "token copy exception power and toughness must be specified together".into(),
                );
            }
            _ => {}
        }
        if self.remove_legendary && self.add_legendary {
            return Err("a copy exception cannot both add and remove Legendary".into());
        }
        if let Some(colors) = &self.colors {
            if colors
                .iter()
                .enumerate()
                .any(|(index, color)| colors[..index].contains(color))
            {
                return Err("token copy exception colors must be distinct".into());
            }
        }
        if self
            .added_card_types
            .iter()
            .enumerate()
            .any(|(index, card_type)| self.added_card_types[..index].contains(card_type))
        {
            return Err("token copy exception card types must be distinct".into());
        }
        if let Some(change) = &self.creature_subtypes {
            if change.subtypes.is_empty() {
                return Err(
                    "token copy creature-subtype change requires at least one subtype".into(),
                );
            }
            if change
                .subtypes
                .iter()
                .any(|subtype| !crate::card_def::is_creature_type(subtype))
            {
                return Err(
                    "token copy creature-subtype change requires known creature subtypes".into(),
                );
            }
            if change
                .subtypes
                .iter()
                .enumerate()
                .any(|(index, subtype)| change.subtypes[..index].contains(subtype))
            {
                return Err("token copy creature-subtype change requires distinct subtypes".into());
            }
        }
        if self
            .added_keywords
            .iter()
            .enumerate()
            .any(|(index, keyword)| self.added_keywords[..index].contains(keyword))
        {
            return Err("token copy exception keywords must be distinct".into());
        }
        for ability in &self.added_triggered_abilities {
            ability.reject_unowned_authored_program()?;
            ability.validate_shape()?;
            // The registry's walks over nested abilities (tokens, mana, linked cards) do not enter
            // copy exceptions, so an added ability holds only effects with none of those.
            if ability.modal.is_some()
                || ability.targeting.is_some()
                || ability.intervening_if.is_some()
                || ability.while_condition.is_some()
                || ability.trigger.is_delayed_only()
                || matches!(ability.trigger, TriggerCondition::SagaChapter { .. })
                // Two copy effects can add the same ability twice, and its uses are not told apart.
                || ability.triggers_only_once
                || ability.max_triggers_per_turn.is_some()
                || ability.once_each_turn_action
                || ability.effect.is_empty()
                || !ability.effect.iter().all(|effect| {
                    matches!(
                        effect,
                        SpellEffectKind::Sacrifice {
                            subject: EffectSubject::Source
                        } | SpellEffectKind::Draw {
                            who: PlayerRecipient::Controller,
                            count: Amount::Fixed(_),
                        }
                    )
                })
            {
                return Err(
                    "a copy exception adds only untargeted triggered abilities that sacrifice the \
                     copy or draw a fixed number of cards"
                        .into(),
                );
            }
        }
        Ok(())
    }
}

/// Additional legality applied to a public battlefield-permanent choice. The ordinary
/// [`ObjectFilter`] still owns characteristics and controller scope; constraints compose facts
/// involving another object already bound to the resolving stack item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermanentChoiceConstraint {
    /// CR 301.5 / 608.2d / 701.3: the chosen permanent must be an Equipment that can currently
    /// attach to the referenced creature. Vow to Erebor uses this to avoid offering impossible
    /// resolution choices without turning the Equipment into a target.
    EquipmentAttachableTo { recipient: ConditionObjectRef },
    /// "One of the other creatures": the chosen permanent must be one the resolving ability's
    /// trigger event observed as a group, and still be the same object (CR 400.7). Requires a
    /// trigger that supplies a group, such as a `OneOrMore` entry (Frantic Scapegoat).
    AmongTriggerObjects,
    /// CR 608.2d / 701.60d: the chosen permanent must be one that suspecting would change: a
    /// creature that isn't suspected and that no effect says can't become suspected.
    CanBecomeSuspected,
}

/// A battlefield attachment subtype that an effect may enumerate through the authoritative
/// attachment-recipient relation. Aura and Equipment are deliberately distinct: both
/// attach to another game entity, but they have different legality and state-based actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttachmentKind {
    Aura,
    Equipment,
}

/// OR-combined attachment kinds for effects that act on the current attachments of one object.
/// Turn to Slag selects Equipment; Flickerform and Rhuk, Hexgold Nabber establish reuse across
/// Aura and Equipment cohorts. Empty and duplicate filters are rejected at registry load.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentFilter {
    pub kinds: Vec<AttachmentKind>,
}

impl AttachmentFilter {
    fn validate(&self) -> Result<(), String> {
        if self.kinds.is_empty() {
            return Err("attachment filter requires at least one kind".into());
        }
        if self
            .kinds
            .iter()
            .enumerate()
            .any(|(index, kind)| self.kinds[..index].contains(kind))
        {
            return Err("attachment filter cannot contain duplicate kinds".into());
        }
        Ok(())
    }
}

/// The quantity an affine [`SpellEffectKind::PumpTarget`] or [`SpellEffectKind::PumpAll`] bonus
/// scales from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// ZoneCardFilter is embedded in the existing public Amount/CountExpression shape.  The
// legendary-search predicate adds one Vec-sized field to that already-established variant;
// keep the representation stable rather than boxing an unrelated, widely-used amount type.
#[allow(clippy::large_enum_variant)]
pub enum PtScaleBasis {
    /// Resolve an ordinary nonnegative effect amount. Growth Cycle and Lavakin Brawler are the
    /// first spell and triggered-ability users.
    Amount(Amount),
    /// Snapshot the affected creature's current signed characteristic as the effect applies.
    /// Mightform Harmonizer and Unleash Fury use power; the signed form preserves CR 107.1b's
    /// exception for doubling a negative power or toughness.
    Subject(PowerToughnessCharacteristic),
}

/// An affine P/T bonus applied by [`SpellEffectKind::PumpTarget`] or [`SpellEffectKind::PumpAll`]
/// (read through [`SpellEffectKind::pt_scale`]): resolve `basis`, multiply it by
/// the signed per-unit deltas, then add those results to the effect's fixed P/T bonus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtScale {
    pub basis: PtScaleBasis,
    pub power_per_unit: i32,
    pub toughness_per_unit: i32,
}

impl PtScale {
    pub(crate) fn amount(&self) -> Option<&Amount> {
        match &self.basis {
            PtScaleBasis::Amount(amount) => Some(amount),
            PtScaleBasis::Subject(_) => None,
        }
    }

    fn validate_effect(&self, context: EffectContext) -> Result<(), String> {
        if self.power_per_unit == 0 && self.toughness_per_unit == 0 {
            return Err("P/T scale requires a nonzero per-unit modifier".into());
        }
        if let Some(amount) = self.amount() {
            amount.validate_effect(context)?;
        }
        Ok(())
    }
}

/// The two distinct CR face-change actions. Transform toggles an eligible double-faced
/// permanent; flip changes an unflipped Kamigawa flip permanent to its flipped status once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaceChangeAction {
    Transform,
    Flip,
}

impl Default for EffectSubject {
    fn default() -> Self {
        Self::Chosen(Box::new(ObjectFilter::default_creature()))
    }
}

fn default_delayed_trigger_subject() -> Option<EffectSubject> {
    Some(EffectSubject::default())
}

/// CR 508.1c-d / 509.1b-c: the cumulative combat restrictions and requirements a creature is
/// subject to. Restrictions are shared by Argothian Sprite, Verdant Outrider, Rampaging Ceratops
/// and the Faerie created by Into the Fae Court; requirements by Juggernaut, Crazed Goblin and
/// Vinebred Brawler. Every source (printed, granted by an Aura or a resolving spell) reaches
/// combat legality through this one value, so ability loss (CR 613.1f) removes requirements and
/// restrictions alike. Filters describe creatures, not targets; shroud and hexproof do not
/// participate in blocking legality.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CombatRestriction {
    #[serde(default)]
    pub cant_attack: bool,
    #[serde(default)]
    pub cant_block: bool,
    #[serde(default)]
    pub cant_be_blocked: bool,
    #[serde(default)]
    pub cant_be_blocked_by: Vec<ObjectFilter>,
    #[serde(default)]
    pub cant_block_creatures_matching: Vec<ObjectFilter>,
    /// Bounds apply only to nonempty blocker groups. Menace contributes a minimum of two.
    #[serde(default)]
    pub minimum_blockers: Option<u32>,
    #[serde(default)]
    pub maximum_blockers: Option<u32>,
    /// CR 508.1d requirement: "attacks each combat if able". Its controller's attack declaration
    /// must obey the maximum number of requirements possible without disobeying a restriction or
    /// paying an attack cost.
    #[serde(default)]
    pub must_attack: bool,
    /// CR 509.1c requirement: "blocks each combat if able".
    #[serde(default)]
    pub must_block: bool,
    /// CR 509.1c requirement on the defending player while this creature attacks: "must be
    /// blocked if able". One legal blocker obeys it; additional blockers are optional (Gaea's
    /// Protector rulings, 2018-04-27). Gaea's Protector, Vinebred Brawler, Irresistible Prey.
    #[serde(default)]
    pub must_be_blocked: bool,
    /// CR 509.1c requirements on each matching creature the defending player controls, while this
    /// creature attacks: "all creatures able to block this creature do so" (Lure, Taunting Elf) is
    /// `[(kind: Creature)]`; Marble Priest names only Walls and Talruum Piper only creatures with
    /// flying. Each entry is its own requirement, so two such effects count twice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub must_be_blocked_by_all: Vec<ObjectFilter>,
}

impl CombatRestriction {
    /// Public descriptions consumed by the existing generic rules-annotation display.
    pub fn labels(&self) -> Vec<String> {
        let mut labels = Vec::new();
        if self.cant_attack {
            labels.push("Can't attack".into());
        }
        if self.cant_block {
            labels.push("Can't block".into());
        }
        if self.cant_be_blocked || self.maximum_blockers == Some(0) {
            labels.push("Can't be blocked".into());
        }
        for filter in &self.cant_be_blocked_by {
            labels.push(format!(
                "Can't be blocked by {}",
                combat_creature_description(filter)
            ));
        }
        for filter in &self.cant_block_creatures_matching {
            labels.push(format!(
                "Can't block {}",
                combat_creature_description(filter)
            ));
        }
        if let Some(minimum) = self.minimum_blockers.filter(|min| *min > 1) {
            labels.push(format!(
                "Can't be blocked except by {minimum} or more creatures"
            ));
        }
        if let Some(maximum) = self.maximum_blockers.filter(|max| *max > 0) {
            labels.push(format!(
                "Can't be blocked by more than {maximum} {}",
                if maximum == 1 {
                    "creature"
                } else {
                    "creatures"
                }
            ));
        }
        if self.must_attack {
            labels.push("Attacks each combat if able".into());
        }
        if self.must_block {
            labels.push("Blocks each combat if able".into());
        }
        if self.must_be_blocked {
            labels.push("Must be blocked if able".into());
        }
        for filter in &self.must_be_blocked_by_all {
            labels.push(format!(
                "All {} able to block this do so",
                combat_creature_description(filter)
            ));
        }
        let mut unique = Vec::new();
        for label in labels {
            if !unique.contains(&label) {
                unique.push(label);
            }
        }
        unique
    }

    pub fn is_empty(&self) -> bool {
        !self.cant_attack
            && !self.cant_block
            && !self.cant_be_blocked
            && self.cant_be_blocked_by.is_empty()
            && self.cant_block_creatures_matching.is_empty()
            && self.minimum_blockers.is_none()
            && self.maximum_blockers.is_none()
            && !self.must_attack
            && !self.must_block
            && !self.must_be_blocked
            && self.must_be_blocked_by_all.is_empty()
    }

    pub fn combine(&mut self, other: &Self) {
        self.cant_attack |= other.cant_attack;
        self.cant_block |= other.cant_block;
        self.cant_be_blocked |= other.cant_be_blocked;
        self.cant_be_blocked_by
            .extend(other.cant_be_blocked_by.iter().cloned());
        self.cant_block_creatures_matching
            .extend(other.cant_block_creatures_matching.iter().cloned());
        self.minimum_blockers = self
            .minimum_blockers
            .into_iter()
            .chain(other.minimum_blockers)
            .max();
        self.maximum_blockers = self
            .maximum_blockers
            .into_iter()
            .chain(other.maximum_blockers)
            .min();
        self.must_attack |= other.must_attack;
        self.must_block |= other.must_block;
        self.must_be_blocked |= other.must_be_blocked;
        self.must_be_blocked_by_all
            .extend(other.must_be_blocked_by_all.iter().cloned());
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.is_empty() {
            return Err(
                "combat restriction requires at least one restriction or requirement".into(),
            );
        }
        if self.minimum_blockers == Some(0)
            || self
                .minimum_blockers
                .zip(self.maximum_blockers)
                .is_some_and(|(min, max)| min > max)
        {
            return Err("invalid authored blocker count bounds".into());
        }
        for filter in self
            .cant_be_blocked_by
            .iter()
            .chain(&self.cant_block_creatures_matching)
            .chain(&self.must_be_blocked_by_all)
        {
            filter.validate_characteristic_constraints()?;
            if !filter.all_terminal_filters_match(|leaf| {
                leaf.kind == TargetKind::Creature
                    && leaf.controller == TargetController::Any
                    && leaf.owner == super::TargetOwner::Any
                    && leaf.excluded_objects.is_empty()
                    && leaf.tapped_for_source_keyword.is_none()
                    && leaf.combat_role.is_none()
                    && leaf.tapped.is_none()
            }) {
                return Err("combat predicates require creature characteristics without owner, controller, source, tapped or combat-role selectors".into());
            }
        }
        Ok(())
    }
}

fn combat_creature_description(filter: &ObjectFilter) -> String {
    if let Some(branches) = &filter.any_of {
        return branches
            .iter()
            .map(combat_creature_description)
            .collect::<Vec<_>>()
            .join(" or ");
    }
    let mut clauses = Vec::new();
    if !filter.permanent_types.is_empty() {
        clauses.push(format!(
            "with type {}",
            filter
                .permanent_types
                .iter()
                .map(|kind| format!("{kind:?}"))
                .collect::<Vec<_>>()
                .join(" or ")
        ));
    }
    for kind in &filter.excluded_permanent_types {
        clauses.push(format!("that aren't {kind:?}s").to_lowercase());
    }
    if let Some(color) = filter.is_color {
        clauses.push(format!("that are {color:?}").to_lowercase());
    }
    if let Some(color) = filter.not_color {
        clauses.push(format!("that aren't {color:?}").to_lowercase());
    }
    for subtype in &filter.required_subtypes {
        clauses.push(format!("with subtype {subtype}"));
    }
    for subtype in &filter.excluded_subtypes {
        clauses.push(format!("without subtype {subtype}"));
    }
    for keyword in &filter.required_keywords {
        clauses.push(format!("with {}", keyword.as_str().to_lowercase()));
    }
    for keyword in &filter.excluded_keywords {
        clauses.push(format!("without {}", keyword.as_str().to_lowercase()));
    }
    if let Some(enchanted) = filter.enchanted {
        clauses.push(if enchanted {
            "that are enchanted".into()
        } else {
            "that aren't enchanted".into()
        });
    }
    if let Some(comparison) = filter.power {
        let (value, bound) = match comparison {
            super::PowerComparison::AtLeast(value) => (value, "more"),
            super::PowerComparison::AtMost(value) => (value, "less"),
        };
        clauses.push(format!("with power {value} or {bound}"));
    }
    if clauses.is_empty() {
        "creatures".into()
    } else {
        format!("creatures {}", clauses.join(" and "))
    }
}

/// Which creature(s) receive a resolving [`CombatRestriction`]. `Matching` is deliberately
/// dynamic: rule-changing effects such as Destructive Tampering continuously re-evaluate which
/// creatures lack Flying, including creatures entering after the spell resolves (CR 611.2c).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatRestrictionScope {
    Source,
    Chosen(ObjectFilter),
    Matching(ObjectFilter),
    /// Every token the bound earlier Program step created: Howlsquad Heavy's "That token attacks
    /// this combat if able". An effect that multiplies the tokens binds each of them.
    CreatedTokens,
}

/// How long a resolving [`CombatRestriction`] applies.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatRestrictionDuration {
    #[default]
    UntilEndOfTurn,
    /// "This combat": ends with the current combat phase, so an additional combat phase that turn
    /// is unaffected (CR 500.8, 511.3).
    UntilEndOfCombat,
}

impl CombatRestrictionDuration {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Where a battlefield permanent is placed in its owner's library.
///
/// `Shuffle` means the permanent is moved first and the complete library is then shuffled.
/// Totally Lost and Griptide use `Top`; Deglamer and Unravel the Aether use `Shuffle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryPlacement {
    Top,
    SecondFromTop,
    Bottom,
    Shuffle,
    /// The targeted object's owner makes a logged resolution-time choice. Uncharted Voyage and
    /// Riverwalk Technique share this owner-relative placement primitive.
    OwnerChoiceTopOrBottom,
    /// Lost Days: the targeted object's owner chooses second from the top or bottom.
    OwnerChoiceSecondFromTopOrBottom,
}

/// Where a spell card goes when an instruction removes it from the stack without resolving it.
///
/// A countered spell goes to its owner's graveyard (CR 701.6a) unless the counter's own "If that
/// spell is countered this way, put it ... instead" text replaces that destination (CR 614.1a):
/// Dissipate and Void Shatter use `Exile`, Remand `OwnersHand`, Lapse of Certainty and Memory
/// Lapse `OwnersLibraryTop`, Spell Crumple `OwnersLibraryBottom`. A spell's own leave-the-stack
/// replacement (flashback, harmonize; CR 702.34a) still exiles it instead of any destination
/// here, and a copy of a spell ceases to exist wherever it would go (CR 707.10a, 704.5e).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SpellCardDestination {
    #[default]
    Graveyard,
    Exile,
    OwnersHand,
    OwnersLibraryTop,
    OwnersLibraryBottom,
}

impl SpellCardDestination {
    /// Whether moving a card to this destination can involve a choice before the move (the
    /// CR 903.9b commander replacement applies only to hand and library destinations).
    pub fn is_owner_hand_or_library(self) -> bool {
        matches!(
            self,
            Self::OwnersHand | Self::OwnersLibraryTop | Self::OwnersLibraryBottom
        )
    }
}

/// How cards left over from a bounded library look are placed on the bottom.
///
/// While the cast-cost condition holds, the controller may put one of the moving cards with at most
/// this mana value onto the battlefield instead. The choice is made on resolution, and every card
/// still leaves its zone in one event (Back for Seconds).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneToBattlefieldInstead {
    pub condition: CastCostReceiptCondition,
    pub max_mana_value: u32,
}

/// Brightwood Tracker uses `Random`; Commune with Nature uses `Chosen`. `Random` randomizes only
/// the looked-at cohort, not the complete library, so it is deliberately distinct from
/// [`LibraryPlacement::Shuffle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryBottomOrder {
    Random,
    Chosen,
    /// Leave the other cards where they are because the next instruction shuffles the library
    /// (Thunderous Debut).
    Unmoved,
}

/// How unselected cards from a private battlefield look remain in their library.
/// Into the Wilds keeps its unselected top land in place; Deploy the Gatewatch randomizes its
/// unselected looked-at planeswalkers to the bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryLookRemainderPolicy {
    KeepPosition,
    RandomBottom,
    /// Every looked-at card that didn't enter goes to the looking player's hand, unrevealed and
    /// without being drawn (CR 121.5). Wickerfolk Thresher (one land) and Genesis Ultimatum (any
    /// number of permanents from five) print this.
    Hand,
}

/// What a player does after revealing a top library card that matches
/// [`SpellEffectKind::RevealTopCard`]'s filter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealedTopMatchedAction {
    /// Put that card into their hand, which isn't a draw (CR 121.5).
    #[default]
    PutIntoHand,
    /// Draw a card.
    Draw,
}

impl RevealedTopMatchedAction {
    fn is_put_into_hand(&self) -> bool {
        *self == Self::PutIntoHand
    }
}

/// Where [`SpellEffectKind::LookTopCardMayMove`] puts the looked-at card its controller chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LookedTopCardDestination {
    /// "You may reveal it and put it into your hand" (Narset Transcendent, Domri Rade).
    RevealedToHand,
    /// "You may exile that card" (Puresight Merrow). Exile is public (CR 406.3).
    Exile,
}

/// Esper Maduin leaves an unmatched public top card in place. Ajani, Sleeper Agent instead
/// offers to put that one unmatched card on the bottom; matching cards still go to hand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealedTopUnmatchedPolicy {
    #[default]
    KeepTop,
    MayPutBottom,
}

impl RevealedTopUnmatchedPolicy {
    fn is_keep_top(&self) -> bool {
        *self == Self::KeepTop
    }
}

/// Rules meaning attached to a top-library partition.
///
/// `Surveil` is the CR 701.25 keyword action and therefore emits the corresponding completed
/// game event. `Look` covers nonkeyword instructions such as Gutless Plunderer that use the same
/// private partition machinery without counting as surveilling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryPartitionKind {
    Surveil,
    Look,
}

/// The semantic action after choosing hand cards. Exile never counts as discarding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandCardAction {
    Discard,
    Exile,
    /// A private choice used only by an explicit ability that puts a card onto the battlefield.
    /// Generic target-hand instructions must reject this action.
    PutOntoBattlefield,
}

/// Who chooses cards for a hand instruction.
///
/// CR 701.9b makes the affected player the default chooser. Coercion and Thoughtseize override
/// that default by instructing their controller to choose, while Hymn to Tourach uses a seeded
/// random choice. Keeping these as typed modes prevents hand visibility from being inferred by
/// the client or relay.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandCardChooser {
    #[default]
    AffectedPlayer,
    Controller,
    Random,
}

/// "You may cast that card for as long as it remains exiled, and mana of any type can be spent to
/// cast it." Covetous Urge grants it always; Cruelclaw's Heist only when its gift was promised.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExiledCardCastPermission {
    #[serde(default, skip_serializing_if = "ManaSpendPermission::is_none")]
    pub mana: ManaSpendPermission,
    /// The permission exists only when the resolving spell's receipt satisfies this condition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_cost: Option<CastCostReceiptCondition>,
}

/// Who is authorized to see a hidden-hand cohort while a controller-selected hand effect is
/// parked for its resolution choice. The default is fail-closed: cards such as Cracked Skull say
/// "look" and show the hand only to the chooser, while Coercion, Thoughtseize, and Aggressive
/// Negotiations explicitly reveal the hand to every player (CR 701.20).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandChoiceVisibility {
    #[default]
    PrivateLook,
    PublicReveal,
}

/// Untargeted discard quantity, shared by Stoke Genius and Dangerous Wager.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiscardQuantity {
    /// The affected player may discard none, or exactly this many cards (never a partial cohort).
    /// Used by the typed resolution runner; unlike `UpTo`, this preserves an all-or-nothing choice.
    OptionalExact(u32),
    /// Tersa Lightshatter: choose zero through this maximum, clamped to the current hand.
    UpTo(u32),
    /// Flux / Steal the Show: every cardinality, including zero, is a legal choice.
    AnyNumber,
    Exact(u32),
    All,
    /// Winternight Stories (creature) and Thirst for Knowledge (artifact), CR 118.12a.
    UnlessOne {
        count: u32,
        filter: ZoneCardFilter,
    },
}

/// A fixed protection quality or an engine-authored list chosen as the effect resolves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtectionGrant {
    Fixed(ProtectionQuality),
    Choose(Vec<ProtectionQuality>),
}

/// A single optional or mandatory cost offered while an effect resolves (CR 118.12, 608.2d/g).
/// The initial branch vocabulary deliberately has one cost per branch, which covers alternate
/// sacrifice/discard branches without introducing partial multi-cost payment state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionCost {
    /// Foggy Swamp Vinebender and Waterbending Lesson share the CR 701.67 payment operation.
    Waterbend(ManaCost),
    /// Dream Seizer and Blighted Blackthorn: all N counters on one controlled creature.
    Blight {
        count: u32,
    },
    /// A labeled mandatory/optional branch with no payment. Used by generic resolution choices
    /// whose consequence is encoded by the parent effect, such as choosing a protection quality.
    None,
    Mana(ManaCost),
    DiscardCard {
        #[serde(default)]
        filter: Option<CardTypeFilter>,
    },
    /// Exactly `count` nontargeted cards from the payer's graveyard, exiled together (CR 118.12):
    /// Heated Argument's one card and forage's three (CR 701.61a, Bushy Bodyguard).
    ExileGraveyardCards {
        #[serde(default = "one")]
        count: u32,
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
    },
    /// CR 701.59a: exile any number of cards from the payer's graveyard with total mana value
    /// `minimum` or greater. A payer who can't reach it can't choose to (CR 701.59b). Evidence
    /// Examiner and Surveillance Monitor.
    CollectEvidence {
        minimum: u32,
    },
    /// Manhole Missile, Fire Prophecy, and Volcanic Spite: exactly one nontargeted card from
    /// the payer's hand goes to the bottom of its owner's library (CR 118.12).
    PutHandCardOnLibraryBottom,
    /// Ward—Pay N life (Gev, Scaled Scorch; Zul Ashur, Lich Lord). A player may pay only when
    /// their life total is at least `amount`; paying to exactly 0 is allowed (CR 119.4).
    PayLife {
        amount: u32,
    },
    SacrificePermanent {
        filter: ObjectFilter,
        /// Servant of the Stinger pays with its own incarnation; Crypt Lurker can pay with
        /// any matching permanent. This is a payment restriction, never a target.
        #[serde(default)]
        source_only: bool,
    },
    TapPermanents {
        count: u32,
        filter: ObjectFilter,
        #[serde(default)]
        exclude_source: bool,
    },
}

impl ResolutionCost {
    /// Public payment wording shared by flat branches, Program `Choose` branches and Ward
    /// prompts. `None` has no payment of its own; its consumer labels the branch body instead.
    pub fn payment_label(&self) -> Option<String> {
        Some(match self {
            Self::None => return None,
            Self::Waterbend(cost) => format!("Waterbend {cost}"),
            Self::Blight { count } => format!("Blight {count}"),
            Self::Mana(cost) => format!("Pay {cost}"),
            Self::PayLife { amount } => format!("Pay {amount} life"),
            Self::DiscardCard {
                filter: Some(CardTypeFilter::Creature),
            } => "Discard a creature card".into(),
            Self::DiscardCard { .. } => "Discard a card".into(),
            Self::ExileGraveyardCards { count: 1, .. } => "Exile a card from your graveyard".into(),
            Self::ExileGraveyardCards { count, .. } => {
                format!("Exile {count} cards from your graveyard")
            }
            Self::CollectEvidence { minimum } => format!("Collect evidence {minimum}"),
            Self::PutHandCardOnLibraryBottom => {
                "Put a card from your hand on the bottom of your library".into()
            }
            Self::SacrificePermanent { filter, .. } => format!(
                "Sacrifice {}",
                super::target_prompt::payment_permanent(filter)
                    .unwrap_or_else(|| "a permanent".into())
            ),
            Self::TapPermanents { count, .. } => format!("Tap {count} permanent(s)"),
        })
    }

    /// CR 702.21a: a ward cost is paid through the shared resolution-cost payment service.
    /// Admit only the ward costs printed on shipped cards: fixed mana (Thorin Oakenshield),
    /// discarding a card (Sunset Saboteur), paying life (Zul Ashur, Lich Lord) and sacrificing one
    /// of the payer's permanents (Ygra, Eater of All). Ward's payment has no source object, so a
    /// sacrifice cannot be tied to one.
    pub fn validate_ward_cost(&self) -> Result<(), String> {
        match self {
            Self::Mana(cost)
                if !cost.pips.is_empty()
                    && cost.mana_value() > 0
                    && !cost
                        .pips
                        .iter()
                        .any(|pip| matches!(pip, crate::ManaSymbol::X)) =>
            {
                Ok(())
            }
            Self::Mana(_) => {
                Err("Ward mana cost must be nonempty, nonzero, and cannot contain X".into())
            }
            Self::DiscardCard { filter: None } => Ok(()),
            Self::DiscardCard { .. } => {
                Err("Ward discard costs are unfiltered; no printed ward filters its discard".into())
            }
            Self::PayLife { amount: 0 } => Err("Ward life payment must be at least 1".into()),
            Self::PayLife { .. } => Ok(()),
            Self::SacrificePermanent {
                filter,
                source_only: false,
            } if !filter.has_source_relation() => validate_resolution_sacrifice_cost(filter, false),
            Self::Waterbend(_)
            | Self::None
            | Self::Blight { .. }
            | Self::ExileGraveyardCards { .. }
            | Self::CollectEvidence { .. }
            | Self::PutHandCardOnLibraryBottom
            | Self::SacrificePermanent { .. }
            | Self::TapPermanents { .. } => Err(
                "Ward supports only mana, discard-card, pay-life, and unrelated sacrifice costs"
                    .into(),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolutionBranchDef {
    pub branch_id: ChoiceId,
    #[serde(default)]
    pub presentation: ChoicePresentation,
    /// Engine-derived wording for runtime-only synthetic choices. It cannot be authored in RON.
    #[serde(skip)]
    pub runtime_fallback: Option<String>,
    pub cost: ResolutionCost,
    #[serde(default)]
    pub requirement: ResolutionBranchRequirement,
    #[serde(default)]
    pub effects: Vec<SpellEffectKind>,
}

impl ResolutionBranchDef {
    pub fn fallback_label(&self) -> String {
        if let Some(fallback) = &self.runtime_fallback {
            return fallback.clone();
        }
        match &self.cost {
            // Flat legacy definitions reject this cost, but keep the public formatter total when
            // called directly on an invalid definition.
            ResolutionCost::ExileGraveyardCards { .. } => {
                choice_fallback("Choice", &self.branch_id)
            }
            ResolutionCost::None if self.effects.is_empty() => "Continue".into(),
            ResolutionCost::None => super::presentation::branch_label(&self.effects)
                .unwrap_or_else(|| choice_fallback("Choice", &self.branch_id)),
            cost => cost
                .payment_label()
                .unwrap_or_else(|| choice_fallback("Choice", &self.branch_id)),
        }
    }
}

/// Selects an engine-owned cohort of cards produced while paying for the resolving stack item or
/// by the immediately preceding primitive instruction. The cohort is never published; consumers
/// expose only their ordinary public result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardResultFilter {
    pub source: CardResultSource,
    pub action: CardResultAction,
    pub players: RelativePlayerSet,
    #[serde(default)]
    pub card_type: Option<CardTypeFilter>,
    /// The permanent had every one of these designations as the action was taken: "if the
    /// sacrificed creature was suspected" (Agency Coroner). Read only from a sacrifice or tap
    /// paid as a cost, which records them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_designations: Vec<super::PermanentDesignation>,
}

impl CardResultFilter {
    /// Only a sacrifice or tap paid as a cost records the permanent's designations, so any other
    /// result filter must not ask for them.
    pub(crate) fn reads_recorded_designations_only(&self) -> bool {
        self.required_designations.is_empty()
            || (self.source == CardResultSource::Payment
                && matches!(
                    self.action,
                    CardResultAction::Sacrifice | CardResultAction::Tap
                )
                && self
                    .required_designations
                    .iter()
                    .enumerate()
                    .all(|(index, designation)| {
                        !self.required_designations[..index].contains(designation)
                    }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardResultSource {
    Payment,
    PreviousEffect,
    /// CR 603.12: the action a reflexive triggered ability's "when you do" names, read from the
    /// receipt its `when: Performed` gate consumed. Captured as the ability triggers, so it
    /// outlives the resolution that took the action. The Ancient One mills cards equal to the
    /// discarded card's mana value; Tip the Scales reads the sacrificed creature's toughness.
    PerformedAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardResultAction {
    Discard,
    /// A permanent that was actually destroyed, even when a replacement effect changes the
    /// destination. Indestructible and regeneration prevent this result (CR 701.7). Shredder's
    /// Technique and Make Yourself Useful consume this generic "destroyed this way" receipt.
    Destroy,
    Exile,
    PutOnLibraryBottom,
    Sacrifice,
    /// The exact linked Exile card selected by a resolution-time choice. This receipt is captured
    /// before the selected card's destination move so later type branches can use that card's
    /// event-time characteristics even when the move is replaced or prevented.
    ChooseLinkedExiledCard,
    /// The exact card picked by a `ChooseCard` instruction, captured before its move. Empty when
    /// the chooser declined or had nothing to choose. "If you don't" checks the choice, not where
    /// the card ended up (CR 118.12; Ostrich-Horse, Ainok Wayfarer).
    ChooseCard,
    Mill,
    Tap,
}

/// Destination vocabulary for one selected object from a source-incarnation-linked Exile set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkedExiledCardDestination {
    OwnerGraveyard,
    ControllerBattlefield,
}

/// Resolution-time permission granted for one exact source-incarnation-linked exiled card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkedExiledCardPlayKind {
    /// Cast a nonland spell face without paying its mana cost.
    Cast,
    /// Play a spell or land face without paying its mana cost when applicable.
    Play,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ResolutionBranchRequirement {
    #[default]
    Always,
    EffectsApplicable,
    /// The branch is live only when this public game-state predicate holds as the instruction
    /// resolves. Trade Route Envoy and Embermouth Sentinel use condition/fallback branches.
    GameCondition(GameCondition),
    /// A linked cast-time choice recorded on this spell's stack item (CR 607.2i). Kicker and
    /// behold effects remain true even if the object used for the choice later changes zones.
    CastCostReceipt(CastCostReceiptCondition),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionReceiptCondition {
    /// CR 603.12 "when you do": the action whose typed receipt is this instruction's bound input
    /// was performed in full. The receipt's own type says what was done, so one gate serves every
    /// receipt-bearing action: a counter placement placed at least one counter, a sacrifice
    /// sacrificed its object, a token creation created at least one token, a discard discarded a
    /// card, and a mill moved every requested card (an instruction that could do only part of its
    /// work was not done, CR 609.3). Earthbender Ascension, Lavabrink Floodgates, Wick's Patrol,
    /// Yathan Roadwatcher, Faebloom Trick and The Ancient One share it. The reflexive ability's
    /// amounts read a card receipt through [`CardResultSource::PerformedAction`].
    Performed,
    /// "When you discard a nonland card this way": the bound discard was performed and at least
    /// one card it discarded had this type. The discard itself stays unrestricted, so a land may
    /// be discarded and creates nothing (Glacial Dragonhunt, Fiery Encore). A card put into a
    /// hidden zone unrevealed has no defined type and never matches (CR 701.9c).
    DiscardedCard { card_type: CardTypeFilter },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastCostConditionalAmount {
    pub condition: CastCostReceiptCondition,
    pub if_selected: u32,
    pub otherwise: u32,
}

/// One independently filtered capacity in a heterogeneous hidden-zone search. Aang's Journey
/// uses a basic-land slot plus a kicked Shrine slot; the same graph represents searches such as
/// Gem of Becoming without exposing card-type inference to clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchSelectionSlot {
    pub slot_id: ChoiceId,
    #[serde(default)]
    pub presentation: ChoicePresentation,
    pub filter: ZoneCardFilter,
    #[serde(default)]
    pub enabled_by_cast_cost: Option<CastCostReceiptCondition>,
}

impl SearchSelectionSlot {
    pub fn fallback_label(&self) -> String {
        choice_fallback("Search choice", &self.slot_id)
    }
}

/// Timing for a delayed trigger that sacrifices the full post-replacement token cohort.
/// Mobilize uses the next end step; Kav Landseeker uses the end step of its controller's next
/// actual turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DelayedTokenSacrificeTiming {
    NextEndStep,
    /// "At the beginning of your next end step": this turn's when it is the controller's turn and
    /// that step is still to come (Foggy Swamp Visions).
    ControllerNextEndStep,
    ControllerNextTurnEndStep,
}

/// The creature subtype named by an Amass instruction (CR 701.47). A closed enum keeps the
/// authored action aligned with a canonical token definition instead of accepting arbitrary
/// strings that might not have a matching 0/0 Army token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmySubtype {
    Goblin,
    Zombie,
}

impl ArmySubtype {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Goblin => "Goblin",
            Self::Zombie => "Zombie",
        }
    }

    pub fn plural(self) -> &'static str {
        match self {
            Self::Goblin => "Goblins",
            Self::Zombie => "Zombies",
        }
    }

    pub fn token_id(self) -> &'static str {
        match self {
            Self::Goblin => "goblin_army_b_0_0",
            Self::Zombie => "zombie_army_b_0_0",
        }
    }
}

/// The supported named planeswalker scope of a mass-counter instruction. Garruk's Wolf
/// requires this subtype; further variants need a real authored use and independent review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaneswalkerCounterSubtype {
    Garruk,
}

impl PlaneswalkerCounterSubtype {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Garruk => "Garruk",
        }
    }
}

/// How a self-animation effect treats the permanent's creature subtypes in CR 613 layer 4.
/// `Preserve` covers type-less animations such as Crew, `Replace` covers named forms such as
/// Restless Reef's Shark, and `All` covers Soulstone Sanctuary without expanding the complete
/// CR 205.3m vocabulary into every characteristic snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CreatureTypeChange {
    #[default]
    Preserve,
    Replace(Vec<String>),
    All,
}

impl CreatureTypeChange {
    fn validate(&self) -> Result<(), String> {
        let Self::Replace(creature_types) = self else {
            return Ok(());
        };
        if creature_types
            .iter()
            .any(|creature_type| creature_type.trim().is_empty())
        {
            return Err("animation creature type cannot be empty or whitespace".into());
        }
        let unique = creature_types
            .iter()
            .collect::<std::collections::HashSet<_>>();
        if unique.len() != creature_types.len() {
            return Err("animation creature types must be distinct".into());
        }
        Ok(())
    }
}

/// Public event value used as a dynamic upper bound for a hand-card choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManaValueLimit {
    /// The mana value of the permanent observed by the resolving triggered ability.
    TriggerObject,
    /// The announced X of a resolving activated LoyaltyX ability.
    ActivatedAbilityX,
}

fn default_choose_card_count() -> u32 {
    1
}

fn is_one(value: &u32) -> bool {
    *value == 1
}

fn default_put_permanent_from_hand_up_to_count() -> Amount {
    Amount::Fixed(1)
}

/// Registry token id of the predefined Clue token (CR 111.10f) that `Investigate` creates.
pub const CLUE_TOKEN_ID: &str = "clue";

/// What a gift gives its chosen player (CR 702.174d-i). Each kind is one fixed effect defined by
/// the Comprehensive Rules, so card data names the kind instead of spelling the effect out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GiftKind {
    /// CR 702.174e "Gift a card": the chosen player draws a card (Long River's Pull, Kitnap).
    Card,
    /// CR 702.174d "Gift a Food": the chosen player creates a Food token (Nocturnal Hunger).
    Food,
    /// CR 702.174h "Gift a Treasure": the chosen player creates a Treasure token (Blooming Blast).
    Treasure,
    /// CR 702.174f "Gift a tapped Fish": the chosen player creates a tapped 1/1 blue Fish creature
    /// token (Into the Flood Maw, Starforged Sword).
    TappedFish,
    /// CR 702.174i "Gift an Octopus": the chosen player creates an 8/8 blue Octopus creature token
    /// (Octomancer).
    Octopus,
    /// CR 702.174g "Gift an extra turn": the chosen player takes an extra turn after this one
    /// (Perch Protection).
    ExtraTurn,
}

impl GiftKind {
    /// The registry token this gift creates, if it creates one.
    pub fn token_id(self) -> Option<&'static str> {
        match self {
            Self::Food => Some(FOOD_TOKEN_ID),
            Self::Treasure => Some(TREASURE_TOKEN_ID),
            Self::TappedFish => Some(FISH_TOKEN_ID),
            Self::Octopus => Some(OCTOPUS_TOKEN_ID),
            Self::Card | Self::ExtraTurn => None,
        }
    }

    /// The printed keyword: "Gift a card", "Gift a tapped Fish".
    pub fn keyword_label(self) -> &'static str {
        match self {
            Self::Card => "Gift a card",
            Self::Food => "Gift a Food",
            Self::Treasure => "Gift a Treasure",
            Self::TappedFish => "Gift a tapped Fish",
            Self::Octopus => "Gift an Octopus",
            Self::ExtraTurn => "Gift an extra turn",
        }
    }
}

/// Registry token ids of the predefined tokens gifts create (CR 111.10a-b) and of the Fish and
/// Octopus tokens CR 702.174f and 702.174i define.
pub const FOOD_TOKEN_ID: &str = "food";
pub const TREASURE_TOKEN_ID: &str = "treasure";
pub const FISH_TOKEN_ID: &str = "fish_u_1_1";
pub const OCTOPUS_TOKEN_ID: &str = "octopus_u_8_8";

/// Registry token id of the white Spirit creature token that endure creates (CR 701.63a). Its
/// printed 0/0 is never used: every creation sets its size through `CreateTokens::power_toughness`.
pub const ENDURE_SPIRIT_TOKEN_ID: &str = "spirit_w_x_x";

/// How a mana value compares with the X its spell announced. X outside the stack counts as 0 in
/// the compared object's own mana cost (CR 202.3e).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum XManaValueComparison {
    #[default]
    AtMost,
    Exactly,
}

impl XManaValueComparison {
    pub fn holds(self, mana_value: u32, x: u32) -> bool {
        match self {
            Self::AtMost => mana_value <= x,
            Self::Exactly => mana_value == x,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellEffectKind {
    /// Triskaidekaphile and Twenty-Toed Toad check public thresholds as their triggers resolve.
    WinGameIf {
        condition: GameCondition,
    },
    /// Thassa's Oracle's coupled private library look and devotion win check. The resolving
    /// trigger captures devotion before parking, keeps the selected card on top, randomizes only
    /// the other looked-at cards to the bottom, then checks the captured value against library
    /// size. Kept card-specific because no other admitted card needs this exact combination.
    ThassaOracle,
    /// Boompile's fair coin flip and immediate nonland sweep. It is specialized because no other
    /// currently admitted card needs a coin outcome; the winning branch reuses DestroyAll.
    BoompileFlipCoinAndDestroyNonlands,
    /// Apply one allowlisted instruction only when a current engine-side condition holds. The
    /// instruction may suspend for its existing library choice (Scry or Surveil), whose ordinary
    /// stack-resolution continuation resumes the effect list after the choice. Target roles come
    /// solely from `effect`; `condition` never narrows initial legality. Taken by Nightmares and
    /// Failed Fording exercise the conditional Scry and Surveil forms respectively.
    Conditional {
        condition: GameCondition,
        effect: Box<SpellEffectKind>,
    },
    /// Resolve one ordinary instruction only when the announced cast-cost receipt matches.
    /// Archon's Glory, Candy Grapple, and Kellan's Lightblades reuse the receipt link for
    /// conditional keywords, alternate pumps, and damage-versus-destruction respectively.
    ConditionalCastCost {
        condition: CastCostReceiptCondition,
        effect: Box<SpellEffectKind>,
    },
    /// CR 701.66: persistent land animation followed by a generation-bound delayed return.
    /// Rebellious Captives, Dai Li Indoctrination, and Badgermole share this action.
    Earthbend {
        count: Amount,
    },
    /// CR 205.1b / 611.2a / 613: turn the exact source permanent into a creature while retaining
    /// its existing card types while explicitly setting base P/T. Restless Reef and Soulstone
    /// Sanctuary exercise temporary and indefinite duration respectively. Effects such as Crew
    /// that retain printed or characteristic-defined P/T use `AddTypes` instead.
    AnimateSelf {
        base_power: i64,
        base_toughness: i64,
        #[serde(default)]
        colors: Option<Vec<Color>>,
        #[serde(default)]
        creature_types: CreatureTypeChange,
        #[serde(default)]
        keywords: Vec<Keyword>,
        duration: ResolvingEffectDuration,
    },
    /// CR 716.2a: the resolving level ability changes its source permanent's Class-level
    /// designation. The designation is not a counter and is not part of copiable values.
    SetClassLevel {
        level: u32,
    },
    /// CR 719.3a: mark the exact current source permanent incarnation as a solved Case.
    /// This designation is independent of counters and copiable values and clears on zone change.
    SolveCase,
    /// CR 611.2a/613: apply one allowlisted characteristic or ability modifier to one exact
    /// permanent. Hydro-Man composes a type replacement and an activated-ability grant; Wrenn
    /// and Realmbreaker composes type addition, base P/T, and keyword grants. Keeping each layer
    /// operation separate preserves the existing continuous-effect pipeline without a modifier DSL.
    ApplyPermanentModifier {
        subject: EffectSubject,
        modifier: ResolvingPermanentModifier,
        duration: ResolvingEffectDuration,
    },
    /// CR 508.4 / 400.7: move this ability's exact source object onto the battlefield tapped and
    /// attacking. A Ninjutsu activation (Kaito, Ninja of the Deep Hours) enters from the hand
    /// attacking the defender inherited from its returned-attacker cost. A graveyard triggered
    /// ability (Persistent Marshstalker) has no such cost, so its controller chooses the player,
    /// planeswalker or battle as it enters. Nothing happens if the source has changed zones.
    PutAbilitySourceOntoBattlefieldTappedAndAttacking,
    /// CR 113.6m / 400.7: put this ability's exact source object onto the battlefield from the
    /// non-battlefield zone the ability functions in, through ordinary entry replacement and
    /// trigger processing. Nothing happens if the source has changed zones since the ability
    /// was activated or triggered. Urban Retreat enters from its hand-activated ability;
    /// Flamewake Phoenix, Darklight Phoenix and Forsaken Miner return from the graveyard.
    /// CR 614.1c: `entry_counters` are counters it enters with. Balustrade Wurm, Resurrected
    /// Cultist and Uchbenbak return with a finality counter.
    PutAbilitySourceOntoBattlefield {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        entry_counters: Vec<CounterPlacement>,
    },
    /// Optionally put a permanent card from the resolving spell or ability controller's hand onto
    /// the battlefield. PuPu UFO narrows the private choice to lands; Kodama of the East Tree adds
    /// an observed-object mana-value ceiling and retains exact trigger provenance through the
    /// choice. `up_to_count` is the maximum for this optional selection, read as the instruction
    /// resolves; 0 asks nothing (The Gitrog, Ravenous Ride: "up to X land cards"). `tapped` is
    /// "onto the battlefield tapped" (Lessons from Life, Embrace the Paradox).
    PutPermanentFromHand {
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
        #[serde(default)]
        max_mana_value: Option<ManaValueLimit>,
        #[serde(default = "default_put_permanent_from_hand_up_to_count")]
        up_to_count: Amount,
        #[serde(default)]
        tapped: bool,
        /// A chosen card matching this enters tapped and attacking (CR 508.4), whatever `tapped`
        /// says. Summoner's Grimoire names enchantment cards; Preeminent Captain, which puts every
        /// card in attacking, repeats its `filter`. It needs an `up_to_count` of 1.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tapped_and_attacking: Option<ZoneCardFilter>,
    },
    /// Create a persistent, nonpermanent emblem marker and its controller-scoped static effects.
    /// Effects remain active after the source planeswalker leaves.
    CreateStaticEmblem {
        emblem_id: String,
        display_name: String,
        effects: Vec<StaticEmblemEffect>,
    },
    /// A persistent command-zone emblem carrying one event-triggered ability.
    /// Admission is limited to the artifact-return, first-opponent-spell counter and Kaya upkeep profiles.
    CreateTriggeredEmblem {
        emblem_id: String,
        display_name: String,
        ability: Box<TriggeredAbilityDef>,
    },
    /// Kaya the Inexorable's optional, one-spell resolution-time cast. Its fixed three-zone,
    /// legendary-spell and free-base-cost rules are specialized; this is not a lasting permission.
    CastLegendarySpellFromHandGraveyardOrOwnedExile,
    /// The controller may cast one spell from each opponent's graveyard without paying its mana
    /// cost, in the order they choose, while this resolves (CR 608.2g). Each spell cast this way
    /// is exiled instead of being put into a graveyard from the stack (Jetsam).
    CastSpellFromEachOpponentGraveyard,
    /// Exile cards from the top of the controller's library until the exiled cards have this total
    /// mana value or greater, or the library is empty (Improvisation Capstone).
    ExileTopUntilTotalManaValue {
        total: u32,
    },
    /// The controller may cast any number of spells from among the cards the preceding instruction
    /// exiled without paying their mana costs, one at a time while this resolves (CR 608.2g).
    /// Cards not cast stay exiled (Improvisation Capstone).
    CastAnyNumberOfExiledCards,
    /// The controller may cast the target graveyard card without paying its mana cost while this
    /// resolves (CR 608.2g). The spell is exiled instead of being put into a graveyard from the
    /// stack (CR 614.1a). The Dawning Archaic, Torrential Gearhulk and Daring Waverider. The offer
    /// is itself the "may", so the ability is not also optional.
    CastTargetGraveyardCard {
        filter: GraveyardFilter,
    },
    DamageTarget {
        amount: Amount,
        target: ObjectFilter,
    },
    /// Create a turn-scoped CR 614.1a replacement for exact permanent generations: if one would
    /// be put into a graveyard from the battlefield this turn, exile it instead. `subject` names
    /// which permanents are watched; see [`ExileInsteadSubject`]. This is a separate instruction
    /// from damage because a targeted replacement still exists when all damage is prevented,
    /// while a damage-receipt replacement exists only for permanents actually dealt damage.
    ExileIfWouldDieThisTurn {
        subject: ExileInsteadSubject,
    },
    /// A chosen creature deals noncombat damage equal to its current power to another chosen
    /// creature. Both roles are targets, but the selected creature rather than the resolving
    /// spell is the damage source. Cards: Rabid Bite and Hunter's Edge. `power_multiplier` is 2
    /// for "damage equal to twice its power" (Punishing Punch, Polliwallop).
    CreatureDealsDamageEqualToPower {
        source: ObjectFilter,
        target: ObjectFilter,
        #[serde(
            default = "default_power_multiplier",
            skip_serializing_if = "is_default_power_multiplier"
        )]
        power_multiplier: u32,
    },
    /// "Whenever another Elemental you control enters, it deals damage equal to its power to ..."
    /// (Champion of the Path): the event's permanent is the damage source, live or as it last
    /// existed. A permanent that is not a creature deals no damage. Consuming Ferocity's enchanted
    /// creature instead damages its own controller.
    SubjectDealsDamageEqualToPower {
        subject: EffectSubject,
        to: SubjectDamageRecipient,
    },
    /// CR 701.14: two creatures deal noncombat damage equal to their current power to each
    /// other simultaneously. A chosen subject is a genuine CR 115 target; source, attachment,
    /// and trigger-object subjects are ability-bound references and do not target. This shared
    /// shape covers two-target spells (Prey Upon, Bushwhack) and source-bound creature abilities.
    Fight {
        first: EffectSubject,
        second: EffectSubject,
    },
    /// CR 120.3a: deal `amount` damage to a player, chosen by `who`. **Untargeted** — "that
    /// player" and "you" name a player without targeting it (CR 115.1), so this is deliberately
    /// absent from `spell_effect_kind_needs_target` and from [`Self::target_filters`], exactly
    /// like the neighbouring [`Self::LoseLife`].
    ///
    /// Damage, not life loss, and the distinction is load-bearing: a prevention shield consumes
    /// it (CR 615.1) and a future "whenever a source deals damage" trigger can observe it, while
    /// `TargetPlayerLosesLife` would be invisible to both — and would additionally target.
    ///
    /// Cards: Sulfuric Vortex and Tangle Wire (`AffectedPlayer`, "that player"), Serendib Efreet
    /// and Juzám Djinn (`Controller`, "to you"), Underworld Dreams, Ebony Owl Netsuke.
    ///
    /// `amount` is an [`Amount`], as on [`Self::DamageTarget`]. Triggered abilities normally
    /// resolve X as 0; a self ETB trigger from an X-cost spell retains that spell's chosen X.
    DamagePlayer {
        amount: Amount,
        #[serde(default)]
        who: PlayerRecipient,
    },
    /// Untargeted damage to the player or planeswalker this source attacked. The attacked
    /// recipient is captured by the declaration trigger context; attacking a Battle yields no
    /// recipient. Cards: Scorch Spitter and Tectonic Giant-style attack-recipient effects.
    DamageAttackedPlayerOrPlaneswalker {
        amount: Amount,
    },
    /// Damage each chosen target using the declared division mode. ChooseAtCast distributes a
    /// total (Fire); EvenAtResolution divides a total among legal targets (Fireball); PerTarget
    /// deals the amount independently to each legal target (Prismari Charm and Dual Shot).
    /// Only ChooseAtCast uses submitted TargetRef allocations (CR 601.2d), and only on its own
    /// target group; an empty "any number" group divides nothing (CR 107.1c; Pyrotechnics).
    /// Target cardinality belongs to the sibling TargetingDef, and a cost for each extra target to
    /// `SpellCostModifier::IncreasePerTargetBeyondFirst`. All recipients share one damage batch.
    DamageTargets {
        amount: Amount,
        target: ObjectFilter,
        #[serde(default)]
        division: DamageDivision,
    },
    Draw {
        #[serde(default)]
        who: PlayerRecipient,
        count: Amount,
    },
    /// Take additional turns after the current turn. The resolving stack item's controller
    /// receives each one; Magistrate's Scepter and Ichormoon Gauntlet use one, while Teferi,
    /// Master of Time demonstrates two.
    TakeExtraTurns {
        count: u32,
    },
    /// CR 305.2 / 611.2a: "You may play [up to N] additional land[s] this turn." Resolving
    /// creates a continuous effect that raises the resolving controller's land-play allowance
    /// until this turn's cleanup step (CR 514.2). The player is fixed as it resolves, and the
    /// effect no longer depends on its source: Explore and Plant Beans grant one, Summer Bloom
    /// three. Grants are cumulative with each other and with `StaticAbilityDef::ExtraLandPlays`.
    /// A grant made on another player's turn changes nothing, because a player can play lands
    /// only during their own turn (CR 305.3).
    ExtraLandPlaysThisTurn {
        count: u32,
    },
    /// CR 702.11 / 611.2c / 514.2: "You gain hexproof until end of turn." The player is fixed as
    /// this resolves, and spells or abilities that player's opponents control can't target that
    /// player until this turn's cleanup step. Dawn's Truce and Lazotep Plating pair it with
    /// hexproof for their controller's permanents, which `GrantKeywordsAllPermanents` grants.
    GainPlayerHexproofThisTurn,
    /// CR 101.2 / 601.3 / 514.2: the selected players can't cast matching spells for the rest of
    /// the turn. "Players" is read against the resolving controller, and the rule outlives both
    /// its source and that controller's stay in the game. Bilbo's Gambit and Silence.
    ProhibitSpellCastsThisTurn(super::SpellCastProhibition),
    /// CR 725.1: "End the turn." Triggered abilities waiting to be put on the stack cease to
    /// exist (725.1a). Once the resolving object's instructions finish, every object on the
    /// stack is exiled, including the resolving one (725.1b), state-based actions are checked
    /// without priority (725.1c), and the game skips straight to the cleanup step, removing
    /// creatures from combat and skipping every phase, step and added phase in between
    /// (725.1d-e). Abilities that trigger during the process wait for that cleanup step
    /// (725.1f). Time Stop, Ultima and Sundial of the Infinite share this instruction.
    EndTheTurn,
    /// CR 500.8: "After this phase, there is an additional combat phase", optionally "followed by
    /// an additional main phase". The phases are added directly after the phase in which this
    /// instruction resolves; of several created after the same phase, the most recent occurs
    /// first, and a combat-then-main pair stays in that order (the main phase is created first so
    /// the combat occurs first). Neither is a "you get" phase, so they are added whoever's turn it
    /// is (CR 500.10a does not apply). Fear of Missing Out and Aurelia, the Warleader add a combat
    /// from attack triggers; Seize the Day adds both "after this main phase", which adds nothing
    /// when it resolves outside a main phase (Relentless Assault and Seize the Day rulings).
    AdditionalCombatPhase {
        #[serde(default, skip_serializing_if = "AdditionalPhaseAnchor::is_this_phase")]
        after: AdditionalPhaseAnchor,
        /// "...followed by an additional main phase." An added main phase is a postcombat main
        /// phase (CR 505.1a) and counts toward "second main phase" ordinals (CR 505.1b).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        followed_by_main_phase: bool,
        /// "Only land creatures can attack during that combat phase" (Bumi, Unleashed): CR 508.1c,
        /// a restriction on declaring attackers in the added combat alone. Creatures put onto the
        /// battlefield attacking ignore it (CR 508.4c).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        only_attackers: Option<Box<ObjectFilter>>,
        /// "There are two additional combat phases" (Full Throttle).
        #[serde(default = "one_combat", skip_serializing_if = "is_one_combat")]
        count: u32,
        /// "Each of those creatures attacks that combat if able. They can't attack you or
        /// planeswalkers you control that combat" (Illusionist's Gambit): the creatures the
        /// immediately preceding [`Self::RemoveAllFromCombat`] removed (CR 508.1c-d).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        compels_removed_attackers: bool,
    },
    /// CR 506.4: remove every matching creature from combat, whoever controls it. The removed
    /// creatures are published for the next instruction. Illusionist's Gambit removes all
    /// attacking creatures; Save Point removes each creature.
    RemoveAllFromCombat {
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
    },
    /// Memory Jar's simultaneous hidden hand exile, retained for its delayed ability.
    MemoryJarExileHands,
    /// Return the exact surviving face-down exile incarnations from that activation.
    ReturnMemoryJarHands,
    /// The Chain Veil's one-per-planeswalker as-though permission for this turn.
    GrantChainVeilLoyaltyPermission,
    /// CR 117.1d / 608.2g: starting with the resolving controller, each player may pay any
    /// amount of mana. The exact committed total is the immediate result consumed by the next
    /// effect, as in Minds Aglow.
    JoinForces,
    /// CR 121.2: the chosen player draws `count` cards. Jace Beleren and Ancestral Recall share
    /// this targeted form; untargeted draws continue to use [`Self::Draw`].
    TargetPlayerDraws {
        count: Amount,
        target: ObjectFilter,
    },
    /// "Choose a card name. Search target opponent's graveyard, hand, and library for up to `max`
    /// cards with that name and exile them. Then that player shuffles." The controller chooses the
    /// name on resolution and does the searching (The Rise of Sozin, Lobotomy's descendants).
    ExileCardsWithChosenName {
        target: ObjectFilter,
        max: u32,
    },
    /// "Search its owner's graveyard, hand, and library for any number of cards with that name and
    /// exile them. Then that player shuffles." "It" is the one card the bound `ChooseCard` picked;
    /// nothing happens without one. The result has one entry per card exiled from the owner's
    /// hand, so a following Draw or LoseLife can repeat "for each" of them. Program-only. Deadly
    /// Cover-Up; Surgical Extraction and Crumble to Dust search the same way.
    ExileOwnersCardsWithSameName,
    /// Audacious Reshapers reveals its controller's library through the first artifact, puts that
    /// card onto the battlefield, and randomizes the rest of the revealed prefix to the bottom.
    /// This specialized sequence returns an immediate revealed-count receipt for its following
    /// damage instruction; no second admitted card needs this exact algorithm.
    RevealUntilArtifact,
    /// Getaway Barrel: publicly reveal the controller's top `count` cards, put a random one that
    /// matches `filter` onto the battlefield, and randomize the rest to the library bottom.
    /// Nobody chooses, so unlike [`Self::LookChooseBattlefield`] it never prompts. Specialized:
    /// no second printed card combines a fixed reveal with a random battlefield entry.
    RevealTopPutRandomOntoBattlefield {
        count: u32,
        filter: CardTypeFilter,
    },
    /// Blue Sun's Zenith and Black Sun's Zenith: execute the resolving spell's self-shuffle
    /// instruction in printed order, independently of its target or caster (CR 701.24c).
    ShuffleResolvingSpellIntoOwnersLibrary,
    /// Ascend from Avernus: its final self-reference exiles this resolving spell after the
    /// graveyard return has completed (CR 201.5, 608.2c, 608.2m, 707.10a).
    ExileResolvingSpell,
    /// CR 701.9: each affected player discards a fixed quantity or their entire hand without targeting.
    /// Player-set recipients make their hidden choices in APNAP order before the complete discard
    /// action is applied. Cards: Fanatic of the Harrowing, Burglar Rat, and Macabre Waltz.
    Discard {
        #[serde(default)]
        who: PlayerRecipient,
        quantity: DiscardQuantity,
    },
    /// One simultaneous optional-discard/payment round of Professor Onyx's ultimate. Legal
    /// choices to pay are distinct from semantic discard receipts. Seven explicit leaves form
    /// Onyx's complete effect; this specialized operation adds no loop or per-player result API.
    EachOpponentMayDiscardOrLoseLife {
        amount: u32,
    },
    /// Choose a bounded set of battlefield permanents during resolution without targeting.
    /// The result is engine-private and may be consumed by the immediately following effect.
    /// Final Showdown, Sakashima's Will, and Polymorphous Rush share this selection boundary.
    ChoosePermanents {
        #[serde(default)]
        chooser: PlayerRecipient,
        filter: ObjectFilter,
        min: u32,
        max: u32,
        #[serde(default)]
        constraints: Vec<PermanentChoiceConstraint>,
    },
    /// Ripples of Potential's specialized second choice: choose zero or more of the exact
    /// generation-bound permanents whose counters were successfully placed by its preceding
    /// Proliferate instruction. This has no authored filter or maximum because the sealed
    /// receipt cohort is its complete domain and the live candidate count supplies the bound.
    /// It is available only inside a typed spell Program; generic permanent choices cannot
    /// express this receipt-scoped domain.
    ChooseProliferatedPermanents,
    /// Stage a reflexive triggered ability created by an action taken during this resolution.
    /// Paid branches may create it unconditionally; `when` binds "when you do" to the private
    /// typed result of the immediately preceding instruction.
    CreateReflexiveTrigger {
        #[serde(default)]
        when: Option<ResolutionReceiptCondition>,
        ability: Box<ReflexiveTriggeredAbilityDef>,
    },
    /// CR 701.18: look at the top `count` cards of your library, put any number of them on the
    /// bottom of it in any order, and the rest back on top in any order. The cards never leave the
    /// library, so this fires no zone-change triggers.
    ///
    /// Resolution suspends for the player's decision — up to two interrupts, the second (ordering
    /// the cards kept on top) skipped when it would be a no-op. Because it suspends, any effect
    /// declared after it resumes via `PendingResolution::resume_effect_index`; `[Scry, Draw]` is
    /// Preordain and Opt. `who` scries their own library: "target player scries 3" (Bumi, King of
    /// Three Trials).
    Scry {
        #[serde(default, skip_serializing_if = "PlayerRecipient::is_controller")]
        who: PlayerRecipient,
        count: Amount,
    },
    /// Kaya, Intangible Slayer's finite +0 tail: each opponent may scry 1 after the draw effect.
    /// This leaf is supported only in direct legacy ability effect lists for now.
    EachOpponentMayScry {
        count: u32,
    },
    /// Look at the top `count` cards, put a bounded number back on top in any order, and put the
    /// rest into the graveyard in any order. The player selects the graveyard cohort first; when
    /// two or more cards remain, resolution parks again for their top-library order.
    ///
    /// Surveil (CR 701.25) uses an unrestricted top cohort and emits a surveil event only after
    /// both choices complete. Gutless Plunderer uses `Look` with at most one card retained.
    LibraryPartition {
        count: u32,
        top_min: u32,
        top_max: Option<u32>,
        kind: LibraryPartitionKind,
    },
    /// Reveal the controller's top library card. If it matches `filter`, take the `matched`
    /// action: Esper Maduin puts it into that player's hand, while Iron Lad, Diverging Destiny has
    /// them draw a card, which replacement effects and draw triggers see. Esper Maduin leaves an
    /// unmatched card on top; Ajani, Sleeper Agent may put it on the bottom instead.
    RevealTopCard {
        filter: ZoneCardFilter,
        #[serde(
            default,
            skip_serializing_if = "RevealedTopMatchedAction::is_put_into_hand"
        )]
        matched: RevealedTopMatchedAction,
        #[serde(
            default,
            skip_serializing_if = "RevealedTopUnmatchedPolicy::is_keep_top"
        )]
        unmatched: RevealedTopUnmatchedPolicy,
    },
    /// Publicly reveal the controller's top library card and move that exact object to hand.
    /// An ability CardProgram records a typed receipt for the pre-move mana value: Sorin, Grim
    /// Nemesis drains opponents for it and Darkstar Augur costs its controller that much life.
    RevealTopCardToHand,
    /// CR 701.62: look at the top two cards, manifest one, then put the other into the
    /// graveyard. The choice is private, logged, and resumable through the engine's library
    /// picker. Bashful Beastie, Innocuous Rat, Manifest Dread, and Twist Reality.
    ManifestDread,
    /// Look at a bounded library prefix, choose up to max_selected matching permanents for
    /// simultaneous battlefield entry, then apply the remainder policy.
    /// Into the Wilds (1, Land, 1, KeepPosition) and Deploy the Gatewatch
    /// (7, Planeswalker, 2, RandomBottom) share this private LibraryLook continuation, as does
    /// Wickerfolk Thresher (1, Land, 1, Hand).
    LookChooseBattlefield {
        count: u32,
        filter: CardTypeFilter,
        max_selected: u32,
        remainder: LibraryLookRemainderPolicy,
        /// The chosen cards are revealed before they enter (Thunderous Debut).
        #[serde(default)]
        reveal: bool,
    },
    /// Look privately at exactly the top library card. If it matches `filter`, its controller
    /// may move that card to `destination`; otherwise it remains in its current library position.
    /// Omit `filter` for any card.
    /// Narset Transcendent (noncreature, nonland) and Domri Rade (creature) reveal it and put it
    /// into their hand; Puresight Merrow exiles any card.
    LookTopCardMayMove {
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
        destination: LookedTopCardDestination,
    },
    /// CR 702.75 / 406.3: look at the top `count`, exile one face down, and put the rest on the
    /// bottom in a random order. Mosswort Bridge and Smuggler's Buggy use the same linked entry.
    Hideaway {
        count: u32,
        linked_exile_id: AbilityLinkId,
    },
    /// Chaos Warp's inseparable target-owner shuffle, public reveal and ordinary entry.
    ChaosWarp,
    /// Goblin Welder's inseparable same-player artifact sacrifice and graveyard return.
    /// Both targets must remain legal; the two zone changes form one simultaneous event.
    /// Specialized because sequential sacrifice/reanimation cannot express this contract.
    ExchangeArtifactWithGraveyard,
    /// Look at the top `count` cards, choose `min..=max` matching cards for the controller's
    /// hand, and put the rest on the bottom. Omit `filter` for any card; selection bounds clamp
    /// to available matches (CR 609.3). This puts cards into hand without drawing (CR 121.5).
    /// All candidates are private; only `reveal` publishes the selected cards.
    ///
    /// Brightwood Tracker (`count: 4`, creature, random) and Commune with Nature (`count: 5`,
    /// creature, chosen) use the optional revealed defaults. Sleight of Hand and Flow State
    /// require one or two unrevealed cards, using the same resumable picker. A counted look such
    /// as Pillage the Bog's "twice the number of lands you control" does nothing at zero.
    LookChooseToHand {
        count: Amount,
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
        #[serde(default)]
        min: u32,
        #[serde(default = "default_one")]
        max: u32,
        #[serde(default = "default_true")]
        reveal: bool,
        bottom_order: LibraryBottomOrder,
    },
    /// Professor Onyx and Ransack the Lab privately look at a fixed top-library cohort,
    /// put exactly one available card into hand, and order the rest into the graveyard.
    /// This instruction is admitted in flat spell/ability lists only.
    LookChooseOneToHandRestToGraveyard {
        count: u32,
    },
    /// CR 701.8: destroy `subject`. Chosen subjects are CR 115 targets; source, attachment, and
    /// trigger-object subjects are untargeted rules references. Murder and Royal Assassin use
    /// chosen subjects, while Cracked Skull uses the damage event's trigger object.
    Destroy {
        #[serde(default = "default_destroy_subject")]
        subject: EffectSubject,
    },
    /// CR 701.8 / 701.19c: destroy `subject` while preventing regeneration shields from applying.
    /// Pongify and Flesh to Dust use this for targeted creature destruction.
    DestroyPreventingRegeneration {
        #[serde(default = "default_destroy_subject")]
        subject: EffectSubject,
    },
    /// CR 701.8 with one separately announced target instance per filter: "Destroy target artifact,
    /// target creature, ..." (Decimate, Urgent Necropsy). Everything chosen is destroyed in one
    /// event, and a permanent chosen for several instances is destroyed once.
    DestroyTargets {
        targets: Vec<ObjectFilter>,
    },
    /// CR 701.17: sacrifice an untargeted subject. Source-bound triggers such as Command Bridge
    /// use this instead of destroy so indestructible and regeneration never apply.
    Sacrifice {
        subject: EffectSubject,
    },
    /// Destroy every current Aura and/or Equipment attached to one chosen permanent. The target
    /// is revalidated normally under CR 608.2b; the untargeted attachment cohort is determined
    /// once when this instruction is applied (CR 608.2h). Turn to Slag uses `Equipment`.
    DestroyAttached {
        #[serde(default = "ObjectFilter::default_creature")]
        target: ObjectFilter,
        attachments: AttachmentFilter,
    },
    /// Give +power/+toughness until end of turn to `subject`. The default is a chosen creature
    /// target (Giant Growth); `Source` auto-binds an ability to its source permanent.
    PumpTarget {
        power: i32,
        toughness: i32,
        #[serde(default)]
        scale: Option<PtScale>,
        #[serde(default)]
        subject: EffectSubject,
    },
    /// CR 611.2d / 613.4b: set one target permanent's base P/T until end of turn. `power` and
    /// `toughness` are independent so Galion can snapshot unequal source characteristics.
    SetBasePowerToughness {
        target: ObjectFilter,
        power: BasePowerToughnessValue,
        toughness: BasePowerToughnessValue,
    },
    /// CR 608.2h / 611.2a / 613.4b: set an ability source's base power to a game value read on
    /// resolution. The base-power value is snapshotted through end of turn; toughness is
    /// intentionally untouched.
    SetSourceBasePower {
        amount: Amount,
    },
    /// CR 701.26: tap `subject`. `Chosen` preserves ordinary permanent targeting.
    Tap {
        #[serde(default)]
        subject: EffectSubject,
    },
    /// CR 502.3 / 611.2a: the chosen permanent does not untap during its controller's next
    /// untap step. The restriction follows the permanent's current controller, is consumed by
    /// that untap step even if the permanent is already untapped, and does not survive a zone
    /// change. Crippling Chill and Frost Breath share this primitive.
    /// Rejoinder and Twiddle choose tap, untap, or neither during resolution.
    TapOrUntap {
        target: ObjectFilter,
    },
    SkipNextUntap {
        target: ObjectFilter,
    },
    /// CR 701.26: tap every permanent matching `filter` controlled by `players`. Untargeted,
    /// with the cohort snapshotted at resolution using current characteristics. Cryptic Command
    /// uses opponents' creatures; Blinding Light uses all nonwhite creatures. As with `UntapAll`,
    /// controller scope belongs in `players`, not in the filter's controller relationship.
    TapAll {
        players: MassPlayerSet,
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
    },
    /// CR 701.26: untap `subject`. `Chosen` preserves ordinary permanent targeting for Seeker of
    /// Skybreak and Aphetto Alchemist; `Source` is the untargeted self-reference used by
    /// Sabertooth Mauler. An untapped chosen permanent is still legal and the effect is a no-op.
    Untap {
        #[serde(default)]
        subject: EffectSubject,
    },
    /// Untap the entire generation-bound receipt of an immediately preceding direct
    /// `ChoosePermanents`. Frantic Search chooses lands; Snap uses the same untargeted
    /// choice mechanic after returning its target. All surviving objects untap simultaneously.
    UntapChosenPermanents,
    /// Tap the entire generation-bound receipt of a direct `ChoosePermanents` and publish the
    /// count as a typed scalar result. Myr Battlesphere uses that count for its source pump and
    /// attack-recipient damage; the adjacent `UntapChosenPermanents` operation (Frantic Search
    /// and Snap) has no count result because its authored effects do not need one.
    TapChosenPermanents,
    /// CR 701.58: exile the whole receipt of a direct `ChoosePermanents` in a face-down pile,
    /// shuffle that pile, then cloak those cards: each enters face down under the controller's
    /// control as a 2/2 with ward {2}, all at once and in the shuffled order (Expose the
    /// Culprit). A token ceases to exist in exile and isn't cloaked (CR 111.7).
    CloakChosenPermanents,
    /// CR 708.5 / 611.2a: "Until end of turn, you may look at face-down creatures you don't
    /// control any time." It covers every such creature on the battlefield until this turn's
    /// cleanup, including later ones, and no face-down spell or other card (Lumbering Laundry).
    LookAtFaceDownCreaturesThisTurn,
    /// CR 722.3: the same designation transition serves prepared entry and later instructions.
    SetPrepared {
        subject: EffectSubject,
        prepared: bool,
    },
    /// CR 701.60a: `suspected: true` is the suspect keyword action; `false` makes the permanent
    /// no longer suspected. Suspecting an already suspected permanent, or one an effect says
    /// can't become suspected, does nothing (CR 701.60d). Barbed Servitor suspects its source,
    /// Reasonable Doubt a chosen target, It Doesn't Add Up the creature its first instruction
    /// returned, and Airtight Alibi ends suspicion on its enchanted creature.
    SetSuspected {
        subject: EffectSubject,
        suspected: bool,
    },
    /// CR 708.8: turn `subject` face up as a spell or ability instruction. Unlike the special
    /// action (CR 116.2b, 701.40b) no cost is paid and the card need not be a creature card, but
    /// a "can't be turned face up" prohibition still stops it (CR 101.2), and a manifested or
    /// cloaked instant or sorcery card is revealed and stays face down (CR 701.40g / 701.58g).
    /// A face-up subject is left unchanged. Break Open and Ixidor, Reality Sculptor choose any
    /// face-down creature in their filters; Skirk Alarmist chooses one you control.
    TurnFaceUp {
        subject: EffectSubject,
    },
    /// CR 702.171a-b: `subject` becomes saddled until end of turn. This is the effect of every
    /// saddle ability (`subject: Source`, activated only as a sorcery and paid by tapping other
    /// creatures with total power N or greater) and of Guidelight Matrix's targeted ability and
    /// Kolodin, Triumph Caster's entering-Mount trigger. Only a permanent can become saddled;
    /// a saddled permanent stays saddled.
    BecomeSaddled {
        subject: EffectSubject,
    },
    /// CR 701.60a: every suspected permanent matching `filter` controlled by `players` is no
    /// longer suspected, snapshotted as the effect resolves. Absolving Lammasu clears every
    /// player's creatures; Eliminate the Impossible clears only its opponents' creatures.
    ClearSuspectedAll {
        players: MassPlayerSet,
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
    },
    /// CR 701.26: untap every permanent matching `filter` controlled by `players`. Untargeted, and
    /// snapshots the battlefield as it resolves, like [`Self::TapAll`]. Controller scope
    /// lives in `players` rather than in the filter's `controller`, because untargeted mass
    /// selection goes through `battlefield_objects_matching`, which has no activating player to
    /// compare against. Vitalize (`Controller` + creature) and mass tapping share this selection.
    UntapAll {
        players: MassPlayerSet,
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
    },
    /// CR 611.2a / 613.1b: the resolving spell's controller gains control of target permanent for
    /// the authored duration. Act of Treason and Threaten use the ordinary turn duration; Evil's
    /// Thrall can extend it after comparing derived battlefield mana values during resolution.
    GainControl {
        #[serde(default = "ObjectFilter::default_creature")]
        target: ObjectFilter,
        duration: GainControlDuration,
    },
    /// CR 611.2a / 613.1b: a player other than "you" gains control of target permanents, with no
    /// duration: "target opponent gains control of any number of target permanents you control"
    /// (Coveted Falcon) or "choose another player. That player gains control of target Treasure you
    /// control" (Discerning Financier). A targeted player's group comes before the permanents'. If
    /// that player is an illegal target, nothing changes. A following effect may read how many the
    /// player gained as `Count(PermanentsGainedThisWay)`.
    PlayerGainsControl {
        player: ControlRecipient,
        permanents: ObjectFilter,
    },
    /// CR 701.12: "exchange control of two target creatures", with no duration. One group holds
    /// both targets. If either is illegal or one player controls both, nothing is exchanged
    /// (CR 701.12a-b). Shifting Grift and Switcheroo.
    ExchangeControl {
        targets: ObjectFilter,
    },
    /// CR 611.2a / 613.1b: the attacking player from Coveted Jewel's post-blocker attack-group
    /// trigger gains control of the source artifact. This is untargeted and creates an indefinite
    /// layer-2 control effect; ordinary targeted control changes use `GainControl`.
    GiveControlOfSourceToAttackingPlayer,
    /// CR 701.6: counter target spell on the stack. `spell_filter` narrows which spells are legal
    /// targets by type and/or inclusive mana-value bounds. The default is unrestricted
    /// (Counterspell); creature and noncreature type filters cover Essence Scatter and Negate;
    /// exact and minimum mana values cover Spell Snare and Disdainful Stroke.
    /// `unless_controller_pays` parks resolution for an optional
    /// generic-mana payment by that spell's controller (Convolute, Mana Leak). The composed
    /// filter keeps type and mana-value restrictions on one reusable target path.
    CounterTargetSpell {
        #[serde(default)]
        spell_filter: StackSpellFilter,
        #[serde(default)]
        unless_controller_pays: Option<Amount>,
        /// Receipt-conditioned soft-counter amount. Dispelling Exhale uses `{4}` when a Dragon
        /// was beheld and `{2}` otherwise. Mutually exclusive with `unless_controller_pays`.
        #[serde(default)]
        unless_controller_pays_by_cast_cost: Option<CastCostConditionalAmount>,
        /// Where the countered card goes. Only a countered spell moves ("If that spell is
        /// countered this way"): a spell that can't be countered stays on the stack. The default
        /// is the owner's graveyard; see [`SpellCardDestination`] for the replacing cards.
        #[serde(default, skip_serializing_if = "is_default_spell_card_destination")]
        destination: SpellCardDestination,
    },
    /// Return target spell to its owner's hand (Take It Back; Unsubstantiate and Venser, Shaper
    /// Savant name the same spell half). This removes the spell from the stack without countering
    /// it (CR 701.6a does not apply), so it also moves a spell that can't be countered. The card
    /// changes zones under CR 400.7; a copy of a spell ceases to exist (CR 707.10a, 704.5e).
    ReturnTargetSpellToOwnersHand {
        #[serde(default)]
        spell_filter: StackSpellFilter,
    },
    /// CR 113.9 / 701.6: counter target activated or triggered ability on the stack. Stifle,
    /// Disallow, and Tishana's Tidebinder share this rules action. Mana abilities never use the
    /// stack and cannot be targeted.
    CounterTargetAbility,
    /// "Counter target activated ability, triggered ability, or noncreature spell" (Louisoix's
    /// Sacrifice). `spell_filter` limits only spells.
    CounterTargetSpellOrAbility {
        spell_filter: StackSpellFilter,
    },
    /// "Copy target instant spell, sorcery spell, activated ability, or triggered ability. You may
    /// choose new targets for the copy" (CR 707.10, 707.10c): Return the Favor, Lithoform Engine.
    /// `spell_filter` limits only spells. The copy is neither cast nor activated.
    CopyTargetSpellOrAbility {
        spell_filter: StackSpellFilter,
    },
    /// "Change the target of target spell or ability with a single target" (CR 115.7a): Return the
    /// Favor, Bolt Bend. The new target is chosen as this resolves. It must differ from the current
    /// one when another legal target exists, and otherwise nothing changes, even if the current
    /// target is illegal.
    ChangeTargetOfSpellOrAbility,
    /// Counters the spell or ability whose targeting fired this trigger. Ward with a choice of
    /// costs (Titania, Rugged Rumbler) reaches it when its Program choice is declined.
    CounterTriggeringStackObject,
    /// CR 702.21: counter the exact spell or ability whose target-selection event created this
    /// trigger unless that object's controller pays `cost`. This is an untargeted event reference,
    /// not a CR 115 stack target. Cackling Prowler and Dirgur Island Dragon use mana; Spectral
    /// Snatcher uses a discard cost.
    CounterTriggeringStackObjectUnlessPays {
        cost: ResolutionCost,
    },
    /// CR 603.2 / 701.6: counter the exact spell whose cast created this untargeted trigger.
    /// Jace, Unraveler of Secrets and Jin-Gitaxias, Progress Tyrant share this instruction.
    CounterTriggeringSpell,
    /// "That creature enters with X additional counters on it": the exact spell whose cast created
    /// this untargeted trigger puts `count` more counters on the permanent it becomes (CR 614.1c).
    /// The count is fixed as this resolves; a spell that has left the stack is unaffected, and so
    /// is a copy of it. Wildgrowth Archaic; Torgal, A Fine Hound uses the same instruction.
    TriggeringSpellEntersWithCounters {
        counter: CounterKind,
        count: Amount,
    },
    /// Copy the exact nonmana activated ability that caused the owning trigger. Rings of
    /// Brighthearth and Locus of Enlightenment use this resultless trigger-only instruction.
    CopyTriggeringActivatedAbility,
    /// CR 707.10: put `count` copies of target spell on the stack, each controlled by this
    /// spell's controller. A copy is **not cast** (no mana, no cast triggers, no storm count) and
    /// ceases to exist after it resolves, or becomes a token if it is a permanent spell (CR
    /// 707.10f). The copy uses the original's chosen modes, X, and targets, and its controller may
    /// choose new targets (CR 707.10c). `count` covers Twincast / Fork / Reverberate (1) and
    /// "copy it twice" effects without a new variant. `spell_filter` restricts the legal target
    /// the same way as [`Self::CounterTargetSpell`] — `card_type: Some(InstantOrSorcery)` for
    /// Twincast / Reverberate ("copy target instant or sorcery spell"); only spells (not
    /// abilities) qualify.
    CopyTargetSpell {
        #[serde(default = "one")]
        count: u32,
        #[serde(default)]
        spell_filter: StackSpellFilter,
        /// How each copy differs from the original (CR 707.9), as a spell and as the token it
        /// becomes: Choreographed Sparks; Double Major's "except it isn't legendary".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        copy_exception: Option<TokenCopyException>,
    },
    /// A permanent already on the battlefield becomes a copy of something else (CR 707.2, layer
    /// 1). It keeps its counters, attachments and status, and the copied values are read once, as
    /// this resolves. A targeted `subject` takes the target group before a targeted `copied`;
    /// author the second group with `distinct_from: [0]` when both are permanents.
    BecomeCopy {
        /// `Source` (The Mycosynth Gardens, Likeness Looter) or `Chosen` (Shuri, Wakandan
        /// Inventor; Kaya, Spirits' Justice).
        subject: EffectSubject,
        copied: CopiedObject,
        /// `UntilEndOfTurn` or `Indefinite`.
        duration: EffectDuration,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        copy_exception: Option<TokenCopyException>,
        /// "with mana value X": the copied target's mana value must equal the X announced for this
        /// activated ability. Outside the stack an {X} in the target's own cost counts as 0.
        #[serde(default, skip_serializing_if = "is_false")]
        mana_value_is_x: bool,
        /// "except it has this ability" (CR 707.9a): the copy also has the resolving activated
        /// ability, as a copiable value. Likeness Looter, Dimir Doppelganger.
        #[serde(default, skip_serializing_if = "is_false")]
        keeps_this_ability: bool,
    },
    /// Narset Transcendent's Phase B observer: register for the next own-hand instant or
    /// sorcery cast this turn, then stage an ordinary trigger that grants the captured spell
    /// Rebound. The trigger stores only the exact committed cast occurrence.
    NextHandInstantOrSorceryGainsReboundThisTurn,
    /// CR 707.10: "copy that spell" for the exact spell whose cast created this untargeted trigger;
    /// its controller may choose new targets for each copy. The spell is copied as it last existed
    /// on the stack if it has left (CR 608.2h). Leyline of Resonance and Fire Lord Azula print it,
    /// Doublecast inside a [`Self::CreateDelayedTrigger`]; storm uses the same instruction.
    CopyTriggeringSpell {
        #[serde(default = "one")]
        count: u32,
    },
    /// Engine-created executor for one delayed Rebound trigger; its private context identifies
    /// the exact Exile incarnation that may be offered to its controller.
    #[serde(skip_deserializing)]
    CastReboundedCard,
    /// CR 702.192a: the first of Paradigm's two instructions, appended to a card's effects as it
    /// loads. Author [`SpellKeyword::Paradigm`] instead.
    #[serde(skip_deserializing)]
    EstablishParadigm,
    /// Engine-created executor for Paradigm's delayed trigger: create a copy of the card in exile
    /// and offer to cast it (CR 707.12).
    #[serde(skip_deserializing)]
    CastParadigmCopy,
    /// Engine-created trigger executor; the trigger's private context identifies the exact cast.
    GrantCapturedSpellRebound,
    /// CR 613.4 layer 7c: give every creature matching `filter` +power/+toughness until end of
    /// turn (the mass, one-shot sibling of [`Self::PumpTarget`]). Untargeted — `filter` selects
    /// the set the same way a static anthem does. Glorious Charge / Inspired Charge
    /// (`controller: YouControl`); attacking-creature pumps reuse the same filter machinery.
    /// `scale` adds one resolution-time [`PtScaleBasis::Amount`] multiple to every affected
    /// creature (CR 608.2h): Terror Tide's -X/-X counts permanent cards in its controller's
    /// graveyard, and Mutilate's counts Swamps. A per-creature `Subject` basis is rejected.
    PumpAll {
        #[serde(default)]
        filter: CreatureScopeFilter,
        power: i32,
        toughness: i32,
        #[serde(default)]
        scale: Option<PtScale>,
    },
    /// CR 701.10b/c: snapshot each creature's signed power and toughness together, then
    /// add those respective values until end of turn. Unnatural Growth and Zopandrel,
    /// Hunger Dominus use this untargeted instruction, including for negative values.
    DoublePowerToughnessAll {
        #[serde(default)]
        filter: CreatureScopeFilter,
    },
    /// CR 303.4: the aura's "Enchant [type]" clause. Authored in `spell_effect` of every Aura
    /// enchantment — it is the sole effect that requires a target during casting, and at resolution
    /// it records the attachment (engine sets `attached_to` before processing this effect). The
    /// `target` filter mirrors the card's "Enchant [type]" line; default is any creature. Validated
    /// at registry load to reject player-kind filters (auras enchant permanents, CR 303.4a).
    AuraAttach {
        #[serde(default = "ObjectFilter::default_creature")]
        target: ObjectFilter,
    },
    /// CR 701.3 / 301.5: attach the exact Equipment source to a chosen permanent. Unlike Equip,
    /// this is an ordinary one-shot instruction and does not impose sorcery timing. Illvoi Light
    /// Jammer, Squire's Lightblade, Meltstrider's Gear, and Barbed Bloodletter share this ETB
    /// primitive.
    AttachSource {
        #[serde(default = "ObjectFilter::default_creature")]
        target: ObjectFilter,
    },
    /// CR 301.5 / 701.3: attach one independently selected Equipment to one selected creature.
    /// Swordsman, Sharp Scoundrel binds both subjects as targets; Vow to Erebor consumes a
    /// generation-bound non-target Equipment choice followed by its existing creature target.
    AttachEquipment {
        equipment: EffectSubject,
        creature: EffectSubject,
    },
    /// CR 611.2c / 613 layer 6: grant one or more keyword abilities to every creature matching
    /// `filter` as this resolves, for the stated duration (until end of turn unless authored
    /// otherwise). Elspeth, Storm Slayer and Sorin, Solemn Visitor last until your next turn.
    /// Untargeted — the one-shot keyword-grant sibling of
    /// [`StaticAbilityDef::AnthemKeyword`]. Covers Overrun (Trample) and Make a Stand
    /// (Indestructible); attacking-creature keyword grants reuse the same snapshot filter.
    GrantKeywordsAll {
        #[serde(default)]
        filter: CreatureScopeFilter,
        keywords: Vec<Keyword>,
        #[serde(
            default = "default_until_end_of_turn",
            skip_serializing_if = "is_until_end_of_turn"
        )]
        duration: ResolvingEffectDuration,
    },
    /// CR 613 layer 6: remove all abilities from the current snapshot of matching creatures
    /// until end of turn. Final Showdown and Vedalken Humiliator share this instruction.
    RemoveAbilitiesAll {
        #[serde(default)]
        filter: CreatureScopeFilter,
    },
    /// CR 611.2 / 613.1f: remove all abilities from one permanent for the stated duration.
    /// Ovinize and Turn to Frog use the until-end-of-turn form; The Wondrous Wasp and Tishana's
    /// Tidebinder use a resolving source's battlefield lifetime.
    RemoveAllAbilities {
        subject: EffectSubject,
        duration: ResolvingEffectDuration,
    },
    /// CR 613 layer 6: grant one or more keyword abilities until end of turn. `Chosen` is an
    /// ordinary permanent target (Boros Charm); `Source` auto-binds an activated or triggered
    /// ability to its own permanent without using the targeting path (Goblin Bird-Grabber).
    GrantKeywords {
        #[serde(default)]
        subject: EffectSubject,
        keywords: Vec<Keyword>,
    },
    /// Rattleback Apothecary and Golem Artisan choose one keyword on resolution, after targets
    /// have been chosen. Uses the same logged choice channel as GrantProtection.
    GrantKeywordChoice {
        #[serde(default)]
        subject: EffectSubject,
        choices: Vec<Keyword>,
    },
    /// CR 702.16 / layer 6: grant protection until end of turn. The explicit option list covers
    /// both color choices and mixed choices such as Apostle's Blessing. `chooser` picks from that
    /// list: "the color of its controller's choice" (Pale Wayfarer) is `ControllerOfTargetGroup`.
    GrantProtection {
        #[serde(default)]
        subject: EffectSubject,
        protection: ProtectionGrant,
        #[serde(default, skip_serializing_if = "PlayerRecipient::is_controller")]
        chooser: PlayerRecipient,
    },
    /// CR 611.2c / 613.1f: the subject gains a triggered ability for the authored duration. The complete
    /// definition is embedded because the ability must keep functioning after the effect or its
    /// source leaves the battlefield. Abnormal Endurance and Fake Your Own Death keep the default
    /// end-of-turn lifetime; Kaya the Inexorable uses an independent indefinite grant.
    GrantTriggeredAbility {
        #[serde(default)]
        subject: EffectSubject,
        ability: Box<TriggeredAbilityDef>,
        #[serde(
            default = "default_until_end_of_turn",
            skip_serializing_if = "is_until_end_of_turn"
        )]
        duration: ResolvingEffectDuration,
    },
    /// Return the event-bound card only from the immediate destination generation in `from`.
    /// Abnormal Endurance references the granted ability's source; Unholy Indenture and
    /// Earthbend reference the observed object. Later zone changes invalidate the return.
    /// A `PreviousEffectObject` reference returns the exact card an earlier Program `Exile`
    /// moved in the same resolution (Momentary Blink, Teleportation Circle). A token never
    /// returns (CR 111.8).
    ReturnTriggeredCard {
        reference: TriggeredCardReference,
        from: Vec<EventZone>,
        #[serde(
            default,
            skip_serializing_if = "TriggeredCardDestination::is_battlefield"
        )]
        destination: TriggeredCardDestination,
        #[serde(default)]
        tapped: bool,
        #[serde(default)]
        controller: ReturnController,
        #[serde(default)]
        entry_counters: Vec<CounterPlacement>,
        /// CR 611.2e: a type-setting continuous effect that applies as the card enters.
        /// Enduring Curiosity and Enduring Innocence use this to return as enchantments.
        #[serde(default)]
        set_types: Option<TypeLineReplacement>,
        /// "Return it to the battlefield ... and suspect it" (Presumed Dead): the permanent
        /// becomes suspected as soon as it has entered (CR 701.60a).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        suspected: bool,
    },
    /// Exile the resolving spell card or ability source, then return that exact card to the
    /// battlefield transformed. Esper Origins and the Neon Dynasty transforming Sagas share
    /// this CR 400.7/712 lifecycle; copies without a physical card cannot return.
    ExileSourceThenReturnTransformed {
        #[serde(default)]
        controller: ReturnController,
        #[serde(default)]
        entry_counters: Vec<CounterPlacement>,
    },
    /// CR 702.167a: return the source card of a craft ability, which that ability's own cost
    /// exiled, to the battlefield transformed under its owner's control. It stays in exile if it
    /// is not a transforming double-faced card, and nothing happens if it has left exile.
    ReturnCraftedSource,
    /// CR 603.7: create a one-shot delayed triggered ability that observes `subject`. The
    /// definition must use a delayed-only trigger condition, or `WheneverPlayerCastsSpell` for
    /// "when you next cast a [filter] spell this turn" (Doublecast; Jeong Jeong, the Deserter), or
    /// an unfiltered `WheneverControllerAttacks` for "when you next attack this turn" (All-Out
    /// Assault). `AtBeginningOfThatCombat` watches the combat phase that the `AdditionalCombatPhase`
    /// right before this instruction added (Moraug, Fury of Akoum; World at War), and does nothing
    /// if none was added.
    /// `subject: None` is reserved for a temporal observer or that next event. `affected_player` captures the exact player context needed
    /// by the delayed ability through an explicit typed Program input.
    CreateDelayedTrigger {
        #[serde(default = "default_delayed_trigger_subject")]
        subject: Option<EffectSubject>,
        #[serde(default)]
        affected_player: Option<PlayerRecipient>,
        ability: Box<TriggeredAbilityDef>,
    },
    /// CR 603.7b: create a delayed trigger that fires on every matching event until `duration`
    /// ends. The shapes are "this turn" for creature combat damage and creature deaths (Jace,
    /// Cunning Castaway; Mistway Spy), and "until end of your next turn, whenever you cast a
    /// spell" with any effects and targets of its own (Season of the Bold), and "at the beginning of
    /// each combat this turn, untap ..." (Full Throttle). `damaged_player` narrows a combat-damage watch to the player this
    /// instruction targets ("whenever a creature you control deals combat damage to that player
    /// this turn": Great Train Heist).
    CreateRepeatingDelayedTrigger {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        damaged_player: Option<PlayerRecipient>,
        #[serde(
            default,
            skip_serializing_if = "RepeatingTriggerDuration::is_this_turn"
        )]
        duration: RepeatingTriggerDuration,
        ability: Box<TriggeredAbilityDef>,
    },
    /// Tamiyo, Field Researcher's necessary specialized target-bound repeating draw. This
    /// closed direct activated profile is distinct from Jace's per-player grouped loot watch.
    CreateWatchedCombatDamageDrawUntilNextTurn {
        target: ObjectFilter,
        ability: Box<TriggeredAbilityDef>,
    },
    /// Sacrifice the exact generation-bound cohort captured by an engine-created delayed
    /// trigger. Mobilize uses this runtime context effect so one delayed ability handles all
    /// tokens made by one resolution without re-querying the battlefield by name.
    SacrificeObservedObjects,
    /// Exile every still-current battlefield object in a token-copy cohort captured by one
    /// engine-created delayed trigger. Mimic Vat, Flameshadow Conjuring, and Molten Echoes share
    /// this one-shot follow-up after a token-copy replacement creates more than one token.
    ExileObservedObjects,
    /// Vronos's closed delayed child: phase out the exact planeswalker incarnations captured
    /// when its +1 resolved, without retargeting or checking their later types/controllers.
    PhaseOutObservedObjects,
    /// "Return the exiled card to its owner's hand" / "put each card exiled with it into its
    /// owner's hand" (CR 607.2a): every card still in exile that this source incarnation exiled,
    /// by a linked ability or by an exiling cast cost. The Champion cycle and Fear of Abduction.
    ReturnCardsExiledWithSourceToHand,
    /// CR 702.185: exile the observed permanent incarnation and grant its owner Warp's
    /// later-turn permission. Runtime delayed effect shared by all Warp cards.
    ExileWarpedObject,
    /// CR 610.3 paired one-shot effects: exile the chosen permanent, then return that exact card
    /// under its owner's control immediately after the exact source generation leaves the
    /// battlefield. Banishing Light and Stormplain Detainment share the nonland form; Trapped in
    /// the Screen narrows it to artifact, creature, or enchantment.
    ExileUntilSourceLeaves {
        target: ObjectFilter,
    },
    /// CR 205.1b / 613.1d: add card types or creature subtypes until end of turn without
    /// replacing the permanent's existing type line. Liquimetal Coating uses a chosen permanent;
    /// source- and event-bound ability effects reuse the same subject vocabulary.
    AddTypes {
        #[serde(default)]
        subject: EffectSubject,
        addition: TypeLineAddition,
    },
    /// CR 613 layer 6: grant keywords until end of turn to the permanents matching `filter`.
    /// The affected set is snapshotted as this effect resolves, rather than remaining dynamic.
    /// Covers Boros Charm and Heroic Intervention.
    GrantKeywordsAllPermanents {
        filter: ObjectFilter,
        keywords: Vec<Keyword>,
    },
    /// Mutational Advantage's counter-based protection. Capture the controller's current
    /// counter-bearing permanents once, then grant those identities hexproof and indestructible
    /// until end of turn and prevent all damage to them for that turn. This deliberately combines
    /// two distinct mechanics over the card's same rules-defined set rather than adding a
    /// speculative generic "has any counter" cohort filter.
    ProtectAllPermanentsYouControlWithCounters,
    /// Apply attack/block rules through the shared combat-legality path until cleanup, or only for
    /// the current combat (`duration`). Source, chosen and created-token scopes bind exact physical objects; matching scopes remain dynamic because these
    /// restrictions modify the rules of the game rather than creature characteristics.
    ApplyCombatRestriction {
        scope: CombatRestrictionScope,
        restriction: CombatRestriction,
        #[serde(default, skip_serializing_if = "CombatRestrictionDuration::is_default")]
        duration: CombatRestrictionDuration,
    },
    GainLife {
        amount: Amount,
        #[serde(default, skip_serializing_if = "PlayerRecipient::is_controller")]
        who: PlayerRecipient,
    },
    /// CR 119.3: the players named by `who` lose life. **Untargeted** — neither "you" nor
    /// "each opponent" uses the word "target" (CR 115.1), so this is deliberately absent from
    /// `spell_effect_kind_needs_target` and [`SpellEffectKind::target_filters`]. Adding it to
    /// either would make every `LoseLife`-only card demand a target.
    ///
    /// Thoughtseize and Reanimate use the default `Controller`; Infectious Horror and Caged
    /// Zombie use `EachOpponent`. `EachPlayer` shares the same recipient vocabulary for cards
    /// that affect everyone without targeting.
    LoseLife {
        amount: LifeAmount,
        #[serde(default)]
        who: PlayerRecipient,
    },
    TargetPlayerGainsLife {
        amount: Amount,
        target: ObjectFilter,
    },
    TargetPlayerLosesLife {
        amount: Amount,
        target: ObjectFilter,
    },
    /// "Target opponent blights 2" (Champion of the Weird): the target chooses the creature.
    TargetPlayerBlights {
        count: u32,
        target: ObjectFilter,
    },
    /// Vraska's fixed-nine poison difference. The count is snapshotted at resolution and
    /// routed through counter replacements; it is neither assignment nor proliferation.
    PoisonTargetUpToNine {
        target: ObjectFilter,
    },
    /// Fixed poison placement through the shared player-counter planner (Ajani's emblem and
    /// Caress of Phyrexia's poison instruction). This is not a distributed counter announcement.
    PutPoisonCountersOnTargetPlayer {
        count: u32,
        target: ObjectFilter,
    },
    /// "Each opponent loses N life. You gain life equal to the life lost this way." The gain is one
    /// event for the sum (Blood Tithe; Exsanguinate for an announced X).
    EachOpponentLosesLifeYouGainEqual {
        amount: Amount,
    },
    /// Exile a permanent-valued subject. Haywire Mite and Oblivion Strike choose an ordinary
    /// target; Spiral into Solitude and Path to Redemption use the exact attached object without
    /// turning that instruction into a target.
    Exile {
        #[serde(default)]
        subject: EffectSubject,
        /// Duplicant's optional entry trigger records the exact object incarnation its
        /// controller exiles for the source's linked imprint ability.
        #[serde(default)]
        linked_exile_id: Option<AbilityLinkId>,
    },
    /// Exile every chosen permanent and graveyard card at once, linking each to this source for
    /// its other ability (CR 607.2a). One target group chooses from both zones (Aurelia's
    /// Vindicator). If the source already left, the cards stay exiled: nothing refers to that
    /// former object any more.
    ExilePermanentsOrGraveyardCards {
        permanents: ObjectFilter,
        graveyard: GraveyardFilter,
        linked_exile_id: AbilityLinkId,
    },
    /// Kaya, Intangible Slayer's fixed −3 tail after its sole target's exile attempt. The chosen
    /// target is a creature or enchantment; if it is not an Aura after that attempt, create a
    /// White 1/1 Spirit creature token with Flying copying its current or last-known values.
    /// Only direct legacy ability effect lists are admitted in this schema increment.
    ExileTargetAndCopyUnlessAura {
        subject: EffectSubject,
    },
    /// CR 702.26: phase out the one target creature selected by this direct ability instruction.
    /// Teferi, Master of Time is the reviewed consumer. The subject remains closed to one
    /// chosen Creature that its controller does not control; this is not a reusable program leaf.
    PhaseOut {
        subject: EffectSubject,
    },
    /// Exile a permanent-valued subject and let the resulting card's owner cast it from exile
    /// for the stated alternative mana cost while that exact generation remains there. Airbend
    /// uses `{2}` and sets `airbend`; Release to the Wind grants the same permission with a zero cost.
    ExileWithOwnerCastPermission {
        #[serde(default)]
        subject: EffectSubject,
        alternative_cost: ManaCost,
        /// CR 701.65: this instruction is the airbend keyword action.
        #[serde(default, skip_serializing_if = "is_false")]
        airbend: bool,
    },
    /// Exile the top card of the named player's library and let that player play the exact
    /// resulting object for the stated window. Clockwork Percussionist and Impossible Inferno
    /// use the default "until the end of your next turn"; Heroes for Hire uses "this turn".
    /// Burning Curiosity's count reads a cast cost, Archaic's Agony's the excess damage dealt. The
    /// engine owns physical identity, expiry, and legality.
    ///
    /// "Target opponent exiles the top card of their library. Until end of turn, you may play that
    /// card" (Knacksaw Clique) is a `TargetedPlayer` with `granted_to: Controller`.
    ExileTopWithPlayPermission {
        player: PlayerRecipient,
        #[serde(default = "default_amount_one")]
        count: Amount,
        #[serde(
            default,
            skip_serializing_if = "ExilePlayPermissionDuration::is_default"
        )]
        duration: ExilePlayPermissionDuration,
        #[serde(default, skip_serializing_if = "ExilePlayPermissionHolder::is_default")]
        granted_to: ExilePlayPermissionHolder,
    },
    /// CR 701.57: Chimil, the Inner Sun and Geological Appraiser discover a fixed value. Exile
    /// cards until a nonland card with that mana value or less is found; offer a free cast whose
    /// resulting spell also meets the bound, otherwise put it into its owner's hand, then random-
    /// bottom the rest of that exact revealed cohort.
    Discover {
        value: u32,
    },
    /// CR 702.85: resolve one captured Cascade instance using the source spell's cast-time
    /// mana value. Unlike Discover, the nonland hit and resulting spell must both be strictly
    /// lower in mana value, and every uncast exiled card returns to the library bottom.
    Cascade {
        source_mana_value: u32,
    },
    /// Beseech the Mirror: if `condition` holds, the controller may cast the card the preceding
    /// search exiled face down, without paying its mana cost, as a spell with mana value at most
    /// `max_mana_value` (CR 608.2g). A card that isn't cast this way goes to its owner's hand.
    CastExiledSearchCardOrPutInHand {
        condition: CastCostReceiptCondition,
        max_mana_value: u32,
    },
    /// Return a battlefield permanent to its owner's hand. A chosen subject uses the normal
    /// targeting contract (Unsummon, Boomerang); a source-bound subject is untargeted and keeps
    /// CR 400.7 generation identity (Wingspan Stride).
    ReturnToOwnersHand {
        subject: EffectSubject,
    },
    /// Sunderflock's filtered return and Evacuation's unconditional mass creature return.
    /// Selection uses current battlefield characteristics; all departures share one snapshot.
    ReturnAllToOwnersHand {
        #[serde(default = "ObjectFilter::default_creature")]
        kind: ObjectFilter,
    },
    /// Move a permanent-valued subject to its owner's library (CR 400.3). Chosen subjects retain
    /// ordinary target legality; Watery Grasp uses the exact attached object untargeted.
    PutInOwnersLibrary {
        subject: EffectSubject,
        placement: LibraryPlacement,
    },
    /// Exile the source and/or every permanent an earlier instruction chose, in one event, and
    /// publish the exact exiled incarnations for `ReturnExiledCohort`. Fortune, Loyal Steed.
    /// `[Chosen(..)]` exiles targets together, and may bind a `for_each_opponent` target group:
    /// Kaya, Spirits' Justice.
    ExilePermanents {
        subjects: Vec<EffectSubject>,
    },
    /// Return the cards the bound `ExilePermanents` exiled, simultaneously, if each is still that
    /// incarnation in exile (CR 400.7). A token never returns (CR 111.8).
    ReturnExiledCohort {
        #[serde(default)]
        controller: CohortReturnController,
    },
    /// CR 400.3 / 701.24: move every current permanent-valued subject into its owner's library,
    /// then shuffle each affected library once. Subjects share one simultaneous departure
    /// snapshot. Floodpits Drowner and Void Stalker use this indivisible instruction.
    ShufflePermanentsIntoOwnersLibraries {
        subjects: Vec<EffectSubject>,
    },
    /// Teferi, Temporal Pilgrim's ultimate: move the targeted player's nonland permanents to
    /// their owners' libraries as one simultaneous cohort, then shuffle each represented library.
    /// A live target's current control set is read at this instruction; a departed target uses its
    /// 800.4i last-known control receipt. The scope stays fixed to nonlands, with no generic filter.
    ShuffleNonlandPermanentsIntoOwnersLibraries {
        players: RelativePlayerSet,
    },
    /// Move a card from a graveyard to hand or battlefield (CR 400.1: graveyard is public).
    /// Raise Dead / Disentomb (creature → hand); future reanimation (creature → battlefield).
    /// The `filter` selects which graveyard and which card types are legal targets; the engine
    /// validates this at cast time and again at resolution (fizzle if no longer legal).
    MoveGraveyardCards {
        filter: GraveyardFilter,
        destination: GraveyardDestination,
        /// Pair this exile instruction with a later `ReturnLinkedExiledCards` instruction on the
        /// same card face. Omitted for ordinary graveyard movement.
        #[serde(default)]
        linked_exile_id: Option<AbilityLinkId>,
        /// Modifiers applied to a card entering the battlefield from a graveyard. Portal to
        /// Phyrexia adds Phyrexian to the returned permanent; omitted for other destinations.
        #[serde(default)]
        entry_modifiers: Vec<ResolvingPermanentModifier>,
        /// Which of the returned cards `entry_modifiers` change; every one when omitted. Each card is
        /// read in the graveyard as the effect applies (CR 608.2h). "Return it to the battlefield if
        /// it's an artifact creature card. Otherwise, return it ... and it's a 3/3 Robot artifact
        /// creature with flying" (Brilliance Unleashed). Only for a permanent that "is" changed: one
        /// that "becomes" something enters unchanged first (CR 611.2e).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        modified_cards: Option<ZoneCardFilter>,
        /// "You may put one of those cards ... onto the battlefield instead of putting it into
        /// your hand" (Back for Seconds). Requires the hand destination.
        #[serde(default)]
        one_to_battlefield: Option<OneToBattlefieldInstead>,
        /// "... to the battlefield attached to a creature you control" (One Last Job, Nomad
        /// Mythmaker). The host is chosen as the card enters, not targeted. An Aura with no legal
        /// host stays where it is (CR 303.4g); an Equipment enters unattached (CR 301.5).
        #[serde(default)]
        attached_to: Option<ObjectFilter>,
    },
    /// Move each targeted card from exile to its owner's hand or library. Any face-up exiled card
    /// the filter matches is a legal target; cards tied to the source that exiled them use
    /// `ReturnLinkedExiledCards`.
    MoveExiledCards {
        filter: super::ExiledCardFilter,
        destination: super::ExiledCardDestination,
    },
    /// CR 611.2a: each targeted graveyard card gains a keyword until end of turn. The grant belongs
    /// to that exact card object, so any zone change ends it (CR 400.7). The Flashback instant and
    /// Sphinx of Forgotten Lore grant flashback, Songcrafter Mage harmonize, and Cursecloth
    /// Wrappings embalm.
    GrantGraveyardKeyword {
        filter: GraveyardFilter,
        keyword: GraveyardKeyword,
        cost: GraveyardKeywordCost,
    },
    /// CR 406.6 / 607.2a: return the exact cards still in exile from a paired source-incarnation
    /// link. The identity foundation is shared with cards such as Sisters of Stone Death. By
    /// default every matching card returns (Ghost Vacuum); `targeted` returns only the matching
    /// linked cards chosen as targets (The Darkness Crystal).
    ReturnLinkedExiledCards {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
        filter: ZoneCardFilter,
        #[serde(default, skip_serializing_if = "is_false")]
        targeted: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        tapped: bool,
        #[serde(default)]
        entry_counters: Vec<CounterPlacement>,
        #[serde(default)]
        entry_modifiers: Vec<ResolvingPermanentModifier>,
    },
    /// Mimic Vat's imprint branch returns earlier linked Exile incarnations after attempting to
    /// link the exact preceding graveyard object. The new Exile receipt is excluded only when it
    /// actually reached Exile and registered under this producer/link occurrence.
    ReturnOtherLinkedExiledCards {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
    },
    /// CR 701.13a: exile the complete matching graveyard cohort without targeting.
    /// Soul-Guide Lantern uses Opponents; Relic of Progenitus uses All. Selection
    /// uses printed card values at resolution and all departures are simultaneous.
    ExileGraveyards {
        players: RelativePlayerSet,
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
        /// Link cards that actually reach Exile to this ability's source incarnation and ability.
        #[serde(default)]
        linked_exile_id: Option<AbilityLinkId>,
        /// Scrap Mastery / Living Death retain only this instruction's actual post-exile
        /// incarnations through later instructions of the same resolving spell.
        #[serde(default)]
        capture_exile_cohort: Option<ExiledCohortId>,
    },
    /// "Exile a card at random from your graveyard." The bound result is the exiled card, or empty
    /// when the graveyard has none. Tersa Lightshatter and Advanced Reconstruction.
    ExileRandomGraveyardCard,
    /// "You may play that card this turn": the controller may play each card the bound exile
    /// instruction put into exile, for its normal costs and at its normal times. A card that has
    /// since left exile gets no permission (CR 400.7). Tersa Lightshatter, Advanced Reconstruction;
    /// [`Self::ExileTopWithPlayPermission`] is the one-instruction form for a library's top cards.
    AllowPlayingExiledCards {
        #[serde(
            default,
            skip_serializing_if = "ExilePlayPermissionDuration::is_default"
        )]
        duration: ExilePlayPermissionDuration,
    },
    /// Return the surviving captured incarnations, simultaneously under their owners' control.
    ReturnExiledCohortToOwnersBattlefield {
        cohort_id: ExiledCohortId,
    },
    /// Primevals' Glorious Rebirth / Triumphant Reckoning keep the `Controller` scope; Liliana
    /// Vess and Rise of the Dark Realms demonstrate returning matching cards from `All` players.
    /// The selected cards enter together under the resolving spell or ability's controller.
    ReturnAllGraveyardPermanents {
        players: RelativePlayerSet,
        filter: ZoneCardFilter,
    },
    /// Return matching permanent cards from the controller's graveyard whose out-of-stack mana
    /// value compares with the cast spell's chosen X (CR 107.3a, 107.3i, 107.3g, 202.3e): at most
    /// X for Ascend from Avernus, exactly X for Fix What's Broken.
    ReturnAllGraveyardPermanentsWithManaValueX {
        #[serde(default)]
        comparison: XManaValueComparison,
        filter: ZoneCardFilter,
    },
    /// Eerie Ultimatum: choose any number of differently named permanent cards from the
    /// controller's graveyard and return the chosen cards together. The engine freezes the
    /// eligible incarnations at choice time, then sends the selected cohort through one entry
    /// batch so replacement effects and other entry choices see the simultaneous event.
    ReturnDifferentNamedPermanentsFromGraveyard,
    /// "Mill six cards, then put all instant and sorcery cards from among them into your hand"
    /// (Gleam of Death); "puts each Goblin card milled this way into their hand" (Grub's Command).
    /// Reads the bound Mill result; there is no choice, and each card goes to its owner's hand,
    /// which is the milling player's. A card a replacement put into another public zone still
    /// counts as milled.
    PutMilledCardsIntoHand {
        filter: ZoneCardFilter,
    },
    /// Resolution-time selection and ordinary movement from the current controller's graveyard,
    /// every graveyard or an explicitly bound typed card-result cohort. Program compilation enforces
    /// the required input for the cohort form; it never falls back to a broader live zone.
    ///
    /// Up to `count` cards are chosen together and move at the same time: Smuggler's Surprise
    /// ("up to two creature and/or land cards from among the milled cards") and Lively Dirge.
    /// `max_total_mana_value` bounds the chosen cards' mana values together (Lively Dirge's "with
    /// total mana value 4 or less"; Call of the Death-Dweller sets the same budget on targets). The
    /// client is told every legal combination, which stays small only for one or two cards.
    ChooseCard {
        source: ChooseCardSource,
        filter: ZoneCardFilter,
        destination: GraveyardDestination,
        #[serde(default)]
        optional: bool,
        #[serde(default = "default_choose_card_count", skip_serializing_if = "is_one")]
        count: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_total_mana_value: Option<u32>,
        /// The player who chooses, from their own graveyard: "they exile a nonland card from their
        /// graveyard" (Azula, Cunning Usurper) is a `TargetedPlayer`.
        #[serde(default, skip_serializing_if = "PlayerRecipient::is_controller")]
        chooser: PlayerRecipient,
        /// CR 607.2a: the link under which the source records the card it exiles.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        linked_exile_id: Option<AbilityLinkId>,
    },
    /// Choose one currently present card from a source-incarnation-linked Exile set at
    /// resolution. Currency Converter and Nautiloid Ship demonstrate the two bounded
    /// destinations: the card owner's graveyard or the ability controller's battlefield.
    ChooseLinkedExiledCard {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
        filter: ZoneCardFilter,
        destination: LinkedExiledCardDestination,
        #[serde(default)]
        optional: bool,
    },
    /// Offer one exact linked Exile object for casting/playing as the current resolving
    /// instruction. Hideaway and Smuggler's Buggy share the authorization; Mosswort Bridge uses
    /// Play and its land timing exception. The Buggy follow-up is narrowly bound to a successful
    /// cast and the exact surviving source incarnation.
    PlayLinkedExiledCard {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
        play_kind: LinkedExiledCardPlayKind,
        #[serde(default)]
        return_source_to_owner_hand_if_cast: bool,
    },
    /// CR 608.2g: "you may cast a spell from among cards you own exiled with this", paying its costs
    /// while this ability resolves (Boiling Rock Rioter). The offer covers every matching linked
    /// card at once and ends after one spell. `spell_filter` reads the spell as it would be cast.
    CastLinkedExiledCard {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
        spell_filter: ZoneCardFilter,
    },
    /// "Target player mills N cards" (CR 701.17). The Ancient One reads the count from the card
    /// it discarded.
    MillTargetPlayer {
        count: Amount,
        target: ObjectFilter,
    },
    /// CR 701.17: mill the players named by `who` without targeting them. Gorging Vulture and
    /// Tribune of Rot use the default `Controller`; player-relative trigger effects can reuse the
    /// remaining [`PlayerRecipient`] variants without pretending that "you" is a target.
    Mill {
        count: Amount,
        #[serde(default)]
        who: PlayerRecipient,
    },
    /// Choose cards from a target hand and perform the explicit discard or direct-exile action.
    /// Mind Rot and Coercion use Discard; Aggressive Negotiations uses Exile.
    /// `chooser` distinguishes the affected-player default (Mind Rot), controller-selected
    /// revealed cards (Coercion, Thoughtseize), and seeded random choice (Hymn to Tourach).
    /// When `count` exceeds the hand size, the player discards all remaining cards.
    /// Cards covered: Mind Rot, Hymn to Tourach, Coercion, Thoughtseize, and Arcane Omens
    /// (X is read as the spell resolves).
    ChooseHandCards {
        action: HandCardAction,
        count: Amount,
        target: ObjectFilter,
        #[serde(default)]
        chooser: HandCardChooser,
        /// Optional card-type restriction on the chosen cards. The complete hand remains visible
        /// to the authorized chooser; legality is published separately.
        #[serde(default)]
        card_filter: Option<CardTypeFilter>,
        /// Whether the chooser may decline after seeing the hand.
        #[serde(default)]
        optional: bool,
        /// Whether the full hand window is chooser-private or publicly revealed while the choice
        /// remains pending. Selection legality is still carried separately by the engine.
        #[serde(default)]
        visibility: HandChoiceVisibility,
        /// The resolving controller may cast the exiled cards for as long as they remain exiled.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cast_permission: Option<ExiledCardCastPermission>,
        /// "Target player reveals N cards from their hand. You choose one of them": the affected
        /// player first picks this many cards to reveal, and `chooser` then picks only among
        /// those. The rest of the hand stays hidden. A hand no larger than N is revealed whole.
        /// Klaw, Sonic Subjugator; also the shape of Blackmail and Mire's Toll.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reveals: Option<Amount>,
    },
    /// Resolution-program-only private choice from the resolving controller's live hand.
    /// Unlike ChooseHandCards, this action does not move cards; it yields a generation-keyed
    /// hand cohort for an explicitly bound follow-up such as Brainstorm's library return.
    SelectHandCards {
        count: Amount,
        #[serde(default)]
        ordered: bool,
        prompt: String,
    },
    /// Resolution-program-only movement of the exact cohort produced by SelectHandCards.
    PutSelectedHandCardsOnLibraryTop,
    /// Destroy every battlefield permanent matching `kind` (CR 701.7). Untargeted, so it
    /// ignores hexproof/shroud and never fizzles. `kind` selects the affected set — `Creature`
    /// for Wrath of God / Day of Judgment, `AnyPermanent` for "destroy all permanents". Only
    /// object kinds are legal (validated at load); player kinds make no sense here.
    /// `prevent_regeneration: true` means regeneration shields are bypassed (Wrath of God:
    /// "they can't be regenerated", CR 701.19c).
    DestroyAll {
        #[serde(default = "ObjectFilter::default_creature")]
        kind: ObjectFilter,
        /// "with mana value X or less" for the spell's announced X (Vicious Rivalry).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana_value_x: Option<XManaValueComparison>,
        #[serde(default)]
        prevent_regeneration: bool,
    },
    /// CR 701.13a: exile the simultaneous current battlefield cohort, without targeting.
    /// Farewell selects artifacts/creatures/enchantments; Final Judgment selects creatures.
    ExileAll {
        kind: ObjectFilter,
        /// Dynamic cohort ceiling supplied by one announced activated-ability X value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_mana_value_limit: Option<ManaValueLimit>,
        /// CR 610.3: when true, this cohort returns under its owners' control as this exact
        /// source incarnation leaves the battlefield. This is an ability-only mode.
        #[serde(default, skip_serializing_if = "is_false")]
        until_source_leaves: bool,
    },
    /// CR 701.21: each affected controller sacrifices the matching simultaneous cohort.
    /// All Is Dust selects colored permanents; Living Death selects every creature.
    SacrificeAll {
        #[serde(default, skip_serializing_if = "mass_player_set_is_all")]
        players: MassPlayerSet,
        filter: ObjectFilter,
    },
    /// CR 701.19: put a regeneration shield on target creature. The next time that creature would
    /// be destroyed this turn, instead tap it, remove it from combat, and clear all damage from it.
    /// The shield lives on the regenerated object, not on the effect's source, so it is valid on
    /// abilities (Cudgel Troll's `{G}: Regenerate`, Drudge Skeletons' `{B}: Regenerate`) and on
    /// spells with a chosen subject (Death Ward, Mending Touch: "Regenerate target creature.").
    /// Source-relative subjects stay ability-only through the shared spell-subject check.
    Regenerate {
        #[serde(default)]
        subject: EffectSubject,
    },
    /// Deal `amount` damage to every battlefield permanent matching `kind` (CR 119), and to every
    /// player in `and_players`, as one damage event (CR 120.2b, 120.4). Untargeted.
    /// `Creature` covers Pyroclasm-style sweeps; a disjunction with planeswalkers covers
    /// Calamitous Cave-In. Only object kinds are legal in `kind` (validated at load).
    DamageAll {
        amount: Amount,
        /// Relative controller scope for the affected permanents. The default `All` preserves
        /// legacy unqualified sweeps; opponent- and controller-scoped variants share the same
        /// mass-damage vocabulary without smuggling controller relationships into `kind`.
        #[serde(default, skip_serializing_if = "mass_player_set_is_all")]
        players: MassPlayerSet,
        #[serde(default = "ObjectFilter::default_creature")]
        kind: ObjectFilter,
        /// Players dealt the same damage in the same event, independent of `players`:
        /// "each creature and each player" (Volcanic Fallout, Pestilence Demon) is `All`;
        /// "each opponent and each creature they control" (Tectonic Hazard, Goblin
        /// Chainwhirler) pairs `Opponents` with `players: Opponents`; "each creature and each
        /// opponent" (Archangel Avacyn) pairs `Opponents` with the default `players`. One batch
        /// gives prevention, replacement, lifelink (CR 702.15b) and damage observers one event,
        /// which two separate instructions cannot. A targeted set must name `players`' group.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        and_players: Option<MassPlayerSet>,
        /// "deals 1 damage to any target and 2 damage to each creature" (Wildfire Howl): one
        /// target dealt its own amount in the same event. A creature that is both the target and
        /// part of the sweep is dealt the sum. Skipped when the target group chose no target,
        /// such as an unpromised gift's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        and_target: Option<Box<TargetedSweepDamage>>,
    },
    /// CR 111 / 707: create `count` tokens copying the specified permanent under the
    /// resolving object's controller (Cackling Counterpart, Colorstorm Stallion).
    /// Copies use the source's copiable values, not later continuous modifications.
    CreateTokenCopies {
        count: Amount,
        source: TokenCopySource,
        /// Who creates the tokens. A targeted player takes the target group before the copied
        /// permanent's: "Target player creates a token that's a copy of target creature you
        /// control" (Echocasting Symposium).
        #[serde(default, skip_serializing_if = "PlayerRecipient::is_controller")]
        who: PlayerRecipient,
        /// Fixed copy characteristics (e.g. Kaya's 1/1 flying Spirit or The Scarab God's 4/4
        /// Zombie). Omitted to preserve ordinary CR 707 copy behavior.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        copy_exception: Option<TokenCopyException>,
        /// "Sacrifice it at the beginning of the next end step" (The Fire Crystal, Molten
        /// Duplication), covering every token the instruction made.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sacrifice_timing: Option<DelayedTokenSacrificeTiming>,
        /// "Create a tapped and attacking token that's a copy of it" (Calamity, Galloping
        /// Inferno). The controller chooses whom each token attacks (CR 508.4); with nobody to
        /// attack, the tokens still enter tapped.
        #[serde(default, skip_serializing_if = "is_false")]
        tapped_and_attacking: bool,
    },
    /// CR 701.36: choose a creature token you control during resolution, then copy it.
    /// Untargeted (Wake the Reflections, Rootborn Defenses).
    Populate,
    /// CR 701.47: if necessary create a black 0/0 Army creature token of `subtype`, choose an
    /// Army creature you control, put `count` +1/+1 counters on it, then add `subtype` if needed.
    /// Goblin-town Flunkies / Misty Mountains Raider and the established Zombie form share this
    /// non-targeting, resumable action.
    Amass {
        subtype: ArmySubtype,
        count: Amount,
    },
    /// CR 111: create `count` token permanents of the registry-defined [`token`](crate::token_def)
    /// under the chosen controller. Untargeted — the characteristics come from the
    /// [`TokenDefinition`](crate::token_def::TokenDefinition); only `count` and `who` vary per
    /// maker. Covers Raise the Alarm / Dragon Fodder (`Controller`, count 2), Curse of Opulence
    /// (`AttackingOpponentsOfDefendingPlayer`), and symmetrical makers (`EachPlayer`). Token
    /// *copies* of existing permanents (CR 707) are a separate effect.
    CreateTokens {
        /// Token id (slug of the token's name) in the registry's token namespace.
        token: String,
        count: Amount,
        #[serde(default)]
        who: PlayerRecipient,
        /// Whether the complete ordinary token cohort enters the battlefield tapped. This is
        /// initial entry status, not a later tap action (CR 110.5b).
        #[serde(default)]
        tapped: bool,
        #[serde(default)]
        sacrifice_timing: Option<DelayedTokenSacrificeTiming>,
        /// CR 111.4: the creating effect defines an N/N creature token, replacing the registered
        /// definition's power and toughness as copiable values (CR 707.2). Endure's N/N Spirit
        /// (CR 701.63a) and "create an X/X" makers such as Gelatinous Genesis use it. The amount
        /// is fixed once as the instruction resolves.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        power_toughness: Option<Amount>,
    },
    /// CR 111 / 303.4i: the controller creates one Aura token for each permanent `attached_to`
    /// names; each token enters already attached. All of them enter as one event. A token whose
    /// host is undefined, or that its Aura can't legally enchant, isn't created. The seven Role
    /// tokens (CR 111.10j-r) and Estrid, the Masked's Mask token are made this way. The registry
    /// requires `token` to be an Aura.
    CreateAttachedTokens {
        token: String,
        attached_to: AttachedTokenHosts,
    },
    /// CR 701.16a: each recipient investigates `count` times ([`CLUE_TOKEN_ID`]). Each investigate is a separate
    /// keyword action that creates one registry-defined Clue token (CR 111.10f), so "investigate
    /// twice" is two token-creation events rather than one cohort of two (Ezrim, Agency Chief;
    /// Detective's Satchel). Single investigates (Deduce, the investigate lands) use `count: 1`;
    /// "Target player investigates" (Panther Pounce) selects the recipient through `who`.
    /// Cards that create a Clue without investigating (Zuko's Exile) keep `CreateTokens`.
    Investigate {
        count: Amount,
        #[serde(default)]
        who: PlayerRecipient,
    },
    /// The controller's speed increases by `amount`; a player with no speed gains that speed
    /// (CR 702.179c). Specialized: the rules' inherent speed ability (CR 702.179d) is its only
    /// user, because no printed card increases speed directly.
    IncreaseSpeed {
        amount: u32,
    },
    /// CR 702.174b: give this object's promised gift to the opponent chosen as its gift cost was
    /// paid (CR 702.174a). The player and the promise come from the cast receipt: a resolving gift
    /// spell reads its own (a copy keeps the original's promise and player), and a permanent's
    /// gift trigger reads the receipt of the spell that became that exact permanent. Nothing
    /// happens if no gift was promised or the chosen player has left the game. A gift instant or
    /// sorcery lists it first, because the gift comes before every other effect (CR 702.174j);
    /// a gift permanent puts it alone in a "When this enters, if its gift cost was paid" trigger.
    /// Blooming Blast and Scrapshooter share it; the registry checks both shapes.
    GiveGift {
        gift: GiftKind,
    },
    /// CR 111 / 603.6: create one of each named token simultaneously under the resolving
    /// controller. Triplicate Titan and Bestial Menace need heterogeneous cohorts; separate
    /// CreateTokens instructions retain their separate event boundaries.
    CreateTokenBatch {
        tokens: Vec<String>,
    },
    /// CR 508.4 / 603.7: create a cohort under the resolving object's controller, tapped and
    /// attacking engine-chosen defending recipients. Each token's recipient is chosen separately;
    /// the complete cohort enters simultaneously and may create one delayed next-end-step
    /// sacrifice trigger. Mobilize cards such as Shock Brigade and Reigning Victor share this
    /// primitive. These creatures enter attacking but were never declared as attackers.
    CreateAttackingTokens {
        /// Token id in the registry's token namespace.
        token: String,
        count: Amount,
        #[serde(default)]
        sacrifice_timing: Option<DelayedTokenSacrificeTiming>,
    },
    /// CR 122/121.6: put `count` counters of `counter` on `subject` (default: a chosen creature
    /// target). The `counter` kind covers both +1/+1 counter spells
    /// (Battlegrowth, Common Bond) and -1/-1 counter spells (Instill Infection) without a new
    /// variant. Use `Source` for an ability that puts counters on its own source
    /// (modular/graft/outlast self-buffs). Counter *removal* spells are deferred — counter
    /// removal in MTG is almost always an ability cost (see the plan's `AbilityCost` phase).
    /// Mandatory CR 701.68 instruction. Unlike a Blight payment, it completes even when
    /// no creature can receive counters (Chaos Spewer; the same operation backs Dream Seizer).
    Blight {
        count: u32,
    },
    /// CR 701.44: the subject explores. This covers targeted Explore instructions such as a Map
    /// token and source-bound instructions such as Jadelight Ranger. Only a chosen permanent or
    /// the ability's own source can explore; the engine snapshots the exact object generation and
    /// its controller when resolution begins.
    Explore {
        subject: EffectSubject,
    },
    /// CR 701.50: the subject connives `count`. Its controller draws `count` cards, discards
    /// `count` cards, then puts one +1/+1 counter on it for each nonland card discarded; plain
    /// "connives" is connive 1 (CR 701.50a), "connives X" is connive N (CR 701.50d). Covers
    /// source-bound instructions (Raffine's Informant, Hypnotic Grifter) and chosen permanents
    /// (Mob Lookout, Spymaster's Vault). The engine snapshots the exact object generation and its
    /// controller as resolution begins, so a departed subject still connives through last known
    /// information but receives no counter (CR 701.50b). Connive 0 is no event (CR 701.50e).
    Connive {
        subject: EffectSubject,
        #[serde(default = "default_amount_one")]
        count: Amount,
    },
    PutCounters {
        counter: CounterKind,
        count: Amount,
        #[serde(default)]
        subject: EffectSubject,
    },
    /// "Put up to `count` counters on this creature. This ability can't cause the total number of
    /// [those] counters on this creature to be greater than `maximum_total`." The ability's
    /// controller chooses the number as it resolves, and no counter replacement can take the
    /// placement past the maximum. The four Clockwork creatures print it; `maximum_total` is
    /// required because every card with this instruction states one, which also bounds the prompt.
    PutUpToCountersOnSource {
        counter: CounterKind,
        count: Amount,
        maximum_total: u32,
    },
    /// Announce a fixed total divided among the chosen creature targets before paying costs
    /// (CR 601.2d, 602.2b). Ajani, Sleeper Agent and Ajani, Mentor of Heroes share this leaf;
    /// their authored target groups distinguish optional targets and controller restrictions.
    /// Omnivorous Flytrap announces its division as its trigger is put on the stack (CR 603.3d).
    /// Synchronized Charge and Biogenic Upgrade announce theirs as the spell is cast.
    /// Admitted only as the one distribution of an instant or sorcery's effect list, of one mode of
    /// a modal spell, or of a direct nonmodal activated or triggered ability list with a
    /// battlefield source.
    DistributeCounters {
        counter: CounterKind,
        count: u32,
        subject: EffectSubject,
    },
    /// "Distribute `count` counters among any number of ..." without targeting: the controller
    /// divides them as the instruction is followed, among permanents that match `filter` then
    /// (CR 608.2d), and all the counters are put at once. Crashing Wave; Vastwood Hydra.
    DistributeCountersAmong {
        counter: CounterKind,
        count: u32,
        filter: ObjectFilter,
    },
    /// CR 122: put `count` counters of `counter` on every creature matching `filter`. Untargeted —
    /// the mass, one-shot sibling of [`Self::PutCounters`], mirroring [`Self::PumpAll`] and
    /// [`Self::GrantKeywordsAll`]. Web-Warriors, Ridgescale Tusker, and Primeval Protector share
    /// this instruction.
    PutCountersAll {
        counter: CounterKind,
        count: Amount,
        #[serde(default)]
        filter: CreatureScopeFilter,
    },
    /// CR 122: put `count` counters on each planeswalker controlled by the resolving ability's
    /// controller. Brokers Ascendancy uses the unrestricted scope; Garruk's Wolf restricts it
    /// to planeswalkers with one subtype, evaluated from current derived characteristics.
    PutCountersAllPlaneswalkers {
        counter: CounterKind,
        count: Amount,
        #[serde(default)]
        exclude_self: bool,
        #[serde(default)]
        subtype: Option<PlaneswalkerCounterSubtype>,
    },
    /// Ajani Steadfast's single instruction puts a +1/+1 counter on each controlled creature and
    /// a loyalty counter on each other controlled planeswalker. The existing creature and walker
    /// mass-counter leaves cannot preserve one replacement event for a dual-type permanent.
    PutCountersOnCreaturesAndOtherPlaneswalkers,
    /// CR 701.34: choose any number of permanents and/or players with counters, then add one of
    /// each kind already on each chosen recipient. Atraxa, Evolution Sage, Inexorable Tide,
    /// Tezzeret's Gambit, Flux Channeler, and Karn's Bastion share this action.
    Proliferate,
    /// CR 701.10e: put on each subject as many counters as it already has, as an ordinary
    /// effect-origin placement. `counter: None` doubles every kind (Deepglow Skate, Gilder
    /// Bairn); a named kind doubles only that one (Omnivorous Flytrap).
    DoubleCounters {
        #[serde(default)]
        counter: Option<CounterKind>,
        subject: EffectSubject,
    },
    /// Aetheric Amplifier doubles counters on the player controlling the resolving ability.
    /// Model admission is limited to a direct legacy leaf in the supported activated-modal owner.
    DoubleYourCounters,
    /// Heirloom Auntie and Reluctant Dounguard remove counters without paying a cost.
    RemoveCounters {
        counter: CounterKind,
        count: u32,
        #[serde(default)]
        subject: EffectSubject,
    },
    /// Replicating Ring and Lightning Coils remove the entire live count of one named kind.
    /// `None` removes every counter of every kind (CR 122.1), as in Perfect Intimidation's
    /// "Remove all counters from target creature" and Vampire Hexmage's target permanent.
    RemoveAllCounters {
        #[serde(default)]
        counter: Option<CounterKind>,
        #[serde(default)]
        subject: EffectSubject,
    },
    /// CR 122.8: recreate a departed object's counter bag, never move live counters.
    PutCounterSnapshot {
        from: CounterSnapshotSource,
        subject: EffectSubject,
    },
    /// CR 122.5: move one counter onto the target permanent `to`. Removal and placement are atomic;
    /// `RemoveCounters` plus `PutCounters` would lose the counter when the destination cannot
    /// receive it. `counter: None` has the controller choose the kind as this resolves.
    ///
    /// Explorer's Cache moves a +1/+1 counter `from: Source`; Nesting Grounds moves one of any kind
    /// between two targets, which need two mandatory, mutually distinct target groups.
    MoveCounter {
        #[serde(default)]
        counter: Option<CounterKind>,
        from: CounterMoveSource,
        to: ObjectFilter,
    },
    /// CR 122: choose one existing counter kind on one target permanent and propose exactly one
    /// counter of that kind through ordinary effect-origin placement. Ichormoon Gauntlet's cast
    /// trigger and Clockspinning's permanent-addition clause share this fixed operation.
    AddOneCounterOfChosenKindToTarget,
    /// CR 119 + 119.4: drain `amount` life from a target player and give that much life to the
    /// controller ("target player loses N life and you gain N life"). Covered by Blood Artist,
    /// Falkenrath Noble, and drain-life spells like Vampire's Kiss. The target must be a player.
    DrainTarget {
        amount: u32,
        target: ObjectFilter,
    },
    /// CR 605 mana ability: add mana to the activating player's pool. Legal only as an
    /// activated ability's `effect` (never a spell `spell_effect`) — the engine classifies an
    /// ability with this effect as a mana ability (CR 605.1a), so it doesn't use the stack and
    /// resolves immediately. `options` lists the mutually exclusive bags of mana producible;
    /// one option = no choice (basic lands, Llanowar Elves, Sol Ring), several = the player
    /// picks at activation (dual/filter lands, any-color rocks). Untargeted.
    ProduceMana {
        options: Vec<ManaAmount>,
        /// Arcane Signet and Command Tower choose dynamically from the activating player's
        /// frozen Commander identity. Their printed ability has no intrinsic colored symbols,
        /// so this marker describes the output rule without injecting colors into identity.
        #[serde(default, skip_serializing_if = "is_false")]
        commander_color_identity: bool,
        /// CR 106.6: every pip produced by this ability carries the same spending restriction.
        /// Chandra's Embercat and Vodalian Arcanist are the first data consumers; the spell and
        /// ability branches also cover Castle Garenbrig without a card-specific primitive.
        #[serde(default)]
        restriction: Option<ManaSpendingRestriction>,
        /// A live replacement for `options` when its condition holds. Leafkin Druid is the first
        /// consumer. This is intentionally an "instead" branch rather than additive output.
        #[serde(default)]
        conditional: Option<ConditionalManaOutput>,
    },
    /// CR 106.7 mana ability: Exotic Orchard and Fellwar Stone can produce one mana of a
    /// color that an opponent-controlled land could produce. The engine derives the possible
    /// colors from the current battlefield; the empty `options` field is only a typed marker.
    ProduceManaFromOpponentLands {
        options: Vec<ManaAmount>,
    },
    /// CR 605 mana ability whose chosen mana option is produced once for each unit of `count`:
    /// Astral Cornucopia and Everflowing Chalice count charge counters on their source, and
    /// Howlsquad Heavy counts Goblins you control. "Add X mana of any one color" lists the five
    /// colors (The Core). The count is read as the ability is activated, relative to its source's
    /// controller, so its costs are only `{T}`, or mana and `{T}` (Evendo, Waking Haven). Each option must be exactly one mana unit so the
    /// count is the output amount.
    ProduceManaForEach {
        count: super::CountExpression,
        options: Vec<ManaAmount>,
    },
    /// CR 605 / 607.2d mana ability: `amount` mana of the color this permanent's linked
    /// `AsEntersChoose` ability recorded. Uncharted Haven makes one; Sunken Citadel makes two
    /// restricted mana. Choosing a color on activation would be a different ability, and with no
    /// recorded color it makes no mana, so there are no authored options.
    ProduceManaOfChosenColor {
        link_id: AbilityLinkId,
        #[serde(default = "default_one")]
        amount: u32,
        #[serde(default)]
        restriction: Option<ManaSpendingRestriction>,
    },
    /// CR 605 mana ability: "For each color among [permanents], add one mana of that color."
    /// Tarnation Vista reads monocolored permanents you control; Bloom Tender reads them all. The
    /// whole bag is produced, so there is no choice.
    ProduceManaForEachColorAmong {
        permanents: BattlefieldPermanentFilter,
    },
    /// CR 605 mana ability on the storage lands: its X counter cost has already been paid when
    /// this output is formed. The activating player announces X and one bounded integer split;
    /// the other color receives the remainder. This avoids expanding every per-pip ordering into
    /// an option list and permits X=0 as CR 107.1b requires.
    ProduceSplitManaFromRemovedStorageCounters {
        first_color: Color,
        second_color: Color,
    },
    /// Add a fixed bag of mana while this spell or non-mana ability resolves. Unlike
    /// [`ProduceMana`](Self::ProduceMana), this effect uses the stack normally. Firebending and
    /// Radha, Heir to Keld are the first two mechanics supported by the shared retention shape.
    AddMana {
        amount: ManaAmount,
        retention: ManaRetention,
    },
    /// CR 702.189a firebending N's output: add N {R}, kept until end of combat. It resolves
    /// exactly as `AddMana { amount: (r: N), retention: EndOfCombat }`, but its mana comes from a
    /// keyword whose only `{R}` is reminder text, so it contributes no color identity (CR
    /// 903.4c). Rough Rhino Cavalry and Tundra Tank share it; printed "add {R}... until end of
    /// combat" (Avatar Roku) stays `AddMana`.
    Firebending {
        amount: u32,
    },
    /// Add one of `options` while this spell or non-mana ability resolves, chosen by its
    /// controller at that time (CR 608.2). The stack counterpart of a multi-option
    /// [`ProduceMana`](Self::ProduceMana): Chromatic Sphere offers one mana of each color and
    /// Manamorphose offers every two-mana color combination. Each option is a complete bag.
    AddChosenMana {
        options: Vec<ManaAmount>,
        retention: ManaRetention,
    },
    /// CR 701.4: optionally behold one matching permanent you control or matching card from your
    /// hand while resolving. Elven Passage and Sarkhan, Dragon Ascendant share this shape.
    MayBehold {
        #[serde(default)]
        who: PlayerRecipient,
        choice_id: ChoiceId,
        criterion: BeholdCriterion,
        #[serde(default)]
        if_beheld: Vec<SpellEffectKind>,
    },
    /// CR 701.23: pause resolution, let the named player search their library for a card
    /// matching `filter` (None = any card; Some = only cards of that spell type), move it to
    /// `destination`, then shuffle if `shuffle` is true. Uses the tier-3 interrupt mechanism
    /// (`ResolutionChoiceRequired` / `SubmitResolutionChoice`) with `ChoiceKind::LibrarySearch`
    /// (private to the searching player). Named examples include Demonic Tutor (any → hand),
    /// Mystical Tutor (instant or sorcery → top of library), and Evolving Wilds (basic land →
    /// battlefield tapped).
    SearchLibrary {
        /// The player who searches and owns the searched zones. Demolition Field and Ghost
        /// Quarter name a targeted permanent's controller; existing tutors default to "you".
        #[serde(default)]
        who: PlayerRecipient,
        /// Whether that player may decline to search. Declining is distinct from choosing to
        /// search and failing to find a qualified card: only the latter shuffles and fires search
        /// triggers.
        #[serde(default)]
        optional: bool,
        /// Number of cards to choose, fixed as the instruction resolves. Defaults to one. Grow
        /// from the Ashes reads its kicker (`CastCost`); Point the Way counts its controller's
        /// speed. The typed Program searches support only a printed number.
        #[serde(default = "default_amount_one")]
        count: Amount,
        /// `None` = any card is valid; `Some(f)` = every authored predicate must match.
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
        /// "with mana value X or less" for the spell's announced X, in addition to `filter`
        /// (Nature's Rhythm, Chord of Calling). [`ZoneCardFilter::within_announced_x`] fixes the
        /// bound as the instruction resolves.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana_value_x: Option<XManaValueComparison>,
        /// Myriad Landscape's two found basic lands must share an actual land subtype.
        /// This relation is distinct from independently filtered selection slots.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selection_constraint: Option<SearchSelectionConstraint>,
        /// Independently filtered capacities. Empty selects homogeneous `count`/`filter` mode;
        /// nonempty selects heterogeneous slot mode and publishes only engine-authored edges.
        #[serde(default)]
        slots: Vec<SearchSelectionSlot>,
        /// Which of the named player's zones are searched. Existing tutors default to library;
        /// Say Its Name lets its controller choose any nonempty hand/graveyard/library subset.
        #[serde(default)]
        zones: SearchZoneSelection,
        /// Where the found card goes. Default: Hand.
        #[serde(default)]
        destination: SearchDestination,
        /// Live destination replacement evaluated only after the search choice is submitted.
        /// Embermouth Sentinel and Caravan Vigil share this conditional placement seam.
        #[serde(default)]
        conditional_destination: Option<ConditionalSearchDestination>,
        /// Shuffle the library after searching. Default: true (all canonical tutors shuffle).
        #[serde(default = "default_true")]
        shuffle: bool,
        /// Reveal the found card publicly (Mystical Tutor reveals to both players). Default: false.
        #[serde(default)]
        reveal: bool,
        /// Bounds for the typed, retained library-search form used by resolution programs.
        /// Direct SearchLibrary effects keep their existing count/optional contract.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selection_bounds: Option<SearchSelectionBounds>,
    },
    /// Publish a previously completed retained library search to all players.
    RevealCohort,
    /// Let the authored player target choose an exact capped subset of a revealed cohort.
    ChooseCohortPartition {
        chooser: PlayerRecipient,
        selection: CohortPartitionSelection,
    },
    /// Move the selected and remaining portions of a typed card partition as one transaction.
    MoveCohortPartition {
        selected_to: SearchDestination,
        remainder_to: SearchDestination,
    },
    /// CR 101.4, 701.24: each of `who` shuffles their hand and graveyard into their library as one
    /// simultaneous move. `optional` is "may": each player answers in APNAP order before any card
    /// moves, and a player with no cards there may still do it. The bound player outcomes name the
    /// players who did, for `Draw(who: ProgramInputPlayers(Did))`. Step Between Worlds is optional;
    /// Timetwister and Midnight Clock (`Controller`) are not.
    /// "Shuffle your graveyard into your library" (Spirit Water Revival).
    ShuffleGraveyardIntoLibrary,
    /// "You have no maximum hand size for the rest of the game" (Spirit Water Revival).
    NoMaximumHandSizeForRestOfGame,
    /// CR 104.3e: "you lose the game" (Demonic Pact, Pact of Negation). The ability's controller loses
    /// as this instruction is followed, so it is the last one of its list.
    LoseGame,
    ShuffleHandAndGraveyardIntoLibrary {
        who: PlayerRecipient,
        #[serde(default, skip_serializing_if = "is_false")]
        optional: bool,
    },
    /// Shuffle one player's library at this instruction in the typed program.
    ShuffleLibrary {
        #[serde(default)]
        who: PlayerRecipient,
        /// "If you search your library this way, shuffle" after optional searches authored with
        /// `shuffle: false`: do nothing unless this Program searched that library and has not
        /// shuffled it since (Claim Jumper). "Search your library and/or graveyard" cards print
        /// the same clause.
        #[serde(default, skip_serializing_if = "is_false")]
        if_searched: bool,
    },
    /// CR 301.5 / 702.6: the equip activated ability — attach this equipment to `target` creature
    /// you control. At resolution the engine moves `attached_to` on the equipment's `GameObject`
    /// to the new target (detaching from any previous creature automatically). The P/T bonus
    /// (if any) is a separate [`StaticAbilityDef::AttachedModifier`] that reads `attached_to`
    /// dynamically, so no continuous effect is updated on re-equip. Legal only as an activated
    /// ability's `effect`, never a spell effect; equip only as a sorcery (CR 702.6a).
    /// Covers Bonesplitter (equip {1}) and Vulshok Morningstar (equip {2}).
    Equip {
        #[serde(default = "ObjectFilter::default_equip")]
        target: ObjectFilter,
    },
    /// Luxior's specialized Equipment activation: attach this source to exactly one planeswalker
    /// controlled by the activating player. It is a direct battlefield activated effect, never a
    /// spell, trigger, nested wrapper, modal mode, or Program operation, and is sorcery-speed.
    EquipPlaneswalker {
        target: ObjectFilter,
    },
    /// CR 701.17: force the targeted player to sacrifice a permanent matching `filter` (default:
    /// any creature). The target is specified by `target` (kind must be AnyPlayer or
    /// OpponentPlayer — validated at registry load). The targeted player chooses which qualifying
    /// permanent to sacrifice; if they have none the effect fizzles. Covers Diabolic Edict
    /// (opponent sacrifices a creature) and Plaguecrafter (target player sacrifices a creature).
    TargetPlayerSacrifices {
        /// Who must sacrifice — kind must be AnyPlayer or OpponentPlayer.
        target: ObjectFilter,
        /// What kind of permanent may be sacrificed (default: Creature).
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
        /// "with the greatest power among creatures they control" (Consumed by Greed).
        #[serde(default, skip_serializing_if = "SacrificeRestriction::is_none")]
        restriction: SacrificeRestriction,
    },
    /// CR 101.4/101.4b and 701.21a: each recipient, in APNAP order, chooses `count` matching
    /// permanents they control (all of them when they control fewer), then all chosen
    /// permanents are sacrificed simultaneously. Portal to Phyrexia uses EachOpponent/3/Creature;
    /// Fleshbag Marauder uses EachPlayer/1/Creature.
    ///
    /// `optional` is "may sacrifice": each recipient chooses anywhere from none up to `count`,
    /// and every later recipient still gets the choice after an earlier one sacrifices. Shivan
    /// Wumpus and Argothian Wurm use EachPlayer/1/Land and gate the rest of their trigger on the
    /// typed sacrifice receipt being nonempty ("if a player does").
    ///
    /// Omit `count` for "any number of", which is always `optional`: Pitiless Carnage, God-Eternal
    /// Bontu. A `TargetedPlayer` recipient is a player target of this instruction, and `count` may
    /// read that player's permanents: Rush of Dread and Lord Xander, the Collector
    /// sacrifice half of them.
    ///
    /// `or_discard` adds "or discard a card" to an optional sacrifice of one permanent: each
    /// recipient in turn sacrifices, discards or does neither, and all the chosen actions then
    /// happen at once. A later player knows which action an earlier one chose, but not which
    /// card. Osseous Sticktwister; Torment of Hailfire and Tergrid's Lantern print the same choice.
    ///
    /// `rounds` repeats that choice "for each" of something: one player makes every choice, never
    /// naming the same permanent or card twice, before the next player chooses, and everything
    /// still happens at once. The player outcomes then have one entry per player and round.
    /// Rottenmouth Viper.
    ChooseAndSacrifice {
        players: PlayerRecipient,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<Amount>,
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "SacrificeRestriction::is_none")]
        restriction: SacrificeRestriction,
        #[serde(default, skip_serializing_if = "is_false")]
        optional: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        or_discard: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rounds: Option<Amount>,
    },
    /// Each affected player chooses one permanent for each listed type, then the unchosen
    /// in-scope permanents are sacrificed simultaneously. Liliana, Dreadhorde General uses
    /// EachOpponent/all six types/all permanents; Cataclysmic Gearhulk uses EachPlayer/four
    /// types/nonland permanents. This stays separate from ChooseAndSacrifice because it keeps
    /// choices and sacrifices the complement rather than the selected cohort.
    ChoosePermanentsByTypeAndSacrificeRest {
        players: PlayerRecipient,
        types: Vec<PermanentTypeFilter>,
        scope: PermanentSacrificeScope,
    },
    /// CR 614.1a: place a prevention shield on the subject (creature or player) that will absorb
    /// the next `amount` damage dealt to it this turn. Healing Salve mode 2 (`amount: 3,
    /// subject: Chosen((kind: AnyTarget))`); Balduvian Hydra's shield is on its own `Source`.
    /// When damage would be dealt to a shielded object, subtract up to `amount` from the shield
    /// before recording the damage; the shield expires when fully consumed or at cleanup.
    PreventNextDamage {
        amount: u32,
        subject: EffectSubject,
    },
    /// CR 615: prevent all combat damage that would be dealt to the targeted creature this turn.
    /// Unlike [`Self::PreventAllCombatDamageTurn`], this effect is the conjunction of one exact
    /// creature recipient and combat damage. Covers Fleeting Flight and the incoming-damage
    /// instruction of Azorius Ploy.
    PreventAllCombatDamageToTargetTurn {
        target: ObjectFilter,
    },
    /// CR 615: prevent combat damage dealt by one chosen creature's captured incarnation.
    /// Complements incoming prevention for Maze of Ith; outgoing-only use: Kor Haven.
    PreventAllCombatDamageByTargetTurn {
        target: ObjectFilter,
    },
    /// CR 614.1a: prevent all combat damage that would be dealt this turn (Fog, Holy Day,
    /// Safe Passage partial). Untargeted — sets a global flag checked when combat damage resolves.
    /// Cleared at the cleanup step alongside marked damage.
    PreventAllCombatDamageTurn,
    /// CR 615.12: damage cannot be prevented for the rest of the turn. Prevention effects still
    /// apply, including any additional effects, but prevent zero damage and do not consume finite
    /// shields. Cards: Stomp and Skullcrack (whose life-gain prohibition is a separate effect).
    DamageCantBePreventedThisTurn,
    /// CR 701.27 / 710: change the face/status of the permanent that sourced this ability.
    /// Ineligible objects produce the rules-defined no-op during resolution.
    ChangeSourceFace {
        action: FaceChangeAction,
    },
    /// Intrinsic CR 310.11b Siege defeat trigger. Engine-synthesized only; it moves the exact
    /// defeated Battle to exile and offers its controller the transformed free cast.
    SiegeDefeat,
    /// Engine-synthesized madness trigger resolution; the cost was captured at discard.
    CastMadness {
        cost: crate::ManaCost,
    },
    None,
}

/// The bounded source shapes currently supported by `ChooseCard`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChooseCardSource {
    WholeCurrentGraveyard,
    /// "a card from a graveyard" (Kaya, Spirits' Justice): any player's, without targeting.
    EveryGraveyard,
    /// "a card from an opponent's graveyard" (Deadly Cover-Up), without targeting.
    OpponentGraveyards,
    CardResultCohort {
        players: RelativePlayerSet,
    },
}

fn default_true() -> bool {
    true
}

fn default_destroy_subject() -> EffectSubject {
    EffectSubject::Chosen(Box::new(ObjectFilter::default_creature()))
}

/// Printed characteristics required of a card in a nonbattlefield zone. Leaf predicates compose
/// with AND semantics; `any_of` recursively joins two or more filters with OR. Tempest Hawk and
/// Living Phone use exact-name and printed-power leaves, while Say Its Name uses creature-or-land.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ZoneCardFilter {
    #[serde(default)]
    pub any_of: Option<Vec<Self>>,
    #[serde(default)]
    pub exact_name: Option<String>,
    #[serde(default)]
    pub card_type: Option<CardTypeFilter>,
    #[serde(default)]
    pub excluded_card_types: Vec<CardTypeFilter>,
    /// Match the chosen face's colors. Mystic Forge's top-library rule includes colorless
    /// spells in addition to artifacts, so this keeps the shared source filter reusable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_colorless: Option<bool>,
    /// CR 105.2: the card's colors include this color. Revive returns a green card; Force of
    /// Will exiles a blue card from hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_color: Option<Color>,
    /// CR 105.2b: the card is two or more colors. Reborn Hope and Jared Carthalion return a
    /// multicolored card from a graveyard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_multicolored: Option<bool>,
    /// No One Left Behind and Recommission use inclusive mana-value bounds.
    #[serde(default)]
    pub min_mana_value: Option<u32>,
    #[serde(default)]
    pub max_mana_value: Option<u32>,
    /// All required subtypes must match; no excluded subtype may match.
    #[serde(default)]
    pub required_subtypes: Vec<String>,
    #[serde(default)]
    pub excluded_subtypes: Vec<String>,
    /// All required supertypes must match (for example, Legendary creature searches).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_supertypes: Vec<String>,
    /// Edgewall Inn and Seek Thrills inspect the presence of Adventure characteristics.
    #[serde(default)]
    pub has_adventure: Option<bool>,
    /// The card has the warp ability (CR 702.185a), however it reached its zone: Blade of the
    /// Swarm's "exiled card with warp". A "warped" card in exile (CR 702.185b) is a narrower set.
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_warp: bool,
    #[serde(default)]
    pub printed_power: Option<PowerComparison>,
}

/// One subtype shared by Behold's hand-card and controlled-permanent choices. Caustic Exhale and
/// Elven Passage use the same criterion while keeping their cast-cost and resolution-time choices
/// distinct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeholdCriterion {
    pub required_subtype: String,
}

impl BeholdCriterion {
    /// Existing hand-card predicate used by Behold's reveal-or-select rules.
    pub fn hand_filter(&self) -> ZoneCardFilter {
        ZoneCardFilter {
            required_subtypes: vec![self.required_subtype.clone()],
            ..ZoneCardFilter::default()
        }
    }

    /// Existing permanent-selection predicate used by Behold's battlefield choice.
    pub fn permanent_filter(&self) -> ObjectFilter {
        ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            required_subtypes: vec![self.required_subtype.clone()],
            ..ObjectFilter::default()
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        self.hand_filter().validate()?;
        self.permanent_filter().validate_target_constraints()
    }
}

/// The characteristics a [`ZoneCardFilter`] reads from one card in a zone other than the
/// battlefield or stack. Split cards and Rooms answer for both halves there (CR 709.4); other
/// multiface cards answer for their front or normal face (CR 710.2, 712.8a, 715.4).
pub trait ZoneCardCharacteristics {
    fn has_name(&self, name: &str) -> bool;
    fn matches_card_type(&self, filter: CardTypeFilter) -> bool;
    fn colors(&self) -> Vec<Color>;
    fn mana_value(&self) -> u32;
    /// Includes Changeling's every-creature-type CDA (CR 702.73).
    fn has_subtype(&self, subtype: &str) -> bool;
    fn has_supertype(&self, supertype: &str) -> bool;
    /// The printed power a filter's printed-only leaf reads: the card's primary face unless the
    /// reader has chosen another one.
    fn printed_power(&self, definition: &crate::CardDefinition) -> Option<i32> {
        definition.primary_face().power
    }
}

impl ZoneCardFilter {
    fn limits_mana_value(&self) -> bool {
        self.min_mana_value.is_some()
            || self.max_mana_value.is_some()
            || self
                .any_of
                .iter()
                .flatten()
                .any(ZoneCardFilter::limits_mana_value)
    }

    pub fn validate(&self) -> Result<(), String> {
        self.validate_tree()?;
        let mut leaves = Vec::new();
        self.collect_terminal_filters(&mut leaves);
        if super::targeting::terminal_filters_have_duplicates(&leaves) {
            return Err("zone card filter cannot contain duplicate terminal predicates".into());
        }
        Ok(())
    }

    /// Whether every card this filter matches, in any zone, is a permanent card (CR 110.4).
    pub(crate) fn proves_permanent_cards(&self) -> bool {
        self.validate().is_ok() && self.proves_permanent_cards_tree()
    }

    fn proves_permanent_cards_tree(&self) -> bool {
        match &self.any_of {
            Some(branches) => branches.iter().all(Self::proves_permanent_cards_tree),
            None => self
                .card_type
                .is_some_and(CardTypeFilter::proves_permanent_card),
        }
    }

    fn validate_tree(&self) -> Result<(), String> {
        if let Some(branches) = &self.any_of {
            if branches.len() < 2 {
                return Err("zone card filter any_of requires at least two branches".into());
            }
            let mut leaf_fields = self.clone();
            leaf_fields.any_of = None;
            if leaf_fields != Self::default() {
                return Err("zone card filter any_of must be a pure OR node".into());
            }
            for branch in branches {
                branch.validate_tree()?;
            }
            return Ok(());
        }
        if self == &Self::default() {
            return Err("zone card filter requires at least one predicate".into());
        }
        if self
            .exact_name
            .as_ref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err("zone card filter exact name cannot be empty".into());
        }
        super::targeting::validate_mana_value_bounds(self.min_mana_value, self.max_mana_value)?;
        super::targeting::validate_subtype_predicates(
            &self.required_subtypes,
            &self.excluded_subtypes,
        )?;
        if self
            .required_supertypes
            .iter()
            .any(|supertype| supertype.trim().is_empty())
        {
            return Err("zone card filter supertype names must not be empty".into());
        }
        if super::targeting::has_duplicates(&self.required_supertypes) {
            return Err("zone card filter cannot repeat a supertype predicate".into());
        }
        if super::targeting::has_duplicates(&self.excluded_card_types) {
            return Err("zone card filter has a duplicate excluded card type".into());
        }
        if self
            .card_type
            .is_some_and(|required| self.excluded_card_types.contains(&required))
        {
            return Err("zone card filter cannot both require and exclude a card type".into());
        }
        if self.is_colorless == Some(true)
            && (self.is_color.is_some() || self.is_multicolored == Some(true))
        {
            return Err("zone card filter cannot require a color and colorless together".into());
        }
        Ok(())
    }

    /// This filter for cards whose mana value also compares with an announced X. An authored bound
    /// still applies, so the result may match no card.
    pub fn within_announced_x(mut self, comparison: XManaValueComparison, x: u32) -> Self {
        if let Some(branches) = self.any_of.take() {
            let branches = branches.into_iter();
            self.any_of = Some(
                branches
                    .map(|branch| branch.within_announced_x(comparison, x))
                    .collect(),
            );
            return self;
        }
        self.max_mana_value = Some(self.max_mana_value.map_or(x, |max| max.min(x)));
        if comparison == XManaValueComparison::Exactly {
            self.min_mana_value = Some(self.min_mana_value.map_or(x, |min| min.max(x)));
        }
        self
    }

    /// Whether this terminal filter reads color, which callers resolve from current values.
    pub fn has_color_leaf(&self) -> bool {
        self.is_colorless.is_some() || self.is_color.is_some() || self.is_multicolored.is_some()
    }

    /// Evaluate this terminal filter's color leaves against one color set. `any_of` branches
    /// are not inspected; callers evaluate each branch on its own.
    pub fn color_leaves_match(&self, colors: &[Color]) -> bool {
        self.is_colorless
            .is_none_or(|required| colors.is_empty() == required)
            && self.is_color.is_none_or(|color| colors.contains(&color))
            && self
                .is_multicolored
                .is_none_or(|required| (colors.len() >= 2) == required)
    }

    /// Whether one physical card outside the battlefield and stack matches this filter. `card`
    /// supplies its characteristics in that zone: the printed reading
    /// ([`crate::PrintedOutsideStack`]) or the engine's derived characteristics, which include
    /// characteristic-defining abilities (CR 604.3). The Adventure, warp and printed-power leaves read
    /// the physical card's printed data by definition.
    pub fn matches_card(
        &self,
        card: &impl ZoneCardCharacteristics,
        definition: &crate::CardDefinition,
    ) -> bool {
        if let Some(branches) = &self.any_of {
            return branches
                .iter()
                .any(|branch| branch.matches_card(card, definition));
        }
        self.exact_name
            .as_deref()
            .is_none_or(|name| card.has_name(name))
            && self
                .card_type
                .is_none_or(|kind| card.matches_card_type(kind))
            && !self
                .excluded_card_types
                .iter()
                .any(|kind| card.matches_card_type(*kind))
            && (!self.has_color_leaf() || self.color_leaves_match(&card.colors()))
            && self
                .min_mana_value
                .is_none_or(|min| card.mana_value() >= min)
            && self
                .max_mana_value
                .is_none_or(|max| card.mana_value() <= max)
            && self
                .required_subtypes
                .iter()
                .all(|subtype| card.has_subtype(subtype))
            && !self
                .excluded_subtypes
                .iter()
                .any(|subtype| card.has_subtype(subtype))
            && self
                .required_supertypes
                .iter()
                .all(|supertype| card.has_supertype(supertype))
            && self
                .has_adventure
                .is_none_or(|required| (definition.layout == crate::Layout::Adventure) == required)
            && (!self.has_warp || definition.has_warp_outside_stack())
            && self.printed_power.is_none_or(|comparison| {
                card.printed_power(definition)
                    .is_some_and(|power| comparison.matches_signed(i64::from(power)))
            })
    }

    /// This terminal filter with its color leaves cleared, for printed non-color matching.
    pub fn without_color_leaves(&self) -> Self {
        Self {
            is_colorless: None,
            is_color: None,
            is_multicolored: None,
            ..self.clone()
        }
    }

    fn collect_terminal_filters<'a>(&'a self, out: &mut Vec<&'a Self>) {
        if let Some(branches) = &self.any_of {
            for branch in branches {
                branch.collect_terminal_filters(out);
            }
        } else {
            out.push(self);
        }
    }
}

/// Where a searched-out card goes (for [`SpellEffectKind::SearchLibrary`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SearchDestination {
    /// The card goes to the searching player's hand (Demonic Tutor).
    #[default]
    Hand,
    /// The card goes to its owner's graveyard (Goblin Engineer, Entomb).
    Graveyard,
    /// The card is placed on top of the searching player's library (Mystical Tutor).
    TopOfLibrary,
    /// The card enters the battlefield under the searching player's control. Entry replacement
    /// effects are applied before the search resumes and shuffles (Evolving Wilds, Rampant Growth).
    Battlefield {
        /// Whether the search effect instructs the card to enter tapped.
        #[serde(default)]
        tapped: bool,
    },
    /// The first selected card enters the battlefield tapped and any remaining selected cards
    /// go to the searching player's hand (Cultivate, Kodama's Reach).
    BattlefieldTappedThenHand,
    /// Retain the exact selected objects in the searched library for a later typed instruction.
    KeepInLibrary,
    /// The card is exiled face down, visible only to the searching player, for the
    /// [`SpellEffectKind::CastExiledSearchCardOrPutInHand`] that must follow (Beseech the Mirror).
    ExileFaceDown,
}

/// Fixed bounds for a typed retained library search. The maximum must equal its search count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchSelectionBounds {
    pub min: u32,
    pub max: u32,
}

/// Cardinality contract for choosing from a previously revealed cohort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CohortPartitionSelection {
    /// Choose exactly min(limit, current cohort size) cards.
    ExactlyUpTo(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardSearchZone {
    Hand,
    Graveyard,
    Library,
}

/// A relation between cards selected in one library search. Myriad Landscape is the necessary
/// specialized consumer; unsupported search shapes are rejected rather than generalized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchSelectionConstraint {
    SharedLandType,
    /// Every selected card must have a name set disjoint from the other selected cards.
    DifferentNames,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchZoneSelection {
    Fixed(Vec<CardSearchZone>),
    PlayerChoice(Vec<CardSearchZone>),
}

impl Default for SearchZoneSelection {
    fn default() -> Self {
        Self::Fixed(vec![CardSearchZone::Library])
    }
}

impl SearchZoneSelection {
    fn validate(&self) -> Result<(), String> {
        let zones = match self {
            Self::Fixed(zones) | Self::PlayerChoice(zones) => zones,
        };
        if zones.is_empty() {
            return Err("zone search requires at least one available zone".into());
        }
        let mut unique = zones.clone();
        unique.sort_by_key(|zone| *zone as u8);
        unique.dedup();
        if unique.len() != zones.len() {
            return Err("zone search zones must be distinct".into());
        }
        if matches!(self, Self::PlayerChoice(_)) && zones.len() < 2 {
            return Err("player-selected zone search requires at least two zones".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConditionalSearchDestination {
    pub condition: GameCondition,
    pub destination: SearchDestination,
}

/// One bag of mana a mana ability can produce (CR 106): a count per mana type. A mana ability's
/// [`SpellEffectKind::ProduceMana`] carries a `Vec<ManaAmount>` of *options*; with one option the
/// ability produces it unconditionally (basic Forest `(g: 1)`, Sol Ring `(c: 2)`, Llanowar Elves
/// `(g: 1)`), with several the activating player picks one (a dual land's two colors; "any color"
/// enumerated as five single-color options). [`super::ManaChoice`] reads such an enumeration back
/// as its printed phrase. Serde defaults every field to 0 so RON lists only the nonzero types
/// (`(g: 1)`, `(w: 1, u: 1)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ManaAmount {
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub w: u32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub u: u32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub b: u32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub r: u32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub g: u32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub c: u32,
}

impl ManaAmount {
    /// Brace symbols in WUBRGC order, such as `{U}{B}`. Display only.
    pub fn symbol_text(&self) -> String {
        [
            (self.w, "W"),
            (self.u, "U"),
            (self.b, "B"),
            (self.r, "R"),
            (self.g, "G"),
            (self.c, "C"),
        ]
        .into_iter()
        .filter(|(count, _)| *count != 0)
        .map(|(count, symbol)| {
            // Keep descriptions bounded even for a synthetic ability with a large mana amount.
            if count <= 5 {
                format!("{{{symbol}}}").repeat(count as usize)
            } else {
                format!("{count} {{{symbol}}}")
            }
        })
        .collect()
    }
}

fn is_zero_u32(value: &u32) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// The boundary at which resolving mana stops being retained. `EndOfStep` follows the ordinary
/// CR 106.4 rule; `EndOfCombat` supports firebending's explicit exception; `EndOfTurn` is "until end
/// of turn, you don't lose this mana as steps and phases end" (Branch of Vitu-Ghazi, Grand Warlord
/// Radha). Later boundaries compare greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ManaRetention {
    EndOfStep,
    EndOfCombat,
    EndOfTurn,
}

/// One OR-branch in a spending restriction. A branch may constrain card type, subtype, or both;
/// every specified predicate must match. Chandra's Embercat uses two branches (Elemental OR
/// Chandra planeswalker), while Vodalian Arcanist uses one InstantOrSorcery branch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManaSpendFilter {
    #[serde(default)]
    pub card_type: Option<CardTypeFilter>,
    #[serde(default)]
    pub subtype: Option<String>,
    /// Spells only: the zones the spell may be cast from; empty is any zone. Mm'menon, the Right
    /// Hand lists every zone but the hand, Hargilde, Kindly Runechanter's mana only exile.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cast_from: Vec<super::SpellCastOrigin>,
}

impl ManaSpendFilter {
    pub fn validate(&self) -> Result<(), String> {
        if self.card_type.is_none()
            && self.subtype.as_deref().is_none_or(str::is_empty)
            && self.cast_from.is_empty()
        {
            return Err("mana spending filter requires a card type, subtype or cast zone".into());
        }
        if (1..self.cast_from.len()).any(|i| self.cast_from[..i].contains(&self.cast_from[i])) {
            return Err("mana spending filter repeats a cast_from zone".into());
        }
        if self.subtype.as_deref().is_some_and(str::is_empty) {
            return Err("mana spending filter subtype cannot be empty".into());
        }
        Ok(())
    }

    fn fallback_card_description(&self) -> String {
        let type_name = self.card_type.map(super::presentation::card_type_label);
        let description = match (self.subtype.as_deref(), type_name) {
            (Some(subtype), Some(card_type)) => format!("{subtype} {card_type}"),
            (Some(subtype), None) => subtype.to_owned(),
            (None, Some(card_type)) => card_type.to_owned(),
            (None, None) => "matching".into(),
        };
        let article =
            if description.chars().next().is_some_and(|first| {
                matches!(first.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
            }) {
                "an"
            } else {
                "a"
            };
        format!("{article} {description}")
    }

    fn fallback_spell_description(&self) -> String {
        use super::SpellCastOrigin::{Command, Exile, Graveyard, Hand, Library};
        let spell = if self.card_type.is_none() && self.subtype.is_none() {
            "a spell".to_owned()
        } else {
            format!("{} spell", self.fallback_card_description())
        };
        if self.cast_from.is_empty() {
            return spell;
        }
        let every_zone_but_hand = [Graveyard, Exile, Library, Command]
            .iter()
            .all(|zone| self.cast_from.contains(zone))
            && !self.cast_from.contains(&Hand);
        if every_zone_but_hand {
            return format!("{spell} from anywhere other than your hand");
        }
        let zones = self
            .cast_from
            .iter()
            .map(|zone| match zone {
                Hand => "your hand",
                Graveyard => "your graveyard",
                Exile => "exile",
                Library => "the top of your library",
                Command => "the command zone",
            })
            .collect::<Vec<_>>()
            .join(" or ");
        format!("{spell} from {zones}")
    }
}

/// Payment purposes for the mana-paid special actions (CR 116.2): Room unlocking, turning a
/// permanent face up and plotting a card. Kept separate from special-action prohibitions: these
/// permissions constrain mana, not actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecialActionManaPurpose {
    UnlockRoomDoor,
    TurnFaceUp,
    /// CR 116.2k / 702.170a: the cost of exiling a card from hand with its plot ability.
    Plot,
}

/// CR 106.6 additional effect carried by an individual mana contribution. Generator Servant and
/// Hall of the Bandit Lord both grant haste to a matching creature spell paid with their mana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManaSpendingEffect {
    GrantKeywordsToSpellUntilEndOfTurn {
        filter: ManaSpendFilter,
        keywords: Vec<Keyword>,
    },
    /// Path of Ancestry's per-mana delayed trigger. It checks the creature spell and the
    /// caster's declared commanders when that spell is cast, then creates one Scry 1 trigger.
    Scry1IfSpellSharesCreatureTypeWithCommander,
}

impl ManaSpendingEffect {
    fn validate(&self) -> Result<(), String> {
        match self {
            Self::GrantKeywordsToSpellUntilEndOfTurn { filter, keywords } => {
                filter.validate()?;
                if keywords.is_empty() {
                    return Err("mana spending keyword effect requires a keyword".into());
                }
                if keywords
                    .iter()
                    .enumerate()
                    .any(|(index, keyword)| keywords[..index].contains(keyword))
                {
                    return Err("mana spending keyword effect cannot repeat a keyword".into());
                }
                Ok(())
            }
            Self::Scry1IfSpellSharesCreatureTypeWithCommander => Ok(()),
        }
    }

    fn fallback_description(&self) -> String {
        match self {
            Self::GrantKeywordsToSpellUntilEndOfTurn { filter, keywords } => format!(
                "{} paid with it gains {} until end of turn",
                filter.fallback_spell_description(),
                keywords
                    .iter()
                    .map(|keyword| keyword.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Scry1IfSpellSharesCreatureTypeWithCommander => {
                "if you spend this mana to cast a creature spell that shares a creature type with your commander, scry 1".into()
            }
        }
    }
}

/// CR 106.6 spending rule carried by an individual mana contribution. A purpose is disallowed
/// unless `unrestricted` or its filter list/broader purpose flag permits it. Filters within one
/// list are ORed so one contribution can cover wording such as "an Elemental spell or a Chandra
/// planeswalker spell." `spending_effects` are independent of permission: Generator Servant's
/// mana may pay any cost but affects only creature spells paid with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManaSpendingRestriction {
    pub restriction_id: ChoiceId,
    #[serde(default)]
    pub presentation: ChoicePresentation,
    #[serde(default)]
    pub unrestricted: bool,
    #[serde(default)]
    pub cast_spell: Vec<ManaSpendFilter>,
    #[serde(default)]
    pub activate_ability: Vec<ManaSpendFilter>,
    /// This mana may pay for any activated ability, regardless of the source's characteristics.
    /// Purple Dragon Punks is the first consumer. Keep this separate from `activate_ability` so
    /// an empty characteristic filter never ambiguously means either "any" or "invalid".
    #[serde(default)]
    pub activate_any_ability: bool,
    /// This mana may pay any cost whose purpose is not casting a spell. Hydraulic Helper is the
    /// first consumer; this includes activated abilities, special actions, Ward, and authored
    /// resolution payments while leaving spell additional costs classified with their cast.
    #[serde(default)]
    pub all_nonspell_costs: bool,
    #[serde(default)]
    pub special_actions: Vec<SpecialActionManaPurpose>,
    #[serde(default)]
    pub spending_effects: Vec<ManaSpendingEffect>,
}

impl ManaSpendingRestriction {
    pub(crate) fn supports_commander_color_identity_mana(&self) -> bool {
        self.unrestricted
            && self.cast_spell.is_empty()
            && self.activate_ability.is_empty()
            && !self.activate_any_ability
            && !self.all_nonspell_costs
            && self.special_actions.is_empty()
            && self.spending_effects.as_slice()
                == [ManaSpendingEffect::Scry1IfSpellSharesCreatureTypeWithCommander]
    }

    pub fn validate(&self) -> Result<(), String> {
        self.restriction_id.validate()?;
        self.presentation.validate()?;
        if !self.unrestricted
            && self.cast_spell.is_empty()
            && self.activate_ability.is_empty()
            && !self.activate_any_ability
            && !self.all_nonspell_costs
            && self.special_actions.is_empty()
        {
            return Err("mana spending restriction must allow a spending purpose".into());
        }
        if self.unrestricted
            && (!self.cast_spell.is_empty()
                || !self.activate_ability.is_empty()
                || self.activate_any_ability
                || self.all_nonspell_costs
                || !self.special_actions.is_empty())
        {
            return Err(
                "unrestricted mana cannot also declare spending-purpose permissions".into(),
            );
        }
        if self.activate_any_ability && !self.activate_ability.is_empty() {
            return Err(
                "activate_any_ability cannot be combined with filtered ability permissions".into(),
            );
        }
        if self.all_nonspell_costs
            && (self.activate_any_ability
                || !self.activate_ability.is_empty()
                || !self.special_actions.is_empty())
        {
            return Err(
                "all_nonspell_costs cannot be combined with narrower nonspell permissions".into(),
            );
        }
        self.cast_spell
            .iter()
            .chain(&self.activate_ability)
            .try_for_each(ManaSpendFilter::validate)?;
        if self
            .activate_ability
            .iter()
            .any(|filter| !filter.cast_from.is_empty())
        {
            return Err("only a cast_spell mana filter may name cast_from zones".into());
        }
        self.spending_effects
            .iter()
            .try_for_each(ManaSpendingEffect::validate)
    }

    pub fn fallback_label(&self) -> String {
        let mut purposes = self
            .cast_spell
            .iter()
            .map(|filter| format!("cast {}", filter.fallback_spell_description()))
            .chain(
                self.activate_any_ability
                    .then_some("activate an ability".into()),
            )
            .chain(self.activate_ability.iter().map(|filter| {
                format!(
                    "activate an ability of {}",
                    filter.fallback_card_description()
                )
            }))
            .collect::<Vec<_>>();
        purposes.extend(self.special_actions.iter().map(|purpose| match purpose {
            SpecialActionManaPurpose::UnlockRoomDoor => "unlock a door".into(),
            SpecialActionManaPurpose::TurnFaceUp => "turn a permanent face up".into(),
            SpecialActionManaPurpose::Plot => "plot a card".into(),
        }));
        if self.all_nonspell_costs {
            purposes.push("pay a nonspell cost".into());
        }
        let joined = match purposes.as_slice() {
            [] if self.unrestricted => "Spend this mana on any cost".into(),
            [] => choice_fallback("Restricted mana", &self.restriction_id),
            [only] => only.clone(),
            [first, second] => format!("{first} or {second}"),
            _ => {
                let (last, rest) = purposes.split_last().expect("nonempty purpose list");
                format!("{}, or {last}", rest.join(", "))
            }
        };
        let permission = if self.unrestricted {
            joined
        } else {
            format!("Spend only to {joined}")
        };
        if self.spending_effects.is_empty() {
            permission
        } else {
            format!(
                "{permission}; {}",
                self.spending_effects
                    .iter()
                    .map(ManaSpendingEffect::fallback_description)
                    .collect::<Vec<_>>()
                    .join("; ")
            )
        }
    }
}

/// Live conditional replacement for a mana ability's ordinary options.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConditionalManaOutput {
    pub condition: GameCondition,
    pub options: Vec<ManaAmount>,
}

/// Relative set of players used by conditions, history, and other instructions that do not have
/// a trigger event's affected-player context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RelativePlayerSet {
    Controller,
    Opponents,
    /// One legal player target from the authored group, resolved when the instruction runs.
    TargetedPlayer {
        group_index: u32,
        kind: TargetKind,
    },
    #[default]
    All,
}

/// The targeted part of one [`SpellEffectKind::DamageAll`] event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetedSweepDamage {
    pub amount: u32,
    pub target: ObjectFilter,
}

/// Which players' permanents a mass one-shot effect affects. `AffectedPlayer` reads the current
/// effect context; a trigger that records an event player (Nature's Will) uses that player, while
/// other effects retain the engine's controller fallback. It cannot leak into conditions, history,
/// or other instruction vocabularies. Kept separate from target selection because these effects
/// do not target. Cryptic Command uses `Opponents`, Vitalize `Controller`, and Blinding Light `All`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MassPlayerSet {
    Controller,
    Opponents,
    /// The current effect's event-time affected player, when its context supplies one.
    AffectedPlayer,
    /// One legal player target from the authored group, resolved when the instruction runs.
    TargetedPlayer {
        group_index: u32,
        kind: TargetKind,
    },
    #[default]
    All,
}

fn mass_player_set_is_all(players: &MassPlayerSet) -> bool {
    *players == MassPlayerSet::All
}

impl From<RelativePlayerSet> for MassPlayerSet {
    fn from(players: RelativePlayerSet) -> Self {
        match players {
            RelativePlayerSet::Controller => Self::Controller,
            RelativePlayerSet::Opponents => Self::Opponents,
            RelativePlayerSet::TargetedPlayer { group_index, kind } => {
                Self::TargetedPlayer { group_index, kind }
            }
            RelativePlayerSet::All => Self::All,
        }
    }
}

/// Who [`SpellEffectKind::SubjectDealsDamageEqualToPower`] damages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubjectDamageRecipient {
    /// Champion of the Path, Pyrotechnic Performer.
    EachOpponent,
    /// "to its controller": the damaging creature's current or last-known controller, who may not
    /// be the resolving ability's (Consuming Ferocity).
    SubjectController,
}

/// Which player an **untargeted** effect affects.
///
/// Sibling of [`RelativePlayerSet`], and kept out of `ObjectFilter` for the same reason: naming a
/// player is not targeting it (CR 115.1), and borrowing
/// targeting vocabulary for effects that do not target is what forced source-bound effects to
/// masquerade as targets before [`EffectSubject`] separated the concepts. Sulfuric Vortex never
/// says "target".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PlayerRecipient {
    /// "you" — the spell or ability's controller. Serendib Efreet, Juzám Djinn.
    #[default]
    Controller,
    /// "that player" — the player the resolving item is *about*: a trigger's
    /// `StackItem::trigger_context.affected_player` (whose upkeep/draw step it is), falling back
    /// to the controller when the item names nobody. Sulfuric Vortex, Underworld Dreams, Ebony
    /// Owl Netsuke.
    AffectedPlayer,
    /// All current nonlost players except the captured spell caster. Initially admitted only
    /// for Draw in a spell-cast trigger. Zenith Chronicler uses this group; Heartwood
    /// Storyteller demonstrates the same caster anchor with additional optionality.
    EachOtherPlayerThanAffectedPlayer,
    /// The current controller of the permanent named by the trigger event, using its controller
    /// at the event as last known information if that object has since left the battlefield.
    TriggerObjectController,
    /// The current controller of the resolving item's source object, falling back to
    /// generation-keyed last known information if that exact object has left the battlefield.
    SourceController,
    /// The current controller of the sole legal permanent in an authored target group. Chandra's
    /// Outrage and Searing Blaze-style effects evaluate this relationship at resolution rather
    /// than snapshotting the target's controller when the spell was cast.
    ControllerOfTargetGroup { group_index: u32 },
    /// The live player named by an authored player target group, or every one of them in APNAP
    /// order where the instruction admits several ("any number of target opponents each discard a
    /// card", Hollow Marauder). Teferi, Temporal Pilgrim and
    /// targeted-opponent permanent-choice cards such as Imperial Edict and Wei Assassins use this
    /// as the chooser for a resolution-time permanent choice.
    TargetedPlayer { group_index: u32, kind: TargetKind },
    /// The player stored in an explicit `TargetedSpellController` Program input. Supported only
    /// for token creation and the affected-player context of an authored delayed trigger.
    ProgramInputPlayer,
    /// Every surviving player whose outcome in an explicitly bound per-player instruction matches,
    /// in the order that instruction asked them: "each player who does draws" (Step Between
    /// Worlds), "each opponent who didn't" (Osseous Sticktwister), "each opponent who can't"
    /// (Entropic Battlecruiser). Supported only in a Program, by `Draw`, `DamagePlayer`,
    /// `LoseLife` and `Discard`.
    ProgramInputPlayers(PlayerOutcomeFilter),
    /// The event-time defending player of the attack that caused this trigger. Scorch Spitter and
    /// similar attack triggers keep that player even if the source leaves before resolution.
    DefendingPlayer,
    /// Each current opponent of the event's defending player who still controls a live attacker
    /// assigned to attack that player. Evaluated from current combat state when the trigger
    /// resolves, as required by Curse of Opulence and Curse of Disturbance.
    AttackingOpponentsOfDefendingPlayer,
    /// The player captured as the attacker when this individual attack-group trigger occurred.
    /// This event-time recipient remains defined if that player's creatures leave before the
    /// trigger resolves. Coveted Jewel uses this for its draw and control effect.
    TriggeringAttackingPlayer,
    /// "each opponent" — every other player still in the game. Pestilence-style drains.
    EachOpponent,
    /// "each player" — everyone still in the game, controller included (Caustic Hound, Flux).
    /// Damage to players together with permanents uses `DamageAll::and_players` instead.
    EachPlayer,
    /// "each player who ..." / "each opponent who ...": every player in `players` (relative to
    /// the resolving controller) still in the game for whom `predicate` holds when the
    /// instruction begins to resolve, in APNAP order. No Witnesses ("each player who controls the
    /// most creatures investigates") and Tectonic Hellion ("each player who controls the most
    /// lands sacrifices two lands"). Admitted only by the effects
    /// [`SpellEffectKind::admits_each_player_who`] names, which resolve a player set this way.
    EachPlayerWho {
        players: RelativePlayerSet,
        predicate: super::PlayerPredicate,
    },
}

/// Which players of one bound per-player instruction a later instruction affects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerOutcomeFilter {
    /// "each player who does": the player took the action, in whole or in part.
    Did,
    /// "each opponent who didn't": the player took no part of the action, whether they declined or
    /// were unable to.
    DidNot,
    /// "each opponent who can't": the player lacked the cards or permanents to follow the whole
    /// instruction (CR 609.3). A player who could but declined is not included.
    CouldNot,
    /// "each of those opponents who didn't discard a card with mana value 4 or greater" (Hollow
    /// Marauder): no card the player discarded for a bound `Discard` matches, whether they
    /// discarded others or none. A card put into the library unrevealed matches nothing (CR
    /// 701.9c).
    DidNotDiscard(DiscardedCardFilter),
}

impl PlayerOutcomeFilter {
    /// Whether this reads which cards were discarded, which only a `Discard` records.
    pub(super) fn reads_discarded_cards(self) -> bool {
        matches!(self, Self::DidNotDiscard(_))
    }
}

/// The discarded cards a [`PlayerOutcomeFilter::DidNotDiscard`] looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiscardedCardFilter {
    /// Inclusive, with X as 0 (CR 202.3e).
    ManaValueAtLeast(u32),
}

impl PlayerRecipient {
    fn is_controller(&self) -> bool {
        *self == Self::Controller
    }

    fn validate_each_player_who(&self) -> Result<(), String> {
        match self {
            Self::EachPlayerWho {
                players: RelativePlayerSet::TargetedPlayer { .. },
                ..
            } => Err("EachPlayerWho does not support TargetedPlayer".into()),
            _ => Ok(()),
        }
    }
}

/// The fixed target contract of Earthbend (Badgermole and Dai Li Indoctrination).
pub fn earthbend_target_filter() -> &'static ObjectFilter {
    static FILTER: std::sync::LazyLock<ObjectFilter> = std::sync::LazyLock::new(|| ObjectFilter {
        kind: TargetKind::AnyPermanent,
        controller: TargetController::You,
        permanent_types: vec![PermanentTypeFilter::Land],
        ..ObjectFilter::default()
    });
    &FILTER
}

/// The specialized Chaos Warp instruction targets exactly one permanent.
pub fn chaos_warp_target_filter() -> &'static ObjectFilter {
    static FILTER: LazyLock<ObjectFilter> = LazyLock::new(|| ObjectFilter {
        kind: TargetKind::AnyPermanent,
        ..ObjectFilter::default()
    });
    &FILTER
}

fn artifact_exchange_permanent_filter() -> &'static ObjectFilter {
    static FILTER: LazyLock<ObjectFilter> = LazyLock::new(|| ObjectFilter {
        kind: TargetKind::AnyPermanent,
        permanent_types: vec![PermanentTypeFilter::Artifact],
        ..Default::default()
    });
    &FILTER
}

fn artifact_exchange_graveyard_filter() -> &'static GraveyardFilter {
    static FILTER: LazyLock<GraveyardFilter> = LazyLock::new(|| GraveyardFilter {
        owner: super::GraveyardOwner::AnyPlayer,
        card: Some(super::ZoneCardFilter {
            card_type: Some(CardTypeFilter::Artifact),
            ..Default::default()
        }),
        ..Default::default()
    });
    &FILTER
}

fn chosen_counter_add_target_filter() -> &'static ObjectFilter {
    static FILTER: LazyLock<ObjectFilter> = LazyLock::new(|| ObjectFilter {
        kind: TargetKind::AnyPermanent,
        ..ObjectFilter::default()
    });
    &FILTER
}

pub(super) fn validate_resolution_sacrifice_cost(
    filter: &ObjectFilter,
    source_only: bool,
) -> Result<(), String> {
    filter.validate_target_constraints()?;
    filter.reject_ability_target_constraints()?;
    if source_only && filter.any_terminal_filter_matches(|leaf| !leaf.excluded_objects.is_empty()) {
        return Err("source-only sacrifice cannot exclude its source".into());
    }
    if !filter.all_terminal_filters_match(|leaf| {
        matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
            && leaf.controller == TargetController::You
    }) {
        return Err("resolution sacrifice cost must select a permanent you control".into());
    }
    Ok(())
}

impl SpellEffectKind {
    /// Every player recipient this effect names directly (nested effects report their own).
    pub fn player_recipients(&self) -> Vec<PlayerRecipient> {
        match self {
            Self::DamagePlayer { who, .. }
            | Self::Draw { who, .. }
            | Self::Discard { who, .. }
            | Self::GainLife { who, .. }
            | Self::LoseLife { who, .. }
            | Self::Mill { who, .. }
            | Self::Scry { who, .. }
            | Self::CreateTokens { who, .. }
            | Self::CreateTokenCopies { who, .. }
            | Self::Investigate { who, .. }
            | Self::MayBehold { who, .. }
            | Self::SearchLibrary { who, .. }
            | Self::ShuffleLibrary { who, .. }
            | Self::ShuffleHandAndGraveyardIntoLibrary { who, .. }
            | Self::ChoosePermanents { chooser: who, .. }
            | Self::ChooseCohortPartition { chooser: who, .. }
            | Self::GrantProtection { chooser: who, .. }
            | Self::ExileTopWithPlayPermission { player: who, .. }
            | Self::ChooseAndSacrifice { players: who, .. }
            | Self::ChoosePermanentsByTypeAndSacrificeRest { players: who, .. } => vec![*who],
            Self::CreateDelayedTrigger {
                affected_player, ..
            } => affected_player.iter().copied().collect(),
            _ => Vec::new(),
        }
    }

    /// Effects whose resolution selects its player set through the engine's shared recipient
    /// resolver and so may name [`PlayerRecipient::EachPlayerWho`]: each selected player
    /// investigates (No Witnesses), chooses permanents to sacrifice (Tectonic Hellion) or is
    /// dealt damage in one batch (Outpace Oblivion).
    pub fn admits_each_player_who(&self) -> bool {
        matches!(
            self,
            Self::Investigate { .. } | Self::ChooseAndSacrifice { .. } | Self::DamagePlayer { .. }
        )
    }

    /// Return a characteristic sum that consumes an explicitly bound previous-effect card result.
    /// The finite Program compiler and engine projection use this shared contract to keep the
    /// declared cohort attached to the amount consumer.
    pub fn previous_effect_card_result_characteristic_sum(
        &self,
    ) -> Option<(&CardResultFilter, ObjectCharacteristic)> {
        let (filter, characteristic) = self
            .result_consuming_amount()?
            .card_result_characteristic_sum()?;
        (filter.source == CardResultSource::PreviousEffect).then_some((filter, characteristic))
    }

    /// The affine P/T scale of a one-shot pump, single ([`Self::PumpTarget`]) or mass
    /// ([`Self::PumpAll`]). Amount-dependency helpers read scaled pumps only through here.
    pub fn pt_scale(&self) -> Option<&PtScale> {
        match self {
            Self::PumpTarget { scale, .. } | Self::PumpAll { scale, .. } => scale.as_ref(),
            _ => None,
        }
    }

    /// Every resolution-time [`Amount`] this effect carries directly: its scalar field or a
    /// scaled pump's [`PtScaleBasis::Amount`]. Wrapped effects and created or granted abilities
    /// are not walked; each helper owns that recursion. This is the single amount vocabulary
    /// that every amount-dependency helper derives from, so a new `Amount` field is added here.
    ///
    /// [`Self::LoseLife`]'s target- and reveal-based `LifeAmount`s are a separate vocabulary with
    /// their own validation.
    pub(crate) fn amounts(&self) -> impl Iterator<Item = &Amount> {
        let amount = match self {
            Self::DamageTarget { amount, .. }
            | Self::DamageAll { amount, .. }
            | Self::DamageTargets { amount, .. }
            | Self::DamagePlayer { amount, .. }
            | Self::DamageAttackedPlayerOrPlaneswalker { amount }
            | Self::Scry { count: amount, .. }
            | Self::Earthbend { count: amount }
            | Self::CounterTargetSpell {
                unless_controller_pays: Some(amount),
                ..
            }
            | Self::Draw { count: amount, .. }
            | Self::TargetPlayerDraws { count: amount, .. }
            | Self::GainLife { amount, .. }
            | Self::TargetPlayerGainsLife { amount, .. }
            | Self::TargetPlayerLosesLife { amount, .. }
            | Self::EachOpponentLosesLifeYouGainEqual { amount }
            | Self::Mill { count: amount, .. }
            | Self::MillTargetPlayer { count: amount, .. }
            | Self::LookChooseToHand { count: amount, .. }
            | Self::PutCounters { count: amount, .. }
            | Self::PutCountersAll { count: amount, .. }
            | Self::PutUpToCountersOnSource { count: amount, .. }
            | Self::TriggeringSpellEntersWithCounters { count: amount, .. }
            | Self::PutCountersAllPlaneswalkers { count: amount, .. }
            | Self::Amass { count: amount, .. }
            | Self::CreateTokens { count: amount, .. }
            | Self::Investigate { count: amount, .. }
            | Self::CreateTokenCopies { count: amount, .. }
            | Self::CreateAttackingTokens { count: amount, .. }
            | Self::SelectHandCards { count: amount, .. }
            | Self::ChooseHandCards { count: amount, .. }
            | Self::ExileTopWithPlayPermission { count: amount, .. }
            | Self::SearchLibrary { count: amount, .. }
            | Self::PutPermanentFromHand {
                up_to_count: amount,
                ..
            }
            | Self::SetSourceBasePower { amount } => Some(amount),
            Self::LoseLife {
                amount: LifeAmount::Amount(amount),
                ..
            } => Some(amount.as_ref()),
            Self::ChooseAndSacrifice { count, .. } => count.as_ref(),
            Self::PumpTarget { .. } | Self::PumpAll { .. } => {
                self.pt_scale().and_then(PtScale::amount)
            }
            _ => None,
        };
        // A created token's size and a partial hand reveal are second amounts after the count;
        // `next()` stays the count.
        let second = match self {
            Self::CreateTokens {
                power_toughness, ..
            } => power_toughness.as_ref(),
            Self::ChooseHandCards { reveals, .. } => reveals.as_ref(),
            Self::ChooseAndSacrifice { rounds, .. } => rounds.as_ref(),
            _ => None,
        };
        amount.into_iter().chain(second)
    }

    /// Inspect a conditional consumer without changing its outer result context.
    ///
    /// [`Self::DamageTargets`] is excluded: its division is announced as the spell is cast
    /// (CR 601.2d), so its amount never consumes a previous result;
    /// [`Self::contains_bound_card_result_count`] reads it separately.
    pub(crate) fn result_consuming_amount(&self) -> Option<&Amount> {
        match self {
            Self::DamageTargets { .. } => None,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.result_consuming_amount()
            }
            _ => self.amounts().next(),
        }
    }

    pub(crate) fn contains_bound_card_result_count(&self) -> bool {
        self.result_consuming_amount()
            .is_some_and(Amount::uses_bound_card_result_count)
            || matches!(
                self,
                SpellEffectKind::DamageTargets { amount, .. }
                    if amount.uses_bound_card_result_count()
            )
    }

    /// The instruction of an inline "If [condition], ..." clause.
    fn validate_conditional_instruction(
        effect: &Self,
        context: EffectContext,
    ) -> Result<(), String> {
        if matches!(effect, SpellEffectKind::Conditional { .. }) {
            return Err("Conditional effects cannot be nested".into());
        }
        if !effect.supports_conditional_instruction() {
            return Err(
                "Conditional currently supports Destroy, SubjectDealsDamageEqualToPower, GrantKeywords, ChoosePermanents, Draw, Discard, LookChooseToHand, CreateTokens, CreateAttachedTokens, Investigate, Scry, Surveil, Untap, UntapAll, SetSuspected, Sacrifice, RemoveAllAbilities, ExileSourceThenReturnTransformed, PutCounters, DoubleCounters, AddMana, ApplyPermanentModifier, and AdditionalCombatPhase effects"
                    .into(),
            );
        }
        effect.validate(context)
    }

    /// Validate one effect of a "When this permanent enters" trigger. Its inline condition may
    /// also read how the permanent's own spell was cast; no other ability can.
    pub(crate) fn validate_in_self_entry_trigger(&self) -> Result<(), String> {
        match self {
            Self::Conditional { condition, effect }
                if condition.requires_self_entry_spell_context() =>
            {
                condition.validate()?;
                Self::validate_conditional_instruction(effect, EffectContext::Ability)
            }
            _ => self.validate(EffectContext::Ability),
        }
    }

    /// Registry admission and runtime dispatch share this bounded conditional vocabulary.
    pub fn supports_conditional_instruction(&self) -> bool {
        matches!(
            self,
            SpellEffectKind::Destroy { .. }
                | SpellEffectKind::DestroyPreventingRegeneration { .. }
                // Consuming Ferocity: "it deals damage equal to its power to its controller."
                | SpellEffectKind::SubjectDealsDamageEqualToPower { .. }
                | SpellEffectKind::GrantKeywords { .. }
                | SpellEffectKind::ChoosePermanents { .. }
                | SpellEffectKind::Draw { .. }
                | SpellEffectKind::Discard { .. }
                | SpellEffectKind::LookChooseToHand { .. }
                | SpellEffectKind::CreateTokens { .. }
                | SpellEffectKind::CreateAttachedTokens { .. }
                | SpellEffectKind::Investigate { .. }
                | SpellEffectKind::Scry { .. }
                | SpellEffectKind::LibraryPartition {
                    kind: LibraryPartitionKind::Surveil,
                    ..
                }
                | SpellEffectKind::Untap { .. }
                | SpellEffectKind::UntapAll { .. }
                | SpellEffectKind::SetSuspected { .. }
                | SpellEffectKind::Sacrifice { .. }
                | SpellEffectKind::RemoveAllAbilities { .. }
                | SpellEffectKind::ExileSourceThenReturnTransformed { .. }
                // Kitnap: "If the gift wasn't promised, put three stun counters on it."
                | SpellEffectKind::PutCounters { .. }
                // Omnivorous Flytrap: "double the number of +1/+1 counters on those creatures."
                | SpellEffectKind::DoubleCounters { .. }
                // Soulbright Seeker: "add {R}{R}{R}{R}."
                | SpellEffectKind::AddMana { .. }
                // Donatello, Mutant Mechanic: "it becomes a 0/0 Robot creature."
                | SpellEffectKind::ApplyPermanentModifier { .. }
                // Great Train Heist: "If it's your combat phase, there is an additional combat
                // phase after this phase."
                | SpellEffectKind::AdditionalCombatPhase { .. }
        )
    }

    /// Whether the instruction still does something when its target group is empty. Its target then
    /// only extends an effect that applies anyway, as with Wildfire Howl's extra damage.
    pub fn applies_without_its_targets(&self) -> bool {
        matches!(
            self,
            Self::DamageAll {
                and_target: Some(_),
                ..
            }
        )
    }

    /// Cast-receipt conditionals accept every instruction `Conditional` does, and these.
    pub fn supports_cast_cost_conditional_instruction(&self) -> bool {
        self.supports_conditional_instruction()
            || matches!(
                self,
                SpellEffectKind::PumpTarget { .. }
                    | SpellEffectKind::GainLife { .. }
                    // Nocturnal Hunger: "If the gift wasn't promised, you lose 2 life."
                    | SpellEffectKind::LoseLife { .. }
                    | SpellEffectKind::DamageTarget { .. }
                    // Rowan's Grim Search: "look at the top four cards", some back on top.
                    | SpellEffectKind::LibraryPartition { .. }
                    // Thunderous Debut: "put the revealed cards onto the battlefield."
                    | SpellEffectKind::LookChooseBattlefield { .. }
                    // Brave the Wilds: "target land you control becomes a 3/3 Elemental".
                    | SpellEffectKind::ApplyPermanentModifier { .. }
                    // Mind Spiral: "tap target creature an opponent controls".
                    | SpellEffectKind::Tap { .. }
                    // Consumed by Greed: "return target creature card from your graveyard".
                    | SpellEffectKind::MoveGraveyardCards { .. }
                    // Dawn's Truce: "permanents you control also gain indestructible".
                    | SpellEffectKind::GrantKeywordsAllPermanents { .. }
                    // Bilbo's Gambit: "players can't cast spells this turn."
                    | SpellEffectKind::ProhibitSpellCastsThisTurn(_)
                    // Analyze the Pollen: "search your library for a creature or land card."
                    | SpellEffectKind::SearchLibrary { .. }
                    // Behind the Mask: "it has base power and toughness 1/1."
                    | SpellEffectKind::SetBasePowerToughness { .. }
                    // Extract a Confession: "each opponent sacrifices a creature with the
                    // greatest power."
                    | SpellEffectKind::ChooseAndSacrifice { .. }
                    // Ruinous Waterbending: "whenever a creature dies this turn, ..."
                    | SpellEffectKind::CreateRepeatingDelayedTrigger { .. }
                    // Spirit Water Revival: "instead shuffle your graveyard into your library,
                    // draw seven cards, and you have no maximum hand size".
                    | SpellEffectKind::ShuffleGraveyardIntoLibrary
                    | SpellEffectKind::NoMaximumHandSizeForRestOfGame
            )
    }

    /// Whether every player chosen for [`Self::targeted_mass_scope`]'s group contributes. An
    /// instruction that sums over its targets, or tells each of them to discard, may have any
    /// number of them; any other targeted scope names exactly one player.
    pub(crate) fn targeted_scope_is_plural(&self) -> bool {
        matches!(self, Self::Investigate { count, .. } if count.references_targeted_player())
            || matches!(
                self,
                Self::Discard {
                    who: PlayerRecipient::TargetedPlayer { .. },
                    quantity: DiscardQuantity::Exact(_),
                }
            )
    }

    /// A quantity over "that player" needs this instruction's own single player target.
    fn validate_targeted_player_amount(&self, amount: &Amount) -> Result<(), String> {
        if !amount.references_targeted_player()
            || self.targeted_mass_scope().is_some()
            || self
                .target_roles()
                .iter()
                .any(|role| matches!(role, TargetRole::Filtered(filter) if filter.is_player()))
        {
            Ok(())
        } else {
            Err("a targeted player's quantity requires an instruction that targets a player".into())
        }
    }

    pub(crate) fn targeted_mass_scope(&self) -> Option<(u32, TargetKind)> {
        match self {
            Self::ChoosePermanents {
                chooser: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::ChooseCard {
                chooser: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            // "Target player creates ..." (CR 111.2, 115.1): the token recipient is the mode's
            // own player target, so the effect owns that target role.
            | Self::CreateTokens {
                who: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::CreateTokenCopies {
                who: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::ChooseAndSacrifice {
                players: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::CreateRepeatingDelayedTrigger {
                damaged_player: Some(PlayerRecipient::TargetedPlayer { group_index, kind }),
                ..
            }
            // "Target player discards any number of cards, then draws that many cards" (Steal the
            // Show). Both instructions bind the one player target.
            | Self::Discard {
                who: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::Draw {
                who: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            // "Target player mills five cards, then ..." (Grub's Command).
            | Self::Mill {
                who: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            // "Target player scries 3" (Bumi, King of Three Trials).
            | Self::Scry {
                who: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            // "Target player investigates" (Panther Pounce).
            | Self::Investigate {
                who: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            // "Target opponent exiles the top card of their library" (Knacksaw Clique).
            | Self::ExileTopWithPlayPermission {
                player: PlayerRecipient::TargetedPlayer { group_index, kind },
                ..
            }
            // "... the total number of creatures those players control" (Officious
            // Interrogation): only the count reads the targets.
            | Self::Investigate {
                count:
                    Amount::Count(CountExpression::BattlefieldCreatures {
                        filter:
                            crate::BattlefieldCreatureCountFilter {
                                controllers: RelativePlayerSet::TargetedPlayer { group_index, kind },
                                ..
                            },
                    }),
                ..
            }
            | Self::ShuffleNonlandPermanentsIntoOwnersLibraries {
                players: RelativePlayerSet::TargetedPlayer { group_index, kind },
            }
            | Self::ExileGraveyards {
                players: RelativePlayerSet::TargetedPlayer { group_index, kind },
                ..
            } => Some((*group_index, *kind)),
            Self::DamageAll {
                players: MassPlayerSet::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::SacrificeAll {
                players: MassPlayerSet::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::TapAll {
                players: MassPlayerSet::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::UntapAll {
                players: MassPlayerSet::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::ClearSuspectedAll {
                players: MassPlayerSet::TargetedPlayer { group_index, kind },
                ..
            }
            | Self::PumpAll {
                filter:
                    CreatureScopeFilter {
                        controller:
                            Some(super::CreatureScopeController::TargetedPlayer { group_index, kind }),
                        ..
                    },
                ..
            }
            | Self::DoublePowerToughnessAll {
                filter:
                    CreatureScopeFilter {
                        controller:
                            Some(super::CreatureScopeController::TargetedPlayer { group_index, kind }),
                        ..
                    },
            }
            | Self::GrantKeywordsAll {
                filter:
                    CreatureScopeFilter {
                        controller:
                            Some(super::CreatureScopeController::TargetedPlayer { group_index, kind }),
                        ..
                    },
                ..
            }
            | Self::PutCountersAll {
                filter:
                    CreatureScopeFilter {
                        controller:
                            Some(super::CreatureScopeController::TargetedPlayer { group_index, kind }),
                        ..
                    },
                ..
            } => Some((*group_index, *kind)),
            _ => None,
        }
    }
    pub(crate) fn uses_attached_object_subject(&self) -> bool {
        if let Self::Conditional { condition, effect } = self {
            return condition.reads_attached_object_counters()
                || effect.uses_attached_object_subject();
        }
        self.amounts().any(Amount::reads_attached_object_counters)
            || matches!(
                self,
                SpellEffectKind::PumpTarget {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::CreateAttachedTokens {
                    attached_to: AttachedTokenHosts::Subject(EffectSubject::AttachedObject),
                    ..
                } | SpellEffectKind::PutCounters {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::DoubleCounters {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::RemoveCounters {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::RemoveAllCounters {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::PutCounterSnapshot {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::GrantKeywords {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::GrantKeywordChoice {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::GrantTriggeredAbility {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::CreateDelayedTrigger {
                    subject: Some(EffectSubject::AttachedObject),
                    ..
                } | SpellEffectKind::AddTypes {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::Tap {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::Untap {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::SetPrepared {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::SetSuspected {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::TurnFaceUp {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::BecomeSaddled {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::Regenerate {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::Fight {
                    first: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::Fight {
                    second: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::ReturnToOwnersHand {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::Exile {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::ExileWithOwnerCastPermission {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::PutInOwnersLibrary {
                    subject: EffectSubject::AttachedObject,
                    ..
                } | SpellEffectKind::Destroy {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::DestroyPreventingRegeneration {
                    subject: EffectSubject::AttachedObject,
                } | SpellEffectKind::SubjectDealsDamageEqualToPower {
                    subject: EffectSubject::AttachedObject,
                    ..
                }
            )
    }

    pub(crate) fn uses_trigger_object_reference(&self) -> bool {
        matches!(
            self,
            SpellEffectKind::PutCounterSnapshot {
                from: CounterSnapshotSource::TriggerObject,
                ..
            } | SpellEffectKind::PumpTarget {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Subject(EffectSubject::TriggerObject),
                ..
            } | SpellEffectKind::PutCounters {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::DoubleCounters {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::RemoveCounters {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::RemoveAllCounters {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::PutCounterSnapshot {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::GrantKeywords {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::GrantKeywordChoice {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::GrantTriggeredAbility {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::CreateDelayedTrigger {
                subject: Some(EffectSubject::TriggerObject),
                ..
            } | SpellEffectKind::AddTypes {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Tap {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::Untap {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::SetPrepared {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Connive {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::SetSuspected {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::TurnFaceUp {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::BecomeSaddled {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::Regenerate {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::Fight {
                first: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Fight {
                second: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::Exile {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::ExileWithOwnerCastPermission {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::PutInOwnersLibrary {
                subject: EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Destroy {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::DestroyPreventingRegeneration {
                subject: EffectSubject::TriggerObject,
            } | SpellEffectKind::LoseLife {
                who: PlayerRecipient::TriggerObjectController,
                ..
            } | SpellEffectKind::GainLife {
                who: PlayerRecipient::TriggerObjectController,
                ..
            } | SpellEffectKind::DamagePlayer {
                who: PlayerRecipient::TriggerObjectController,
                ..
            } | SpellEffectKind::CreateTokens {
                who: PlayerRecipient::TriggerObjectController,
                ..
            } | SpellEffectKind::Investigate {
                who: PlayerRecipient::TriggerObjectController,
                ..
            } | SpellEffectKind::CreateTokenCopies {
                source: TokenCopySource::TriggerObject,
                ..
            } | SpellEffectKind::PutPermanentFromHand {
                max_mana_value: Some(ManaValueLimit::TriggerObject),
                ..
            } | SpellEffectKind::Mill {
                who: PlayerRecipient::TriggerObjectController,
                ..
            } | SpellEffectKind::ReturnTriggeredCard {
                reference: TriggeredCardReference::TriggerObject
                    | TriggeredCardReference::ExactTriggerObject,
                ..
            }
        ) || matches!(
            self,
            Self::MoveGraveyardCards {
                filter: GraveyardFilter {
                    mana_value_less_than_trigger_object: true,
                    ..
                },
                ..
            }
        ) || self.target_roles().iter().any(
            |role| matches!(role, TargetRole::Filtered(filter) if filter.excludes_trigger_object()),
        )
    }

    pub(crate) fn uses_trigger_object_mana_value_graveyard_filter(&self) -> bool {
        matches!(
            self,
            Self::MoveGraveyardCards {
                filter: GraveyardFilter {
                    mana_value_less_than_trigger_object: true,
                    ..
                },
                ..
            }
        )
    }

    pub(crate) fn uses_activated_ability_x_mana_value_limit(&self) -> bool {
        match self {
            Self::ExileAll {
                max_mana_value_limit: Some(ManaValueLimit::ActivatedAbilityX),
                ..
            } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.uses_activated_ability_x_mana_value_limit()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::uses_activated_ability_x_mana_value_limit),
            // Triggered and reflexive abilities own their effects independently. Programs also
            // retain their finite operation whitelist instead of inheriting this effect-list owner.
            _ => false,
        }
    }

    /// Whether a target of this effect, or of a reflexive ability it creates, must be controlled
    /// by the trigger event's player or be in that player's graveyard.
    pub(crate) fn targets_affected_player(&self) -> bool {
        if let Self::CreateReflexiveTrigger { ability, .. } = self {
            return ability.effect.iter().any(Self::targets_affected_player);
        }
        self.target_roles().iter().any(|role| {
            matches!(
                role,
                super::TargetRole::GraveyardCard(filter)
                    | super::TargetRole::PermanentOrGraveyardCard(_, filter)
                    if filter.owner == super::GraveyardOwner::AffectedPlayer
            )
        }) || self.target_filters().iter().any(|filter| {
            filter.any_terminal_filter_matches(|leaf| {
                leaf.controller == TargetController::AffectedPlayer
            })
        })
    }

    pub(crate) fn uses_defending_player_reference(&self) -> bool {
        self.target_filters().iter().any(|filter| {
            filter.any_terminal_filter_matches(|leaf| {
                leaf.controller == TargetController::DefendingPlayer
            })
        }) || matches!(
            self,
            SpellEffectKind::LoseLife {
                who: PlayerRecipient::DefendingPlayer
                    | PlayerRecipient::AttackingOpponentsOfDefendingPlayer,
                ..
            } | SpellEffectKind::GainLife {
                who: PlayerRecipient::DefendingPlayer
                    | PlayerRecipient::AttackingOpponentsOfDefendingPlayer,
                ..
            } | SpellEffectKind::DamagePlayer {
                who: PlayerRecipient::DefendingPlayer
                    | PlayerRecipient::AttackingOpponentsOfDefendingPlayer,
                ..
            } | SpellEffectKind::Mill {
                who: PlayerRecipient::DefendingPlayer
                    | PlayerRecipient::AttackingOpponentsOfDefendingPlayer,
                ..
            } | SpellEffectKind::CreateTokens {
                who: PlayerRecipient::DefendingPlayer
                    | PlayerRecipient::AttackingOpponentsOfDefendingPlayer,
                ..
            } | SpellEffectKind::Investigate {
                who: PlayerRecipient::DefendingPlayer
                    | PlayerRecipient::AttackingOpponentsOfDefendingPlayer,
                ..
            } | SpellEffectKind::Draw {
                who: PlayerRecipient::TriggeringAttackingPlayer,
                ..
            } | SpellEffectKind::GiveControlOfSourceToAttackingPlayer
        )
    }

    pub(crate) fn uses_triggering_attacking_player(&self) -> bool {
        match self {
            Self::Draw {
                who: PlayerRecipient::TriggeringAttackingPlayer,
                ..
            } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.uses_triggering_attacking_player()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::uses_triggering_attacking_player)
            }
            _ => false,
        }
    }

    fn has_unsupported_triggering_attacker_recipient(&self) -> bool {
        use PlayerRecipient::TriggeringAttackingPlayer as Attacker;
        matches!(
            self,
            Self::DamagePlayer { who: Attacker, .. }
                | Self::Discard { who: Attacker, .. }
                | Self::ChoosePermanents {
                    chooser: Attacker,
                    ..
                }
                | Self::CreateDelayedTrigger {
                    affected_player: Some(Attacker),
                    ..
                }
                | Self::LoseLife { who: Attacker, .. }
                | Self::GainLife { who: Attacker, .. }
                | Self::ExileTopWithPlayPermission {
                    player: Attacker,
                    ..
                }
                | Self::Mill { who: Attacker, .. }
                | Self::CreateTokens { who: Attacker, .. }
                | Self::Investigate { who: Attacker, .. }
                | Self::MayBehold { who: Attacker, .. }
                | Self::SearchLibrary { who: Attacker, .. }
        )
    }

    pub(crate) fn uses_targeting_stack_reference(&self) -> bool {
        matches!(
            self,
            SpellEffectKind::CounterTriggeringStackObjectUnlessPays { .. }
        )
    }

    /// Find the retired legacy Ward leaf throughout an ordinary triggered-effect tree. Ward now
    /// needs the exact triggered-ability Program owner and its captured targeting-stack input;
    /// accepting it through a nested legacy wrapper would bypass that contract.
    pub(crate) fn contains_legacy_ward_payment(&self) -> bool {
        match self {
            Self::CounterTriggeringStackObjectUnlessPays { .. }
            | Self::CounterTriggeringStackObject => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_legacy_ward_payment()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::contains_legacy_ward_payment)
            }
            _ => false,
        }
    }

    /// A legacy effect list has no named input slot, so any PreviousEffect-backed scalar or
    /// object reference must be compiled as part of a typed Program. Walk the same flat wrappers
    /// as the other list-boundary gates, without inspecting nested authored Program bodies.
    fn contains_legacy_previous_effect_reference(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            effect.result_consuming_amount().is_some_and(|amount| {
                amount
                    .card_result_filter()
                    .is_some_and(|filter| filter.source == CardResultSource::PreviousEffect)
            }) || effect.contains_bound_card_result_count()
                || effect.has_previous_effect_object_reference()
        })
    }

    /// The amounts of this effect that read its reflexive ability's performed action, not
    /// descending into abilities it creates.
    pub(crate) fn performed_action_amounts(&self) -> Vec<&Amount> {
        let nested: Vec<&Self> = match self {
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                vec![effect.as_ref()]
            }
            Self::MayBehold { if_beheld, .. } => if_beheld.iter().collect(),
            _ => Vec::new(),
        };
        self.amounts()
            .filter(|amount| amount.uses_performed_action())
            .chain(nested.into_iter().flat_map(Self::performed_action_amounts))
            .collect()
    }

    /// Whether this effect, or an ability it creates, reads a performed action (CR 603.12). Only
    /// a reflexive ability created by `when: Performed` in a Program has one.
    pub(crate) fn contains_performed_action_reference(&self) -> bool {
        self.contains_legacy_flat_signature(|leaf| !leaf.performed_action_amounts().is_empty())
    }

    fn has_previous_effect_object_reference(&self) -> bool {
        fn is_previous_object(subject: &EffectSubject) -> bool {
            matches!(
                subject,
                EffectSubject::PreviousEffectObject | EffectSubject::PreviousEffectObjects
            )
        }

        match self {
            Self::Conditional { condition, .. } => condition.references_previous_effect_object(),
            Self::CreateTokenCopies {
                source: TokenCopySource::PreviousEffectObject { .. } | TokenCopySource::ExiledCards,
                ..
            }
            | Self::ExileOwnersCardsWithSameName => true,
            Self::ApplyPermanentModifier { subject, .. }
            | Self::Destroy { subject, .. }
            | Self::DestroyPreventingRegeneration { subject, .. }
            | Self::Sacrifice { subject, .. }
            | Self::PumpTarget { subject, .. }
            | Self::Tap { subject }
            | Self::Untap { subject }
            | Self::SetPrepared { subject, .. }
            | Self::SetSuspected { subject, .. }
            | Self::TurnFaceUp { subject }
            | Self::BecomeSaddled { subject }
            | Self::RemoveAllAbilities { subject, .. }
            | Self::GrantKeywords { subject, .. }
            | Self::GrantKeywordChoice { subject, .. }
            | Self::GrantProtection { subject, .. }
            | Self::AddTypes { subject, .. }
            | Self::Exile { subject, .. }
            | Self::PhaseOut { subject }
            | Self::ExileWithOwnerCastPermission { subject, .. }
            | Self::ReturnToOwnersHand { subject }
            | Self::PutInOwnersLibrary { subject, .. }
            | Self::Regenerate { subject }
            | Self::PreventNextDamage { subject, .. }
            | Self::Explore { subject }
            | Self::Connive { subject, .. }
            | Self::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Subject(subject),
                ..
            }
            | Self::PutCounters { subject, .. }
            | Self::DoubleCounters { subject, .. }
            | Self::RemoveCounters { subject, .. }
            | Self::RemoveAllCounters { subject, .. }
            | Self::PutCounterSnapshot { subject, .. } => is_previous_object(subject),
            Self::Fight { first, second, .. } => {
                is_previous_object(first) || is_previous_object(second)
            }
            Self::AttachEquipment {
                equipment,
                creature,
            } => is_previous_object(equipment) || is_previous_object(creature),
            Self::GrantTriggeredAbility { subject, .. } => is_previous_object(subject),
            Self::CreateDelayedTrigger { subject, .. } => {
                subject.as_ref().is_some_and(is_previous_object)
            }
            Self::ShufflePermanentsIntoOwnersLibraries { subjects, .. }
            | Self::ExilePermanents { subjects } => subjects.iter().any(is_previous_object),
            Self::ReturnExiledCohort { .. } => true,
            Self::ReturnTriggeredCard { reference, .. } => {
                *reference == TriggeredCardReference::PreviousEffectObject
            }
            Self::ApplyCombatRestriction { scope, .. } => {
                *scope == CombatRestrictionScope::CreatedTokens
            }
            _ => false,
        }
    }

    /// Find the explicit Program-only player input through legacy flat-effect wrappers. A
    /// primitive list cannot bind typed Program slots, so this recipient is never valid there.
    pub(crate) fn contains_program_input_player(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(
                effect,
                Self::DamagePlayer {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::Draw {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::Discard {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::ChoosePermanents {
                    chooser: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::CreateDelayedTrigger {
                    affected_player: Some(PlayerRecipient::ProgramInputPlayer),
                    ..
                } | Self::LoseLife {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::GainLife {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::Mill {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::CreateTokens {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::Investigate {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::MayBehold {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::SearchLibrary {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::ChooseCohortPartition {
                    chooser: PlayerRecipient::ProgramInputPlayer,
                    ..
                } | Self::ShuffleLibrary {
                    who: PlayerRecipient::ProgramInputPlayer,
                    ..
                }
            )
        })
    }

    /// ControllerOfTargetGroup is admitted for GainLife only by the typed Swords Program
    /// contract. A legacy effect list has no compiler-owned target-group receipt to bind.
    fn contains_flat_gain_life_target_group_recipient(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(
                effect,
                Self::GainLife {
                    who: PlayerRecipient::ControllerOfTargetGroup { .. },
                    ..
                }
            )
        })
    }

    /// A primitive effect list cannot read an explicitly bound scalar result; only a finite
    /// Program operation can provide the input slot and producer metadata.
    pub(crate) fn contains_program_input_count(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            effect
                .result_consuming_amount()
                .is_some_and(Amount::uses_program_input_count)
        })
    }

    /// Owner-library movement is only admitted through its typed, generation-bound Program
    /// operation. The legacy effect list remains available for shared engine callers such as
    /// replacement processing, but authored lists cannot select that path.
    pub(crate) fn contains_legacy_flat_owner_library_placement(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(effect, Self::PutInOwnersLibrary { .. })
        })
    }

    /// The multi-object owner-library shuffle now requires a typed Program operation so its
    /// exact object cohort and applicable owner receipts survive replacement choices.
    pub(crate) fn contains_legacy_flat_owner_library_shuffle(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(effect, Self::ShufflePermanentsIntoOwnersLibraries { .. })
        })
    }

    /// A choice among the objects of a grouped trigger event needs the trigger-group input that
    /// only a Program declares and registry admission checks.
    pub(crate) fn contains_legacy_flat_trigger_group_choice(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(effect, Self::ChoosePermanents { constraints, .. }
                if constraints.contains(&PermanentChoiceConstraint::AmongTriggerObjects))
        })
    }

    /// "becomes a copy of target ... with mana value X".
    pub(crate) fn contains_copy_with_mana_value_x(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(
                effect,
                Self::BecomeCopy {
                    mana_value_is_x: true,
                    ..
                }
            )
        })
    }

    /// "becomes a copy ..., except it has this ability".
    pub(crate) fn contains_copy_keeping_this_ability(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(
                effect,
                Self::BecomeCopy {
                    keeps_this_ability: true,
                    ..
                }
            )
        })
    }

    pub(crate) fn contains_copy_of_trigger_exiled_card(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| {
            matches!(
                effect,
                Self::BecomeCopy {
                    copied: CopiedObject::TriggerExiledCard { .. },
                    ..
                }
            )
        })
    }

    /// Visit only legacy flat-effect wrappers; authored Program bodies keep their own typed edges.
    fn contains_legacy_flat_signature(&self, matches_leaf: fn(&Self) -> bool) -> bool {
        if matches_leaf(self) {
            return true;
        }
        match self {
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_legacy_flat_signature(matches_leaf)
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(|nested| nested.contains_legacy_flat_signature(matches_leaf)),
            Self::CreateReflexiveTrigger { ability, .. } => ability
                .effect
                .iter()
                .any(|nested| nested.contains_legacy_flat_signature(matches_leaf)),
            Self::GrantTriggeredAbility { ability, .. }
            | Self::CreateTriggeredEmblem { ability, .. }
            | Self::CreateDelayedTrigger { ability, .. }
            | Self::CreateRepeatingDelayedTrigger { ability, .. }
            | Self::CreateWatchedCombatDamageDrawUntilNextTurn { ability, .. } => {
                ability
                    .effect
                    .iter()
                    .any(|nested| nested.contains_legacy_flat_signature(matches_leaf))
                    || ability
                        .modal
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects)
                        .any(|nested| nested.contains_legacy_flat_signature(matches_leaf))
            }
            Self::ApplyPermanentModifier {
                modifier: ResolvingPermanentModifier::GrantActivatedAbility(ability),
                ..
            } => {
                ability
                    .effect
                    .iter()
                    .any(|nested| nested.contains_legacy_flat_signature(matches_leaf))
                    || ability
                        .modal
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects)
                        .any(|nested| nested.contains_legacy_flat_signature(matches_leaf))
            }
            _ => false,
        }
    }

    fn is_optional_opponent_scry(effect: &Self) -> bool {
        matches!(effect, Self::EachOpponentMayScry { .. })
    }

    fn is_opponent_discard_round(effect: &Self) -> bool {
        matches!(effect, Self::EachOpponentMayDiscardOrLoseLife { .. })
    }

    fn is_exile_and_copy_snapshot(effect: &Self) -> bool {
        matches!(effect, Self::ExileTargetAndCopyUnlessAura { .. })
    }

    fn has_fixed_token_copy_exception(effect: &Self) -> bool {
        matches!(
            effect,
            // A program-only copy source keeps its result input, not the direct ability frame.
            Self::CreateTokenCopies {
                copy_exception: Some(_),
                source,
                ..
            } if !matches!(source, TokenCopySource::PreviousEffectObject { .. })
        )
    }

    /// Each capability has its own admission boundary. They currently all need a direct
    /// ability frame, but adding support for one must not implicitly admit either other family.
    pub(crate) fn validate_capability_frame(&self, frame: &str) -> Result<(), String> {
        if self.contains_legacy_flat_signature(|effect| {
            matches!(effect, Self::PutPoisonCountersOnTargetPlayer { .. })
        }) {
            return Err(format!("fixed targeted poison requires a direct flat resolution frame; unsupported in {frame}"));
        }
        if self.contains_legacy_flat_signature(Self::is_opponent_discard_round) {
            return Err(format!("EachOpponentMayDiscardOrLoseLife requires its direct ability round continuation; unsupported in {frame}"));
        }
        if self.contains_legacy_flat_signature(Self::is_optional_opponent_scry) {
            return Err(format!("EachOpponentMayScry requires its direct ability opponent-choice continuation; unsupported in {frame}"));
        }
        if self.contains_legacy_flat_signature(Self::is_exile_and_copy_snapshot) {
            return Err(format!("ExileTargetAndCopyUnlessAura requires its direct ability target snapshot; unsupported in {frame}"));
        }
        if self.contains_legacy_flat_signature(Self::has_fixed_token_copy_exception) {
            return Err(format!("CreateTokenCopies copy_exception requires its direct ability copy profile; unsupported in {frame}"));
        }
        Ok(())
    }

    fn validate_direct_capability_nesting(&self) -> Result<(), String> {
        if matches!(
            self,
            Self::Conditional { .. } | Self::ConditionalCastCost { .. } | Self::MayBehold { .. }
        ) && self.contains_legacy_flat_signature(|effect| {
            matches!(effect, Self::PutPoisonCountersOnTargetPlayer { .. })
        }) {
            return Err(
                "fixed targeted poison cannot be nested inside a legacy effect wrapper".into(),
            );
        }
        if !Self::is_opponent_discard_round(self)
            && self.contains_legacy_flat_signature(Self::is_opponent_discard_round)
        {
            return Err(
                "EachOpponentMayDiscardOrLoseLife cannot be nested inside a legacy effect wrapper"
                    .into(),
            );
        }
        if !Self::is_optional_opponent_scry(self)
            && self.contains_legacy_flat_signature(Self::is_optional_opponent_scry)
        {
            return Err(
                "EachOpponentMayScry cannot be nested inside a legacy effect wrapper".into(),
            );
        }
        if !Self::is_exile_and_copy_snapshot(self)
            && self.contains_legacy_flat_signature(Self::is_exile_and_copy_snapshot)
        {
            return Err(
                "ExileTargetAndCopyUnlessAura cannot be nested inside a legacy effect wrapper"
                    .into(),
            );
        }
        if !Self::has_fixed_token_copy_exception(self)
            && self.contains_legacy_flat_signature(Self::has_fixed_token_copy_exception)
        {
            return Err(
                "CreateTokenCopies copy_exception cannot be nested inside a legacy effect wrapper"
                    .into(),
            );
        }
        Ok(())
    }

    pub(crate) fn contains_memory_jar_leaf(&self) -> bool {
        self.contains_legacy_flat_signature(|leaf| {
            matches!(leaf, Self::MemoryJarExileHands | Self::ReturnMemoryJarHands)
        })
    }

    pub(crate) fn contains_repeating_combat_observer_profile(&self) -> bool {
        self.contains_legacy_flat_signature(|leaf| match leaf {
            Self::CreateRepeatingDelayedTrigger { ability, .. } => !matches!(
                ability.trigger,
                TriggerCondition::WheneverCreatureDies { .. }
                    | TriggerCondition::WheneverPlayerCastsSpell { .. }
                    | TriggerCondition::AtBeginningOfCombat { .. }
                    | TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                        cardinality: CombatDamageTriggerCardinality::EachCreature,
                        ..
                    }
            ),
            Self::CreateWatchedCombatDamageDrawUntilNextTurn { .. } => true,
            _ => false,
        })
    }

    pub(crate) fn contains_chain_veil_permission(&self) -> bool {
        self.contains_legacy_flat_signature(|leaf| {
            matches!(leaf, Self::GrantChainVeilLoyaltyPermission)
        })
    }

    /// "Counter that spell", "copy that spell" and "becomes a copy of that spell" are read from a trigger's flat effect list.
    pub(crate) fn contains_flat_triggering_spell_instruction(&self) -> bool {
        self.contains_legacy_flat_signature(|leaf| {
            matches!(
                leaf,
                Self::CounterTriggeringSpell
                    | Self::CopyTriggeringSpell { .. }
                    | Self::BecomeCopy {
                        copied: CopiedObject::TriggeringSpell,
                        ..
                    }
            )
        })
    }

    pub(crate) fn contains_type_choice_sacrifice(&self) -> bool {
        self.contains_legacy_flat_signature(|leaf| {
            matches!(leaf, Self::ChoosePermanentsByTypeAndSacrificeRest { .. })
        })
    }

    /// The instructions whose counter choice parks the enclosing effect list.
    pub fn is_chosen_counter_addition(&self) -> bool {
        matches!(
            self,
            Self::AddOneCounterOfChosenKindToTarget | Self::PutUpToCountersOnSource { .. }
        )
    }

    pub(crate) fn contains_chosen_counter_add(&self) -> bool {
        self.contains_legacy_flat_signature(Self::is_chosen_counter_addition)
    }

    fn contains_phase_out(&self) -> bool {
        self.contains_legacy_flat_signature(|leaf| matches!(leaf, Self::PhaseOut { .. }))
    }

    fn contains_retired_flat_equipment_attachment(&self) -> bool {
        match self {
            Self::AttachEquipment {
                equipment: EffectSubject::Source,
                creature: EffectSubject::PreviousEffectObjects,
            } => true,
            Self::AttachEquipment {
                equipment: EffectSubject::PreviousEffectObject,
                creature: EffectSubject::Chosen(_),
            } => true,
            Self::AttachEquipment {
                equipment: EffectSubject::Source,
                creature: EffectSubject::PreviousEffectObject,
            } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_retired_flat_equipment_attachment()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::contains_retired_flat_equipment_attachment),
            Self::CreateReflexiveTrigger { ability, .. } => ability
                .effect
                .iter()
                .any(Self::contains_retired_flat_equipment_attachment),
            Self::GrantTriggeredAbility { ability, .. }
            | Self::CreateTriggeredEmblem { ability, .. }
            | Self::CreateDelayedTrigger { ability, .. } => ability
                .effect
                .iter()
                .any(Self::contains_retired_flat_equipment_attachment),
            Self::ApplyPermanentModifier {
                modifier: ResolvingPermanentModifier::GrantActivatedAbility(ability),
                ..
            } => ability
                .effect
                .iter()
                .any(Self::contains_retired_flat_equipment_attachment),
            _ => false,
        }
    }

    pub fn needs_target(&self) -> bool {
        !self.target_roles().is_empty()
    }

    /// Exhaustive semantic target contract for this effect. Every enum variant is named here so a
    /// new primitive cannot compile until it explicitly declares its target roles (or lack of
    /// them). Group cardinality and role binding are compiled by [`super::TargetSchema`].
    pub fn target_roles(&self) -> Vec<TargetRole<'_>> {
        if let Some((_, kind)) = self.targeted_mass_scope() {
            let mut roles: Vec<_> = mass_player_target(kind)
                .map(TargetRole::Filtered)
                .into_iter()
                .collect();
            // "Target player creates a token that's a copy of target creature" has both targets.
            if let Self::CreateTokenCopies {
                source: TokenCopySource::Chosen(copied),
                ..
            } = self
            {
                roles.push(TargetRole::Filtered(copied));
            }
            return roles;
        }
        match self {
            SpellEffectKind::Conditional { effect, .. }
            | SpellEffectKind::ConditionalCastCost { effect, .. } => effect.target_roles(),
            SpellEffectKind::AnimateSelf { .. } => Vec::new(),
            SpellEffectKind::Earthbend { .. } => {
                vec![TargetRole::Filtered(earthbend_target_filter())]
            }
            SpellEffectKind::ChaosWarp => vec![TargetRole::Filtered(chaos_warp_target_filter())],
            SpellEffectKind::DamageAll {
                and_target: Some(targeted),
                ..
            } => vec![TargetRole::Filtered(&targeted.target)],
            SpellEffectKind::ExchangeArtifactWithGraveyard => vec![
                TargetRole::Filtered(artifact_exchange_permanent_filter()),
                TargetRole::GraveyardCard(artifact_exchange_graveyard_filter()),
            ],
            SpellEffectKind::MoveCounter { from, to, .. } => match from {
                CounterMoveSource::Source => vec![TargetRole::Filtered(to)],
                CounterMoveSource::Chosen(from) => {
                    vec![TargetRole::Filtered(from), TargetRole::Filtered(to)]
                }
            },
            SpellEffectKind::AddOneCounterOfChosenKindToTarget => {
                vec![TargetRole::Filtered(chosen_counter_add_target_filter())]
            }
            SpellEffectKind::BecomeCopy {
                subject, copied, ..
            } => match subject {
                EffectSubject::Chosen(filter) => Some(TargetRole::Filtered(filter)),
                _ => None,
            }
            .into_iter()
            .chain(match copied {
                CopiedObject::Permanent(filter) => Some(TargetRole::Filtered(filter)),
                CopiedObject::GraveyardCard(filter) => Some(TargetRole::GraveyardCard(filter)),
                CopiedObject::LinkedExiledCard { .. }
                | CopiedObject::TriggerExiledCard { .. }
                | CopiedObject::TriggeringSpell => None,
            })
            .collect(),
            SpellEffectKind::ExilePermanents { subjects } => subjects
                .iter()
                .filter_map(|subject| match subject {
                    EffectSubject::Chosen(filter) => Some(TargetRole::Filtered(filter)),
                    _ => None,
                })
                .collect(),
            SpellEffectKind::CreatureDealsDamageEqualToPower { source, target, .. } => {
                vec![TargetRole::Filtered(source), TargetRole::Filtered(target)]
            }
            SpellEffectKind::DestroyTargets { targets } => {
                targets.iter().map(TargetRole::Filtered).collect()
            }
            SpellEffectKind::SetBasePowerToughness { target, .. } => {
                vec![TargetRole::Filtered(target)]
            }
            SpellEffectKind::Fight { first, second } => [first, second]
                .into_iter()
                .filter_map(|subject| match subject {
                    EffectSubject::Chosen(filter) => Some(TargetRole::Filtered(filter)),
                    EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject
                    | EffectSubject::PreviousEffectObject
                    | EffectSubject::PreviousEffectObjects
                    | EffectSubject::TargetAlias(_) => None,
                })
                .collect(),
            SpellEffectKind::AttachEquipment {
                equipment,
                creature,
            } => [equipment, creature]
                .into_iter()
                .filter_map(|subject| match subject {
                    EffectSubject::Chosen(filter) => Some(TargetRole::Filtered(filter)),
                    EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject
                    | EffectSubject::PreviousEffectObject
                    | EffectSubject::PreviousEffectObjects
                    | EffectSubject::TargetAlias(_) => None,
                })
                .collect(),
            SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { subjects } => subjects
                .iter()
                .filter_map(|subject| match subject {
                    EffectSubject::Chosen(filter) => Some(TargetRole::Filtered(filter)),
                    EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject
                    | EffectSubject::PreviousEffectObject
                    | EffectSubject::PreviousEffectObjects
                    | EffectSubject::TargetAlias(_) => None,
                })
                .collect(),
            SpellEffectKind::Destroy { subject }
            | SpellEffectKind::DestroyPreventingRegeneration { subject }
            | SpellEffectKind::Sacrifice { subject }
            | SpellEffectKind::PumpTarget { subject, .. }
            | SpellEffectKind::Tap { subject }
            | SpellEffectKind::Untap { subject }
            | SpellEffectKind::SetPrepared { subject, .. }
            | SpellEffectKind::SetSuspected { subject, .. }
            | SpellEffectKind::TurnFaceUp { subject }
            | SpellEffectKind::BecomeSaddled { subject }
            | SpellEffectKind::GrantKeywords { subject, .. }
            | SpellEffectKind::ApplyPermanentModifier { subject, .. }
            | SpellEffectKind::RemoveAllAbilities { subject, .. }
            | SpellEffectKind::GrantKeywordChoice { subject, .. }
            | SpellEffectKind::GrantProtection { subject, .. }
            | SpellEffectKind::GrantTriggeredAbility { subject, .. }
            | SpellEffectKind::AddTypes { subject, .. }
            | SpellEffectKind::ReturnToOwnersHand { subject }
            | SpellEffectKind::Exile { subject, .. }
            | SpellEffectKind::ExileTargetAndCopyUnlessAura { subject }
            | SpellEffectKind::PhaseOut { subject }
            | SpellEffectKind::ExileWithOwnerCastPermission { subject, .. }
            | SpellEffectKind::PutInOwnersLibrary { subject, .. }
            | SpellEffectKind::Regenerate { subject }
            | SpellEffectKind::PreventNextDamage { subject, .. }
            | SpellEffectKind::Explore { subject }
            | SpellEffectKind::Connive { subject, .. }
            | SpellEffectKind::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Subject(subject),
                ..
            }
            | SpellEffectKind::PutCounters { subject, .. }
            | SpellEffectKind::DistributeCounters { subject, .. }
            | SpellEffectKind::DoubleCounters { subject, .. }
            | SpellEffectKind::RemoveCounters { subject, .. }
            | SpellEffectKind::RemoveAllCounters { subject, .. }
            | SpellEffectKind::PutCounterSnapshot { subject, .. } => match subject {
                EffectSubject::Chosen(target) => vec![TargetRole::Filtered(target)],
                EffectSubject::Source
                | EffectSubject::AttachedObject
                | EffectSubject::TriggerObject
                | EffectSubject::PreviousEffectObject
                | EffectSubject::PreviousEffectObjects
                | EffectSubject::TargetAlias(_) => Vec::new(),
            },
            SpellEffectKind::CreateDelayedTrigger { subject, .. } => match subject {
                Some(EffectSubject::Chosen(target)) => vec![TargetRole::Filtered(target)],
                Some(
                    EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject
                    | EffectSubject::PreviousEffectObject
                    | EffectSubject::PreviousEffectObjects
                    | EffectSubject::TargetAlias(_),
                )
                | None => Vec::new(),
            },
            SpellEffectKind::CreateRepeatingDelayedTrigger { .. } => Vec::new(),
            SpellEffectKind::ExileIfWouldDieThisTurn {
                subject: ExileInsteadSubject::DealtDamageThisWay(_),
            } => Vec::new(),
            SpellEffectKind::ApplyCombatRestriction { scope, .. } => match scope {
                CombatRestrictionScope::Chosen(target) => vec![TargetRole::Filtered(target)],
                CombatRestrictionScope::Source
                | CombatRestrictionScope::Matching(_)
                | CombatRestrictionScope::CreatedTokens => Vec::new(),
            },
            SpellEffectKind::CreateTokenCopies {
                source: TokenCopySource::Chosen(target),
                ..
            } => vec![TargetRole::Filtered(target)],
            SpellEffectKind::DamageTarget { target, .. }
            | SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { target, .. }
            | SpellEffectKind::ExileIfWouldDieThisTurn {
                subject: ExileInsteadSubject::Target(target),
            }
            | SpellEffectKind::DamageTargets { target, .. }
            | SpellEffectKind::DestroyAttached { target, .. }
            | SpellEffectKind::TapOrUntap { target }
            | SpellEffectKind::SkipNextUntap { target }
            | SpellEffectKind::GainControl { target, .. }
            | SpellEffectKind::ExchangeControl { targets: target }
            | SpellEffectKind::TargetPlayerGainsLife { target, .. }
            | SpellEffectKind::TargetPlayerLosesLife { target, .. }
            | SpellEffectKind::TargetPlayerBlights { target, .. }
            | SpellEffectKind::PoisonTargetUpToNine { target }
            | SpellEffectKind::PutPoisonCountersOnTargetPlayer { target, .. }
            | SpellEffectKind::TargetPlayerDraws { target, .. }
            | SpellEffectKind::ExileCardsWithChosenName { target, .. }
            | SpellEffectKind::DrainTarget { target, .. }
            | SpellEffectKind::MillTargetPlayer { target, .. }
            | SpellEffectKind::ChooseHandCards { target, .. }
            | SpellEffectKind::ExileUntilSourceLeaves { target }
            | SpellEffectKind::AuraAttach { target }
            | SpellEffectKind::AttachSource { target }
            | SpellEffectKind::Equip { target }
            | SpellEffectKind::EquipPlaneswalker { target }
            | SpellEffectKind::TargetPlayerSacrifices { target, .. }
            | SpellEffectKind::PreventAllCombatDamageToTargetTurn { target }
            | SpellEffectKind::PreventAllCombatDamageByTargetTurn { target } => {
                vec![TargetRole::Filtered(target)]
            }
            SpellEffectKind::CounterTargetSpell { spell_filter, .. }
            | SpellEffectKind::ReturnTargetSpellToOwnersHand { spell_filter }
            | SpellEffectKind::CopyTargetSpell { spell_filter, .. } => {
                vec![TargetRole::StackSpell(spell_filter)]
            }
            SpellEffectKind::CounterTargetAbility => vec![TargetRole::StackAbility],
            SpellEffectKind::CounterTargetSpellOrAbility { spell_filter }
            | SpellEffectKind::CopyTargetSpellOrAbility { spell_filter } => {
                vec![TargetRole::StackSpellOrAbility(spell_filter)]
            }
            SpellEffectKind::ChangeTargetOfSpellOrAbility => {
                vec![TargetRole::StackObjectWithSingleTarget]
            }
            SpellEffectKind::PlayerGainsControl {
                player: ControlRecipient::Target(player),
                permanents,
            } => vec![
                TargetRole::Filtered(player),
                TargetRole::Filtered(permanents),
            ],
            SpellEffectKind::PlayerGainsControl {
                player: ControlRecipient::AnotherPlayerOfYourChoice,
                permanents,
            } => vec![TargetRole::Filtered(permanents)],
            SpellEffectKind::ExilePermanentsOrGraveyardCards {
                permanents,
                graveyard,
                ..
            } => vec![TargetRole::PermanentOrGraveyardCard(permanents, graveyard)],
            SpellEffectKind::MoveGraveyardCards { filter, .. }
            | SpellEffectKind::GrantGraveyardKeyword { filter, .. }
            | SpellEffectKind::CastTargetGraveyardCard { filter } => {
                vec![TargetRole::GraveyardCard(filter)]
            }
            SpellEffectKind::MoveExiledCards { filter, .. } => {
                vec![TargetRole::ExiledCard(filter)]
            }
            SpellEffectKind::ReturnLinkedExiledCards {
                producer_ability_id,
                linked_exile_id,
                filter,
                targeted: true,
                ..
            } => vec![TargetRole::LinkedExileCard {
                producer_ability_id,
                linked_exile_id,
                filter,
            }],
            SpellEffectKind::ChooseCohortPartition { chooser, .. } => match chooser {
                PlayerRecipient::TargetedPlayer { kind, .. } => mass_player_target(*kind)
                    .map(|target| vec![TargetRole::Filtered(target)])
                    .unwrap_or_default(),
                _ => Vec::new(),
            },
            SpellEffectKind::DamagePlayer { .. }
            | SpellEffectKind::SubjectDealsDamageEqualToPower { .. }
            | SpellEffectKind::CreateTokenCopies {
                source:
                    TokenCopySource::Source
                    | TokenCopySource::SourceCard
                    | TokenCopySource::TriggerObject
                    | TokenCopySource::PreviousEffectObject { .. }
                    | TokenCopySource::ExiledCards
                    | TokenCopySource::LinkedExile { .. },
                ..
            }
            | SpellEffectKind::CopyTriggeringSpell { .. }
            | SpellEffectKind::NextHandInstantOrSorceryGainsReboundThisTurn
            | SpellEffectKind::CastReboundedCard
            | SpellEffectKind::EstablishParadigm
            | SpellEffectKind::CastParadigmCopy
            | SpellEffectKind::GrantCapturedSpellRebound
            | SpellEffectKind::PutAbilitySourceOntoBattlefieldTappedAndAttacking
            | SpellEffectKind::PutAbilitySourceOntoBattlefield { .. }
            | SpellEffectKind::CreateStaticEmblem { .. }
            | SpellEffectKind::CreateTriggeredEmblem { .. }
            | SpellEffectKind::CastLegendarySpellFromHandGraveyardOrOwnedExile
            | SpellEffectKind::CastSpellFromEachOpponentGraveyard
            | SpellEffectKind::ExileTopUntilTotalManaValue { .. }
            | SpellEffectKind::CastAnyNumberOfExiledCards
            | SpellEffectKind::DamageAttackedPlayerOrPlaneswalker { .. }
            | SpellEffectKind::Draw { .. }
            | SpellEffectKind::MemoryJarExileHands
            | SpellEffectKind::ReturnMemoryJarHands
            | SpellEffectKind::GrantChainVeilLoyaltyPermission
            | SpellEffectKind::JoinForces
            | SpellEffectKind::ShuffleResolvingSpellIntoOwnersLibrary
            | SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries { .. }
            | SpellEffectKind::ExileResolvingSpell
            | SpellEffectKind::Discard { .. }
            | SpellEffectKind::EachOpponentMayDiscardOrLoseLife { .. }
            | SpellEffectKind::Blight { .. }
            | SpellEffectKind::CounterTriggeringStackObjectUnlessPays { .. }
            | SpellEffectKind::CounterTriggeringStackObject
            | SpellEffectKind::CounterTriggeringSpell
            | SpellEffectKind::TriggeringSpellEntersWithCounters { .. }
            | SpellEffectKind::CopyTriggeringActivatedAbility
            | SpellEffectKind::RevealCohort
            | SpellEffectKind::MoveCohortPartition { .. }
            | SpellEffectKind::ShuffleLibrary { .. }
            | SpellEffectKind::ShuffleHandAndGraveyardIntoLibrary { .. }
            | SpellEffectKind::ShuffleGraveyardIntoLibrary
            | SpellEffectKind::NoMaximumHandSizeForRestOfGame
            | SpellEffectKind::LoseGame
            | SpellEffectKind::ChoosePermanents { .. }
            | SpellEffectKind::ChooseProliferatedPermanents
            | SpellEffectKind::SelectHandCards { .. }
            | SpellEffectKind::PutSelectedHandCardsOnLibraryTop
            | SpellEffectKind::ChooseAndSacrifice { .. }
            | SpellEffectKind::DistributeCountersAmong { .. }
            | SpellEffectKind::ExileOwnersCardsWithSameName
            | SpellEffectKind::ChoosePermanentsByTypeAndSacrificeRest { .. }
            | SpellEffectKind::CreateReflexiveTrigger { .. }
            | SpellEffectKind::Scry { .. }
            | SpellEffectKind::EachOpponentMayScry { .. }
            | SpellEffectKind::LibraryPartition { .. }
            | SpellEffectKind::RevealTopCard { .. }
            | SpellEffectKind::RevealTopCardToHand
            | SpellEffectKind::RevealUntilArtifact
            | SpellEffectKind::RevealTopPutRandomOntoBattlefield { .. }
            | SpellEffectKind::ManifestDread
            | SpellEffectKind::LookChooseBattlefield { .. }
            | SpellEffectKind::LookTopCardMayMove { .. }
            | SpellEffectKind::Hideaway { .. }
            | SpellEffectKind::PutPermanentFromHand { .. }
            | SpellEffectKind::LookChooseToHand { .. }
            | SpellEffectKind::LookChooseOneToHandRestToGraveyard { .. }
            | SpellEffectKind::TapAll { .. }
            | SpellEffectKind::TapChosenPermanents
            | SpellEffectKind::CloakChosenPermanents
            | SpellEffectKind::LookAtFaceDownCreaturesThisTurn
            | SpellEffectKind::UntapAll { .. }
            | SpellEffectKind::RemoveAllFromCombat { .. }
            | SpellEffectKind::ClearSuspectedAll { .. }
            | SpellEffectKind::UntapChosenPermanents
            | SpellEffectKind::PumpAll { .. }
            | SpellEffectKind::DoublePowerToughnessAll { .. }
            | SpellEffectKind::PutCountersAll { .. }
            | SpellEffectKind::PutCountersAllPlaneswalkers { .. }
            | SpellEffectKind::PutCountersOnCreaturesAndOtherPlaneswalkers
            | SpellEffectKind::Proliferate
            | SpellEffectKind::DoubleYourCounters
            | SpellEffectKind::GrantKeywordsAll { .. }
            | SpellEffectKind::RemoveAbilitiesAll { .. }
            | SpellEffectKind::ReturnTriggeredCard { .. }
            | SpellEffectKind::ExileSourceThenReturnTransformed { .. }
            | SpellEffectKind::ReturnCraftedSource
            | SpellEffectKind::SacrificeObservedObjects
            | SpellEffectKind::ExileObservedObjects
            | SpellEffectKind::PhaseOutObservedObjects
            | SpellEffectKind::ExileWarpedObject
            | SpellEffectKind::ReturnCardsExiledWithSourceToHand
            | SpellEffectKind::ReturnLinkedExiledCards { .. }
            | SpellEffectKind::ReturnOtherLinkedExiledCards { .. }
            | SpellEffectKind::ReturnExiledCohortToOwnersBattlefield { .. }
            | SpellEffectKind::ReturnAllGraveyardPermanents { .. }
            | SpellEffectKind::ReturnAllGraveyardPermanentsWithManaValueX { .. }
            | SpellEffectKind::ReturnDifferentNamedPermanentsFromGraveyard
            | SpellEffectKind::ChooseCard { .. }
            | SpellEffectKind::PutMilledCardsIntoHand { .. }
            | SpellEffectKind::ChooseLinkedExiledCard { .. }
            | SpellEffectKind::PlayLinkedExiledCard { .. }
            | SpellEffectKind::CastLinkedExiledCard { .. }
            | SpellEffectKind::GrantKeywordsAllPermanents { .. }
            | SpellEffectKind::ProtectAllPermanentsYouControlWithCounters
            | SpellEffectKind::GainLife { .. }
            | SpellEffectKind::LoseLife { .. }
            | SpellEffectKind::EachOpponentLosesLifeYouGainEqual { .. }
            | SpellEffectKind::ExileTopWithPlayPermission { .. }
            | SpellEffectKind::Discover { .. }
            | SpellEffectKind::Cascade { .. }
            | SpellEffectKind::CastExiledSearchCardOrPutInHand { .. }
            | SpellEffectKind::Mill { .. }
            | SpellEffectKind::WinGameIf { .. }
            | SpellEffectKind::ThassaOracle
            | SpellEffectKind::BoompileFlipCoinAndDestroyNonlands
            | SpellEffectKind::DestroyAll { .. }
            | SpellEffectKind::ExileAll { .. }
            | SpellEffectKind::SacrificeAll { .. }
            | SpellEffectKind::ReturnAllToOwnersHand { .. }
            | SpellEffectKind::ReturnExiledCohort { .. }
            | SpellEffectKind::DamageAll { .. }
            | SpellEffectKind::CreateTokens { .. }
            | SpellEffectKind::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Each(_),
                ..
            }
            | SpellEffectKind::Investigate { .. }
            | SpellEffectKind::GiveGift { .. }
            | SpellEffectKind::IncreaseSpeed { .. }
            | SpellEffectKind::CreateTokenBatch { .. }
            | SpellEffectKind::Amass { .. }
            | SpellEffectKind::Populate
            | SpellEffectKind::CreateAttackingTokens { .. }
            | SpellEffectKind::ProduceMana { .. }
            | SpellEffectKind::ProduceManaFromOpponentLands { .. }
            | SpellEffectKind::ProduceManaForEach { .. }
            | SpellEffectKind::ProduceManaOfChosenColor { .. }
            | SpellEffectKind::ProduceManaForEachColorAmong { .. }
            | SpellEffectKind::ProduceSplitManaFromRemovedStorageCounters { .. }
            | SpellEffectKind::AddMana { .. }
            | SpellEffectKind::Firebending { .. }
            | SpellEffectKind::AddChosenMana { .. }
            | SpellEffectKind::GiveControlOfSourceToAttackingPlayer
            | SpellEffectKind::MayBehold { .. }
            | SpellEffectKind::SearchLibrary { .. }
            | SpellEffectKind::SetSourceBasePower { .. }
            | SpellEffectKind::SetClassLevel { .. }
            | SpellEffectKind::SolveCase
            | SpellEffectKind::PreventAllCombatDamageTurn
            | SpellEffectKind::DamageCantBePreventedThisTurn
            | SpellEffectKind::ChangeSourceFace { .. }
            | SpellEffectKind::CastMadness { .. }
            | SpellEffectKind::SiegeDefeat
            | SpellEffectKind::ExileGraveyards { .. }
            | SpellEffectKind::ExileRandomGraveyardCard
            | SpellEffectKind::AllowPlayingExiledCards { .. }
            | SpellEffectKind::TakeExtraTurns { .. }
            | SpellEffectKind::ExtraLandPlaysThisTurn { .. }
            | SpellEffectKind::GainPlayerHexproofThisTurn
            | SpellEffectKind::ProhibitSpellCastsThisTurn(_)
            | SpellEffectKind::EndTheTurn
            | SpellEffectKind::AdditionalCombatPhase { .. }
            | SpellEffectKind::PutUpToCountersOnSource { .. }
            | SpellEffectKind::None => Vec::new(),
        }
    }

    pub fn target_filters(&self) -> Vec<&ObjectFilter> {
        self.target_roles()
            .into_iter()
            .filter_map(|role| match role {
                TargetRole::Filtered(filter) | TargetRole::PermanentOrGraveyardCard(filter, _) => {
                    Some(filter)
                }
                TargetRole::CreaturePermanent
                | TargetRole::StackSpell(_)
                | TargetRole::StackAbility
                | TargetRole::StackSpellOrAbility(_)
                | TargetRole::StackObjectWithSingleTarget
                | TargetRole::GraveyardCard(_)
                | TargetRole::ExiledCard(_)
                | TargetRole::LinkedExileCard { .. } => None,
            })
            .collect()
    }

    /// True if this effect selects an *object* target (not a player). Used by the effect-list
    /// validation below to decide whether a `LifeAmount::TargetManaValue` has something to read.
    fn targets_an_object(&self) -> bool {
        self.target_roles()
            .into_iter()
            .any(TargetRole::targets_an_object)
    }

    /// CR 605.3b: the `ProduceMana` family is output only a mana ability's immediate resolution
    /// adds. Stack resolution never executes it, so a spell or stack ability uses
    /// [`AddMana`](Self::AddMana) (Dark Ritual, the Odyssey Eggs). This walks the wrappers that
    /// execute inside the same ability; nested abilities validate their own classification.
    pub(crate) fn contains_mana_ability_output(&self) -> bool {
        match self {
            Self::ProduceMana { .. }
            | Self::ProduceManaFromOpponentLands { .. }
            | Self::ProduceManaForEach { .. }
            | Self::ProduceManaOfChosenColor { .. }
            | Self::ProduceManaForEachColorAmong { .. }
            | Self::ProduceSplitManaFromRemovedStorageCounters { .. } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_mana_ability_output()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::contains_mana_ability_output)
            }
            _ => false,
        }
    }

    /// Detect this mana effect anywhere in an effect tree so ability validation can enforce its
    /// single supported top-level shape instead of accepting a nested no-op.
    pub(crate) fn contains_count_scaled_mana(&self) -> bool {
        match self {
            Self::ProduceManaForEach { .. } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_count_scaled_mana()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::contains_count_scaled_mana)
            }
            _ => false,
        }
    }

    /// Detect this dynamic source through effect wrappers so it remains restricted to the one
    /// activated-ability contract that resolves it outside the stack.
    pub(crate) fn contains_opponent_land_mana_output(&self) -> bool {
        match self {
            Self::ProduceManaFromOpponentLands { .. } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_opponent_land_mana_output()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::contains_opponent_land_mana_output),
            Self::CreateReflexiveTrigger { ability, .. } => ability
                .effect
                .iter()
                .any(Self::contains_opponent_land_mana_output),
            Self::GrantTriggeredAbility { ability, .. }
            | Self::CreateDelayedTrigger { ability, .. } => {
                ability
                    .effect
                    .iter()
                    .any(Self::contains_opponent_land_mana_output)
                    || ability
                        .modal
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects)
                        .any(Self::contains_opponent_land_mana_output)
            }
            _ => false,
        }
    }

    /// The cohort exile is an internal delayed-trigger consumer. Only the exact approved
    /// PreviousEffectObjects delayed-trigger wrapper may contain it; arbitrary direct or nested
    /// uses would have no cohort identity to consume.
    pub(crate) fn contains_unscoped_exile_observed_objects(&self) -> bool {
        match self {
            Self::ExileObservedObjects => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_unscoped_exile_observed_objects()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::contains_unscoped_exile_observed_objects),
            // The CreateDelayedTrigger validator owns validation of its nested ability, including
            // the one approved cohort consumer. Do not walk into that nested ability here.
            Self::CreateDelayedTrigger { .. } => false,
            Self::GrantTriggeredAbility { ability, .. } => {
                ability
                    .effect
                    .iter()
                    .any(Self::contains_unscoped_exile_observed_objects)
                    || ability
                        .modal
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects)
                        .any(Self::contains_unscoped_exile_observed_objects)
            }
            Self::CreateReflexiveTrigger { ability, .. } => ability
                .effect
                .iter()
                .any(Self::contains_unscoped_exile_observed_objects),
            _ => false,
        }
    }

    pub(crate) fn contains_unscoped_phase_out_observed_objects(&self) -> bool {
        if matches!(self, Self::CreateDelayedTrigger { .. }) {
            return false;
        }
        self.contains_legacy_flat_signature(|leaf| matches!(leaf, Self::PhaseOutObservedObjects))
    }

    pub(crate) fn is_delayed_planeswalker_phase_out(&self) -> bool {
        matches!(self, Self::CreateDelayedTrigger {
            subject: Some(EffectSubject::Chosen(filter)), affected_player: None, ability,
        } if filter.as_ref() == &ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            permanent_types: vec![PermanentTypeFilter::Planeswalker],
            excluded_objects: vec![super::TargetObjectExclusion::Source],
            ..ObjectFilter::default()
        } && ability.is_delayed_phase_out_child())
    }

    pub(crate) fn contains_delayed_planeswalker_phase_out(&self) -> bool {
        self.contains_legacy_flat_signature(Self::is_delayed_planeswalker_phase_out)
    }

    /// Detect the storage-land split-mana effect anywhere in an effect tree so ability-shape
    /// validation can reject nested appearances that would otherwise never execute.
    pub(crate) fn contains_storage_counter_split_mana(&self) -> bool {
        match self {
            Self::ProduceSplitManaFromRemovedStorageCounters { .. } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_storage_counter_split_mana()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::contains_storage_counter_split_mana),
            Self::CreateReflexiveTrigger { ability, .. } => ability
                .effect
                .iter()
                .any(Self::contains_storage_counter_split_mana),
            Self::GrantTriggeredAbility { ability, .. }
            | Self::CreateDelayedTrigger { ability, .. } => {
                ability
                    .effect
                    .iter()
                    .any(Self::contains_storage_counter_split_mana)
                    || ability
                        .modal
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects)
                        .any(Self::contains_storage_counter_split_mana)
            }
            _ => false,
        }
    }

    /// Whether this direct effect tree can add mana to a pool when it resolves. Triggered
    /// abilities with mana-activation tap conditions need CR 605.1b/605.4a immediate handling,
    /// including when the output is nested under a supported choice or condition.
    pub(crate) fn could_add_mana_to_pool(&self) -> bool {
        match self {
            Self::AddMana { .. }
            | Self::Firebending { .. }
            | Self::AddChosenMana { .. }
            | Self::ProduceMana { .. }
            | Self::ProduceManaFromOpponentLands { .. }
            | Self::ProduceManaForEach { .. }
            | Self::ProduceManaOfChosenColor { .. }
            | Self::ProduceManaForEachColorAmong { .. }
            | Self::ProduceSplitManaFromRemovedStorageCounters { .. } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.could_add_mana_to_pool()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld.iter().any(Self::could_add_mana_to_pool),
            _ => false,
        }
    }

    /// Face-local references share the existing amount and branch consumers. Nested branches
    /// retain the spell's context; created/granted abilities validate independently as abilities.
    pub(crate) fn validate_cast_snapshot_references(&self, count: usize) -> Result<(), String> {
        for amount in self.amounts() {
            amount.validate_cast_snapshot_references(count)?;
        }
        match self {
            Self::Conditional { condition, effect } => {
                condition.validate_cast_snapshot_reference(count)?;
                effect.validate_cast_snapshot_references(count)?;
            }
            Self::ConditionalCastCost { effect, .. } => {
                effect.validate_cast_snapshot_references(count)?;
            }
            Self::SearchLibrary {
                conditional_destination: Some(conditional),
                ..
            } => {
                conditional
                    .condition
                    .validate_cast_snapshot_reference(count)?;
            }
            Self::ProduceMana {
                conditional: Some(conditional),
                ..
            } => {
                conditional.condition.validate_live()?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn is_memory_jar_delayed(ability: &TriggeredAbilityDef) -> bool {
        ability.trigger == TriggerCondition::AtBeginningOfNextEndStep
            && ability.program.is_none()
            && ability.modal.is_none()
            && ability.targeting.is_none()
            && !ability.may
            && ability.intervening_if.is_none()
            && ability.while_condition.is_none()
            && !ability.triggers_only_once
            && ability.max_triggers_per_turn.is_none()
            && !ability.once_each_turn_action
            && matches!(
                ability.effect.as_slice(),
                [
                    Self::Discard {
                        who: PlayerRecipient::EachPlayer,
                        quantity: DiscardQuantity::All
                    },
                    Self::ReturnMemoryJarHands
                ]
            )
    }

    /// Startup validation for a whole effect list (one face's `spell_effect`, or one mode's
    /// effects). Rules that depend on *sibling* effects live here; per-effect rules live in
    /// [`SpellEffectKind::validate`], which the caller runs too.
    pub fn validate_list(effects: &[SpellEffectKind]) -> Result<(), String> {
        if effects
            .iter()
            .any(Self::contains_performed_action_reference)
        {
            return Err(
                "PerformedAction results require a reflexive ability that a Program creates with when: Performed"
                    .into(),
            );
        }
        Self::validate_list_shape(effects)
    }

    /// [`Self::validate_list`] for a reflexive ability, which may read the action it was created
    /// by. The Program that creates it checks each read against the receipt it consumes.
    pub(crate) fn validate_reflexive_list(effects: &[SpellEffectKind]) -> Result<(), String> {
        for effect in effects {
            // A division is announced with its targets, before the ability resolves (CR 601.2d).
            if matches!(effect, Self::DamageTargets { .. })
                && !effect.performed_action_amounts().is_empty()
            {
                return Err("a divided damage amount cannot read a PerformedAction result".into());
            }
            // An ability this one creates resolves on its own, without this ability's receipt.
            if effect.contains_performed_action_reference()
                && effect.performed_action_amounts().is_empty()
            {
                return Err(
                    "an ability created by a reflexive ability cannot read its PerformedAction result"
                        .into(),
                );
            }
        }
        Self::validate_list_shape(effects)
    }

    fn validate_list_shape(effects: &[SpellEffectKind]) -> Result<(), String> {
        // A flat list records no typed discard result, so the gate would never open.
        if effects.iter().any(|effect| {
            effect.contains_legacy_flat_signature(|leaf| {
                matches!(
                    leaf,
                    Self::CreateReflexiveTrigger {
                        when: Some(ResolutionReceiptCondition::DiscardedCard { .. }),
                        ..
                    }
                )
            })
        }) {
            return Err(
                "CreateReflexiveTrigger(when: DiscardedCard) requires a Program that binds its discard"
                    .into(),
            );
        }
        // CR 104.3e: a player who has lost follows no further instruction.
        if effects
            .split_last()
            .is_some_and(|(_, earlier)| earlier.contains(&Self::LoseGame))
        {
            return Err("LoseGame must be the last instruction of its list".into());
        }
        if effects
            .iter()
            .any(Self::contains_delayed_planeswalker_phase_out)
            && (effects.len() != 1 || !effects[0].is_delayed_planeswalker_phase_out())
        {
            return Err(
                "delayed planeswalker phasing requires its sole direct scheduling effect".into(),
            );
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_engine_created_rebound_cast)
        {
            return Err(
                "CastReboundedCard is reserved for an engine-created delayed Rebound trigger"
                    .into(),
            );
        }
        if effects.iter().any(|effect| {
            matches!(
                effect,
                Self::RevealTopCardToHand
                    | Self::LoseLife {
                        amount: LifeAmount::RevealedCardManaValue,
                        ..
                    }
            )
        }) {
            return Err(
                "RevealTopCardToHand and LoseLife(RevealedCardManaValue) require an ability CardProgram"
                    .into(),
            );
        }
        for effect in effects {
            effect.validate_direct_capability_nesting()?;
        }
        for (index, effect) in effects.iter().enumerate() {
            let exiles_found_card = |effect: &Self| {
                matches!(
                    effect,
                    Self::SearchLibrary {
                        destination: SearchDestination::ExileFaceDown,
                        ..
                    }
                )
            };
            let casts_found_card =
                |effect: &Self| matches!(effect, Self::CastExiledSearchCardOrPutInHand { .. });
            if (exiles_found_card(effect) && !effects.get(index + 1).is_some_and(casts_found_card))
                || (casts_found_card(effect)
                    && !index
                        .checked_sub(1)
                        .is_some_and(|previous| exiles_found_card(&effects[previous])))
            {
                return Err(
                    "a face-down exile search and CastExiledSearchCardOrPutInHand require each other, in that order"
                        .into(),
                );
            }
        }
        if effects.iter().any(Self::contains_chain_veil_permission)
            && effects != [Self::GrantChainVeilLoyaltyPermission]
        {
            return Err("Chain Veil permission requires one direct flat effect".into());
        }
        let jar_parent = matches!(
            effects,
            [
                Self::MemoryJarExileHands,
                Self::Draw { who: PlayerRecipient::EachPlayer, count: Amount::Fixed(7) },
                Self::CreateDelayedTrigger { subject: None, affected_player: None, ability }
            ] if Self::is_memory_jar_delayed(ability)
        );
        let jar_child = matches!(
            effects,
            [
                Self::Discard {
                    who: PlayerRecipient::EachPlayer,
                    quantity: DiscardQuantity::All
                },
                Self::ReturnMemoryJarHands
            ]
        );
        if effects.iter().any(|effect| {
            effect.contains_legacy_flat_signature(|leaf| {
                matches!(leaf, Self::MemoryJarExileHands | Self::ReturnMemoryJarHands)
            })
        }) && !(jar_parent || jar_child)
        {
            return Err(
                "Memory Jar hand cohorts require their exact parent and delayed-child sequences"
                    .into(),
            );
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_retired_flat_equipment_attachment)
        {
            return Err("retired flat AttachEquipment shapes require an authored Program".into());
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_legacy_ward_payment)
        {
            return Err(
                "CounterTriggeringStackObjectUnlessPays in a legacy effect list requires an authored Program"
                    .into(),
            );
        }
        if effects.iter().any(|effect| {
            effect.contains_legacy_flat_signature(|leaf| {
                matches!(leaf, SpellEffectKind::CopyTriggeringActivatedAbility)
            })
        }) {
            return Err(
                "CopyTriggeringActivatedAbility requires an authored trigger Program".into(),
            );
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_legacy_previous_effect_reference)
        {
            return Err("PreviousEffect references require an authored Program".into());
        }
        if effects.iter().any(|effect| {
            effect.contains_legacy_flat_signature(|leaf| {
                matches!(leaf, SpellEffectKind::MayBehold { .. })
            })
        }) {
            return Err("resolution MayBehold requires an authored Program".into());
        }
        if effects.iter().any(|effect| {
            effect.contains_legacy_flat_signature(|leaf| {
                matches!(leaf, SpellEffectKind::ReturnOtherLinkedExiledCards { .. })
            })
        }) {
            return Err("ReturnOtherLinkedExiledCards requires an authored Program input".into());
        }
        if effects.iter().any(|effect| {
            effect.contains_legacy_flat_signature(|leaf| {
                matches!(
                    leaf,
                    SpellEffectKind::UntapChosenPermanents | SpellEffectKind::CloakChosenPermanents
                )
            })
        }) {
            return Err("chosen permanents require an authored Program input".into());
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_program_input_player)
        {
            return Err("ProgramInputPlayer requires an explicit typed Program input".into());
        }
        if effects.iter().any(|effect| {
            effect.contains_legacy_flat_signature(|leaf| {
                leaf.player_recipients()
                    .iter()
                    .any(|who| matches!(who, PlayerRecipient::ProgramInputPlayers(_)))
            })
        }) {
            return Err("ProgramInputPlayers requires an explicit typed Program input".into());
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_flat_gain_life_target_group_recipient)
        {
            return Err(
                "GainLife ControllerOfTargetGroup requires its validated typed spell Program"
                    .into(),
            );
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_program_input_count)
        {
            return Err("ProgramInputCount requires a direct typed Program input".into());
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_legacy_flat_trigger_group_choice)
        {
            return Err("a choice among trigger objects requires an authored Program".into());
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_legacy_flat_owner_library_placement)
        {
            return Err(
                "legacy PutInOwnersLibrary effect-list entries require an authored Program".into(),
            );
        }
        if effects
            .iter()
            .any(SpellEffectKind::contains_legacy_flat_owner_library_shuffle)
        {
            return Err(
                "ShufflePermanentsIntoOwnersLibraries effect-list entries require an authored Program"
                    .into(),
            );
        }
        // "From among them" is what the instruction right before it exiled.
        if effects.iter().enumerate().any(|(index, effect)| {
            effect.contains_legacy_flat_signature(|leaf| {
                matches!(leaf, SpellEffectKind::CastAnyNumberOfExiledCards)
            }) && !(matches!(effect, SpellEffectKind::CastAnyNumberOfExiledCards)
                && index.checked_sub(1).is_some_and(|previous| {
                    matches!(
                        effects[previous],
                        SpellEffectKind::ExileTopUntilTotalManaValue { .. }
                    )
                }))
        }) {
            return Err(
                "CastAnyNumberOfExiledCards requires ExileTopUntilTotalManaValue right before it"
                    .into(),
            );
        }
        // "For each 1 damage prevented this way" names the shield the instruction right before the
        // delayed trigger created.
        if effects.iter().enumerate().any(|(index, effect)| {
            effect.contains_legacy_flat_signature(Self::schedules_damage_prevented_reader)
                && !(effect.schedules_damage_prevented_reader()
                    && index.checked_sub(1).is_some_and(|previous| {
                        matches!(effects[previous], SpellEffectKind::PreventNextDamage { .. })
                    }))
        }) {
            return Err("DamagePreventedThisWay requires PreventNextDamage right before its delayed trigger".into());
        }
        // "At the beginning of that combat" names the phase the instruction right before it added,
        // and "each of those creatures" the ones the instruction before removed from combat.
        for (index, effect) in effects.iter().enumerate() {
            let previous = index.checked_sub(1).map(|previous| &effects[previous]);
            if effect.contains_legacy_flat_signature(Self::watches_added_combat)
                && !(effect.watches_added_combat()
                    && matches!(
                        previous,
                        Some(SpellEffectKind::AdditionalCombatPhase { count: 1, .. })
                    ))
            {
                return Err(
                    "AtBeginningOfThatCombat requires one AdditionalCombatPhase right before it"
                        .into(),
                );
            }
            if effect.contains_legacy_flat_signature(Self::compels_removed_attackers)
                && !(effect.compels_removed_attackers()
                    && matches!(previous, Some(SpellEffectKind::RemoveAllFromCombat { .. })))
            {
                return Err(
                    "compels_removed_attackers requires RemoveAllFromCombat right before it".into(),
                );
            }
        }
        // "For each one they gained control of this way" reads the instruction right before it.
        if effects.iter().enumerate().any(|(index, effect)| {
            effect.amounts().any(|amount| {
                matches!(
                    amount,
                    Amount::Count(CountExpression::PermanentsGainedThisWay)
                )
            }) && !index.checked_sub(1).is_some_and(|previous| {
                matches!(
                    effects[previous],
                    SpellEffectKind::PlayerGainsControl { .. }
                )
            })
        }) {
            return Err(
                "PermanentsGainedThisWay requires PlayerGainsControl right before it".into(),
            );
        }
        // `TargetManaValue` reads the mana value of the spell's target, so the list must contain
        // an effect that declares an object target (Reanimate: `MoveGraveyardCards`). Without
        // one there is nothing to read and the amount would silently resolve to 0.
        if effects.iter().any(|e| {
            matches!(
                e,
                SpellEffectKind::LoseLife {
                    amount: LifeAmount::TargetManaValue,
                    ..
                }
            )
        }) && !effects.iter().any(|e| e.targets_an_object())
        {
            return Err(
                "LoseLife(amount: TargetManaValue) requires an object-targeting effect in the \
                 same effect list to read the mana value from"
                    .into(),
            );
        }

        for effect in effects {
            if matches!(
                effect,
                SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries { .. }
            ) {
                return Err(
                    "ShuffleNonlandPermanentsIntoOwnersLibraries requires an authored Program"
                        .into(),
                );
            }
        }
        Ok(())
    }

    /// Startup validation: reject effect/filter combinations the engine cannot honor.
    /// Returns `Err` with a human-readable reason; called from the card registry loader.
    /// `context` distinguishes spells from abilities so source-bound subjects are
    /// rejected where they make no sense.
    pub fn validate(&self, context: EffectContext) -> Result<(), String> {
        if matches!(self, Self::PoisonTargetUpToNine { .. }) {
            return Err("PoisonTargetUpToNine requires a direct nonmodal activated ability".into());
        }
        if self.contains_engine_created_rebound_cast() {
            return Err(
                "CastReboundedCard is reserved for an engine-created delayed Rebound trigger"
                    .into(),
            );
        }
        if self.contains_captured_spell_rebound_grant()
            && !matches!(self, Self::GrantCapturedSpellRebound)
        {
            return Err("GrantCapturedSpellRebound must be a flat triggered ability effect".into());
        }
        if matches!(self, Self::EquipPlaneswalker { .. }) {
            return Err(
                "EquipPlaneswalker is supported only as a direct activated ability effect".into(),
            );
        }
        self.validate_inner(context, false, context == EffectContext::Ability)
    }

    /// The distribution itself. Its owner is checked by [`Self::validate_distribution_owner`].
    pub(crate) fn validate_counter_distribution(&self) -> Result<(), String> {
        let Self::DistributeCounters {
            counter,
            count,
            subject,
        } = self
        else {
            return Err("expected a counter distribution".into());
        };
        counter.validate()?;
        let EffectSubject::Chosen(target) = subject else {
            return Err("counter distribution requires chosen creature targets".into());
        };
        target.validate_target_constraints()?;
        if *count == 0 || target.kind != super::TargetKind::Creature {
            return Err(
                "counter distribution requires a positive fixed count and creature targets".into(),
            );
        }
        Ok(())
    }

    /// Validate a direct item of a spell's effect list or of one of its modes, where a division
    /// can be announced (CR 601.2d). Its list also needs [`Self::validate_distribution_owner`].
    pub(crate) fn validate_direct_spell_effect(&self) -> Result<(), String> {
        if matches!(self, Self::DistributeCounters { .. }) {
            self.validate_counter_distribution()
        } else {
            self.validate(EffectContext::Spell)
        }
    }

    /// CR 601.2d / 603.3d: a division is announced with the targets, so one effect list owns at
    /// most one, and every chosen target must be able to receive at least one counter.
    pub(crate) fn validate_distribution_owner(
        effects: &[Self],
        targeting: Option<&super::TargetingDef>,
        supported_owner: bool,
    ) -> Result<(), String> {
        let mut distributions =
            effects
                .iter()
                .enumerate()
                .filter_map(|(index, effect)| match effect {
                    Self::DistributeCounters { count, .. } => Some((index, *count)),
                    _ => None,
                });
        let Some((index, count)) = distributions.next() else {
            return Ok(());
        };
        if !supported_owner
            || distributions.next().is_some()
            || targeting.is_some_and(super::TargetingDef::requires_opponent_choice)
        {
            return Err("counter distribution requires one instant or sorcery spell, spell mode, or direct nonmodal battlefield activated or triggered ability with controller-chosen targets".into());
        }
        let schema = super::TargetSchema::compile(effects, targeting)?;
        if schema.groups.iter().any(|group| {
            group.max > count
                && group
                    .bindings
                    .iter()
                    .any(|binding| binding.effect_index == index)
        }) {
            return Err("counter distribution cannot have more targets than counters".into());
        }
        Ok(())
    }

    /// Admission used only for a direct effect item in a nonmodal activated legacy effect list.
    pub(crate) fn validate_direct_activated_legacy_effect(&self) -> Result<(), String> {
        if matches!(self, Self::DistributeCounters { .. }) {
            return self.validate_counter_distribution();
        }
        if let Self::PoisonTargetUpToNine { target } = self {
            target.validate_target_constraints()?;
            return if target.is_player() {
                Ok(())
            } else {
                Err("PoisonTargetUpToNine requires a player target".into())
            };
        }
        if let Self::EquipPlaneswalker { target } = self {
            let expected = ObjectFilter {
                kind: super::TargetKind::AnyPermanent,
                controller: super::TargetController::You,
                permanent_types: vec![super::PermanentTypeFilter::Planeswalker],
                ..ObjectFilter::default()
            };
            return if target == &expected {
                Ok(())
            } else {
                Err("EquipPlaneswalker requires exactly an AnyPermanent target you control with only the Planeswalker type restriction".into())
            };
        }
        if let Self::Conditional {
            condition: super::GameCondition::AbilityResolvedThisTurn { times },
            effect,
        } = self
        {
            if *times == 0 {
                return Err("an ability resolution count must be positive".into());
            }
            return Self::validate_conditional_instruction(effect, EffectContext::Ability);
        }
        self.validate_inner(EffectContext::Ability, false, true)
    }

    pub(crate) fn validate_choose_card(&self) -> Result<(), String> {
        let Self::ChooseCard {
            source,
            filter,
            destination,
            count,
            max_total_mana_value,
            chooser,
            linked_exile_id,
            optional: _,
        } = self
        else {
            return Ok(());
        };
        let whole_graveyard = *source == ChooseCardSource::WholeCurrentGraveyard;
        match chooser {
            PlayerRecipient::Controller => {}
            PlayerRecipient::TargetedPlayer {
                kind: TargetKind::OpponentPlayer,
                ..
            } if whole_graveyard && *destination == GraveyardDestination::Exile => {}
            _ => {
                return Err(
                    "ChooseCard.chooser must be Controller, or a targeted opponent exiling a card from their own whole graveyard"
                        .into(),
                )
            }
        }
        if let Some(link) = linked_exile_id {
            link.validate()?;
            if *destination != GraveyardDestination::Exile || *count != 1 {
                return Err("ChooseCard.linked_exile_id requires exiling exactly one card".into());
            }
        }
        if *count == 0 {
            return Err("ChooseCard requires a positive count".into());
        }
        if max_total_mana_value.is_some() && (*count > 2 || !whole_graveyard) {
            return Err(
                "ChooseCard.max_total_mana_value supports at most two cards from the whole graveyard"
                    .into(),
            );
        }
        if *count > 1
            && !whole_graveyard
            && matches!(destination, GraveyardDestination::Battlefield { .. })
        {
            return Err(
                "several cards enter the battlefield together only from one graveyard".into(),
            );
        }
        // "a card" restricts nothing.
        if *filter == ZoneCardFilter::default() {
            return Ok(());
        }
        filter.validate()
    }

    /// Validation entry used only after an activated modal owner has established that this is a
    /// direct legacy mode effect. Nested effects still go through ordinary `validate` calls.
    pub(crate) fn validate_activated_modal_mode_effect(&self) -> Result<(), String> {
        self.validate_capability_frame("activated modal ability frames")?;
        match self {
            Self::DoubleYourCounters => Ok(()),
            Self::AddOneCounterOfChosenKindToTarget => Err(
                "AddOneCounterOfChosenKindToTarget is not admitted in an activated modal mode"
                    .into(),
            ),
            _ => self.validate(EffectContext::Ability),
        }
    }

    pub fn typed_resultful_battlefield_search_result_type(&self) -> Option<ResultType> {
        let Self::SearchLibrary {
            who,
            optional,
            count,
            filter,
            selection_constraint,
            slots,
            zones,
            destination,
            conditional_destination,
            selection_bounds,
            ..
        } = self
        else {
            return None;
        };

        let bounds = selection_bounds.as_ref()?;
        let (first_count, second_count) = match count {
            Amount::CastCost(conditional) => (conditional.if_selected, Some(conditional.otherwise)),
            Amount::Fixed(count) => (*count, None),
            _ => return None,
        };
        if first_count == 0 || bounds.min > bounds.max || bounds.min > first_count.min(bounds.max) {
            return None;
        }
        let first_effective_max = first_count.min(bounds.max);
        let effective_max = if let Some(second_count) = second_count {
            let second_effective_max = second_count.min(bounds.max);
            if second_count == 0 || bounds.min > second_effective_max {
                return None;
            }
            first_effective_max.max(second_effective_max)
        } else {
            first_effective_max
        };

        if *who != PlayerRecipient::Controller
            || *optional
            || !filter
                .as_ref()
                .is_some_and(ZoneCardFilter::proves_permanent_cards)
            || selection_constraint.is_some()
            || !slots.is_empty()
            || *zones != SearchZoneSelection::Fixed(vec![CardSearchZone::Library])
            || !matches!(destination, SearchDestination::Battlefield { .. })
            || conditional_destination.is_some()
            || effective_max != 1
        {
            return None;
        }

        Some(ResultType::PermanentSelection {
            chooser: PlayerRecipient::Controller,
            filter: Box::new(ObjectFilter {
                kind: TargetKind::AnyPermanent,
                controller: TargetController::You,
                ..ObjectFilter::default()
            }),
            cardinality: super::Cardinality {
                min: 0,
                max: Some(1),
            },
        })
    }

    pub(crate) fn validate_typed_program_search_result(
        &self,
        context: EffectContext,
    ) -> Result<(), String> {
        self.validate_inner(context, true, false)
    }

    fn contains_unlowered_target_alias_marker(&self) -> bool {
        let is_alias = |subject: &EffectSubject| matches!(subject, EffectSubject::TargetAlias(_));
        match self {
            Self::ApplyPermanentModifier { subject, .. }
            | Self::Destroy { subject }
            | Self::DestroyPreventingRegeneration { subject }
            | Self::Sacrifice { subject }
            | Self::PumpTarget { subject, .. }
            | Self::Tap { subject }
            | Self::Untap { subject }
            | Self::SetPrepared { subject, .. }
            | Self::SetSuspected { subject, .. }
            | Self::TurnFaceUp { subject }
            | Self::BecomeSaddled { subject }
            | Self::RemoveAllAbilities { subject, .. }
            | Self::GrantKeywords { subject, .. }
            | Self::GrantKeywordChoice { subject, .. }
            | Self::GrantProtection { subject, .. }
            | Self::GrantTriggeredAbility { subject, .. }
            | Self::AddTypes { subject, .. }
            | Self::Exile { subject, .. }
            | Self::PhaseOut { subject }
            | Self::ExileWithOwnerCastPermission { subject, .. }
            | Self::ReturnToOwnersHand { subject }
            | Self::PutInOwnersLibrary { subject, .. }
            | Self::Regenerate { subject }
            | Self::PreventNextDamage { subject, .. }
            | Self::Explore { subject }
            | Self::Connive { subject, .. }
            | Self::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Subject(subject),
                ..
            }
            | Self::PutCounters { subject, .. }
            | Self::DoubleCounters { subject, .. }
            | Self::RemoveCounters { subject, .. }
            | Self::RemoveAllCounters { subject, .. }
            | Self::PutCounterSnapshot { subject, .. } => is_alias(subject),
            Self::Fight { first, second } => is_alias(first) || is_alias(second),
            Self::AttachEquipment {
                equipment,
                creature,
            } => is_alias(equipment) || is_alias(creature),
            Self::ShufflePermanentsIntoOwnersLibraries { subjects } => {
                subjects.iter().any(is_alias)
            }
            Self::CreateDelayedTrigger { subject, .. } => subject.as_ref().is_some_and(is_alias),
            Self::ChoosePermanents { constraints, .. } => constraints.iter().any(|constraint| {
                matches!(
                    constraint,
                    PermanentChoiceConstraint::EquipmentAttachableTo {
                        recipient: ConditionObjectRef::TargetAlias(_)
                    }
                )
            }),
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_unlowered_target_alias_marker()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::contains_unlowered_target_alias_marker),
            _ => false,
        }
    }

    fn validate_inner(
        &self,
        context: EffectContext,
        allow_typed_search_result: bool,
        allow_repeating_combat_observer: bool,
    ) -> Result<(), String> {
        for recipient in self.player_recipients() {
            if matches!(recipient, PlayerRecipient::EachPlayerWho { .. }) {
                if !self.admits_each_player_who() {
                    return Err(
                        "EachPlayerWho is supported only by Investigate, ChooseAndSacrifice and DamagePlayer"
                            .into(),
                    );
                }
                recipient.validate_each_player_who()?;
            }
        }
        if matches!(self, Self::DistributeCounters { .. }) {
            return Err(
                "counter distribution requires a direct instruction of a spell, spell mode, or nonmodal battlefield activated or triggered ability"
                    .into(),
            );
        }
        if self.contains_repeating_combat_observer_profile() {
            if !matches!(
                self,
                Self::CreateRepeatingDelayedTrigger { .. }
                    | Self::CreateWatchedCombatDamageDrawUntilNextTurn { .. }
            ) {
                return Err(
                    "repeating combat observer must be a direct legacy activated effect".into(),
                );
            }
            if !allow_repeating_combat_observer || context != EffectContext::Ability {
                return Err(
                    "repeating combat observer is supported only as a direct legacy activated effect".into(),
                );
            }
        }
        if self.contains_type_choice_sacrifice()
            && !matches!(self, Self::ChoosePermanentsByTypeAndSacrificeRest { .. })
        {
            return Err(
                "ChoosePermanentsByTypeAndSacrificeRest must be a direct legacy effect-list instruction"
                    .into(),
            );
        }
        if self.contains_chosen_counter_add() && !self.is_chosen_counter_addition() {
            return Err(
                "AddOneCounterOfChosenKindToTarget and PutUpToCountersOnSource must be a direct legacy effect-list instruction"
                    .into(),
            );
        }
        if let Self::AdditionalCombatPhase {
            after,
            followed_by_main_phase,
            only_attackers,
            count,
            compels_removed_attackers,
        } = self
        {
            // Only printed shapes exist.
            if *count == 0 || (*count > 1 && *followed_by_main_phase) {
                return Err(
                    "AdditionalCombatPhase count must be nonzero, and one when a main phase follows"
                        .into(),
                );
            }
            if *after == AdditionalPhaseAnchor::SecondMainPhase && !*followed_by_main_phase {
                return Err(
                    "phases after the second main phase are a combat followed by a main phase"
                        .into(),
                );
            }
            if *compels_removed_attackers
                && (only_attackers.is_some() || *count != 1 || *followed_by_main_phase)
            {
                return Err(
                    "a combat that compels attackers is one plain added combat phase".into(),
                );
            }
        }
        if let Self::AdditionalCombatPhase {
            only_attackers: Some(filter),
            ..
        } = self
        {
            filter.validate_characteristic_constraints()?;
            if !filter.all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
                || !filter.leaves_relations_to_wrapper()
            {
                return Err(
                    "AdditionalCombatPhase only_attackers must select creatures by their own \
                     characteristics"
                        .into(),
                );
            }
        }
        if matches!(self, Self::TakeExtraTurns { count: 0 }) {
            return Err("TakeExtraTurns count must be nonzero".into());
        }
        if matches!(self, Self::ExtraLandPlaysThisTurn { count: 0 }) {
            return Err("ExtraLandPlaysThisTurn count must be nonzero".into());
        }
        if let Self::ProhibitSpellCastsThisTurn(prohibition) = self {
            prohibition.validate()?;
        }
        if matches!(self, Self::DoubleYourCounters) {
            return Err(
                "DoubleYourCounters is valid only as a direct effect in an activated modal mode"
                    .into(),
            );
        }
        if matches!(self, Self::ChooseProliferatedPermanents) {
            return Err(
                "ChooseProliferatedPermanents requires its typed spell Program input".into(),
            );
        }
        if matches!(self, Self::GrantChainVeilLoyaltyPermission)
            && context != EffectContext::Ability
        {
            return Err("Chain Veil permission requires an activated ability".into());
        }
        if matches!(self, Self::MemoryJarExileHands | Self::ReturnMemoryJarHands)
            && context != EffectContext::Ability
        {
            return Err("Memory Jar hand cohorts require an ability".into());
        }
        if matches!(
            self,
            Self::ExileIfWouldDieThisTurn {
                subject: ExileInsteadSubject::DealtDamageThisWay(_),
            }
        ) {
            return Err(
                "ExileIfWouldDieThisTurn DealtDamageThisWay requires its typed DamagedPermanents Program input"
                    .into(),
            );
        }
        if self.contains_unlowered_target_alias_marker() {
            return Err("target alias markers are valid only in a CardProgram source".into());
        }
        let unsupported_retained_search_or_cohort = matches!(
            self,
            Self::SelectHandCards { .. }
                | Self::PutSelectedHandCardsOnLibraryTop
                | Self::ChooseCard { .. }
                | Self::PutMilledCardsIntoHand { .. }
                | Self::ExileRandomGraveyardCard
                | Self::AllowPlayingExiledCards { .. }
                | Self::RevealCohort
                | Self::ChooseCohortPartition { .. }
                | Self::MoveCohortPartition { .. }
                | Self::SearchLibrary {
                    selection_constraint: Some(SearchSelectionConstraint::DifferentNames),
                    ..
                }
                | Self::SearchLibrary {
                    destination: SearchDestination::KeepInLibrary,
                    ..
                }
        ) || (!allow_typed_search_result
            && matches!(
                self,
                Self::SearchLibrary {
                    selection_bounds: Some(_),
                    ..
                }
            ));
        if unsupported_retained_search_or_cohort {
            return Err(
                "typed retained search/cohort operations are valid only inside a spell_program"
                    .into(),
            );
        }
        match self {
            Self::ShuffleLibrary {
                if_searched: true, ..
            } if !allow_typed_search_result => {
                return Err("ShuffleLibrary if_searched requires a Program".into())
            }
            // Shuffling reads no earlier result, so a flat list may end with it (Thunderous Debut).
            Self::ShuffleLibrary { who, .. } if *who != PlayerRecipient::Controller => {
                return Err("ShuffleLibrary shuffles its controller's library".into())
            }
            Self::PutPermanentFromHand {
                up_to_count: Amount::Fixed(count),
                ..
            } if !(1..=7).contains(count) => {
                return Err("PutPermanentFromHand up_to_count must be in 1..=7".into())
            }
            Self::ExileAll {
                max_mana_value_limit: Some(ManaValueLimit::TriggerObject),
                ..
            } => {
                return Err("ExileAll max_mana_value_limit supports only ActivatedAbilityX".into())
            }
            Self::ExileAll {
                max_mana_value_limit: Some(ManaValueLimit::ActivatedAbilityX),
                ..
            } if context != EffectContext::Ability => {
                return Err("ExileAll ActivatedAbilityX requires an activated ability owner".into())
            }
            Self::PutPermanentFromHand {
                max_mana_value: Some(ManaValueLimit::ActivatedAbilityX),
                ..
            } => {
                return Err(
                    "PutPermanentFromHand max_mana_value supports only TriggerObject".into(),
                )
            }
            _ => {}
        }
        if matches!(self, Self::PhaseOutObservedObjects) && context != EffectContext::Ability {
            return Err("PhaseOutObservedObjects requires its delayed ability context".into());
        }
        if matches!(self, Self::ExileObservedObjects) && context != EffectContext::Ability {
            return Err("ExileObservedObjects requires an ability context".into());
        }
        if self.has_unsupported_triggering_attacker_recipient() {
            return Err("TriggeringAttackingPlayer is supported only by Draw effects".into());
        }
        if matches!(
            self,
            Self::Draw {
                who: PlayerRecipient::TriggeringAttackingPlayer,
                ..
            }
        ) && context != EffectContext::Ability
        {
            return Err("TriggeringAttackingPlayer requires a triggered ability".into());
        }
        if context == EffectContext::Spell && self.requires_source_counters() {
            return Err("source counter quantities require a battlefield ability source".into());
        }
        if matches!(self, Self::GiveControlOfSourceToAttackingPlayer)
            && context != EffectContext::Ability
        {
            return Err("GiveControlOfSourceToAttackingPlayer requires a triggered ability".into());
        }
        if matches!(self, Self::DamageAttackedPlayerOrPlaneswalker { .. })
            && context != EffectContext::Ability
        {
            return Err(
                "DamageAttackedPlayerOrPlaneswalker requires an attack ability source".into(),
            );
        }
        if matches!(self, Self::SetSourceBasePower { .. }) && context != EffectContext::Ability {
            return Err("SetSourceBasePower requires an ability context".into());
        }
        if matches!(self, Self::SolveCase) && context != EffectContext::Ability {
            return Err("SolveCase requires a permanent ability source".into());
        }
        if matches!(
            self,
            Self::ExileAll {
                until_source_leaves: true,
                ..
            }
        ) && context != EffectContext::Ability
        {
            return Err("source-linked mass exile requires a permanent ability source".into());
        }
        if matches!(self, Self::ThassaOracle) && context != EffectContext::Ability {
            return Err("ThassaOracle is only valid in a triggered or activated ability".into());
        }
        if matches!(self, Self::BoompileFlipCoinAndDestroyNonlands)
            && context != EffectContext::Ability
        {
            return Err("Boompile's coin flip requires an activated ability".into());
        }
        if matches!(
            self,
            Self::DamagePlayer {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::Discard {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::ChoosePermanents {
                chooser: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::LoseLife {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::ExileTopWithPlayPermission {
                player: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::Mill {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::CreateTokens {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::Investigate {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::MayBehold {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            } | Self::SearchLibrary {
                who: PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
                ..
            }
        ) {
            return Err("EachOtherPlayerThanAffectedPlayer is supported only by Draw".into());
        }
        if let Self::CreateTokenBatch { tokens } = self {
            if tokens.len() < 2
                || tokens.iter().any(|token| token.trim().is_empty())
                || tokens
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    != tokens.len()
            {
                return Err(
                    "CreateTokenBatch requires at least two distinct nonblank token IDs".into(),
                );
            }
        }
        if let Some((_, kind)) = self.targeted_mass_scope() {
            if mass_player_target(kind).is_none() {
                return Err("targeted mass scope requires AnyPlayer or OpponentPlayer".into());
            }
        }
        if context == EffectContext::Spell && self.requires_triggering_spell_context() {
            return Err("spells cannot reference triggering-spell context".into());
        }
        // A spell chooses its targets before its costs are paid (CR 601.2c, 601.2h), so its own
        // payment cannot bound them.
        if context == EffectContext::Spell
            && self
                .target_roles()
                .iter()
                .any(|role| role.any_mana_value_count(CountExpression::reads_own_cast_mana))
        {
            return Err(
                "a spell's targets are chosen before the mana that would limit them is paid".into(),
            );
        }
        let wrapped_counter = match self {
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_flat_triggering_spell_instruction()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::contains_flat_triggering_spell_instruction),
            _ => false,
        };
        if wrapped_counter {
            return Err("an instruction about the triggering spell itself requires a flat cast-triggered ability".into());
        }
        if context == EffectContext::Spell && self.uses_trigger_object_reference() {
            return Err("spells cannot reference a trigger object".into());
        }
        if matches!(
            self,
            Self::ShuffleResolvingSpellIntoOwnersLibrary
                | Self::ExileResolvingSpell
                | Self::EstablishParadigm
        ) && context != EffectContext::Spell
        {
            return Err("resolving-spell zone movement requires spell context".into());
        }
        if matches!(self, Self::ProtectAllPermanentsYouControlWithCounters)
            && context != EffectContext::Spell
        {
            return Err("counter-based mass protection requires spell context".into());
        }
        if context == EffectContext::Spell && self.targets_affected_player() {
            return Err("spells cannot target a trigger's affected player".into());
        }
        if context == EffectContext::Spell && self.uses_trigger_event_count() {
            return Err("spells cannot reference a trigger event's count".into());
        }
        if context == EffectContext::Spell && self.reads_trigger_object() {
            return Err("spells cannot read a trigger event's object".into());
        }
        if context == EffectContext::Ability {
            self.validate_cast_snapshot_references(0)?;
        }
        if matches!(
            self,
            SpellEffectKind::PutAbilitySourceOntoBattlefieldTappedAndAttacking
                | SpellEffectKind::PutAbilitySourceOntoBattlefield { .. }
        ) && context != EffectContext::Ability
        {
            return Err("ability-source battlefield entry requires an ability".into());
        }
        if context == EffectContext::Spell && matches!(self, SpellEffectKind::ReturnCraftedSource) {
            return Err("only a craft ability returns its crafted source".into());
        }
        if let SpellEffectKind::CreateStaticEmblem {
            emblem_id,
            display_name,
            effects,
        } = self
        {
            if emblem_id.trim().is_empty() || display_name.trim().is_empty() {
                return Err("static emblem id and display name cannot be empty".into());
            }
            if effects.is_empty() {
                return Err("static emblem requires at least one effect".into());
            }
            for effect in effects {
                match effect {
                    StaticEmblemEffect::CreaturePt {
                        filter,
                        power,
                        toughness,
                    } => {
                        if *power == 0 && *toughness == 0 {
                            return Err("static emblem creature modifier cannot be zero".into());
                        }
                        filter.validate()?;
                        filter
                            .validate_layered_scope(super::CharacteristicLayer::PowerToughness)?;
                    }
                    StaticEmblemEffect::CreatureKeyword { filter, .. } => {
                        filter.validate()?;
                        if matches!(
                            filter.controller,
                            Some(super::CreatureScopeController::TargetedPlayer { .. })
                        ) {
                            return Err(
                                "static emblem keyword scope cannot use an unbound target player"
                                    .into(),
                            );
                        }
                        filter.validate_layered_scope(super::CharacteristicLayer::Ability)?;
                    }
                    StaticEmblemEffect::GrantSpellKeyword { filter, keyword } => {
                        if matches!(keyword, SpellKeyword::Rebound | SpellKeyword::Paradigm) {
                            return Err(
                                "static emblem Rebound and Paradigm spell keyword grants are not supported"
                                    .into(),
                            );
                        }
                        filter.validate()?;
                    }
                    StaticEmblemEffect::PreventAllButOneDamageToYouAndYourPlaneswalkers => {}
                    StaticEmblemEffect::PlaneswalkerLoyaltyInstantTiming => {}
                    StaticEmblemEffect::ProhibitSpellCasts(prohibition) => {
                        prohibition.validate()?;
                    }
                    StaticEmblemEffect::CastSpellsFromHandWithoutPayingManaCost => {}
                }
            }
        }
        if let SpellEffectKind::CreateTriggeredEmblem {
            emblem_id,
            display_name,
            ability,
        } = self
        {
            if context != EffectContext::Ability
                || emblem_id.trim().is_empty()
                || display_name.trim().is_empty()
            {
                return Err(
                    "triggered emblem requires an ability and nonempty id and display name".into(),
                );
            }
            ability.reject_unowned_authored_program()?;
            ability.validate_shape()?;
            let expected_trigger = TriggerCondition::WheneverPermanentLeavesBattlefield {
                controller: super::CastTriggerPlayer::AnyPlayer,
                filter: super::PermanentEventFilter {
                    permanent_type: Some(super::PermanentTypeFilter::Artifact),
                    owner: Some(super::CastTriggerPlayer::Controller),
                    ..Default::default()
                },
                destination: super::EventZoneSet::OneOf(vec![EventZone::Graveyard]),
                cardinality: super::ZoneEventCardinality::EachObject,
            };
            let child_is_valid = match ability.effect.as_slice() {
                [SpellEffectKind::CreateDelayedTrigger {
                    subject: Some(EffectSubject::TriggerObject),
                    affected_player: None,
                    ability: delayed,
                }] => {
                    delayed.reject_unowned_authored_program()?;
                    delayed.validate_shape()?;
                    matches!(delayed.effect.as_slice(), [SpellEffectKind::ReturnTriggeredCard {
                        reference: TriggeredCardReference::ExactTriggerObject,
                        from,
                        destination: TriggeredCardDestination::Battlefield,
                        tapped: false,
                        controller: ReturnController::AbilityController,
                        entry_counters,
                        set_types: None,
                        suspected: false,
                    }] if from == &[EventZone::Graveyard] && entry_counters.is_empty())
                        && delayed.trigger == TriggerCondition::AtBeginningOfNextEndStep
                        && delayed.targeting.is_none()
                        && !delayed.may
                        && delayed.intervening_if.is_none()
                        && delayed.while_condition.is_none()
                        && !delayed.triggers_only_once
                        && delayed.max_triggers_per_turn.is_none()
                        && !delayed.once_each_turn_action
                }
                _ => false,
            };
            let first_opponent_spell = TriggerCondition::WheneverPlayerCastsSpell {
                caster: super::CastTriggerPlayer::Opponent,
                filter: super::SpellCastFilter::default(),
                ordinal: Some(1),
                ordinal_scope: super::CastOrdinalScope::AllSpells,
            };
            let kaya_upkeep = ability.trigger
                == TriggerCondition::AtBeginningOfUpkeep {
                    player: super::CastTriggerPlayer::Controller,
                }
                && ability.effect.as_slice()
                    == [SpellEffectKind::CastLegendarySpellFromHandGraveyardOrOwnedExile];
            let creature_or_planeswalker = if let TriggerCondition::WheneverPlayerCastsSpell {
                caster: super::CastTriggerPlayer::Controller,
                filter,
                ordinal: None,
                ordinal_scope: super::CastOrdinalScope::AllSpells,
            } = &ability.trigger
            {
                let creature = super::SpellCastFilter {
                    card_type: Some(CardTypeFilter::Creature),
                    ..Default::default()
                };
                let planeswalker = super::SpellCastFilter {
                    card_type: Some(CardTypeFilter::Planeswalker),
                    ..Default::default()
                };
                let mut outer = filter.clone();
                let branches = outer.any_of.take().unwrap_or_default();
                outer == super::SpellCastFilter::default()
                    && branches.len() == 2
                    && branches.contains(&creature)
                    && branches.contains(&planeswalker)
            } else {
                false
            };
            let fixed_poison_emblem = creature_or_planeswalker
                && matches!(ability.effect.as_slice(), [SpellEffectKind::PutPoisonCountersOnTargetPlayer {count: 2,target}]
                    if target == &ObjectFilter {kind: super::TargetKind::OpponentPlayer,..Default::default()});
            // "At the end of the first combat phase on your turn, untap target creature you
            // control. After this phase, there is an additional combat phase."
            let combat_end_emblem = ability.trigger == TriggerCondition::AtEachEndOfCombat
                && matches!(
                    ability.effect.as_slice(),
                    [
                        SpellEffectKind::Untap {
                            subject: EffectSubject::Chosen(_)
                        },
                        SpellEffectKind::AdditionalCombatPhase { .. },
                    ]
                );
            let supported_profile = fixed_poison_emblem
                || combat_end_emblem
                || kaya_upkeep
                || (ability.trigger == expected_trigger && child_is_valid)
                || (ability.trigger == first_opponent_spell
                    && ability.effect.as_slice() == [SpellEffectKind::CounterTriggeringSpell]);
            if !supported_profile
                || ability.targeting.is_some()
                || ability.may
                || ability.intervening_if.is_some()
                || (ability.while_condition.is_some() && !combat_end_emblem)
                || ability.has_trigger_limit()
            {
                return Err("triggered emblem supports only the artifact-return, first-opponent-spell counter, Kaya upkeep, end-of-combat extra phase and fixed targeted poison cast profiles".into());
            }
            for effect in &ability.effect {
                effect.validate(EffectContext::Ability)?;
            }
        }
        if matches!(self, Self::CastLegendarySpellFromHandGraveyardOrOwnedExile)
            && context != EffectContext::Ability
        {
            return Err("Kaya legendary casting requires an ability resolution".into());
        }
        for filter in self.target_filters() {
            filter.validate_target_constraints()?;
        }
        if matches!(self, Self::PutPoisonCountersOnTargetPlayer { count: 0, .. }) {
            return Err("targeted poison requires a positive fixed count".into());
        }
        if let SpellEffectKind::GainControl {
            duration:
                GainControlDuration::UntilEndOfControllerNextTurnIfBattlefieldMaximumGreaterThanTargetManaValue {
                    filter,
                },
            ..
        } = self
        {
            filter.validate()?;
        }
        if let SpellEffectKind::CounterTargetSpell { spell_filter, .. }
        | SpellEffectKind::ReturnTargetSpellToOwnersHand { spell_filter }
        | SpellEffectKind::CopyTargetSpell { spell_filter, .. } = self
        {
            spell_filter.validate()?;
        }
        if let SpellEffectKind::CopyTargetSpell {
            copy_exception: Some(exception),
            ..
        } = self
        {
            exception.validate()?;
        }
        if let SpellEffectKind::GrantGraveyardKeyword { filter, cost, .. } = self {
            filter.validate()?;
            cost.validate()?;
            // Only move effects bind the trigger object's mana value to a graveyard target.
            if filter.mana_value_less_than_trigger_object {
                return Err(
                    "GrantGraveyardKeyword does not support a trigger-object mana value".into(),
                );
            }
        }
        if let SpellEffectKind::MoveExiledCards { filter, .. } = self {
            filter.card.validate()?;
        }
        if let SpellEffectKind::CastTargetGraveyardCard { filter } = self {
            filter.validate()?;
            if filter.mana_value_less_than_trigger_object {
                return Err(
                    "CastTargetGraveyardCard does not support a trigger-object mana value".into(),
                );
            }
        }
        if let SpellEffectKind::MoveGraveyardCards {
            filter,
            destination,
            linked_exile_id,
            entry_modifiers,
            modified_cards,
            one_to_battlefield,
            attached_to,
        } = self
        {
            filter.validate()?;
            if let Some(modified) = modified_cards {
                modified.validate()?;
                if entry_modifiers.is_empty() {
                    return Err("MoveGraveyardCards.modified_cards requires entry_modifiers".into());
                }
            }
            if let Some(host) = attached_to {
                host.validate_characteristic_constraints()?;
                if !matches!(destination, GraveyardDestination::Battlefield { .. })
                    || !host.all_terminal_filters_match(|leaf| {
                        leaf.kind == TargetKind::Creature
                            && leaf.controller == TargetController::You
                    })
                    || host.has_source_relation()
                {
                    return Err(
                        "MoveGraveyardCards.attached_to requires the battlefield destination and a creature you control"
                            .into(),
                    );
                }
            }
            if one_to_battlefield.is_some()
                && (*destination != GraveyardDestination::Hand
                    || context != EffectContext::Spell
                    || !filter
                        .card
                        .as_ref()
                        .is_some_and(|card| card.proves_permanent_cards()))
            {
                return Err(
                    "MoveGraveyardCards.one_to_battlefield requires a spell returning permanent cards to hand"
                        .into(),
                );
            }
            if !entry_modifiers.is_empty()
                && !matches!(destination, GraveyardDestination::Battlefield { .. })
            {
                return Err(
                    "MoveGraveyardCards.entry_modifiers require the battlefield destination".into(),
                );
            }
            for modifier in entry_modifiers {
                modifier.validate()?;
            }
            if let Some(link_id) = linked_exile_id {
                link_id.validate()?;
                if context != EffectContext::Ability {
                    return Err(
                        "linked graveyard exile requires an activated or triggered ability".into(),
                    );
                }
                if *destination != GraveyardDestination::Exile {
                    return Err("linked graveyard exile requires the exile destination".into());
                }
            }
        }
        if let SpellEffectKind::PutPermanentFromHand {
            filter,
            tapped_and_attacking,
            up_to_count,
            ..
        } = self
        {
            for filter in filter.iter().chain(tapped_and_attacking) {
                filter.validate()?;
            }
            up_to_count.validate_effect(context)?;
            if tapped_and_attacking.is_some() && *up_to_count != Amount::Fixed(1) {
                return Err(
                    "PutPermanentFromHand tapped_and_attacking supports only one card".into(),
                );
            }
        }
        if let SpellEffectKind::Exile {
            linked_exile_id: Some(link_id),
            ..
        } = self
        {
            link_id.validate()?;
            if context != EffectContext::Ability {
                return Err(
                    "linked targeted exile requires an activated or triggered ability".into(),
                );
            }
        }
        if let SpellEffectKind::ReturnLinkedExiledCards {
            producer_ability_id,
            linked_exile_id,
            filter,
            targeted: _,
            tapped: _,
            entry_counters,
            entry_modifiers,
        } = self
        {
            if context != EffectContext::Ability {
                return Err(
                    "linked exile return requires an activated or triggered ability".into(),
                );
            }
            producer_ability_id.validate()?;
            linked_exile_id.validate()?;
            filter.validate()?;
            validate_entry_counters(entry_counters)?;
            for modifier in entry_modifiers {
                modifier.validate()?;
            }
        }
        if let SpellEffectKind::ReturnOtherLinkedExiledCards {
            producer_ability_id,
            linked_exile_id,
        } = self
        {
            if context != EffectContext::Ability {
                return Err(
                    "returning other linked exile objects requires an activated or triggered ability"
                        .into(),
                );
            }
            producer_ability_id.validate()?;
            linked_exile_id.validate()?;
        }
        match self {
            SpellEffectKind::ChooseLinkedExiledCard {
                producer_ability_id,
                linked_exile_id,
                filter,
                ..
            }
            | SpellEffectKind::BecomeCopy {
                copied:
                    CopiedObject::LinkedExiledCard {
                        producer_ability_id,
                        linked_exile_id,
                        filter,
                    },
                ..
            } => {
                if context != EffectContext::Ability {
                    return Err(
                        "linked Exile-card choices require an activated or triggered ability"
                            .into(),
                    );
                }
                producer_ability_id.validate()?;
                linked_exile_id.validate()?;
                filter.validate()?;
            }
            SpellEffectKind::PlayLinkedExiledCard {
                producer_ability_id,
                linked_exile_id,
                filter,
                ..
            } => {
                if context != EffectContext::Ability {
                    return Err(
                        "linked Exile-card choices require an activated or triggered ability"
                            .into(),
                    );
                }
                producer_ability_id.validate()?;
                linked_exile_id.validate()?;
                filter.as_ref().map_or(Ok(()), ZoneCardFilter::validate)?;
            }
            SpellEffectKind::CastLinkedExiledCard {
                producer_ability_id,
                linked_exile_id,
                spell_filter,
            } => {
                if context != EffectContext::Ability {
                    return Err(
                        "casting a linked exiled card requires an activated or triggered ability"
                            .into(),
                    );
                }
                producer_ability_id.validate()?;
                linked_exile_id.validate()?;
                if *spell_filter != ZoneCardFilter::default() {
                    spell_filter.validate()?;
                }
                // The offer is made before {X} is announced.
                if spell_filter.limits_mana_value() {
                    return Err("CastLinkedExiledCard.spell_filter cannot limit mana value".into());
                }
            }
            _ => {}
        }
        if let SpellEffectKind::ExileGraveyards {
            players,
            filter,
            linked_exile_id,
            capture_exile_cohort,
        } = self
        {
            if let Some(filter) = filter {
                filter.validate()?;
            }
            if let Some(id) = capture_exile_cohort {
                id.validate()?;
                if context != EffectContext::Spell || *players != RelativePlayerSet::All {
                    return Err(
                        "retained exile cohorts require an all-player spell instruction".into(),
                    );
                }
                if !filter.as_ref().is_some_and(|filter| {
                    matches!(
                        filter.card_type,
                        Some(CardTypeFilter::Artifact | CardTypeFilter::Creature)
                    ) && *filter
                        == ZoneCardFilter {
                            card_type: filter.card_type,
                            ..Default::default()
                        }
                }) {
                    return Err(
                        "retained exile cohorts require a pure Artifact or Creature card filter"
                            .into(),
                    );
                }
            }
            if let Some(link_id) = linked_exile_id {
                link_id.validate()?;
                if context != EffectContext::Ability {
                    return Err(
                        "linked graveyard exile requires an activated or triggered ability".into(),
                    );
                }
            }
        }
        if let SpellEffectKind::ReturnExiledCohortToOwnersBattlefield { cohort_id } = self {
            cohort_id.validate()?;
            if context != EffectContext::Spell {
                return Err("retained exile cohorts require a spell instruction".into());
            }
        }
        if let SpellEffectKind::ReturnAllGraveyardPermanents { players, filter } = self {
            filter.validate()?;
            if !matches!(
                players,
                RelativePlayerSet::Controller | RelativePlayerSet::All
            ) {
                return Err(
                    "all-graveyard permanent return supports only Controller or All players".into(),
                );
            }
            if !matches!(context, EffectContext::Spell | EffectContext::Ability) {
                return Err(
                    "all-graveyard permanent return requires a spell or ability instruction".into(),
                );
            }
        }
        if context != EffectContext::Spell
            && matches!(
                self,
                SpellEffectKind::DestroyAll {
                    mana_value_x: Some(_),
                    ..
                }
            )
        {
            return Err("X-bounded DestroyAll requires a spell instruction".into());
        }
        if let SpellEffectKind::SearchLibrary {
            mana_value_x: Some(_),
            slots,
            ..
        } = self
        {
            if context != EffectContext::Spell {
                return Err("X-bounded SearchLibrary requires a spell instruction".into());
            }
            if !slots.is_empty() {
                return Err("X-bounded SearchLibrary cannot use heterogeneous slots".into());
            }
        }
        if context != EffectContext::Ability
            && matches!(self, SpellEffectKind::ReturnCardsExiledWithSourceToHand)
        {
            return Err("ReturnCardsExiledWithSourceToHand requires an ability source".into());
        }
        if let SpellEffectKind::ReturnAllGraveyardPermanentsWithManaValueX { filter, .. } = self {
            filter.validate()?;
            if context != EffectContext::Spell {
                return Err(
                    "X-bounded graveyard permanent return requires a spell instruction".into(),
                );
            }
        }
        if matches!(
            self,
            SpellEffectKind::ReturnDifferentNamedPermanentsFromGraveyard
        ) && !matches!(context, EffectContext::Spell | EffectContext::Ability)
        {
            return Err(
                "different-name graveyard permanent return requires a spell or ability instruction"
                    .into(),
            );
        }
        if let SpellEffectKind::PutUpToCountersOnSource { maximum_total, .. } = self {
            if context != EffectContext::Ability || *maximum_total == 0 {
                return Err(
                    "PutUpToCountersOnSource requires an ability and a nonzero maximum".into(),
                );
            }
        }
        if let SpellEffectKind::PutCounters { counter, .. }
        | SpellEffectKind::PutUpToCountersOnSource { counter, .. }
        | SpellEffectKind::TriggeringSpellEntersWithCounters { counter, .. }
        | SpellEffectKind::RemoveCounters { counter, .. }
        | SpellEffectKind::DoubleCounters {
            counter: Some(counter),
            ..
        }
        | SpellEffectKind::RemoveAllCounters {
            counter: Some(counter),
            ..
        }
        | SpellEffectKind::MoveCounter {
            counter: Some(counter),
            ..
        } = self
        {
            counter.validate()?;
        }
        if let SpellEffectKind::PutCountersAll {
            counter, filter, ..
        } = self
        {
            counter.validate()?;
            filter.validate()?;
        }
        if let SpellEffectKind::PutCountersAllPlaneswalkers { counter, .. } = self {
            counter.validate()?;
        }
        if matches!(self, SpellEffectKind::PutCounterSnapshot { .. })
            && context == EffectContext::Spell
        {
            return Err("counter snapshots require a departure ability".into());
        }
        if matches!(self, SpellEffectKind::RemoveCounters { count: 0, .. }) {
            return Err("counter removal requires a positive count".into());
        }
        if matches!(
            self,
            SpellEffectKind::Blight { count: 0 }
                | SpellEffectKind::TargetPlayerBlights { count: 0, .. }
        ) {
            return Err("Blight requires a positive counter count".into());
        }
        if let SpellEffectKind::Explore { subject } = self {
            match subject {
                EffectSubject::Source | EffectSubject::Chosen(_) => {}
                EffectSubject::AttachedObject
                | EffectSubject::TriggerObject
                | EffectSubject::PreviousEffectObject
                | EffectSubject::PreviousEffectObjects
                | EffectSubject::TargetAlias(_) => {
                    return Err("Explore requires Source or Chosen subject".into());
                }
            }
        }
        if let SpellEffectKind::SubjectDealsDamageEqualToPower { subject, .. } = self {
            if context != EffectContext::Ability
                || !matches!(
                    subject,
                    EffectSubject::TriggerObject | EffectSubject::AttachedObject
                )
            {
                return Err(
                    "SubjectDealsDamageEqualToPower requires an ability's TriggerObject or AttachedObject"
                        .into(),
                );
            }
        }
        if let SpellEffectKind::PreventNextDamage { amount, subject } = self {
            if *amount == 0 || !matches!(subject, EffectSubject::Source | EffectSubject::Chosen(_))
            {
                return Err(
                    "PreventNextDamage requires a positive amount and a Source or Chosen subject"
                        .into(),
                );
            }
        }
        if let SpellEffectKind::CreateAttachedTokens { attached_to, .. } = self {
            match attached_to {
                AttachedTokenHosts::Each(filter) => {
                    filter.validate()?;
                    if matches!(
                        filter.controller,
                        Some(super::CreatureScopeController::TargetedPlayer { .. })
                    ) {
                        return Err(
                            "CreateAttachedTokens does not support a targeted player's creatures"
                                .into(),
                        );
                    }
                }
                AttachedTokenHosts::Subject(
                    EffectSubject::PreviousEffectObjects | EffectSubject::TargetAlias(_),
                ) => {
                    return Err("CreateAttachedTokens requires a single-object subject, chosen targets, or a creature scope".into());
                }
                AttachedTokenHosts::Subject(_) => {}
            }
        }
        if let SpellEffectKind::Connive { subject, count } = self {
            // Both keyword actions resolve one generation-bound permanent; other subjects need
            // their own event-time identity contract before they are admitted.
            match subject {
                EffectSubject::Source | EffectSubject::Chosen(_) | EffectSubject::TriggerObject => {
                }
                EffectSubject::AttachedObject
                | EffectSubject::PreviousEffectObject
                | EffectSubject::PreviousEffectObjects
                | EffectSubject::TargetAlias(_) => {
                    return Err("Connive requires Source, Chosen or TriggerObject subject".into());
                }
            }
            if *count == Amount::Fixed(0) {
                return Err("Connive requires a positive or variable count".into());
            }
        }
        if let SpellEffectKind::CreateTokenCopies {
            source,
            who,
            copy_exception,
            tapped_and_attacking,
            ..
        } = self
        {
            // The controller chooses whom the tokens attack, once, for one instruction's batch.
            if *tapped_and_attacking
                && (context != EffectContext::Ability
                    || !matches!(source, TokenCopySource::PreviousEffectObject { .. }))
            {
                return Err(
                    "CreateTokenCopies tapped_and_attacking requires an ability copying its PreviousEffectObject"
                        .into(),
                );
            }
            if !who.is_controller()
                && !matches!(
                    (who, source),
                    (
                        PlayerRecipient::TargetedPlayer { .. },
                        TokenCopySource::Chosen(_)
                    )
                )
            {
                return Err(
                    "CreateTokenCopies supports the controller, or a targeted player with a chosen source"
                        .into(),
                );
            }
            if let Some(copy_exception) = copy_exception {
                if context != EffectContext::Ability
                    && !matches!(source, TokenCopySource::PreviousEffectObject { .. })
                {
                    return Err(
                        "CreateTokenCopies copy exceptions require a direct ability effect".into(),
                    );
                }
                copy_exception.validate()?;
            }
            match source {
                TokenCopySource::Chosen(target) if !target.is_permanent_only() => {
                    return Err("CreateTokenCopies requires a permanent source".into());
                }
                TokenCopySource::PreviousEffectObject {
                    matching: Some(filter),
                } => {
                    filter.validate_characteristic_constraints()?;
                    if !filter.is_permanent_only() || filter.has_source_relation() {
                        return Err(
                            "CreateTokenCopies PreviousEffectObject matching requires a permanent filter without a source relation"
                                .into(),
                        );
                    }
                }
                TokenCopySource::Source | TokenCopySource::SourceCard
                    if context == EffectContext::Spell =>
                {
                    return Err("source token copies require an ability source".into());
                }
                TokenCopySource::LinkedExile {
                    producer_ability_id,
                    linked_exile_id,
                } => {
                    if context != EffectContext::Ability {
                        return Err(
                            "linked-exile token copies require an activated or triggered ability"
                                .into(),
                        );
                    }
                    producer_ability_id.validate()?;
                    linked_exile_id.validate()?;
                }
                _ => {}
            }
        }
        if let SpellEffectKind::EachOpponentMayScry { count } = self {
            if context != EffectContext::Ability || *count != 1 {
                return Err("EachOpponentMayScry is a direct ability effect with count 1".into());
            }
        }
        if let SpellEffectKind::EachOpponentMayDiscardOrLoseLife { amount } = self {
            if context != EffectContext::Ability || *amount == 0 || *amount > i32::MAX as u32 {
                return Err("EachOpponentMayDiscardOrLoseLife requires a direct ability and a positive supported life amount".into());
            }
        }
        if let SpellEffectKind::ExileTargetAndCopyUnlessAura { subject } = self {
            if context != EffectContext::Ability {
                return Err("ExileTargetAndCopyUnlessAura requires a direct ability effect".into());
            }
            match subject {
                EffectSubject::Chosen(target) => target.validate_target_constraints()?,
                _ => {
                    return Err("ExileTargetAndCopyUnlessAura requires one chosen target".into());
                }
            }
        }
        if self.contains_phase_out() && !matches!(self, SpellEffectKind::PhaseOut { .. }) {
            return Err("PhaseOut is supported only as a direct ability effect".into());
        }
        if let SpellEffectKind::PhaseOut { subject } = self {
            if context != EffectContext::Ability {
                return Err("PhaseOut requires a direct ability effect".into());
            }
            let expected = ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::NotYou,
                ..ObjectFilter::default()
            };
            if !matches!(subject, EffectSubject::Chosen(filter) if filter.as_ref() == &expected) {
                return Err(
                    "PhaseOut requires one chosen creature target you do not control".into(),
                );
            }
        }
        if let SpellEffectKind::Exile { subject, .. }
        | SpellEffectKind::PutInOwnersLibrary { subject, .. } = self
        {
            if let EffectSubject::Chosen(target) = subject {
                if !target.is_permanent_only() {
                    return Err("zone-move subjects require a permanent target".into());
                }
            }
        }
        if let SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { subjects } = self {
            if subjects.len() < 2 {
                return Err(
                    "ShufflePermanentsIntoOwnersLibraries requires at least two subjects".into(),
                );
            }
            if subjects
                .iter()
                .filter(|subject| matches!(subject, EffectSubject::Source))
                .count()
                > 1
            {
                return Err(
                    "ShufflePermanentsIntoOwnersLibraries cannot repeat its source subject".into(),
                );
            }
            for subject in subjects {
                match subject {
                    EffectSubject::Source if context == EffectContext::Ability => {}
                    EffectSubject::Source => {
                        return Err(
                            "ShufflePermanentsIntoOwnersLibraries source requires an ability"
                                .into(),
                        );
                    }
                    EffectSubject::Chosen(filter) if filter.is_permanent_only() => {}
                    EffectSubject::Chosen(_) => {
                        return Err(
                            "ShufflePermanentsIntoOwnersLibraries chosen subjects require permanent targets"
                                .into(),
                        );
                    }
                    EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject
                    | EffectSubject::PreviousEffectObject
                    | EffectSubject::PreviousEffectObjects
                    | EffectSubject::TargetAlias(_) => {
                        return Err(
                            "ShufflePermanentsIntoOwnersLibraries supports only Source and Chosen subjects"
                                .into(),
                        );
                    }
                }
            }
        }
        if *self == SpellEffectKind::LoseGame && context != EffectContext::Ability {
            return Err("LoseGame is supported only on an ability".into());
        }
        if let SpellEffectKind::ExilePermanents { subjects } = self {
            let supported = match subjects.as_slice() {
                [EffectSubject::Source]
                | [EffectSubject::PreviousEffectObjects]
                | [EffectSubject::Source, EffectSubject::PreviousEffectObjects] => true,
                [EffectSubject::Chosen(target)] => target.is_permanent_only(),
                _ => false,
            };
            if context != EffectContext::Ability || !supported {
                return Err(
                    "ExilePermanents requires an ability and either chosen permanents, Source, PreviousEffectObjects, or Source before PreviousEffectObjects"
                        .into(),
                );
            }
        }
        if let SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries { players } = self {
            match players {
                RelativePlayerSet::TargetedPlayer {
                    kind: TargetKind::AnyPlayer | TargetKind::OpponentPlayer,
                    ..
                } => {}
                RelativePlayerSet::TargetedPlayer { .. } => {
                    return Err(
                        "ShuffleNonlandPermanentsIntoOwnersLibraries requires a player target"
                            .into(),
                    );
                }
                _ => {
                    return Err(
                        "ShuffleNonlandPermanentsIntoOwnersLibraries requires TargetedPlayer scope"
                            .into(),
                    );
                }
            }
        }
        if let SpellEffectKind::AttachSource { target } = self {
            if !target.is_permanent_only() {
                return Err("AttachSource requires a permanent target".into());
            }
        }
        if let SpellEffectKind::AnimateSelf {
            colors,
            creature_types,
            keywords,
            duration,
            ..
        } = self
        {
            if !matches!(
                duration,
                ResolvingEffectDuration::UntilEndOfTurn | ResolvingEffectDuration::Indefinite
            ) {
                return Err("AnimateSelf duration must be UntilEndOfTurn or Indefinite".into());
            }
            if colors.as_ref().is_some_and(|colors| {
                colors
                    .iter()
                    .copied()
                    .collect::<std::collections::HashSet<_>>()
                    .len()
                    != colors.len()
            }) {
                return Err("AnimateSelf colors must be distinct".into());
            }
            if keywords
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                .len()
                != keywords.len()
            {
                return Err("AnimateSelf keywords must be distinct".into());
            }
            creature_types.validate()?;
        }
        if let SpellEffectKind::ApplyPermanentModifier {
            subject,
            modifier,
            duration,
        } = self
        {
            match subject {
                EffectSubject::Source if context == EffectContext::Ability => {}
                EffectSubject::Source => {
                    return Err("source permanent modifiers require an ability".into());
                }
                EffectSubject::Chosen(filter) if filter.is_permanent_only() => {}
                EffectSubject::Chosen(_) => {
                    return Err("permanent modifiers require a battlefield-permanent target".into());
                }
                EffectSubject::PreviousEffectObject => {}
                EffectSubject::PreviousEffectObjects
                    if matches!(modifier, ResolvingPermanentModifier::GrantKeywords(_)) => {}
                EffectSubject::PreviousEffectObjects => {
                    return Err("PreviousEffectObjects modifiers only grant keywords".into());
                }
                EffectSubject::AttachedObject
                | EffectSubject::TriggerObject
                | EffectSubject::TargetAlias(_) => {
                    return Err("permanent modifiers support only Source, Chosen, or an immediate PreviousEffectObject".into());
                }
            }
            if *duration == ResolvingEffectDuration::WhileSourceOnBattlefield
                && context != EffectContext::Ability
            {
                return Err("source-linked permanent modifiers require an ability".into());
            }
            modifier.validate()?;
        }

        match self {
            SpellEffectKind::Conditional { condition, effect } => {
                condition.validate_without_self_entry_spell()?;
                Self::validate_conditional_instruction(effect, context)?;
            }
            SpellEffectKind::ConditionalCastCost { effect, .. } => {
                if matches!(effect.as_ref(), SpellEffectKind::ConditionalCastCost { .. }) {
                    return Err("ConditionalCastCost effects cannot be nested".into());
                }
                if !effect.supports_cast_cost_conditional_instruction() {
                    return Err(
                        "ConditionalCastCost currently supports the Conditional effects, PumpTarget, GainLife, LoseLife, DamageTarget, LibraryPartition, LookChooseBattlefield, ApplyPermanentModifier, Tap, MoveGraveyardCards, GrantKeywordsAllPermanents, ProhibitSpellCastsThisTurn, SearchLibrary, SetBasePowerToughness, ChooseAndSacrifice, CreateRepeatingDelayedTrigger, ShuffleGraveyardIntoLibrary, and NoMaximumHandSizeForRestOfGame"
                            .into(),
                    );
                }
                effect.validate(context)?;
            }
            SpellEffectKind::DamageTarget { amount, .. }
            | SpellEffectKind::DamagePlayer { amount, .. }
            | SpellEffectKind::DamageAll { amount, .. }
            | SpellEffectKind::Scry { count: amount, .. }
            | SpellEffectKind::Earthbend { count: amount }
            | SpellEffectKind::CounterTargetSpell {
                unless_controller_pays: Some(amount),
                ..
            }
            | SpellEffectKind::Draw { count: amount, .. }
            | SpellEffectKind::TargetPlayerDraws { count: amount, .. }
            | SpellEffectKind::GainLife { amount, .. }
            | SpellEffectKind::TargetPlayerGainsLife { amount, .. }
            | SpellEffectKind::TargetPlayerLosesLife { amount, .. }
            | SpellEffectKind::EachOpponentLosesLifeYouGainEqual { amount }
            | SpellEffectKind::MillTargetPlayer { count: amount, .. }
            | SpellEffectKind::PutCounters { count: amount, .. }
            | SpellEffectKind::PutCountersAll { count: amount, .. }
            | SpellEffectKind::PutUpToCountersOnSource { count: amount, .. }
            | SpellEffectKind::TriggeringSpellEntersWithCounters { count: amount, .. }
            | SpellEffectKind::ChooseHandCards { count: amount, .. }
            | SpellEffectKind::PutCountersAllPlaneswalkers { count: amount, .. }
            | SpellEffectKind::Amass { count: amount, .. }
            | SpellEffectKind::CreateTokens { count: amount, .. }
            | SpellEffectKind::CreateTokenCopies { count: amount, .. }
            | SpellEffectKind::CreateAttackingTokens { count: amount, .. }
            | SpellEffectKind::SearchLibrary { count: amount, .. }
            | SpellEffectKind::SetSourceBasePower { amount } => {
                if matches!(self, Self::PutCounters { .. }) {
                    amount.validate_targeted_put_counters(context)?;
                } else if matches!(self, Self::Draw { .. } | Self::TargetPlayerDraws { .. }) {
                    amount.validate_player_effect(context)?;
                } else {
                    amount.validate_effect(context)?;
                }
                self.validate_targeted_player_amount(amount)?;
                if let Self::ChooseHandCards {
                    reveals: Some(reveals),
                    ..
                } = self
                {
                    reveals.validate_effect(context)?;
                    self.validate_targeted_player_amount(reveals)?;
                }
            }
            SpellEffectKind::Investigate { count, who } => {
                if count.references_targeted_player() {
                    if matches!(who, PlayerRecipient::TargetedPlayer { .. }) {
                        return Err(
                            "Investigate cannot target its recipient and count over targeted players"
                                .into(),
                        );
                    }
                    if self.targeted_mass_scope().is_none() {
                        return Err(
                            "a targeted-player investigate count must be a direct BattlefieldCreatures count"
                                .into(),
                        );
                    }
                }
                count.validate_effect(context)?;
            }
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Amount(amount),
                ..
            } => amount.validate_effect(context)?,
            SpellEffectKind::Mill { count, .. } => count.validate_recipient_mill(context)?,
            SpellEffectKind::PumpTarget {
                scale: Some(scale), ..
            } => scale.validate_effect(context)?,
            SpellEffectKind::DamageTargets { amount, .. } => {
                amount.validate()?;
                if amount.requires_game_state() {
                    return Err("DamageTargets requires an unconditional fixed or X amount".into());
                }
            }
            SpellEffectKind::BecomeCopy {
                subject,
                copied,
                duration,
                copy_exception,
                mana_value_is_x,
                keeps_this_ability,
            } => {
                match subject {
                    EffectSubject::Source if context == EffectContext::Ability => {}
                    EffectSubject::Chosen(target) if target.is_permanent_only() => {}
                    _ => {
                        return Err(
                            "BecomeCopy changes its ability's source or a target permanent".into(),
                        )
                    }
                }
                match copied {
                    CopiedObject::Permanent(target) if !target.is_permanent_only() => {
                        return Err("BecomeCopy copies only a permanent or a card".into());
                    }
                    CopiedObject::Permanent(_) => {}
                    CopiedObject::GraveyardCard(filter) => {
                        filter.validate()?;
                        let permanent_card = filter
                            .card
                            .as_ref()
                            .is_some_and(ZoneCardFilter::proves_permanent_cards);
                        if !permanent_card {
                            return Err(
                                "BecomeCopy of a graveyard card requires a filter that matches only permanent cards"
                                    .into(),
                            );
                        }
                    }
                    // Its owner context and link were checked with the other linked choices.
                    CopiedObject::LinkedExiledCard { .. } => {}
                    // `requires_triggering_spell_context` limits it to a cast trigger.
                    CopiedObject::TriggeringSpell => {}
                    CopiedObject::TriggerExiledCard { filter } => {
                        filter.validate()?;
                        if context != EffectContext::Ability {
                            return Err("BecomeCopy TriggerExiledCard requires a trigger".into());
                        }
                    }
                }
                if !matches!(
                    duration,
                    EffectDuration::Indefinite | EffectDuration::UntilEndOfTurn
                ) {
                    return Err("BecomeCopy lasts until end of turn or indefinitely".into());
                }
                if *mana_value_is_x
                    && (!matches!(subject, EffectSubject::Source)
                        || !matches!(
                            copied,
                            CopiedObject::Permanent(_) | CopiedObject::GraveyardCard(_)
                        ))
                {
                    return Err(
                        "BecomeCopy mana_value_is_x requires a Source subject and one copied target"
                            .into(),
                    );
                }
                if *keeps_this_ability && !matches!(subject, EffectSubject::Source) {
                    return Err("BecomeCopy keeps_this_ability requires a Source subject".into());
                }
                if let Some(exception) = copy_exception {
                    exception.validate()?;
                }
            }
            SpellEffectKind::CreatureDealsDamageEqualToPower { source, target, .. }
                if !source.all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
                    || !target.all_terminal_filters_match(|leaf| {
                        leaf.kind == TargetKind::Creature
                            || (leaf.kind == TargetKind::AnyPermanent
                                && leaf.permanent_types
                                    == [
                                        PermanentTypeFilter::Creature,
                                        PermanentTypeFilter::Planeswalker,
                                    ])
                    }) =>
            {
                return Err(
                    "CreatureDealsDamageEqualToPower requires a creature source and a creature target or exact creature/planeswalker permanent target filter".into(),
                );
            }
            SpellEffectKind::SetBasePowerToughness {
                target,
                power,
                toughness,
            } => {
                if !target.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                }) {
                    return Err(
                        "SetBasePowerToughness requires a battlefield-permanent target".into(),
                    );
                }
                if context == EffectContext::Spell
                    && (matches!(power, BasePowerToughnessValue::Source(_))
                        || matches!(toughness, BasePowerToughnessValue::Source(_)))
                {
                    return Err(
                        "source-relative base P/T values require a permanent ability source".into(),
                    );
                }
            }
            SpellEffectKind::Fight { first, second } => {
                for subject in [first, second] {
                    if let EffectSubject::Chosen(filter) = subject {
                        if !filter
                            .all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
                        {
                            return Err(
                                "Fight chosen subjects require creature target filters".into()
                            );
                        }
                    }
                }
            }
            SpellEffectKind::PreventAllCombatDamageToTargetTurn { target }
            | SpellEffectKind::PreventAllCombatDamageByTargetTurn { target }
                if !target.all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature) =>
            {
                return Err("targeted combat prevention requires a creature target filter".into());
            }
            SpellEffectKind::DestroyAttached {
                target,
                attachments,
            } => {
                if !target.is_permanent_only() {
                    return Err(format!(
                        "DestroyAttached cannot target players, got {:?}",
                        target.kind
                    ));
                }
                attachments.validate()?;
            }
            SpellEffectKind::PumpAll { filter, scale, .. } => {
                filter.validate()?;
                if let Some(scale) = scale {
                    if scale.amount().is_none() {
                        return Err(
                            "PumpAll scale requires an Amount basis: a mass pump has no single subject"
                                .into(),
                        );
                    }
                    scale.validate_effect(context)?;
                }
            }
            SpellEffectKind::GrantKeywordsAll {
                duration: ResolvingEffectDuration::WhileSourceOnBattlefield,
                ..
            } if context != EffectContext::Ability => {
                return Err(
                    "source-linked GrantKeywordsAll requires an activated or triggered ability"
                        .into(),
                );
            }
            SpellEffectKind::DoublePowerToughnessAll { filter }
            | SpellEffectKind::GrantKeywordsAll { filter, .. }
            | SpellEffectKind::RemoveAbilitiesAll { filter } => filter.validate()?,
            SpellEffectKind::RemoveAllAbilities {
                duration: ResolvingEffectDuration::WhileSourceOnBattlefield,
                ..
            } if context != EffectContext::Ability => {
                return Err(
                    "source-linked RemoveAllAbilities requires an activated or triggered ability"
                        .into(),
                );
            }
            SpellEffectKind::ReturnTriggeredCard {
                from,
                destination,
                tapped,
                controller,
                entry_counters,
                set_types,
                suspected,
                ..
            } => {
                if from.is_empty()
                    || from
                        .iter()
                        .any(|zone| !matches!(zone, EventZone::Graveyard | EventZone::Exile))
                {
                    return Err(
                        "ReturnTriggeredCard requires graveyard and/or exile source zones".into(),
                    );
                }
                if *destination == TriggeredCardDestination::Hand
                    && (*tapped
                        || *controller != ReturnController::Owner
                        || !entry_counters.is_empty()
                        || set_types.is_some()
                        || *suspected)
                {
                    return Err("owner-hand return cannot specify battlefield-entry fields".into());
                }
                validate_entry_counters(entry_counters)?;
                if let Some(replacement) = set_types {
                    replacement.validate()?;
                }
            }
            SpellEffectKind::ExileSourceThenReturnTransformed { entry_counters, .. }
            | SpellEffectKind::PutAbilitySourceOntoBattlefield { entry_counters } => {
                validate_entry_counters(entry_counters)?;
            }
            SpellEffectKind::CreatureDealsDamageEqualToPower {
                power_multiplier: 0,
                ..
            } => {
                return Err("CreatureDealsDamageEqualToPower multiplier must be positive".into());
            }
            SpellEffectKind::RevealTopCard { filter, .. } => filter.validate()?,
            SpellEffectKind::RevealTopCardToHand => {}
            SpellEffectKind::ChoosePermanents {
                chooser,
                filter,
                min,
                max,
                constraints,
            } => {
                if *chooser == PlayerRecipient::EachOpponent {
                    return Err(
                        "permanent choice requires one deciding player or EachPlayer".into(),
                    );
                }
                if *chooser == PlayerRecipient::EachPlayer && (*min != 0 || !constraints.is_empty())
                {
                    return Err(
                        "an EachPlayer permanent choice is \"up to\" its maximum and unconstrained"
                            .into(),
                    );
                }
                if *max == 0 || min > max {
                    return Err("permanent choice requires 0 <= min <= max and max > 0".into());
                }
                filter.validate_target_constraints()?;
                filter.reject_ability_target_constraints()?;
                if !filter.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                }) {
                    return Err("permanent choice requires permanent-only filters".into());
                }
                if constraints.iter().any(|constraint| {
                    matches!(
                        constraint,
                        PermanentChoiceConstraint::EquipmentAttachableTo { .. }
                    )
                }) && !filter.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::AnyPermanent)
                        && leaf
                            .required_subtypes
                            .iter()
                            .any(|subtype| subtype == "Equipment")
                }) {
                    return Err(
                        "Equipment attachment choice constraints require an Equipment-only filter"
                            .into(),
                    );
                }
            }
            SpellEffectKind::MayBehold {
                who,
                choice_id,
                criterion,
                if_beheld,
            } => {
                if matches!(
                    who,
                    PlayerRecipient::EachOpponent
                        | PlayerRecipient::EachPlayer
                        | PlayerRecipient::AttackingOpponentsOfDefendingPlayer
                ) {
                    return Err("MayBehold requires exactly one deciding player".into());
                }
                choice_id.validate()?;
                criterion.validate()?;
                if if_beheld.is_empty() {
                    return Err("MayBehold requires at least one success effect".into());
                }
                for effect in if_beheld {
                    if effect.needs_target() || matches!(effect, SpellEffectKind::MayBehold { .. })
                    {
                        return Err(
                            "MayBehold success effects must be untargeted and non-nested".into(),
                        );
                    }
                    effect.validate(context)?;
                }
            }
            SpellEffectKind::CreateReflexiveTrigger { ability, .. } => {
                ability.validate_shape()?;
            }
            _ => {}
        }

        if let SpellEffectKind::Discard {
            quantity:
                crate::primitives::DiscardQuantity::Exact(0)
                | crate::primitives::DiscardQuantity::OptionalExact(0),
            ..
        } = self
        {
            return Err("Discard count must be at least 1".into());
        }
        if let SpellEffectKind::Discard {
            quantity: DiscardQuantity::UnlessOne { count, filter },
            ..
        } = self
        {
            if *count < 2 {
                return Err("Discard UnlessOne count must be at least 2".into());
            }
            filter.validate()?;
        }

        // CR 115: a source-bound ability effect is not targeting and only exists where there is
        // a source permanent — never in a spell's effect list.
        let animate_self = matches!(self, SpellEffectKind::AnimateSelf { .. });
        let source_bound = matches!(
            self,
            SpellEffectKind::PumpTarget {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::PutCounters {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::DoubleCounters {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Explore {
                subject: EffectSubject::Source,
            } | SpellEffectKind::Connive {
                subject: EffectSubject::Source,
                ..
            } | SpellEffectKind::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Subject(
                    EffectSubject::Source
                        | EffectSubject::AttachedObject
                        | EffectSubject::TriggerObject
                ),
                ..
            } | SpellEffectKind::RemoveCounters {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::RemoveAllCounters {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::PutCounterSnapshot {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::ApplyPermanentModifier {
                subject: EffectSubject::Source,
                ..
            } | SpellEffectKind::GrantKeywordChoice {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::GrantTriggeredAbility {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::CreateDelayedTrigger {
                subject: Some(
                    EffectSubject::Source
                        | EffectSubject::AttachedObject
                        | EffectSubject::TriggerObject,
                ),
                ..
            } | SpellEffectKind::AddTypes {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Regenerate {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::Untap {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::SetPrepared {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::SetSuspected {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::TurnFaceUp {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::BecomeSaddled {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::Tap {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::Fight {
                first: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Fight {
                second: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::Exile {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::PutInOwnersLibrary {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
                ..
            } | SpellEffectKind::Destroy {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::DestroyPreventingRegeneration {
                subject: EffectSubject::Source
                    | EffectSubject::AttachedObject
                    | EffectSubject::TriggerObject,
            } | SpellEffectKind::MoveCounter {
                from: CounterMoveSource::Source,
                ..
            } | SpellEffectKind::AttachSource { .. }
                | SpellEffectKind::ChangeSourceFace { .. }
                | SpellEffectKind::ReturnTriggeredCard {
                    reference: TriggeredCardReference::AbilitySource
                        | TriggeredCardReference::ExactTriggerObject
                        | TriggeredCardReference::TriggerObject,
                    ..
                }
                | SpellEffectKind::ApplyCombatRestriction {
                    scope: CombatRestrictionScope::Source,
                    ..
                }
                | SpellEffectKind::LoseLife {
                    who: PlayerRecipient::TriggerObjectController,
                    ..
                }
                | SpellEffectKind::DamagePlayer {
                    who: PlayerRecipient::TriggerObjectController,
                    ..
                }
                | SpellEffectKind::Mill {
                    who: PlayerRecipient::TriggerObjectController,
                    ..
                }
        ) || matches!(
            self,
            SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { subjects }
                if subjects.iter().any(|subject| matches!(subject, EffectSubject::Source))
        );
        if context == EffectContext::Spell && (animate_self || source_bound) {
            return Err(
                "source-bound effects are only valid on an activated or triggered ability, not a spell"
                    .into(),
            );
        }
        match self {
            SpellEffectKind::ChooseHandCards {
                action: HandCardAction::PutOntoBattlefield,
                ..
            } => Err("ChooseHandCards supports only discard or exile actions".into()),
            SpellEffectKind::ChooseHandCards {
                reveals: Some(reveals),
                chooser,
                visibility,
                ..
            } if *chooser != HandCardChooser::Controller
                || *visibility != HandChoiceVisibility::PublicReveal
                || matches!(reveals, Amount::Fixed(0))
                || reveals.card_result_filter().is_some()
                || reveals.uses_bound_card_result_count() =>
            {
                Err("ChooseHandCards reveals requires a positive or counted number of cards, a public reveal and the controller choosing".into())
            }
            // A random choice finishes without the parked choice that grants the permission.
            SpellEffectKind::ChooseHandCards {
                action,
                chooser,
                cast_permission: Some(_),
                ..
            } if *action != HandCardAction::Exile || *chooser == HandCardChooser::Random => Err(
                "ChooseHandCards cast_permission requires a chosen, exiled card".into(),
            ),
            SpellEffectKind::TargetPlayerGainsLife { target, .. }
            | SpellEffectKind::TargetPlayerLosesLife { target, .. }
            | SpellEffectKind::TargetPlayerBlights { target, .. }
            | SpellEffectKind::PoisonTargetUpToNine { target }
            | SpellEffectKind::PutPoisonCountersOnTargetPlayer { target, .. }
            | SpellEffectKind::DrainTarget { target, .. }
            | SpellEffectKind::MillTargetPlayer { target, .. }
            | SpellEffectKind::ExileCardsWithChosenName { target, .. }
            | SpellEffectKind::ChooseHandCards { target, .. } => {
                if matches!(self, Self::ExileCardsWithChosenName { max: 0, .. }) {
                    return Err("ExileCardsWithChosenName needs a positive maximum".into());
                }
                if target.is_player() {
                    Ok(())
                } else {
                    Err(format!(
                        "player-targeted effect requires AnyPlayer or OpponentPlayer kind, got {:?}",
                        target.kind
                    ))
                }
            }
            // CR 701.19/701.20: tapping and chosen-subject untapping act on permanents, never
            // players. A source subject is already constrained to a permanent ability above.
            SpellEffectKind::TapOrUntap { target }
            | SpellEffectKind::SkipNextUntap { target }
            | SpellEffectKind::PlayerGainsControl {
                permanents: target, ..
            }
            | SpellEffectKind::ExilePermanentsOrGraveyardCards {
                permanents: target, ..
            }
            | SpellEffectKind::ExchangeControl { targets: target }
            | SpellEffectKind::GainControl { target, .. } => {
                if let SpellEffectKind::PlayerGainsControl {
                    player: ControlRecipient::Target(player),
                    ..
                } = self
                {
                    if !player.is_player() {
                        return Err("PlayerGainsControl needs a player-only recipient".into());
                    }
                }
                if let SpellEffectKind::ExilePermanentsOrGraveyardCards { graveyard, .. } = self {
                    graveyard.validate()?;
                }
                if !target.is_permanent_only() {
                    Err(format!(
                        "permanent effect cannot target players, got {:?}",
                        target.kind
                    ))
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::Untap {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::SetPrepared {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::SetSuspected {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::TurnFaceUp {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::BecomeSaddled {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::Exile {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::PutInOwnersLibrary {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::DestroyPreventingRegeneration {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::Explore {
                subject: EffectSubject::Chosen(target),
            }
            | SpellEffectKind::Connive {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Subject(EffectSubject::Chosen(target)),
                ..
            } => {
                if !target.is_permanent_only() {
                    Err(format!(
                        "permanent effect cannot target players, got {:?}",
                        target.kind
                    ))
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::DoubleCounters {
                subject: EffectSubject::Chosen(target),
                ..
            } => {
                if !target.is_permanent_only() {
                    Err("DoubleCounters requires permanent-only targets".into())
                } else {
                    Ok(())
                }
            }
            // CR 122: counters go on permanents, never players.
            SpellEffectKind::PutCounters {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::RemoveCounters {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::RemoveAllCounters {
                subject: EffectSubject::Chosen(target),
                ..
            }
            | SpellEffectKind::PutCounterSnapshot {
                subject: EffectSubject::Chosen(target),
                ..
            } => {
                if !target.is_permanent_only() {
                    Err(format!(
                        "PutCounters cannot target players, got {:?}",
                        target.kind
                    ))
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::MoveCounter { from, to, .. } => {
                let from = match from {
                    CounterMoveSource::Source => None,
                    CounterMoveSource::Chosen(filter) => Some(filter.as_ref()),
                };
                if from.into_iter().chain([to]).all(ObjectFilter::is_permanent_only) {
                    Ok(())
                } else {
                    Err("MoveCounter moves counters between permanents only".into())
                }
            }
            // TargetPlayerSacrifices targets a player (kind must be AnyPlayer/OpponentPlayer),
            // and the sacrifice filter must select objects not players.
            SpellEffectKind::TargetPlayerSacrifices {
                target,
                filter,
                restriction,
            } => {
                filter.validate_characteristic_constraints()?;
                if *restriction == SacrificeRestriction::GreatestPower
                    && *filter != ObjectFilter::default_creature()
                {
                    return Err(
                        "GreatestPower sacrifice requires the unrestricted Creature filter".into(),
                    );
                }
                if !target.is_player() {
                    return Err(format!(
                        "TargetPlayerSacrifices.target must be AnyPlayer or OpponentPlayer, got {:?}",
                        target.kind
                    ));
                }
                if !filter.is_permanent_only() {
                    return Err(format!(
                        "TargetPlayerSacrifices.filter must select permanents, not players, got {:?}",
                        filter.kind
                    ));
                }
                if !filter.all_terminal_filters_match(|leaf| {
                    leaf.controller == TargetController::Any
                        && leaf.owner == super::TargetOwner::Any
                }) {
                    return Err(
                        "TargetPlayerSacrifices.filter cannot use an owner- or controller-relative target filter"
                            .into(),
                    );
                }
                if filter.has_source_relation() {
                    return Err(
                        "TargetPlayerSacrifices.filter cannot exclude the effect source".into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::ShuffleHandAndGraveyardIntoLibrary { who, .. } => {
                if matches!(who, PlayerRecipient::Controller | PlayerRecipient::EachPlayer) {
                    Ok(())
                } else {
                    Err("ShuffleHandAndGraveyardIntoLibrary.who must be Controller or EachPlayer".into())
                }
            }
            SpellEffectKind::DistributeCountersAmong {
                counter,
                count,
                filter,
            } => {
                counter.validate()?;
                filter.validate_characteristic_constraints()?;
                if *count == 0 || !filter.is_permanent_only() {
                    return Err(
                        "DistributeCountersAmong requires a positive count and a permanent filter"
                            .into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::ChooseAndSacrifice {
                players,
                count,
                filter,
                restriction,
                optional,
                or_discard,
                rounds,
            } => {
                if let Some(rounds) = rounds {
                    if !or_discard || *rounds == Amount::Fixed(0) {
                        return Err(
                            "ChooseAndSacrifice.rounds requires or_discard and a positive number"
                                .into(),
                        );
                    }
                    rounds.validate_effect(context)?;
                }
                if *or_discard
                    && (!optional
                        || *count != Some(Amount::Fixed(1))
                        || *restriction != SacrificeRestriction::None
                        || filter.tapped_for_source_keyword.is_some())
                {
                    return Err(
                        "ChooseAndSacrifice.or_discard requires an optional, unrestricted sacrifice of one permanent"
                            .into(),
                    );
                }
                // "Sacrifice a creature that saddled it" reads the resolving ability's own source,
                // so only its controller can be asked.
                let mut characteristics = filter.clone();
                if characteristics.tapped_for_source_keyword.take().is_some()
                    && (context != EffectContext::Ability
                        || *players != PlayerRecipient::Controller)
                {
                    return Err(
                        "ChooseAndSacrifice of a keyword payer requires an ability and its controller"
                            .into(),
                    );
                }
                characteristics.validate_characteristic_constraints()?;
                if !matches!(
                    players,
                    PlayerRecipient::Controller
                        | PlayerRecipient::EachOpponent
                        | PlayerRecipient::EachPlayer
                        | PlayerRecipient::EachPlayerWho { .. }
                        | PlayerRecipient::TargetedPlayer { .. }
                ) {
                    return Err(
                        "ChooseAndSacrifice.players must be Controller, EachOpponent, EachPlayer, EachPlayerWho, or TargetedPlayer"
                            .into(),
                    );
                }
                if *count == Some(Amount::Fixed(0)) {
                    return Err("ChooseAndSacrifice.count must be positive".into());
                }
                if let Some(count) = count {
                    count.validate_effect(context)?;
                    self.validate_targeted_player_amount(count)?;
                }
                if count.is_none() && !optional {
                    return Err("ChooseAndSacrifice of any number must be optional".into());
                }
                if *restriction == SacrificeRestriction::GreatestPower
                    && (*count != Some(Amount::Fixed(1)) || *filter != ObjectFilter::default_creature())
                {
                    return Err("GreatestPower sacrifice requires count 1 and the unrestricted Creature filter".into());
                }
                if !filter.is_permanent_only() {
                    return Err("ChooseAndSacrifice.filter must select permanents".into());
                }
                if !filter.all_terminal_filters_match(|leaf| {
                    leaf.controller == TargetController::Any
                        && leaf.owner == super::TargetOwner::Any
                        && leaf.excluded_objects.is_empty()
                }) {
                    return Err(
                        "ChooseAndSacrifice.filter cannot constrain controller, owner, or exclude objects"
                            .into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::ChoosePermanentsByTypeAndSacrificeRest {
                players,
                types,
                scope: _,
            } => {
                if !matches!(
                    players,
                    PlayerRecipient::EachOpponent | PlayerRecipient::EachPlayer
                ) {
                    return Err(
                        "ChoosePermanentsByTypeAndSacrificeRest.players must be EachOpponent or EachPlayer"
                            .into(),
                    );
                }
                if types.is_empty() {
                    return Err(
                        "ChoosePermanentsByTypeAndSacrificeRest.types must be nonempty".into(),
                    );
                }
                let mut seen = std::collections::HashSet::with_capacity(types.len());
                if types
                    .iter()
                    .any(|permanent_type| !seen.insert(*permanent_type))
                {
                    return Err(
                        "ChoosePermanentsByTypeAndSacrificeRest.types must be distinct".into(),
                    );
                }
                Ok(())
            }
            // Mass effects select objects, not players, and never use AnyTarget (which includes
            // players). Only Creature / AnyPermanent are honored by the engine.
            SpellEffectKind::DestroyAll { kind, .. }
            | SpellEffectKind::ExileAll { kind, .. }
            | SpellEffectKind::SacrificeAll { filter: kind, .. }
            | SpellEffectKind::ReturnAllToOwnersHand { kind }
            | SpellEffectKind::DamageAll { kind, .. }
            | SpellEffectKind::TapAll { filter: kind, .. }
            | SpellEffectKind::UntapAll { filter: kind, .. }
            | SpellEffectKind::RemoveAllFromCombat { filter: kind }
            | SpellEffectKind::ClearSuspectedAll { filter: kind, .. } => {
                kind.validate_characteristic_constraints()?;
                if !kind.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                }) {
                    return Err(format!(
                        "mass effect kind must be Creature or AnyPermanent, got {:?}",
                        kind.kind
                    ));
                }
                // Untargeted mass selection runs through `battlefield_objects_matching`, which has
                // no activating player to compare a controller against — controller scope belongs
                // in the effect's own `players` (RelativePlayerSet) or `CreatureScopeFilter`, not here.
                // Rejecting it beats silently ignoring it.
                if !kind.all_terminal_filters_match(|leaf| {
                    leaf.controller == TargetController::Any
                        && leaf.owner == super::TargetOwner::Any
                }) {
                    return Err(
                        "mass effect filter cannot use an owner or controller relationship; scope the effect with \
                         `players` (RelativePlayerSet) instead"
                            .into(),
                    );
                }
                if kind.has_source_relation() {
                    return Err("mass effect filter cannot exclude the effect source".into());
                }
                if let SpellEffectKind::DamageAll {
                    players,
                    and_target: Some(targeted),
                    ..
                } = self
                {
                    if targeted.amount == 0 {
                        return Err("DamageAll and_target amount must be positive".into());
                    }
                    if matches!(players, MassPlayerSet::TargetedPlayer { .. }) {
                        return Err(
                            "DamageAll and_target cannot join a targeted player scope".into()
                        );
                    }
                    targeted.target.validate_target_constraints()?;
                }
                if let SpellEffectKind::DamageAll {
                    players,
                    and_players: Some(and_players @ MassPlayerSet::TargetedPlayer { .. }),
                    ..
                } = self
                {
                    // One effect owns at most one player target group (targeted mass scope).
                    if and_players != players {
                        return Err(
                            "DamageAll and_players may target a player only as its `players` \
                             group"
                                .into(),
                        );
                    }
                }
                Ok(())
            }
            SpellEffectKind::GrantKeywordChoice { subject, choices } => {
                if choices.len() < 2
                    || choices
                        .iter()
                        .enumerate()
                        .any(|(i, kw)| choices[..i].contains(kw))
                {
                    return Err("keyword choice requires at least two distinct keywords".into());
                }
                SpellEffectKind::GrantKeywords {
                    subject: subject.clone(),
                    keywords: choices.clone(),
                }
                .validate(context)
            }
            SpellEffectKind::GrantKeywords { subject, keywords } => {
                if let EffectSubject::Chosen(target) = subject {
                    if !target.is_permanent_only() {
                        return Err(format!(
                            "GrantKeywords cannot target players, got {:?}",
                            target.kind
                        ));
                    }
                }
                if keywords.is_empty() {
                    Err("GrantKeywords requires at least one keyword".into())
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::GrantProtection {
                subject,
                protection,
                chooser,
            } => {
                match (chooser, protection) {
                    (PlayerRecipient::Controller, _)
                    | (
                        PlayerRecipient::ControllerOfTargetGroup { .. },
                        ProtectionGrant::Choose(_),
                    ) => {}
                    _ => {
                        return Err(
                            "GrantProtection's choice belongs to the controller or a target's controller"
                                .into(),
                        )
                    }
                }
                if let EffectSubject::Chosen(target) = subject {
                    if !target.is_permanent_only() {
                        return Err(format!(
                            "GrantProtection cannot target players, got {:?}",
                            target.kind
                        ));
                    }
                }
                if let ProtectionGrant::Choose(options) = protection {
                    if options.is_empty() {
                        return Err("protection choice requires at least one quality".into());
                    }
                    let unique = options.iter().collect::<std::collections::HashSet<_>>();
                    if unique.len() != options.len() {
                        return Err("protection choice repeats a quality".into());
                    }
                }
                Ok(())
            }
            SpellEffectKind::GrantTriggeredAbility {
                subject,
                ability,
                duration,
            } => {
                if !matches!(
                    duration,
                    ResolvingEffectDuration::UntilEndOfTurn | ResolvingEffectDuration::Indefinite
                ) {
                    return Err(
                        "GrantTriggeredAbility supports only end-of-turn or indefinite duration"
                            .into(),
                    );
                }
                if let EffectSubject::Chosen(target) = subject {
                    if !target.all_terminal_filters_match(|leaf| {
                        matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                    }) {
                        return Err(format!(
                            "GrantTriggeredAbility requires a permanent-only target, got {:?}",
                            target.kind
                        ));
                    }
                }
                if ability.trigger.is_delayed_only() {
                    return Err(
                        "GrantTriggeredAbility cannot use a delayed trigger condition".into(),
                    );
                }
                if matches!(ability.trigger, TriggerCondition::SagaChapter { .. }) {
                    return Err(
                        "Saga chapter triggers must be printed on an Enchantment Saga face".into(),
                    );
                }
                ability.reject_unowned_authored_program()?;
                ability.validate_shape()
            }
            SpellEffectKind::CreateDelayedTrigger {
                subject,
                affected_player,
                ability,
            } => {
                if ability.effect.contains(&Self::PhaseOutObservedObjects) {
                    if context != EffectContext::Ability
                        || !self.is_delayed_planeswalker_phase_out()
                    {
                        return Err("delayed planeswalker phasing requires its exact chosen-other-planeswalkers profile".into());
                    }
                    return ability.validate_delayed_phase_out_child();
                }
                if ability.trigger == TriggerCondition::WheneverWatchedObjectDealsCombatDamage {
                    return Err(
                        "watched combat damage requires its fixed next-turn draw profile".into(),
                    );
                }
                if let TriggerCondition::WheneverPlayerCastsSpell { ordinal, .. } = &ability.trigger
                {
                    if subject.is_some() || affected_player.is_some() || ordinal.is_some() {
                        return Err(
                            "a next-cast CreateDelayedTrigger has no subject, affected player or ordinal"
                                .into(),
                        );
                    }
                    return ability.validate_delayed_event_trigger();
                }
                if matches!(ability.trigger, TriggerCondition::WheneverControllerAttacks { .. }) {
                    if subject.is_some()
                        || affected_player.is_some()
                        || ability.trigger != TriggerCondition::ANY_CONTROLLER_ATTACK
                    {
                        return Err("a next-attack CreateDelayedTrigger is unfiltered and has no subject or affected player".into());
                    }
                    return ability.validate_delayed_event_trigger();
                }
                if let Some(EffectSubject::Chosen(target)) = subject {
                    if !target.all_terminal_filters_match(|leaf| {
                        matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                    }) {
                        return Err(format!(
                            "CreateDelayedTrigger requires a permanent-only target, got {:?}",
                            target.kind
                        ));
                    }
                }
                if subject.is_none()
                    && !matches!(
                        ability.trigger,
                        TriggerCondition::AtBeginningOfNextTurnUpkeep
                            | TriggerCondition::AtEndOfCombat
                            | TriggerCondition::AtBeginningOfThatCombat
                    )
                    && !Self::is_memory_jar_delayed(ability)
                {
                    return Err(
                        "subjectless CreateDelayedTrigger requires a next-turn upkeep, that-combat or end of combat condition"
                            .into(),
                    );
                }
                if matches!(subject, Some(EffectSubject::PreviousEffectObjects))
                    && (!matches!(ability.trigger, TriggerCondition::AtBeginningOfNextEndStep)
                        || ability.effect.as_slice() != [SpellEffectKind::ExileObservedObjects]
                        || ability.modal.is_some()
                        || ability.targeting.is_some()
                        || ability.may)
                {
                    return Err(
                        "PreviousEffectObjects delayed triggers require one next-end-step ExileObservedObjects effect"
                            .into(),
                    );
                }
                if affected_player
                    .is_some_and(|recipient| recipient != PlayerRecipient::ProgramInputPlayer)
                {
                    return Err(
                        "CreateDelayedTrigger affected_player requires an explicit ProgramInputPlayer".into(),
                    );
                }
                if subject.is_some() && ability.trigger == TriggerCondition::AtBeginningOfThatCombat
                {
                    return Err("AtBeginningOfThatCombat observes a phase, not a subject".into());
                }
                if !ability.trigger.is_delayed_only() {
                    return Err("CreateDelayedTrigger requires a delayed trigger condition".into());
                }
                if ability.while_condition.is_some() {
                    return Err("a delayed trigger has no while condition".into());
                }
                if ability.program.is_some() {
                    let spell_captured_player_profile = matches!(context, EffectContext::Spell)
                        && subject.is_none()
                        && matches!(affected_player, Some(PlayerRecipient::ProgramInputPlayer))
                        && matches!(
                            ability.trigger,
                            TriggerCondition::AtBeginningOfNextTurnUpkeep
                        );
                    // Its body reads the creating ability's source and captures nothing else.
                    let source_ability_profile = context == EffectContext::Ability
                        && subject.is_none()
                        && affected_player.is_none()
                        && ability.trigger == TriggerCondition::AtEndOfCombat;
                    if !matches!(subject, Some(EffectSubject::PreviousEffectObject))
                        && !spell_captured_player_profile
                        && !source_ability_profile
                    {
                        return Err(
                            "authored delayed programs require the exact PreviousEffectObject capture or an end of combat ability"
                                .into(),
                        );
                    }
                } else {
                    ability.reject_unowned_authored_program()?;
                }
                if matches!(subject, Some(EffectSubject::PreviousEffectObjects)) {
                    ability.validate_token_copy_cohort_shape()
                } else {
                    ability.validate_shape()
                }
            }
            SpellEffectKind::CreateWatchedCombatDamageDrawUntilNextTurn { target, ability } => {
                let expected = ObjectFilter {
                    kind: TargetKind::Creature,
                    ..Default::default()
                };
                if target != &expected
                    || ability.trigger != TriggerCondition::WheneverWatchedObjectDealsCombatDamage
                {
                    return Err("watched combat draw requires an unrestricted Creature target and its delayed-only combat condition".into());
                }
                if ability.program.is_some()
                    || ability.modal.is_some()
                    || ability.targeting.is_some()
                    || ability.may
                    || ability.intervening_if.is_some()
                    || ability.while_condition.is_some()
                    || ability.has_trigger_limit()
                {
                    return Err("watched combat draw child cannot have Program, modes, targets, optionality, conditions or trigger limits".into());
                }
                if !matches!(
                    ability.effect.as_slice(),
                    [SpellEffectKind::Draw {
                        who: PlayerRecipient::Controller,
                        count: Amount::Fixed(1)
                    }]
                ) {
                    return Err("watched combat draw requires exactly Draw(Controller, 1)".into());
                }
                ability
                    .trigger
                    .validate()
                    .and_then(|()| ability.validate_trigger_limit())?;
                ability.validate_shape()
            }
            SpellEffectKind::CreateRepeatingDelayedTrigger {
                damaged_player: None,
                duration: _,
                ability,
            } if matches!(
                ability.trigger,
                TriggerCondition::WheneverPlayerCastsSpell { .. }
            ) =>
            {
                ability.validate_delayed_event_trigger()
            }
            // "At the beginning of each combat this turn, untap all creatures that attacked this
            // turn" (Full Throttle).
            SpellEffectKind::CreateRepeatingDelayedTrigger {
                damaged_player: None,
                duration: RepeatingTriggerDuration::ThisTurn,
                ability,
            } if ability.trigger
                == (TriggerCondition::AtBeginningOfCombat {
                    player: CastTriggerPlayer::AnyPlayer,
                }) =>
            {
                if !matches!(ability.effect.as_slice(), [SpellEffectKind::UntapAll { .. }]) {
                    return Err(
                        "a beginning-of-combat CreateRepeatingDelayedTrigger requires UntapAll"
                            .into(),
                    );
                }
                ability.validate_delayed_event_trigger()
            }
            SpellEffectKind::CreateRepeatingDelayedTrigger {
                damaged_player,
                duration,
                ability,
            } => {
                if !duration.is_this_turn() {
                    return Err(
                        "only a spell-cast CreateRepeatingDelayedTrigger can outlast this turn"
                            .into(),
                    );
                }
                let creature_dies = ability.trigger
                    == TriggerCondition::WheneverCreatureDies {
                        controller: CastTriggerPlayer::AnyPlayer,
                        filter: Default::default(),
                    };
                // Jace, Cunning Castaway triggers once for each damaged player, Mistway Spy once for
                // each such creature. The observer reads no filter.
                let combat_damage = matches!(
                    &ability.trigger,
                    TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                        source_controller: CastTriggerPlayer::Controller,
                        damaged_player: CastTriggerPlayer::AnyPlayer,
                        filter,
                        cardinality: _,
                    } if *filter == super::PermanentEventFilter::default()
                );
                if !combat_damage && !creature_dies {
                    return Err(
                        "CreateRepeatingDelayedTrigger requires a controller-creature combat-damage-to-any-player, an unfiltered creature-dies or a spell-cast trigger".into(),
                    );
                }
                if damaged_player.is_some_and(|player| {
                    creature_dies || !matches!(player, PlayerRecipient::TargetedPlayer { .. })
                }) {
                    return Err(
                        "CreateRepeatingDelayedTrigger.damaged_player requires a combat-damage trigger and a TargetedPlayer".into(),
                    );
                }
                if ability.program.is_some()
                    || ability.modal.is_some()
                    || ability.targeting.is_some()
                    || ability.may
                    || ability.intervening_if.is_some()
                    || ability.while_condition.is_some()
                    || ability.has_trigger_limit()
                {
                    return Err(
                        "CreateRepeatingDelayedTrigger child ability cannot have a Program, modal, target, optionality, intervening-if, or trigger limit".into(),
                    );
                }
                if creature_dies {
                    if !matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::GainLife {
                            amount: Amount::Fixed(1..),
                            ..
                        }]
                    ) {
                        return Err(
                            "a creature-dies CreateRepeatingDelayedTrigger requires a fixed GainLife"
                                .into(),
                        );
                    }
                } else if matches!(
                    ability.trigger,
                    TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                        cardinality: CombatDamageTriggerCardinality::EachCreature,
                        ..
                    }
                ) {
                    if !matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::Investigate { .. }
                            | SpellEffectKind::CreateTokens {
                                who: PlayerRecipient::Controller,
                                count: Amount::Fixed(1..),
                                ..
                            }]
                    ) {
                        return Err(
                            "a per-creature CreateRepeatingDelayedTrigger requires Investigate or a fixed CreateTokens"
                                .into(),
                        );
                    }
                } else if !matches!(
                    ability.effect.as_slice(),
                    [
                        SpellEffectKind::Draw {
                            who: PlayerRecipient::Controller,
                            count: Amount::Fixed(1),
                        },
                        SpellEffectKind::Discard {
                            who: PlayerRecipient::Controller,
                            quantity: DiscardQuantity::Exact(1),
                        }
                    ]
                ) {
                    return Err(
                        "CreateRepeatingDelayedTrigger requires Draw(Controller, 1) then Discard(Controller, Exact(1))".into(),
                    );
                }
                ability
                    .trigger
                    .validate()
                    .and_then(|()| ability.validate_trigger_limit())?;
                ability.validate_shape()
            }
            SpellEffectKind::AddTypes { subject, addition } => {
                if let EffectSubject::Chosen(target) = subject {
                    if !target.all_terminal_filters_match(|leaf| {
                        matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                    }) {
                        return Err(format!(
                            "AddTypes requires a permanent-only target, got {:?}",
                            target.kind
                        ));
                    }
                    if addition.adds_creature_types()
                        && target.any_terminal_filter_matches(|leaf| {
                            leaf.kind == TargetKind::AnyPermanent
                        })
                        && !addition
                            .card_types
                            .contains(&super::PermanentTypeFilter::Creature)
                    {
                        return Err(
                            "AddTypes creature types require a Creature target or adding Creature"
                                .into(),
                        );
                    }
                }
                addition.validate()
            }
            SpellEffectKind::GrantKeywordsAllPermanents { filter, keywords } => {
                filter.validate_characteristic_constraints()?;
                if !filter.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                }) {
                    Err(format!(
                        "GrantKeywordsAllPermanents filter must be Creature or AnyPermanent, got {:?}",
                        filter.kind
                    ))
                } else if filter.any_terminal_filter_matches(|leaf| {
                    leaf.controller == TargetController::Opponent
                }) {
                    Err(
                        "GrantKeywordsAllPermanents does not support opponent scope; use the dedicated untargeted player scope"
                            .into(),
                    )
                } else if filter.has_source_relation() {
                    Err("GrantKeywordsAllPermanents filter cannot exclude the effect source".into())
                } else if keywords.is_empty() {
                    Err("GrantKeywordsAllPermanents requires at least one keyword".into())
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::ApplyCombatRestriction {
                scope, restriction, ..
            } => {
                restriction.validate()?;
                match scope {
                    // Program validation requires the created-token binding this scope reads.
                    CombatRestrictionScope::Source | CombatRestrictionScope::CreatedTokens => {
                        Ok(())
                    }
                    CombatRestrictionScope::Chosen(target) => {
                        if !target.is_permanent_only() {
                            Err(format!(
                                "ApplyCombatRestriction cannot target players, got {:?}",
                                target.kind
                            ))
                        } else {
                            Ok(())
                        }
                    }
                    CombatRestrictionScope::Matching(filter) => {
                        filter.validate_characteristic_constraints()?;
                        if filter.any_terminal_filter_matches(|leaf| {
                            leaf.excluded_objects
                                .contains(&super::TargetObjectExclusion::AttachedObject)
                        }) {
                            return Err(
                                "matching combat restrictions do not bind attachment identity"
                                    .into(),
                            );
                        }
                        if !filter
                            .all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
                        {
                            Err(format!(
                                "matching combat restriction requires Creature kind, got {:?}",
                                filter.kind
                            ))
                        } else {
                            Ok(())
                        }
                    }
                }
            }
            // CR 605.1a: a mana ability is an activated/triggered ability — never a spell. An
            // empty option set would produce nothing and is rejected as malformed.
            SpellEffectKind::ProduceMana {
                options,
                commander_color_identity,
                restriction,
                conditional,
            } => {
                if context == EffectContext::Spell {
                    return Err("ProduceMana is only valid on a mana ability, not a spell".into());
                }
                if options.is_empty() && !*commander_color_identity {
                    return Err("ProduceMana requires at least one mana option".into());
                }
                if *commander_color_identity
                    && (conditional.is_some()
                        || restriction.as_ref().is_some_and(|restriction| {
                            !restriction.supports_commander_color_identity_mana()
                        }))
                {
                    return Err(
                        "commander color identity mana supports only Path of Ancestry's unrestricted commander-type scry effect".into(),
                    );
                }
                if let Some(restriction) = restriction {
                    restriction.validate()?;
                }
                if let Some(conditional) = conditional {
                    conditional.condition.validate_without_self_entry_spell()?;
                    if conditional.options.is_empty() {
                        return Err(
                            "conditional ProduceMana requires at least one mana option".into()
                        );
                    }
                }
                Ok(())
            }
            SpellEffectKind::ProduceManaFromOpponentLands { options } => {
                if context == EffectContext::Spell {
                    return Err(
                        "ProduceManaFromOpponentLands is only valid on a mana ability, not a spell"
                            .into(),
                    );
                }
                if !options.is_empty() {
                    return Err(
                        "ProduceManaFromOpponentLands does not accept authored options".into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::ProduceManaForEach { count, options } => {
                if context == EffectContext::Spell {
                    return Err(
                        "ProduceManaForEach is only valid on a mana ability, not a spell"
                            .into(),
                    );
                }
                count.validate_mana_multiplier()?;
                if options.is_empty() {
                    return Err("ProduceManaForEach requires at least one option".into());
                }
                if options.iter().any(|amount| {
                    [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
                        .iter()
                        .filter(|&&count| count == 1)
                        .count()
                        != 1
                        || [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
                            .iter()
                            .any(|&count| count > 1)
                }) {
                    return Err(
                        "ProduceManaForEach options must each contain exactly one mana"
                            .into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::ProduceManaOfChosenColor {
                link_id,
                amount,
                restriction,
            } => {
                if context == EffectContext::Spell {
                    return Err(
                        "ProduceManaOfChosenColor is only valid on a mana ability, not a spell"
                            .into(),
                    );
                }
                if *amount == 0 {
                    return Err("ProduceManaOfChosenColor requires at least one mana".into());
                }
                link_id.validate()?;
                restriction
                    .as_ref()
                    .map_or(Ok(()), ManaSpendingRestriction::validate)
            }
            SpellEffectKind::ProduceManaForEachColorAmong { permanents } => {
                if context == EffectContext::Spell {
                    return Err(
                        "ProduceManaForEachColorAmong is only valid on a mana ability, not a spell"
                            .into(),
                    );
                }
                permanents.validate()
            }
            SpellEffectKind::ProduceSplitManaFromRemovedStorageCounters {
                first_color,
                second_color,
            } => {
                if context == EffectContext::Spell {
                    return Err(
                        "ProduceSplitManaFromRemovedStorageCounters is only valid on a mana ability, not a spell"
                            .into(),
                    );
                }
                if first_color == second_color {
                    return Err("split mana output requires two distinct colors".into());
                }
                Ok(())
            }
            SpellEffectKind::AddMana { amount, .. }
                if [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
                    .into_iter()
                    .all(|count| count == 0) =>
            {
                Err("AddMana requires at least one mana".into())
            }
            SpellEffectKind::Firebending { amount: 0 } => {
                Err("Firebending requires at least one mana (CR 702.189a)".into())
            }
            SpellEffectKind::AddChosenMana { options, .. } => {
                if options.len() < 2 {
                    return Err("AddChosenMana requires at least two options; use AddMana for a fixed amount".into());
                }
                if options.iter().any(|amount| {
                    [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
                        .into_iter()
                        .all(|count| count == 0)
                }) {
                    return Err("every AddChosenMana option must add at least one mana".into());
                }
                if options
                    .iter()
                    .enumerate()
                    .any(|(index, amount)| options[..index].contains(amount))
                {
                    return Err("AddChosenMana options must be distinct".into());
                }
                Ok(())
            }
            SpellEffectKind::CounterTargetSpell {
                unless_controller_pays: Some(_),
                unless_controller_pays_by_cast_cost: Some(_),
                ..
            } => Err("CounterTargetSpell payment forms are mutually exclusive".into()),
            // A declined soft-counter payment completes outside this instruction's executor. Only
            // graveyard and exile destinations finish without a further choice; a hand or
            // library destination may need a CR 903.9b commander choice there. No printed
            // soft counter returns or tucks the spell; Syncopate's exile is admitted.
            SpellEffectKind::CounterTargetSpell {
                unless_controller_pays,
                unless_controller_pays_by_cast_cost,
                destination,
                ..
            } if destination.is_owner_hand_or_library()
                && (unless_controller_pays.is_some()
                    || unless_controller_pays_by_cast_cost.is_some()) =>
            {
                Err("a soft CounterTargetSpell may send the countered spell only to its owner's graveyard or exile".into())
            }
            SpellEffectKind::CounterTargetSpell {
                unless_controller_pays_by_cast_cost: Some(conditional),
                ..
            } if conditional.if_selected == 0 || conditional.otherwise == 0 => {
                Err("receipt-conditioned CounterTargetSpell payments must be at least 1".into())
            }
            SpellEffectKind::CounterTargetSpell {
                unless_controller_pays: Some(Amount::Fixed(0)),
                ..
            } => Err("CounterTargetSpell unless_controller_pays must be at least 1".into()),
            SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost } => {
                cost.validate_ward_cost()
            }
            // Library searches use the resolution-interrupt machinery and are legal on spells
            // and nonmana abilities alike (Demonic Tutor, Evolving Wilds).
            SpellEffectKind::SearchLibrary {
                who,
                optional,
                count,
                filter,
                selection_constraint,
                slots,
                zones,
                destination,
                conditional_destination,
                ..
            } => {
                if matches!(
                    who,
                    PlayerRecipient::EachOpponent
                        | PlayerRecipient::EachPlayer
                        | PlayerRecipient::AttackingOpponentsOfDefendingPlayer
                ) {
                    return Err("SearchLibrary requires a single player recipient".into());
                }
                if slots.is_empty() && *count == Amount::Fixed(0) {
                    return Err("SearchLibrary requires a positive count".into());
                }
                if *selection_constraint == Some(SearchSelectionConstraint::SharedLandType)
                    && (*optional
                        || *count != Amount::Fixed(2)
                        || !slots.is_empty()
                        || !matches!(zones, SearchZoneSelection::Fixed(zones) if zones == &[CardSearchZone::Library])
                        || filter.as_ref().and_then(|filter| filter.card_type)
                            != Some(CardTypeFilter::BasicLand)
                        || *destination != (SearchDestination::Battlefield { tapped: true })
                        || conditional_destination.is_some())
                {
                    return Err("shared land type requires a mandatory two-basic library search to the battlefield tapped without slots, conditional count/destination, or result binding".into());
                }
                if !slots.is_empty() && (filter.is_some() || !matches!(count, Amount::Fixed(_))) {
                    return Err(
                        "SearchLibrary heterogeneous slots cannot combine with filter or a computed count"
                            .into(),
                    );
                }
                if count.cast_cost_amount().is_some_and(|conditional| {
                    conditional.if_selected == 0 || conditional.otherwise == 0
                }) {
                    return Err("SearchLibrary cast-cost counts must be positive".into());
                }
                if let Some(filter) = filter {
                    filter.validate()?;
                }
                let mut slot_ids = std::collections::HashSet::new();
                for slot in slots {
                    slot.slot_id.validate()?;
                    slot.presentation.validate()?;
                    if !slot_ids.insert(slot.slot_id.as_str()) {
                        return Err(format!(
                            "duplicate SearchLibrary slot id '{}'",
                            slot.slot_id
                        ));
                    }
                    slot.filter.validate()?;
                }
                zones.validate()?;
                if !slots.is_empty()
                    && !matches!(zones, SearchZoneSelection::Fixed(zones) if zones == &[CardSearchZone::Library])
                {
                    return Err(
                        "SearchLibrary heterogeneous slots currently require one player's library"
                            .into(),
                    );
                }
                if !slots.is_empty()
                    && (*destination != SearchDestination::Hand
                        || conditional_destination.is_some())
                {
                    return Err(
                        "SearchLibrary heterogeneous slots currently require an unconditional Hand destination"
                            .into(),
                    );
                }
                if let Some(conditional) = conditional_destination {
                    conditional.condition.validate_without_self_entry_spell()?;
                }
                if *destination == SearchDestination::ExileFaceDown
                    && (*who != PlayerRecipient::Controller
                        || *optional
                        || *count != Amount::Fixed(1)
                        || !slots.is_empty()
                        || !matches!(zones, SearchZoneSelection::Fixed(zones) if zones == &[CardSearchZone::Library])
                        || conditional_destination.is_some())
                {
                    return Err(
                        "ExileFaceDown requires the controller's mandatory one-card library search"
                            .into(),
                    );
                }
                if conditional_destination.as_ref().is_some_and(|conditional| {
                    conditional.destination == SearchDestination::ExileFaceDown
                }) {
                    return Err("ExileFaceDown cannot be a conditional destination".into());
                }
                if *destination == SearchDestination::BattlefieldTappedThenHand
                    && (*count != Amount::Fixed(2)
                        || !slots.is_empty()
                        || !matches!(zones, SearchZoneSelection::Fixed(zones) if zones == &[CardSearchZone::Library])
                        || conditional_destination.is_some())
                {
                    return Err(
                        "BattlefieldTappedThenHand requires an unconditional two-card library search"
                            .into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::ExileTopWithPlayPermission {
                player,
                count,
                granted_to,
                ..
            } => {
                if *granted_to == ExilePlayPermissionHolder::Controller
                    && *player == PlayerRecipient::Controller
                {
                    return Err(
                        "ExileTopWithPlayPermission already lets the controller play their own card"
                            .into(),
                    );
                }
                if matches!(count, Amount::Fixed(0)) {
                    return Err("ExileTopWithPlayPermission requires a positive count".into());
                }
                count.validate_effect(context)
            }
            SpellEffectKind::LookChooseBattlefield {
                count,
                filter,
                max_selected,
                ..
            } => {
                if *count == 0 {
                    return Err("LookChooseBattlefield requires a positive look count".into());
                }
                if *max_selected == 0 || *max_selected > *count {
                    return Err(
                        "LookChooseBattlefield max_selected must be positive and no greater than count"
                            .into(),
                    );
                }
                if !filter.proves_permanent_card() {
                    return Err(
                        "LookChooseBattlefield filter must match only permanent cards".into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::RevealTopPutRandomOntoBattlefield { count, filter } => {
                if *count == 0 {
                    return Err(
                        "RevealTopPutRandomOntoBattlefield requires a positive count".into(),
                    );
                }
                if !filter.proves_permanent_card() {
                    return Err(
                        "RevealTopPutRandomOntoBattlefield filter must match only permanent cards"
                            .into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::Hideaway { count, .. } => {
                if *count == 0 {
                    Err("Hideaway requires a positive look count".into())
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::ChaosWarp => Ok(()),
            SpellEffectKind::ExchangeArtifactWithGraveyard => Ok(()),
            SpellEffectKind::LookChooseToHand {
                count,
                filter,
                min,
                max,
                ..
            } => {
                let fixed_count_too_small =
                    matches!(count, Amount::Fixed(count) if *count == 0 || max > count);
                if fixed_count_too_small || *max == 0 || min > max {
                    return Err(
                        "LookChooseToHand requires 0 <= min <= max <= count and positive max"
                            .into(),
                    );
                }
                count.validate_effect(context)?;
                filter.as_ref().map_or(Ok(()), ZoneCardFilter::validate)
            }
            SpellEffectKind::LookChooseOneToHandRestToGraveyard { count } => {
                if *count == 0 {
                    Err("LookChooseOneToHandRestToGraveyard requires a positive count".into())
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::LookTopCardMayMove { filter, .. } => {
                filter.as_ref().map_or(Ok(()), ZoneCardFilter::validate)
            }
            SpellEffectKind::ChooseCard { .. } => self.validate_choose_card(),
            SpellEffectKind::PutMilledCardsIntoHand { filter } => filter.validate(),
            // CR 701.18: scry is legal on spells and on abilities alike (scry lands, Sensei's
            // Divining Top-style activations). Reject a useless literal zero; a dynamic amount
            // may evaluate to zero and then does nothing.
            SpellEffectKind::Scry { who, count } => {
                if matches!(count, Amount::Fixed(0)) {
                    Err("Scry requires a count of at least 1".into())
                } else if !matches!(
                    who,
                    PlayerRecipient::Controller | PlayerRecipient::TargetedPlayer { .. }
                ) {
                    Err("Scry is performed by its controller or one targeted player".into())
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::LibraryPartition {
                count,
                top_min,
                top_max,
                kind,
            } => {
                if *count == 0 {
                    return Err("LibraryPartition requires a count of at least 1".into());
                }
                if *top_min > *count {
                    return Err("LibraryPartition top_min cannot exceed count".into());
                }
                if top_max.is_some_and(|maximum| maximum < *top_min || maximum > *count) {
                    return Err("LibraryPartition top_max must be between top_min and count".into());
                }
                if *kind == LibraryPartitionKind::Surveil && (*top_min != 0 || top_max.is_some()) {
                    return Err(
                        "Surveil LibraryPartition must allow any number of cards on top".into(),
                    );
                }
                Ok(())
            }
            SpellEffectKind::ManifestDread => Ok(()),
            // CR 303.4a: an Aura may enchant an object or player. Keep mixed AnyTarget out until
            // a real card needs the additional recipient disambiguation surface.
            SpellEffectKind::AuraAttach { target } => {
                // The enchant restriction also holds while the Aura stays attached (CR 303.4c),
                // where nothing counts a limit.
                target.reject_ability_target_constraints()?;
                let object_only = target.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                });
                let player_only = target.all_terminal_filters_match(|leaf| {
                    matches!(
                        leaf.kind,
                        TargetKind::AnyPlayer | TargetKind::OpponentPlayer
                    )
                });
                if !object_only && !player_only {
                    Err("AuraAttach does not support mixed AnyTarget recipients".into())
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::AttachSource { target } => {
                if context == EffectContext::Spell {
                    Err("AttachSource is only valid on an activated or triggered ability".into())
                } else if !target.is_permanent_only() {
                    Err(format!(
                        "AttachSource cannot target players, got {:?}",
                        target.kind
                    ))
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::AttachEquipment {
                equipment,
                creature,
            } => {
                match equipment {
                    EffectSubject::Chosen(filter) => {
                        if !filter.all_terminal_filters_match(|leaf| {
                            leaf.kind == TargetKind::AnyPermanent
                                && leaf
                                    .required_subtypes
                                    .iter()
                                    .any(|subtype| subtype == "Equipment")
                        }) {
                            return Err(
                                "AttachEquipment equipment target must require Equipment".into()
                            );
                        }
                    }
                    EffectSubject::Source if context != EffectContext::Spell => {}
                    EffectSubject::PreviousEffectObject => {}
                    _ => {
                        return Err(
                            "AttachEquipment equipment must be Chosen or PreviousEffectObject"
                                .into(),
                        );
                    }
                }
                match creature {
                    EffectSubject::Chosen(filter)
                        if filter.all_terminal_filters_match(|leaf| {
                            leaf.kind == TargetKind::Creature
                        }) => {}
                    EffectSubject::PreviousEffectObject => {}
                    EffectSubject::PreviousEffectObjects
                        if matches!(equipment, EffectSubject::Source)
                            && context == EffectContext::Ability => {}
                    _ => {
                        return Err(
                            "AttachEquipment creature must be a creature-only Chosen target".into(),
                        );
                    }
                }
                Ok(())
            }
            SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { .. } => Ok(()),
            SpellEffectKind::DestroyTargets { targets } => {
                if targets.len() < 2 {
                    return Err("DestroyTargets requires at least two target filters".into());
                }
                targets.iter().try_for_each(|target| {
                    if !target.is_permanent_only() {
                        return Err(format!(
                            "DestroyTargets cannot target players, got {:?}",
                            target.kind
                        ));
                    }
                    target.validate_characteristic_constraints()
                })
            }
            // CR 702.6a: equip is an activated ability that only attaches to creatures you
            // control — never a spell effect, and the filter must be creature-typed.
            SpellEffectKind::Equip { target } => {
                if context == EffectContext::Spell {
                    Err("Equip is only valid on an activated ability, not a spell".into())
                } else if !target.is_permanent_only() {
                    Err(format!(
                        "Equip cannot target players, got {:?}",
                        target.kind
                    ))
                } else {
                    Ok(())
                }
            }
            SpellEffectKind::EquipPlaneswalker { .. } => Err(
                "EquipPlaneswalker is supported only as a direct activated ability effect".into(),
            ),
            _ => Ok(()),
        }
    }

    pub(crate) fn requires_attack_trigger(&self) -> bool {
        match self {
            Self::DamageAttackedPlayerOrPlaneswalker { .. } => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.requires_attack_trigger()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::requires_attack_trigger)
            }
            _ => false,
        }
    }

    pub(crate) fn requires_unblocked_opponent_attack_group(&self) -> bool {
        match self {
            Self::GiveControlOfSourceToAttackingPlayer => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.requires_unblocked_opponent_attack_group()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::requires_unblocked_opponent_attack_group),
            _ => false,
        }
    }

    pub(crate) fn contains_captured_spell_rebound_grant(&self) -> bool {
        fn triggered_ability_contains(ability: &TriggeredAbilityDef) -> bool {
            ability
                .effect
                .iter()
                .any(SpellEffectKind::contains_captured_spell_rebound_grant)
                || ability.modal.as_ref().is_some_and(|modal| {
                    modal
                        .modes
                        .iter()
                        .flat_map(|mode| &mode.effects)
                        .any(SpellEffectKind::contains_captured_spell_rebound_grant)
                })
        }

        fn activated_ability_contains(ability: &ActivatedAbilityDef) -> bool {
            ability
                .effect
                .iter()
                .any(SpellEffectKind::contains_captured_spell_rebound_grant)
                || ability.modal.as_ref().is_some_and(|modal| {
                    modal
                        .modes
                        .iter()
                        .flat_map(|mode| &mode.effects)
                        .any(SpellEffectKind::contains_captured_spell_rebound_grant)
                })
        }

        match self {
            Self::GrantCapturedSpellRebound => true,
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.contains_captured_spell_rebound_grant()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::contains_captured_spell_rebound_grant),
            Self::CreateReflexiveTrigger { ability, .. } => ability
                .effect
                .iter()
                .any(Self::contains_captured_spell_rebound_grant),
            Self::GrantTriggeredAbility { ability, .. }
            | Self::CreateTriggeredEmblem { ability, .. }
            | Self::CreateDelayedTrigger { ability, .. }
            | Self::CreateRepeatingDelayedTrigger { ability, .. }
            | Self::CreateWatchedCombatDamageDrawUntilNextTurn { ability, .. } => {
                triggered_ability_contains(ability)
            }
            Self::ApplyPermanentModifier {
                modifier: ResolvingPermanentModifier::GrantActivatedAbility(ability),
                ..
            } => activated_ability_contains(ability),
            _ => false,
        }
    }

    fn contains_engine_created_rebound_cast(&self) -> bool {
        self.contains_legacy_flat_signature(|effect| matches!(effect, Self::CastReboundedCard))
    }

    pub(crate) fn requires_triggering_spell_context(&self) -> bool {
        if self.contains_captured_spell_rebound_grant() {
            return true;
        }
        if self
            .amounts()
            .any(Amount::requires_triggering_spell_context)
        {
            return true;
        }
        match self {
            Self::CounterTriggeringSpell
            | Self::CopyTriggeringSpell { .. }
            | Self::TriggeringSpellEntersWithCounters { .. }
            | Self::BecomeCopy {
                copied: CopiedObject::TriggeringSpell,
                ..
            } => true,
            Self::Draw { who, .. } => *who == PlayerRecipient::EachOtherPlayerThanAffectedPlayer,
            Self::ConditionalCastCost { effect, .. } => effect.requires_triggering_spell_context(),
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .any(Self::requires_triggering_spell_context),
            Self::Conditional { condition, effect } => {
                condition.requires_triggering_spell_context()
                    || effect.requires_triggering_spell_context()
            }
            Self::SearchLibrary {
                conditional_destination: Some(conditional),
                ..
            } => conditional.condition.requires_triggering_spell_context(),
            Self::ProduceMana {
                conditional: Some(conditional),
                ..
            } => conditional.condition.requires_triggering_spell_context(),
            _ => false,
        }
    }

    /// Registry dependencies, including token makers inside supported effect wrappers.
    pub(crate) fn referenced_token_ids(&self) -> Vec<&str> {
        match self {
            Self::CreateTokens { token, .. }
            | Self::CreateAttackingTokens { token, .. }
            | Self::CreateAttachedTokens { token, .. } => {
                vec![token.as_str()]
            }
            Self::Investigate { .. } => vec![CLUE_TOKEN_ID],
            Self::GiveGift { gift } => gift.token_id().into_iter().collect(),
            Self::CreateTokenBatch { tokens } => tokens.iter().map(String::as_str).collect(),
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.referenced_token_ids()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld
                .iter()
                .flat_map(Self::referenced_token_ids)
                .collect(),
            Self::CreateReflexiveTrigger { ability, .. } => ability
                .effect
                .iter()
                .flat_map(Self::referenced_token_ids)
                .collect(),
            Self::GrantTriggeredAbility { ability, .. }
            | Self::CreateTriggeredEmblem { ability, .. }
            | Self::CreateDelayedTrigger { ability, .. } => ability
                .effect
                .iter()
                .chain(
                    ability
                        .modal
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects),
                )
                .flat_map(Self::referenced_token_ids)
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Counter quantities retain the outer battlefield source through nested effects and
    /// created triggers. Granted abilities instead bind to their recipient permanent.
    pub(crate) fn requires_source_counters(&self) -> bool {
        if self.amounts().any(Amount::requires_source_counters) {
            return true;
        }
        match self {
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.requires_source_counters()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::requires_source_counters)
            }
            Self::CreateReflexiveTrigger { ability, .. } => {
                ability.effect.iter().any(Self::requires_source_counters)
            }
            Self::CreateDelayedTrigger { ability, .. } => {
                ability.effect.iter().any(Self::requires_source_counters)
                    || ability
                        .modal
                        .iter()
                        .flat_map(|modal| &modal.modes)
                        .flat_map(|mode| &mode.effects)
                        .any(Self::requires_source_counters)
            }
            _ => false,
        }
    }

    /// Whether an amount of this effect reads its trigger's observed battlefield object.
    pub(crate) fn reads_trigger_object(&self) -> bool {
        if self.amounts().any(Amount::reads_trigger_object) {
            return true;
        }
        match self {
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.reads_trigger_object()
            }
            Self::MayBehold { if_beheld, .. } => if_beheld.iter().any(Self::reads_trigger_object),
            Self::SubjectDealsDamageEqualToPower { subject, .. } => {
                *subject == EffectSubject::TriggerObject
            }
            _ => false,
        }
    }

    /// Whether an amount of this effect itself reads the damage a shield prevented. The abilities
    /// it creates are checked by [`Self::schedules_damage_prevented_reader`].
    pub fn reads_damage_prevented_this_way(&self) -> bool {
        if self.amounts().any(Amount::reads_damage_prevented_this_way) {
            return true;
        }
        match self {
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.reads_damage_prevented_this_way()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::reads_damage_prevented_this_way)
            }
            _ => false,
        }
    }

    /// A delayed trigger for "at the beginning of that combat".
    pub(crate) fn watches_added_combat(&self) -> bool {
        matches!(self, Self::CreateDelayedTrigger { ability, .. }
            if ability.trigger == TriggerCondition::AtBeginningOfThatCombat)
    }

    pub(crate) fn compels_removed_attackers(&self) -> bool {
        matches!(
            self,
            Self::AdditionalCombatPhase {
                compels_removed_attackers: true,
                ..
            }
        )
    }

    /// A delayed trigger whose effects read the damage prevented by the shield created right
    /// before it.
    pub(crate) fn schedules_damage_prevented_reader(&self) -> bool {
        matches!(self, Self::CreateDelayedTrigger { ability, .. }
            if ability.reads_damage_prevented_this_way())
    }

    pub(crate) fn uses_trigger_event_count(&self) -> bool {
        if self.amounts().any(Amount::uses_trigger_event_count) {
            return true;
        }
        match self {
            Self::Conditional { effect, .. } | Self::ConditionalCastCost { effect, .. } => {
                effect.uses_trigger_event_count()
            }
            Self::MayBehold { if_beheld, .. } => {
                if_beheld.iter().any(Self::uses_trigger_event_count)
            }
            _ => false,
        }
    }
}

/// Serde default for `CopyTargetSpell.count` — the overwhelmingly common "make one copy".
fn one() -> u32 {
    1
}

/// Keeps ordinary counters' serialized shape unchanged.
fn is_default_spell_card_destination(destination: &SpellCardDestination) -> bool {
    *destination == SpellCardDestination::Graveyard
}

#[cfg(test)]
mod attachment_filter_tests {
    use super::*;

    #[test]
    fn attachment_filter_requires_unique_nonempty_kinds() {
        assert!(AttachmentFilter { kinds: vec![] }.validate().is_err());
        assert!(AttachmentFilter {
            kinds: vec![AttachmentKind::Aura, AttachmentKind::Aura],
        }
        .validate()
        .is_err());
        assert!(AttachmentFilter {
            kinds: vec![AttachmentKind::Aura, AttachmentKind::Equipment],
        }
        .validate()
        .is_ok());
    }
}

#[cfg(test)]
mod conditional_mass_untap_tests {
    use super::*;

    #[test]
    fn conditional_effect_accepts_untap_all() {
        let effect = SpellEffectKind::Conditional {
            condition: GameCondition::ActivePlayer {
                players: RelativePlayerSet::Opponents,
            },
            effect: Box::new(SpellEffectKind::UntapAll {
                players: MassPlayerSet::Controller,
                filter: ObjectFilter::default_creature(),
            }),
        };

        assert!(effect.validate(EffectContext::Spell).is_ok());
    }

    #[test]
    fn conditional_effect_accepts_direct_source_sacrifice() {
        let effect = SpellEffectKind::Conditional {
            condition: GameCondition::ActivePlayer {
                players: RelativePlayerSet::Opponents,
            },
            effect: Box::new(SpellEffectKind::Sacrifice {
                subject: EffectSubject::Source,
            }),
        };

        assert!(effect.validate(EffectContext::Ability).is_ok());
    }
}

#[cfg(test)]
mod program_input_count_flat_admission_tests {
    use super::*;

    fn program_input_count() -> Amount {
        Amount::Count(CountExpression::ProgramInputCount)
    }

    #[test]
    fn flat_program_input_counts_are_rejected_directly_and_when_nested() {
        let direct = [SpellEffectKind::DamagePlayer {
            amount: program_input_count(),
            who: PlayerRecipient::Controller,
        }];
        assert!(SpellEffectKind::validate_list(&direct)
            .unwrap_err()
            .contains("ProgramInputCount requires a direct typed Program input"));

        let wrong_recipient = [SpellEffectKind::DamagePlayer {
            amount: program_input_count(),
            who: PlayerRecipient::AffectedPlayer,
        }];
        assert!(SpellEffectKind::validate_list(&wrong_recipient)
            .unwrap_err()
            .contains("ProgramInputCount requires a direct typed Program input"));

        let nested = [SpellEffectKind::Draw {
            who: PlayerRecipient::EachPlayer,
            count: Amount::DivideRoundedDown {
                amount: Box::new(program_input_count()),
                divisor: 2,
            },
        }];
        assert!(SpellEffectKind::validate_list(&nested)
            .unwrap_err()
            .contains("ProgramInputCount requires a direct typed Program input"));

        let behold_success = [SpellEffectKind::MayBehold {
            who: PlayerRecipient::Controller,
            choice_id: ChoiceId::new("behold").unwrap(),
            criterion: super::BeholdCriterion {
                required_subtype: "Elf".to_string(),
            },
            if_beheld: vec![SpellEffectKind::DamagePlayer {
                amount: program_input_count(),
                who: PlayerRecipient::Controller,
            }],
        }];
        assert!(SpellEffectKind::validate_list(&behold_success)
            .unwrap_err()
            .contains("resolution MayBehold requires an authored Program"));
    }

    #[test]
    fn behold_criterion_projects_the_same_subtype_into_both_existing_filter_shapes() {
        for subtype in ["Dragon", "Elf", "Goblin", "Kithkin", "Merfolk"] {
            let criterion = super::BeholdCriterion {
                required_subtype: subtype.to_string(),
            };
            assert_eq!(
                criterion.hand_filter(),
                super::ZoneCardFilter {
                    required_subtypes: vec![subtype.to_string()],
                    ..super::ZoneCardFilter::default()
                }
            );
            assert_eq!(
                criterion.permanent_filter(),
                super::ObjectFilter {
                    kind: super::TargetKind::AnyPermanent,
                    controller: super::TargetController::You,
                    required_subtypes: vec![subtype.to_string()],
                    ..super::ObjectFilter::default()
                }
            );
            criterion.validate().expect("both derived filters validate");
        }
    }

    #[test]
    fn behold_criterion_rejects_an_empty_subtype_through_existing_filter_validation() {
        let criterion = super::BeholdCriterion {
            required_subtype: " \t ".to_string(),
        };
        assert!(criterion.validate().is_err());
    }
}

// ---------------------------------------------------------------------------
// Continuous effects (layer system, CR 613)
// ---------------------------------------------------------------------------

/// How long an impulse play permission lasts. The engine turns this into a concrete cleanup
/// turn instance when the permission is granted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExilePlayPermissionDuration {
    /// "Until the end of your next turn": ends in the cleanup step (CR 514.2) of the recipient's
    /// next turn (Clockwork Percussionist, Impossible Inferno, Burning Curiosity).
    #[default]
    UntilEndOfRecipientNextTurn,
    /// "You may play it this turn": ends in this turn's cleanup step (CR 514.2). Heroes for Hire,
    /// Professional Face-Breaker and Act on Impulse print this window.
    ThisTurn,
}

impl ExilePlayPermissionDuration {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Who may play the cards an [`SpellEffectKind::ExileTopWithPlayPermission`] exiled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExilePlayPermissionHolder {
    /// The player whose library the cards came from (Clockwork Percussionist).
    #[default]
    ExilingPlayer,
    /// The controller of the effect, whoever owns the cards (Knacksaw Clique; Grenzo, Havoc
    /// Raiser and Ragavan print the same grant with "cast").
    Controller,
}

impl ExilePlayPermissionHolder {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// CR 118.14 / 609.4b: how far an effect lets a player spend mana as though it were other mana.
/// The cost and the mana actually spent don't change, only which mana can pay which symbol. The
/// order is by strength, so two permissions that apply to one payment combine with `max`.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum ManaSpendPermission {
    /// Each symbol needs its own kind of mana.
    #[default]
    None,
    /// "As though it were mana of any color": `{C}` still needs colorless mana. Mycosynth
    /// Lattice for every payment, Thief of Sanity for one card.
    AnyColor,
    /// "Mana of any type can be spent": `{C}` accepts any mana as well. `{S}` still needs mana
    /// from a snow source (CR 107.4h). Cruelclaw's Heist and Hostage Taker.
    AnyType,
}

impl ManaSpendPermission {
    pub fn is_none(&self) -> bool {
        *self == Self::None
    }

    /// Whether any mana can pay this symbol, indexed W, U, B, R, G, C.
    pub fn covers(self, slot: usize) -> bool {
        match self {
            Self::None => false,
            Self::AnyColor => slot < 5,
            Self::AnyType => slot < 6,
        }
    }
}

/// How long an authored continuous effect created during resolution lasts. Controller-relative
/// wording is compiled to a concrete player id when the spell or ability resolves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolvingEffectDuration {
    Indefinite,
    UntilEndOfTurn,
    WhileSourceOnBattlefield,
    UntilControllerNextTurn,
}

fn default_power_multiplier() -> u32 {
    1
}

fn is_default_power_multiplier(multiplier: &u32) -> bool {
    *multiplier == 1
}

fn default_until_end_of_turn() -> ResolvingEffectDuration {
    ResolvingEffectDuration::UntilEndOfTurn
}

fn is_until_end_of_turn(duration: &ResolvingEffectDuration) -> bool {
    *duration == ResolvingEffectDuration::UntilEndOfTurn
}

/// A duration specialized to control-changing resolution effects. The conditional form snapshots
/// both the target and the controller's derived battlefield maximum exactly once as it resolves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GainControlDuration {
    UntilEndOfTurn,
    /// "Gain control of target ..." with no duration lasts as long as the permanent stays on the
    /// battlefield (CR 611.2a; Coveted Falcon).
    Indefinite,
    /// Resolving control lasts only while its ability controller retains control of the exact
    /// battlefield source incarnation. Used by Pyreswipe Hawk and Sower of Temptation.
    WhileYouControlSource,
    UntilEndOfControllerNextTurnIfBattlefieldMaximumGreaterThanTargetManaValue {
        filter: BattlefieldPermanentFilter,
    },
}

/// One safe layer operation available to a resolving spell or ability. This intentionally reuses
/// the typed layer parameters while excluding player effects, dynamic scopes, control changes,
/// and other continuous-effect kinds whose lifetime or reference player needs different rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolvingPermanentModifier {
    SetTypeLine(TypeLineReplacement),
    AddTypes(TypeLineAddition),
    /// Replace only creature subtypes, retaining card types and other subtype families.
    /// Vronos's Construct and Raging Ravine's Elemental animation share this layer operation.
    SetCreatureTypes(Vec<String>),
    /// CR 105.3 / 613.1e: replace every color. An empty list makes the permanent colorless.
    /// Metamorphic Blast's white Rabbit and Turn // Burn's red Weird share this layer operation.
    SetColors(Vec<Color>),
    SetBasePowerToughness {
        power: i64,
        toughness: i64,
    },
    GrantKeywords(Vec<Keyword>),
    /// Grant the removable nonkeyword ability used by Vronos's permanent animation.
    GrantCantBeBlocked,
    GrantActivatedAbility(Box<ActivatedAbilityDef>),
}

impl ResolvingPermanentModifier {
    fn validate(&self) -> Result<(), String> {
        match self {
            Self::SetTypeLine(replacement) => replacement.validate(),
            Self::AddTypes(addition) => addition.validate(),
            Self::SetCreatureTypes(types) => {
                if types.is_empty()
                    || types
                        .iter()
                        .any(|value| !crate::card_def::is_creature_type(value))
                    || types
                        .iter()
                        .enumerate()
                        .any(|(index, value)| types[..index].contains(value))
                {
                    return Err("resolving creature types require nonempty, distinct known creature subtypes".into());
                }
                Ok(())
            }
            Self::GrantCantBeBlocked => Ok(()),
            Self::SetColors(colors) => {
                if colors
                    .iter()
                    .enumerate()
                    .any(|(index, color)| colors[..index].contains(color))
                {
                    return Err("resolving colors must be distinct".into());
                }
                Ok(())
            }
            Self::SetBasePowerToughness { .. } => Ok(()),
            Self::GrantKeywords(keywords) => {
                if keywords.is_empty() {
                    return Err("resolving keyword grant requires at least one keyword".into());
                }
                let unique = keywords
                    .iter()
                    .copied()
                    .collect::<std::collections::HashSet<_>>();
                if unique.len() != keywords.len() {
                    return Err("resolving keyword grant requires distinct keywords".into());
                }
                Ok(())
            }
            Self::GrantActivatedAbility(ability) => {
                ability.reject_unowned_authored_program()?;
                if ability.intrinsic_land_mana {
                    return Err(
                        "intrinsic land mana cannot be an independently granted ability".into(),
                    );
                }
                if ability.source_zone != AbilitySourceZone::Battlefield {
                    return Err(
                        "a resolving permanent modifier can grant only a battlefield ability"
                            .into(),
                    );
                }
                ability.validate_shape()
            }
        }
    }
}

/// How long a materialized runtime effect lasts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectDuration {
    /// CR 611.2a: no stated duration. Earthbend from Badgermole and Rebellious Captives
    /// lasts across turns, independently of its source; Single scopes end on zone change.
    Indefinite,
    /// Expires at the next cleanup step (CR 514.2). One-shot effects created by a resolving
    /// spell or ability (Giant Growth, firebreathing) — independent of their source once made
    /// (CR 611.2g), so they persist even if the source permanent later leaves the battlefield.
    UntilEndOfTurn,
    /// "This combat": expires when the current combat phase ends (CR 511.3), including when the
    /// turn ends during combat (CR 725.1d).
    UntilEndOfCombat,
    /// CR 611.2a / 514.2: expires during the cleanup step of the named player's first actual turn
    /// after the effect was created. Capturing the turn instance makes inserted and skipped turns
    /// behave without predicting future turn order.
    UntilEndOfNextTurn {
        player: i32,
        created_turn_instance: u64,
    },
    /// A resolving layer-2 control effect whose duration ends permanently when its exact source
    /// incarnation is no longer controlled by the ability controller.
    WhileSourceControlledBy {
        source_object_id: u32,
        source_zone_change_generation: u64,
        controller: i32,
    },
    /// A continuous effect linked to a permanent remaining on the battlefield. This covers both
    /// static abilities (CR 604.3 / 611.3) and resolving effects with a "for as long as" duration
    /// (CR 611.2b). The engine drains it when that exact source leaves, not at cleanup. The source
    /// is identified by [`ContinuousEffect::source_id`].
    WhileSourceOnBattlefield,
    /// A zone-specific static ability, bound to its exact graveyard incarnation.
    /// This runtime lifetime cannot be authored as a resolving effect duration.
    WhileSourceInGraveyard,
    /// CR 500.4: expires as the named player's next turn begins, before any turn-begin action or
    /// priority. The player id is captured from the resolving controller, never authored in RON.
    UntilTurnStart(i32),
}

impl EffectDuration {
    /// Whether this duration ends in the cleanup step of `active_player`'s turn (CR 514.2).
    pub fn ends_at_cleanup(&self, active_player: i32, turn_instance: u64) -> bool {
        match self {
            // No combat outlives its turn, however the turn ended.
            Self::UntilEndOfTurn | Self::UntilEndOfCombat => true,
            Self::UntilEndOfNextTurn {
                player,
                created_turn_instance,
            } => *player == active_player && *created_turn_instance < turn_instance,
            _ => false,
        }
    }
}

/// How long a repeating delayed trigger keeps watching (CR 603.7b).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepeatingTriggerDuration {
    #[default]
    ThisTurn,
    /// "Until end of your next turn" (Season of the Bold).
    UntilEndOfYourNextTurn,
}

impl RepeatingTriggerDuration {
    pub fn is_this_turn(&self) -> bool {
        *self == Self::ThisTurn
    }
}

/// The kind of modification a continuous effect applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControllerReference {
    /// A controller fixed when a resolving spell or ability creates the effect.
    Fixed(i32),
    /// The current layer-2 controller of the continuous effect's battlefield source.
    SourceController,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ReturnController {
    #[default]
    Owner,
    AbilityController,
}

/// Who controls the cards [`SpellEffectKind::ReturnExiledCohort`] returns. Separate from
/// [`ReturnController`] because only that instruction can wait for a choice of player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CohortReturnController {
    #[default]
    Owner,
    /// "under an opponent's control" (Zuko, Conflicted): the ability's controller chooses one
    /// opponent as the cards return. The opponent isn't a target.
    OpponentOfYourChoice,
}

/// Who [`SpellEffectKind::PlayerGainsControl`] gives the permanents to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlRecipient {
    /// "target opponent": the instruction's first target group.
    Target(Box<ObjectFilter>),
    /// "choose another player": the controller chooses as the instruction resolves (CR 608.2d).
    /// The player isn't a target.
    AnotherPlayerOfYourChoice,
}

/// Event-bound returns used by Enduring Curiosity (battlefield), Spine of Ish Sah and Rancor (hand).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TriggeredCardDestination {
    #[default]
    Battlefield,
    Hand,
}

impl TriggeredCardDestination {
    fn is_battlefield(&self) -> bool {
        *self == Self::Battlefield
    }
}

/// Which card a return instruction follows: an event-bound card through its first zone change,
/// or an exact incarnation captured earlier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggeredCardReference {
    AbilitySource,
    /// The exact incarnation captured in the triggering context. Unlike `TriggerObject`, this
    /// does not advance through the observed zone change.
    ExactTriggerObject,
    TriggerObject,
    /// The exact post-move incarnation bound by an explicit Program input: an earlier `Exile`
    /// instruction's `ExiledObject` result in the same resolution. Like `ExactTriggerObject`, it
    /// does not advance through a zone change (CR 400.7). Momentary Blink and Cloudshift use it for
    /// "exile target creature you control, then return it"; a legacy effect list cannot bind it.
    PreviousEffectObject,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContinuousEffectKind {
    /// CR 613.1b layer 2 — change control of the affected permanent.
    Layer2Control {
        controller: ControllerReference,
    },
    /// CR 612.8 / 613.1c layer 3 — replace every name the affected object has.
    Layer3SetName(String),
    /// CR 205.1b / 613.1d layer 4 — retain the existing type line and append these values.
    Layer4AddTypes(TypeLineAddition),
    /// CR 205.1a / 613.1d layer 4 — replace all card types and subtypes, preserving supertypes.
    Layer4SetTypeLine(TypeLineReplacement),
    /// CR 205.1a / 613.1d: remove only Creature and its unshared correlated subtypes.
    Layer4RemoveCreature,
    /// CR 205.1a / 613.1d: remove only the Planeswalker card type while preserving other types.
    Layer4RemovePlaneswalker,
    /// CR 305.7 / 613.1d: retain card types, supertypes, and non-land subtypes; replace all land
    /// subtypes with one basic land type. The same rules operation suppresses printed/copiable
    /// abilities and supplies the type's intrinsic mana ability.
    Layer4SetBasicLandType(BasicLandType),
    /// CR 205.1b / 613.1d layer 4 — replace every creature type while retaining card types and
    /// unrelated subtypes. An empty list means the object loses all creature types. Frogify and
    /// Witness Protection exercise the nonempty form; Amoeboid Changeling exercises empty.
    Layer4SetCreatureTypes(Vec<String>),
    /// Duplicant's linked imprint sets only its creature subtypes in layer 4. The linked card is
    /// resolved from the exact source incarnation and acquired-pair occurrence at evaluation.
    DuplicantImprintCreatureTypes {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
    },
    /// CR 613.1e layer 5 — replace every color of the affected object.
    Layer5SetColors(Vec<Color>),
    /// CR 613 layer 6 — remove every ability with timestamp precedence. Unable to Scream,
    /// Kenrith's Transformation, and Darksteel Mutation share this layer operation.
    Layer6RemoveAllAbilities,
    /// CR 613.1f / 613.7: remove one keyword, however many instances the object has. A grant or
    /// keyword counter with a later timestamp still applies. Starforged Sword removes flying.
    Layer6RemoveKeyword(Keyword),
    /// CR 613 layer 7b — set base power and toughness before modifiers and counters.
    Layer7bSetPt {
        power: i64,
        toughness: i64,
    },
    /// Duplicant's linked imprint sets base P/T from the current Exile-zone characteristics of
    /// its latest still-exiled linked creature card, after that card's layer 4 values settle.
    DuplicantImprintBasePowerToughness {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
    },
    /// CR 613.4b: set only base power in layer 7b, preserving the current base toughness.
    /// PuPu UFO and Symmetry Sage exercise the source-count and fixed-value forms respectively.
    Layer7bSetPower {
        power: i64,
    },
    /// CR 613.4b: set only base toughness in layer 7b, preserving the current base power
    /// (Maha, Its Feathers Night).
    Layer7bSetToughness {
        toughness: i64,
    },
    /// CR 101.2: affected permanents can't undergo this change, whether a special action
    /// (CR 116.2b) or an effect would make it.
    ProhibitPermanentChange(ProhibitedPermanentChange),
    /// CR 602.5: affected permanents retain their activated abilities, but players can't begin
    /// activating them while this rule-changing effect applies.
    ProhibitActivatedAbilities,
    /// CR 613 layer 7c — modifying effects (+N/+N, -N/-N).
    PtModify {
        delta_power: i32,
        delta_toughness: i32,
    },
    /// CR 613 layer 7c dynamic P/T modifier from a dependency-free public count. Battlefield
    /// counts use pre-layer-7 type/subtype and physical-state facts; graveyard counts read derived
    /// graveyard characteristics (CR 604.3). Emitted for self, attached and creature scopes.
    PtModifyByCount {
        count: CountExpression,
        power_per_match: i32,
        toughness_per_match: i32,
    },
    /// CR 613 layer 6 — grant a keyword ability to affected permanents. Covers lords
    /// (Goblin Chieftain → Haste), pump sorceries (Overrun → Trample), and any
    /// "creatures you control gain [keyword] until end of turn" effect.
    Layer6AddKeyword(Keyword),
    /// A resolved grant of "This creature can't be blocked", removed by later ability removal.
    Layer6AddCantBeBlocked,
    /// A one-layer grant generated by a static ability, distinct from resolved keyword grants.
    /// Removing its generating ability suppresses it regardless of emission timestamp; its
    /// retained record restores on suppression expiry and binds the source's exact incarnation.
    Layer6AddKeywordFromStatic {
        keyword: Keyword,
        source_zone_change: u64,
    },
    /// CR 613.1f / 702.16: grant one parameterized protection ability.
    Layer6AddProtection(ProtectionQuality),
    /// CR 113.10 / 613.1f: grant an ordinary activated ability to the affected permanent.
    GrantActivatedAbility(Box<ActivatedAbilityDef>),
    /// CR 113.10 / 613.1f: the affected permanent has the activated abilities of matching cards in
    /// these players' graveyards, relative to the source's controller. Read live.
    GrantActivatedAbilitiesOfGraveyardCards {
        players: RelativePlayerSet,
        filter: Box<ZoneCardFilter>,
    },
    /// CR 613.1f: grant an ordinary triggered ability to the affected permanent.
    GrantTriggeredAbility(Box<TriggeredAbilityDef>),
    CombatRestriction(CombatRestriction),
    /// CR 502.3: the affected permanent is excluded from its controller's normal untap-step
    /// turn-based action. This does not prohibit other spells or abilities from untapping it.
    DoesntUntapDuringUntapStep,
    /// CR 502.3: the affected permanent is excluded from its controller's normal untap-step
    /// action unless the source-relative live condition holds.
    DoesntUntapDuringUntapStepUnless(Box<GameCondition>),
    /// Absolute prohibition shared by Blossombind and Frozen in Ice.
    ProhibitUntap,
    /// CR 613.11 / 702.3: ignore only Defender while checking whether this creature may attack.
    /// The creature retains Defender for every other rules and display query.
    AttackAsThoughWithoutDefender,
    /// CR 305.2 (rule-changing effect): the affected player may play `count` additional lands
    /// this turn. A static ability (Exploration, Oracle of Mul Daya) keeps one for as long as
    /// its source has the ability; a resolving `ExtraLandPlaysThisTurn` (Explore, Summer Bloom)
    /// makes one that ends in this turn's cleanup step.
    ExtraLandPlays(u32),
    /// CR 702.11: the affected player can't be the target of spells or abilities their opponents
    /// control. Read only by player targeting, so attachments and untargeted effects ignore it.
    PlayerHexproof,
    /// CR 708.5: the affected player may look at face-down creatures they don't control.
    LookAtFaceDownCreatures,
    /// CR 101.2 / 601.3: the players this selects, relative to the affected player who made the
    /// rule, can't cast matching spells.
    ProhibitSpellCasts(super::SpellCastProhibition),
}

#[cfg(test)]
mod issue_187_base_pt_tests {
    use super::*;

    #[test]
    fn source_relative_base_pt_requires_an_ability_source() {
        let effect = SpellEffectKind::SetBasePowerToughness {
            target: ObjectFilter {
                kind: TargetKind::Creature,
                ..Default::default()
            },
            power: BasePowerToughnessValue::Source(PowerToughnessCharacteristic::Power),
            toughness: BasePowerToughnessValue::Source(PowerToughnessCharacteristic::Toughness),
        };
        assert!(effect.validate(EffectContext::Ability).is_ok());
        assert_eq!(
            effect.validate(EffectContext::Spell),
            Err("source-relative base P/T values require a permanent ability source".into())
        );
    }
}

#[cfg(test)]
mod pupu_ufo_effect_validation_tests {
    use super::*;
    use crate::primitives::{
        CastOrdinalScope, CastTriggerPlayer, Cohort, CohortAggregate, SpellCastFilter,
        SpellManaSpentComparison,
    };

    fn source_power(amount: Amount) -> SpellEffectKind {
        SpellEffectKind::SetSourceBasePower { amount }
    }

    fn source_power_using_triggering_spell_context() -> SpellEffectKind {
        source_power(Amount::Conditional {
            condition: GameCondition::TriggeringSpellManaSpent {
                comparison: SpellManaSpentComparison::AtLeast(4),
            },
            when_true: 2,
            otherwise: 0,
        })
    }

    fn activated_source_power(effect: SpellEffectKind) -> ActivatedAbilityDef {
        ActivatedAbilityDef {
            keyword: None,
            ability_id: AbilityId::new("spell_context_probe").unwrap(),
            presentation: crate::AbilityPresentation::Fallback,
            intrinsic_land_mana: false,
            source_zone: AbilitySourceZone::Battlefield,
            costs: vec![],
            cost_modifiers: vec![],
            effect: vec![effect],
            program: None,
            modal: None,
            targeting: None,
            timing: Default::default(),
            conditions: vec![],
            activation_limit: None,
        }
    }

    fn triggered_source_power(
        trigger: TriggerCondition,
        effect: SpellEffectKind,
    ) -> TriggeredAbilityDef {
        TriggeredAbilityDef {
            ability_id: AbilityId::new("spell_context_probe").unwrap(),
            presentation: crate::AbilityPresentation::Fallback,
            trigger,
            effect: vec![effect],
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
        }
    }

    #[test]
    fn source_base_power_cannot_be_authored_as_a_spell() {
        let effect = source_power(Amount::Fixed(1));
        assert!(effect.validate(EffectContext::Ability).is_ok());
        assert!(effect.validate(EffectContext::Spell).is_err());
    }

    #[test]
    fn source_base_power_accepts_any_valid_battlefield_count_filter() {
        let effect = source_power(Amount::Count(CountExpression::Cohort {
            cohort: Cohort::Battlefield(BattlefieldPermanentFilter {
                any_of: None,
                controllers: RelativePlayerSet::Opponents,
                exclude_source: false,
                matching: Box::new(crate::primitives::ObjectFilter {
                    kind: crate::primitives::TargetKind::Creature,
                    ..crate::primitives::ObjectFilter::default()
                }),
            }),
            aggregate: CohortAggregate::Count,
        }));

        assert!(effect.validate(EffectContext::Ability).is_ok());
        assert!(SpellEffectKind::validate_list(&[effect]).is_ok());
    }

    #[test]
    fn source_base_power_rejects_unbound_previous_mill_and_program_counts() {
        for (amount, expected) in [
            (
                Amount::Count(CountExpression::CardResultCharacteristicSum {
                    filter: CardResultFilter {
                        source: CardResultSource::PreviousEffect,
                        action: CardResultAction::Mill,
                        players: RelativePlayerSet::Controller,
                        card_type: None,
                        required_designations: Vec::new(),
                    },
                    characteristic: ObjectCharacteristic::ManaValue,
                }),
                "PreviousEffect references require an authored Program",
            ),
            (
                Amount::Count(CountExpression::ProgramInputCount),
                "ProgramInputCount requires a direct typed Program input",
            ),
        ] {
            let effect = source_power(amount);
            assert!(effect.validate(EffectContext::Ability).is_ok());
            assert!(SpellEffectKind::validate_list(&[effect])
                .unwrap_err()
                .contains(expected));
        }
    }

    #[test]
    fn source_base_power_event_count_requires_a_trigger_that_supplies_it() {
        let event_count_effect = source_power(Amount::EventCount);
        let activated = ActivatedAbilityDef {
            keyword: None,
            ability_id: AbilityId::new("event_count_probe").unwrap(),
            presentation: crate::AbilityPresentation::Fallback,
            intrinsic_land_mana: false,
            source_zone: AbilitySourceZone::Battlefield,
            costs: vec![],
            cost_modifiers: vec![],
            effect: vec![event_count_effect.clone()],
            program: None,
            modal: None,
            targeting: None,
            timing: Default::default(),
            conditions: vec![],
            activation_limit: None,
        };
        assert!(activated
            .validate_shape()
            .unwrap_err()
            .contains("activated abilities cannot reference a trigger event's count"));

        let triggered = |trigger| TriggeredAbilityDef {
            ability_id: AbilityId::new("event_count_probe").unwrap(),
            presentation: crate::AbilityPresentation::Fallback,
            trigger,
            effect: vec![event_count_effect.clone()],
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
        };
        assert!(triggered(TriggerCondition::WhenSelfEntersBattlefield)
            .validate_shape()
            .unwrap_err()
            .contains(
                "trigger-event count requires a trigger that supplies a committed cardinality"
            ));
        assert!(
            triggered(TriggerCondition::WheneverControllerUntapsOneOrMorePermanents)
                .validate_shape()
                .is_ok()
        );
    }

    #[test]
    fn source_base_power_conditional_triggering_spell_context_rejects_activated_abilities() {
        let activated = activated_source_power(source_power_using_triggering_spell_context());

        assert!(activated
            .validate_shape()
            .unwrap_err()
            .contains("activated abilities cannot reference triggering-spell context"));
    }

    #[test]
    fn source_base_power_conditional_triggering_spell_context_accepts_spell_cast_triggers() {
        let spell_cast_trigger = TriggerCondition::WheneverPlayerCastsSpell {
            caster: CastTriggerPlayer::Controller,
            filter: SpellCastFilter::default(),
            ordinal: None,
            ordinal_scope: CastOrdinalScope::AllSpells,
        };
        let triggered = triggered_source_power(
            spell_cast_trigger,
            source_power_using_triggering_spell_context(),
        );

        assert!(triggered.validate_shape().is_ok());
    }

    #[test]
    fn source_base_power_conditional_triggering_spell_context_rejects_nonmatching_triggers() {
        let triggered = triggered_source_power(
            TriggerCondition::WhenSelfEntersBattlefield,
            source_power_using_triggering_spell_context(),
        );

        assert!(triggered
            .validate_shape()
            .unwrap_err()
            .contains("triggering-spell context requires WheneverPlayerCastsSpell"));
    }

    #[test]
    fn a_partial_hand_reveal_requires_a_public_controller_choice() {
        let parse = |fields: &str| -> SpellEffectKind {
            ron::from_str(&format!(
                "ChooseHandCards(action: Discard, count: 1, target: (kind: AnyPlayer), {fields})"
            ))
            .expect("effect parses")
        };
        let valid = "chooser: Controller, visibility: PublicReveal, reveals: Some(3)";
        assert_eq!(parse(valid).validate(EffectContext::Spell), Ok(()));
        for invalid in [
            "chooser: Controller, visibility: PublicReveal, reveals: Some(0)",
            "chooser: Controller, reveals: Some(3)",
            "visibility: PublicReveal, reveals: Some(3)",
            "chooser: Random, visibility: PublicReveal, reveals: Some(3)",
            "chooser: Controller, visibility: PublicReveal, \
             reveals: Some(Count(CardsMatchingResult(filter: (source: PreviousEffect, action: Discard, players: Controller))))",
        ] {
            assert!(
                parse(invalid).validate(EffectContext::Spell).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn generic_hand_targeting_cannot_use_the_battlefield_entry_action() {
        let effect = SpellEffectKind::ChooseHandCards {
            action: HandCardAction::PutOntoBattlefield,
            count: Amount::Fixed(1),
            target: ObjectFilter::default(),
            chooser: HandCardChooser::AffectedPlayer,
            card_filter: Some(CardTypeFilter::Land),
            optional: true,
            visibility: HandChoiceVisibility::PrivateLook,
            cast_permission: None,
            reveals: None,
        };
        assert_eq!(
            effect.validate(EffectContext::Spell),
            Err("ChooseHandCards supports only discard or exile actions".into())
        );
    }
}

#[cfg(test)]
mod issue_513_graveyard_return_context_tests {
    use super::*;

    fn fixed_return(players: RelativePlayerSet) -> SpellEffectKind {
        SpellEffectKind::ReturnAllGraveyardPermanents {
            players,
            filter: ZoneCardFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..Default::default()
            },
        }
    }

    #[test]
    fn fixed_graveyard_return_can_be_a_loyalty_ability_effect() {
        assert!(
            fixed_return(RelativePlayerSet::All)
                .validate(EffectContext::Ability)
                .is_ok(),
            "Liliana Vess's -8 is an activated ability, not a spell instruction"
        );
    }

    #[test]
    fn fixed_graveyard_return_accepts_only_controller_or_all_scopes_in_spell_and_ability_contexts()
    {
        for players in [RelativePlayerSet::Controller, RelativePlayerSet::All] {
            assert!(fixed_return(players).validate(EffectContext::Spell).is_ok());
            assert!(fixed_return(players)
                .validate(EffectContext::Ability)
                .is_ok());
        }

        for players in [
            RelativePlayerSet::Opponents,
            RelativePlayerSet::TargetedPlayer {
                group_index: 0,
                kind: TargetKind::OpponentPlayer,
            },
        ] {
            assert!(fixed_return(players)
                .validate(EffectContext::Spell)
                .is_err());
            assert!(fixed_return(players)
                .validate(EffectContext::Ability)
                .is_err());
        }
    }

    #[test]
    fn fixed_graveyard_return_requires_an_explicit_scope_and_x_bounded_return_stays_spell_only() {
        assert!(ron::from_str::<SpellEffectKind>(
            "ReturnAllGraveyardPermanents(filter: (card_type: Some(Creature)))"
        )
        .is_err());

        let x_bounded = SpellEffectKind::ReturnAllGraveyardPermanentsWithManaValueX {
            comparison: XManaValueComparison::AtMost,
            filter: ZoneCardFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..Default::default()
            },
        };
        assert!(x_bounded.validate(EffectContext::Spell).is_ok());
        assert!(x_bounded.validate(EffectContext::Ability).is_err());
    }
}

#[cfg(test)]
mod issue_276_power_damage_tests {
    use super::*;

    fn power_damage_effect(target: ObjectFilter) -> SpellEffectKind {
        SpellEffectKind::CreatureDealsDamageEqualToPower {
            source: ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..Default::default()
            },
            target,
            power_multiplier: 1,
        }
    }

    #[test]
    fn power_damage_allows_exact_creature_or_planeswalker_target_union() {
        let target = ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::NotYou,
            permanent_types: vec![
                PermanentTypeFilter::Creature,
                PermanentTypeFilter::Planeswalker,
            ],
            ..Default::default()
        };
        assert!(power_damage_effect(target)
            .validate(EffectContext::Spell)
            .is_ok());
    }

    #[test]
    fn power_damage_rejects_non_exact_target_unions() {
        for target in [
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Creature],
                ..Default::default()
            },
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![
                    PermanentTypeFilter::Planeswalker,
                    PermanentTypeFilter::Creature,
                ],
                ..Default::default()
            },
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![
                    PermanentTypeFilter::Creature,
                    PermanentTypeFilter::Planeswalker,
                    PermanentTypeFilter::Artifact,
                ],
                ..Default::default()
            },
        ] {
            assert!(power_damage_effect(target)
                .validate(EffectContext::Spell)
                .is_err());
        }
    }
}

#[cfg(test)]
mod issue_158_predicate_tests {
    use super::*;
    use crate::primitives::{Cohort, CohortAggregate};

    #[test]
    fn richer_public_predicates_validate_composable_filters() {
        let union = GameCondition::Quantity {
            count: CountExpression::battlefield(
                BattlefieldPermanentFilter {
                    any_of: Some(vec![
                        BattlefieldPermanentFilter {
                            any_of: None,
                            controllers: RelativePlayerSet::Controller,
                            exclude_source: false,
                            matching: Box::new(crate::primitives::ObjectFilter {
                                kind: crate::primitives::TargetKind::AnyPermanent,
                                permanent_types: vec![crate::primitives::PermanentTypeFilter::Land],
                                ..crate::primitives::ObjectFilter::default()
                            }),
                        },
                        BattlefieldPermanentFilter {
                            any_of: None,
                            controllers: RelativePlayerSet::Controller,
                            exclude_source: false,
                            matching: Box::new(crate::primitives::ObjectFilter {
                                kind: crate::primitives::TargetKind::AnyPermanent,
                                required_subtypes: vec!["Treefolk".into()],
                                ..crate::primitives::ObjectFilter::default()
                            }),
                        },
                    ]),
                    controllers: RelativePlayerSet::Controller,
                    exclude_source: false,
                    matching: Box::new(crate::primitives::ObjectFilter {
                        kind: crate::primitives::TargetKind::AnyPermanent,
                        ..crate::primitives::ObjectFilter::default()
                    }),
                },
                CohortAggregate::DistinctNames,
            ),
            min: Some(7),
            max: None,
        };
        assert!(union.validate().is_ok());

        let graveyard = GameCondition::Quantity {
            count: CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: Some(ZoneCardFilter {
                        required_subtypes: vec!["Lesson".into()],
                        ..Default::default()
                    }),
                },
                aggregate: CohortAggregate::Count,
            },
            min: Some(1),
            max: None,
        };
        assert!(graveyard.validate().is_ok());

        let tapped = GameCondition::Quantity {
            count: CountExpression::BattlefieldCreatures {
                filter: BattlefieldCreatureCountFilter {
                    controllers: RelativePlayerSet::Controller,
                    matching: Box::new(crate::primitives::ObjectFilter {
                        kind: crate::primitives::TargetKind::Creature,
                        tapped: Some(true),
                        ..crate::primitives::ObjectFilter::default()
                    }),
                    ..Default::default()
                },
            },
            min: Some(2),
            max: None,
        };
        assert!(tapped.validate().is_ok());
    }

    #[test]
    fn committed_turn_predicates_validate_typed_bounds_and_identity() {
        let conditions = [
            GameCondition::Quantity {
                count: CountExpression::CardsDrawnThisTurn {
                    players: RelativePlayerSet::Controller,
                },
                min: Some(2),
                max: None,
            },
            GameCondition::Quantity {
                count: CountExpression::DeclaredAttackers {
                    players: RelativePlayerSet::Controller,
                    filter: Box::new(PermanentEventFilter {
                        required_subtypes: vec!["Spacecraft".into()],
                        ..Default::default()
                    }),
                },
                min: Some(1),
                max: None,
            },
            GameCondition::Quantity {
                count: CountExpression::PermanentsEnteredThisTurn {
                    controllers: RelativePlayerSet::Controller,
                    filter: Box::new(PermanentEventFilter {
                        permanent_type: Some(PermanentTypeFilter::Artifact),
                        required_subtypes: vec![],
                        exclude_source: false,
                        ..Default::default()
                    }),
                },
                min: Some(1),
                max: None,
            },
            GameCondition::Quantity {
                count: CountExpression::SourceCounterCount {
                    counter: CounterKind::MinusOneMinusOne,
                },
                min: Some(1),
                max: None,
            },
            GameCondition::ObjectWasDealtDamageThisTurn {
                object: ConditionObjectRef::ChosenTarget {
                    group_index: 0,
                    target_index: 0,
                },
            },
        ];
        for condition in conditions {
            condition.validate().expect("valid issue #158 condition");
        }
    }
}

#[cfg(test)]
mod activated_x_mana_value_limit_tests {
    use super::Amount;
    use super::{EffectContext, ManaValueLimit, ObjectFilter, SpellEffectKind};

    #[test]
    fn old_exile_all_ron_defaults_the_new_limit_to_none() {
        let effect: SpellEffectKind =
            ron::from_str("ExileAll(kind: (kind: AnyPermanent))").expect("legacy RON parses");
        let SpellEffectKind::ExileAll {
            max_mana_value_limit,
            ..
        } = effect
        else {
            panic!("legacy RON retains the ExileAll operation");
        };
        assert_eq!(max_mana_value_limit, None);
    }

    #[test]
    fn dynamic_limit_variants_remain_closed_to_their_own_effect_consumers() {
        let exile = |limit| SpellEffectKind::ExileAll {
            kind: ObjectFilter::default_creature(),
            max_mana_value_limit: Some(limit),
            until_source_leaves: false,
        };
        let hand_entry = |limit| SpellEffectKind::PutPermanentFromHand {
            filter: None,
            max_mana_value: Some(limit),
            up_to_count: Amount::Fixed(1),
            tapped: false,
            tapped_and_attacking: None,
        };

        assert!(exile(ManaValueLimit::ActivatedAbilityX)
            .validate(EffectContext::Ability)
            .is_ok());
        assert!(exile(ManaValueLimit::TriggerObject)
            .validate(EffectContext::Ability)
            .unwrap_err()
            .contains("supports only ActivatedAbilityX"));
        assert!(hand_entry(ManaValueLimit::TriggerObject)
            .validate(EffectContext::Ability)
            .is_ok());
        assert!(hand_entry(ManaValueLimit::ActivatedAbilityX)
            .validate(EffectContext::Ability)
            .unwrap_err()
            .contains("supports only TriggerObject"));
    }

    #[test]
    fn hand_entry_is_valid_in_spells_and_can_enter_tapped() {
        let effect: SpellEffectKind = ron::from_str(
            "PutPermanentFromHand(filter: Some((card_type: Some(Land))), tapped: true)",
        )
        .expect("tapped entry is an authored field");
        for context in [EffectContext::Spell, EffectContext::Ability] {
            assert_eq!(effect.validate(context), Ok(()));
        }
        assert_eq!(
            ron::from_str::<SpellEffectKind>(&ron::to_string(&effect).unwrap()).unwrap(),
            effect
        );
        let untapped: SpellEffectKind =
            ron::from_str("PutPermanentFromHand(filter: Some((card_type: Some(Land))))").unwrap();
        assert_ne!(effect, untapped, "omitting the flag enters untapped");
        let bounded: SpellEffectKind =
            ron::from_str("PutPermanentFromHand(max_mana_value: Some(TriggerObject))").unwrap();
        assert!(
            bounded.validate(EffectContext::Spell).is_err(),
            "a spell has no trigger object"
        );
        let attacking: SpellEffectKind = ron::from_str(
            "PutPermanentFromHand(tapped_and_attacking: Some((card_type: Some(Enchantment))))",
        )
        .unwrap();
        assert_eq!(attacking.validate(EffectContext::Ability), Ok(()));
        for invalid in [
            "PutPermanentFromHand(up_to_count: 2, tapped_and_attacking: Some((card_type: Some(Enchantment))))",
            "PutPermanentFromHand(tapped_and_attacking: Some(()))",
        ] {
            let effect: SpellEffectKind = ron::from_str(invalid).unwrap();
            assert!(effect.validate(EffectContext::Ability).is_err(), "{invalid}");
        }
    }

    #[test]
    fn authored_hand_entry_maximum_survives_typed_round_trip() {
        let effect: SpellEffectKind = ron::from_str(
            "PutPermanentFromHand(filter: None, max_mana_value: None, up_to_count: 7)",
        )
        .expect("the hand-entry maximum is a supported authored field");
        let serialized = ron::to_string(&effect).expect("effect serializes to RON");
        let probe: SerializedHandEntry =
            ron::from_str(&serialized).expect("serialized effect retains the authored maximum");

        let SerializedHandEntry::PutPermanentFromHand {
            filter,
            max_mana_value,
            up_to_count,
            tapped,
        } = probe;
        assert_eq!(filter, None);
        assert_eq!(max_mana_value, None);
        assert_eq!(up_to_count, 7);
        assert!(!tapped);
    }

    #[test]
    fn old_hand_entry_ron_defaults_to_one_and_authored_domain_is_closed() {
        let legacy: SpellEffectKind =
            ron::from_str("PutPermanentFromHand(filter: None, max_mana_value: None)")
                .expect("legacy hand-entry RON parses");
        assert!(matches!(
            legacy,
            SpellEffectKind::PutPermanentFromHand {
                up_to_count: Amount::Fixed(1),
                ..
            }
        ));

        let hand_entry = |up_to_count| SpellEffectKind::PutPermanentFromHand {
            filter: None,
            max_mana_value: None,
            up_to_count: Amount::Fixed(up_to_count),
            tapped: false,
            tapped_and_attacking: None,
        };
        for up_to_count in 1..=7 {
            assert!(hand_entry(up_to_count)
                .validate(EffectContext::Ability)
                .is_ok());
        }
        for up_to_count in [0, 8] {
            assert!(hand_entry(up_to_count)
                .validate(EffectContext::Ability)
                .unwrap_err()
                .contains("up_to_count must be in 1..=7"));
        }
    }

    #[test]
    fn revealed_top_unmatched_default_preserves_old_serialization_and_optional_policy_roundtrips() {
        let old: SpellEffectKind =
            ron::from_str("RevealTopCard(filter:(card_type:Some(Creature)))").unwrap();
        let explicit: SpellEffectKind =
            ron::from_str("RevealTopCard(filter:(card_type:Some(Creature)),unmatched:KeepTop)")
                .unwrap();
        assert_eq!(old, explicit);
        let canonical = ron::to_string(&old).unwrap();
        assert!(!canonical.contains("unmatched"));
        assert_eq!(canonical, ron::to_string(&explicit).unwrap());
        let optional: SpellEffectKind = ron::from_str(
            "RevealTopCard(filter:(card_type:Some(Creature)),unmatched:MayPutBottom)",
        )
        .unwrap();
        assert_ne!(old, optional);
        assert_eq!(
            ron::from_str::<SpellEffectKind>(&ron::to_string(&optional).unwrap()).unwrap(),
            optional
        );
        let drawn: SpellEffectKind =
            ron::from_str("RevealTopCard(filter:(card_type:Some(Artifact)),matched:Draw)").unwrap();
        assert_eq!(
            ron::from_str::<SpellEffectKind>(&ron::to_string(&drawn).unwrap()).unwrap(),
            drawn
        );
    }

    #[test]
    fn mana_spend_filter_names_the_zones_a_spell_may_be_cast_from() {
        for (filter, described) in [
            (
                "(cast_from:[Graveyard,Exile,Library,Command])",
                "a spell from anywhere other than your hand",
            ),
            (
                "(card_type:Some(Artifact),cast_from:[Exile])",
                "an artifact spell from exile",
            ),
        ] {
            let filter: super::ManaSpendFilter = ron::from_str(filter).unwrap();
            filter.validate().unwrap();
            assert_eq!(
                filter.fallback_spell_description().to_lowercase(),
                described
            );
        }
        for rejected in ["()", "(cast_from:[Exile,Exile])"] {
            let filter: super::ManaSpendFilter = ron::from_str(rejected).unwrap();
            assert!(filter.validate().is_err(), "{rejected}");
        }
    }

    #[derive(serde::Deserialize)]
    enum SerializedHandEntry {
        PutPermanentFromHand {
            filter: Option<()>,
            max_mana_value: Option<()>,
            up_to_count: u32,
            tapped: bool,
        },
    }
}

#[cfg(test)]
mod counter_distribution_tests {
    use super::SpellEffectKind;

    #[test]
    fn fixed_counter_distribution_has_a_distinct_typed_quantity() {
        let effect: SpellEffectKind = ron::from_str(
            "DistributeCounters(counter:PlusOnePlusOne,count:3,subject:Chosen((kind:Creature)))",
        )
        .expect("fixed counter distribution is a typed effect, separate from damage");
        let serialized = ron::to_string(&effect).unwrap();
        assert!(serialized.starts_with("DistributeCounters("));
        assert!(serialized.contains("count:3"));
        assert_eq!(
            ron::from_str::<SpellEffectKind>(&serialized).unwrap(),
            effect,
        );
    }

    #[test]
    fn counter_distribution_is_closed_to_direct_battlefield_ability_owners() {
        use crate::primitives::ActivatedAbilityDef;
        const ABILITY: &str = r#"(ability_id:"distribution", presentation:Fallback, costs:[Loyalty(-3)], effect:[
            DistributeCounters(counter:PlusOnePlusOne,count:3,subject:Chosen((kind:Creature))),
            GrantKeywords(subject:Chosen((kind:Creature)),keywords:[Vigilance])
        ], targeting:Some((groups:[(min:0,max:3,prompt:"Choose creatures",effect_indices:[0,1])])))"#;
        let ability: ActivatedAbilityDef = ron::from_str(ABILITY).unwrap();
        ability.validate_shape().unwrap();
        // The Earth Crystal pays mana and taps.
        let paid = ABILITY.replace("costs:[Loyalty(-3)]", "costs:[Mana(\"{1}\"),Tap]");
        ron::from_str::<ActivatedAbilityDef>(&paid)
            .unwrap()
            .validate_shape()
            .unwrap();
        for changed in [
            ABILITY.replace("count:3", "count:0"),
            // Every target must be able to receive a counter.
            ABILITY.replace("count:3", "count:2"),
            ABILITY.replace("kind:Creature", "kind:AnyPlayer"),
            ABILITY.replace(
                "presentation:Fallback",
                "presentation:Fallback,source_zone:Hand",
            ),
            ABILITY.replace(
                "presentation:Fallback",
                "presentation:Fallback,source_zone:Graveyard",
            ),
        ] {
            let invalid: ActivatedAbilityDef = ron::from_str(&changed).unwrap();
            assert!(invalid.validate_shape().is_err(), "{changed}");
        }
        // Omnivorous Flytrap: a trigger announces its division as it is put on the stack.
        use crate::primitives::TriggeredAbilityDef;
        let trigger = ABILITY.replace("costs:[Loyalty(-3)]", "trigger:WhenSelfEntersBattlefield");
        let valid: TriggeredAbilityDef = ron::from_str(&trigger).unwrap();
        valid.validate_shape().unwrap();
        for changed in [
            trigger.replace("count:3", "count:2"),
            trigger.replace("kind:Creature", "kind:AnyPlayer"),
            trigger.replace(
                "GrantKeywords(subject:Chosen((kind:Creature)),keywords:[Vigilance])",
                "DistributeCounters(counter:PlusOnePlusOne,count:3,subject:Chosen((kind:Creature)))",
            ),
        ] {
            let invalid: TriggeredAbilityDef = ron::from_str(&changed).unwrap();
            assert!(invalid.validate_shape().is_err(), "{changed}");
        }
        // Ability modes, Programs and nested instructions never inherit this exception. A spell's
        // own list or mode does, through its registry and modal validation.
        assert!(ability.effect[0]
            .validate(super::EffectContext::Spell)
            .is_err());
        assert!(ability.effect[0]
            .validate(super::EffectContext::Ability)
            .is_err());
    }

    #[test]
    fn spells_and_spell_modes_own_one_direct_counter_distribution() {
        use crate::CardRegistry;
        // Synchronized Charge prints the plain form; Abzan Charm prints it as one mode.
        const LIST: &str = r#"[DistributeCounters(counter:PlusOnePlusOne,count:2,subject:Chosen((kind:Creature))),GainLife(amount:1,who:Controller)]"#;
        const TARGETING: &str = r#"Some((groups:[(min:1,max:2,effect_indices:[0])]))"#;
        let accepts = |types: &str, body: &str| {
            let card = format!(
                r#"(id:"fixture",name:"Fixture",face_id:"fixture",mana_cost:"{{G}}",types:{types},{body})"#
            );
            CardRegistry::from_chunks_and_tokens(&[&card], &[]).is_ok()
        };
        let plain = format!("spell_effect:{LIST},targeting:{TARGETING}");
        let modal = format!(
            r#"modal_spell:Some((min_modes:1,max_modes:1,modes:[(mode_id:"mode_01",presentation:Fallback,effects:{LIST},targeting:{TARGETING}),
            (mode_id:"mode_02",presentation:Fallback,effects:[GainLife(amount:1,who:Controller)])]))"#
        );
        let distribution =
            "DistributeCounters(counter:PlusOnePlusOne,count:2,subject:Chosen((kind:Creature)))";
        for body in [&plain, &modal] {
            assert!(accepts(r#"["Sorcery"]"#, body), "{body}");
            for invalid in [
                body.replace("count:2", "count:0"),
                body.replace("max:2", "max:3"),
                body.replace("kind:Creature", "kind:AnyPlayer"),
                // Two divisions in one list.
                body.replace(
                    "GainLife(amount:1,who:Controller)]",
                    &format!("{distribution}]"),
                ),
                // A nested instruction.
                body.replace(
                    distribution,
                    &format!("Conditional(condition:SourceTapped,effect:{distribution})"),
                ),
            ] {
                assert!(!accepts(r#"["Sorcery"]"#, &invalid), "{invalid}");
            }
        }
        // A mode of an ability still has no announced division.
        let ability_mode = format!(
            r#"power:1,toughness:1,triggered_abilities:[(ability_id:"t",presentation:Fallback,
            trigger:WhenSelfEntersBattlefield,effect:[],{modal})]"#
        )
        .replace("modal_spell:", "modal:");
        assert!(!accepts(r#"["Creature"]"#, &ability_mode));
        assert!(accepts(
            r#"["Creature"]"#,
            &ability_mode.replace(
                distribution,
                "PutCounters(counter:PlusOnePlusOne,count:2,subject:Chosen((kind:Creature)))"
            )
        ));
    }
}

#[cfg(test)]
mod targeted_poison_emblem_tests {
    use super::{EffectContext, SpellEffectKind};

    const EMBLEM: &str = r#"CreateTriggeredEmblem(
        emblem_id:"synthetic_targeted_poison_emblem",display_name:"Synthetic Targeted Poison Emblem",
        ability:(ability_id:"emblem_01",presentation:Fallback,
            trigger:WheneverPlayerCastsSpell(caster:Controller,
                filter:(any_of:Some([(card_type:Some(Creature)),(card_type:Some(Planeswalker))])),
                ordinal:None,ordinal_scope:AllSpells),
            effect:[PutPoisonCountersOnTargetPlayer(count:2,target:(kind:OpponentPlayer))]))"#;

    #[test]
    fn fixed_poison_has_one_required_controller_chosen_player_group() {
        let effect: SpellEffectKind =
            ron::from_str("PutPoisonCountersOnTargetPlayer(count:3,target:(kind:AnyPlayer))")
                .unwrap();
        let effects = vec![effect];
        crate::primitives::TargetSchema::compile(&effects, None).unwrap();
        for bounds in [(0, 1), (1, 2), (2, 2)] {
            let text = format!(
                "(groups:[(min:{},max:{},prompt:\"Choose\",effect_indices:[0])])",
                bounds.0, bounds.1
            );
            let targeting = ron::from_str(&text).unwrap();
            assert!(
                crate::primitives::TargetSchema::compile(&effects, Some(&targeting)).is_err(),
                "{text}"
            );
        }
    }

    #[test]
    fn fixed_poison_fallback_uses_player_counter_wording() {
        let effect: SpellEffectKind =
            ron::from_str("PutPoisonCountersOnTargetPlayer(count:2,target:(kind:OpponentPlayer))")
                .unwrap();
        assert_eq!(
            crate::primitives::presentation::simple_effects(&[effect]),
            Some("Target opponent gets 2 poison counters.".into())
        );
    }

    #[test]
    fn creature_or_planeswalker_cast_emblem_has_one_closed_targeted_poison_profile() {
        let effect: SpellEffectKind = ron::from_str(EMBLEM)
            .expect("targeted poison is a typed fixed-quantity player-counter instruction");
        effect.validate(EffectContext::Ability).unwrap();
        assert!(effect.validate_capability_frame("CardProgram").is_err());
        assert!(effect
            .validate_capability_frame("modal ability or spell modes")
            .is_err());
        for changed in [
            EMBLEM.replace("count:2", "count:3"),
            EMBLEM.replace("kind:OpponentPlayer", "kind:AnyPlayer"),
            EMBLEM.replace("caster:Controller", "caster:Opponent"),
            EMBLEM.replace("ordinal:None", "ordinal:Some(1)"),
            EMBLEM.replace("card_type:Some(Planeswalker)", "card_type:Some(Artifact)"),
            EMBLEM.replace(
                "ability_id:\"emblem_01\"",
                "ability_id:\"emblem_01\",may:true",
            ),
        ] {
            let invalid: SpellEffectKind = ron::from_str(&changed).unwrap();
            assert!(
                invalid.validate(EffectContext::Ability).is_err(),
                "{changed}"
            );
        }
        assert!(effect.validate(EffectContext::Spell).is_err());
    }

    #[test]
    fn fixed_poison_leaf_supports_any_player_but_rejects_zero_and_permanents() {
        for (count, kind, valid) in [
            (2, "OpponentPlayer", true),
            (3, "AnyPlayer", true),
            (0, "AnyPlayer", false),
            (2, "Creature", false),
        ] {
            let text =
                format!("PutPoisonCountersOnTargetPlayer(count:{count},target:(kind:{kind}))");
            let effect: SpellEffectKind = ron::from_str(&text).unwrap();
            assert_eq!(effect.validate(EffectContext::Ability).is_ok(), valid);
            assert_eq!(effect.validate(EffectContext::Spell).is_ok(), valid);
            assert!(effect.validate_capability_frame("CardProgram").is_err());
            let nested = SpellEffectKind::Conditional {
                condition: crate::primitives::GameCondition::ControllerLibraryEmpty,
                effect: Box::new(effect),
            };
            assert!(nested.validate(EffectContext::Ability).is_err());
        }
    }
}
