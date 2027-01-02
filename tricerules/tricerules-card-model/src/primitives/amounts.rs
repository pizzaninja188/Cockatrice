//! Count, amount, and life-value expressions shared by effects and costs.

use super::*;
use serde::de::{EnumAccess, MapAccess, SeqAccess, VariantAccess};
use serde::ser::SerializeStructVariant;
use serde::{Deserialize, Serialize};
use std::fmt;

super::count_wire::count_expression_enum! {
/// A typed count; public game-state leaves are shared by [`Amount`] consumers, while cast
/// receipts are read only where an exact cast is in scope. Keeping the counted quantity
/// separate from the effect lets entry replacements, life gain, damage, P/T modifiers, and token
/// creation share one authoritative evaluator.
pub enum CountExpression {
    /// Chalice's intrinsic entry reads the number of payments of its linked Multikicker
    /// ability. This is casting history, not the current source's counters or mana value.
    CastCostPaymentCount { cost: CastCostOptionRef },
    /// The distinct colors of mana actually spent to cast this object (sunburst, CR 702.44a,
    /// and the converge ability word, CR 207.2c). One receipt serves every reader of the same
    /// cast: the entering object's intrinsic replacement (Pentad Prism, Rancorous Archaic), the
    /// resolving spell itself (Together as One), and the abilities of the permanent that spell
    /// became, keyed by that permanent incarnation. An uncast copy, a free cast and a permanent
    /// that was never this spell all read zero (CR 707.10).
    ManaColorsSpentToCast,
    /// The amount of mana actually spent to cast this object, including additional costs and cost
    /// increases, read from the same receipt and in the same places as `ManaColorsSpentToCast`.
    /// Freestrider Commando's entry asks whether it is zero; Memory Deluge and Molten Note count it.
    ManaSpentToCast,
    /// The distinct colors of mana actually spent to cast the spell whose cast event created
    /// this triggered ability (Magmablood Archaic). Captured with the trigger, so it survives the
    /// spell leaving the stack; valid only in a spell-cast trigger, like
    /// `GameCondition::TriggeringSpellManaSpent`.
    TriggeringSpellManaColorsSpent,
    /// Count selected players who lost any life during the current turn. This counts players,
    /// not life points, and remains true after later life gain or after a player loses the game.
    /// Kaito, Strefan, and Gev share this turn-history query.
    PlayersWhoLostLifeThisTurn { players: RelativePlayerSet },
    /// Magebane Lizard counts the caster's noncreature spells; Thunder Salvo excludes
    /// only the resolving spell's own committed occurrence, not an uncast copy's original.
    SpellsCastThisTurn {
        players: ConditionPlayerSet,
        #[serde(default)]
        filter: SpellCastFilter,
        #[serde(default)]
        exclude_source: bool,
    },
    /// A selected player's current hand count. Iron Maiden and Viseling read the upkeep
    /// player's live count as their damage resolves, without inspecting card identities.
    CardsInHand { players: ConditionPlayerSet },
    /// Folio of Fancies binds a separate live hand count to each opponent receiving its Mill.
    /// This stays distinct from trigger-captured `CardsInHand(AffectedPlayer)`.
    CardsInHandForRecipient,
    /// Metalwork Colossus reduces its generic casting cost by the total derived mana value
    /// of its controller's noncreature artifacts. This necessary specialized formula has
    /// one demonstrated user; it is not admitted for static P/T scaling.
    ControlledNoncreatureArtifactManaValueSum,
    /// Chasm Skulker reads one counter kind on the original battlefield incarnation, using
    /// last-known counters if it has departed. Other counter-based source quantities share
    /// this vocabulary without changing specialized immediate mana-output semantics.
    SourceCounterCount { counter: CounterKind },
    /// Luxior's attached-object P/T modifier counts every physical counter entry on the currently
    /// attached object. This specialized leaf is admitted only by AttachedModifier.count.
    AttachedObjectCounterCount,
    /// Counters of one kind on the object a resolving ability's Aura or Equipment is attached to,
    /// live or as that object last existed (CR 608.2h). Consuming Ferocity bounds it with
    /// `GameCondition::Quantity`.
    AttachedObjectCounterKindCount { counter: CounterKind },
    /// "For each 1 damage prevented this way": the damage the shield created right before the
    /// delayed trigger has prevented so far, read as that trigger resolves (Sacred Boon).
    DamagePreventedThisWay,
    /// Witchstalker Frenzy and Search Party Captain count distinct declared creatures; The Lunar
    /// Whale asks whether the source itself attacked. Read as each creature was when it attacked.
    DeclaredAttackers {
        players: RelativePlayerSet,
        #[serde(default)]
        filter: Box<PermanentEventFilter>,
    },
    /// A flat, signed affine sum (Calamitous Cave-In, Thunder Salvo). Nested sums are invalid.
    Affine {
        #[serde(default)]
        constant: i32,
        terms: Vec<QuantityTerm>,
    },
    /// Count battlefield creatures using their fully derived characteristics at evaluation time.
    BattlefieldCreatures {
        filter: BattlefieldCreatureCountFilter,
    },
    /// The committed, identity-free number of creatures that died during the current turn.
    /// Bloodcrazed Paladin bounds the same watcher with `GameCondition::Quantity`.
    CreatureDeathsThisTurn,
    /// Creatures that died this turn under the control of the selected players, each counted for
    /// whoever controlled it as it left the battlefield (CR 603.10a, 400.7): Season of Loss's "each
    /// creature you controlled that died this turn".
    CreatureDeathsUnderControlThisTurn { players: RelativePlayerSet },
    /// Count committed card draws by selected players during the current turn. Proft's Eidetic
    /// Memory, Fractal Anomaly, and Elenda and Azor use this resolving amount for counters or
    /// token quantity.
    CardsDrawnThisTurn { players: RelativePlayerSet },
    /// The live players' signed life totals collapsed at resolution. Sorin, Grim Nemesis uses
    /// All / Maximum for its token quantity; Two-Headed Giant shared life is not represented.
    /// `TargetedPlayer` reads the instruction's own player target: Rush of Dread and Blood
    /// Tribute take half of it.
    PlayerLifeAggregate {
        players: RelativePlayerSet,
        aggregate: PlayerLifeAggregate,
    },
    /// The controller's life total minus their starting life total; negative while they are below
    /// it. "At least 7 life more than your starting life total" is a minimum of 7 (Leyline of Hope,
    /// Righteous Valkyrie), "greater than or equal to" a minimum of 0 (Path of Bravery).
    ControllerLifeAboveStartingTotal,
    /// Count cards in an engine-owned payment or immediately preceding effect cohort. Gerrard's
    /// Verdict and Gorging Vulture share this without re-examining an object's current zone.
    CardsMatchingResult { filter: CardResultFilter },
    /// Flux / Steal the Show consume each recipient's own committed result, retaining the
    /// resolving spell's controller as the reference for the filter's relative player set.
    CardsMatchingResultForAffectedPlayer { filter: CardResultFilter },
    /// Windfall and Whispering Madness use the greatest completed cohort belonging to one
    /// affected player. Group receipts, never current zones or current hand sizes.
    MaximumCardsMatchingResult { filter: CardResultFilter },
    /// Sum one characteristic across distinct, generation-bound objects in an engine-owned
    /// result cohort. Station on Wurmwall Sweeper and Tapestry Warden reads live P/T at
    /// resolution; Combustible Gearhulk reads the event-time outside-stack mana value recorded
    /// with each public committed movement. Ninja's Blades and Blast of Genius read the mana value
    /// of a discarded card the same way; one discarded to a hidden zone counts 0 (CR 701.9c).
    /// Necropolis reads the mana value of the card exiled to pay its ability's cost.
    CardResultCharacteristicSum {
        filter: CardResultFilter,
        characteristic: ObjectCharacteristic,
    },
    /// Players in a relative set who are still in the game (CR 800.4a). The Battlebond lands
    /// read "you have two or more opponents"; players who have left the game are not counted.
    PlayersInGame { players: RelativePlayerSet },
    /// Players in a relative set who are still in the game (CR 800.4a) and for whom one
    /// [`PlayerPredicate`] holds, each checked on their own: the counting twin of
    /// [`GameCondition::ForPlayers`], sharing its per-player facts. Wojek Investigator ("for each
    /// opponent who has more cards in hand than you"), Voice of Many ("who controls fewer
    /// creatures than you") and Great Unclean One ("who has less life than you") use it. Unlike
    /// [`Self::PlayersWhoLostLifeThisTurn`], a player who has left the game is never counted.
    PlayersMatching {
        players: RelativePlayerSet,
        predicate: PlayerPredicate,
    },
    /// Descend (Deep Goblin Skulltaker, Enterprising Scallywag): destination-zone permanent
    /// cards, not battlefield creatures that died or cards still present in the graveyard.
    PermanentCardsEnteredGraveyardThisTurn {
        players: RelativePlayerSet,
        #[serde(default)]
        permanent_type: Option<PermanentTypeFilter>,
    },
    /// Suspicious Detonation and Goblin Blast-Runner share committed sacrifice history.
    /// Tokens count; types belong to the permanent immediately before the sacrifice.
    PermanentsSacrificedThisTurn {
        players: RelativePlayerSet,
        #[serde(default)]
        permanent_type: Option<PermanentTypeFilter>,
    },
    /// Spells successfully cast during the immediately preceding turn, retained as event facts.
    /// `aggregate` is required: `Sum` counts every selected player's casts together, while
    /// `Maximum` reads the largest single player's count ("if a player cast two or more").
    /// Reckless Waif and Solitary Hunter (the werewolf transform cohort) share this history.
    SpellsCastLastTurn {
        players: RelativePlayerSet,
        aggregate: PlayerCountAggregate,
        #[serde(default)]
        filter: SpellCastFilter,
    },
    /// Committed crimes, retained even when the spell or ability leaves the stack. Servant of
    /// the Stinger and Take for a Ride share this history.
    CrimesCommittedThisTurn { players: RelativePlayerSet },
    /// CR 702.179f: the controller's current speed, or 0 while they have none. The Speed Demon
    /// draws that many cards; Momentum Breaker gains that much life.
    ControllerSpeed,
    /// Permanent-entry facts captured with event-time characteristics. Landfall thresholds and
    /// Power-Up cost conditions share this history.
    PermanentsEnteredThisTurn {
        controllers: RelativePlayerSet,
        #[serde(default)]
        filter: Box<PermanentEventFilter>,
    },
    /// Permanents that left the battlefield this turn, to any zone, each matched as it last
    /// existed there and counted for whoever controlled it then (CR 603.10a, 608.2i). Kutzil's
    /// Flanker counts creatures; Tale of Momo and That's Rough Buddy ask whether there is one.
    PermanentsLeftBattlefieldThisTurn {
        controllers: RelativePlayerSet,
        #[serde(default)]
        filter: Box<PermanentEventFilter>,
    },
    /// CR 702.122b / 702.171c: the distinct creatures tapped this turn to pay the cost of this
    /// source incarnation's `keyword` ability, each read as it was when it was tapped. Rideable
    /// Mantis asks whether a creature of one color saddled it.
    TappedForSourceKeywordThisTurn {
        keyword: super::ActivatedKeyword,
        #[serde(default)]
        filter: Box<PermanentEventFilter>,
    },
    /// The opponents this quantity's controller attacked in `window`: declared at least one
    /// creature attacking the player themself, not only a planeswalker or battle. One who has left
    /// the game still counts. Battlefront (Own the Day) counts the turn, melee (CR 702.121; Tifa,
    /// Martial Artist) this combat phase.
    OpponentsAttacked { window: AttackWindow },
    /// How many times the creature a continuous modifier affects was declared as an attacker this
    /// turn: "each creature you control gets +1/+0 for each time it has attacked this turn"
    /// (Moraug, Fury of Akoum). Admitted only by `AnthemPt.count`, whose scope supplies the
    /// creature; specialized to that one printed shape.
    AffectedCreatureAttacksThisTurn,
    /// "For each creature blocking it" (CR 509.1g): the creatures blocking `object` right now, so
    /// a blocker that has left combat is not counted. Zero once that exact permanent has itself
    /// left combat or the battlefield. `Source` is the ability's own creature (Rabid Elephant,
    /// Elvish Berserker; less the first, rampage), `TriggerObject` the creature its event
    /// observed. There is no last-known count, so a departure trigger's object always reads zero.
    CreaturesBlocking { object: ConditionObjectRef },
    /// Twenty-Toed Toad: the total of every counter kind on the original source incarnation,
    /// using last-known counters if it has departed.
    SourceTotalCounterCount,
    /// CR 700.5: matching mana-cost symbols on permanents controlled by the quantity's
    /// controller. Nylea and Purphoros read this dependency-free layer-4 count.
    Devotion { color: Color },
    /// Public unlocked door designations among Rooms controlled by the selected players. This is
    /// a door count, not a Room count: a fully unlocked Room contributes two (Rampaging
    /// Soulrager).
    UnlockedRoomDoorCount { controllers: RelativePlayerSet },
    /// "For each one they gained control of this way": the permanents the immediately preceding
    /// `PlayerGainsControl` in the same effect list gave its player. A permanent that
    /// player already controlled, or didn't gain because another control effect won, isn't counted
    /// (Coveted Falcon).
    PermanentsGainedThisWay,
    /// A direct, explicitly bound scalar input to one finite resolution Program instruction.
    ProgramInputCount,
    /// "For each of those opponents who didn't ..." (Hollow Marauder), "for each opponent who
    /// doesn't" (Braids, Arisen Nightmare): the players of the explicitly bound per-player
    /// instruction whose outcome matches. A player who has since left the game still counts (CR
    /// 800.4i). Supported only by a Program's controller `Draw`.
    ProgramInputPlayerCount { outcome: super::PlayerOutcomeFilter },
    /// Authoring-only count marker. The Program compiler projects source, action, and player scope
    /// from the instruction's explicitly bound typed result slot before storing the effect.
    BoundCardResultCount {
        aggregation: ProgramBoundResultAggregation,
        card_type: Option<CardTypeFilter>,
    },
}
}

/// One CR 613.1 characteristic layer, in application order. Layer 7's sublayers share one value:
/// every static reading consumer that writes power or toughness is checked identically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum CharacteristicLayer {
    /// Layer 1: copiable values, including the mana cost that mana value and devotion read.
    Copy,
    /// Layer 2: control.
    Control,
    /// Layer 3: text, including the name-setting effects the engine applies here.
    Text,
    /// Layer 4: card types, subtypes and supertypes.
    Type,
    /// Layer 5: color.
    Color,
    /// Layer 6: abilities, including keywords.
    Ability,
    /// Layer 7: power and toughness.
    PowerToughness,
}

impl CharacteristicLayer {
    /// Whether the engine orders this layer's effects by CR 613.8 dependency rather than plain
    /// timestamp. Only layer 4 is: `tricerules-core`'s `early_layers.rs` probes every type
    /// effect, including whether its condition holds, against the others
    /// (`apply_dependency_ordered_types`), so a type effect may be gated on a type reading.
    /// Every other layer applies in timestamp order, where a same-layer reading would see an
    /// arbitrary partial result.
    pub(crate) fn is_dependency_ordered(self) -> bool {
        self == Self::Type
    }

    /// The layer applied immediately before this one.
    fn previous(self) -> Option<Self> {
        match self {
            Self::Copy => None,
            Self::Control => Some(Self::Copy),
            Self::Text => Some(Self::Control),
            Self::Type => Some(Self::Text),
            Self::Color => Some(Self::Type),
            Self::Ability => Some(Self::Color),
            Self::PowerToughness => Some(Self::Ability),
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Copy => "copiable values (layer 1)",
            Self::Control => "control (layer 2)",
            Self::Text => "text or names (layer 3)",
            Self::Type => "types (layer 4)",
            Self::Color => "colors (layer 5)",
            Self::Ability => "abilities or keywords (layer 6)",
            Self::PowerToughness => "power or toughness (layer 7)",
        }
    }
}

/// The deepest characteristic layer one count or condition reads, per zone (`None`: no
/// characteristic at all, as for a plain count of hand cards or of permanents by controller
/// alone). Static consumers compare it with the layer they themselves write
/// ([`StaticReadConsumer`]) so a characteristic never depends on its own result (CR 613.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct LayeredReads {
    pub(crate) battlefield: Option<CharacteristicLayer>,
    pub(crate) graveyard: Option<CharacteristicLayer>,
}

impl LayeredReads {
    pub(crate) fn battlefield(layer: Option<CharacteristicLayer>) -> Self {
        Self {
            battlefield: layer,
            graveyard: None,
        }
    }

    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            battlefield: self.battlefield.max(other.battlefield),
            graveyard: self.graveyard.max(other.graveyard),
        }
    }

    /// A battlefield reading of layer R gating an effect in layer L is admitted when the engine
    /// has finished R before it evaluates the reading
    /// ([`StaticReadConsumer::last_finished_layer`]), or when R is L itself and the engine
    /// dependency-orders L (CR 613.8; only types today, so devotion- or creature-count-gated
    /// type changes are evaluated correctly).
    ///
    /// A graveyard P/T read evaluates those cards' CDAs: a battlefield P/T modifier never
    /// changes a graveyard card, but a CDA works in every zone and could read itself, and a
    /// layered-effect condition reaches back into the battlefield layers it gates.
    pub(crate) fn validate_for(self, consumer: StaticReadConsumer) -> Result<(), String> {
        let writes = consumer.writes();
        if let Some(read) = self.battlefield {
            let why = if read == writes {
                (!writes.is_dependency_ordered()).then_some("it writes that layer itself")
            } else {
                (Some(read) > consumer.last_finished_layer()).then_some(
                    "that layer is not yet applied when the engine evaluates this reading",
                )
            };
            if let Some(why) = why {
                return Err(format!(
                    "{} cannot read battlefield {}: {why}, and reading it needs CR 613.8 dependency ordering, which the engine implements only among type-changing effects (layer 4)",
                    consumer.description(),
                    read.description(),
                ));
            }
        }
        if self.graveyard == Some(CharacteristicLayer::PowerToughness)
            && consumer != StaticReadConsumer::BattlefieldPtModifier
        {
            return Err(format!(
                "{} cannot read graveyard power or toughness: those values come from characteristic-defining abilities (CR 604.3) that could depend on it (CR 613.8)",
                consumer.description()
            ));
        }
        Ok(())
    }
}

/// What a static reading feeds, and so which characteristics it must not depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StaticReadConsumer {
    /// A characteristic-defining ability: layer 7a, in every zone (CR 604.3, 613.4a).
    CharacteristicDefining,
    /// A count-scaled P/T modifier on the source, the attached permanent or a creature scope:
    /// layer 7c, on the battlefield only.
    BattlefieldPtModifier,
    /// The condition of a layered continuous effect (an anthem, a conditional self modifier, or
    /// an Aura or Equipment modifier) gating one layer it writes. An effect writing several
    /// layers is checked once per layer.
    LayeredEffectCondition { writes: CharacteristicLayer },
    /// The recipient scope of a continuous effect applied in `writes` (an anthem, a keyword,
    /// ability or type grant to matching permanents, a static emblem). A scope is matched
    /// against each object as it stands when its layer is applied; an effect spanning several
    /// layers fixes its recipients in its first one (CR 613.6), which is the layer to name.
    LayeredEffectScope { writes: CharacteristicLayer },
}

impl StaticReadConsumer {
    /// The layer this consumer's result is applied in.
    pub(crate) fn writes(self) -> CharacteristicLayer {
        match self {
            Self::CharacteristicDefining | Self::BattlefieldPtModifier => {
                CharacteristicLayer::PowerToughness
            }
            Self::LayeredEffectCondition { writes } | Self::LayeredEffectScope { writes } => writes,
        }
    }

    /// The last layer the engine has finished when it evaluates this reading. Early-layer (1-5)
    /// effects match scopes and conditions against the in-progress early view, so everything
    /// before their own layer. Layer 6 and 7 conditions read the finished layer-1-5 snapshot.
    /// Layer 6 scopes match against that same snapshot, and layer 7 scopes against the finished
    /// layer-6 result (`tricerules-core`'s `ordered_layer_6_effects` / `ordered_layer_7_effects`).
    /// CDAs and count-scaled modifiers also count against the finished layer 6
    /// (`static_battlefield_characteristics`): no layer-6 effect reads past layer 5, so every
    /// object's abilities are settled before any layer-7 count.
    fn last_finished_layer(self) -> Option<CharacteristicLayer> {
        let writes = self.writes();
        match self {
            Self::CharacteristicDefining
            | Self::BattlefieldPtModifier
            | Self::LayeredEffectScope { .. } => writes.previous(),
            Self::LayeredEffectCondition { .. } => {
                writes.previous().min(Some(CharacteristicLayer::Color))
            }
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::CharacteristicDefining => "a characteristic-defining ability",
            Self::BattlefieldPtModifier => "a static P/T modifier",
            Self::LayeredEffectCondition { .. } => "a continuous-effect condition",
            Self::LayeredEffectScope { .. } => "a continuous-effect recipient scope",
        }
    }
}

/// Aggregation choices accepted by the authoring-only bound card-result count marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgramBoundResultAggregation {
    Total,
    ForAffectedPlayer,
    MaximumPerPlayer,
}

/// One numeric characteristic of an object, in whichever zone the reading quantity selects:
/// battlefield maxima, graveyard maxima and result-cohort sums share it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectCharacteristic {
    Power,
    Toughness,
    ManaValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerToughnessCharacteristic {
    Power,
    Toughness,
}

/// One independently authored value for a resolving base-power/toughness setter. Fixed setters
/// (Mind Transfer Protocol, Quandrix Charm) and source-relative setters (Galion) freeze their
/// signed values as the instruction resolves rather than remaining linked to the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BasePowerToughnessValue {
    Fixed(i64),
    Source(PowerToughnessCharacteristic),
}

/// The attack declarations [`CountExpression::OpponentsAttacked`] reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackWindow {
    ThisTurn,
    /// The current combat phase.
    ThisCombat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantityTerm {
    pub coefficient: i32,
    pub quantity: CountExpression,
}

impl CountExpression {
    pub(crate) fn requires_source_context(&self) -> bool {
        match self {
            Self::SourceCounterCount { .. }
            | Self::SourceTotalCounterCount
            | Self::AttachedObjectCounterKindCount { .. }
            | Self::TappedForSourceKeywordThisTurn { .. } => true,
            Self::ObjectCharacteristic {
                object: ConditionObjectRef::Source | ConditionObjectRef::AttachedObject,
                ..
            }
            | Self::CreaturesBlocking {
                object: ConditionObjectRef::Source,
            } => true,
            Self::PermanentsEnteredThisTurn { filter, .. }
            | Self::PermanentsLeftBattlefieldThisTurn { filter, .. }
            | Self::DeclaredAttackers { filter, .. } => filter.reads_source(),
            _ => self.sub_quantities().any(Self::requires_source_context),
        }
    }

    /// The quantities a combinator reads directly: an affine sum's terms. Empty for a leaf.
    /// Recursive structural queries walk this instead of naming each combinator.
    fn sub_quantities(&self) -> impl Iterator<Item = &Self> {
        let terms: &[QuantityTerm] = match self {
            Self::Affine { terms, .. } => terms,
            _ => &[],
        };
        terms.iter().map(|term| &term.quantity)
    }

    fn requires_source_counters(&self) -> bool {
        match self {
            Self::SourceCounterCount { .. } | Self::SourceTotalCounterCount => true,
            _ => self.sub_quantities().any(Self::requires_source_counters),
        }
    }
    /// Validate a count read while the layer pipeline derives characteristics (CR 613): a
    /// CDA's P/T or a static P/T modifier's scale. The count must be a public reading available
    /// outside any resolving event, and its layered reads must not depend on what `consumer`
    /// changes (CR 613.8; [`LayeredReads::validate_for`]).
    pub(crate) fn validate_static_count(&self, consumer: StaticReadConsumer) -> Result<(), String> {
        self.validate()?;
        if !self.is_static_available() {
            return Err("static P/T scaling requires a public count of battlefield permanents/creatures, graveyard cards, the source controller's hand, or the source controller's speed; event, result and source-relative quantities are undefined outside a resolving instruction".into());
        }
        self.layered_reads().validate_for(consumer)
    }

    /// Validate a count that scales a mana ability's output. The ability never uses the stack, so
    /// the count must be a public fact of the current battlefield, graveyards or hand, or a
    /// counter on the source that is paying its cost.
    pub(crate) fn validate_mana_multiplier(&self) -> Result<(), String> {
        self.validate()?;
        if matches!(self, Self::SourceCounterCount { .. }) || self.is_static_available() {
            Ok(())
        } else {
            Err("a mana ability's output scales only with source counters or a public count readable without a resolving event".into())
        }
    }

    pub(crate) fn validate_attached_static_count(&self) -> Result<(), String> {
        match self {
            Self::AttachedObjectCounterCount => Ok(()),
            _ => self.validate_static_count(StaticReadConsumer::BattlefieldPtModifier),
        }
    }

    pub(crate) fn validate_anthem_count(&self) -> Result<(), String> {
        match self {
            Self::AffectedCreatureAttacksThisTurn => Ok(()),
            _ => self.validate_static_count(StaticReadConsumer::BattlefieldPtModifier),
        }
    }

    /// Whether the static layer evaluator can read this count at all. Event, result and
    /// source-relative quantities are undefined outside a resolving event; which characteristic
    /// layers a count reads is [`Self::layered_reads`]'s separate question.
    fn is_static_available(&self) -> bool {
        match self {
            Self::Cohort { cohort, .. } => !cohort.references_observed_object(),
            Self::BattlefieldCreatures { .. }
            | Self::ControllerSpeed
            | Self::CardsInHand {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
            } => true,
            Self::Affine { .. } => self.sub_quantities().all(Self::is_static_available),
            _ => false,
        }
    }

    /// The deepest characteristic layer this count reads in each zone: a battlefield filter's
    /// [`BattlefieldCreatureCountFilter::read_layer`], or what [`Cohort::layered_reads`] gives
    /// for its aggregate. Devotion reads mana costs (layer 1) of permanents a player controls
    /// (layer 2); the artifact mana-value sum and Room door count select by type (layer 4).
    pub(crate) fn layered_reads(&self) -> LayeredReads {
        match self {
            Self::Cohort { cohort, aggregate } => cohort.layered_reads(*aggregate),
            Self::BattlefieldCreatures { filter } => LayeredReads::battlefield(filter.read_layer()),
            Self::Devotion { .. } => LayeredReads::battlefield(Some(CharacteristicLayer::Control)),
            Self::ControlledNoncreatureArtifactManaValueSum
            | Self::UnlockedRoomDoorCount { .. } => {
                LayeredReads::battlefield(Some(CharacteristicLayer::Type))
            }
            Self::PlayersMatching { predicate, .. } => predicate.layered_reads(),
            Self::Affine { .. } => self
                .sub_quantities()
                .map(Self::layered_reads)
                .fold(LayeredReads::default(), LayeredReads::union),
            _ => LayeredReads::default(),
        }
    }

    /// Whether counting battlefield objects needs their abilities or keywords (layer 6).
    pub fn reads_battlefield_abilities(&self) -> bool {
        self.layered_reads().battlefield >= Some(CharacteristicLayer::Ability)
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        self.validate_with_target_power(false, false)
    }

    /// A condition quantity is a public game-state reading available whenever the condition is
    /// checked. Result cohorts, Program inputs, cast-payment and entry-only quantities exist only
    /// inside one resolving instruction or entry, so they cannot back a predicate.
    /// A condition may read a chosen target's characteristics: its TargetSchema binds the
    /// coordinates to a declared object target.
    pub(crate) fn validate_condition_quantity(&self) -> Result<(), String> {
        self.validate_with_target_power(true, false)?;
        if let Self::PlayerLifeAggregate {
            players: RelativePlayerSet::TargetedPlayer { .. },
            ..
        } = self
        {
            return Err("a condition over a chosen player's life requires ForPlayers".into());
        }
        if self.reads_resolution_only_input() {
            return Err(
                "a condition Quantity requires a public game-state count, not a resolution input"
                    .into(),
            );
        }
        Ok(())
    }

    /// Validate a count that limits which objects a spell or ability can target. It is read while
    /// targets are chosen and again on resolution, so it must need only the controller and source:
    /// a public count, or for an ability, its source's own cast.
    pub(crate) fn validate_target_limit(&self) -> Result<(), String> {
        if self.reads_own_cast_mana() || self.is_static_available() {
            self.validate()
        } else {
            Err("a target's counted mana value limit requires the mana spent to cast its source or a public count".into())
        }
    }

    /// Whether this is read from the mana receipt of the object's own cast.
    pub(crate) fn reads_own_cast_mana(&self) -> bool {
        matches!(self, Self::ManaColorsSpentToCast | Self::ManaSpentToCast)
    }

    fn reads_resolution_only_input(&self) -> bool {
        match self {
            Self::CastCostPaymentCount { .. }
            | Self::ManaColorsSpentToCast
            | Self::ManaSpentToCast
            | Self::TriggeringSpellManaColorsSpent
            | Self::CardsInHandForRecipient
            | Self::AttachedObjectCounterCount
            | Self::AffectedCreatureAttacksThisTurn
            | Self::CardsMatchingResult { .. }
            | Self::CardsMatchingResultForAffectedPlayer { .. }
            | Self::MaximumCardsMatchingResult { .. }
            | Self::CardResultCharacteristicSum { .. }
            | Self::PermanentsGainedThisWay
            | Self::DamagePreventedThisWay
            | Self::ProgramInputCount
            | Self::ProgramInputPlayerCount { .. }
            | Self::BoundCardResultCount { .. } => true,
            _ => self.sub_quantities().any(Self::reads_resolution_only_input),
        }
    }

    /// Whether any player selector in this quantity names a chosen target (a Program binds
    /// targets explicitly, so an implicit reference is unavailable there).
    pub(crate) fn references_targeted_player(&self) -> bool {
        let relative = |players: &RelativePlayerSet| {
            matches!(players, RelativePlayerSet::TargetedPlayer { .. })
        };
        let condition = |players: &ConditionPlayerSet| match players {
            ConditionPlayerSet::Relative(players) => relative(players),
            ConditionPlayerSet::ChosenTarget { .. } | ConditionPlayerSet::AffectedPlayer => false,
        };
        match self {
            Self::PlayersWhoLostLifeThisTurn { players }
            | Self::DeclaredAttackers { players, .. }
            | Self::CardsDrawnThisTurn { players }
            | Self::CreatureDeathsUnderControlThisTurn { players }
            | Self::PlayerLifeAggregate { players, .. }
            | Self::PlayersInGame { players }
            | Self::PlayersMatching { players, .. }
            | Self::PermanentCardsEnteredGraveyardThisTurn { players, .. }
            | Self::PermanentsSacrificedThisTurn { players, .. }
            | Self::SpellsCastLastTurn { players, .. }
            | Self::CrimesCommittedThisTurn { players }
            | Self::PermanentsEnteredThisTurn {
                controllers: players,
                ..
            }
            | Self::PermanentsLeftBattlefieldThisTurn {
                controllers: players,
                ..
            }
            | Self::UnlockedRoomDoorCount {
                controllers: players,
            } => relative(players),
            Self::SpellsCastThisTurn { players, .. } | Self::CardsInHand { players } => {
                condition(players)
            }
            Self::Cohort { cohort, .. } => cohort.references_targeted_player(),
            Self::BattlefieldCreatures { filter } => relative(&filter.controllers),
            _ => self.sub_quantities().any(Self::references_targeted_player),
        }
    }

    /// Whether this quantity reads a player bound to one stack object's chosen targets.
    pub(crate) fn references_chosen_target_player(&self) -> bool {
        match self {
            Self::SpellsCastThisTurn { players, .. } | Self::CardsInHand { players } => {
                matches!(players, ConditionPlayerSet::ChosenTarget { .. })
            }
            _ => self
                .sub_quantities()
                .any(Self::references_chosen_target_player),
        }
    }

    /// Whether this quantity reads the object bound by a trigger event (CR 603.4).
    pub fn references_observed_object(&self) -> bool {
        self.any_leaf(|quantity| {
            matches!(quantity, Self::Cohort { cohort, .. } if cohort.references_observed_object())
        })
    }

    /// Whether this quantity reads the player bound by a trigger event.
    pub(crate) fn references_affected_player(&self) -> bool {
        match self {
            Self::SpellsCastThisTurn { players, .. } | Self::CardsInHand { players } => {
                matches!(players, ConditionPlayerSet::AffectedPlayer)
            }
            Self::CardsInHandForRecipient => true,
            _ => self.sub_quantities().any(Self::references_affected_player),
        }
    }

    /// The `(group, index)` coordinates of every chosen target whose characteristic this reads.
    fn chosen_target_object_references(&self, references: &mut Vec<(u32, u32)>) {
        for object in self.object_refs() {
            if let ConditionObjectRef::ChosenTarget {
                group_index,
                target_index,
            } = object
            {
                references.push((*group_index, *target_index));
            }
        }
    }

    /// Whether this reads a characteristic of the object its trigger event observed. Only a
    /// triggered ability whose event supplies a battlefield object can resolve it
    /// ([`TriggerCondition::supplies_battlefield_event_object`]).
    pub fn reads_trigger_object(&self) -> bool {
        self.object_refs()
            .iter()
            .any(|object| matches!(object, ConditionObjectRef::TriggerObject))
    }

    fn validate_with_target_power(
        &self,
        allow_chosen_target_power: bool,
        allow_recipient_hand_count: bool,
    ) -> Result<(), String> {
        match self {
            Self::CastCostPaymentCount { cost } => cost.validate(),
            Self::SourceCounterCount { counter }
            | Self::AttachedObjectCounterKindCount { counter } => counter.validate(),
            Self::SpellsCastThisTurn { filter, .. } => filter.validate(),
            Self::Cohort { cohort, aggregate } => cohort.validate(*aggregate),
            Self::PlayersWhoLostLifeThisTurn { .. }
            | Self::ControlledNoncreatureArtifactManaValueSum
            | Self::ManaColorsSpentToCast
            | Self::ManaSpentToCast
            | Self::TriggeringSpellManaColorsSpent => Ok(()),
            Self::AttachedObjectCounterCount => Err(
                "AttachedObjectCounterCount is only valid as an attached static modifier count"
                    .into(),
            ),
            Self::AffectedCreatureAttacksThisTurn => {
                Err("AffectedCreatureAttacksThisTurn is only valid as an AnthemPt count".into())
            }
            Self::CreaturesBlocking {
                object: ConditionObjectRef::Source | ConditionObjectRef::TriggerObject,
            } => Ok(()),
            Self::CreaturesBlocking { .. } => Err(
                "CreaturesBlocking counts only the source's or the trigger object's blockers".into(),
            ),
            Self::ObjectCharacteristic {
                object: ConditionObjectRef::TargetAlias(_),
                ..
            } => Err("target alias markers are valid only in a CardProgram source".into()),
            Self::ObjectCharacteristic {
                object: ConditionObjectRef::AttachedObject,
                ..
            } => Err(
                "an attached object is read only by a static cost reduction's amount".into(),
            ),
            // An amount reads a chosen target only where a schema binds the coordinates: a
            // targeted PutCounters count (Thickest in the Thicket) or a condition.
            Self::ObjectCharacteristic {
                object: ConditionObjectRef::ChosenTarget { .. },
                ..
            } if !allow_chosen_target_power => Err(
                "a chosen target's characteristic requires a targeted PutCounters count or a condition"
                    .into(),
            ),
            Self::CardsInHand { players } if players.identifies_one_player() => Ok(()),
            Self::CardsInHand { .. } => Err("CardsInHand requires a single player selector".into()),
            Self::CardsInHandForRecipient if allow_recipient_hand_count => Ok(()),
            Self::CardsInHandForRecipient => {
                Err("CardsInHandForRecipient requires a recipient-bound Mill amount".into())
            }
            Self::DeclaredAttackers { filter, .. } => filter.validate(),
            Self::PlayersInGame {
                players: RelativePlayerSet::TargetedPlayer { .. },
            } => Err("PlayersInGame does not support TargetedPlayer".into()),
            // A count of one chosen player is a condition, not a count: use ForPlayers.
            Self::PlayersMatching {
                players: RelativePlayerSet::TargetedPlayer { .. },
                ..
            } => Err("PlayersMatching does not support TargetedPlayer".into()),
            Self::SpellsCastLastTurn { filter, .. } => filter.validate(),
            Self::PermanentsEnteredThisTurn { filter, .. }
            | Self::PermanentsLeftBattlefieldThisTurn { filter, .. }
            | Self::TappedForSourceKeywordThisTurn { filter, .. } => filter.validate(),
            Self::PlayersInGame { .. }
            | Self::PlayersMatching { .. }
            | Self::PermanentCardsEnteredGraveyardThisTurn { .. }
            | Self::PermanentsSacrificedThisTurn { .. }
            | Self::CrimesCommittedThisTurn { .. }
            | Self::ControllerSpeed
            | Self::ControllerLifeAboveStartingTotal
            | Self::SourceTotalCounterCount
            | Self::OpponentsAttacked { .. }
            | Self::Devotion { .. }
            | Self::UnlockedRoomDoorCount { .. }
            | Self::ObjectCharacteristic { .. } => Ok(()),
            Self::Affine { terms, .. } => {
                if terms.is_empty() {
                    return Err("affine quantity requires at least one term".into());
                }
                if terms
                    .iter()
                    .filter(|term| term.quantity.own_card_result_filter().is_some())
                    .count()
                    > 1
                {
                    return Err("affine quantity reads at most one card result".into());
                }
                for term in terms {
                    if term.coefficient == 0
                        || matches!(
                            term.quantity,
                            Self::Affine { .. }
                                | Self::CastCostPaymentCount { .. }
                                | Self::ManaColorsSpentToCast
            | Self::ManaSpentToCast
                                | Self::TriggeringSpellManaColorsSpent
                                | Self::CardsMatchingResultForAffectedPlayer { .. }
                                | Self::MaximumCardsMatchingResult { .. }
                                | Self::CardResultCharacteristicSum { .. }
                                | Self::PermanentsGainedThisWay
                                | Self::DamagePreventedThisWay
                                | Self::ProgramInputCount
                                | Self::ProgramInputPlayerCount { .. }
                                | Self::BoundCardResultCount { .. }
                        )
                    {
                        return Err("affine quantity requires nonzero coefficients and public, non-affine leaves".into());
                    }
                    // A payment is complete before the effect resolves, so "draw a card, or two if the
                    // sacrificed creature was suspected" (Agency Coroner) can add its count. A
                    // result of an earlier effect is read only by the operation bound to it.
                    if matches!(&term.quantity, Self::CardsMatchingResult { filter }
                        if filter.source != CardResultSource::Payment)
                    {
                        return Err("affine quantity reads a card result only from a payment".into());
                    }
                    term.quantity.validate_with_target_power(
                        allow_chosen_target_power,
                        allow_recipient_hand_count,
                    )?;
                }
                Ok(())
            }
            CountExpression::BattlefieldCreatures { filter } => filter.validate(),
            _ if self
                .own_card_result_filter()
                .is_some_and(|filter| !filter.reads_recorded_designations_only()) =>
            {
                Err("card-result designations are recorded only by a sacrifice or tap paid as a cost, and cannot repeat".into())
            }
            CountExpression::CreatureDeathsThisTurn
            | CountExpression::CreatureDeathsUnderControlThisTurn { .. }
            | CountExpression::CardsDrawnThisTurn { .. }
            | CountExpression::CardsMatchingResult { .. }
            | CountExpression::CardsMatchingResultForAffectedPlayer { .. }
            | CountExpression::MaximumCardsMatchingResult { .. }
            | CountExpression::PlayerLifeAggregate { .. }
            | CountExpression::PermanentsGainedThisWay
            | CountExpression::DamagePreventedThisWay
            | CountExpression::ProgramInputCount
            | CountExpression::ProgramInputPlayerCount { .. } => Ok(()),
            CountExpression::CardResultCharacteristicSum {
                filter,
                characteristic: ObjectCharacteristic::ManaValue,
            } if !matches!(
                (filter.source, filter.action),
                (CardResultSource::Payment, CardResultAction::Exile)
                    | (
                        CardResultSource::PreviousEffect | CardResultSource::PerformedAction,
                        CardResultAction::Mill | CardResultAction::Discard
                    )
            ) =>
            {
                Err(
                    "ManaValue card-result sums require a Payment Exile result, or a PreviousEffect or PerformedAction Mill or Discard result"
                        .into(),
                )
            }
            CountExpression::CardResultCharacteristicSum { .. } => Ok(()),
            CountExpression::BoundCardResultCount { .. } => Err(
                "BoundCardResultCount must be lowered from an explicitly bound typed Program input"
                    .into(),
            ),
        }
    }

    fn uses_program_input_count(&self) -> bool {
        match self {
            Self::ProgramInputCount | Self::ProgramInputPlayerCount { .. } => true,
            _ => self.sub_quantities().any(Self::uses_program_input_count),
        }
    }

    /// Whether this quantity reads the exact object published by the preceding instruction,
    /// which exists only while an inline `Conditional` effect resolves.
    pub(crate) fn references_previous_effect_object(&self) -> bool {
        match self {
            Self::ObjectCharacteristic {
                object: ConditionObjectRef::PreviousEffectObject,
                ..
            } => true,
            _ => self
                .sub_quantities()
                .any(Self::references_previous_effect_object),
        }
    }

    pub(crate) fn reads_attached_object_counters(&self) -> bool {
        self.any_leaf(|leaf| matches!(leaf, Self::AttachedObjectCounterKindCount { .. }))
    }

    /// Whether this quantity or any affine term satisfies a structural predicate.
    pub(crate) fn any_leaf(&self, predicate: impl Copy + Fn(&Self) -> bool) -> bool {
        predicate(self)
            || self
                .sub_quantities()
                .any(|quantity| quantity.any_leaf(predicate))
    }

    /// Every exact object reference, so a compiled Program can check each against its targets.
    pub(crate) fn object_refs(&self) -> Vec<&ConditionObjectRef> {
        match self {
            Self::ObjectCharacteristic { object, .. } | Self::CreaturesBlocking { object } => {
                vec![object]
            }
            _ => self.sub_quantities().flat_map(Self::object_refs).collect(),
        }
    }

    /// Visit every exact object reference so a Program can lower its target aliases.
    pub(crate) fn object_refs_mut(&mut self) -> Vec<&mut ConditionObjectRef> {
        match self {
            Self::ObjectCharacteristic { object, .. } | Self::CreaturesBlocking { object } => {
                vec![object]
            }
            Self::Affine { terms, .. } => terms
                .iter_mut()
                .flat_map(|term| term.quantity.object_refs_mut())
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn uses_bound_card_result_count(&self) -> bool {
        match self {
            Self::BoundCardResultCount { .. } => true,
            _ => self
                .sub_quantities()
                .any(Self::uses_bound_card_result_count),
        }
    }

    /// The card-result filter this quantity itself applies, not counting affine terms.
    fn own_card_result_filter(&self) -> Option<&CardResultFilter> {
        match self {
            Self::CardsMatchingResult { filter }
            | Self::CardsMatchingResultForAffectedPlayer { filter }
            | Self::MaximumCardsMatchingResult { filter }
            | Self::CardResultCharacteristicSum { filter, .. } => Some(filter),
            _ => None,
        }
    }

    fn card_result_filter(&self) -> Option<&CardResultFilter> {
        self.own_card_result_filter()
            .or_else(|| self.sub_quantities().find_map(Self::card_result_filter))
    }
}

/// An effect amount that is a fixed literal, the spell's cast-time X (CR 107.3), or a value
/// selected from public game state when the effect resolves.
///
/// In RON a bare integer (`amount: 3`) is [`Amount::Fixed`]; the string `amount: "X"` is the
/// chosen X, resolved from the resolving stack item's `chosen_x`; a bare `amount: EventCount` is
/// the trigger event's committed cardinality. Custom (de)serialize keeps the existing integer
/// corpus untouched and roundtrips X as the string `"X"` (RON renders a bare `X` identifier as an
/// ambiguous unit value, so the quoted form is used). Applied to the amount-bearing effects that
/// can legally scale with X — the "name two cards" pair is Fireball
/// (`DamageTarget { amount: "X" }`) and Blue Sun's Zenith (`Draw { count: "X" }`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Amount {
    /// Cinder Strike / Burst Lightning: one instruction whose amount reads a committed cost.
    CastCost(CastCostConditionalAmount),
    /// A literal count baked into the card data.
    Fixed(u32),
    /// The spell's cast-time X value (CR 107.3); resolved at resolution from `chosen_x`.
    X,
    /// Choose a literal from engine-owned public state as this effect resolves. Life Goes On and
    /// Brimstone Volley are the first two cards covered by this shared form.
    Conditional {
        condition: GameCondition,
        when_true: u32,
        otherwise: u32,
    },
    /// Count public game state using an engine-owned context. This is shared by entry
    /// replacements and ordinary resolving effects rather than being an entry-only mini-language.
    Count(CountExpression),
    /// CR 603.2c / 608.2h: the committed number of the trigger event that created the resolving
    /// ability ("that many", "that much"). Scrounging Skyray and Marauding Mako read the number of
    /// cards one discard action committed; Barbed Servitor the damage it was dealt. Valid only on a triggered ability whose trigger
    /// publishes the count; the value is captured with the trigger and never reconstructed.
    EventCount,
    /// Divide another amount by a positive literal and round down. Banshee and Brass Infiniscope
    /// share this arithmetic shape.
    DivideRoundedDown { amount: Box<Amount>, divisor: u32 },
}

impl Amount {
    pub(crate) fn chosen_target_object_references(&self, references: &mut Vec<(u32, u32)>) {
        match self {
            Self::Count(expression) => expression.chosen_target_object_references(references),
            Self::DivideRoundedDown { amount, .. } => {
                amount.chosen_target_object_references(references)
            }
            _ => {}
        }
    }

    /// Whether this amount reads a characteristic of its trigger's observed object.
    pub(crate) fn reads_trigger_object(&self) -> bool {
        match self {
            Self::Count(expression) => expression.reads_trigger_object(),
            Self::DivideRoundedDown { amount, .. } => amount.reads_trigger_object(),
            _ => false,
        }
    }

    pub(crate) fn references_targeted_player(&self) -> bool {
        match self {
            Self::Count(expression) => expression.references_targeted_player(),
            Self::DivideRoundedDown { amount, .. } => amount.references_targeted_player(),
            _ => false,
        }
    }

    pub(crate) fn card_result_characteristic_sum(
        &self,
    ) -> Option<(&CardResultFilter, ObjectCharacteristic)> {
        match self {
            Self::Count(CountExpression::CardResultCharacteristicSum {
                filter,
                characteristic,
            }) => Some((filter, *characteristic)),
            Self::DivideRoundedDown { amount, .. } => amount.card_result_characteristic_sum(),
            _ => None,
        }
    }

    /// Whether this reads the action its reflexive triggered ability was created by.
    pub(crate) fn uses_performed_action(&self) -> bool {
        self.card_result_filter()
            .is_some_and(|filter| filter.source == CardResultSource::PerformedAction)
    }

    /// The whole-amount count of matching cards, with no per-player split.
    pub(crate) fn card_result_total(&self) -> Option<&CardResultFilter> {
        match self {
            Self::Count(CountExpression::CardsMatchingResult { filter }) => Some(filter),
            Self::DivideRoundedDown { amount, .. } => amount.card_result_total(),
            _ => None,
        }
    }

    fn uses_previous_effect_card_result(&self) -> bool {
        self.card_result_filter()
            .is_some_and(|filter| filter.source == CardResultSource::PreviousEffect)
    }

    pub(crate) fn uses_program_input_count(&self) -> bool {
        match self {
            Self::Count(expression) => expression.uses_program_input_count(),
            Self::DivideRoundedDown { amount, .. } => amount.uses_program_input_count(),
            _ => false,
        }
    }

    pub(crate) fn uses_bound_card_result_count(&self) -> bool {
        match self {
            Self::Count(expression) => expression.uses_bound_card_result_count(),
            Self::DivideRoundedDown { amount, .. } => amount.uses_bound_card_result_count(),
            _ => false,
        }
    }

    pub(crate) fn uses_affected_player_result(&self) -> bool {
        match self {
            Self::Count(CountExpression::CardsMatchingResultForAffectedPlayer { .. }) => true,
            Self::DivideRoundedDown { amount, .. } => amount.uses_affected_player_result(),
            _ => false,
        }
    }
    pub(crate) fn entry_cast_cost_reference(&self) -> Option<&CastCostOptionRef> {
        match self {
            Self::Count(CountExpression::CastCostPaymentCount { cost }) => Some(cost),
            Self::DivideRoundedDown { amount, .. } => amount.entry_cast_cost_reference(),
            _ => None,
        }
    }

    /// Whether this reads its own object's cast mana receipt. The intrinsic entry evaluator,
    /// a resolving spell and its permanent's abilities have that cast in scope; costs, statics
    /// and other objects' entry replacements do not.
    pub(crate) fn uses_own_cast_mana(&self) -> bool {
        match self {
            Self::Count(expression) => expression.any_leaf(CountExpression::reads_own_cast_mana),
            Self::Conditional { condition, .. } => condition.own_cast_mana_quantity().is_some(),
            Self::DivideRoundedDown { amount, .. } => amount.uses_own_cast_mana(),
            _ => false,
        }
    }

    pub(crate) fn validate_entry(&self, intrinsic: bool) -> Result<(), String> {
        if self.uses_previous_effect_card_result() {
            return Err(
                "PreviousEffect result references require an authored Program input".into(),
            );
        }
        if self.uses_program_input_count() {
            return Err("ProgramInputCount requires a direct typed Program input".into());
        }
        if self.uses_own_cast_mana() || self.entry_cast_cost_reference().is_some() {
            if !intrinsic {
                return Err(
                    "cast-payment history requires an intrinsic self entry replacement".into(),
                );
            }
            self.validate()
        } else {
            self.validate_live()
        }
    }
    pub(crate) fn requires_triggering_spell_context(&self) -> bool {
        match self {
            Self::Count(expression) => expression
                .any_leaf(|leaf| matches!(leaf, CountExpression::TriggeringSpellManaColorsSpent)),
            Self::Conditional { condition, .. } => condition.requires_triggering_spell_context(),
            Self::DivideRoundedDown { amount, .. } => amount.requires_triggering_spell_context(),
            _ => false,
        }
    }

    pub(crate) fn reads_damage_prevented_this_way(&self) -> bool {
        match self {
            Self::Count(expression) => {
                expression.any_leaf(|leaf| matches!(leaf, CountExpression::DamagePreventedThisWay))
            }
            Self::DivideRoundedDown { amount, .. } => amount.reads_damage_prevented_this_way(),
            _ => false,
        }
    }

    pub(crate) fn reads_attached_object_counters(&self) -> bool {
        match self {
            Self::Count(expression) => expression.reads_attached_object_counters(),
            Self::DivideRoundedDown { amount, .. } => amount.reads_attached_object_counters(),
            Self::Conditional { condition, .. } => condition.reads_attached_object_counters(),
            _ => false,
        }
    }

    pub(crate) fn uses_trigger_event_count(&self) -> bool {
        match self {
            Self::EventCount => true,
            Self::DivideRoundedDown { amount, .. } => amount.uses_trigger_event_count(),
            _ => false,
        }
    }

    pub(crate) fn validate_source_context(&self, has_source: bool) -> Result<(), String> {
        if !has_source && self.requires_source_context() {
            return Err("source quantity requires an ability bound to a battlefield source".into());
        }
        Ok(())
    }

    fn requires_source_context(&self) -> bool {
        match self {
            Self::Count(expression) => expression.requires_source_context(),
            Self::DivideRoundedDown { amount, .. } => amount.requires_source_context(),
            _ => false,
        }
    }
    pub(crate) fn requires_source_counters(&self) -> bool {
        match self {
            Self::Count(expression) => expression.requires_source_counters(),
            Self::DivideRoundedDown { amount, .. } => amount.requires_source_counters(),
            _ => false,
        }
    }

    pub(crate) fn validate_cost(&self, has_source: bool) -> Result<(), String> {
        if has_source
            && matches!(
                self,
                Self::Count(CountExpression::ObjectCharacteristic {
                    object: ConditionObjectRef::AttachedObject,
                    ..
                })
            )
        {
            return Ok(());
        }
        self.validate_live()?;
        self.validate_source_context(has_source)?;
        if self.is_x()
            || self.uses_trigger_event_count()
            || self.resolve_unconditional(0) == Some(0)
            || self.card_result_filter().is_some()
        {
            return Err("generic reduction requires a nonzero literal or a public quantity available at cost determination".into());
        }
        Ok(())
    }

    pub(super) fn validate_effect(&self, context: EffectContext) -> Result<(), String> {
        self.validate_effect_with_target_power(context, false)
    }

    pub(super) fn validate_recipient_mill(&self, context: EffectContext) -> Result<(), String> {
        if self.uses_affected_player_result() {
            return Err("affected-player result count requires a player draw instruction".into());
        }
        self.validate_player_effect_with_target_power(context, false, true)
    }

    pub(super) fn validate_targeted_put_counters(
        &self,
        context: EffectContext,
    ) -> Result<(), String> {
        self.validate_effect_with_target_power(context, true)
    }

    fn validate_effect_with_target_power(
        &self,
        context: EffectContext,
        allow_chosen_target_power: bool,
    ) -> Result<(), String> {
        if self.uses_affected_player_result() {
            return Err("affected-player result count requires a player draw instruction".into());
        }
        self.validate_player_effect_with_target_power(context, allow_chosen_target_power, false)
    }

    pub(super) fn validate_player_effect(&self, context: EffectContext) -> Result<(), String> {
        self.validate_player_effect_with_target_power(context, false, false)
    }

    fn validate_player_effect_with_target_power(
        &self,
        context: EffectContext,
        allow_chosen_target_power: bool,
        allow_recipient_hand_count: bool,
    ) -> Result<(), String> {
        self.validate_with_target_power(allow_chosen_target_power, allow_recipient_hand_count)?;
        if self.entry_cast_cost_reference().is_some() {
            return Err("a cast-payment count requires an intrinsic entry replacement".into());
        }
        if context == EffectContext::Ability && self.contains_cast_cost() {
            return Err("cast-cost amount requires a spell's cast receipt".into());
        }
        if context == EffectContext::Spell && self.requires_triggering_spell_context() {
            return Err("spells cannot reference triggering-spell mana spending".into());
        }
        if context == EffectContext::Spell && self.uses_trigger_event_count() {
            return Err("spells cannot reference a trigger event's count".into());
        }
        if context == EffectContext::Spell && self.reads_damage_prevented_this_way() {
            return Err("DamagePreventedThisWay is read only by a delayed trigger".into());
        }
        if context == EffectContext::Spell && self.reads_trigger_object() {
            return Err("spells cannot read a trigger event's object".into());
        }
        self.validate_source_context(context == EffectContext::Ability)
    }
    pub(crate) fn validate_cast_snapshot_references(&self, count: usize) -> Result<(), String> {
        match self {
            Self::Conditional { condition, .. } => {
                condition.validate_cast_snapshot_reference(count)?;
            }
            Self::DivideRoundedDown { amount, .. } => {
                amount.validate_cast_snapshot_references(count)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// A live amount evaluated outside any resolving trigger (costs, entry replacements,
    /// statics, activations). A trigger object's characteristic exists only with the trigger
    /// that observed it, so it is rejected rather than silently resolved as zero.
    pub(crate) fn validate_live(&self) -> Result<(), String> {
        if self.uses_own_cast_mana() {
            return Err(
                "cast-payment history requires an intrinsic entry replacement, a resolving spell or its permanent's ability"
                    .into(),
            );
        }
        self.validate_program_live()?;
        if self.reads_trigger_object() {
            return Err(
                "a trigger object's characteristic requires a triggered ability that supplies it"
                    .into(),
            );
        }
        Ok(())
    }

    /// [`Self::validate_live`] for a resolution Program. Its owner is a resolving spell or an
    /// ability, so its own cast's mana receipt is in scope as it is for an effect list, and a
    /// triggered ability reads its trigger object through the typed `TriggerBattlefieldObject`
    /// required input.
    pub(crate) fn validate_program_live(&self) -> Result<(), String> {
        if self.uses_previous_effect_card_result() {
            return Err(
                "PreviousEffect result references require an authored Program input".into(),
            );
        }
        if self.uses_performed_action() {
            return Err("PerformedAction results require a reflexive ability".into());
        }
        if self.uses_program_input_count() {
            return Err("ProgramInputCount requires a direct typed Program input".into());
        }
        if self.uses_affected_player_result() {
            return Err(
                "affected-player result count requires a resolving player draw instruction".into(),
            );
        }
        if self.entry_cast_cost_reference().is_some() {
            return Err("a cast-payment count requires an intrinsic entry replacement".into());
        }
        if self.requires_triggering_spell_context() {
            return Err("triggering-spell mana spending requires a spell-cast trigger".into());
        }
        if self.contains_cast_cost() {
            return Err("cast-cost amount requires a resolving stack item".into());
        }
        // Event counts exist only with the trigger that captured them. Cost determination and
        // entry replacements evaluate outside any resolving trigger, so they must reject the
        // amount instead of silently resolving it as zero.
        if self.uses_trigger_event_count() {
            return Err("trigger-event count requires a triggered ability that supplies it".into());
        }
        self.validate_cast_snapshot_references(0)?;
        self.validate()
    }

    /// Resolve an amount that needs no game-state query. Dynamic amounts return `None` so a
    /// caller cannot accidentally choose a branch without consulting the authoritative engine.
    pub fn resolve_unconditional(&self, x: u32) -> Option<u32> {
        match self {
            Amount::Fixed(n) => Some(*n),
            Amount::X => Some(x),
            Amount::DivideRoundedDown { amount, divisor } => {
                amount.resolve_unconditional(x)?.checked_div(*divisor)
            }
            Amount::Conditional { .. }
            | Amount::Count(_)
            | Amount::CastCost(_)
            | Amount::EventCount => None,
        }
    }

    /// True if this amount depends on the cast-time X.
    pub fn is_x(&self) -> bool {
        match self {
            Amount::X => true,
            Amount::DivideRoundedDown { amount, .. } => amount.is_x(),
            _ => false,
        }
    }

    pub fn requires_game_state(&self) -> bool {
        match self {
            Amount::Conditional { .. }
            | Amount::Count(_)
            | Amount::CastCost(_)
            | Amount::EventCount => true,
            Amount::DivideRoundedDown { amount, .. } => amount.requires_game_state(),
            Amount::Fixed(_) | Amount::X => false,
        }
    }

    pub(crate) fn card_result_filter(&self) -> Option<&CardResultFilter> {
        match self {
            Amount::Count(expression) => expression.card_result_filter(),
            Amount::DivideRoundedDown { amount, .. } => amount.card_result_filter(),
            _ => None,
        }
    }

    pub(crate) fn cast_cost_amount(&self) -> Option<&CastCostConditionalAmount> {
        match self {
            Amount::CastCost(value) => Some(value),
            Amount::DivideRoundedDown { amount, .. } => amount.cast_cost_amount(),
            _ => None,
        }
    }

    fn contains_cast_cost(&self) -> bool {
        self.cast_cost_amount().is_some()
    }

    pub fn validate(&self) -> Result<(), String> {
        self.validate_with_target_power(false, false)
    }

    fn validate_with_target_power(
        &self,
        allow_chosen_target_power: bool,
        allow_recipient_hand_count: bool,
    ) -> Result<(), String> {
        match self {
            Amount::Conditional { condition, .. } => condition.validate_amount_condition(),
            Amount::Count(expression) if expression.references_previous_effect_object() => {
                Err("PreviousEffectObject is available only to an inline Conditional effect".into())
            }
            // Valakut is the only named user; an amount such as "damage equal to the number of
            // other Mountains" needs its own card before resolution-time binding is admitted.
            Amount::Count(expression) if expression.references_observed_object() => Err(
                "an event-observed count is available only to an intervening-if condition".into(),
            ),
            Amount::Count(expression) => expression
                .validate_with_target_power(allow_chosen_target_power, allow_recipient_hand_count),
            Amount::DivideRoundedDown { amount, divisor } => {
                if *divisor == 0 {
                    return Err("DivideRoundedDown divisor must be positive".into());
                }
                amount.validate_with_target_power(
                    allow_chosen_target_power,
                    allow_recipient_hand_count,
                )
            }
            Amount::Fixed(_) | Amount::X | Amount::CastCost(_) | Amount::EventCount => Ok(()),
        }
    }
}

impl From<u32> for Amount {
    fn from(n: u32) -> Self {
        Amount::Fixed(n)
    }
}

impl Serialize for Amount {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Amount::Fixed(n) => s.serialize_u32(*n),
            Amount::CastCost(value) => {
                let mut variant = s.serialize_struct_variant("Amount", 2, "CastCost", 3)?;
                variant.serialize_field("cast_cost", &value.condition)?;
                variant.serialize_field("when_true", &value.if_selected)?;
                variant.serialize_field("otherwise", &value.otherwise)?;
                variant.end()
            }
            Amount::X => s.serialize_str("X"),
            Amount::Conditional {
                condition,
                when_true,
                otherwise,
            } => {
                let mut variant = s.serialize_struct_variant("Amount", 0, "Conditional", 3)?;
                variant.serialize_field("condition", condition)?;
                variant.serialize_field("when_true", when_true)?;
                variant.serialize_field("otherwise", otherwise)?;
                variant.end()
            }
            Amount::Count(expression) => {
                s.serialize_newtype_variant("Amount", 1, "Count", expression)
            }
            Amount::EventCount => s.serialize_unit_variant("Amount", 4, "EventCount"),
            Amount::DivideRoundedDown { amount, divisor } => {
                let mut variant =
                    s.serialize_struct_variant("Amount", 3, "DivideRoundedDown", 2)?;
                variant.serialize_field("amount", amount)?;
                variant.serialize_field("divisor", divisor)?;
                variant.end()
            }
        }
    }
}

#[derive(Deserialize)]
enum AmountVariant {
    CastCost,
    Conditional,
    Count,
    EventCount,
    DivideRoundedDown,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum ConditionalField {
    Amount,
    CastCost,
    Condition,
    Divisor,
    WhenTrue,
    Otherwise,
}

struct ConditionalAmountVisitor;

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum DivideField {
    Amount,
    Divisor,
}

struct DivideRoundedDownVisitor;

impl<'de> serde::de::Visitor<'de> for DivideRoundedDownVisitor {
    type Value = Amount;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("DivideRoundedDown(amount: ..., divisor: ...)")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut amount = None;
        let mut divisor = None;
        while let Some(field) = map.next_key()? {
            match field {
                DivideField::Amount => {
                    if amount.is_some() {
                        return Err(serde::de::Error::duplicate_field("amount"));
                    }
                    amount = Some(map.next_value()?);
                }
                DivideField::Divisor => {
                    if divisor.is_some() {
                        return Err(serde::de::Error::duplicate_field("divisor"));
                    }
                    divisor = Some(map.next_value()?);
                }
            }
        }
        Ok(Amount::DivideRoundedDown {
            amount: Box::new(amount.ok_or_else(|| serde::de::Error::missing_field("amount"))?),
            divisor: divisor.ok_or_else(|| serde::de::Error::missing_field("divisor"))?,
        })
    }
}

impl<'de> serde::de::Visitor<'de> for ConditionalAmountVisitor {
    type Value = Amount;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Conditional(condition: ..., when_true: ..., otherwise: ...)")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut condition = None;
        let mut cast_cost = None;
        let mut amount = None;
        let mut divisor = None;
        let mut when_true = None;
        let mut otherwise = None;
        while let Some(field) = map.next_key()? {
            match field {
                ConditionalField::Amount => {
                    if amount.is_some() {
                        return Err(serde::de::Error::duplicate_field("amount"));
                    }
                    amount = Some(map.next_value()?);
                }
                ConditionalField::CastCost => {
                    if cast_cost.is_some() {
                        return Err(serde::de::Error::duplicate_field("cast_cost"));
                    }
                    cast_cost = Some(map.next_value()?);
                }
                ConditionalField::Condition => {
                    if condition.is_some() {
                        return Err(serde::de::Error::duplicate_field("condition"));
                    }
                    condition = Some(map.next_value()?);
                }
                ConditionalField::Divisor => {
                    if divisor.is_some() {
                        return Err(serde::de::Error::duplicate_field("divisor"));
                    }
                    divisor = Some(map.next_value()?);
                }
                ConditionalField::WhenTrue => {
                    if when_true.is_some() {
                        return Err(serde::de::Error::duplicate_field("when_true"));
                    }
                    when_true = Some(map.next_value()?);
                }
                ConditionalField::Otherwise => {
                    if otherwise.is_some() {
                        return Err(serde::de::Error::duplicate_field("otherwise"));
                    }
                    otherwise = Some(map.next_value()?);
                }
            }
        }
        if let Some(inner) = amount {
            if condition.is_some()
                || cast_cost.is_some()
                || when_true.is_some()
                || otherwise.is_some()
            {
                return Err(serde::de::Error::custom(
                    "divided amount cannot combine with conditional amount fields",
                ));
            }
            return Ok(Amount::DivideRoundedDown {
                amount: Box::new(inner),
                divisor: divisor.ok_or_else(|| serde::de::Error::missing_field("divisor"))?,
            });
        }
        if divisor.is_some() {
            return Err(serde::de::Error::missing_field("amount"));
        }
        if let Some(condition_value) = cast_cost {
            if condition.is_some() {
                return Err(serde::de::Error::custom(
                    "amount cannot combine live and cast-cost conditions",
                ));
            }
            return Ok(Amount::CastCost(CastCostConditionalAmount {
                condition: condition_value,
                if_selected: when_true
                    .ok_or_else(|| serde::de::Error::missing_field("when_true"))?,
                otherwise: otherwise.ok_or_else(|| serde::de::Error::missing_field("otherwise"))?,
            }));
        }
        Ok(Amount::Conditional {
            condition: condition.ok_or_else(|| serde::de::Error::missing_field("condition"))?,
            when_true: when_true.ok_or_else(|| serde::de::Error::missing_field("when_true"))?,
            otherwise: otherwise.ok_or_else(|| serde::de::Error::missing_field("otherwise"))?,
        })
    }
}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct AmountVisitor;
        impl<'de> serde::de::Visitor<'de> for AmountVisitor {
            type Value = Amount;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(
                    "a non-negative integer, the string \"X\", Conditional(...), Count(...), or EventCount",
                )
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Amount, E> {
                u32::try_from(v)
                    .map(Amount::Fixed)
                    .map_err(|_| E::custom("amount must fit a non-negative u32"))
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Amount, E> {
                u32::try_from(v)
                    .map(Amount::Fixed)
                    .map_err(|_| E::custom("amount must be non-negative"))
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Amount, E> {
                match v {
                    "X" => Ok(Amount::X),
                    "EventCount" => Ok(Amount::EventCount),
                    _ => Err(E::custom(format!(
                        "unknown amount {v:?}, expected \"X\" or \"EventCount\""
                    ))),
                }
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Amount, E> {
                Ok(Amount::EventCount)
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Amount, A::Error> {
                ConditionalAmountVisitor.visit_map(map)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Amount, A::Error> {
                let expression = seq
                    .next_element::<CountExpression>()?
                    .ok_or_else(|| serde::de::Error::invalid_length(0, &self))?;
                if seq.next_element::<serde::de::IgnoredAny>()?.is_some() {
                    return Err(serde::de::Error::invalid_length(2, &self));
                }
                Ok(Amount::Count(expression))
            }
            fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<Amount, A::Error> {
                let (variant, access) = data.variant::<AmountVariant>()?;
                match variant {
                    AmountVariant::CastCost => access.struct_variant(
                        &["cast_cost", "when_true", "otherwise"],
                        ConditionalAmountVisitor,
                    ),
                    AmountVariant::Conditional => access.struct_variant(
                        &["condition", "when_true", "otherwise"],
                        ConditionalAmountVisitor,
                    ),
                    AmountVariant::Count => {
                        let expression: CountExpression = access.newtype_variant()?;
                        Ok(Amount::Count(expression))
                    }
                    AmountVariant::EventCount => {
                        access.unit_variant()?;
                        Ok(Amount::EventCount)
                    }
                    AmountVariant::DivideRoundedDown => {
                        access.struct_variant(&["amount", "divisor"], DivideRoundedDownVisitor)
                    }
                }
            }
        }
        d.deserialize_any(AmountVisitor)
    }
}

/// How a multi-target damage effect assigns its damage. This is shared by Fire (choose the
/// allocation while casting) and Fireball (divide evenly as it resolves), rather than baking a
/// card-specific branch into the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DamageDivision {
    #[default]
    ChooseAtCast,
    EvenAtResolution,
    /// The authored amount is dealt independently to each legal target (Prismari Charm, Dual Shot).
    PerTarget,
}

/// How much life a [`SpellEffectKind::LoseLife`] causes each recipient to lose.
///
/// Kept separate from [`Amount`] on purpose: `TargetManaValue` specifically needs the resolving
/// spell's target, so folding it into `Amount` would force target context through call sites
/// where it is meaningless. Amounts that need only shared engine context use [`Self::Amount`].
///
/// Named for widening — a later `TargetPower` (Rite of Consumption, Fling) or
/// `ManaValueOfRevealedCard` (Dark Confidant) is an added variant, not a rename.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeAmount {
    /// A literal amount baked into the card data (Thoughtseize: `Fixed(2)`).
    Fixed(u32),
    /// Any amount the shared [`Amount`] vocabulary computes as the instruction resolves: "you
    /// lose X life, where X is your speed" (The Speed Demon) and "each opponent loses life equal
    /// to the number of creatures you control" wordings. Write a plain number as `Fixed`.
    Amount(Box<Amount>),
    /// CR 202.3: the mana value of the object this spell targets (Reanimate). Legal only in an
    /// effect list that also contains a target-bearing effect — enforced at registry load.
    TargetManaValue,
    /// Mana value captured from an immediately preceding typed RevealTopCardToHand result.
    /// Legal only as a resolving CardProgram input, never from current hidden-zone state.
    RevealedCardManaValue,
}

#[cfg(test)]
mod hand_size_count_tests {
    use super::*;

    #[test]
    fn recipient_hand_count_is_limited_to_recipient_bound_mill() {
        use crate::primitives::{PlayerRecipient, SpellEffectKind};

        let amount: Amount = ron::from_str("Count(CardsInHandForRecipient)")
            .expect("recipient-bound hand counts deserialize");
        let nested: Amount = ron::from_str(
            "DivideRoundedDown(amount: Count(Affine(constant: 0, terms: [(coefficient: 1, quantity: CardsInHandForRecipient)])), divisor: 2)",
        )
        .expect("the recipient count remains composable inside the existing amount forms");
        let mill: SpellEffectKind =
            ron::from_str("Mill(count: Count(CardsInHandForRecipient), who: EachOpponent)")
                .expect("an each-opponent mill can bind the recipient count");
        let controller_mill: SpellEffectKind =
            ron::from_str("Mill(count: Count(CardsInHandForRecipient), who: Controller)")
                .expect("a controller mill can bind its recipient count");
        let nested_mill = SpellEffectKind::Mill {
            count: nested.clone(),
            who: PlayerRecipient::EachOpponent,
        };
        assert!(mill.validate(EffectContext::Ability).is_ok());
        assert!(controller_mill.validate(EffectContext::Ability).is_ok());
        assert!(nested_mill.validate(EffectContext::Ability).is_ok());

        assert!(amount.validate_live().is_err());
        assert!(nested.validate_live().is_err());
        assert!(nested.validate_cost(true).is_err());
        assert!(nested.validate_entry(true).is_err());
        assert!(SpellEffectKind::Draw {
            count: amount,
            who: PlayerRecipient::EachOpponent,
        }
        .validate(EffectContext::Ability)
        .is_err());

        assert!(
            SpellEffectKind::Mill {
                count: Amount::Fixed(3),
                who: PlayerRecipient::EachOpponent,
            }
            .validate(EffectContext::Ability)
            .is_ok(),
            "ordinary scalar mill remains valid"
        );
    }

    #[test]
    fn affected_player_results_reject_cost_entry_static_and_unscoped_effect_contexts() {
        let expression: CountExpression = ron::from_str(
            "CardsMatchingResultForAffectedPlayer(filter:(source:PreviousEffect,action:Discard,players:All))"
        ).unwrap();
        let amount = Amount::Count(expression.clone());
        assert!(expression
            .validate_static_count(crate::primitives::StaticReadConsumer::BattlefieldPtModifier)
            .is_err());
        assert!(amount.validate_cost(true).is_err());
        assert!(amount.validate_entry(true).is_err());
        assert!(amount.validate_effect(EffectContext::Spell).is_err());
        assert!(amount.validate_player_effect(EffectContext::Spell).is_ok());
        assert!(ron::from_str::<CountExpression>(
            "Affine(terms:[(coefficient:1,quantity:CardsMatchingResultForAffectedPlayer(filter:(source:PreviousEffect,action:Discard,players:All)))])"
        ).unwrap().validate().is_err());
    }

    #[test]
    fn card_result_characteristic_sum_accepts_mana_value_selector() {
        let expression: CountExpression = ron::from_str(
            "CardResultCharacteristicSum(filter:(source:PreviousEffect,action:Mill,players:Opponents),characteristic:ManaValue)",
        )
        .expect("typed card-result sums should accept the existing mana-value selector");
        assert!(expression.validate().is_ok());
    }

    #[test]
    fn mana_value_card_result_sum_rejects_payment_discard_input() {
        let expression: CountExpression = ron::from_str(
            "CardResultCharacteristicSum(filter:(source:Payment,action:Discard,players:Controller),characteristic:ManaValue)",
        )
        .unwrap();
        assert_eq!(
            expression.validate().unwrap_err(),
            "ManaValue card-result sums require a Payment Exile result, or a PreviousEffect or PerformedAction Mill or Discard result"
        );
    }

    #[test]
    fn mana_value_card_result_sum_accepts_only_mill_and_discard_actions() {
        let discard: CountExpression = ron::from_str(
            "CardResultCharacteristicSum(filter:(source:PreviousEffect,action:Discard,players:Controller),characteristic:ManaValue)",
        )
        .unwrap();
        assert!(discard.validate().is_ok());
        let expression: CountExpression = ron::from_str(
            "CardResultCharacteristicSum(filter:(source:PreviousEffect,action:Exile,players:Controller),characteristic:ManaValue)",
        )
        .unwrap();
        assert_eq!(
            expression.validate().unwrap_err(),
            "ManaValue card-result sums require a Payment Exile result, or a PreviousEffect or PerformedAction Mill or Discard result"
        );
    }

    #[test]
    fn mana_value_card_result_sum_accepts_a_payment_exile() {
        let expression: CountExpression = ron::from_str(
            "CardResultCharacteristicSum(filter:(source:Payment,action:Exile,players:Controller),characteristic:ManaValue)",
        )
        .unwrap();
        assert!(expression.validate().is_ok());
    }

    #[test]
    fn mana_value_card_result_sum_rejects_payment_mill_input() {
        let expression: CountExpression = ron::from_str(
            "CardResultCharacteristicSum(filter:(source:Payment,action:Mill,players:Controller),characteristic:ManaValue)",
        )
        .unwrap();
        assert_eq!(
            expression.validate().unwrap_err(),
            "ManaValue card-result sums require a Payment Exile result, or a PreviousEffect or PerformedAction Mill or Discard result"
        );
    }

    #[test]
    fn payment_discard_power_and_toughness_sums_remain_supported() {
        for characteristic in ["Power", "Toughness"] {
            let expression: CountExpression = ron::from_str(&format!(
                "CardResultCharacteristicSum(filter:(source:Payment,action:Discard,players:Controller),characteristic:{characteristic})"
            ))
            .unwrap();
            assert!(
                expression.validate().is_ok(),
                "the {characteristic} payment-result sum remains supported"
            );
        }
    }

    #[test]
    fn previous_effect_characteristic_sum_requires_a_typed_program_input() {
        use crate::primitives::{PlayerRecipient, SpellEffectKind};

        let amount = Amount::Count(CountExpression::CardResultCharacteristicSum {
            filter: CardResultFilter {
                source: CardResultSource::PreviousEffect,
                action: CardResultAction::Mill,
                players: RelativePlayerSet::Controller,
                card_type: None,
                required_designations: Vec::new(),
            },
            characteristic: ObjectCharacteristic::ManaValue,
        });
        assert!(amount.validate_effect(EffectContext::Ability).is_ok());
        assert!(amount.validate_cost(true).is_err());
        assert!(amount.validate_entry(true).is_err());
        assert!(amount.validate_live().is_err());
        let mill = SpellEffectKind::Mill {
            count: Amount::Fixed(3),
            who: PlayerRecipient::Controller,
        };
        let damage = SpellEffectKind::DamagePlayer {
            amount: amount.clone(),
            who: PlayerRecipient::Controller,
        };
        assert!(
            SpellEffectKind::validate_list(&[mill.clone(), damage.clone()])
                .unwrap_err()
                .contains("PreviousEffect references require an authored Program")
        );

        let wrong_recipient = SpellEffectKind::Mill {
            count: Amount::Fixed(3),
            who: PlayerRecipient::EachOpponent,
        };
        assert!(
            SpellEffectKind::validate_list(&[wrong_recipient, damage.clone()])
                .unwrap_err()
                .contains("PreviousEffect references require an authored Program")
        );
        assert!(
            SpellEffectKind::validate_list(std::slice::from_ref(&damage))
                .unwrap_err()
                .contains("PreviousEffect references require an authored Program")
        );
        assert!(SpellEffectKind::validate_list(&[
            mill.clone(),
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(1),
                who: super::PlayerRecipient::Controller,
            },
            damage.clone(),
        ])
        .unwrap_err()
        .contains("PreviousEffect references require an authored Program"));

        let wrapped = SpellEffectKind::DamagePlayer {
            amount: Amount::DivideRoundedDown {
                amount: Box::new(amount),
                divisor: 2,
            },
            who: PlayerRecipient::Controller,
        };
        assert!(SpellEffectKind::validate_list(&[mill, wrapped])
            .unwrap_err()
            .contains("PreviousEffect references require an authored Program"));
    }

    #[test]
    fn previous_effect_characteristic_sum_is_rejected_by_mass_counter_effect() {
        use crate::primitives::{CounterKind, SpellEffectKind};

        let effect = SpellEffectKind::PutCountersAll {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Count(CountExpression::CardResultCharacteristicSum {
                filter: CardResultFilter {
                    source: CardResultSource::PreviousEffect,
                    action: CardResultAction::Mill,
                    players: RelativePlayerSet::Controller,
                    card_type: None,
                    required_designations: Vec::new(),
                },
                characteristic: ObjectCharacteristic::ManaValue,
            }),
            filter: Default::default(),
        };
        assert!(SpellEffectKind::validate_list(&[effect]).is_err());
    }

    #[test]
    fn previous_effect_characteristic_sum_is_rejected_by_attacked_recipient_damage() {
        use crate::primitives::SpellEffectKind;

        let effect = SpellEffectKind::DamageAttackedPlayerOrPlaneswalker {
            amount: Amount::Count(CountExpression::CardResultCharacteristicSum {
                filter: CardResultFilter {
                    source: CardResultSource::PreviousEffect,
                    action: CardResultAction::Mill,
                    players: RelativePlayerSet::Controller,
                    card_type: None,
                    required_designations: Vec::new(),
                },
                characteristic: ObjectCharacteristic::ManaValue,
            }),
        };
        assert!(SpellEffectKind::validate_list(&[effect]).is_err());
    }

    #[test]
    fn ghalta_power_sum_schema_rejects_static_scaling_and_invalid_filters() {
        let text = "BattlefieldPowerSum(filter:(controllers:Controller,matching:(kind: Creature)))";
        let quantity: CountExpression = ron::from_str(text).unwrap();
        assert!(quantity.validate().is_ok());
        assert!(quantity
            .validate_static_count(crate::primitives::StaticReadConsumer::BattlefieldPtModifier)
            .is_err());
        assert_eq!(
            ron::from_str::<CountExpression>(&ron::to_string(&quantity).unwrap()).unwrap(),
            quantity
        );
        let affine = CountExpression::Affine {
            constant: 6,
            terms: vec![QuantityTerm {
                coefficient: 1,
                quantity,
            }],
        };
        assert!(affine.validate().is_ok());
        assert!(affine
            .validate_static_count(crate::primitives::StaticReadConsumer::BattlefieldPtModifier)
            .is_err());
        let invalid: CountExpression = ron::from_str(
            "BattlefieldPowerSum(filter:(controllers:Controller,matching:(kind: AnyPermanent, required_subtypes: [\"\"])))",
        )
        .unwrap();
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn static_hand_size_count_accepts_only_the_source_controller() {
        assert!(CountExpression::CardsInHand {
            players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
        }
        .validate_static_count(crate::primitives::StaticReadConsumer::BattlefieldPtModifier)
        .is_ok());
        for players in [
            ConditionPlayerSet::AffectedPlayer,
            ConditionPlayerSet::ChosenTarget {
                group_index: 0,
                target_index: 0,
            },
        ] {
            assert!(CountExpression::CardsInHand { players }
                .validate_static_count(crate::primitives::StaticReadConsumer::BattlefieldPtModifier)
                .is_err());
        }
    }

    #[test]
    fn cards_in_hand_count_requires_a_single_player_selector() {
        let count = CountExpression::CardsInHand {
            players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
        };

        assert_eq!(
            count.validate().unwrap_err(),
            "CardsInHand requires a single player selector"
        );
    }

    #[test]
    fn cards_in_hand_count_accepts_the_affected_player() {
        let count = CountExpression::CardsInHand {
            players: ConditionPlayerSet::AffectedPlayer,
        };

        assert!(count.validate().is_ok());
    }
}

#[cfg(test)]
mod history_count_leaf_tests {
    use super::*;

    /// Every former count-less bounded condition is now one `CountExpression` leaf, so the same
    /// RON reads as a bounded `Quantity` predicate and as a resolving amount (#543).
    const LEAVES: &[&str] = &[
        "PlayersInGame(players: Opponents)",
        "PlayersMatching(players: Opponents, predicate: HasMoreThanController(metric: HandSize))",
        "PlayersMatching(players: All, predicate: LifeChangedThisTurn(change: Loss))",
        "PermanentCardsEnteredGraveyardThisTurn(players: Controller)",
        "PermanentCardsEnteredGraveyardThisTurn(players: Controller, permanent_type: Some(Artifact))",
        "PermanentsSacrificedThisTurn(players: Controller, permanent_type: Some(Creature))",
        "SpellsCastLastTurn(players: All, aggregate: Sum)",
        "SpellsCastLastTurn(players: All, aggregate: Maximum)",
        "CrimesCommittedThisTurn(players: Controller)",
        "PermanentsEnteredThisTurn(controllers: Controller, filter: (permanent_type: Some(Land)))",
        "PermanentsLeftBattlefieldThisTurn(controllers: Controller, filter: (permanent_type: Some(Creature)))",
        "SourceTotalCounterCount",
        "Devotion(color: Red)",
        "UnlockedRoomDoorCount(controllers: Controller)",
        "ObjectManaValue(object: Source)",
        "CreaturesBlocking(object: Source)",
    ];

    #[test]
    fn history_leaves_back_both_quantity_conditions_and_amounts() {
        for leaf in LEAVES {
            let condition: GameCondition =
                ron::from_str(&format!("Quantity(count: {leaf}, min: Some(2))"))
                    .unwrap_or_else(|error| panic!("{leaf} condition parses: {error}"));
            assert!(condition.validate().is_ok(), "{leaf} condition validates");
            let amount: Amount = ron::from_str(&format!("Count({leaf})"))
                .unwrap_or_else(|error| panic!("{leaf} amount parses: {error}"));
            assert!(amount.validate().is_ok(), "{leaf} amount validates");
            assert!(
                ron::from_str::<CountExpression>(leaf)
                    .unwrap()
                    .validate_static_count(
                        crate::primitives::StaticReadConsumer::BattlefieldPtModifier
                    )
                    .is_err(),
                "{leaf} is not admitted for static P/T scaling"
            );
        }
    }

    #[test]
    fn players_in_game_rejects_a_targeted_player() {
        let count: CountExpression = ron::from_str(
            "PlayersInGame(players: TargetedPlayer(group_index: 0, kind: AnyPlayer))",
        )
        .unwrap();
        assert!(count.validate().is_err());
    }

    #[test]
    fn players_matching_rejects_a_targeted_player() {
        let count: CountExpression = ron::from_str(
            "PlayersMatching(players: TargetedPlayer(group_index: 0, kind: AnyPlayer), predicate: AttackedThisTurn)",
        )
        .unwrap();
        assert!(count.validate().is_err());
        assert!(count.references_targeted_player());
    }

    #[test]
    fn players_matching_requires_its_predicate_and_reads_the_predicates_layers() {
        assert!(ron::from_str::<CountExpression>("PlayersMatching(players: Opponents)").is_err());
        let creatures: CountExpression = ron::from_str(
            "PlayersMatching(players: Opponents, predicate: HasFewerThanController(metric: CreatureCount))",
        )
        .unwrap();
        assert_eq!(
            creatures.layered_reads(),
            LayeredReads::battlefield(Some(CharacteristicLayer::Type))
        );
        let life: CountExpression = ron::from_str(
            "PlayersMatching(players: Opponents, predicate: HasFewerThanController(metric: LifeTotal))",
        )
        .unwrap();
        assert_eq!(life.layered_reads(), LayeredReads::default());
        // A layer-4 type effect gated on a creature comparison is dependency ordered (CR 613.8);
        // a layer-7 one reads the finished layer-1-5 snapshot. Both are admitted.
        let condition = GameCondition::Quantity {
            count: creatures,
            min: Some(1),
            max: None,
        };
        for writes in [
            CharacteristicLayer::Type,
            CharacteristicLayer::PowerToughness,
        ] {
            assert!(condition
                .layered_reads()
                .validate_for(StaticReadConsumer::LayeredEffectCondition { writes })
                .is_ok());
        }
    }

    #[test]
    fn source_history_leaves_require_a_source() {
        for leaf in [
            "SourceTotalCounterCount",
            "CreaturesBlocking(object: Source)",
            "PermanentsEnteredThisTurn(controllers: Controller, filter: (source_only: true))",
            "PermanentsLeftBattlefieldThisTurn(controllers: Controller, filter: (exclude_source: true))",
        ] {
            let amount = Amount::Count(ron::from_str(leaf).unwrap());
            assert!(amount.validate_source_context(false).is_err(), "{leaf}");
            assert!(amount.validate_source_context(true).is_ok(), "{leaf}");
        }
    }

    /// "Each creature blocking it" names the ability's source or its trigger's object, never a
    /// chosen or merely related object.
    #[test]
    fn creatures_blocking_counts_only_the_source_or_trigger_object() {
        let read = |object: &str| -> CountExpression {
            ron::from_str(&format!("CreaturesBlocking(object: {object})")).unwrap()
        };
        let triggering = read("TriggerObject");
        assert!(triggering.validate().is_ok());
        assert!(triggering.reads_trigger_object());
        assert!(Amount::Count(triggering).validate_live().is_err());
        for object in [
            "ChosenTarget(group_index: 0, target_index: 0)",
            "PreviousEffectObject",
            "TargetAlias(\"a\")",
            "CastCostObject",
            "AttachedObject",
        ] {
            assert!(read(object).validate().is_err(), "{object}");
            assert!(
                read(object).validate_condition_quantity().is_err(),
                "{object} condition"
            );
        }
    }

    #[test]
    fn previous_effect_object_mana_value_is_an_inline_condition_only() {
        let condition: GameCondition = ron::from_str(
            "Quantity(count: ObjectManaValue(object: PreviousEffectObject), max: Some(3))",
        )
        .unwrap();
        assert!(condition.references_previous_effect_object());
        assert!(condition.validate_live().is_err());
        let amount: Amount =
            ron::from_str("Count(ObjectManaValue(object: PreviousEffectObject))").unwrap();
        assert!(amount.validate().is_err());
    }
}
