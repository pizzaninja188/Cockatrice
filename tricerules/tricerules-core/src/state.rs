#[path = "state/operation_results.rs"]
mod operation_results;
pub(crate) use operation_results::{OperationInput, OperationResults, ResolutionFacts};
mod last_known_information;
pub use last_known_information::LastKnownInformation;
pub(crate) use last_known_information::LastKnownObject;
mod mana_pool;
pub use mana_pool::{ManaBucket, ManaCounts, ManaPool, ManaProvenance, RestrictedManaContribution};
mod mana_restrictions;
pub use mana_restrictions::{ManaRestrictionGroup, ManaRestrictionGroups};
mod phase_schedule;
pub(crate) use phase_schedule::{
    AddedCombatId, AdditionalPhase, CompelledAttackers, PhaseSchedule, PhaseSuccessor, TurnPhase,
};

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
pub use tricerules_card_model::primitives::DamageClass;
use tricerules_card_model::primitives::ResultSlotId;
use tricerules_card_model::primitives::{
    ActivatedAbilityDef, ArmySubtype, CardResultAction, CardSearchZone, CardTypeFilter,
    CastCostReceiptCondition, Color, ConditionalSearchDestination, ContinuousEffectKind,
    CounterKind, CounterPaymentOutcome, CreatureScopeFilter, DamagePreventionAdditionalEffect,
    DelayedTokenSacrificeTiming, EffectDuration, GameCondition, HandCardAction, Keyword,
    LibraryBottomOrder, LibraryLookRemainderPolicy, LibraryPlacement, LinkedExiledCardDestination,
    LinkedExiledCardPlayKind, ManaAmount, ObjectCastCostKind, ObjectFilter,
    PermanentChoiceConstraint, PermanentSacrificeScope, PermanentTypeFilter,
    ResolvingPermanentModifier, ResultType, SearchDestination, SearchSelectionConstraint,
    SearchSelectionSlot, SearchZoneSelection, StaticEmblemEffect, TriggeredAbilityDef,
    TypeLineReplacement, ZoneCardFilter,
};
use tricerules_card_model::primitives::{
    DamageModification, DamagePreventionDirection, DamagePreventionSubject, DamageRecipientScope,
    DamageSourceScope, PreventedDamageSourceFilter,
};
use tricerules_card_model::primitives::{PlayerRecipient, ResolutionBranchDef, ResolutionCost};
pub use tricerules_card_model::AbilityDefinitionId;
use tricerules_card_model::{
    is_creature_type, AbilityLinkId, CardFace, CastCostOptionRef, ChoiceId, DiscardResultOutcome,
    ExiledCohortId, ManaCost, ManaSymbol, ModeId, ProgramOwnerId,
};
use tricerules_proto::ruled::v1::{
    CardsRevealed, ChoiceKind, ResolutionChoiceRequired, RuledEvent, TokenCreated,
};

pub type PlayerId = i32;
pub type ObjectId = u32;

/// Opaque identity for one engine-published resolution offer. Only nonzero values identify
/// actionable offers; zero marks unpublished, retired, or informational state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResolutionPromptId(u64);

impl ResolutionPromptId {
    pub(crate) const UNASSIGNED: Self = Self(0);

    pub const fn get(self) -> u64 {
        self.0
    }

    pub(crate) const fn assigned(value: u64) -> Option<Self> {
        if value == 0 {
            None
        } else {
            Some(Self(value))
        }
    }
}

/// CR 607.5a: an acquired linked pair cannot borrow a choice made by an earlier occurrence.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LinkedChoiceOccurrence {
    NativeOrTokenBase,
    AcquiredCopy(u64),
}

/// CR 607.5: each acquired copy of a linked exile pair has its own exact occurrence.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum LinkedExileOccurrence {
    NativeOrTokenBase,
    AcquiredCopy(u64),
    /// CR 607.2: abilities had from one graveyard card are linked only to each other.
    GraveyardCard {
        card: ObjectId,
        card_zone_change: u64,
    },
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct LinkedChoiceKey {
    pub(crate) source_object_id: ObjectId,
    pub(crate) source_zone_change: u64,
    pub(crate) producer: AbilityDefinitionId,
    pub(crate) link_id: AbilityLinkId,
    pub(crate) occurrence: LinkedChoiceOccurrence,
}

/// The value a linked as-enters choice recorded (CR 607.2d).
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum LinkedChoiceValue {
    Opponent(PlayerId),
    CreatureType(String),
    Color(Color),
    ManaValueParity(tricerules_card_model::primitives::Parity),
}

/// What a waiting as-enters choice offers. The opponents are fixed when the prompt is made, so a
/// branch index keeps its meaning after another player leaves.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum LinkedChoiceOptions {
    Opponent(Vec<PlayerId>),
    CreatureType,
    Color,
    ManaValueParity,
}

/// One made choice. It belongs to one ability occurrence on one permanent incarnation, is not a
/// copiable value, and is forgotten when that permanent leaves the battlefield.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct LinkedChoiceRecord {
    pub key: LinkedChoiceKey,
    pub value: LinkedChoiceValue,
}

/// CR 104: a game ends either with a winner or in a draw. Windfall's simultaneous
/// library losses and Risky Shortcut's simultaneous life losses share the draw outcome.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameOutcome {
    Winner(PlayerId),
    Draw,
}

/// One printed linked-ability pair on one exact CR 400.7 source incarnation.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LinkedExileKey {
    pub source_object_id: ObjectId,
    pub source_zone_change: u64,
    pub producer: AbilityDefinitionId,
    pub ability_link_id: AbilityLinkId,
    pub occurrence: LinkedExileOccurrence,
}

/// One exact object generation placed into exile by a linked producer ability.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LinkedExiledObject {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
}

/// Why the discard is performed; Library of Leng applies only to Effect.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscardCause {
    Effect,
    Cost,
    Cleanup,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProposedDiscard {
    pub player: PlayerId,
    pub object: TriggerObjectRef,
    pub cause: DiscardCause,
    pub destination: Option<Zone>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingDiscardBatch {
    pub cards: Vec<ProposedDiscard>,
    pub current: usize,
    pub revealed: bool,
    pub library_orders: BTreeMap<PlayerId, Vec<ObjectId>>,
    pub completion: DiscardCompletion,
}

#[derive(serde::Serialize, Debug, Clone, Default)]
pub(crate) enum DiscardCompletion {
    #[default]
    Ordinary,
    OpponentRound(PendingOpponentDiscardRound),
    /// Players who each chose their own cards. A player who leaves takes only their own cards out
    /// of the batch. `outlives_controller` when the rest is still carried out after the ability's
    /// controller leaves (CR 608.2m).
    PlayerSet {
        outlives_controller: bool,
    },
    /// "Sacrifice a permanent or discard a card": other players' accepted sacrifices, which
    /// happen in the same event as this batch's discards.
    WithSacrifice(Box<PendingPlayerSetSacrifice>),
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpponentDiscardPayment {
    Pending,
    LegallyChosenToPay,
    Declined,
    Unpayable,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingOpponentDiscardRound {
    pub stack_id: ObjectId,
    pub leaf_index: u32,
    pub controller: PlayerId,
    pub amount: u32,
    pub occurrence: String,
    pub outcomes: Vec<(PlayerId, OpponentDiscardPayment)>,
    pub public_reveals: Vec<CardsRevealed>,
}

/// Event-time semantic discard facts, never inferred from the eventual destination.
#[derive(serde::Serialize, Debug, Clone)]
pub struct DiscardReceipt {
    pub player: PlayerId,
    pub object_id: ObjectId,
    pub before_generation: u64,
    pub after_generation: u64,
    pub destination: Zone,
    pub cause: DiscardCause,
    /// None for an unrevealed hidden-zone destination (CR 701.9c).
    pub known_card_id: Option<String>,
    /// Destination-incarnation colors at the completed discard event, when observable.
    /// None preserves undefined characteristics and stale or unavailable event evidence.
    pub known_colors: Option<Vec<Color>>,
}

/// One semantic CR 701.9 discard action: every card one instruction, cost, or turn-based action
/// caused one player to discard, captured after replacement destinations committed. Megrim and
/// Waste Not observe each contained card; "discard one or more cards" observers (CR 603.2c) see
/// the committed batch once and read `cards.len()` as the event-time count.
#[derive(serde::Serialize, Debug, Clone)]
pub struct DiscardBatch {
    pub player: PlayerId,
    pub cards: Vec<DiscardReceipt>,
}

/// Committed CR 701.68 operation. A forced instruction can complete without a recipient;
/// optional payments always have one. Never infer payment from the surviving counter bag.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlightReceipt {
    pub player: PlayerId,
    pub count: u32,
    pub creature: Option<TriggerObjectRef>,
}

/// Private rules-only action/count facts for one card, with optional evidence of one exact
/// committed movement. Action facts alone do not prove that the card remains in any zone.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct CardResultEntry {
    pub action: CardResultAction,
    pub affected_player: PlayerId,
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub matched_card_types: Vec<CardTypeFilter>,
    /// Designations the permanent had as the action was taken; recorded for cost payments.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub designations: Vec<tricerules_card_model::PermanentDesignation>,
    pub provenance: CardResultProvenance,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CardResultProvenance {
    ActionFacts,
    CommittedMovement {
        input_zone: Zone,
        input_generation: u64,
        owner: PlayerId,
        actual_output_zone: Zone,
        output_visibility: CardResultOutputVisibility,
        /// Outside-stack mana value captured with this exact movement receipt. It is present only
        /// when the committed output is face-up and the card definition is available.
        outside_stack_mana_value: Option<u32>,
    },
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CardResultOutputVisibility {
    FaceUpPublic,
    UnknownHidden,
}

#[derive(serde::Serialize, Debug, Clone, Default)]
pub(crate) struct CardResultCohort {
    pub cards: Vec<CardResultEntry>,
    #[serde(default)]
    pub program_discard_result: Option<ProgramDiscardResult>,
    /// The instruction could do only part of what it was told, such as milling three cards from a
    /// two-card library (CR 609.3). The cards it did move remain in `cards`; a "when you do"
    /// reflexive trigger reads this as the action not having been performed (Wick's Patrol).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub incomplete: bool,
}

/// Characteristics captured for one committed card in a typed discard result. A hidden Library of
/// Leng destination records `UnknownHidden` (CR 701.9c); an empty known type list or a zero mana
/// value is never used as a proxy for hidden information.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum DiscardCardKnowledge {
    Known {
        types: Vec<CardTypeFilter>,
        /// Mana value outside the stack, where X is 0 (CR 202.3e).
        mana_value: u32,
    },
    UnknownHidden,
}

impl DiscardCardKnowledge {
    /// Undefined characteristics match nothing (CR 701.9c).
    pub(crate) fn matches(
        &self,
        filter: tricerules_card_model::primitives::DiscardedCardFilter,
    ) -> bool {
        use tricerules_card_model::primitives::DiscardedCardFilter;
        match filter {
            DiscardedCardFilter::ManaValueAtLeast(minimum) => {
                matches!(self, Self::Known { mana_value, .. } if *mana_value >= minimum)
            }
        }
    }

    pub(crate) fn matches_type(&self, card_type: CardTypeFilter) -> bool {
        matches!(self, Self::Known { types, .. } if types.contains(&card_type))
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct DiscardCardResultEntry {
    pub affected_player: PlayerId,
    pub knowledge: DiscardCardKnowledge,
}

/// Typed result of one program-owned discard instruction. Semantic CR 701.9 receipts and the
/// non-identifying card cohort are retained separately for event consumers and result branches.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProgramDiscardResult {
    pub outcome: DiscardResultOutcome,
    pub batches: Vec<DiscardBatch>,
    pub cards: Vec<DiscardCardResultEntry>,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct TargetedPlayerPermanent {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub owner: PlayerId,
}

/// Private battlefield-membership receipt for current control information that becomes LKI if its
/// player leaves during a parked resolution choice. It never freezes the live player's later set.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct TargetedPlayerControlCohort {
    /// Last-known player whose control information the object receipt represents.
    pub player_id: PlayerId,
    pub permanents: Vec<TargetedPlayerPermanent>,
}

/// Private generation-bound proof that one counter instruction actually changed its recipient.
/// It is consumed only by the immediately following instruction and never crosses protobuf.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CounterPlacementReceipt {
    /// Who put the counters there (CR 122.6a for an entering permanent).
    pub actor: PlayerId,
    pub object: TriggerObjectRef,
    pub counter: CounterKind,
    pub count: u32,
    /// Exact counter totals captured at this placement, before later placements in the same batch.
    pub before: u32,
    pub after: u32,
}

/// The exact activated ability on the exact incarnation of a permanent.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActivationUseKey {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub identity: ActivationUseIdentity,
}

/// One activated ability on one CR 400.7 permanent object. Unlike [`ActivationUseKey`], this key
/// deliberately omits turn and face-status identity: a fresh object (a zone change) or a fresh
/// printed ability (a copy effect, see `GameEngine::install_copy_effect`) restores the allowance.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersistentActivationUseKey {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub occurrence: ActivatedAbilityOccurrence,
}

/// CR 113.2c identity of an ability occurrence. Infernal Scarring's static grant and
/// Abnormal Endurance's resolving grant must remain distinct even when their text is identical.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum TriggerAbilityOrigin {
    Printed(AbilityDefinitionId),
    StaticGrant {
        source_id: ObjectId,
        source_zone_change: u64,
        definition: AbilityDefinitionId,
    },
    /// A spell keyword instance belongs to the cast spell, while this nested value records which
    /// printed or granting occurrence supplied that instance at the cast boundary.
    SpellKeyword(SpellKeywordOrigin),
    ResolvingGrant {
        occurrence: u64,
        /// Optional immutable definition for an authored delayed child. The occurrence remains
        /// the identity; this definition only binds program compilation and presentation.
        definition: Option<AbilityDefinitionId>,
        /// Where the granted ability's authored node publishes: the granting card face, under
        /// the resolving stack item that created the grant. Fixed at resolution, so it is a pure
        /// function of the occurrence and never distinguishes otherwise-equal origins.
        presentation: Option<PresentationNode>,
    },
}

/// One keyword a resolved spell or ability gave an exact graveyard card until end of turn.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ActiveGraveyardKeywordGrant {
    /// Names this grant in a cast command; drawn from the exile permission counter.
    pub id: u64,
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub keyword: tricerules_card_model::GraveyardKeyword,
    pub cost: tricerules_card_model::GraveyardKeywordCost,
    /// Occurrence identity of the granted ability, for a granted embalm activation.
    pub origin: TriggerAbilityOrigin,
}

/// One authored presentation node's published location: an exact card face and the node's full
/// path within it (the same key the authoring visitor and presentation audit use).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PresentationNode {
    pub card_id: String,
    pub face_id: tricerules_card_model::CardFaceId,
    pub path: tricerules_card_model::PresentationPath,
}

impl serde::Serialize for PresentationNode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut node = serializer.serialize_struct("PresentationNode", 3)?;
        node.serialize_field("card_id", &self.card_id)?;
        node.serialize_field("face_id", &self.face_id)?;
        node.serialize_field("path", &self.path.to_string())?;
        node.end()
    }
}

/// Provenance for one spell-keyword trigger instance captured when a spell becomes cast.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SpellKeywordOrigin {
    Printed {
        keyword: tricerules_card_model::SpellKeyword,
        instance_index: u32,
    },
    StaticGrant {
        keyword: tricerules_card_model::SpellKeyword,
        source_id: ObjectId,
        source_zone_change: u64,
        definition: AbilityDefinitionId,
    },
    StaticEmblemGrant {
        keyword: tricerules_card_model::SpellKeyword,
        emblem_id: ObjectId,
        effect_index: usize,
    },
}

/// An activated ability occurrence on one recipient incarnation. Suppression and expiry do
/// not change its slot; a copied definition or a new granting source gets a distinct occurrence.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ActivatedAbilityOccurrence {
    Printed(AbilityDefinitionId),
    IntrinsicLandMana,
    Granted(TriggerAbilityOrigin),
    OfGraveyardCard(GraveyardCardAbility),
}

/// One activated ability a permanent has because a card in a graveyard has it (Thranduil, the
/// Elvenking). Two copies of a card give two abilities, and a card that leaves and returns gives a
/// new one.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GraveyardCardAbility {
    /// The permanent whose static ability grants it.
    pub source_id: ObjectId,
    pub source_zone_change: u64,
    /// That static ability; one permanent may have several.
    pub grant: AbilityDefinitionId,
    pub card: ObjectId,
    pub card_zone_change: u64,
    /// The ability on the graveyard card, which supplies its program and Oracle text.
    pub definition: AbilityDefinitionId,
}

impl ActivatedAbilityOccurrence {
    /// The authored ability this occurrence was printed as, on whichever card that is.
    pub fn definition(&self) -> Option<&AbilityDefinitionId> {
        match self {
            Self::Printed(definition)
            | Self::Granted(TriggerAbilityOrigin::StaticGrant { definition, .. })
            | Self::OfGraveyardCard(GraveyardCardAbility { definition, .. }) => Some(definition),
            Self::IntrinsicLandMana | Self::Granted(_) => None,
        }
    }
}

/// Loyalty's once-per-turn restriction belongs to the permanent, independently of which
/// printed or granted loyalty ability is selected. Individual authored limits use occurrences.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ActivationUseIdentity {
    Ability(ActivatedAbilityOccurrence),
    Loyalty,
    /// Counts resolutions rather than activations.
    Resolution(ActivatedAbilityOccurrence),
}

/// One activation the controller can be offered: an ability at its own cost, or the same ability at
/// an alternative cost (CR 118.9). Each keeps its own wire slot; limits, programs and the stack see
/// only the ability.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivatedAbilitySlot {
    pub occurrence: ActivatedAbilityOccurrence,
    pub alternative_cost: Option<ManaCost>,
}

impl From<ActivatedAbilityOccurrence> for ActivatedAbilitySlot {
    fn from(occurrence: ActivatedAbilityOccurrence) -> Self {
        Self {
            occurrence,
            alternative_cost: None,
        }
    }
}

/// Vector positions are wire slots, including inactive tombstones. No definitions or legality
/// are cached here: those are evaluated from the current rules state when the catalog is read.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivatedAbilitySlotLedger {
    pub zone_change_generation: u64,
    pub slots: Vec<ActivatedAbilitySlot>,
}

/// One ability on one CR 400.7 source incarnation. Control, turn and face-status generations
/// deliberately do not participate; the authored face belongs to the ability's provenance.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct TriggerUseKey {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub ability_origin: TriggerAbilityOrigin,
}

/// The ability that remembers which of its modes have been chosen.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ModalAbilityOrigin {
    Triggered(TriggerAbilityOrigin),
    Activated(ActivatedAbilityOccurrence),
}

/// One ability of one object that says "choose one that hasn't been chosen". Control isn't part of
/// it, so an opponent who gains Demonic Pact can't choose a mode chosen before.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModeMemoryKey {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub ability: ModalAbilityOrigin,
    /// Which copy effect gave the object this ability. A new copy effect gives it new abilities,
    /// and the earlier ones are the same abilities again when it ends (CR 707.2).
    pub(crate) copy_occurrence: Option<LinkedExileOccurrence>,
    /// The turn a "this turn" memory belongs to. `None` lasts as long as the object.
    pub turn_instance: Option<u64>,
}

/// Generation-aware identity for the distinct permanent observed by a trigger event. The
/// controller snapshot supplies CR 608.2h last known information if that permanent is gone.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerObjectRef {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub controller_at_event: PlayerId,
}

/// Generation-aware identity for the spell or ability whose target-selection event created a
/// trigger. Physical spells may reuse their object id after leaving and being cast again, so they
/// carry the stack-entry zone-change generation; virtual ability/copy ids are globally unique and
/// therefore use `None`.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackObjectRef {
    pub object_id: ObjectId,
    pub zone_change_generation: Option<u64>,
}

/// CR 725.1: the turn is ending because `resolving` told it to. The resolving object finishes
/// its instructions first, then leaves the stack for exile with everything else on it.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct TurnEnding {
    pub(crate) resolving: StackObjectRef,
    /// The resolving object's display label, for the public log.
    pub(crate) label: String,
}

/// Event-time identity and controller of the spell observed as a target. This is distinct from
/// `targeting_stack_object`, which identifies the spell or ability that chose the target.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerStackObjectRef {
    pub stack_object: StackObjectRef,
    pub controller_at_event: PlayerId,
}

/// One resolving Memory Jar activation's private hand-exile receipts.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct MemoryJarCohort {
    pub controller: PlayerId,
    pub cards: Vec<TriggerObjectRef>,
}

/// Event-time facts carried by a triggered ability from collection through resolution. Keeping
/// these together prevents target publication, target validation, and effect resolution from
/// reconstructing relationships after objects detach, change controller, or leave a zone.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TriggerContext {
    /// Closed Vronos delayed occurrence. Some(empty) is a resolving zero-target activation.
    pub delayed_phasing_cohort: Option<[Option<TriggerObjectRef>; 2]>,
    /// Private occurrence key for one Memory Jar delayed hand return.
    pub memory_jar_cohort: Option<ObjectId>,
    /// Event-time copy occurrence for a linked-exile producer/consumer pair. The stack item's
    /// card, face, and ability definition capture the other identity parts.
    pub(crate) linked_exile_occurrence: Option<LinkedExileOccurrence>,
    /// The exact permanent incarnation and cast-time choices observed by its self-entry trigger.
    pub entering_spell: Option<SpellEntryFact>,
    /// CR 400.7e public-zone incarnation reached by a self zone-change trigger.
    /// Hoarding Recluse and Myr Retriever exclude this card, not every later incarnation.
    pub source_after_zone_change: Option<TriggerObjectRef>,
    pub affected_player: Option<PlayerId>,
    pub observed_object: Option<TriggerObjectRef>,
    /// Exact graveyard incarnation captured by an admitted triggered-emblem event. This immutable
    /// receipt survives marker removal and remains distinct from the event's battlefield LKI.
    pub(crate) emblem_graveyard_object: Option<TriggerObjectRef>,
    pub observed_stack_object: Option<TriggerStackObjectRef>,
    pub targeting_stack_object: Option<StackObjectRef>,
    /// Exact virtual ability occurrence that completed its activation for this observer.
    pub activated_stack_object: Option<StackObjectRef>,
    pub attacking_player: Option<PlayerId>,
    pub defending_player: Option<PlayerId>,
    /// The player or planeswalker this source attacked. Battles deliberately populate neither:
    /// effects such as Scorch Spitter name only a player or planeswalker.
    pub attacked_player: Option<PlayerId>,
    pub attacked_planeswalker: Option<TriggerObjectRef>,
    /// Actual mana paid for the spell whose CR 601.2i cast event created this trigger.
    /// `None` for every other trigger event and for spell copies that were not cast.
    pub triggering_spell_mana_spent: Option<u64>,
    /// Distinct colors of that same payment, captured with it (Magmablood Archaic).
    pub triggering_spell_mana_colors_spent: Option<ManaColorsSpent>,
    /// Exact committed spell occurrence whose cast created this trigger. It remains captured
    /// even if that occurrence leaves the stack before the triggered ability resolves.
    pub(crate) triggering_spell: Option<StackObjectRef>,
    /// The X announced for the event that triggered the source's own ability: a permanent spell's
    /// X for its enters trigger, or the X in the disguise cost that turned the source face up (CR
    /// 107.3k). Other permanents observing the same event do not inherit it.
    pub source_chosen_x: Option<u32>,
    /// Committed cardinality of the trigger event, captured when the trigger is collected and
    /// read by `Amount::EventCount` ("that many"). Only triggers whose condition names a
    /// committed batch publish it; `None` everywhere else.
    pub event_count: Option<u32>,
    /// Whether the exact permanent observed on entry was put onto the battlefield by this same
    /// triggered ability occurrence. Captured once at the event boundary for CR 603.4 rechecks.
    pub entry_cause_matches_trigger_ability: Option<bool>,
    /// The permanents a grouped entry trigger observed together, as an index into
    /// [`GameState::trigger_object_groups`]. A copy of the ability refers to the same group.
    pub trigger_object_group: Option<u32>,
    /// The action a reflexive ability's "when you do" names, as an index into
    /// [`GameState::performed_actions`]. A copy of the ability refers to the same action.
    pub performed_action: Option<u32>,
    /// The shield whose prevented damage a delayed ability counts, as a key into
    /// [`GameState::prevented_damage_tallies`]. A copy of the ability reads the same tally.
    pub damage_prevention_shield: Option<u32>,
}

impl TriggerContext {
    /// Bind the spell whose cast caused the trigger, and what was spent on it.
    pub(crate) fn set_triggering_spell(&mut self, fact: &SpellCastFact) {
        self.triggering_spell_mana_spent = Some(fact.mana_spent);
        self.triggering_spell_mana_colors_spent = Some(fact.mana_colors_spent);
        self.triggering_spell = Some(fact.occurrence);
    }
}

/// Cast-time facts retained for the permanent that a spell becomes. Copies of spells inherit
/// their announced choices (CR 707.10), but permanent copy effects do not. The fact expires on the
/// next zone change; an already-created trigger retains its event-time copy. The cast's announced
/// costs and mana colors live in [`GameState::entered_spell_cast_receipts`] under the same
/// incarnation.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpellEntryFact {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub caster: Option<PlayerId>,
}

/// What one permanent incarnation's spell paid as it was cast. A copy of a spell keeps the
/// original's announced costs but spent no mana (CR 707.10), so its mana receipt is empty; a permanent
/// that was never a spell has no receipt at all.
#[derive(serde::Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct EnteredSpellCastReceipt {
    pub cost_options: Vec<CastCostOptionRef>,
    pub mana_spent: ManaSpent,
    /// CR 702.174a: the opponent the spell's gift was promised to, which the permanent's gift
    /// trigger gives the gift to (CR 702.174b).
    pub gift_recipient: Option<PlayerId>,
}

/// The game entity an Aura or Equipment is attached to. Players are represented explicitly;
/// their numeric ids must never be confused with engine object ids.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentRecipient {
    Object(ObjectId),
    Player(PlayerId),
}

/// Rules status for a phased-out permanent. `phase_in_with` identifies an indirectly phased
/// attachment's immediate parent incarnation; `direct_attachment_snapshot` preserves the exact
/// recipient incarnation for a directly phased Aura, Equipment, or Fortification.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct PhasedOutStatus {
    pub phase_out_under: PlayerId,
    /// CR 702.26n: the departed phasing controller's next would-begin turn boundary has passed.
    /// Only a direct root uses this marker to seed its next actual untap-step return.
    pub phase_in_due_after_departed_turn: bool,
    pub phase_in_with: Option<PhasedOutParentRef>,
    pub direct_attachment_snapshot: Option<PhasedOutAttachmentSnapshot>,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasedOutParentRef {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct PhasedOutAttachmentSnapshot {
    pub recipient: AttachmentRecipient,
    pub recipient_zone: Option<Zone>,
    pub recipient_zone_change_generation: Option<u64>,
}

/// Exact current exile incarnation linked to a prepared permanent (CR 722.3).
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparedExileCopyRef {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
}

/// Persistent prepared designation, separate from its optional active exile copy (CR 722.3c).
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparedPermanentDesignation {
    pub source_zone_change_generation: u64,
    pub active_exile_copy: Option<PreparedExileCopyRef>,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExilePlayPermissionScope {
    /// Cast one named face, used by Adventure (CR 715.3d).
    CastFace(usize),
    /// Play any otherwise-available spell or land face of the card.
    PlayCard,
    /// Cast any otherwise available spell face, but never play a land (Warp).
    CastCard,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExilePlayPermissionOrigin {
    Effect,
    Warp,
    Preparation {
        source_object_id: ObjectId,
        source_generation: u64,
    },
    /// CR 702.170d: the card is plotted. Its owner may cast it without paying its mana cost,
    /// only during their own main phase with an empty stack, on a later turn.
    Plot,
    /// Read live from a permanent's static ability about the cards exiled with it. Never stored in
    /// [`GameState::active_exile_play_permissions`].
    LinkedStatic {
        as_though_flash: bool,
    },
}

impl ExilePlayPermissionOrigin {
    /// CR 601.3b: whether the permission itself lets the spell be cast as though it had flash.
    pub fn grants_flash_timing(self) -> bool {
        matches!(
            self,
            Self::LinkedStatic {
                as_though_flash: true
            }
        )
    }

    /// CR 702.170d: a plotted card is cast at sorcery timing even when it is an instant or has
    /// flash. Every other origin follows the spell's own timing permissions.
    pub fn requires_sorcery_timing(self) -> bool {
        matches!(self, Self::Plot)
    }
}

/// The base mana cost authorized by an exile permission. Ordinary permissions retain the
/// printed face cost; effect-created alternatives replace only that base cost before the shared
/// CR 601 additional-cost and cost-modification pipeline runs.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum ExilePermissionCastCost {
    PrintedManaCost,
    AlternativeManaCost(ManaCost),
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ExilePlayPermissionGrant {
    pub scope: ExilePlayPermissionScope,
    pub cast_cost: ExilePermissionCastCost,
    pub origin: ExilePlayPermissionOrigin,
    pub available_after_turn_instance: Option<u64>,
    pub expiry: ExilePlayPermissionExpiry,
    /// CR 118.14: how mana may be spent on a spell cast with this permission.
    pub mana: tricerules_card_model::primitives::ManaSpendPermission,
}

/// When a newly granted exile permission ends. The grant resolves this to an [`EffectDuration`],
/// which reads the turns actually taken, so extra and skipped turns need no prediction.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExilePlayPermissionExpiry {
    /// No stated duration: the permission lasts while the exact object stays in exile.
    WhileExiled,
    /// "This turn": ends in the current turn's cleanup step.
    EndOfThisTurn,
    /// "Until the end of your next turn": ends in the cleanup step of the recipient's next turn.
    EndOfRecipientNextTurn,
}

impl From<tricerules_card_model::primitives::ExilePlayPermissionDuration>
    for ExilePlayPermissionExpiry
{
    fn from(duration: tricerules_card_model::primitives::ExilePlayPermissionDuration) -> Self {
        use tricerules_card_model::primitives::ExilePlayPermissionDuration as Duration;
        match duration {
            Duration::UntilEndOfRecipientNextTurn => Self::EndOfRecipientNextTurn,
            Duration::ThisTurn => Self::EndOfThisTurn,
        }
    }
}

impl ExilePlayPermissionGrant {
    pub fn printed(scope: ExilePlayPermissionScope, expiry: ExilePlayPermissionExpiry) -> Self {
        Self {
            scope,
            cast_cost: ExilePermissionCastCost::PrintedManaCost,
            origin: ExilePlayPermissionOrigin::Effect,
            available_after_turn_instance: None,
            expiry,
            mana: Default::default(),
        }
    }
}

/// One deterministic, generation-aware permission entry. Entries created by one resolving
/// spell or ability share a group id and source label for the client presentation snapshot.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ActiveExilePlayPermission {
    pub group_id: u64,
    pub player_id: PlayerId,
    pub source_label: String,
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub scope: ExilePlayPermissionScope,
    /// Discover additionally requires the chosen spell face's mana value to stay within the
    /// revealed-card threshold. `None` leaves ordinary exile permissions unrestricted.
    pub max_face_mana_value: Option<u32>,
    pub cast_cost: ExilePermissionCastCost,
    pub origin: ExilePlayPermissionOrigin,
    /// Warp is unavailable during the turn in which its delayed trigger exiled the card.
    pub available_after_turn_instance: Option<u64>,
    /// The duration that ends the permission in a cleanup step. `None` means while exiled.
    pub expires: Option<EffectDuration>,
    /// CR 118.14: how the player may spend mana on a spell cast with this permission.
    pub mana: tricerules_card_model::primitives::ManaSpendPermission,
}

impl ActiveExilePlayPermission {
    /// Whether this permission covers casting the card face down for its disguise cost of {3}: it
    /// lets the player cast the card itself for its cost, not one named face or an alternative.
    pub(crate) fn allows_disguise_cast(&self) -> bool {
        self.cast_cost == ExilePermissionCastCost::PrintedManaCost
            && matches!(
                self.scope,
                ExilePlayPermissionScope::PlayCard | ExilePlayPermissionScope::CastCard
            )
    }

    pub fn available_on_turn(&self, turn_instance: u64) -> bool {
        self.available_after_turn_instance
            .is_none_or(|turn| turn_instance > turn)
    }
}

/// Turn structure for vanilla (no first-strike or trample substeps).
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TurnStep {
    Untap,
    Upkeep,
    Draw,
    Main1,
    BeginCombat,
    DeclareAttackers,
    DeclareBlockers,
    /// CR 510.4 first combat damage step. Only entered when an attacker or blocker has first
    /// strike or double strike at the moment the combat damage step would begin. Both passes
    /// of combat damage live in their own step; the engine never lingers here if no first/double
    /// strike creature is involved.
    FirstStrikeDamage,
    CombatDamage,
    EndCombat,
    Main2,
    EndStep,
    Cleanup,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Stack,
    Exile,
    Command,
}

/// Event-time source of the latest committed move, for recipient projection only.
/// The generation, destination and command index prevent an older public move from
/// authorizing disclosure of a later hidden movement.
#[derive(serde::Serialize, Debug, Clone, Copy)]
pub(crate) struct MoveDisclosureReceipt {
    pub origin: Zone,
    pub destination: Zone,
    pub origin_face_down: bool,
    pub destination_generation: u64,
    pub command_index: u64,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct GameObject {
    pub id: ObjectId,
    /// CR 108.3: the player who started the game with this card in their deck. **Never changes**
    /// for the life of the object. Decides which zone the card goes to when it leaves the
    /// battlefield (CR 400.3), which player's hand/library/graveyard/exile it belongs to, and
    /// therefore what the hidden-info redaction is allowed to show whom.
    pub owner: PlayerId,
    /// CR 613 layer-2 base controller before continuous effects. Reanimation and other
    /// battlefield-entry instructions set this value; it resets to `owner` whenever the object
    /// leaves the battlefield (CR 400.7 — new object).
    pub base_controller: PlayerId,
    /// CR 110.2 current controller, materialized from layer 2 so turn, combat, trigger,
    /// legal-action, and per-player zone indexes all consume one authoritative value.
    /// `reindex_battlefield_control` updates this cache after continuous effects change and marks
    /// a creature summoning sick when the value changes (CR 302.6). `PlayerState::battlefield` is
    /// the corresponding control index; other per-player zone lists are ownership indexes.
    pub controller: PlayerId,
    pub card_id: String,
    /// CR 702.160 / 718.3: selected Prototype characteristics for this spell or battlefield
    /// incarnation. This is intrinsic state, separate from an acquired copy-layer override.
    pub prototyped: bool,
    /// CR 707.2 layer-1 values replacing the physical card's printed face while this object
    /// remains on the battlefield. Physical identity stays in `card_id`.
    pub copiable_values: Option<CopiableValues>,
    /// CR 111.3: intrinsic token identity, independent of registry membership and of later
    /// copy effects. Ordinary token makers and copy-token makers both populate this snapshot.
    /// It remains present after a zone change until the token ceases to exist.
    pub token_origin: Option<CopiableValues>,
    /// Intrinsic CR 707.8a token faces, independent of subsequently installed copy effects.
    pub token_faces: Option<Box<DoubleFacedToken>>,
    /// Incremented whenever a copy snapshot is installed. Intrinsic replacement identity uses
    /// this revision so abilities acquired from the copied face are evaluated once.
    pub copy_revision: u64,
    /// Stable identity of the currently active copy occurrence. Unlike `copy_revision`, this can
    /// be restored when a temporary copy effect expires and reveals an earlier copy effect.
    pub active_copy_occurrence: Option<u64>,
    pub zone: Zone,
    pub tapped: bool,
    pub summoning_sick: bool,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub damage: u32,
    /// True if this permanent has received any amount of damage from a source with deathtouch
    /// this turn (CR 702.2b / CR 704.5h). Cleared during the cleanup step alongside `damage`.
    pub deathtouch_damage: bool,
    /// Counters on this permanent (CR 122). `BTreeMap` for deterministic iteration/serialization.
    /// +X/+Y and -X/-Y counters here feed CR 613.4c layer 7c in the P/T computation; +1/+1 and
    /// -1/-1 counters also annihilate in pairs as a state-based action (CR 122.3). Unlike
    /// continuous effects, counters persist across cleanup — they are not until-end-of-turn
    /// effects.
    pub counters: BTreeMap<CounterKind, u32>,
    /// CR 613.7c timestamp shared by all present counters of each kind. Adding counters
    /// refreshes this timestamp; removing counters preserves it until the
    /// last one leaves.
    pub counter_timestamps: BTreeMap<CounterKind, u64>,
    /// CR 303.4 / CR 301.5 / 702.6: the object or player this Aura or Equipment is attached to.
    /// Equipment uses only [`AttachmentRecipient::Object`]. `None` means no attachment. Cleared
    /// on every battlefield exit under the CR 400.7 zone-change funnel.
    pub attached_to: Option<AttachmentRecipient>,
    /// CR 701.19: number of regeneration shields on this permanent. Each shield is a replacement
    /// effect: the next time this permanent would be destroyed, instead tap it, remove it from
    /// combat, and clear all damage from it. Shields expire at the cleanup step (like damage).
    pub regeneration_shields: u32,
    /// CR 712.4: which face is currently showing on the battlefield. 0 = front (default).
    /// Always 0 for Normal single-face cards; set from `StackItem.face_index` when a multi-face
    /// permanent enters the battlefield (MDFC, Transform, Flip). Engine reads characteristics
    /// through this so the active face's types/keywords/P/T are used everywhere, not the front.
    pub face_up_index: usize,
    /// CR 708: use the universal face-down permanent values in layer 1b while this object is on
    /// the battlefield. Its physical identity remains in `card_id` and is private to its current
    /// controller until the object is turned face up or revealed as it leaves the battlefield.
    pub face_down: bool,
    /// CR 708.2 / 708.7: the ability or rule that made this object face down on the stack or
    /// battlefield. It lists the face-down characteristics and how the object may be turned face
    /// up. Meaningful only while `face_down`; `None` is a face-down object with no such effect
    /// (a face-down exile card, or a permanent turned face down by an unlisted effect).
    pub face_down_effect: Option<FaceDownEffect>,
    /// CR 702.26: absence means the permanent is currently phased in.
    pub phase_status: Option<PhasedOutStatus>,
}

/// CR 708.2: the effect that defines a face-down object's characteristics. It applies to the
/// face-down object wherever it is and ends when the permanent is turned face up.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceDownEffect {
    /// CR 701.40a: a manifested 2/2 with no text. CR 701.40b turns it face up for its mana
    /// cost if it is a creature card.
    Manifest,
    /// CR 702.168a-b: cast with disguise as a 2/2 with ward {2}. CR 702.168d turns it face up
    /// for its disguise cost.
    Disguise,
    /// CR 701.58a: a cloaked 2/2 with ward {2}. CR 701.58b turns it face up for its mana cost if
    /// it is a creature card.
    Cloak,
}

impl FaceDownEffect {
    /// The rules definition holding the triggered abilities this effect lists (ward {2}), if any.
    pub fn listed_abilities_definition(self) -> Option<&'static str> {
        match self {
            Self::Manifest => None,
            Self::Disguise | Self::Cloak => {
                Some(tricerules_card_model::face_down::FACE_DOWN_WARD_2_ID)
            }
        }
    }

    /// CR 701.40b / 701.58b: whether the controller may turn it face up by paying the card's mana cost.
    pub fn allows_mana_cost_face_up(self) -> bool {
        matches!(self, Self::Manifest | Self::Cloak)
    }
}

/// Owned CR 707.2 copiable values. Registry identity remains available for resolving copied
/// abilities, while the cloned face also represents registry-backed token definitions directly.
#[derive(serde::Serialize, Debug, Clone)]
pub struct CopiableValues {
    /// Definition provenance when available; empty for inline or anonymous values.
    /// Rules execution uses the owned face, never requires this registry lookup.
    pub source_card_id: String,
    pub source_face_index: usize,
    pub face: CardFace,
    /// CR 718.3d: the copied permanent or token has the Prototype characteristics selected for
    /// the source object's current copiable values.
    pub prototyped: bool,
    /// CR 707.2 / 709.5: copied Rooms retain both printed door definitions. Unlock
    /// designations are status, not copiable values, so they live in [`GameState::room_states`].
    pub room_faces: Option<Vec<CardFace>>,
    pub display_name: String,
}

/// Owned intrinsic faces for a double-faced token. The object's face_up_index selects a face;
/// token_origin mirrors that face so ordinary copied-ability consumers share the same values.
#[derive(serde::Serialize, Debug, Clone)]
pub struct DoubleFacedToken {
    pub layout: tricerules_card_model::Layout,
    pub faces: [CopiableValues; 2],
}

/// CR 608.2h / 707.8a token construction snapshot, also retained for a departed source.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct TokenCopySnapshot {
    pub token_id: String,
    pub values: CopiableValues,
    pub faces: Option<Box<DoubleFacedToken>>,
    pub face_up_index: usize,
}

/// CR 709.5 battlefield designation state for one Room permanent. Door indexes are its stable
/// copiable placement; the designations themselves are reset by every zone change.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RoomState {
    pub unlocked: [bool; 2],
}

/// One noncopiable permanent designation (CR 701.60b, 719.3a) on one battlefield incarnation.
/// `timestamp` is the command index at which the designation began; abilities it grants order
/// against layer-6 ability removal by this timestamp (CR 613.7).
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesignationRecord {
    pub zone_change_generation: u64,
    pub timestamp: u64,
}

/// CR 716.2: a Class-level designation belongs to one battlefield object incarnation and is
/// deliberately separate from copiable values and counters.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassLevelDesignation {
    pub zone_change_generation: u64,
    pub level: u32,
}

impl RoomState {
    pub fn unlocked_indices(self) -> impl Iterator<Item = usize> {
        self.unlocked
            .into_iter()
            .enumerate()
            .filter_map(|(index, unlocked)| unlocked.then_some(index))
    }

    pub fn fully_unlocked(self) -> bool {
        self.unlocked.into_iter().all(|unlocked| unlocked)
    }
}

/// Runtime scope of one damage-prevention effect. Player ids use the engine's existing widened
/// `ObjectId` convention, so `Recipient` covers both players and permanents.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum DamagePreventionScope {
    Recipient(ObjectId),
    /// One exact CR 400.7 permanent generation. ObjectIds are reused across zone changes for
    /// relay identity, so the generation is part of the rules identity.
    RecipientInstance {
        object_id: ObjectId,
        zone_change_generation: u64,
    },
    /// Damage dealt by one source incarnation. Source identity is captured on the damage event,
    /// including through parked choices.
    SourceInstance {
        object_id: ObjectId,
        zone_change_generation: u64,
    },
    /// Every recipient (combat fogs pair this with `DamageClass::Combat`).
    AnyRecipient,
    /// A static prevention ability (CR 615 / 611.3a). The subject is resolved against current
    /// state at each damage event, so attachment, control and combat role are read when the
    /// damage would be dealt. `controller` is the emitted controller, used only if the source's
    /// current controller is unavailable.
    StaticSubject {
        source_id: ObjectId,
        controller: PlayerId,
        subject: DamagePreventionSubject,
        direction: DamagePreventionDirection,
        dealt_by: Option<PreventedDamageSourceFilter>,
    },
    /// The emblem's controller and planeswalkers that player currently controls.
    ControllerAndPlaneswalkers {
        controller: PlayerId,
    },
}

/// How much damage one active prevention effect can prevent.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamagePreventionAmount {
    All,
    FixedPerEvent(u32),
    Remaining(u32),
    /// Ajani's emblem (and Temple Altisaur's analogous amount): leave one damage per event.
    AllButOne,
}

/// Public display identity captured when an effect is created, independent of later zone moves.
/// Empty means a source-less or concealed effect, never an invitation to look up a hidden name.
#[derive(serde::Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplacementSourcePresentation {
    pub card_name: String,
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
}

/// One independently identifiable prevention effect. IDs are opaque ordering-choice values;
/// source identity is kept separate because several effects may come from one object.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ActiveDamagePrevention {
    pub id: u32,
    pub static_origin: Option<TriggerAbilityOrigin>,
    pub source_id: Option<ObjectId>,
    pub source_label: String,
    pub source_presentation: ReplacementSourcePresentation,
    pub scope: DamagePreventionScope,
    /// Combat/noncombat filter, orthogonal to `scope` (CR 120.2a-b / 510.2).
    pub damage: DamageClass,
    pub amount: DamagePreventionAmount,
    pub duration: EffectDuration,
    pub additional_effect: Option<DamagePreventionAdditionalEffect>,
}

/// One independently identifiable static damage-modifying effect. The source identity and static
/// origin keep copied or later face changes from rebinding a parked replacement choice.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ActiveDamageModification {
    pub id: u32,
    pub static_origin: Option<TriggerAbilityOrigin>,
    pub source_id: Option<ObjectId>,
    pub source_label: String,
    pub source_presentation: ReplacementSourcePresentation,
    /// Matched against the event's captured source; "you" is the current controller of
    /// `source_id`.
    pub sources: DamageSourceScope,
    pub recipients: DamageRecipientScope,
    pub modification: DamageModification,
    /// The ability's "as long as" condition, checked as each damage event is modified.
    pub condition: Option<GameCondition>,
    pub duration: EffectDuration,
}

/// A turn-scoped CR 614 replacement bound to one exact permanent generation. ObjectIds remain
/// stable across zone changes for relay identity, so the generation is part of the rules object.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ActiveDeathReplacement {
    pub source: ReplacementSourcePresentation,
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
}

/// A prohibition is not a prevention effect (CR 615.12). Keeping it in a separate collection
/// ensures prevention applications can still run without consuming finite effects.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamagePreventionProhibition {
    pub source_id: Option<ObjectId>,
}

impl GameObject {
    /// True if this object is a token (CR 111): created by an effect, not backed by a deck card.
    /// Tokens cease to exist as a state-based action once they leave the battlefield (CR 111.7).
    pub fn is_token(&self) -> bool {
        self.token_origin.is_some()
    }

    /// Number of counters of `kind` currently on this permanent (0 if none).
    pub fn counter_count(&self, kind: CounterKind) -> u32 {
        self.counters.get(&kind).copied().unwrap_or(0)
    }

    pub fn counter_timestamp(&self, kind: CounterKind) -> Option<u64> {
        (self.counter_count(kind) > 0)
            .then(|| self.counter_timestamps.get(&kind).copied())
            .flatten()
    }

    pub fn has_any_counter(&self) -> bool {
        self.counters.values().any(|count| *count > 0)
    }

    /// Add counters and refresh the timestamp of every counter of this kind as required by
    /// CR 613.7c. Saturation matches the engine's existing bounded counter arithmetic.
    pub fn add_counters(&mut self, kind: CounterKind, amount: u32, timestamp: u64) {
        if amount == 0 {
            return;
        }
        let count = self.counters.entry(kind).or_insert(0);
        *count = count.saturating_add(amount);
        self.counter_timestamps.insert(kind, timestamp);
    }

    /// Set the number of `kind` counters, dropping the map entry when `n` is 0 so an emptied
    /// counter kind never lingers (keeps the map minimal and iteration deterministic).
    pub fn set_counter(&mut self, kind: CounterKind, n: u32) {
        if n == 0 {
            self.counters.remove(&kind);
            self.counter_timestamps.remove(&kind);
        } else {
            self.counters.insert(kind, n);
            self.counter_timestamps.entry(kind).or_insert(0);
        }
    }

    /// Net (power, toughness) delta from every +X/+Y and -X/-Y counter (CR 122.1a, layer 7c per
    /// CR 613.4c). +1/+1 and -1/-1 pairs annihilate as an SBA (CR 122.3); this sum is the same
    /// before and after that SBA runs.
    pub fn counter_pt_delta(&self) -> (i64, i64) {
        self.counters
            .iter()
            .filter_map(|(kind, &count)| {
                let (power, toughness) = kind.power_toughness_delta()?;
                let count = i64::from(count);
                Some((i64::from(power) * count, i64::from(toughness) * count))
            })
            .fold((0, 0), |(power, toughness), (dp, dt)| {
                (power.saturating_add(dp), toughness.saturating_add(dt))
            })
    }

    /// Human-readable annotation of the counters on this permanent for client display,
    /// one line per counter kind (e.g. `"1 +1/+1 counter(s)"`). Empty string when the
    /// permanent has no counters. Iteration order is deterministic (`BTreeMap`).
    pub fn counter_annotation(&self) -> String {
        self.counters
            .iter()
            .filter(|&(_, &n)| n > 0)
            .map(|(kind, &n)| format!("{} {} counter(s)", n, kind.label()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PlayerState {
    pub id: PlayerId,
    pub life: i32,
    /// CR 122.1: counters on this player, keyed by their named kind.
    pub counters: BTreeMap<CounterKind, u32>,
    /// Out of game: lost
    pub has_lost: bool,
    /// CR 121.4/704.5b: an instruction attempted to draw more cards than remained in the library
    /// while a resolving effect was still in flight. CR 704.4 delays the state-based loss until
    /// that resolution finishes and before the next priority window; keeping it separate from
    /// `has_lost` lets mandatory trailing instructions (such as Uthros Scanship's discard) complete.
    pub pending_library_loss: bool,
    /// CR 702.195: an irreversible public player designation established by Storied.
    pub has_enduring_story: bool,
    /// CR 702.179b: no speed until a rule or effect sets one. A public value, not a counter.
    pub speed: Option<u32>,
    /// The turn whose one use of the inherent speed ability is spent (CR 702.179d). It is spent
    /// when the ability triggers, so countering that ability does not refund it.
    pub speed_triggered_turn_instance: Option<u64>,
    /// CR 613.11 timestamp of "you have no maximum hand size for the rest of the game".
    pub no_maximum_hand_size_since: Option<u64>,
    pub library: VecDeque<ObjectId>,
    pub hand: Vec<ObjectId>,
    pub battlefield: Vec<ObjectId>,
    pub graveyard: Vec<ObjectId>,
    pub exile: Vec<ObjectId>,
    /// Public cards declared as this player's Commander setup, outside the library.
    pub command_zone: Vec<ObjectId>,
    /// CR 903.3: physical commander designation survives zone changes and copying.
    pub declared_commander_object_ids: Vec<ObjectId>,
    /// CR 903.4: frozen union of the declared commanders' card color identities.
    pub color_identity: Vec<Color>,
    /// Initial declaration, retained even when all commanders leave the command zone.
    /// Distinguishes a colorless commander from no commander for War Room's life cost.
    pub has_declared_commander: bool,
    /// CR 903.8: committed command-zone casts by this player, per physical commander.
    pub commander_cast_counts: BTreeMap<ObjectId, u32>,
    /// CR 903.10a: combat damage received, per physical commander regardless of controller.
    pub commander_damage: BTreeMap<ObjectId, u32>,
    /// All of this player's mana with its provenance: CR 106.6 restrictions, CR 107.4h snow
    /// sources and firebending's end-of-combat retention. Events publish its unrestricted
    /// aggregate and per-group restricted columns; snow provenance stays engine-private.
    pub mana_pool: ManaPool,
}

impl PlayerState {
    /// CR 702.179e: a player has max speed if their speed is 4.
    pub fn has_max_speed(&self) -> bool {
        self.speed == Some(tricerules_card_model::speed::MAX_SPEED)
    }

    pub fn new(id: PlayerId, life: i32) -> Self {
        PlayerState {
            id,
            life,
            counters: BTreeMap::new(),
            has_lost: false,
            pending_library_loss: false,
            has_enduring_story: false,
            speed: None,
            speed_triggered_turn_instance: None,
            no_maximum_hand_size_since: None,
            library: VecDeque::new(),
            hand: Vec::new(),
            battlefield: Vec::new(),
            graveyard: Vec::new(),
            exile: Vec::new(),
            command_zone: Vec::new(),
            declared_commander_object_ids: Vec::new(),
            color_identity: Vec::new(),
            has_declared_commander: false,
            commander_cast_counts: BTreeMap::new(),
            commander_damage: BTreeMap::new(),
            mana_pool: ManaPool::default(),
        }
    }
}

/// Source LKI retained for mana whose producer matters when it is spent: a spending effect creates
/// a delayed trigger (Path of Ancestry), or a trigger reads "using mana produced by [this]" (The
/// Myriad Pools).
/// These fields stay bound to the activation that produced the group, even if the source changes
/// zones, changes face, or changes controller before the mana is spent.
#[derive(serde::Serialize, Debug, Clone, PartialEq)]
pub struct ManaSpendingOrigin {
    pub source_object_id: ObjectId,
    pub source_zone_change_generation: u64,
    pub source_face_change_generation: u64,
    pub source_face_index: usize,
    pub controller: PlayerId,
    pub card_id: String,
    pub source_label: String,
    pub ability_presentation: Option<tricerules_proto::ruled::v1::PresentationRef>,
}

/// A triggered ability that has fired but has not been put on the stack yet — the unit staged
/// between trigger collection and [`StackItem`].
///
/// `object_id` is reserved at collection time rather than at stack push. That reservation is what
/// gives an off-stack trigger a stable handle: it is what `TriggerOrderRequired` publishes, what
/// `SubmitTriggerOrder` echoes back, and it becomes this trigger's `StackItem::id` /
/// `StackPushed.object_id` once it is finally placed. Allocation follows the deterministic APNAP
/// collection order, so replays are unaffected.
#[derive(serde::Serialize, Debug, Clone)]
pub struct StagedTrigger {
    pub object_id: ObjectId,
    /// `None` for an ability the rules give a player rather than an object (CR 702.179d).
    pub source_permanent_id: Option<ObjectId>,
    pub source_owner: PlayerId,
    pub source_face_index: usize,
    pub source_zone_change: u64,
    pub source_face_change: u64,
    pub card_id: String,
    /// Registry display name captured at collection, so a source that has already left the game
    /// still renders in the ordering prompt (a Blood Artist that died in the same wipe).
    pub card_name: String,
    /// CR 603.3d: the ability's controller — the controller of its source permanent.
    pub controller: PlayerId,
    pub ability_index: usize,
    /// Provenance captured when this ability matched; never reconstruct from live source state.
    pub ability_origin: Option<TriggerAbilityOrigin>,
    pub ability: TriggeredAbilityDef,
    pub ability_text: String,
    pub presentation: Option<tricerules_proto::ruled::v1::PresentationRef>,
    /// The event's affected players and observed objects, kept separate from CR 115 targets and
    /// preserved while this trigger waits for APNAP ordering or target selection.
    pub trigger_context: TriggerContext,
    /// Whether the triggered ability's effects are optional. CR 603.5 decisions happen on
    /// resolution, after any required targets and modes have been chosen for the stack.
    pub may: bool,
}

/// The triggered abilities from *one* simultaneous event (CR 603.3b), in APNAP order and therefore
/// contiguous per controller. Drained front-to-back by `flush_staged_triggers`, which is what turns
/// "contiguous per controller" into "one ordering prompt per player".
#[derive(serde::Serialize, Debug, Clone)]
pub struct StagedTriggerGroup {
    pub triggers: Vec<StagedTrigger>,
}

/// CR 603.3b: one player controls two or more triggers from the same event and chooses the order
/// they are put on the stack. Mirrors [`PendingResolution`] — while present it blocks every command
/// but the answer, and the answer is itself a logged command, so replay determinism holds.
///
/// Drained one trigger at a time rather than answered with a permutation, because CR 603.3d picks
/// each ability's targets *as it is put on the stack*: the player names the next trigger, the engine
/// places it and asks for its target, and only then does the next choice come up. `candidates` is
/// therefore always the *remaining unplaced* triggers of the block, shrinking with each answer.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingTriggerOrder {
    pub deciding_player: PlayerId,
    /// Still-unplaced triggers of this player's block, in engine (APNAP-stable) order.
    pub candidates: Vec<StagedTrigger>,
    /// Whether the client has already been told about the current `candidates` set. The drain is
    /// re-entered several times per command (once by the handler, once by `dispatch_command`'s
    /// tail), and without this the same prompt would be emitted twice in one batch.
    /// Cleared whenever `candidates` changes.
    pub prompt_emitted: bool,
}

/// Why the engine is refusing everything but one specific answer. Ordered by precedence in
/// [`GameState::blocking_choice`]; each variant names the single command that clears it.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockingChoice {
    /// CR 602.3: an ability's multi-actor announcement/payment is incomplete.
    AbilityActivation,
    /// CR 508.1h-j: an attack declaration is waiting for its locked tax payment or reversal.
    AttackDeclaration,
    /// A rules resolution is parked while it awaits a logged player choice (CR 608).
    Resolution,
    /// Simultaneous triggers are staged awaiting their controller's ordering (CR 603.3b).
    TriggerOrder,
    /// A trigger is parked awaiting its target before it reaches the stack (CR 603.3d).
    TriggerTarget,
    /// CR 510.1: a combat damage step waits for a player to divide combat damage.
    CombatDamage,
}

/// A triggered ability that has fired but is waiting for the controller to choose a target
/// before being placed on the stack (CR 603.3d). Only one pending trigger at a time.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingTrigger {
    /// The id reserved for this trigger at collection; becomes its `StackItem::id`. See
    /// [`StagedTrigger::object_id`].
    pub object_id: ObjectId,
    pub source_permanent_id: ObjectId,
    pub source_owner: PlayerId,
    pub source_face_index: usize,
    pub source_zone_change: u64,
    pub source_face_change: u64,
    pub ability_index: usize,
    /// Provenance captured when this ability matched; mode use follows this exact occurrence.
    pub ability_origin: Option<TriggerAbilityOrigin>,
    pub ability: TriggeredAbilityDef,
    pub ability_text: String,
    pub presentation: Option<tricerules_proto::ruled::v1::PresentationRef>,
    pub card_id: String,
    /// Safe public name captured when this triggered ability fired.
    pub source_label: String,
    pub controller: PlayerId,
    /// Whether the triggered ability's effects are optional. The choice is made on resolution,
    /// after any required targets and modes have been chosen for the stack.
    pub may: bool,
    /// Mirror of [`StackItem::trigger_context`], carried across target selection so a targeted
    /// event-dependent trigger keeps its event references when it finally reaches the stack.
    pub trigger_context: TriggerContext,
}

/// A resolution or state-based action parked while one player answers an engine-authored choice.
/// While present it blocks priority, and the deciding player's logged `SubmitResolutionChoice`
/// command drives it forward. Domain-specific continuation state lives in
/// [`ResolutionContinuation`], so unrelated choice families cannot accidentally coexist.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingManaPayment {
    /// Waterbending Lesson shares staged mana/object payment with activated Waterbend costs.
    pub waterbend: bool,
    /// The payer chooses the amount by paying it, instead of meeting a fixed cost: a Join Forces
    /// contribution, or the {X} of "you may pay {X}".
    pub variable_mana_contribution: bool,
    /// Stack object the resolving soft counter will counter if the player declines.
    pub target_spell_id: ObjectId,
    /// Pure generic cost, staged by the client's mana-pip picker.
    pub generic_mana_cost: u32,
    /// Printed cost when it is not purely generic. Empty for generic costs, whose requirement
    /// remains in `generic_mana_cost`.
    pub mana_cost: ManaCost,
    /// First entry in `undoable_mana_abilities` created while this payment prompt was active.
    /// Undo and Decline may rewind entries at or after this boundary, never earlier float.
    pub undo_history_start: usize,
}

impl PendingManaPayment {
    /// A Join Forces player contributes zero rather than declining; paying an X of 0 differs from
    /// not paying at all.
    pub(crate) fn variable_mana_may_be_declined(&self) -> bool {
        self.variable_mana_contribution && !self.mana_cost.pips.is_empty()
    }

    /// The structured cost a prompt publishes. A payer-chosen amount has no fixed cost to stage.
    pub(crate) fn published_mana_cost(&self) -> String {
        if self.variable_mana_contribution {
            String::new()
        } else {
            self.mana_cost.to_string()
        }
    }

    /// Share the staged generic payment contract across Ward and authored resolution branches
    /// (for example Chaos Spewer and Mentor of the Meek). Do not publish a generic cost as a
    /// structured cost with a zero remainder: the client would mistake it for a finished payment.
    pub(crate) fn from_cost(
        target_spell_id: ObjectId,
        mana_cost: ManaCost,
        undo_history_start: usize,
    ) -> Self {
        if mana_cost.pips == [ManaSymbol::X] {
            return Self {
                target_spell_id,
                waterbend: false,
                variable_mana_contribution: true,
                generic_mana_cost: 0,
                mana_cost,
                undo_history_start,
            };
        }
        let generic = mana_cost
            .pips
            .iter()
            .try_fold(0u32, |total, pip| match pip {
                ManaSymbol::Generic(amount) => total.checked_add(*amount),
                _ => None,
            });
        let (generic_mana_cost, mana_cost) = match generic {
            Some(amount) => (amount, ManaCost::default()),
            None => (0, mana_cost),
        };
        Self {
            target_spell_id,
            waterbend: false,
            variable_mana_contribution: false,
            generic_mana_cost,
            mana_cost,
            undo_history_start,
        }
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingWardPayment {
    pub target: StackObjectRef,
    pub payment: Box<PendingCostPayment>,
}

/// One parked resolution-time "pay this cost or decline" offer (CR 118.12). The shared payment
/// service in `engine::payment::resolution_cost` owns its candidates, prompt, submit validation,
/// commit and refresh; each consumer (Ward, unless-pays counters, authored branches, Program
/// `Choose`) owns only who pays and what happens when the payer pays or declines.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingCostPayment {
    pub payer: PlayerId,
    /// The paying effect's source incarnation. Object costs use it for source-relative
    /// exclusions and source-only sacrifices; Ward pays relative to no source (`(0, 0)`).
    pub source: (ObjectId, u64),
    pub cost: ResolutionCost,
    pub optional: bool,
    pub stage: PendingCostPaymentStage,
}

#[derive(serde::Serialize, Debug, Clone)]
pub enum PendingCostPaymentStage {
    Mana(PendingManaPayment),
    Life,
    Objects {
        candidate_generations: Vec<(ObjectId, u64)>,
    },
}

impl PendingCostPayment {
    pub fn mana(&self) -> Option<&PendingManaPayment> {
        match &self.stage {
            PendingCostPaymentStage::Mana(payment) => Some(payment),
            PendingCostPaymentStage::Life | PendingCostPaymentStage::Objects { .. } => None,
        }
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingResolutionBranch {
    pub optional: bool,
    pub chooser: PlayerRecipient,
    /// The player who would have made this choice before leaving the game. When that player has
    /// left, CR 800.4g requires the object controller to select a surviving replacement chooser.
    pub original_chooser: PlayerId,
    pub branches: Vec<ResolutionBranchDef>,
    pub stage: PendingResolutionBranchStage,
}

/// One end of a resolving counter move (CR 122.5).
#[derive(serde::Serialize, Debug, Clone)]
pub enum CounterMoveEnd {
    /// The resolving ability's source incarnation (Explorer's Cache).
    AbilitySource {
        object_id: ObjectId,
        zone_change_generation: u64,
    },
    /// A target that passed the check at the start of resolution, and the filter it must still
    /// match if a choice is parked meanwhile (Nesting Grounds).
    Target {
        target: StackTarget,
        zone_change_generation: u64,
        filter: Box<ObjectFilter>,
    },
}

impl CounterMoveEnd {
    pub fn object_id(&self) -> ObjectId {
        match self {
            Self::AbilitySource { object_id, .. } => *object_id,
            Self::Target { target, .. } => target.object_id,
        }
    }

    pub fn zone_change_generation(&self) -> u64 {
        match self {
            Self::AbilitySource {
                zone_change_generation,
                ..
            }
            | Self::Target {
                zone_change_generation,
                ..
            } => *zone_change_generation,
        }
    }
}

/// A counter move waiting for its controller to choose the counter's kind. The stored order is also
/// the stable branch-index order published to the client.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingCounterMove {
    pub source: CounterMoveEnd,
    pub destination: CounterMoveEnd,
    pub offered_counter_kinds: Vec<CounterKind>,
}

/// What a chosen counter addition lets its controller choose between.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CounterAdditionRule {
    /// One counter of a kind already on the recipient (`AddOneCounterOfChosenKindToTarget`).
    OneOfPresentKind,
    /// Any number of `counter` from zero to `count`, without passing `maximum_total` on the
    /// recipient (`PutUpToCountersOnSource`).
    UpTo {
        counter: CounterKind,
        count: u32,
        maximum_total: u32,
    },
}

/// One resolution-time choice of the counters to add, bound to the exact recipient: the target
/// receipt that passed the beginning-of-resolution legality check, or the ability's own source.
/// The offers are refreshed from that incarnation while the prompt is unanswered; once selected,
/// the shared placement batch owns the counters.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingChosenCounterAddition {
    pub target: StackTarget,
    pub rule: CounterAdditionRule,
    /// The counters each branch adds, in published branch order. A count of zero adds none.
    pub offers: Vec<(CounterKind, u32)>,
    pub stage: PendingChosenCounterAdditionStage,
}

#[derive(serde::Serialize, Debug, Clone)]
pub enum PendingChosenCounterAdditionStage {
    Selecting,
    ChoosingDelegate { candidates: Vec<Option<PlayerId>> },
}

#[derive(serde::Serialize, Debug, Clone)]
pub enum PendingResolutionBranchStage {
    /// The object controller is selecting a player to make the original chooser's choice. `None`
    /// entries preserve candidate indices when a candidate leaves while the prompt is parked.
    ChoosingDelegate {
        candidates: Vec<Option<PlayerId>>,
    },
    Selecting,
    /// The selected branch's cost is parked on the shared resolution-cost payment service.
    Paying {
        selected_branch: usize,
        payment: Box<PendingCostPayment>,
    },
}

#[derive(serde::Serialize, Debug, Clone)]
pub enum PendingTargetedPlayerChoiceStage {
    ChoosingPermanent,
    /// The effect controller chooses who will answer for the departed targeted player.
    /// None entries retain slot indices after an eligible player leaves.
    ChoosingDelegate {
        candidates: Vec<Option<PlayerId>>,
    },
}

/// Stack-resolution context shared only by continuation families that actually resume a stack
/// item. Non-stack choices such as the legend rule therefore need no synthetic `StackItem`.
#[derive(serde::Serialize, Debug, Clone)]
pub struct ParkedStackResolution {
    pub item: StackItem,
    /// Index of the next primitive effect to execute after this choice. `None` is retained for
    /// continuations that own their complete resolution flow.
    resume_effect_index: Option<u32>,
    /// Exact card cohort produced by the primitive that parked this resolution. It remains
    /// engine-private while a player answers the choice, then becomes the next primitive's
    /// `PreviousEffect` input.
    previous_result: OperationResults,
    /// Immutable authored programs stay in `CardRegistry`; this cursor identifies the entered
    /// blocks and typed slots needed to resume one exact operation after a private choice.
    #[serde(default)]
    program: Option<ProgramRunState>,
    /// Program stacks only: the receipt of the in-flight operation, recorded by the domain
    /// continuation that finished it. It is kept apart from `previous_result` (the Program's
    /// saved outer context) and merged into the in-flight results exactly once on resume. Flat
    /// stacks record their receipt directly as the next primitive's `previous_result`.
    #[serde(default)]
    completion: Option<OperationResults>,
    /// A multistep instruction whose own draws, discards, or counter placements parked this
    /// stack. Those shared sub-operations finish through `resume_parked_stack`, which returns
    /// control to this action before the stack's next instruction runs (CR 608.2c).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    leaf_action: Option<Box<crate::engine::connive::InFlightLeafAction>>,
}

/// How a parked stack resumes. Callers must handle both shapes, so a continuation cannot
/// silently discard an authored Program and skip its remaining instructions.
pub(crate) enum ParkedResume {
    /// A primitive effect list: resume at `resume_effect_index` with `previous_result` as the
    /// next primitive's `PreviousEffect`.
    Flat {
        item: StackItem,
        resume_effect_index: Option<u32>,
        previous_result: OperationResults,
    },
    /// An authored Program: `completion` is the parked operation's recorded receipt (`None`
    /// when the continuation recorded none), and `saved_previous_result` is its outer context.
    Program {
        item: StackItem,
        program: Box<ProgramRunState>,
        saved_previous_result: OperationResults,
        completion: Option<OperationResults>,
    },
}

/// One exact physical card looked at by Manifest Dread before any entry replacements run.
/// Object IDs alone are insufficient if a card leaves and returns to the Library (CR 400.7).
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ManifestDreadLibraryRef {
    pub(crate) object_id: ObjectId,
    pub(crate) zone_change_generation: u64,
    pub(crate) library_position: u32,
}

/// The skipped two-card Manifest Dread completion retains its private ordered cohort and the
/// exact Program stack until its owner orders both graveyard arrivals.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingManifestDreadGraveyardOrder {
    pub(crate) stack: ParkedStackResolution,
    pub(crate) owner: PlayerId,
    pub(crate) cohort: [ManifestDreadLibraryRef; 2],
}

impl ParkedStackResolution {
    pub fn dedicated(item: StackItem) -> Self {
        Self {
            item,
            resume_effect_index: None,
            previous_result: OperationResults::default(),
            program: None,
            completion: None,
            leaf_action: None,
        }
    }

    pub(crate) fn with_previous_result(mut self, result: OperationResults) -> Self {
        self.previous_result = result;
        self
    }

    pub(crate) fn for_flat_effects(
        item: StackItem,
        resume_effect_index: Option<u32>,
        previous_result: OperationResults,
    ) -> Self {
        Self {
            item,
            resume_effect_index,
            previous_result,
            program: None,
            completion: None,
            leaf_action: None,
        }
    }

    pub(crate) fn for_program(
        item: StackItem,
        resume_effect_index: Option<u32>,
        previous_result: OperationResults,
        program: ProgramRunState,
    ) -> Self {
        Self {
            item,
            resume_effect_index,
            previous_result,
            program: Some(program),
            completion: None,
            leaf_action: None,
        }
    }

    pub fn resume_effect_index(&self) -> Option<u32> {
        self.resume_effect_index
    }

    pub(crate) fn previous_result(&self) -> &OperationResults {
        &self.previous_result
    }

    pub(crate) fn program(&self) -> Option<&ProgramRunState> {
        self.program.as_ref()
    }

    /// The receipt recorded for a Program stack's in-flight operation, if any.
    pub(crate) fn recorded_completion(&self) -> Option<&OperationResults> {
        self.completion.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn program_mut(&mut self) -> Option<&mut ProgramRunState> {
        self.program.as_mut()
    }

    /// Decompose for resumption by the engine's single resume entry point.
    pub(crate) fn into_resume(self) -> ParkedResume {
        debug_assert!(
            self.leaf_action.is_none(),
            "an in-flight multistep instruction must resume through resume_parked_stack"
        );
        match self.program {
            None => ParkedResume::Flat {
                item: self.item,
                resume_effect_index: self.resume_effect_index,
                previous_result: self.previous_result,
            },
            Some(program) => ParkedResume::Program {
                item: self.item,
                program: Box::new(program),
                completion: self.completion,
                saved_previous_result: self.previous_result,
            },
        }
    }

    /// Record the receipt of the operation that parked this stack. A flat stack makes it the
    /// next primitive's `PreviousEffect`; a Program stack keeps its outer `previous_result` and
    /// carries the receipt as the in-flight completion. Recording again replaces the receipt.
    pub(crate) fn record_operation_completion(&mut self, results: OperationResults) {
        if self.program.is_some() {
            self.completion = Some(results);
        } else {
            self.previous_result = results;
        }
    }

    /// A replacement may change the stack item while preserving the parent's exact execution.
    pub(crate) fn restore_execution_from(&mut self, source: &Self) {
        self.resume_effect_index = source.resume_effect_index;
        self.previous_result = source.previous_result.clone();
        self.program = source.program.clone();
        self.completion = source.completion.clone();
        self.leaf_action = source.leaf_action.clone();
    }

    pub(crate) fn restore_execution_from_owned(&mut self, source: Self) {
        self.resume_effect_index = source.resume_effect_index;
        self.previous_result = source.previous_result;
        self.program = source.program;
        self.completion = source.completion;
        self.leaf_action = source.leaf_action;
    }

    /// Hand the next shared sub-operation's resume back to one in-flight multistep action.
    pub(crate) fn with_leaf_action(
        mut self,
        action: crate::engine::connive::InFlightLeafAction,
    ) -> Self {
        self.leaf_action = Some(Box::new(action));
        self
    }

    /// Detach the in-flight multistep action together with the receipt its finished
    /// sub-operation recorded. The stack keeps its outer execution context untouched.
    pub(crate) fn take_leaf_action(
        &mut self,
    ) -> Option<(crate::engine::connive::InFlightLeafAction, OperationResults)> {
        let action = self.leaf_action.take()?;
        let receipt = if self.program.is_some() {
            self.completion.take().unwrap_or_default()
        } else {
            std::mem::take(&mut self.previous_result)
        };
        Some((*action, receipt))
    }

    /// Choose where a flat effect list resumes (a Program resumes from its own cursor).
    pub(crate) fn set_resume_effect_index(&mut self, next: Option<u32>) {
        self.resume_effect_index = next;
    }

    /// Shared paths retain their owning Program even when they also update a flat fallback tail.
    pub(crate) fn set_flat_tail(&mut self, next: Option<u32>, results: OperationResults) {
        self.resume_effect_index = next;
        self.previous_result = results;
    }

    pub(crate) fn record_result_value(&mut self, value: ProgramValue) {
        self.previous_result.set(value);
    }

    pub(crate) fn record_counter_placements(
        &mut self,
        receipts: impl IntoIterator<Item = CounterPlacementReceipt>,
    ) {
        self.previous_result.record_counter_placements(receipts);
    }

    pub(crate) fn record_in_flight_results_if_matches(
        &mut self,
        expected: &ProgramRunState,
        results: &OperationResults,
    ) {
        if let Some(run) = self.program.as_mut() {
            if run.owner == expected.owner && run.in_flight == expected.in_flight {
                run.in_flight_results = results.clone();
            }
        }
    }

    pub(crate) fn push_program_frame(&mut self, frame: ProgramFrame) -> Option<()> {
        self.program.as_mut()?.frames.push(frame);
        Some(())
    }

    /// Retry one validated chooser instruction while retaining its slots and accumulated facts.
    pub(crate) fn retry_program_instruction(&mut self, next_instruction: u32) -> Option<()> {
        let run = self.program.as_mut()?;
        run.frames.last_mut()?.next_instruction = next_instruction;
        run.in_flight = None;
        Some(())
    }

    /// Abandon the current instruction and authored tail, retaining independently owed returns.
    pub(crate) fn abandon_execution(&mut self, flat_end: Option<u32>) {
        if let Some(run) = self.program.as_mut() {
            run.frames.clear();
            run.frames.push(ProgramFrame {
                path: Vec::new(),
                next_instruction: u32::MAX,
                yield_to: Vec::new(),
            });
            run.in_flight = None;
            self.resume_effect_index = None;
        } else {
            self.resume_effect_index = flat_end;
        }
    }
}

/// Exact battlefield incarnation retained while owners answer Commander replacements for one
/// simultaneous hand or library instruction. Controller is deliberately absent: CR 800.4a may
/// end a control effect during concession while the owned permanent itself survives.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BattlefieldCohortMember {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub owner: PlayerId,
    pub origin: Zone,
}

/// How an instruction removes a spell from the stack without resolving it. A countered spell
/// (CR 701.6a) is subject to "can't be countered"; Take It Back's return is not a counter and
/// moves even such a spell. Owner-zone moves of non-Stack origins ignore this.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum StackDeparture {
    #[default]
    Removed,
    Countered,
}

/// The owner-zone operation retains its library placement until any owner choice is answered.
/// Unlike a bare Zone, this cannot accidentally shuffle a fixed-position library return.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OwnerZoneDestination {
    Hand,
    Library(LibraryPlacement),
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum PendingBattlefieldCohortMoveStage {
    OrderingCommanders {
        owner: PlayerId,
        candidates: Vec<ObjectId>,
    },
    /// The controller may name one of these public cards to enter the battlefield instead.
    ChoosingBattlefieldCard {
        chooser: PlayerId,
        candidates: Vec<ObjectId>,
    },
    ChoosingCommanderDestination {
        owner: PlayerId,
        object_id: ObjectId,
    },
    ChoosingLibraryPlacement {
        owner: PlayerId,
        object_id: ObjectId,
    },
    /// CR 401.4: the owner privately arranges two or more of their cards that are being put on
    /// the top or bottom of their library at the same time. Candidates are that owner's complete
    /// library-bound group after every CR 903.9b commander destination has been chosen.
    OrderingLibraryPlacement {
        owner: PlayerId,
        candidates: Vec<ObjectId>,
    },
}

/// Full precommit plan for one simultaneous battlefield-to-owner-zone instruction. The outer
/// continuation stores this behind a Box so a large cohort does not enlarge every GameState.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingBattlefieldCohortMove {
    pub stack: ParkedStackResolution,
    pub spell_label: String,
    pub destination: OwnerZoneDestination,
    /// Live library owners named by CR 701.24c, including a captured source owner whose source
    /// may no longer be a current object. Retained independently of movement/Commander choices.
    pub library_owners: Vec<PlayerId>,
    pub cohort: Vec<BattlefieldCohortMember>,
    /// (owner, exact commander object IDs), in APNAP order.
    pub commander_groups: Vec<(PlayerId, Vec<ObjectId>)>,
    pub next_commander_group: usize,
    /// Same-owner order selected under CR 101.4c, or the singleton owner groups.
    pub ordered_commanders: Vec<(PlayerId, ObjectId)>,
    pub next_commander_destination: usize,
    /// Exact CR 903.9b destinations selected before the shared move batch.
    pub commander_destinations: Vec<(ObjectId, Zone)>,
    /// CR 401.4 owner-chosen arrangements, top-first, for each owner putting two or more cards on
    /// the top or bottom of their library. Private to that owner; never published.
    pub library_orders: Vec<(PlayerId, Vec<ObjectId>)>,
    /// Owner-controlled objects explicitly removed during post-concession reconciliation.
    pub removed_cohort_ids: Vec<ObjectId>,
    /// How a Stack-origin member leaves the stack when the batch commits.
    pub stack_departure: StackDeparture,
    /// Cards one of which may enter the battlefield instead, until that choice is offered.
    pub battlefield_candidates: Vec<ObjectId>,
    /// The chosen card. It has left `cohort`, and enters in the same event the cohort moves.
    pub battlefield_card: Option<BattlefieldCohortMember>,
    /// `None` while the internal cursor advances; set only while a choice is parked.
    pub stage: Option<PendingBattlefieldCohortMoveStage>,
    /// The Program result this instruction publishes once its batch commits. Most owner-zone moves
    /// have none.
    pub completion: OperationResults,
}

/// Sequential answers to "each player may shuffle their hand and graveyard into their library".
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingHandGraveyardShuffle {
    pub stack: ParkedStackResolution,
    pub spell_label: String,
    /// Everyone asked, in APNAP order; `players[next]` is deciding.
    pub players: Vec<PlayerId>,
    pub next: usize,
    pub accepted: Vec<PlayerId>,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProgramArm {
    Yes,
    No,
    ChooseBranch(ChoiceId),
    ChooseOtherwise,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProgramPathStep {
    pub instruction_index: u32,
    pub arm: ProgramArm,
}

/// Exact authored Choose node paused in the active compiled program. The parent frame has already
/// advanced beyond this instruction; the selected body is entered once after selection/payment.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProgramChooseOccurrence {
    pub parent_path: Vec<ProgramPathStep>,
    pub instruction_index: u32,
    pub choice_id: ChoiceId,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum PendingProgramChooseStage {
    Selecting,
    ChoosingDelegate {
        candidates: Vec<Option<PlayerId>>,
    },
    /// The selected branch's cost is parked on the shared resolution-cost payment service.
    PayingCost {
        selected_branch: usize,
        branch_id: ChoiceId,
        payment: Box<PendingCostPayment>,
    },
    ChoosingCommanderDestination {
        selected_branch: usize,
        branch_id: ChoiceId,
        object_id: ObjectId,
        zone_change_generation: u64,
    },
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingProgramChoose {
    pub occurrence: ProgramChooseOccurrence,
    pub original_chooser: PlayerId,
    pub optional: bool,
    pub departure_policy: tricerules_card_model::primitives::ChooseDeparturePolicy,
    pub delegate_selected: bool,
    pub frozen_game_condition_results: BTreeMap<ChoiceId, bool>,
    pub stage: PendingProgramChooseStage,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum PendingOptionalTriggeredAbilityStage {
    Selecting,
    ChoosingDelegate { candidates: Vec<Option<PlayerId>> },
}

/// A begun Proliferate recipient choice can keep resolving after its actor leaves (CR 608.2m).
/// The next live player chooses a delegate; the delegate then receives the original recipient
/// menu. `None` slots preserve branch indices if a delegate candidate leaves while the selector
/// prompt is parked.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum PendingProliferateStage {
    SelectingRecipients,
    ChoosingDelegate { candidates: Vec<Option<PlayerId>> },
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProgramFrame {
    pub path: Vec<ProgramPathStep>,
    pub next_instruction: u32,
    /// Output slots declared by the parent If instruction, filled from this block's explicit
    /// `yields` list when the captured child finishes.
    pub yield_to: Vec<ResultSlotId>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum ProgramValue {
    CounterPaymentOutcome(CounterPaymentOutcome),
    /// Optional controller captured from one exact legal stack spell target.
    TargetedSpellController(Option<PlayerId>),
    /// Optional exact generation-bound source permanent from one countered stack ability.
    CounteredAbilitySource(Option<TriggerObjectRef>),
    /// Optional exact-generation result from one committed counter placement. `None` records a
    /// completed attempt with no counters placed; it is distinct from an unwritten output slot.
    CounterPlacementReceipt(Option<CounterPlacementReceipt>),
    /// Exact generations of permanents that received a positive counter placement during one
    /// Program Proliferate instruction. The typed result cannot be authored or widened.
    ProliferatedPermanentCohort(Vec<TriggerObjectRef>),
    /// Exact subset selected from one Program Proliferate cohort for its following PhaseOut.
    ProliferatedPermanentSelection(Vec<TriggerObjectRef>),
    DrawReceipt(Vec<TriggerObjectRef>),
    DiscardResult(ProgramDiscardResult),
    PermanentSelection(Vec<TriggerObjectRef>),
    /// The exact manifested permanent committed by one Manifest Dread instruction. `None` is a
    /// completed empty result and cannot be confused with an unwritten output slot.
    ManifestedPermanent(Option<TriggerObjectRef>),
    HandSelection(Vec<TriggerObjectRef>),
    CardResultCohort(CardResultCohort),
    FoundLibraryCohort(Vec<ProgramCardRef>),
    RevealedLibraryCohort(ProgramRevealedLibraryCohort),
    /// An explicitly bound, identity-free scalar emitted by one finite Program operation.
    Count(u32),
    CardPartition(ProgramCardPartition),
    /// Exact generation-bound tokens created by one copy operation, retained with the
    /// TokenCreationBatch provenance required by the shared Haste and delayed-exile consumers.
    TokenCopyBatch(Vec<TriggerObjectRef>),
    /// Exact replacement-expanded ordinary tokens created by a typed `CreateTokens` instruction.
    /// An empty vector is a completed batch, not an unwritten slot.
    CreatedTokenBatch(Vec<TriggerObjectRef>),
    /// The exact new current linked-Exile member produced by a typed Exile instruction.
    /// `None` is a proven attempted Exile with no current linked object.
    TriggerObjectLinkedExileReceipt(Option<TriggerObjectRef>),
    /// The exact post-move object from Koya's optional targeted Exile. `None` is a completed
    /// optional-target Exile with no object to watch.
    ExiledObject(Option<TriggerObjectRef>),
    /// Every permanent one `ExilePermanents` instruction exiled, as the exact exiled object. An
    /// empty vector is a completed exile of nothing.
    ExiledCohort(Vec<TriggerObjectRef>),
    RevealedCardReceipt(RevealedCardReceipt),
    /// Exact generations of the battlefield permanents one damage instruction actually dealt
    /// nonzero damage to (CR 120.3), in batch order. An empty vector is a completed receipt.
    DamagedPermanents(Vec<TriggerObjectRef>),
    /// What each player asked by one instruction did, in the order they were asked.
    PlayerOutcomes(Vec<PlayerOutcome>),
}

/// How one player followed one per-player instruction. The two facts are independent: a player
/// told to discard two cards with one in hand acted but was not able to follow all of it.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlayerOutcome {
    pub player: PlayerId,
    /// The player took at least part of the action.
    pub acted: bool,
    /// The player had the cards or permanents to follow the whole instruction (CR 609.3).
    pub able: bool,
    /// The cards the player discarded for a `Discard`, joined from its typed result when the
    /// instruction completes. Empty for every other instruction.
    pub discarded: Vec<DiscardCardKnowledge>,
}

impl PlayerOutcome {
    pub(crate) fn matches(
        &self,
        filter: tricerules_card_model::primitives::PlayerOutcomeFilter,
    ) -> bool {
        use tricerules_card_model::primitives::PlayerOutcomeFilter;
        match filter {
            PlayerOutcomeFilter::Did => self.acted,
            PlayerOutcomeFilter::DidNot => !self.acted,
            PlayerOutcomeFilter::CouldNot => !self.able,
            PlayerOutcomeFilter::DidNotDiscard(cards) => {
                !self.discarded.iter().any(|card| card.matches(cards))
            }
        }
    }
}

/// The exact library object publicly revealed and moved to hand by an ability CardProgram.
/// EmptyLibrary is a completed zero-value result, distinct from a missing program output.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RevealedCardReceipt {
    EmptyLibrary,
    Revealed {
        object_id: ObjectId,
        zone_change_generation: u64,
        mana_value: u32,
    },
}

/// Physical card identity frozen for a typed resolution-program library cohort.
/// The generation, zone, and owner together prevent a moved or departed card from being rebound.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProgramCardRef {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub zone: Zone,
    pub owner: PlayerId,
}

/// A public reveal receipt paired with the exact engine-owned cohort it disclosed. The receipt
/// is reused by later prompts and reconnect projections so one reveal never becomes a second
/// popup or changes identity after a member leaves its library.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProgramRevealedLibraryCohort {
    pub cards: Vec<ProgramCardRef>,
    pub public_reveal: Option<CardsRevealed>,
}

/// Result of a targeted split over one retained cohort. The source cohort is partitioned without
/// reordering it; graveyard ordering is requested separately at the transaction boundary.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProgramCardPartition {
    pub selected: Vec<ProgramCardRef>,
    pub remainder: Vec<ProgramCardRef>,
    /// The exact public receipt produced by the cohort reveal. Keep it through every precommit
    /// choice so reconnects and later prompts do not rebuild it from changed library contents.
    pub public_reveal: Option<CardsRevealed>,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum PendingProgramCohortPartitionStage {
    ChoosingPartition,
    ChoosingDelegate { candidates: Vec<Option<PlayerId>> },
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingProgramPartitionMoveStage {
    ReadyToCommit,
    ChoosingCommander { index: usize },
    ChoosingGraveyardOrder,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProgramPartitionMovePlan {
    pub partition: ProgramCardPartition,
    /// The two partition sides' destinations, retained while replacement and ordering choices
    /// suspend the shared transaction (Gifts and the reverse Intuition comparator use opposite
    /// mappings).
    pub selected_to: tricerules_card_model::primitives::SearchDestination,
    pub remainder_to: tricerules_card_model::primitives::SearchDestination,
    /// (graveyard-cohort index, replacement destination); omitted commanders stay in Graveyard.
    pub commander_replacements: Vec<(usize, Zone)>,
    pub commander_choice_indices: Vec<usize>,
    pub commander_choice_cursor: usize,
    pub graveyard_order: Vec<ProgramCardRef>,
    pub stage: PendingProgramPartitionMoveStage,
}

/// One Brainstorm hand selection retained while its declared commanders receive CR 903.9b
/// Library-versus-Command-zone choices. The selected references remain in the original order;
/// no member moves until every choice has been collected.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingProgramHandLibraryReturnStage {
    ReadyToCommit,
    ChoosingCommander { index: usize },
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProgramHandLibraryReturnPlan {
    pub owner: PlayerId,
    pub selected: Vec<TriggerObjectRef>,
    pub commander_choice_indices: Vec<usize>,
    pub commander_choice_cursor: usize,
    /// (selected index, destination) for every answered declared commander.
    pub commander_destinations: Vec<(usize, Zone)>,
    pub stage: PendingProgramHandLibraryReturnStage,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ProgramRunState {
    pub owner: ProgramOwnerId,
    /// Remaining selected mode owners, in the exact order announced on the stack. Each unit has
    /// its own fresh slot frame; parking retains this queue alongside the active owner.
    #[serde(default)]
    pub pending_owners: Vec<ProgramOwnerId>,
    pub frames: Vec<ProgramFrame>,
    pub slots: Vec<Option<ProgramValue>>,
    /// Output slots of the operation whose domain transaction is in flight. An empty vector is
    /// still meaningful for a resultless operation; `None` means no operation is awaiting commit.
    pub in_flight: Option<Vec<ResultSlotId>>,
    /// Actual typed facts emitted before a domain choice parks the operation, distinct from
    /// the parent's saved run context. Completion adds its receipts before output publication.
    #[serde(default)]
    pub in_flight_results: OperationResults,
}

impl ProgramRunState {
    /// Which of `item`'s chosen modes this run is resolving. Each finished unit leaves the pending
    /// suffix, so the position stays exact when the same mode was chosen more than once.
    pub(crate) fn chosen_mode_position(&self, item: &StackItem) -> Option<usize> {
        item.chosen_modes
            .len()
            .checked_sub(self.pending_owners.len() + 1)
    }
}

/// A Program's receipt-scoped recipient selection. `turn_order_cursor` records the last
/// player offered this rule-required choice so departure delegation advances from that seat even
/// after CR 800.4a changes the Equipment controller.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingEquipmentReceiptAttach {
    pub stack: ParkedStackResolution,
    pub equipment: TriggerObjectRef,
    pub created_tokens: Vec<TriggerObjectRef>,
    pub candidate_generations: Vec<(ObjectId, u64)>,
    pub original_offered_chooser: PlayerId,
    /// True after control reoffers or CR 800.4h departure delegation. Once set, a later
    /// control change cannot recapture an already-delegated choice.
    pub delegated: bool,
    pub turn_order_cursor: usize,
}

/// Stable target slot for one retargeting decision while a spell copy is being assembled.
/// The mode position keeps group indices local to one chosen mode, even when a mode was chosen
/// more than once (CR 700.2d).
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct CopyTargetOccurrence {
    /// Position in the copied object's `chosen_modes`.
    pub mode_position: Option<usize>,
    pub group_index: u32,
    pub slot_index: u32,
    pub original: StackTarget,
}

/// One object candidate as it was offered for the active copy-target occurrence. Object ids are
/// reused across zones, so the generation receipt prevents a delayed click from silently binding
/// to a returned incarnation.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct CopyTargetObjectOffer {
    pub object_id: ObjectId,
    pub kind: i32,
    pub zone_change_generation: Option<u64>,
}

/// Server-owned progress for one copied spell's ordered target-occurrence choices.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct CopyTargetChoiceProgress {
    pub stack: ParkedStackResolution,
    /// The resolving copy-maker's advanced Program frame, separate from the prospective copy.
    pub parent: Option<Box<ParkedStackResolution>>,
    pub copy_source_object_id: ObjectId,
    pub remaining: Vec<ParkedStackResolution>,
    pub occurrences: Vec<CopyTargetOccurrence>,
    pub cursor: usize,
    pub selected_targets: Vec<StackTarget>,
}

/// Common publication and validation data carried by every resolution choice.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingResolutionPresentation {
    pub source_object_id: ObjectId,
    pub candidates: Vec<ObjectId>,
    pub min: u32,
    pub max: u32,
    pub ordered: bool,
    pub prompt: String,
    pub choice_kind: ChoiceKind,
    pub unique_names: bool,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingLibraryPartitionStage {
    ChooseDestination,
    OrderTop,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingLibraryPartitionKind {
    Scry,
    Surveil,
    Look,
}

/// The two independently owed choices in Kaya's direct legacy `EachOpponentMayScry` tail.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingEachOpponentScryChoice {
    OptIn { subject_index: usize },
    Placement { card_index: usize },
}

/// Stage and delegated chooser for the one currently actionable choice.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum PendingEachOpponentScryStage {
    OptIn {
        subject_index: usize,
        delegated_chooser: Option<PlayerId>,
    },
    Placement {
        card_index: usize,
        delegated_chooser: Option<PlayerId>,
    },
    ChoosingDelegate {
        choice: PendingEachOpponentScryChoice,
        candidates: Vec<Option<PlayerId>>,
    },
}

/// One exact top-library incarnation captured after every opt-in has resolved.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PendingEachOpponentScryCard {
    pub(crate) subject: PlayerId,
    pub(crate) object_id: ObjectId,
    pub(crate) zone_change_generation: u64,
    pub(crate) put_bottom: Option<bool>,
}

/// A frozen APNAP cohort and all answers for one Kaya multi-opponent Scry1 instruction.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingEachOpponentScry {
    pub(crate) controller: PlayerId,
    pub(crate) subjects: Vec<PlayerId>,
    pub(crate) accepted_subjects: Vec<PlayerId>,
    pub(crate) cards: Vec<PendingEachOpponentScryCard>,
    pub(crate) spell_label: String,
    pub(crate) stage: PendingEachOpponentScryStage,
}

#[derive(serde::Serialize, Debug, Clone)]
#[allow(private_interfaces)]
pub enum PendingLibraryLookStage {
    /// One private partition; every original card stays in Library until both choices finish.
    HandGraveyard(PendingHandGraveyardPartition),
    ChooseBattlefield {
        filter: CardTypeFilter,
        max_selected: u32,
        remainder: LibraryLookRemainderPolicy,
        reveal: bool,
    },
    /// Thassa's Oracle retains the devotion value captured when its trigger began resolving.
    ThassaOracle {
        devotion_x: u32,
    },
    Hideaway {
        looked_at: Vec<ObjectId>,
        linked_exile_key: LinkedExileKey,
    },
    /// The unselected cards either retain the legacy bottom policy or stay in place for a
    /// one-card optional top look.
    ChooseToHand {
        looked_at: Vec<ObjectId>,
        remainder: PendingHandLookRemainderDisposition,
        reveal: bool,
    },
    OrderBottom,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingHandGraveyardPartition {
    pub(crate) owner: PlayerId,
    pub(crate) count: u32,
    pub(crate) cohort: Vec<HandGraveyardLibraryRef>,
    pub(crate) selected_hand: Option<ObjectId>,
}

#[derive(serde::Serialize, Debug, Clone, Copy)]
pub(crate) struct HandGraveyardLibraryRef {
    pub(crate) object_id: ObjectId,
    pub(crate) generation: u64,
    pub(crate) library_position: u32,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum PendingHandLookRemainderDisposition {
    Bottom(LibraryBottomOrder),
    /// The one looked-at card stays on top unless it matches and is moved to `destination`.
    KeepPosition {
        filter: Option<ZoneCardFilter>,
        destination: tricerules_card_model::primitives::LookedTopCardDestination,
    },
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingLinkedExileAction {
    Move {
        destination: LinkedExiledCardDestination,
        optional: bool,
    },
    Play {
        kind: LinkedExiledCardPlayKind,
        return_source_to_owner_hand_if_cast: bool,
    },
}

/// A copy effect about to apply to one permanent, waiting for the copied values.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingBecomeCopy {
    pub subject: TriggerObjectRef,
    pub duration: crate::engine::CopyEffectDuration,
    pub copy_exception: Option<tricerules_card_model::TokenCopyException>,
    pub keeps_this_ability: bool,
}

/// A mandatory Program linked-Exile move may need a replacement player to answer after its
/// original chooser leaves. The selecting state also retains delegate slots so repeated
/// departures cannot make an old branch index point at a different player.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum PendingLinkedExileChoiceStage {
    Selecting {
        delegate_candidates: Vec<Option<PlayerId>>,
    },
    ChoosingDelegate {
        candidates: Vec<Option<PlayerId>>,
    },
}

impl Default for PendingLinkedExileChoiceStage {
    fn default() -> Self {
        Self::Selecting {
            delegate_candidates: Vec::new(),
        }
    }
}

/// One resolving occurrence of a linked exile play instruction. The frozen generation-bound
/// cohort survives the individual play/cast transactions; the persistent linked record itself is
/// left intact when a card is declined or selected for this occurrence.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingLinkedExilePlay {
    pub(crate) stack: ParkedStackResolution,
    pub(crate) key: LinkedExileKey,
    pub(crate) remaining: Vec<TriggerObjectRef>,
    /// Exact linked card currently being played/cast. A land can remain in an entry replacement
    /// continuation while nested observer choices resolve, so retain its original incarnation.
    pub(crate) in_flight: Option<TriggerObjectRef>,
    pub(crate) filter: Option<ZoneCardFilter>,
    pub(crate) kind: LinkedExiledCardPlayKind,
    pub(crate) return_source_to_owner_hand_if_cast: bool,
    pub(crate) any_cast_committed: bool,
    pub(crate) spell_label: String,
}

/// The exact work to resume after a resolution choice. Each variant owns only the metadata its
/// handler consumes; engine-owned string sentinels and unrelated optional fields are forbidden.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CardChoiceCandidateRef {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub source_zone: Zone,
}

/// Which spells a resolving effect lets its controller cast. Every scope but
/// [`ResolutionCastTerms::OneMatchingSpellPayingItsCosts`] waives the mana cost.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResolutionCastScope {
    /// One legendary spell from the caster's hand or graveyard, or a card they own in exile
    /// (Kaya the Inexorable).
    LegendaryFromHandGraveyardOrOwnedExile,
    /// One spell from each of these players' graveyards, in the order the caster likes. A cast
    /// spends its graveyard's owner, and each spell is exiled instead of being put into a
    /// graveyard (Jetsam).
    OneFromEachGraveyard { remaining: Vec<PlayerId> },
    /// Any of these exact cards while they stay in `zone`, one at a time: the cards an effect
    /// exiled (Improvisation Capstone) or its target graveyard card (The Dawning Archaic). A cast
    /// spends its card.
    ExactCards {
        zone: Zone,
        remaining: Vec<TriggerObjectRef>,
        terms: ResolutionCastTerms,
    },
}

/// How the exact cards of a [`ResolutionCastScope::ExactCards`] offer may be cast.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResolutionCastTerms {
    /// Any number of them without paying their mana costs.
    WithoutManaCost {
        /// Whether each spell is exiled instead of being put into a graveyard from the stack.
        exiled_instead_of_graveyard: bool,
    },
    /// "You may cast an Ally spell from among" them (Boiling Rock Rioter): one spell that matches as
    /// it would be cast, for its own costs.
    OneMatchingSpellPayingItsCosts { spell_filter: ZoneCardFilter },
}

impl ResolutionCastScope {
    /// How a spell is cast this way. Casting it without paying its mana cost is itself an alternative
    /// cost, so it leaves no room for another one (CR 118.9a).
    pub(crate) fn cast_method(&self) -> SpellCastMethod {
        match self {
            Self::ExactCards {
                terms: ResolutionCastTerms::OneMatchingSpellPayingItsCosts { .. },
                ..
            } => SpellCastMethod::Normal,
            _ => SpellCastMethod::WithoutManaCost,
        }
    }
}

/// Private receipt behind a resolution-time cast offer. Hand slots bind the exact publication;
/// public sources carry their explicit generation on the wire.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResolutionCastCandidate {
    pub reference: CardChoiceCandidateRef,
    pub hand_index: Option<u32>,
}

/// CR 903.9b interrupts a resultless library-to-hand program search until the declared
/// commander’s owner chooses Command or Hand. Keep the exact physical incarnation inside the
/// original SearchLibrary continuation so departure reconciliation retains the started search.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SearchLibraryCommanderChoice {
    pub object_id: ObjectId,
    pub owner: PlayerId,
    pub zone_change_generation: u64,
}

/// What happens to the exact permanents or cards it names once a player has been chosen.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum ChosenPlayerAction {
    /// The exiled cards return to the battlefield under that player's control.
    ReturnCohort(Vec<TriggerObjectRef>),
    /// That player gains control of the permanents, with no duration.
    GainControl(Vec<TriggerObjectRef>),
}

#[derive(serde::Serialize, Debug, Clone)]
#[allow(private_interfaces)] // The Teferi cohort is engine-private even though continuations are inspectable.
pub enum ResolutionContinuation {
    /// A terminal, already-completed spell resolution waiting only for its stack-exit replacement
    /// order. This handler commits the saved exit and never resumes the authored instruction.
    StackExitReplacement {
        stack: ParkedStackResolution,
        transaction: PendingStackExit,
    },
    /// The targets of a targeted triggered ability were chosen as it went on the stack; this
    /// resolution-time choice decides whether its optional effects happen.
    OptionalTriggeredAbility {
        stack: ParkedStackResolution,
        stage: PendingOptionalTriggeredAbilityStage,
    },
    DrawReplacement {
        stack: Option<ParkedStackResolution>,
    },
    SimultaneousEntryOrder {
        stack: Option<ParkedStackResolution>,
        order: Box<PendingEntryTimestampOrder>,
    },
    DiscardReplacement {
        stack: ParkedStackResolution,
    },
    ManaPayment {
        stack: ParkedStackResolution,
        payment: PendingManaPayment,
    },
    /// CR 101.4: "each player may shuffle their hand and graveyard into their library" asks one
    /// player at a time; nothing moves until the last answer.
    HandGraveyardShuffle {
        pending: Box<PendingHandGraveyardShuffle>,
    },
    /// Sequential Join Forces contributions retain the original player order and checked total
    /// while the shared resolution remains parked between individual payers.
    JoinForces {
        stack: ParkedStackResolution,
        payment: PendingManaPayment,
        payer_order: Vec<PlayerId>,
        next_payer: usize,
        total_paid: u32,
    },
    AuthoredBranch {
        stack: ParkedStackResolution,
        branch: PendingResolutionBranch,
    },
    ProgramChoose {
        stack: ParkedStackResolution,
        choose: PendingProgramChoose,
    },
    EquipmentReceiptAttach {
        attachment: Box<PendingEquipmentReceiptAttach>,
    },
    CounterMove {
        stack: ParkedStackResolution,
        counter_move: PendingCounterMove,
    },
    ChosenCounterAddition {
        stack: ParkedStackResolution,
        counter_addition: PendingChosenCounterAddition,
    },
    CounterReplacement {
        stack: Option<ParkedStackResolution>,
        completion: CounterPlacementCompletion,
    },
    EntryCounterReplacement {
        resume: Box<EntryCounterReplacementResume>,
    },
    PermanentChoice {
        stack: ParkedStackResolution,
        candidate_generations: Vec<(ObjectId, u64)>,
    },
    TargetedPlayerPermanentChoice {
        stack: ParkedStackResolution,
        target_player: PlayerId,
        cohort: TargetedPlayerControlCohort,
        filter: ObjectFilter,
        constraints: Vec<PermanentChoiceConstraint>,
        candidate_generations: Vec<(ObjectId, u64)>,
        stage: PendingTargetedPlayerChoiceStage,
    },
    /// A targeted player partitions the exact, already-revealed cohort retained by a spell program.
    ProgramCohortPartition {
        stack: ParkedStackResolution,
        target_player: PlayerId,
        offered_cohort: Vec<ProgramCardRef>,
        limit: u32,
        /// Immutable public identity snapshot from the original reveal, retained across chooser
        /// replacement and library departure refreshes.
        public_reveal: Option<CardsRevealed>,
        stage: PendingProgramCohortPartitionStage,
    },
    /// All commander replacement choices and the CR 404.3 graveyard order are collected before
    /// the program moves any card from the partition.
    ProgramPartitionMove {
        stack: ParkedStackResolution,
        plan: ProgramPartitionMovePlan,
    },
    /// Brainstorm's ordered hand-to-library result stays private and generation-bound while all
    /// declared commanders in the selected cohort receive their Library/Command-zone choice.
    ProgramHandLibraryReturn {
        stack: ParkedStackResolution,
        plan: ProgramHandLibraryReturnPlan,
    },
    /// Owner choices for one simultaneous battlefield-to-owner-zone cohort, parked intact until
    /// the exact Command/Hand/Library destinations can be committed together.
    BattlefieldCohortMove {
        pending: Box<PendingBattlefieldCohortMove>,
    },
    BeholdChoice {
        stack: ParkedStackResolution,
        candidate_generations: Vec<(ObjectId, u64)>,
        hand_candidates: Vec<ObjectId>,
        hand_filter: ZoneCardFilter,
        permanent_filter: ObjectFilter,
    },
    /// CR 701.34: choose the next action-time replacement before any recipient selection.
    ProliferateReplacement {
        stack: ParkedStackResolution,
        transaction: crate::engine::proliferate::PendingProliferateTransaction,
    },
    /// CR 701.34: mixed selection of generation-bound permanents and distinct player ids. When
    /// this action is a typed Program leaf, `stack.program` retains its parent cursor here.
    Proliferate {
        stack: ParkedStackResolution,
        candidate_generations: Vec<(ObjectId, u64)>,
        candidate_player_ids: Vec<PlayerId>,
        stage: PendingProliferateStage,
        transaction: crate::engine::proliferate::PendingProliferateTransaction,
    },
    AmassChoice {
        stack: ParkedStackResolution,
        subtype: ArmySubtype,
        count: u32,
        candidate_generations: Vec<(ObjectId, u64)>,
    },
    WardPayment {
        stack: ParkedStackResolution,
        ward: PendingWardPayment,
    },
    HandChoice {
        stack: ParkedStackResolution,
        hand_choice: PendingHandChoice,
    },
    PlayerSetDiscard {
        stack: ParkedStackResolution,
        discard: PendingPlayerSetDiscard,
    },
    PlayerSetSacrifice {
        stack: ParkedStackResolution,
        sacrifice: PendingPlayerSetSacrifice,
    },
    /// Choose a card name, then exile cards with it from another player's zones.
    NamedCardSearch {
        stack: ParkedStackResolution,
        search: PendingNamedCardSearch,
    },
    /// Divide a number of counters among untargeted permanents.
    CounterDistribution {
        stack: ParkedStackResolution,
        distribution: PendingCounterDistribution,
    },
    /// Each player in turn chooses permanents for one later instruction to act on together.
    EachPlayerPermanentChoice {
        stack: ParkedStackResolution,
        choice: PendingEachPlayerPermanentChoice,
    },
    /// Sequential per-type keep choices for one original affected player set, followed by one
    /// simultaneous sacrifice of the current in-scope complement. The subject slot survives
    /// departure; its delegate and last-known cohort are separate continuation state.
    TypeChoiceSacrifice {
        stack: ParkedStackResolution,
        sacrifice: PendingTypeChoiceSacrifice,
    },
    ChooseCard {
        stack: ParkedStackResolution,
        chooser: PlayerId,
        destination: tricerules_card_model::primitives::GraveyardDestination,
        candidates: Vec<CardChoiceCandidateRef>,
        /// The chosen cards' greatest total mana value.
        max_total_mana_value: Option<u32>,
        /// Where the exiled card is recorded for the source's linked ability (CR 607.2a).
        linked_exile_key: Option<LinkedExileKey>,
        spell_label: String,
    },
    ChooseCardCommander {
        stack: ParkedStackResolution,
        chooser: PlayerId,
        commander_owner: PlayerId,
        destination: tricerules_card_model::primitives::GraveyardDestination,
        candidate: CardChoiceCandidateRef,
        spell_label: String,
    },
    /// Read-only native UI fixture. Its exact live zone snapshot and waiting physical cast are
    /// retained while the client maps a ZoneSearch popup selection back to ObjectIds.
    PublicZoneSearchFixture {
        stack_item: StackItem,
        candidates: Vec<CardChoiceCandidateRef>,
        priority_idx: usize,
        passes_since_stack_change: u32,
    },
    DifferentNamedGraveyardReturn {
        stack: ParkedStackResolution,
        candidate_generations: Vec<(ObjectId, u64)>,
        spell_label: String,
    },
    /// Which of `players`, none of them a target, `action` is about (CR 608.2d).
    PlayerChoice {
        stack: ParkedStackResolution,
        players: Vec<PlayerId>,
        action: ChosenPlayerAction,
    },
    /// Which card in exile a permanent becomes a copy of.
    CopyCardChoice {
        stack: ParkedStackResolution,
        copy: PendingBecomeCopy,
        candidates: Vec<CardChoiceCandidateRef>,
        spell_label: String,
    },
    LinkedExileChoice {
        stack: ParkedStackResolution,
        key: LinkedExileKey,
        action: PendingLinkedExileAction,
        candidate_generations: Vec<(ObjectId, u64)>,
        #[serde(default)]
        stage: PendingLinkedExileChoiceStage,
        spell_label: String,
    },
    Sacrifice {
        stack: ParkedStackResolution,
    },
    MassSacrificeGraveyardOrder {
        stack: Option<ParkedStackResolution>,
        sacrifice: Box<crate::engine::PendingMassSacrifice>,
    },
    CopyTargets {
        progress: CopyTargetChoiceProgress,
        offered_objects: Vec<CopyTargetObjectOffer>,
        offered_players: Vec<PlayerId>,
    },
    /// CR 115.7a: the mandatory new target of a spell or ability already on the stack.
    ChangeTarget {
        /// The resolving effect that changes the target.
        stack: ParkedStackResolution,
        affected_object_id: ObjectId,
        occurrence: CopyTargetOccurrence,
        offered_objects: Vec<CopyTargetObjectOffer>,
        offered_players: Vec<PlayerId>,
    },
    SearchLibrary {
        stack: ParkedStackResolution,
        searcher: PlayerId,
        zones: Vec<CardSearchZone>,
        filter: Option<ZoneCardFilter>,
        selection_constraint: Option<SearchSelectionConstraint>,
        candidate_generations: Vec<(ObjectId, u64)>,
        selection_slot_candidates: Vec<Vec<ObjectId>>,
        destination: SearchDestination,
        conditional_destination: Option<ConditionalSearchDestination>,
        shuffle: bool,
        reveal: bool,
        #[serde(default)]
        commander_choice: Option<SearchLibraryCommanderChoice>,
    },
    SearchZoneScope {
        stack: ParkedStackResolution,
        searcher: PlayerId,
        count: u32,
        available_zones: Vec<CardSearchZone>,
        filter: Option<ZoneCardFilter>,
        destination: SearchDestination,
        conditional_destination: Option<ConditionalSearchDestination>,
        shuffle: bool,
        reveal: bool,
    },
    OptionalSearch {
        stack: ParkedStackResolution,
        searcher: PlayerId,
        count: u32,
        filter: Option<ZoneCardFilter>,
        slots: Vec<SearchSelectionSlot>,
        zones: SearchZoneSelection,
        destination: SearchDestination,
        conditional_destination: Option<ConditionalSearchDestination>,
        shuffle: bool,
        reveal: bool,
    },
    /// One unmatched, publicly revealed top card. Keep preserves its incarnation; Bottom
    /// renews it under CR 701.20d. The immutable receipt survives prompt refresh/reconnect.
    RevealedTopBottom {
        stack: ParkedStackResolution,
        library_owner: PlayerId,
        object_id: ObjectId,
        zone_change_generation: u64,
        public_reveal: tricerules_proto::ruled::v1::CardsRevealed,
    },
    ChaosWarpCommander {
        stack: ParkedStackResolution,
        owner: PlayerId,
        target: ObjectId,
        target_generation: u64,
        stack_generation: u64,
        effect_index: u32,
    },
    /// CR 903.9b replacement choices interrupt special-cast cohort cleanup before movement.
    SpecialCastCommanderCleanup {
        stack: ParkedStackResolution,
        library_owner: PlayerId,
        completion: SpecialCastCompletion,
        cast_committed: bool,
        destinations: Vec<(TriggerObjectRef, Zone)>,
        commander_choice_index: usize,
        command_zone_objects: Vec<ObjectId>,
    },
    LibraryPartition {
        stack: ParkedStackResolution,
        looked_at: Vec<ObjectId>,
        /// Exact physical generations captured when the private library cohort was created.
        /// ObjectId alone is insufficient after a card leaves and returns (CR 400.7).
        candidate_generations: Vec<(ObjectId, u64)>,
        stage: PendingLibraryPartitionStage,
        kind: PendingLibraryPartitionKind,
    },
    EachOpponentMayScry {
        stack: ParkedStackResolution,
        scry: Box<PendingEachOpponentScry>,
    },
    LibraryLook {
        stack: ParkedStackResolution,
        stage: PendingLibraryLookStage,
        /// Exact private library cohort, reduced to the remainder before bottom ordering.
        candidates: Vec<(ObjectId, u64)>,
    },
    Explore {
        stack: ParkedStackResolution,
        explorer: TriggerObjectRef,
        revealed: TriggerObjectRef,
    },
    ManifestDread {
        stack: ParkedStackResolution,
        looked_at: Vec<ManifestDreadLibraryRef>,
    },
    ManifestDreadGraveyardOrder {
        order: Box<PendingManifestDreadGraveyardOrder>,
    },
    EntryCopySource {
        stack: ParkedStackResolution,
        entering_zone: Zone,
        entering_generation: u64,
    },
    /// CR 303.4f: the player an unattached Aura enters under chooses what it enchants.
    EntryAuraRecipient {
        stack: ParkedStackResolution,
    },
    Populate {
        stack: ParkedStackResolution,
        candidate_generations: Vec<(ObjectId, u64)>,
    },
    Blight {
        stack: ParkedStackResolution,
        count: u32,
        candidate_generations: Vec<(ObjectId, u64)>,
    },
    EntryReplacement {
        stack: ParkedStackResolution,
    },
    EntryCost {
        stack: ParkedStackResolution,
        effect_id: EntryReplacementEffectId,
    },
    EntryReveal {
        stack: ParkedStackResolution,
        effect_id: EntryReplacementEffectId,
        entering_zone: Zone,
        entering_generation: u64,
        candidate_generations: Vec<(ObjectId, u64)>,
    },
    EntryBasicLandType {
        stack: ParkedStackResolution,
        effect_id: EntryReplacementEffectId,
    },
    /// CR 614.12 / 607.2d: the would-be controller owes an "as this enters, choose" choice.
    EntryLinkedChoice {
        stack: ParkedStackResolution,
        effect_id: EntryReplacementEffectId,
        key: LinkedChoiceKey,
        entering_zone: Zone,
        entering_generation: u64,
        options: LinkedChoiceOptions,
    },
    SagaReadAhead {
        stack: ParkedStackResolution,
        effect_id: EntryReplacementEffectId,
    },
    DamageReplacement {
        stack: ParkedStackResolution,
        effect_ids: Vec<u32>,
    },
    /// Combat has no owned stack object whose departure could abandon the simultaneous batch.
    CombatDamageReplacement {
        effect_ids: Vec<u32>,
    },
    /// CR 616.1: a whole command waits for the order of an event it commits directly. The command
    /// is in [`PendingReplacementEvent::Command`](crate::engine::replacement::PendingReplacementEvent).
    ReplacementOrder,
    /// CR 605.3b / 405.6c: a mana ability's immediate damage paused for a replacement choice.
    /// This carries event-time source identity without manufacturing a stack item to resume.
    ManaAbilityDamageReplacement {
        resolution: Box<ManaAbilityResolution>,
    },
    BattleProtector {
        stack: ParkedStackResolution,
    },
    AttackingTokenDefenders {
        stack: ParkedStackResolution,
        entries: Vec<TokenBattlefieldEntry>,
        logs: Vec<String>,
        chosen_defenders: Vec<tricerules_proto::ruled::v1::CombatDefenderOption>,
        current_options: Vec<tricerules_proto::ruled::v1::CombatDefenderOption>,
        delayed_sacrifice: Option<DelayedTokenSacrificeTiming>,
    },
    /// CR 508.4: the player, planeswalker or battle a card enters attacking (Persistent
    /// Marshstalker, Summoner's Grimoire), chosen by its controller among several legal options.
    AttackingEntryDefender {
        stack: ParkedStackResolution,
        entry: Box<BattlefieldEntryEvent>,
        /// The entrant's zone-change generation when the choice was offered (CR 400.7).
        generation: u64,
        spell_label: String,
        current_options: Vec<tricerules_proto::ruled::v1::CombatDefenderOption>,
    },
    /// Optional spells cast while this exact parent resolves, on the terms of `scope`.
    ResolutionCast {
        stack: ParkedStackResolution,
        scope: ResolutionCastScope,
        candidates: Vec<ResolutionCastCandidate>,
        undo_history_start: usize,
    },
    SpecialCast {
        stack: ParkedStackResolution,
        exiled: TriggerObjectRef,
        face_index: usize,
        method: SpellCastMethod,
        cost: ManaCost,
        undo_history_start: usize,
        /// Permission for all legal faces, used by Hideaway rather than a fixed-face
        /// alternative-cost offer.
        permission_scope: Option<ExilePlayPermissionScope>,
        /// Optional resulting-spell mana-value bound for Discover.
        max_face_mana_value: Option<u32>,
        /// Smuggler's Buggy returns only after a linked spell cast commits, and only if the
        /// source permanent is still the same battlefield incarnation.
        return_source_to_owner_hand_if_cast: bool,
        /// Typed resolution-specific cleanup after the offered cast is accepted or declined.
        completion: SpecialCastCompletion,
    },
    /// CR 704.3: all choices that affect one frozen SBA set are collected before any action in
    /// that set is committed. This continuation is deliberately independent of the stack.
    StateBasedActions {
        choices: PendingStateBasedActionChoices,
    },
}

/// Follow-up owned by a temporary special-cast offer. Each variant keeps the exact revealed
/// cohort so its rule-specific cleanup can run after a cast or decline.
#[derive(serde::Serialize, Debug, Clone)]
pub enum SpecialCastCompletion {
    ResumeStack,
    Discover {
        library_owner: PlayerId,
        found: Option<TriggerObjectRef>,
        cohort: Vec<TriggerObjectRef>,
    },
    Cascade {
        library_owner: PlayerId,
        found: Option<TriggerObjectRef>,
        cohort: Vec<TriggerObjectRef>,
    },
    /// One card a search exiled face down. Uncast, it goes to its owner's hand, and its identity
    /// stays private to that player throughout.
    FaceDownSearchCard {
        library_owner: PlayerId,
        exiled: TriggerObjectRef,
    },
}

/// CR 605.3b: the unstacked remainder of one mana ability whose mana has already been added.
/// A mana ability has no stack object to park, so whichever rider needs a player choice (a
/// CR 616.1 replacement order, a damage prevention choice) carries this value in its own
/// continuation; resuming runs the remaining riders in printed order and only then restores the
/// mana-payment decision the choice interrupted.
#[derive(serde::Serialize, Debug, Clone)]
pub struct ManaAbilityResolution {
    pub player: PlayerId,
    pub source_object_id: ObjectId,
    /// CR 400.7: the source incarnation that paid the costs. A rider never follows the source
    /// to a new object.
    pub source_zone_change_generation: u64,
    pub source_label: String,
    /// Riders not yet resolved, in printed order.
    pub remaining_riders: Vec<tricerules_card_model::primitives::ManaAbilityRider>,
    /// Painland damage captured before costs were paid, consumed by its `DamageController` rider.
    pub(crate) damage: Option<crate::engine::damage::DamageSpec>,
    /// A mana-payment decision interrupted by a rider choice, restored only after every rider
    /// and every applicable replacement choice finishes.
    pub suspended_payment: Option<Box<PendingResolution>>,
}

/// Typed work that remains after a shared counter-placement replacement batch finishes.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum CounterPlacementCompletion {
    /// Fixed poison placement binds a direct player-targeted instruction and its saved tail.
    TargetedPoison {
        stack_id: ObjectId,
        leaf_index: u32,
        controller: PlayerId,
        target_player: PlayerId,
        count: u32,
    },
    /// A fixed distribution binds each surviving target's immutable announced share to this
    /// exact resolving leaf, including while replacement sources or the controller depart.
    DistributedCounters {
        stack_id: ObjectId,
        leaf_index: u32,
        controller: PlayerId,
        group_index: u32,
        counter: CounterKind,
        total: u32,
    },
    /// Vraska's original player-counter proposal, bound to its resolving flat instruction.
    PoisonTargetUpToNine {
        stack_id: ObjectId,
        leaf_index: u32,
        controller: PlayerId,
        target_player: PlayerId,
        poison_before: u32,
    },
    StackEffect {
        spell_label: String,
    },
    /// One direct legacy activated-modal instruction that places equal counters on the ability
    /// controller. The captured frame and positive counter snapshot bind the pending batch to its
    /// exact stack occurrence while replacement ordering is suspended.
    DoubleYourCounters {
        stack_id: ObjectId,
        mode_id: ModeId,
        leaf_index: u32,
        controller: PlayerId,
        snapshot: BTreeMap<CounterKind, u32>,
    },
    Proliferate {
        transaction: crate::engine::proliferate::PendingProliferateTransaction,
    },
    ActivationCost {
        replay: ActivationCostReplay,
    },
    SagaLore {
        active_player: PlayerId,
        sagas: Vec<TriggerObjectRef>,
    },
    /// CR 614.1e: permanents already face up whose "as this is turned face up" counters are being
    /// placed. "Turned face up" fires with the counters, after any CR 616.1 order choice. The
    /// special action (CR 116.2b) has no stack frame; a turn-face-up instruction parks its own.
    TurnedFaceUp {
        turned: Vec<TriggerObjectRef>,
        chosen_x: u32,
    },
    CounterMove {
        source: CounterMoveEnd,
        destination: CounterMoveEnd,
        kind: CounterKind,
        actor: PlayerId,
        ability_label: String,
    },
    Amass {
        controller: PlayerId,
        subtype: ArmySubtype,
        count: u32,
        source_id: ObjectId,
        target_object_id: ObjectId,
        target_zone_change_generation: u64,
    },
    BlightEffect {
        player: PlayerId,
        count: u32,
        creature: TriggerObjectRef,
        spell_label: String,
    },
    /// A typed Choose Blight cost stays uncommitted across replacement order. The enclosing
    /// CounterReplacement continuation owns the exact parked stack; this payload owns the
    /// occurrence, original chooser/branch cursor, and selected generation-bound creature.
    ProgramChooseBlight {
        choose: PendingProgramChoose,
        object_id: ObjectId,
        zone_change_generation: u64,
    },
    Explore {
        controller: PlayerId,
        explorer: TriggerObjectRef,
        revealed: Option<TriggerObjectRef>,
        spell_label: String,
    },
    DamageBatch {
        completed: Vec<crate::engine::damage::CompletedDamage>,
        continuation: crate::engine::damage::DamageBatchContinuation,
    },
    /// Nested counter placement created by a damage-prevention replacement. The parent damage
    /// batch remains uncommitted until this contained counter event and the rest of the damage
    /// replacements finish.
    DamageReplacement {
        damage_batch: crate::engine::damage::PendingDamageBatch,
        damage_event_index: usize,
        continuation: crate::engine::damage::DamageBatchContinuation,
    },
    /// A mana ability's counter rider paused for a CR 616.1 replacement-order choice.
    ManaAbility(Box<ManaAbilityResolution>),
}

/// Resume owner for counter replacements that modify counters on one or more entering objects.
/// The enclosing continuation owns the serialized parent so no entry or paired departure moves
/// while a replacement-order choice is pending.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum EntryCounterReplacementResume {
    Single {
        stack: ParkedStackResolution,
        event: Box<BattlefieldEntryEvent>,
        completion: BattlefieldEntryCompletion,
    },
    Batch {
        stack: Option<ParkedStackResolution>,
        batch: SimultaneousEntryBatch,
        source_generations: Vec<(ObjectId, u64, Zone)>,
    },
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ActivationCostCommandKind {
    Direct,
    Staged,
}

/// Accepted activation identity retained while counter placement costs wait for replacement order.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivationCostReplay {
    pub(crate) actor: PlayerId,
    pub(crate) source_object_id: ObjectId,
    pub(crate) source_zone_change_generation: u64,
    pub(crate) command_kind: ActivationCostCommandKind,
    pub(crate) command_bytes: Vec<u8>,
    pub(crate) transaction_id: Option<u64>,
    pub(crate) expected_revision: Option<u64>,
    pub(crate) counter_debits: Vec<ActivationCostCounterDebit>,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivationCostCounterDebit {
    pub(crate) debit_index: usize,
    pub(crate) object_id: ObjectId,
    pub(crate) zone_change_generation: u64,
    pub(crate) counter_kind: CounterKind,
    pub(crate) requested_count: u32,
}

impl ResolutionContinuation {
    pub fn stack(&self) -> Option<&ParkedStackResolution> {
        match self {
            Self::StackExitReplacement { stack, .. } => Some(stack),
            Self::OptionalTriggeredAbility { stack, .. } => Some(stack),
            Self::DrawReplacement { stack } => stack.as_ref(),
            Self::DiscardReplacement { stack }
            | Self::ManaPayment { stack, .. }
            | Self::JoinForces { stack, .. }
            | Self::AuthoredBranch { stack, .. }
            | Self::ProgramChoose { stack, .. }
            | Self::CounterMove { stack, .. }
            | Self::ChosenCounterAddition { stack, .. }
            | Self::PermanentChoice { stack, .. }
            | Self::TargetedPlayerPermanentChoice { stack, .. }
            | Self::ProgramCohortPartition { stack, .. }
            | Self::ProgramPartitionMove { stack, .. }
            | Self::ProgramHandLibraryReturn { stack, .. }
            | Self::BeholdChoice { stack, .. }
            | Self::ProliferateReplacement { stack, .. }
            | Self::Proliferate { stack, .. }
            | Self::AmassChoice { stack, .. }
            | Self::WardPayment { stack, .. }
            | Self::HandChoice { stack, .. }
            | Self::PlayerSetDiscard { stack, .. }
            | Self::PlayerSetSacrifice { stack, .. }
            | Self::EachPlayerPermanentChoice { stack, .. }
            | Self::CounterDistribution { stack, .. }
            | Self::NamedCardSearch { stack, .. }
            | Self::TypeChoiceSacrifice { stack, .. }
            | Self::ChooseCard { stack, .. }
            | Self::ChooseCardCommander { stack, .. }
            | Self::DifferentNamedGraveyardReturn { stack, .. }
            | Self::CopyCardChoice { stack, .. }
            | Self::PlayerChoice { stack, .. }
            | Self::LinkedExileChoice { stack, .. }
            | Self::Sacrifice { stack }
            | Self::SearchLibrary { stack, .. }
            | Self::SearchZoneScope { stack, .. }
            | Self::OptionalSearch { stack, .. }
            | Self::RevealedTopBottom { stack, .. }
            | Self::ChaosWarpCommander { stack, .. }
            | Self::SpecialCastCommanderCleanup { stack, .. }
            | Self::LibraryPartition { stack, .. }
            | Self::EachOpponentMayScry { stack, .. }
            | Self::LibraryLook { stack, .. }
            | Self::Explore { stack, .. }
            | Self::ManifestDread { stack, .. }
            | Self::EntryCopySource { stack, .. }
            | Self::EntryAuraRecipient { stack }
            | Self::Populate { stack, .. }
            | Self::Blight { stack, .. }
            | Self::EntryReplacement { stack }
            | Self::EntryCost { stack, .. }
            | Self::ChangeTarget { stack, .. }
            | Self::EntryReveal { stack, .. }
            | Self::EntryBasicLandType { stack, .. }
            | Self::EntryLinkedChoice { stack, .. }
            | Self::SagaReadAhead { stack, .. }
            | Self::DamageReplacement { stack, .. }
            | Self::BattleProtector { stack }
            | Self::AttackingTokenDefenders { stack, .. }
            | Self::AttackingEntryDefender { stack, .. } => Some(stack),
            Self::BattlefieldCohortMove { pending } => Some(&pending.stack),
            Self::HandGraveyardShuffle { pending } => Some(&pending.stack),
            Self::EquipmentReceiptAttach { attachment } => Some(&attachment.stack),
            Self::ManifestDreadGraveyardOrder { order } => Some(&order.stack),
            Self::SpecialCast { stack, .. } | Self::ResolutionCast { stack, .. } => Some(stack),
            Self::CopyTargets { progress, .. } => {
                Some(progress.parent.as_deref().unwrap_or(&progress.stack))
            }
            Self::CounterReplacement { stack, .. } => stack.as_ref(),
            Self::EntryCounterReplacement { resume } => match resume.as_ref() {
                EntryCounterReplacementResume::Single { stack, .. } => Some(stack),
                EntryCounterReplacementResume::Batch { stack, .. } => stack.as_ref(),
            },
            Self::SimultaneousEntryOrder { stack, .. }
            | Self::MassSacrificeGraveyardOrder { stack, .. } => stack.as_ref(),
            Self::ManaAbilityDamageReplacement { .. }
            | Self::CombatDamageReplacement { .. }
            | Self::ReplacementOrder
            | Self::StateBasedActions { .. }
            | Self::PublicZoneSearchFixture { .. } => None,
        }
    }

    pub fn stack_mut(&mut self) -> Option<&mut ParkedStackResolution> {
        match self {
            Self::StackExitReplacement { stack, .. } => Some(stack),
            Self::OptionalTriggeredAbility { stack, .. } => Some(stack),
            Self::DrawReplacement { stack } => stack.as_mut(),
            Self::DiscardReplacement { stack }
            | Self::ManaPayment { stack, .. }
            | Self::JoinForces { stack, .. }
            | Self::AuthoredBranch { stack, .. }
            | Self::ProgramChoose { stack, .. }
            | Self::CounterMove { stack, .. }
            | Self::ChosenCounterAddition { stack, .. }
            | Self::PermanentChoice { stack, .. }
            | Self::TargetedPlayerPermanentChoice { stack, .. }
            | Self::ProgramCohortPartition { stack, .. }
            | Self::ProgramPartitionMove { stack, .. }
            | Self::ProgramHandLibraryReturn { stack, .. }
            | Self::BeholdChoice { stack, .. }
            | Self::ProliferateReplacement { stack, .. }
            | Self::Proliferate { stack, .. }
            | Self::AmassChoice { stack, .. }
            | Self::WardPayment { stack, .. }
            | Self::HandChoice { stack, .. }
            | Self::PlayerSetDiscard { stack, .. }
            | Self::PlayerSetSacrifice { stack, .. }
            | Self::EachPlayerPermanentChoice { stack, .. }
            | Self::CounterDistribution { stack, .. }
            | Self::NamedCardSearch { stack, .. }
            | Self::TypeChoiceSacrifice { stack, .. }
            | Self::ChooseCard { stack, .. }
            | Self::ChooseCardCommander { stack, .. }
            | Self::DifferentNamedGraveyardReturn { stack, .. }
            | Self::CopyCardChoice { stack, .. }
            | Self::PlayerChoice { stack, .. }
            | Self::LinkedExileChoice { stack, .. }
            | Self::Sacrifice { stack }
            | Self::SearchLibrary { stack, .. }
            | Self::SearchZoneScope { stack, .. }
            | Self::OptionalSearch { stack, .. }
            | Self::RevealedTopBottom { stack, .. }
            | Self::ChaosWarpCommander { stack, .. }
            | Self::SpecialCastCommanderCleanup { stack, .. }
            | Self::LibraryPartition { stack, .. }
            | Self::EachOpponentMayScry { stack, .. }
            | Self::LibraryLook { stack, .. }
            | Self::Explore { stack, .. }
            | Self::ManifestDread { stack, .. }
            | Self::EntryCopySource { stack, .. }
            | Self::EntryAuraRecipient { stack }
            | Self::Populate { stack, .. }
            | Self::Blight { stack, .. }
            | Self::EntryReplacement { stack }
            | Self::EntryCost { stack, .. }
            | Self::ChangeTarget { stack, .. }
            | Self::EntryReveal { stack, .. }
            | Self::EntryBasicLandType { stack, .. }
            | Self::EntryLinkedChoice { stack, .. }
            | Self::SagaReadAhead { stack, .. }
            | Self::DamageReplacement { stack, .. }
            | Self::BattleProtector { stack }
            | Self::AttackingTokenDefenders { stack, .. }
            | Self::AttackingEntryDefender { stack, .. } => Some(stack),
            Self::BattlefieldCohortMove { pending } => Some(&mut pending.stack),
            Self::HandGraveyardShuffle { pending } => Some(&mut pending.stack),
            Self::EquipmentReceiptAttach { attachment } => Some(&mut attachment.stack),
            Self::ManifestDreadGraveyardOrder { order } => Some(&mut order.stack),
            Self::SpecialCast { stack, .. } | Self::ResolutionCast { stack, .. } => Some(stack),
            Self::CopyTargets { progress, .. } => Some(
                progress
                    .parent
                    .as_deref_mut()
                    .unwrap_or(&mut progress.stack),
            ),
            Self::CounterReplacement { stack, .. } => stack.as_mut(),
            Self::EntryCounterReplacement { resume } => match resume.as_mut() {
                EntryCounterReplacementResume::Single { stack, .. } => Some(stack),
                EntryCounterReplacementResume::Batch { stack, .. } => stack.as_mut(),
            },
            Self::SimultaneousEntryOrder { stack, .. }
            | Self::MassSacrificeGraveyardOrder { stack, .. } => stack.as_mut(),
            Self::ManaAbilityDamageReplacement { .. }
            | Self::CombatDamageReplacement { .. }
            | Self::ReplacementOrder
            | Self::StateBasedActions { .. }
            | Self::PublicZoneSearchFixture { .. } => None,
        }
    }

    /// The player whose unstacked mana ability (CR 605.3b) is paused for this choice. Until it is
    /// answered, the ability has not finished, so no other payment action may interleave.
    pub(crate) fn mana_ability_choice_player(&self) -> Option<PlayerId> {
        use crate::engine::damage::DamageBatchContinuation;
        match self {
            Self::ManaAbilityDamageReplacement { resolution }
            | Self::CounterReplacement {
                completion: CounterPlacementCompletion::ManaAbility(resolution),
                ..
            }
            | Self::CounterReplacement {
                completion:
                    CounterPlacementCompletion::DamageBatch {
                        continuation: DamageBatchContinuation::ManaAbility(resolution),
                        ..
                    }
                    | CounterPlacementCompletion::DamageReplacement {
                        continuation: DamageBatchContinuation::ManaAbility(resolution),
                        ..
                    },
                ..
            } => Some(resolution.player),
            _ => None,
        }
    }

    pub fn mana_window_undo_start(&self) -> Option<usize> {
        match self {
            Self::SpecialCast {
                undo_history_start, ..
            }
            | Self::ResolutionCast {
                undo_history_start, ..
            } => Some(*undo_history_start),
            _ => self
                .mana_payment()
                .map(|payment| payment.undo_history_start),
        }
    }

    pub fn mana_payment(&self) -> Option<&PendingManaPayment> {
        match self {
            Self::ManaPayment { payment, .. } => Some(payment),
            Self::JoinForces { payment, .. } => Some(payment),
            Self::AuthoredBranch {
                branch:
                    PendingResolutionBranch {
                        stage: PendingResolutionBranchStage::Paying { payment, .. },
                        ..
                    },
                ..
            } => payment.mana(),
            Self::ProgramChoose {
                choose:
                    PendingProgramChoose {
                        stage: PendingProgramChooseStage::PayingCost { payment, .. },
                        ..
                    },
                ..
            } => payment.mana(),
            Self::WardPayment { ward, .. } => ward.payment.mana(),
            _ => None,
        }
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingResolution {
    pub deciding_player: PlayerId,
    pub presentation: PendingResolutionPresentation,
    pub continuation: ResolutionContinuation,
    /// Assigned when this logical offer is published. A freshly constructed pending resolution
    /// is always a new offer even when its answer semantics match the previous prompt.
    #[serde(skip_serializing)]
    pub resolution_prompt_id: ResolutionPromptId,
    /// Snapshot of answer-affecting wire and private continuation semantics for same-offer
    /// republication, plus the exact latest wire offer so an observer-return can republish an
    /// unchanged parent without rebuilding or losing protocol fields. This is engine-private and
    /// deliberately excluded from state diagnostics.
    #[serde(skip_serializing)]
    pub(crate) resolution_prompt_semantics: Option<ResolutionPromptSemanticSnapshot>,
}

impl PendingResolution {
    /// Start a new logical offer; publication assigns its identity and semantic snapshot.
    /// Republishing an existing offer must preserve its current identity instead.
    pub(crate) fn new_choice(
        deciding_player: PlayerId,
        presentation: PendingResolutionPresentation,
        continuation: ResolutionContinuation,
    ) -> Self {
        Self {
            deciding_player,
            presentation,
            continuation,
            resolution_prompt_id: ResolutionPromptId::UNASSIGNED,
            resolution_prompt_semantics: None,
        }
    }
}

/// Private validation data and exact owner-private offer projection for an assigned prompt.
#[derive(Debug, Clone)]
pub(crate) struct ResolutionPromptSemanticSnapshot {
    pub(crate) answer_semantics: Vec<u8>,
    pub(crate) published_choice: ResolutionChoiceRequired,
}

/// A player decision needed to perform one frozen CR 704.3 state-based-action set.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum PendingStateBasedActionChoice {
    CommanderZone {
        object_id: ObjectId,
        owner: PlayerId,
        source_zone: Zone,
        zone_change_generation: u64,
    },
    LegendKeep {
        controller: PlayerId,
        name: String,
        candidates: Vec<(ObjectId, u64)>,
    },
}

impl PendingStateBasedActionChoice {
    pub fn deciding_player(&self) -> PlayerId {
        match self {
            Self::CommanderZone { owner, .. } => *owner,
            Self::LegendKeep { controller, .. } => *controller,
        }
    }
}

/// The recorded answer for one choice in a frozen CR 704.3 SBA set.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum PendingStateBasedActionAnswer {
    CommanderZone { move_to_command_zone: bool },
    LegendKeep { object_id: ObjectId },
}

/// Choice order and answers are state so command replay resumes the exact same SBA set.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingStateBasedActionChoices {
    pub choices: Vec<PendingStateBasedActionChoice>,
    pub next_choice_index: usize,
    pub answers: Vec<PendingStateBasedActionAnswer>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingHandChoice {
    pub affected_player: PlayerId,
    pub action: HandCardAction,
    /// This choice only captures a generation-bound private selection for a resolution program;
    /// it does not perform `action` or move the selected cards.
    #[serde(default)]
    pub program_selection: bool,
    pub candidate_generations: Vec<(ObjectId, u64)>,
    pub revealed: bool,
    /// Exact triggered-ability occurrence that directly instructed the selected object to enter.
    pub entry_cause: Option<TriggerUseKey>,
    /// The instruction puts the selected cards onto the battlefield tapped (CR 110.5b).
    #[serde(default)]
    pub entry_tapped: bool,
    /// A chosen card matching this enters tapped and attacking (CR 508.4).
    #[serde(default)]
    pub entry_attacking: Option<tricerules_card_model::primitives::ZoneCardFilter>,
    /// The resolving controller may cast the exiled cards, spending mana this way.
    pub cast_permission: Option<tricerules_card_model::primitives::ManaSpendPermission>,
    /// The affected player is only choosing which cards to reveal. The resolving controller then
    /// makes this choice among them, and that second choice performs `action`.
    pub then_choose: Option<PendingRevealedHandChoice>,
}

/// The controller's choice among the cards a player picked to reveal from their hand.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingRevealedHandChoice {
    pub count: u32,
    pub card_filter: Option<CardTypeFilter>,
    pub optional: bool,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingPlayerDiscardChoice {
    pub player: PlayerId,
    pub candidate_generations: Vec<(ObjectId, u64)>,
    pub required: u32,
    pub variable: bool,
    /// OptionalExact may be declined, but a paid answer must select the full exact quantity.
    #[serde(default)]
    pub optional_exact: bool,
    pub alternative_filter: Option<ZoneCardFilter>,
    pub alternative_candidates: Vec<ObjectId>,
}

impl PendingPlayerDiscardChoice {
    pub(crate) fn minimum(&self) -> u32 {
        // Bounds are public. Do not reveal whether this private hand contains a match.
        if self.variable || self.optional_exact {
            0
        } else if self.alternative_filter.is_none() {
            self.required
        } else {
            1
        }
    }

    pub(crate) fn selection_cause(&self, chosen: &[ObjectId]) -> Option<DiscardCause> {
        // Prefer the ordinary instruction when a one-card hand also satisfies it.
        if (self.optional_exact && chosen.is_empty())
            || chosen.len() == self.required as usize
            || (self.variable && chosen.len() <= self.required as usize)
        {
            Some(DiscardCause::Effect)
        } else if chosen.len() == 1 && self.alternative_candidates.contains(&chosen[0]) {
            Some(DiscardCause::Cost)
        } else {
            None
        }
    }
}

/// Frozen hidden-hand choices for one simultaneous player-set discard action (CR 101.4).
/// `selections` is index-aligned with the completed prefix of `choices`; no selected identity is
/// published or moved until every required player has answered.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingPlayerSetDiscard {
    pub choices: Vec<PendingPlayerDiscardChoice>,
    pub current: usize,
    pub selections: Vec<Vec<ObjectId>>,
    pub(crate) completion: DiscardCompletion,
}

/// One APNAP slot in a public choose-and-sacrifice instruction. Candidate generations are frozen
/// before that player answers; all selected permanents remain on the battlefield until the full
/// player set has chosen.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingPlayerSacrificeChoice {
    pub player: PlayerId,
    pub candidate_generations: Vec<(ObjectId, u64)>,
    /// Inclusive bounds on how many candidates this player selects. A mandatory sacrifice has
    /// `min == max`; an optional ("may sacrifice") one has `min == 0`.
    pub min: u32,
    pub max: u32,
}

/// A public accepted selection, bound to the exact battlefield object incarnation.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcceptedPermanentSelection {
    pub player: PlayerId,
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingNamedCardSearch {
    pub searched_player: PlayerId,
    /// `None` for "any number of cards".
    pub max: Option<u32>,
    pub stage: NamedCardSearchStage,
}

#[derive(serde::Serialize, Debug, Clone)]
pub enum NamedCardSearchStage {
    ChoosingName,
    Searching {
        /// The exact cards with the sought name when the search began.
        matching: Vec<(ObjectId, u64)>,
    },
}

/// "Distribute N counters among any number of ...": the controller divides them one at a time as
/// the instruction is followed, and then all of them are put at once.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingCounterDistribution {
    pub counter: tricerules_card_model::primitives::CounterKind,
    pub count: u32,
    pub filter: ObjectFilter,
    pub candidate_generations: Vec<(ObjectId, u64)>,
    /// One entry for each counter already assigned.
    pub assigned: Vec<(ObjectId, u64)>,
}

/// Public choices made one player at a time, starting with the resolving object's controller.
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingEachPlayerPermanentChoice {
    /// The order is fixed when the instruction begins.
    pub players: Vec<PlayerId>,
    pub current: usize,
    pub filter: ObjectFilter,
    /// The most permanents each player may choose; every player may choose none.
    pub max: u32,
    pub candidate_generations: Vec<(ObjectId, u64)>,
    pub accepted: Vec<AcceptedPermanentSelection>,
}

/// Frozen public choices for one simultaneous player-set sacrifice effect (CR 101.4, 701.21a).
#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingPlayerSetSacrifice {
    pub choices: Vec<PendingPlayerSacrificeChoice>,
    pub current: usize,
    pub accepted: Vec<AcceptedPermanentSelection>,
    pub count: u32,
    pub filter: ObjectFilter,
    /// The exact permanents a filter that relates them to the ability's source allows, fixed as
    /// the instruction begins. `None` when the filter reads only characteristics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eligible: Option<Vec<(ObjectId, u64)>>,
    pub restriction: tricerules_card_model::primitives::SacrificeRestriction,
    /// "May sacrifice": every chooser may select none, so a choice is always offered to a player
    /// with at least one candidate.
    pub optional: bool,
    /// Each chooser may discard a card instead of sacrificing.
    pub or_discard: bool,
    /// What the current chooser of an `or_discard` instruction is answering.
    pub stage: PendingSacrificeStage,
    /// Private until every player has chosen: the exact hand card each discarding player picked.
    pub discards: Vec<(PlayerId, ObjectId, u64)>,
    /// Players who lacked what the instruction asks for.
    pub unable: Vec<PlayerId>,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PendingSacrificeStage {
    /// Sacrifice, discard or neither. Unused unless the instruction offers a discard.
    #[default]
    ChoosingAction,
    ChoosingPermanent,
    ChoosingDiscard,
}

/// Original player-set subject and the selected live player who answers any remaining choices.
/// A departed subject's exact last-known battlefield cohort is captured from departure LKI.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingTypeChoiceSacrificeSubject {
    pub player: PlayerId,
    #[serde(default)]
    pub departure_cohort: Option<Vec<(ObjectId, u64)>>,
    #[serde(default)]
    pub delegate: Option<PlayerId>,
    #[serde(default)]
    pub delegate_candidate_slots: Vec<Option<PlayerId>>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum PendingTypeChoiceSacrificeStage {
    ChoosingPermanent,
    ChoosingDelegate {
        candidate_slots: Vec<Option<PlayerId>>,
    },
}

/// Frozen APNAP subjects and requested type cursor for a keep-one-per-type, sacrifice-rest
/// operation. Accepted keeps are public exact-incarnation references and remain eligible for
/// later type prompts when a permanent has multiple types.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingTypeChoiceSacrifice {
    pub subjects: Vec<PendingTypeChoiceSacrificeSubject>,
    pub affected_players: Vec<PlayerId>,
    pub current_subject: usize,
    pub current_type: usize,
    pub types: Vec<PermanentTypeFilter>,
    pub scope: PermanentSacrificeScope,
    pub accepted: Vec<AcceptedPermanentSelection>,
    pub candidate_generations: Vec<(ObjectId, u64)>,
    pub stage: PendingTypeChoiceSacrificeStage,
}

/// CR 616.1 priority groups. The current card set exercises `Other`; the complete ordering
/// vocabulary keeps entry-copy/control work from inventing a second chooser later.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[allow(dead_code)] // The non-Other classes are the CR 616 slots for tracked entry-copy/control work.
pub(crate) enum ReplacementPriority {
    SelfReplacement,
    EntryControl,
    EntryCopy,
    EntryBackFace,
    Other,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum EntryReplacementEffectId {
    Intrinsic {
        object_id: ObjectId,
        copy_revision: u64,
        ability_index: usize,
    },
    Battlefield {
        source_id: ObjectId,
        source_generation: u64,
        ability_index: usize,
    },
    ReadAhead {
        object_id: ObjectId,
        copy_revision: u64,
    },
}

/// One use of a static ability's "once each turn, you may cast" or "once each turn, you may pay"
/// permission (As Foretold, Johann, Apprentice Sorcerer). It belongs to the exact permanent and
/// turn, not to a player: a new controller shares it, and a new object has its own.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct OnceEachTurnUse {
    pub(crate) turn_instance: u64,
    pub(crate) source_id: ObjectId,
    pub(crate) source_generation: u64,
    pub(crate) ability_id: tricerules_card_model::AbilityId,
}

/// "That creature enters with X additional counters": counters one resolved ability gave to the
/// permanent an exact cast spell will become. The spell takes them along as it enters.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct SpellEntryCounterGrant {
    pub(crate) spell: StackObjectRef,
    pub(crate) counter: CounterKind,
    pub(crate) count: u32,
    pub(crate) source: EntryCounterSource,
}

/// Provenance for one instruction that gives counters to a permanent as it enters.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum EntryCounterSource {
    EntryReplacement(EntryReplacementEffectId),
    OpeningHandAction {
        source_object_id: ObjectId,
        source_zone_change_generation: u64,
    },
    ResolutionEffect {
        stack_object_id: ObjectId,
        stack_zone_change_generation: u64,
        effect_index: u32,
    },
}

/// One replacement operation recorded after an entry-counter history baseline was captured.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum EntryCounterReplacementReceipt {
    Battlefield {
        instance: crate::engine::replacement::CounterReplacementInstance,
    },
    Compleated {
        identity: crate::engine::replacement::CompleatedReplacementIdentity,
        removed_loyalty: u32,
    },
}

/// Frozen row baseline and the ordered replacements applied after that baseline.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct EntryCounterPlacementHistory {
    #[serde(serialize_with = "serialize_entry_counter_map_as_ordered_pairs")]
    pub(crate) baseline_counters: BTreeMap<CounterKind, u32>,
    pub(crate) baseline_battlefield_receipts:
        Vec<crate::engine::replacement::CounterReplacementInstance>,
    pub(crate) receipts: Vec<EntryCounterReplacementReceipt>,
}

/// One independent counter-placement instruction on a proposed battlefield entry. Keeping the
/// bag, actor, and source separate preserves replacement order between same-kind instructions.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct EntryCounterPlacement {
    pub(crate) actor: PlayerId,
    #[serde(serialize_with = "serialize_entry_counter_map_as_ordered_pairs")]
    pub(crate) counters: BTreeMap<CounterKind, u32>,
    pub(crate) source: EntryCounterSource,
    pub(crate) read_ahead_entry: bool,
    pub(crate) applied_replacements: Vec<crate::engine::replacement::CounterReplacementInstance>,
    pub(crate) history: Option<EntryCounterPlacementHistory>,
}

/// The mana actually debited for one cast (CR 601.2h), including additional costs and cost
/// increases. The receipt lives on the cast, its proposed entry and the permanent incarnation that
/// cast became ([`EnteredSpellCastReceipt`]); never on an object that was not cast.
#[derive(serde::Serialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ManaSpent {
    pub colors: ManaColorsSpent,
    /// Every unit of mana of any type. Life and nonmana payments do not contribute.
    pub total: u64,
}

/// The WUBRG colors among one cast's debited mana. Colorless mana, life and nonmana payments do
/// not contribute.
#[derive(serde::Serialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ManaColorsSpent([bool; 5]);

impl ManaColorsSpent {
    pub(crate) fn from_presence(colors: [bool; 5]) -> Self {
        Self(colors)
    }

    pub(crate) fn union(&mut self, other: Self) {
        for (present, spent) in self.0.iter_mut().zip(other.0) {
            *present |= spent;
        }
    }

    pub fn count(self) -> u32 {
        self.0.into_iter().filter(|present| *present).count() as u32
    }
}

fn serialize_entry_counter_map_as_ordered_pairs<S>(
    counters: &BTreeMap<CounterKind, u32>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    // CounterKind is a tagged value, not a JSON object key. Preserve the BTreeMap's stable order
    // while keeping each counter kind as its full typed value in continuation fingerprints.
    serializer.collect_seq(counters.iter())
}

fn serialize_hand_cast_holders_as_ordered_pairs<S>(
    holders: &BTreeMap<(ObjectId, Option<u64>), PlayerId>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.collect_seq(holders.iter())
}

#[cfg(test)]
mod entry_counter_serialization_tests {
    use super::*;

    #[derive(serde::Serialize)]
    struct Probe {
        #[serde(serialize_with = "serialize_entry_counter_map_as_ordered_pairs")]
        counters: BTreeMap<CounterKind, u32>,
    }

    #[test]
    fn keyword_counter_map_keeps_typed_keys_in_deterministic_ordered_pairs() {
        let counters = BTreeMap::from([
            (CounterKind::Keyword(Keyword::Flying), 1),
            (CounterKind::PlusOnePlusOne, 3),
        ]);
        let probe = Probe { counters };
        let encoded = serde_json::to_value(&probe).expect("counter map serializes as pairs");
        let actual = encoded["counters"].as_array().expect("pair sequence");
        let expected = probe
            .counters
            .iter()
            .map(|(counter, count)| {
                serde_json::Value::Array(vec![
                    serde_json::to_value(counter).expect("typed counter key"),
                    serde_json::to_value(count).expect("counter count"),
                ])
            })
            .collect::<Vec<_>>();

        assert_eq!(actual, &expected);
        assert_eq!(
            encoded,
            serde_json::to_value(&probe).expect("stable encoding")
        );
    }
}

#[cfg(test)]
mod hand_cast_holder_serialization_tests {
    use super::*;

    #[derive(serde::Serialize)]
    struct Probe {
        #[serde(serialize_with = "serialize_hand_cast_holders_as_ordered_pairs")]
        holders: BTreeMap<(ObjectId, Option<u64>), PlayerId>,
    }

    #[test]
    fn hand_cast_holders_keep_typed_keys_in_deterministic_ordered_pairs() {
        let inserted = [
            ((7, None), 1),
            ((7, Some(0)), 2),
            ((7, Some(17)), 3),
            ((9, Some(u64::MAX)), 4),
        ];
        let holders = BTreeMap::from(inserted);
        let mut reverse_inserted_holders = BTreeMap::new();
        for (key, holder) in inserted.iter().rev().copied() {
            reverse_inserted_holders.insert(key, holder);
        }
        let probe = Probe { holders };
        let reverse_inserted_probe = Probe {
            holders: reverse_inserted_holders,
        };

        let expected_json = serde_json::json!({
            "holders": [
                [[7, null], 1],
                [[7, 0], 2],
                [[7, 17], 3],
                [[9, u64::MAX], 4],
            ]
        });
        let encoded = serde_json::to_value(&probe).expect("hand cast holders serialize");
        let reverse_encoded =
            serde_json::to_value(&reverse_inserted_probe).expect("reverse insertion serializes");
        assert_eq!(encoded, expected_json);
        assert_eq!(reverse_encoded, expected_json);
        assert!(encoded["holders"][0][0][0].is_number());
        assert!(encoded["holders"][0][0][1].is_null());
        assert_eq!(encoded["holders"][1][0][1], serde_json::json!(0));
        assert!(encoded["holders"][3][0][1].is_number());
        assert!(encoded["holders"][3][1].is_number());

        let expected_diagnostic_json = serde_json::json!({
            "_type": "Probe",
            "holders": [
                [[7, null], 1],
                [[7, "0"], 2],
                [[7, "17"], 3],
                [[9, u64::MAX.to_string()], 4],
            ]
        });
        let diagnostic_encoded = crate::diagnostic_json::to_value(&probe)
            .expect("hand cast holders serialize for diagnostics");
        let reverse_diagnostic_encoded = crate::diagnostic_json::to_value(&reverse_inserted_probe)
            .expect("reverse insertion serializes for diagnostics");
        assert_eq!(diagnostic_encoded, expected_diagnostic_json);
        assert_eq!(reverse_diagnostic_encoded, expected_diagnostic_json);
        assert!(diagnostic_encoded["holders"][0][0][0].is_number());
        assert!(diagnostic_encoded["holders"][0][0][1].is_null());
        assert_eq!(
            diagnostic_encoded["holders"][1][0][1],
            serde_json::json!("0")
        );
        assert!(diagnostic_encoded["holders"][3][0][1].is_string());
        assert!(diagnostic_encoded["holders"][3][1].is_number());

        let empty_probe = Probe {
            holders: BTreeMap::new(),
        };
        assert_eq!(
            serde_json::to_value(&empty_probe).expect("empty hand cast holders serialize")
                ["holders"],
            serde_json::json!([])
        );
        assert_eq!(
            crate::diagnostic_json::to_value(&empty_probe)
                .expect("empty hand cast holders serialize for diagnostics")["holders"],
            serde_json::json!([])
        );
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct BattlefieldEntryEvent {
    /// Public accepted snapshots retained only while this entry instruction is pending.
    pub entry_reveal_receipts: Vec<tricerules_proto::ruled::v1::CardsRevealed>,
    pub mana_spent_to_cast: ManaSpent,
    /// Phyrexian symbols paid with life for this entering spell; zero on non-cast entry paths.
    /// This counts symbols, not life points.
    pub(crate) phyrexian_symbols_paid_with_life: u32,
    pub object_id: ObjectId,
    /// CR 616.1 decider: current controller, or owner when the object has no controller.
    pub deciding_player: PlayerId,
    pub destination_controller: PlayerId,
    /// CR 310.11a: a Siege's controller chooses an opponent as protector while it enters.
    /// The choice is parked before zone commitment and installed atomically with entry.
    pub battle_protector: Option<PlayerId>,
    pub face_index: usize,
    /// The door selected while casting a Room permanent spell. Other battlefield-entry paths
    /// carry `None`; entering as a copy suppresses the designation at commitment.
    pub unlock_room_door: Option<usize>,
    /// X chosen for the entering permanent spell. Non-spell entry paths carry zero.
    pub chosen_x: u32,
    /// The committed caster of the entering spell, or None for every non-cast entry path.
    pub cast_by: Option<PlayerId>,
    pub cast_cost_receipts: Vec<CastCostReceipt>,
    /// Public life totals captured when this event is proposed. Simultaneous entries receive the
    /// same snapshot, so replacement ordering cannot retroactively change an entry predicate.
    pub player_life_snapshot: BTreeMap<PlayerId, i32>,
    pub tapped: bool,
    pub prepared: bool,
    /// The instruction also suspects this permanent, right after it has entered (CR 701.60a).
    pub suspected: bool,
    /// CR 611.2e type-setting effect supplied by the instruction putting this object onto the
    /// battlefield. Entry replacement predicates and ETB triggers must see these types.
    pub set_types: Option<TypeLineReplacement>,
    /// A basic land type chosen by a still-resolving intrinsic entry replacement. Kept on the
    /// proposed event so later replacement predicates see the provisional characteristics.
    pub chosen_basic_land_type: Option<tricerules_card_model::BasicLandType>,
    /// CR 607.2d linked choices, installed only with the committed incarnation.
    pub(crate) linked_choices: Vec<LinkedChoiceRecord>,
    /// Counter state accumulated by entry replacement effects before zone commitment.
    #[serde(serialize_with = "serialize_entry_counter_map_as_ordered_pairs")]
    pub entry_counters: BTreeMap<CounterKind, u32>,
    /// Independent entry-counter instructions in application order. `entry_counters` remains the
    /// aggregate projection used by early characteristic evaluation until commit.
    pub(crate) entry_counter_placements: Vec<EntryCounterPlacement>,
    /// True once the shared replacement planner has finalized every entry-counter instruction.
    pub(crate) entry_counter_replacements_resolved: bool,
    /// CR 611.2e continuous effects created by the instruction putting this object onto the
    /// battlefield. They apply simultaneously with entry and persist for this incarnation.
    pub entry_modifiers: Vec<ResolvingPermanentModifier>,
    /// Exact triggered-ability occurrence that directly instructed this object to enter.
    pub entry_cause: Option<TriggerUseKey>,
    pub applied_effects: Vec<EntryReplacementEffectId>,
    /// Copy values installed provisionally while other entry replacements are processed, before
    /// further choices finish and the permanent is committed. Retains rollback identity for
    /// copied Aura, Battle and entry-cost continuations that can be abandoned.
    pub(crate) pending_copy_candidate: Option<PendingCopyCandidate>,
    /// Legal recipient selection for any copy entering as an Aura, including copied tokens.
    pub(crate) pending_aura_recipient: Option<PendingAuraEntryRecipient>,
    /// Accepted untargeted attachment, retained through later entry choices until commitment.
    pub(crate) accepted_aura_recipient: Option<AcceptedAuraEntryRecipient>,
    /// The instruction puts this Aura or Equipment onto the battlefield attached to a permanent
    /// matching this filter, relative to the controller it enters under.
    pub(crate) attach_on_entry: Option<Box<ObjectFilter>>,
    /// Recipient chosen for an Aura revealed by an `EntersAsCopy` replacement. This remains
    /// provisional until the ordinary battlefield-entry commit.
    pub attached_to: Option<AttachmentRecipient>,
}

impl BattlefieldEntryEvent {
    /// Propose an ordinary entry; callers supply cast provenance and entry-specific modifiers.
    /// Taking the life snapshot explicitly preserves a simultaneous cohort's shared snapshot.
    pub(crate) fn new(
        object_id: ObjectId,
        destination_controller: PlayerId,
        player_life_snapshot: BTreeMap<PlayerId, i32>,
    ) -> Self {
        Self {
            phyrexian_symbols_paid_with_life: 0,
            entry_reveal_receipts: Vec::new(),
            mana_spent_to_cast: Default::default(),
            prepared: false,
            suspected: false,
            object_id,
            deciding_player: destination_controller,
            destination_controller,
            battle_protector: None,
            face_index: 0,
            unlock_room_door: None,
            chosen_x: 0,
            cast_by: None,
            cast_cost_receipts: Vec::new(),
            player_life_snapshot,
            tapped: false,
            set_types: None,
            chosen_basic_land_type: None,
            linked_choices: Vec::new(),
            entry_counters: Default::default(),
            entry_counter_placements: Vec::new(),
            entry_counter_replacements_resolved: false,
            entry_modifiers: Vec::new(),
            entry_cause: None,
            attached_to: None,
            pending_copy_candidate: None,
            pending_aura_recipient: None,
            accepted_aura_recipient: None,
            attach_on_entry: None,
            applied_effects: Vec::new(),
        }
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct EntryReplacementApplication {
    pub application_id: u32,
    pub effect_id: EntryReplacementEffectId,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct TokenBattlefieldEntry {
    pub event: BattlefieldEntryEvent,
    pub created: TokenCreated,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct AttackingTokenBatch {
    /// The recipient its controller chose for each token, by the token's object id: an entry can
    /// still be dropped between the choice and the commit.
    pub defenders: Vec<(ObjectId, tricerules_proto::ruled::v1::CombatDefenderOption)>,
}

#[derive(serde::Serialize, Debug, Clone, Copy)]
pub(crate) struct PendingAmass {
    pub subtype: ArmySubtype,
    pub count: u32,
}

/// CR 701.16a: the investigate action whose Clue batch is entering, plus the investigate actions
/// of the same instruction that have not started. A parked Clue entry resumes here so each action
/// still completes, and reports its completion, before the next one begins.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingInvestigate {
    pub player: PlayerId,
    pub remaining: Vec<PlayerId>,
    pub created: Vec<TriggerObjectRef>,
    pub spell_label: String,
}

#[derive(serde::Serialize, Debug, Clone, Default)]
pub(crate) struct TokenEntryBatchOptions {
    pub attacking: Option<AttackingTokenBatch>,
    pub delayed_sacrifice: Option<DelayedTokenSacrificeTiming>,
    pub amass: Option<PendingAmass>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub investigate: Option<PendingInvestigate>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingTokenEntryBatch {
    pub current_created: TokenCreated,
    /// Mint/result order is independent of the controller-chosen entry timestamp order.
    pub result_object_ids: Vec<ObjectId>,
    pub ready: Vec<TokenBattlefieldEntry>,
    pub remaining: Vec<TokenBattlefieldEntry>,
    pub logs: Vec<String>,
    pub options: TokenEntryBatchOptions,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ObserverReturnEntry {
    pub event: BattlefieldEntryEvent,
    pub owner: PlayerId,
    pub label: String,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingObserverReturnBatch {
    pub ready: Vec<ObserverReturnEntry>,
    pub remaining: VecDeque<ImmediateObserverAction>,
    pub resume_stack: Option<ParkedStackResolution>,
    /// A choice continuation temporarily suspended while a leave-the-battlefield observer return
    /// asks its own choice. The observer batch resolves first, then restores this exact prompt.
    pub suspended_resolution: Option<PendingResolution>,
    /// Replacement event paired with `suspended_resolution` when the choice is an as-enters or
    /// replacement choice. Both pieces must be restored together after the observer batch.
    pub suspended_replacement_event: Option<crate::engine::replacement::PendingReplacementEvent>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum SimultaneousEntryBatch {
    Zone(PendingZoneEntryBatch),
    Token(Box<PendingTokenEntryBatch>),
    Observer(Box<PendingObserverReturnBatch>),
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingEntryTimestampOrder {
    pub(crate) batch: SimultaneousEntryBatch,
    pub(crate) original_generations: Vec<(ObjectId, u64, Zone)>,
    pub(crate) remaining_groups: VecDeque<(PlayerId, Vec<ObjectId>)>,
    pub(crate) chosen_order: Vec<ObjectId>,
}

/// One simultaneous reanimation instruction, prepared fully before any member moves.
/// Replacement choices for Zombify/Reanimate use the same continuation as larger cohorts.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingZoneEntryBatch {
    pub ready: Vec<BattlefieldEntryEvent>,
    pub remaining: Vec<BattlefieldEntryEvent>,
    pub generations: Vec<(ObjectId, u64)>,
    /// Actual origin information before provisional copy-entry projection. An interrupted
    /// move has no resulting object for a trailing Reanimate instruction (CR 608.2h/400.7j).
    pub origin_mana_values: Vec<(ObjectId, u64, u32)>,
    pub origin: Zone,
    pub spell_label: String,
    pub completion: Option<ZoneEntryCompletion>,
}

/// Instructions that finish after the entire simultaneous entry cohort commits.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum ZoneEntryCompletion {
    /// CR 701.58: a shuffled face-down pile enters in its shuffled order. Its controller doesn't
    /// know which card is which until they entered, so there is no order to choose.
    ShuffledFaceDownPile,
    /// Both incarnations survive parked entry reconciliation; neither instruction is a cost.
    PairedArtifactExchange {
        departure: TriggerObjectRef,
        incoming: TriggerObjectRef,
        player: PlayerId,
    },
    /// Cards from the entering card's origin that move to a hand or the command zone in the same
    /// event (Back for Seconds).
    OwnerZoneMoves {
        moves: Vec<(BattlefieldCohortMember, Zone)>,
    },
    LibrarySearch(LibrarySearchCompletion),
    ChaosWarpRevealedTop {
        library_owner: PlayerId,
        object_id: ObjectId,
        generation: u64,
    },
    LibraryLookRemainder {
        library_owner: PlayerId,
        looked_refs: Vec<(ObjectId, u64)>,
        policy: LibraryLookRemainderPolicy,
    },
    /// One publicly revealed library card (Audacious Reshapers' first artifact, Getaway Barrel's
    /// random creature) goes through normal entry processing, then only the rest of the original
    /// prefix is randomized to the library bottom.
    RevealedLibraryCard {
        library_owner: PlayerId,
        found_ref: (ObjectId, u64),
        revealed_refs: Vec<(ObjectId, u64)>,
        /// Exact in-flight Program operation result, retained until entry and bottoming commit.
        program_result: Option<Box<OperationResults>>,
    },
}

/// One pure-library search finishes only after its simultaneous entry cohort commits.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct LibrarySearchCompletion {
    pub searcher: PlayerId,
    pub shuffle: bool,
    pub searched_library: bool,
    /// The objects selected by this search; typed Program results are captured only after their
    /// replacement-expanded Battlefield entries have committed.
    pub selected_object_ids: Vec<ObjectId>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct LibrarySearchEntryProgress {
    pub searcher: PlayerId,
    pub remaining_object_ids: Vec<ObjectId>,
    pub hand_object_ids: Vec<ObjectId>,
    pub tapped: bool,
    pub shuffle: bool,
    pub searched_library: bool,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum BattlefieldEntryCompletion {
    OpeningHandAction {
        actor: PlayerId,
        source: TriggerObjectRef,
        exile: Option<TriggerObjectRef>,
    },
    LandPlay {
        player: PlayerId,
        land_name: String,
        /// Hideaway's resolution-time permission resumes the parked ability only after any
        /// battlefield-entry replacements for the land have completed.
        resume_stack: Option<Box<ParkedStackResolution>>,
    },
    PermanentSpell {
        attached_to: Option<AttachmentRecipient>,
    },
    ResolutionEffect {
        owner: PlayerId,
        spell_label: String,
        object_label: String,
        from_zone: Zone,
        /// Exact source incarnation captured by ReturnTriggeredCard before its entry parks.
        triggered_return_generation: Option<u64>,
    },
    /// Enters tapped and attacking (CR 508.4).
    Attacking {
        owner: PlayerId,
        spell_label: String,
        object_label: String,
        assignment: CombatAttackAssignment,
    },
    ObserverReturn {
        owner: PlayerId,
        object_label: String,
        resume_original_stack: bool,
    },
    LibrarySearch {
        owner: PlayerId,
        card_label: String,
        progress: LibrarySearchEntryProgress,
    },
    ManifestDread {
        owner: PlayerId,
        library_refs: Vec<ManifestDreadLibraryRef>,
    },
    TokenBatch(Box<PendingTokenEntryBatch>),
    ZoneEntryBatch(Box<PendingZoneEntryBatch>),
    DevPlacement {
        target: PlayerId,
        ready: bool,
        name: String,
        verb: String,
        deferred_events: Vec<RuledEvent>,
        announce_move: bool,
    },
}

/// A proposed battlefield entry parked before any zone mutation. The parallel
/// `pending_resolution` owns the public prompt and command validation.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingBattlefieldEntry {
    pub event: BattlefieldEntryEvent,
    pub applications: Vec<EntryReplacementApplication>,
    /// Present while an `EntersAsCopy` application is waiting for its source selection.
    pub copy_source_effect: Option<EntryReplacementEffectId>,
    /// Object generations frozen when the copy-source prompt was created.
    pub copy_source_candidates: Vec<(ObjectId, u64)>,
    pub completion: BattlefieldEntryCompletion,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingCopyCandidate {
    pub source_id: ObjectId,
    pub source_generation: u64,
    pub source_filter: ObjectFilter,
    /// The player `source_filter`'s "you control" names.
    pub entering_controller: PlayerId,
    pub entering_zone_generation: u64,
    pub entering_copy_revision: u64,
    /// Original pre-entry baseline; entering_copy_revision guards the latest installation.
    pub rollback_copy_revision: u64,
    pub entering_copiable_values: Option<CopiableValues>,
    pub entering_active_copy_occurrence: Option<u64>,
    /// Exact value state beneath this temporary copy effect. For consecutive temporary effects
    /// in one entry event this retains the earliest nonexpiring baseline.
    pub temporary_copy_baseline: Option<TemporaryCopyBaseline>,
    pub values: CopiableValues,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct TemporaryCopyBaseline {
    pub copiable_values: Option<CopiableValues>,
    pub active_copy_occurrence: Option<u64>,
    /// Once-per-object uses of the printed abilities the copy hides. They are the same abilities
    /// when it ends, so a spent exhaust ability stays spent.
    pub printed_ability_uses: Vec<(ActivatedAbilityOccurrence, u32)>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ActiveTemporaryCopy {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub expires_at_cleanup_turn_instance: u64,
    pub installed_copy_revision: u64,
    pub baseline: TemporaryCopyBaseline,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingAuraEntryRecipient {
    pub filter: ObjectFilter,
    pub entering_zone_generation: u64,
    pub entering_copy_revision: u64,
    pub recipient_generations: Vec<(ObjectId, u64)>,
    pub copy_candidate: Option<PendingCopyCandidate>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct AcceptedAuraEntryRecipient {
    pub filter: ObjectFilter,
    pub entering_zone_generation: u64,
    pub entering_copy_revision: u64,
    pub recipient_generation: Option<u64>,
    pub copy_candidate: Option<PendingCopyCandidate>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct ChosenMode {
    /// Stable authored identity captured when the positional command coordinate is accepted.
    pub mode_id: ModeId,
    pub targets: Vec<StackTarget>,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackTarget {
    pub object_id: ObjectId,
    pub group_index: u32,
    pub damage_amount: u32,
    /// Counter allocation is an immutable announcement, distinct from damage. Omit the unused
    /// zero from older diagnostic/replay state shapes.
    #[serde(skip_serializing_if = "counter_amount_is_unused")]
    pub counter_amount: u32,
    /// Authoritative presentation domain for clients. ObjectId and PlayerId share integers.
    pub kind: i32,
    /// Generation captured when an object target was chosen. Player targets have no generation.
    pub zone_change_generation: Option<u64>,
    /// A target announced by a chosen opponent must remain under that player's control.
    /// Copies preserve this receipt; ordinary controller-chosen targets have none.
    pub required_controller: Option<PlayerId>,
}

fn counter_amount_is_unused(amount: &u32) -> bool {
    *amount == 0
}

/// A revealed hand card's or chosen exile card's values when the cost was paid: its last-known
/// information once that incarnation leaves the zone (CR 608.2h).
#[derive(serde::Serialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChosenCardValues {
    pub power: Option<i64>,
    pub toughness: Option<i64>,
    pub mana_value: i64,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum CastCostObjectReceipt {
    RevealedHand {
        object_id: ObjectId,
        zone_change_generation: u64,
        card_id: String,
        card_name: String,
        values: ChosenCardValues,
    },
    ChosenPermanent {
        object_id: ObjectId,
        zone_change_generation: u64,
        card_id: String,
        card_name: String,
    },
    /// The caster's own card in exile, chosen but not moved (Close Encounter).
    ChosenExileCard {
        object_id: ObjectId,
        zone_change_generation: u64,
        card_id: String,
        card_name: String,
        values: ChosenCardValues,
    },
    /// Exiled to pay the cost. The generation is the card's incarnation in exile, set once the
    /// payment commits; `None` when it never reached exile.
    Exiled {
        object_id: ObjectId,
        zone_change_generation: Option<u64>,
        card_id: String,
        card_name: String,
    },
}

/// Identity of the specific printed/acquired linked pair that announced a cast cost. Copies
/// of a paid spell retain it; a subsequently installed entry-copy pair has a new revision.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct CastCostAbilityOrigin {
    pub original_card_id: String,
    pub face_id: tricerules_card_model::CardFaceId,
    pub copy_revision: u64,
}

/// Semantic Multikicker receipt; unrelated ordinary kicker receipts cannot satisfy its query.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct MultikickerPaymentReceipt {
    pub repetitions: u32,
    pub origin: CastCostAbilityOrigin,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct CastCostReceipt {
    pub group_index: u32,
    pub option_index: u32,
    pub group_id: Option<ChoiceId>,
    pub option_id: Option<ChoiceId>,
    /// Semantic identity for a cost paid with battlefield objects. Copies retain the receipt.
    pub object_cost_kind: Option<ObjectCastCostKind>,
    pub multikicker: Option<MultikickerPaymentReceipt>,
    pub label: String,
    pub objects: Vec<CastCostObjectReceipt>,
    /// CR 702.174a: the opponent chosen as this Gift cost was paid. A copy of the spell keeps
    /// the promise and the player (CR 707.10).
    pub gift_recipient: Option<PlayerId>,
}

/// The announced procedure used to cast a spell. This is distinct from its source zone: more
/// than one alternative method may legally cast the same physical graveyard object.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpellCastMethod {
    Madness,
    #[default]
    Normal,
    Flashback,
    Harmonize,
    /// CR 702.187: cast from the graveyard the turn its owner discarded it.
    Mayhem,
    /// CR 702.81: cast from the graveyard by also discarding a land card.
    Retrace,
    SiegeDefeat,
    Warp,
    Permission,
    Sneak,
    WithoutManaCost,
    /// CR 702.168a-b: cast face down for {3} as a 2/2 creature with ward {2}.
    Disguise,
}

impl SpellCastMethod {
    /// CR 702.34a / 702.180a: these methods replace every destination as the spell leaves the
    /// stack, including resolution into what would otherwise be a permanent.
    pub fn exiles_on_leave_stack(self) -> bool {
        matches!(self, Self::Flashback | Self::Harmonize)
    }

    /// The keywords that let a card's owner cast it from their graveyard for the keyword's cost
    /// (CR 702.34a, 702.180a, 702.187b), or for its mana cost and a land card (CR 702.81a).
    pub fn is_graveyard_keyword(self) -> bool {
        matches!(
            self,
            Self::Flashback | Self::Harmonize | Self::Mayhem | Self::Retrace
        )
    }

    pub fn label(self) -> Option<&'static str> {
        match self {
            Self::Madness => Some("Madness"),
            Self::Normal => None,
            Self::Flashback => Some("Flashback"),
            Self::Harmonize => Some("Harmonize"),
            Self::Mayhem => Some("Mayhem"),
            Self::Retrace => Some("Retrace"),
            Self::SiegeDefeat => Some("Siege defeat"),
            Self::Warp => Some("Warp"),
            Self::Permission => Some("Alternative cost"),
            Self::Sneak => Some("Sneak"),
            Self::WithoutManaCost => Some("Without paying its mana cost"),
            Self::Disguise => Some("Disguise"),
        }
    }
}

/// A copy exception together with the card face whose effect applies it.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct AppliedCopyException {
    pub(crate) exception: tricerules_card_model::TokenCopyException,
    /// Owns the identity and the printed text of the abilities the exception adds.
    pub(crate) granting_face: Option<tricerules_card_model::CardFaceDefinitionId>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct StackItem {
    /// Own committed cast payment; uncast spell copies explicitly carry an empty receipt.
    pub mana_spent_to_cast: ManaSpent,
    /// Phyrexian symbols paid with life for this StackItem's own committed cast.
    /// This counts symbols, not life points; uncast copies and abilities carry zero.
    pub(crate) phyrexian_symbols_paid_with_life: u32,
    pub id: ObjectId,
    pub controller: PlayerId,
    pub card_id: String,
    /// The cast selected Prototype characteristics. Spell copies retain this CR 718 choice.
    pub prototyped: bool,
    pub targets: Vec<StackTarget>,
    /// `None` = spell; `Some(text)` = activated or triggered ability annotation shown on stack card.
    pub ability_text: Option<String>,
    /// For activated/triggered abilities: the permanent that sourced this ability (stays in its zone).
    pub source_permanent_id: Option<ObjectId>,
    /// Owner of the exact source incarnation when this ability was put on the stack. Unlike the
    /// controller, this remains the library destination even if the source later disappears.
    pub source_owner: Option<PlayerId>,
    /// Generation of the source permanent when this ability was put on the stack (CR 400.7).
    /// A matching ObjectId after a leave-and-return is a different object and must not receive
    /// the old ability's self-bound effect.
    pub source_zone_change: u64,
    /// Exact triggered-ability occurrence captured at event time. Used only for effects whose
    /// resulting entry must retain "with this ability" provenance across a parked choice.
    pub trigger_use_key: Option<TriggerUseKey>,
    /// Face-change generation captured when an ability was put on the stack (CR 701.27f).
    pub source_face_change: u64,
    /// Index in the source's effective activated- or triggered-ability list. `None` for spells.
    pub ability_index: Option<usize>,
    /// Snapshot of an activated ability's complete definition. Granted abilities resolve from
    /// this value after their granting effect has disappeared.
    pub activated_ability: Option<ActivatedAbilityDef>,
    /// Immutable authored occurrence captured when the ability was announced, before any costs
    /// can remove its static grant. The exact presentation and live source are deliberately not
    /// consulted when resolving the owner of a future authored program.
    pub activated_ability_occurrence: Option<ActivatedAbilityOccurrence>,
    /// Snapshot of a triggered ability's complete definition. Printed and granted triggers both
    /// resolve from this value after their source or granting effect has disappeared.
    pub triggered_ability: Option<TriggeredAbilityDef>,
    /// `true` = this is a triggered ability; `false` = activated ability or spell.
    pub is_triggered: bool,
    /// CR 707.10: this stack item is a *copy* of a spell (Twincast/Fork), not a cast object. A
    /// copy has no backing [`GameObject`] in `objects` — like an ability it leaves no card behind,
    /// so resolution skips the zone move and the copy ceases to exist (CR 707.10d). It also never
    /// fires cast triggers or counts toward storm (it was put on the stack, not cast).
    pub is_copy: bool,
    /// CR 709/712/715: which face of a multi-face card was cast (the split half / MDFC face /
    /// adventure half on the stack). `0` for single-face cards and abilities; drives which face's
    /// effects, mana value, and permanence are used when this spell resolves.
    pub face_index: usize,
    /// CR 601.2b: the announced cast method, retained for method-specific stack-exit rules.
    pub cast_method: SpellCastMethod,
    /// CR 702.49a / 702.190b: the generation-bound attack assignment of the creature returned to
    /// pay Ninjutsu or Sneak. Spell copies retain this cost fact under CR 707.10.
    pub returned_attacker_assignment: Option<CombatAttackAssignment>,
    /// CR 107.3b: the value chosen for `{X}` as this spell was cast. `0` for spells without an
    /// `{X}` pip (and for abilities). On the stack the spell's mana value is `fixed_mv + chosen_x`;
    /// at resolution this feeds [`Amount::X`](tricerules_card_model::Amount) effect amounts.
    pub chosen_x: u32,
    /// Atomic modal choices in printed order. Empty for nonmodal spells and abilities.
    pub chosen_modes: Vec<ChosenMode>,
    /// CR 601.2b / 607.2i: stable announced additional-cost choices. Resolution and spell copies
    /// consume this receipt instead of rechecking the object used to pay.
    pub cast_cost_receipts: Vec<CastCostReceipt>,
    /// CR 601.2i / 608.2i: automatic public conditions captured for this actual cast, in face
    /// declaration order. Retained while parked, but not copied under CR 707.10: copies were
    /// never cast. Empty for abilities and directly created spell copies.
    pub cast_condition_results: Vec<bool>,
    /// The actual committed cast, not a copiable choice (Magebane Lizard, Thunder Salvo).
    /// Physical spells use their stack-entry generation; virtual cast copies use their unique ID.
    pub cast_occurrence: Option<StackObjectRef>,
    /// The player who committed this cast, independent of later spell-control changes.
    /// Uncast copies and abilities carry None.
    pub cast_by: Option<PlayerId>,
    /// Exact card objects used to pay this spell or ability's costs. Copies retain the original
    /// cohort under CR 707.10.
    pub(crate) payment_result: CardResultCohort,
    /// Server-only exact post-exile incarnations from this resolution; fresh spell copies
    /// start empty and parked continuations retain the same map.
    pub(crate) exiled_cohorts: BTreeMap<ExiledCohortId, Vec<TriggerObjectRef>>,
    /// How this spell copy differs from the card it copies (CR 707.9), oldest first. A copy of the
    /// copy has them too, and so does the token a permanent copy becomes. Empty unless `is_copy`.
    pub(crate) copy_exceptions: Vec<AppliedCopyException>,
    /// Unfinished Chaos Warp owner instructions after committed movement/shuffle. The original
    /// primitive index survives immediate observer choices; fresh spell copies start empty.
    pub(crate) chaos_warp_owner_instructions: BTreeMap<u32, PlayerId>,
    /// Resolution branches already answered, keyed by their index in the original effect list.
    /// `None` records an optional decline; `Some(i)` records the chosen authored branch.
    pub resolution_branch_choices: BTreeMap<u32, Option<usize>>,
    pub blight_receipts: Vec<BlightReceipt>,
    /// Event-time player and object identity for triggered abilities. This includes an affected
    /// player (Howling Mine), an observed object distinct from CR 115 targets, and attack
    /// participants. Empty for spells and activated abilities. Trigger context never changes who
    /// controls the stack item.
    pub trigger_context: TriggerContext,
}

/// Presentation-only metadata for a live stack item. It is keyed separately so the mechanical
/// stack representation and its copy/resolve semantics remain unchanged.
#[derive(serde::Serialize, Debug, Clone, Default)]
pub struct StackPresentation {
    /// Public source label captured when an ability is activated; never reconstruct a concealed
    /// source's identity after it changes zones or turns face up while the ability is on the stack.
    pub source_label: Option<String>,
    /// Public token identity captured at announcement, even if the source later departs.
    pub source_token_identity: Option<tricerules_proto::ruled::v1::TokenIdentity>,
    /// Public reveal identity reserved when a staged hand ability was announced. Kept with the
    /// presentation so the pending reveal and its resulting stack item remain one occurrence.
    pub activation_reveal_id: Option<String>,
    pub primary: Option<tricerules_proto::ruled::v1::PresentationRef>,
    pub chosen_modes: Vec<tricerules_proto::ruled::v1::PresentationRef>,
    pub chosen_cast_costs: Vec<tricerules_proto::ruled::v1::PresentationRef>,
}

/// Server-only last copyable state of one exact observed activated ability occurrence.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct CapturedActivatedAbility {
    pub(crate) item: StackItem,
    pub(crate) presentation: StackPresentation,
}

impl StackItem {
    /// The source of a delayed or reflexive triggered ability this stack item creates as it
    /// resolves. An ability's source is the source of the ability that created it (CR 603.7e); a
    /// spell is itself the source (CR 603.7d), identified by its stack-entry generation, so a card
    /// that later leaves the graveyard and is cast again is a different object (CR 400.7). An
    /// uncast spell copy has no physical card and is identified by its unique stack id.
    pub(crate) fn created_ability_source(&self, controller: PlayerId) -> TriggerObjectRef {
        TriggerObjectRef {
            object_id: self.source_permanent_id.unwrap_or(self.id),
            zone_change_generation: self
                .cast_occurrence
                .and_then(|cast| cast.zone_change_generation)
                .unwrap_or(self.source_zone_change),
            controller_at_event: controller,
        }
    }

    /// Carry a non-spell battlefield-entry instruction through replacement choices.
    /// Callers retain any instruction-specific face, generation, or copy marker explicitly.
    pub(crate) fn entry_context(
        id: ObjectId,
        controller: PlayerId,
        card_id: String,
        label: &str,
    ) -> Self {
        Self {
            phyrexian_symbols_paid_with_life: 0,
            mana_spent_to_cast: Default::default(),
            id,
            controller,
            card_id,
            prototyped: false,
            targets: Vec::new(),
            ability_text: Some(label.to_owned()),
            source_permanent_id: None,
            source_owner: None,
            source_zone_change: 0,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: None,
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: false,
            is_copy: false,
            face_index: 0,
            cast_method: SpellCastMethod::Normal,
            returned_attacker_assignment: None,
            chosen_x: 0,
            chosen_modes: Vec::new(),
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: None,
            cast_cost_receipts: Vec::new(),
            payment_result: CardResultCohort::default(),
            exiled_cohorts: Default::default(),
            copy_exceptions: Vec::new(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: TriggerContext::default(),
        }
    }

    /// Resolve the authored owner bound to this stack ability, if its occurrence has one.
    ///
    /// Static grants retain the parent definition and source incarnation even after payment or
    /// later zone changes remove that grant. Resolving grants and keyword-only origins are not
    /// authored program identities. This is metadata only: `None` never gates existing ability
    /// announcement or resolution.
    pub fn ability_program_owner(&self) -> Option<ProgramOwnerId> {
        let definition = if self.is_triggered {
            match &self.trigger_use_key.as_ref()?.ability_origin {
                TriggerAbilityOrigin::Printed(definition)
                | TriggerAbilityOrigin::StaticGrant { definition, .. } => definition,
                TriggerAbilityOrigin::ResolvingGrant {
                    definition: Some(definition),
                    ..
                } => definition,
                TriggerAbilityOrigin::SpellKeyword(_)
                | TriggerAbilityOrigin::ResolvingGrant {
                    definition: None, ..
                } => return None,
            }
        } else {
            self.activated_ability_occurrence.as_ref()?.definition()?
        };
        Some(ProgramOwnerId::ability(definition.clone()))
    }

    /// The modes an activated or triggered ability on the stack was announced from.
    pub(crate) fn ability_modal(&self) -> Option<&tricerules_card_model::ModalDef> {
        self.triggered_ability
            .as_ref()
            .and_then(|ability| ability.modal.as_ref())
            .or_else(|| self.activated_ability.as_ref()?.modal.as_ref())
    }

    /// The captured cohort a delayed "sacrifice/exile those tokens" trigger acts on. A copy of
    /// the trigger shares its original's cohort.
    pub(crate) fn observed_cohort_key(&self) -> Option<(ObjectId, u64)> {
        matches!(
            self.triggered_ability.as_ref()?.effect.as_slice(),
            [tricerules_card_model::SpellEffectKind::ExileObservedObjects
                | tricerules_card_model::SpellEffectKind::SacrificeObservedObjects]
        )
        .then_some(self.trigger_context.observed_object)
        .flatten()
        .map(|object| (object.object_id, object.zone_change_generation))
    }

    /// Every target chosen for this object, in announcement order. An object chosen for two
    /// instances of the word "target" appears twice (CR 115.9a).
    pub(crate) fn chosen_targets(&self) -> impl Iterator<Item = &StackTarget> {
        // A modal object also lists its modes' targets together in `targets`.
        let unmodal = if self.chosen_modes.is_empty() {
            self.targets.as_slice()
        } else {
            &[]
        };
        unmodal
            .iter()
            .chain(self.chosen_modes.iter().flat_map(|mode| &mode.targets))
    }

    /// Replace every chosen target, in announcement order. `None` if the number differs.
    pub(crate) fn replace_chosen_targets(&mut self, targets: Vec<StackTarget>) -> Option<()> {
        if targets.len() != self.chosen_targets().count() {
            return None;
        }
        let mut next = targets.iter().copied();
        for target in self
            .chosen_modes
            .iter_mut()
            .flat_map(|mode| &mut mode.targets)
        {
            *target = next.next()?;
        }
        self.targets = targets;
        Some(())
    }

    /// This object as one of its modes sees it while resolving: `targets` holds only that mode's
    /// targets, so "target opponent's hand" in one mode never reads another mode's target
    /// (CR 700.2, 115.3). `position` indexes `chosen_modes`, because the same mode may be chosen
    /// more than once with different targets (CR 700.2d).
    pub(crate) fn in_mode(&self, position: Option<usize>) -> std::borrow::Cow<'_, Self> {
        let mode = position.and_then(|position| self.chosen_modes.get(position));
        match mode {
            Some(mode) if mode.targets != self.targets => {
                let mut item = self.clone();
                item.targets.clone_from(&mode.targets);
                std::borrow::Cow::Owned(item)
            }
            _ => std::borrow::Cow::Borrowed(self),
        }
    }

    pub fn cast_cost_condition_matches(&self, condition: &CastCostReceiptCondition) -> bool {
        cast_cost_receipts_satisfy(&self.cast_cost_receipts, condition)
    }
}

pub(crate) fn cast_cost_receipts_satisfy(
    receipts: &[CastCostReceipt],
    condition: &CastCostReceiptCondition,
) -> bool {
    receipts.iter().any(|receipt| {
        receipt.group_id.as_ref() == Some(&condition.group_id)
            && receipt.option_id.as_ref() == Some(&condition.option_id)
    }) == condition.expected_selected
}

/// Pre-game: choose first player, then London-style mulligans (redraw to 7, then put N on bottom).
#[derive(serde::Serialize, Debug, Clone)]
pub struct OpeningSequence {
    /// Seat id chosen by RNG to pick who goes first.
    pub chooser: PlayerId,
    /// Set once the chooser commits; that player takes the first turn.
    pub starting_player: Option<PlayerId>,
    /// CR 103.1 identity, retained even if the chosen player leaves. The mutable field above
    /// remains the operational first-live-turn cursor; Caverns eligibility uses this value.
    pub original_starting_player: Option<PlayerId>,
    /// Who must keep/mulligan or bottom cards next.
    pub mulligan_actor: Option<PlayerId>,
    /// During bottom step: (player, cards still to place on bottom).
    pub bottom: Option<(PlayerId, u32)>,
    /// Mulligans already taken this opening (indexed by `players` vec index, one entry per seat).
    pub mulligans_taken: Vec<u32>,
    /// Opening fully finished for each seat (indexed by `players` vec index, one entry per seat).
    pub resolved: Vec<bool>,
    /// CR 103.6 window after every keep/bottom decision has finished.
    pub hand_window: Option<OpeningHandWindow>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct OpeningHandWindow {
    pub actor: PlayerId,
    pub finished: Vec<bool>,
}

/// CR 103.5: cards in each new hand dealt during the opening.
pub const STARTING_HAND_SIZE: u32 = 7;

impl OpeningSequence {
    /// Cards a player who has taken `mulligans` puts on the bottom when keeping. The first one is
    /// free in a multiplayer game (CR 103.5c, repeated as CR 800.6). A game that began with more
    /// than two players stays multiplayer after someone leaves (CR 800.1), so count every seat.
    pub fn bottom_count(&self, mulligans: u32) -> u32 {
        mulligans.saturating_sub(u32::from(self.mulligans_taken.len() > 2))
    }

    /// Cards left in the opening hand of a player who keeps after `mulligans`.
    pub fn kept_hand_size(&self, mulligans: u32) -> u32 {
        STARTING_HAND_SIZE.saturating_sub(self.bottom_count(mulligans))
    }
}

/// The next seat that has not finished its opening, scanning forward in seat order from `start_idx`
/// inclusive and wrapping. `None` once every seat is resolved.
///
/// The single source of opening-turn order (CR 103.4: each player in turn order decides whether to
/// mulligan). Both `opening.rs` call sites previously rolled their own — one as `1 - idx`, the other
/// as a two-element array — and neither generalizes past two seats. Same reason `apnap_rank` and
/// `battlefield_sources_apnap` exist: an ordering with two implementations is an ordering that
/// drifts.
pub fn next_unresolved_from(resolved: &[bool], start_idx: usize) -> Option<usize> {
    let seats = resolved.len();
    (0..seats)
        .map(|offset| (start_idx + offset) % seats)
        .find(|&idx| !resolved[idx])
}

/// What set of permanents a continuous effect applies to (CR 613).
/// Using a scope enum (rather than a bare ObjectId) means anthem-style effects
/// ("all creatures get +1/+1") work correctly for permanents that enter after the effect.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum AffectedScope {
    Single(ObjectId),
    AllCreatures,
    /// Mycosynth Lattice's layer-five scope: cards in the game, spells, and permanents.
    /// A token outside the battlefield and an ability on the stack are not members.
    CardsSpellsAndPermanents,
    /// Creatures matching a creature-scope filter (CR 613) — resolved from a
    /// [`CreatureScopeFilter`] when
    /// the source's static ability fires. Evaluated dynamically each characteristics query so
    /// creatures entering or gaining counters after the effect starts can become affected.
    /// `filter.controller` relates each creature to `reference_player`; source-bound static effects
    /// replace that reference with the source's current controller. The remaining predicates use
    /// derived characteristics, effective copiable names, current counters, and authoritative
    /// combat membership. `exclude` is the physical source for "other ... creatures" abilities.
    CreaturesMatching {
        reference_player: PlayerId,
        filter: CreatureScopeFilter,
        exclude: Option<ObjectId>,
    },
    /// Permanents matched by a resolving rule-changing effect. Unlike characteristic-changing
    /// one-shot scopes, this set remains dynamic for the effect's duration (CR 611.2c).
    PermanentsMatching {
        reference_player: PlayerId,
        filter: Box<ObjectFilter>,
        exclude: Option<ObjectId>,
    },
    /// Permanents matching `filter`, plus creature spells the source's controller controls and
    /// creature cards they own that aren't on the battlefield (Leyline of Transformation, Arcane
    /// Adaptation). Read only by layer-4 effects of a static ability.
    PermanentsSpellsAndOwnedCards {
        reference_player: PlayerId,
        filter: Box<ObjectFilter>,
    },
    /// The permanent currently attached to the Aura or Equipment with `source_oid`. Resolved
    /// dynamically from the source object's `attached_to`, so re-equipping moves every modifier
    /// together without recreating effects.
    AttachedTo(ObjectId),
    /// Effect that targets a specific player rather than permanents (e.g. extra land plays,
    /// future hand-size modifiers). Not considered by `effect_affects` (permanent queries).
    Player(PlayerId),
    // Future: CreaturesWithPower(u32), …
}

/// A single active continuous effect (CR 611/613).
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ContinuousEffect {
    /// Ability occurrence provenance. Also groups AttachedModifier's characteristic components
    /// for CR 613.6; nested granted ability paths retain their own occurrence identity.
    /// Static grants use authored provenance, resolving grants a deterministic creation ID.
    pub trigger_grant_origin: Option<TriggerAbilityOrigin>,
    /// Spell/ability that created this (for display and future targeted removal).
    pub source_id: Option<ObjectId>,
    pub affected: AffectedScope,
    pub kind: ContinuousEffectKind,
    /// A dynamically reevaluated public condition. Static self-modifiers use the source's current
    /// layer-2 controller as the reference player; existing unconditional effects leave this empty.
    pub condition: Option<GameCondition>,
    pub duration: EffectDuration,
    /// `command_index` at creation; used for layer sublayer timestamp ordering (CR 613.7).
    pub timestamp: u64,
}

/// A public emblem marker with no engine-zone presence. Its runtime object id gives the relay a
/// stable table-token identity and links the marker to its indefinite effects or triggers.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct StaticEmblemInstance {
    pub object_id: ObjectId,
    pub controller: PlayerId,
    pub emblem_id: String,
    pub display_name: String,
    pub effects: Vec<StaticEmblemEffect>,
    pub triggered_ability: Option<TriggeredEmblemAbility>,
}

/// Captured printed provenance and ability remain valid after the creating source leaves play.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct TriggeredEmblemAbility {
    pub card_id: String,
    pub face_index: usize,
    pub parent_ability_id: tricerules_card_model::AbilityId,
    pub ability: TriggeredAbilityDef,
}

/// The stack-bound payload of a one-shot delayed triggered ability (CR 603.7).
#[derive(serde::Serialize, Debug, Clone)]
pub struct DelayedTriggerPayload {
    /// Per-occurrence exact incarnations; overlapping activations must never share a map key.
    pub delayed_phasing_cohort: Option<[Option<TriggerObjectRef>; 2]>,
    /// Creating source, distinct from the watched object (Earthbend, delayed token sacrifice).
    pub source: TriggerObjectRef,
    pub controller: PlayerId,
    /// A player captured from the creating effect when a delayed ability addresses someone other
    /// than its controller.
    pub affected_player: Option<PlayerId>,
    /// Present only for the closed Memory Jar delayed-return profile.
    pub memory_jar_cohort: Option<ObjectId>,
    /// The shield whose prevented damage this ability counts ("prevented this way").
    pub damage_prevention_shield: Option<u32>,
    pub card_id: String,
    pub card_name: String,
    pub source_face_index: usize,
    /// Stable display identity captured while the creating stack item still exists.
    pub presentation: Option<tricerules_proto::ruled::v1::PresentationRef>,
    /// Exact authored child definition when this delayed trigger has a compiled program.
    pub program_definition: Option<AbilityDefinitionId>,
    pub ability: TriggeredAbilityDef,
}

impl DelayedTriggerPayload {
    /// The stack annotation for this delayed trigger. Engine text captured with the
    /// presentation at creation wins, so the legacy annotation always matches what clients
    /// display; a concealed or absent presentation falls back to the definition's text.
    pub(crate) fn ability_text(&self) -> String {
        self.presentation
            .as_ref()
            .map(|presentation| presentation.fallback_text.clone())
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| self.ability.fallback_text(&self.card_name))
    }
}

/// What created a noncard copy of a card.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardCopyOrigin {
    /// The prepare spell of this permanent, exempt from CR 704.5e while it is linked (CR 722.3c).
    Preparation(TriggerObjectRef),
    /// Created for its controller to cast while the creating ability resolves (Paradigm).
    CastOffer,
}

impl CardCopyOrigin {
    pub(crate) fn preparation_source(self) -> Option<TriggerObjectRef> {
        match self {
            Self::Preparation(source) => Some(source),
            Self::CastOffer => None,
        }
    }
}

/// One scheduled Rebound opportunity retained after its successful resolving spell is exiled.
/// The source and exiled card are separate exact incarnations under CR 400.7; controller and
/// printed-face display data are frozen while the resolving spell still exists.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ScheduledRebound {
    pub(crate) exiled: TriggerObjectRef,
    pub(crate) source: TriggerObjectRef,
    pub(crate) controller: PlayerId,
    pub(crate) card_id: String,
    pub(crate) card_name: String,
    pub(crate) source_face_index: usize,
    pub(crate) presentation: Option<tricerules_proto::ruled::v1::PresentationRef>,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StackExitReason {
    Resolved,
    DidNotResolve,
    /// The object ended the turn as it resolved, so it is exiled with the rest of the stack
    /// instead of leaving it as a resolved spell (CR 725.1b). No resolution replacement applies.
    EndedTurn,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StackExitTail {
    ExitOnly,
    ResolveLogAndGraveyardSeat,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StackExitReplacementKind {
    Rebound,
    /// "If that spell would be put into a graveyard, exile it instead."
    ExileInsteadOfGraveyard,
    Adventure,
    Omen,
}

/// A checked application handle bound to one exact current stack incarnation and typed exit.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StackExitReplacementApplication {
    pub(crate) application_id: u32,
    pub(crate) source: TriggerObjectRef,
    pub(crate) kind: StackExitReplacementKind,
    pub(crate) presentation: ReplacementSourcePresentation,
}

/// Exact metadata needed to commit one terminal stack exit after its replacement order is chosen.
/// The parked stack cursor/program remains separately owned by ResolutionContinuation.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingStackExit {
    pub(crate) stack: StackObjectRef,
    pub(crate) controller: PlayerId,
    pub(crate) physical_owner: Option<PlayerId>,
    pub(crate) exit: StackExitReason,
    pub(crate) spell_label: String,
    pub(crate) tail: StackExitTail,
    pub(crate) offered_applications: Vec<StackExitReplacementApplication>,
    pub(crate) selected_option: Option<StackExitReplacementKind>,
}

/// A closed set of event patterns observed after their underlying state transition commits.
/// Object events compare both ObjectId and zone-change generation (CR 400.7).
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub enum EventObserverMatcher {
    AtBeginningOfNextEndStep,
    AtEndOfCombat,
    AtBeginningOfControllerNextEndStep {
        controller: PlayerId,
    },
    AtBeginningOfControllerNextTurnEndStep {
        controller: PlayerId,
        created_turn_instance: u64,
        target_turn_instance: Option<u64>,
    },
    AtBeginningOfNextTurnUpkeep {
        created_turn_instance: u64,
        target_turn_instance: Option<u64>,
    },
    CreatureCombatDamageToPlayerThisTurn {
        controller: PlayerId,
        created_turn_instance: u64,
        /// `None` watches damage dealt to any player.
        damaged_player: Option<PlayerId>,
        /// Once for each damaging creature, or once for each damaged player.
        cardinality: tricerules_card_model::primitives::CombatDamageTriggerCardinality,
    },
    /// "Whenever a creature dies this turn" (Ruinous Waterbending). Fires for every death.
    CreatureDiesThisTurn {
        controller: PlayerId,
        created_turn_instance: u64,
    },
    /// "Whenever [a player] casts a spell" for a stated time (Season of the Bold), or with `once`
    /// "when you next cast a spell" within it (Doublecast). The payload's own trigger condition
    /// names the caster and the spells.
    PlayerCastsSpell {
        duration: EffectDuration,
        once: bool,
    },
    /// "When you next attack this turn" (All-Out Assault).
    ControllerNextAttacksThisTurn {
        controller: PlayerId,
    },
    /// "At the beginning of each combat this turn" (Full Throttle).
    EachCombatBeginsThisTurn,
    /// "At the beginning of that combat": one phase an effect added this turn (Moraug).
    AddedCombatBegins {
        combat: AddedCombatId,
    },
    WatchedObjectCombatDamageUntilControllerNextTurn {
        controller: PlayerId,
        created_turn_instance: u64,
    },
    /// "At the beginning of each of your first main phases for the rest of the game" (Paradigm).
    EachFirstMainPhase {
        controller: PlayerId,
    },
    WhenWatchedObjectDiesThisTurn,
    WhenWatchedObjectDiesOrIsExiled,
    WhenWatchedObjectLeavesBattlefield,
    WhenControllerLosesControlOf,
}

/// Work performed by a matching one-shot observer. Delayed triggers use the normal trigger/APNAP
/// queue; paired one-shot effects (CR 610.3) enqueue immediate work that is completed before the
/// engine advances to the next resolving instruction or grants priority.
#[derive(serde::Serialize, Debug, Clone)]
pub enum EventObserverPayload {
    StageDelayedTrigger(Box<DelayedTriggerPayload>),
    ReturnExiledObject { exiled: TriggerObjectRef },
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct ActiveEventObserver {
    /// Object-bound observers capture an exact generation; temporal observers need no object.
    pub watched: Option<TriggerObjectRef>,
    pub matcher: EventObserverMatcher,
    pub payload: EventObserverPayload,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ObservedGameEvent {
    TurnBegan {
        active_player: PlayerId,
        turn_instance: u64,
    },
    BeginningOfEndStep {
        active_player: PlayerId,
        turn_instance: u64,
    },
    BeginningOfUpkeep {
        active_player: PlayerId,
        turn_instance: u64,
    },
    BeginningOfEndOfCombat,
    /// `added` identifies a combat phase an effect added.
    BeginningOfCombat {
        added: Option<AddedCombatId>,
    },
    AttackersDeclared {
        attacking_player: PlayerId,
    },
    TurnEnded {
        active_player: PlayerId,
        turn_instance: u64,
    },
    Dies(TriggerObjectRef),
    LeavesBattlefield(TriggerObjectRef),
    /// Committed departure after replacement, used by Earthbend from spells and abilities.
    BattlefieldDeparture {
        object: TriggerObjectRef,
        destination: Zone,
        was_creature: bool,
    },
    ControllerChanged {
        object: TriggerObjectRef,
        old_controller: PlayerId,
        new_controller: Option<PlayerId>,
    },
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImmediateObserverAction {
    ReturnExiledObject { exiled: TriggerObjectRef },
}

/// During combat, after attack/block declarations.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatDefenderTarget {
    Player(PlayerId),
    Permanent(TriggerObjectRef),
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CombatAttackAssignment {
    pub attacker: TriggerObjectRef,
    pub defender: CombatDefenderTarget,
    pub defending_player: PlayerId,
}

#[derive(serde::Serialize, Debug, Clone, Default)]
pub struct CombatState {
    /// Every attacking creature still in combat (CR 508.1k). An attacker keeps this role after
    /// the player, planeswalker or battle it attacked leaves (CR 506.4c, 800.4e).
    pub attacking: Vec<ObjectId>,
    /// One generation-bound defender designation for every attacking creature (CR 508.1b).
    pub attack_assignments: HashMap<ObjectId, CombatAttackAssignment>,
    /// Every attacking band (CR 702.22c), as declared less the members since removed from combat
    /// (CR 702.22f). A band lasts for the combat even if banding is lost (CR 702.22e), so nothing
    /// rechecks the keyword. A lone survivor is no longer in a band.
    pub bands: Vec<Vec<ObjectId>>,
    /// Maps each attacker to all creatures currently blocking it (may be multiple — CR 509.1h).
    /// An attacker's key stays after its last blocker leaves: the key is the "blocked" status.
    /// Write through [`CombatState::record_block`] so `blocking` stays in step.
    pub blockers: HashMap<ObjectId, Vec<ObjectId>>,
    /// Every blocking creature still in combat, in declaration order (CR 509.1g). This is the
    /// role, not the relation: a blocker stays blocking after every attacker it blocked leaves
    /// combat, until it is itself removed from combat or the combat phase ends.
    pub blocking: Vec<ObjectId>,
    /// Every creature declared as an attacker or a blocker this combat, by exact incarnation, for
    /// "attacked or blocked this combat". Nothing leaves this list before the combat ends, and
    /// creatures put onto the battlefield attacking never join it (CR 508.4).
    pub declared_creatures: Vec<(ObjectId, u64)>,
    /// CR 510.1c-d: how each creature with a choice divides its combat damage among the creatures
    /// it blocks or is blocked by, keyed by the source, whether attacker or blocker. Holds only
    /// the answers given in the current combat damage step.
    pub damage_assignments: HashMap<ObjectId, Vec<(ObjectId, u32)>>,
    /// CR 702.19b: the rest of a trampling attacker's damage, assigned to what it is attacking.
    pub trample_player_damage: HashMap<ObjectId, u32>,
    /// True once active player has finalized attackers for this combat.
    pub attackers_declared: bool,
    /// Defending players that have finalized their declarations, in APNAP order.
    pub blockers_declared_by: Vec<PlayerId>,
    /// True after every attacked defending player has finalized blockers.
    pub blockers_declared: bool,
    /// True while a combat damage step waits for damage to be divided (CR 510.1), before it
    /// deals any. Players cannot act meanwhile: see [`BlockingChoice::CombatDamage`].
    pub assign_combat_damage_phase: bool,
    /// Snapshot of attackers that participated in the first-strike damage step (CR 510.4).
    /// Captured immediately before first-strike damage resolves; empty if no first-strike
    /// step occurred (no attacker or blocker had FirstStrike/DoubleStrike).
    pub first_strike_attackers: Vec<ObjectId>,
    /// Snapshot of per-attacker blockers that participated in the first-strike damage step.
    /// Mirrors the layout of `blockers`. Used during the regular step to exclude creatures that
    /// already dealt damage (CR 510.4) unless they have DoubleStrike.
    pub first_strike_blockers: HashMap<ObjectId, Vec<ObjectId>>,
    /// True once the first-strike damage step has resolved for the current combat. Stays true
    /// for the rest of combat; the engine uses it to gate the regular-step participation rule
    /// and the `first_strike_step_pending` per-player-view flag.
    pub first_strike_damage_done: bool,
}

impl CombatState {
    /// CR 509.1g-h: `attacker` becomes blocked and `blocker` becomes a blocking creature. A
    /// creature declared to block several attackers is one blocking creature. The rest of the
    /// attacker's band becomes blocked by the same creature, even one that could not have been
    /// declared as its blocker (CR 702.22h).
    pub fn record_block(&mut self, attacker: ObjectId, blocker: ObjectId) {
        let blocked = self
            .band_of(attacker)
            .map_or_else(|| vec![attacker], <[_]>::to_vec);
        for attacker in blocked {
            let blockers = self.blockers.entry(attacker).or_default();
            if !blockers.contains(&blocker) {
                blockers.push(blocker);
            }
        }
        if !self.blocking.contains(&blocker) {
            self.blocking.push(blocker);
        }
    }

    /// Forget every block relation and blocking role (a fresh or re-declared combat).
    pub fn clear_blocks(&mut self) {
        self.blockers.clear();
        self.blocking.clear();
    }

    /// The band attacker `id` is in, itself included.
    pub fn band_of(&self, id: ObjectId) -> Option<&[ObjectId]> {
        self.bands
            .iter()
            .find(|band| band.contains(&id))
            .map(Vec::as_slice)
    }

    /// The attackers still in combat that `blocker` blocks, in attack order.
    pub fn blocked_by(&self, blocker: ObjectId) -> Vec<ObjectId> {
        self.attacking
            .iter()
            .copied()
            .filter(|attacker| {
                self.blockers
                    .get(attacker)
                    .is_some_and(|blockers| blockers.contains(&blocker))
            })
            .collect()
    }

    /// Forget how damage was divided: a new combat damage step, or one whose combat changed.
    pub fn clear_damage_assignments(&mut self) {
        self.damage_assignments.clear();
        self.trample_player_damage.clear();
    }

    /// CR 509.1g: whether `id` is a blocking creature in this combat.
    pub fn is_blocking(&self, id: ObjectId) -> bool {
        self.blocking.contains(&id)
    }

    /// CR 509.1h: whether attacker `id` is a blocked creature. It stays blocked after every
    /// creature blocking it leaves combat, so this is not "has a blocker".
    pub fn is_blocked(&self, id: ObjectId) -> bool {
        self.blockers.contains_key(&id)
    }

    /// The creatures still in combat that block attacker `id`, in declaration order.
    pub fn blockers_of(&self, id: ObjectId) -> &[ObjectId] {
        self.blockers.get(&id).map_or(&[], Vec::as_slice)
    }

    /// Every attacking or blocking creature still in combat (CR 506.4 removal candidates).
    pub fn participants(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.attacking.iter().chain(&self.blocking).copied()
    }
}

/// A still-rewindable mana ability the priority player just activated (CR 605). Recorded only for
/// the classic, fully-reversible case — a pure `{T}` mana ability — so an undo is a clean untap +
/// pool removal with no mana/life/sacrifice cost to refund. The engine drops every entry the moment
/// the float becomes consequential (mana spent, spell/ability cast, priority passed, step change),
/// so a present entry is always safe to undo.
#[derive(serde::Serialize, Debug, Clone)]
pub struct UndoableManaAbility {
    /// The player who activated it (and the only one who may undo it).
    pub player: PlayerId,
    /// The permanent that was tapped to produce the mana.
    pub source: ObjectId,
    /// Mana added to `player`'s pool by this activation; removed verbatim on undo.
    pub produced: ManaAmount,
    /// The produced mana's provenance, so undo removes exactly that mana and never an
    /// equal-colored unit with a different restriction, snow source or retention.
    pub provenance: ManaProvenance,
}

/// Public, identity-free facts accumulated during one turn. Counts are retained rather than
/// booleans because some cards ask whether anything happened while others use the exact total.
#[derive(serde::Serialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerTurnRecord {
    /// Actual positive changes, retained separately even when the net life change is zero.
    pub life_gained: u64,
    pub life_lost: u64,
    pub spells_cast: u32,
    pub crimes_committed: u32,
    /// CR 700.14: actual mana spent casting spells, including before an Expend watcher entered.
    pub mana_spent_casting_spells: u64,
    pub cards_drawn: u32,
    pub attacked: bool,
    /// A committed loyalty activation of a planeswalker by this player during this turn.
    pub activated_planeswalker_loyalty: bool,
    /// This player activated an equip ability this turn, at any cost (Kíli the Resourceful's "the
    /// first equip ability you activate each turn").
    pub activated_equip: bool,
    /// CR 702.173a: an Assassin or commander this player controlled dealt combat damage to a player.
    pub freerunning: bool,
    /// Creatures this player controlled as they died.
    pub creatures_died: u32,
    /// The bending actions this player has completed, indexed by [`BendKind`].
    pub(crate) bends: [bool; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BendKind {
    /// Paid a waterbend cost, however it was paid.
    Water,
    /// Earthbent (CR 701.66), even if some of it was impossible.
    Earth,
    /// A firebending ability (CR 702.189) this player controlled resolved.
    Fire,
    /// Airbent (CR 701.65), even if some of it was impossible.
    Air,
}

/// Event-time public characteristics for one committed attacker or battlefield entrant.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct TurnObjectFact {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub controller: PlayerId,
    pub owner: PlayerId,
    pub is_token: bool,
    pub types: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supertypes: Vec<String>,
    pub all_creature_types: bool,
    /// Derived layer-5 colors at the event.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<Color>,
    pub keywords: Vec<Keyword>,
    pub power: Option<u32>,
    /// Power was greater than base power at the event; for a departure, immediately before it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub power_above_base: bool,
    /// Counters at the event; for a departure, immediately before it (CR 603.10a).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub counters: BTreeMap<CounterKind, u32>,
    /// Designations at the event; for a departure, immediately before it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub designations: Vec<tricerules_card_model::PermanentDesignation>,
}

/// One player attacked by one or more creatures of one attack declaration. Attacks on
/// planeswalkers and battles are not attacks on a player.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackedPlayerFact {
    pub attacking_player: PlayerId,
    pub attacked_player: PlayerId,
    /// The 1-based ordinal of the combat phase within the turn.
    pub combat_phase: u32,
}

impl TurnObjectFact {
    pub fn has_counter(&self, kind: CounterKind) -> bool {
        self.counters.get(&kind).is_some_and(|count| *count > 0)
    }

    pub fn has_any_counter(&self) -> bool {
        self.counters.values().any(|count| *count > 0)
    }

    pub fn has_type(&self, card_type: &str) -> bool {
        self.types.iter().any(|value| value == card_type)
            || (self.all_creature_types && is_creature_type(card_type))
    }
}

#[derive(serde::Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnRecord {
    pub spells_cast: u32,
    pub spell_casts: Vec<SpellCastFact>,
    pub creatures_died: u32,
    /// Every card put into a graveyard this turn, in order. A token is never a card (CR 111.6),
    /// and a card a replacement effect sent elsewhere never arrived (CR 614.6).
    pub cards_entered_graveyard: Vec<GraveyardEntryFact>,
    pub permanents_sacrificed: Vec<ObjectHistoryFact>,
    pub by_player: BTreeMap<PlayerId, PlayerTurnRecord>,
    pub declared_attackers: Vec<TurnObjectFact>,
    /// Each player attacked in each declared attack this turn (CR 508.6), kept after either
    /// player leaves the game.
    pub attacked_players: Vec<AttackedPlayerFact>,
    pub permanents_entered: Vec<TurnObjectFact>,
    /// Every permanent that left the battlefield this turn, to any zone or with its owner, as it
    /// last existed there (CR 603.10a). An incarnation leaves once, so none is listed twice.
    pub permanents_left_battlefield: Vec<TurnObjectFact>,
    /// Positive damage events sourced by each physical object incarnation this turn.
    pub dealt_damage_objects: Vec<(ObjectId, u64)>,
    pub damaged_objects: Vec<(ObjectId, u64)>,
    /// CR 702.171c / 702.122b: every creature tapped this turn to pay a saddle or crew cost,
    /// with the exact permanent incarnation whose ability it paid for.
    pub keyword_cost_taps: Vec<KeywordCostTapFact>,
    /// CR 702.171b: each occurrence of a permanent incarnation becoming saddled this turn.
    pub became_saddled: Vec<(ObjectId, u64)>,
    /// CR 701.9a: every card discarded this turn, as the exact incarnation the discard made of
    /// it. Its owner discarded it, since only the owner's hand can hold it.
    pub discarded_cards: Vec<(ObjectId, u64)>,
    /// CR 115.9: each time a permanent incarnation became the target of a spell or ability this
    /// turn. Read by "for the first time each turn" abilities such as Valiant.
    pub targeted_permanents: Vec<TargetedPermanentFact>,
}

/// One permanent incarnation named by the targets of one spell or ability.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetedPermanentFact {
    pub permanent: (ObjectId, u64),
    /// The player who controlled the targeting spell or ability.
    pub controller: PlayerId,
    pub source: TargetingSourceKind,
}

/// The kind of stack object whose final target set was chosen. Cast spells and copied spells are
/// distinct because "cast a spell that targets" and "target of a spell" are different trigger
/// templates; activated and triggered abilities share the ability kind.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetingSourceKind {
    SpellCast,
    SpellCopy,
    Ability,
}

/// One creature tapped to pay the cost of a permanent's saddle or crew ability. The tapped
/// creature "saddles" or "crews" that permanent (CR 702.171c, 702.122b-c); both identities are
/// generation-bound, so neither a returned creature nor a returned permanent inherits it.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct KeywordCostTapFact {
    pub keyword: tricerules_card_model::ActivatedKeyword,
    pub permanent: TriggerObjectRef,
    /// The payer as it was when it was tapped.
    pub tapped: TurnObjectFact,
}

/// One card put into a graveyard, as the object the move made of it.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct GraveyardEntryFact {
    pub card: ObjectHistoryFact,
    pub origin: Zone,
}

/// One committed occurrence, retained independently of the object's subsequent zone or types.
/// `player` is the graveyard owner for an entry and the acting controller for a sacrifice.
/// Entry types describe the destination card; sacrifice types describe the pre-move permanent.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ObjectHistoryFact {
    pub object_id: ObjectId,
    pub zone_change_generation: u64,
    pub player: PlayerId,
    pub types: Vec<String>,
}

/// Internal CR 601.2i history, shared by Magebane Lizard and Thunder Salvo. Characteristics
/// belong to the cast face at the event, not the card's later zone or face.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct SpellCastFact {
    pub cast_method: SpellCastMethod,
    pub occurrence: StackObjectRef,
    pub caster: PlayerId,
    pub origin: Zone,
    pub face_index: usize,
    pub types: Vec<String>,
    /// Derived layer-5 colors of the spell as the cast commits.
    pub colors: Vec<Color>,
    pub all_creature_types: bool,
    pub mana_value: u32,
    /// Actual mana paid across the completed cast's costs, independent of printed mana value.
    pub mana_spent: u64,
    /// Distinct colors among that mana (CR 601.2h): the receipt a cast trigger's converge reads.
    pub mana_colors_spent: ManaColorsSpent,
    /// The permanents, as those incarnations, known to have produced mana spent on this cast. Only
    /// producers whose mana is tracked appear ([`ManaSpendingOrigin`]).
    pub mana_producers: Vec<(ObjectId, u64)>,
    pub matched_card_types: Vec<CardTypeFilter>,
    /// Deduplicated derived types of generation-matching battlefield permanents targeted when the
    /// spell became cast.
    pub targeted_permanent_types: Vec<PermanentTypeFilter>,
    /// CR 115.9c: the battlefield permanent that was the only object or player targeted, with its
    /// characteristics as the spell became cast.
    pub sole_target: Option<Box<TurnObjectFact>>,
    pub ordinal: u32,
}

impl TurnRecord {
    /// Whether `tapped` was tapped this turn, as that incarnation, to pay the cost of
    /// `permanent`'s `keyword` ability, as that incarnation.
    pub fn tapped_for_keyword_cost(
        &self,
        keyword: tricerules_card_model::ActivatedKeyword,
        permanent: (ObjectId, u64),
        tapped: (ObjectId, u64),
    ) -> bool {
        self.keyword_cost_taps.iter().any(|fact| {
            fact.keyword == keyword
                && (
                    fact.permanent.object_id,
                    fact.permanent.zone_change_generation,
                ) == permanent
                && (fact.tapped.object_id, fact.tapped.zone_change_generation) == tapped
        })
    }

    /// The entries among [`Self::cards_entered_graveyard`] of permanent cards (CR 110.4a), which
    /// is what "descended" counts (CR 700.11).
    pub fn permanent_cards_entered_graveyard(&self) -> impl Iterator<Item = &ObjectHistoryFact> {
        self.cards_entered_graveyard
            .iter()
            .map(|entry| &entry.card)
            .filter(|card| {
                card.types.iter().any(|kind| {
                    matches!(
                        kind.as_str(),
                        "Artifact"
                            | "Battle"
                            | "Creature"
                            | "Enchantment"
                            | "Land"
                            | "Planeswalker"
                    )
                })
            })
    }

    /// The zone from which this exact graveyard card was put there this turn, if it was.
    pub fn graveyard_entry_origin(&self, card: (ObjectId, u64)) -> Option<Zone> {
        self.cards_entered_graveyard
            .iter()
            .find(|entry| (entry.card.object_id, entry.card.zone_change_generation) == card)
            .map(|entry| entry.origin)
    }

    pub fn void_holds(&self) -> bool {
        self.permanents_left_battlefield
            .iter()
            .any(|permanent| !permanent.has_type("Land"))
            || self
                .spell_casts
                .iter()
                .any(|cast| cast.cast_method == SpellCastMethod::Warp)
    }

    /// Whether a permanent left the battlefield under `player`'s control this turn.
    pub fn permanent_left_battlefield(&self, player: PlayerId) -> bool {
        self.permanents_left_battlefield
            .iter()
            .any(|permanent| permanent.controller == player)
    }

    /// Record one departure. Nested instructions can each report the same one, so an incarnation
    /// already listed is not added again.
    pub(crate) fn record_battlefield_departure(&mut self, permanent: TurnObjectFact) {
        let identity = |fact: &TurnObjectFact| (fact.object_id, fact.zone_change_generation);
        if !self
            .permanents_left_battlefield
            .iter()
            .any(|recorded| identity(recorded) == identity(&permanent))
        {
            self.permanents_left_battlefield.push(permanent);
        }
    }

    pub fn player(&self, player: PlayerId) -> PlayerTurnRecord {
        self.by_player.get(&player).copied().unwrap_or_default()
    }

    pub fn player_mut(&mut self, player: PlayerId) -> &mut PlayerTurnRecord {
        self.by_player.entry(player).or_default()
    }
}

/// Engine-owned event memory. Cleanup rolls the completed turn into `previous` and opens a fresh
/// `current` record, so turn-bound conditions share one lifecycle instead of adding ad hoc fields.
#[derive(serde::Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnHistory {
    pub current: TurnRecord,
    pub previous: TurnRecord,
}

impl TurnHistory {
    pub fn finish_turn(&mut self) {
        self.previous = std::mem::take(&mut self.current);
    }
}

/// One resolved Chain Veil permission. The same permission is independently usable for each
/// planeswalker incarnation, and belongs to its beneficiary even if the source leaves.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChainVeilPermission {
    pub(crate) id: u64,
    pub(crate) player: PlayerId,
    pub(crate) used_walkers: Vec<(ObjectId, u64)>,
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct GameState {
    pub seed: u64,
    /// CR 103.4: every player's life total as the game began.
    pub starting_life: i32,
    /// Seat-private shortcut preferences; reconstructed from accepted automation commands.
    pub(crate) automation: BTreeMap<PlayerId, crate::engine::automation::Policy>,
    pub players: Vec<PlayerState>,
    pub objects: HashMap<ObjectId, GameObject>,
    /// Optional facts for exact departed or phased-out incarnations.
    /// Narrow updates preserve qualities captured at different points of departure processing.
    pub last_known_information: LastKnownInformation,
    /// Monotonic per-object generation incremented on every zone change. ObjectIds remain stable
    /// for relay compatibility, while this generation preserves CR 400.7 identity semantics for
    /// effects that resolve after a source leaves and returns.
    pub zone_change_generation: HashMap<ObjectId, u64>,
    /// The latest committed move per physical object, used to construct privacy-safe events.
    pub(crate) move_disclosure_receipts: HashMap<ObjectId, MoveDisclosureReceipt>,
    /// Last CR 704.6d/903.9a commander zone-change generation offered to its owner. A declined
    /// choice consumes only that generation; a later zone change creates a new opportunity.
    pub commander_sba_checked_generations: HashMap<ObjectId, u64>,
    /// CR 613.11: battlefield-entry timestamps for game-rule effects such as maximum hand size.
    /// The zone-change funnel replaces the timestamp on re-entry and removes it on departure.
    pub(crate) battlefield_entry_timestamps: HashMap<ObjectId, u64>,
    /// Monotonic order for battlefield entries and face-up changes that affect game rules.
    pub(crate) next_game_rule_timestamp: u64,
    /// Live, generation-bound spell-entry facts; self-entry triggers retain a separate snapshot.
    pub(crate) spell_entry_facts: HashMap<ObjectId, SpellEntryFact>,
    /// The cast receipt of the spell that became each permanent incarnation, keyed by object then
    /// zone-change generation (CR 601.2b, 601.2h, 607.2i). Bargain, kicker, gift and offspring
    /// conditions and converge amounts on the permanent read it. The incarnation key never
    /// changes meaning, so a self-entry trigger still reads its permanent's cast after it leaves
    /// (CR 603.4).
    pub(crate) entered_spell_cast_receipts:
        HashMap<ObjectId, BTreeMap<u64, EnteredSpellCastReceipt>>,
    /// Incremented whenever a battlefield permanent changes face/status in place.
    pub face_change_generation: HashMap<ObjectId, u64>,
    /// Public CR 709.5 designations for battlefield Rooms. Absence means the object is not a
    /// Room permanent; the zone-change funnel removes entries on departure under CR 400.7.
    pub room_states: HashMap<ObjectId, RoomState>,
    /// CR 716.2: noncopiable Class-level designations, bound to the current object generation.
    /// Absence means level 1; the zone-change funnel clears the designation on departure.
    pub class_levels: HashMap<ObjectId, ClassLevelDesignation>,
    /// Noncopiable status designations (suspected, solved), each bound to the battlefield
    /// incarnation that gained it. The zone-change funnel removes an object's entry on departure
    /// (CR 400.7); `engine::designations` owns every read and transition.
    pub(crate) permanent_designations: BTreeMap<
        ObjectId,
        BTreeMap<tricerules_card_model::PermanentDesignation, DesignationRecord>,
    >,
    /// CR 722.3: a prepared permanent keeps its designation while its linked exile copy is retired.
    /// The active copy is a separate exact exile incarnation and may therefore be absent while the
    /// source remains prepared.
    pub prepared_permanents: BTreeMap<ObjectId, PreparedPermanentDesignation>,
    /// Every noncard copy of a card that exists as an object (CR 707.12), in exile or as the spell
    /// it was cast as, with what created it. It outlives neither: see CR 704.5e.
    pub card_copies: BTreeMap<ObjectId, CardCopyOrigin>,
    /// "Once each turn" casting permissions used this turn, whoever used them.
    pub(crate) once_each_turn_uses: BTreeSet<OnceEachTurnUse>,
    /// Permanents that entered together and made one grouped trigger, in event order. Groups are
    /// only appended, so every trigger, copy and parked choice can keep its index.
    pub(crate) trigger_object_groups: Vec<Vec<TriggerObjectRef>>,
    /// Receipts of the actions that created reflexive abilities reading them (CR 603.12). They
    /// are only appended, so every such ability and its copies keep their index.
    pub(crate) performed_actions: Vec<ProgramValue>,
    /// Event-time spell choices for delayed copy triggers, keyed by the trigger's unique id.
    pub captured_spell_copies: BTreeMap<ObjectId, StackItem>,
    /// Internal CR 702.88 grant foundation, keyed by the exact committed cast occurrence.
    /// Keeping it in engine state makes diagnostic snapshots reflect active grants; stack-item
    /// copy snapshots do not include this separate state set.
    pub(crate) rebound_spell_grants: BTreeSet<(ObjectId, Option<u64>)>,
    /// Spells that are exiled if they would be put into a graveyard from the stack, keyed by the
    /// card and its exact stack incarnation. Resolving, being countered and having no legal
    /// target all count; a copy never inherits the mark. It ends as the card leaves the stack.
    pub(crate) exiled_instead_of_graveyard_spells: BTreeSet<(ObjectId, u64)>,
    /// Extra entry counters for spells still on the stack, in the order they were given. A copy
    /// of a spell isn't the spell that was cast and never takes them.
    pub(crate) spell_entry_counter_grants: Vec<SpellEntryCounterGrant>,
    /// Actual holder of each committed physical cast that began in a hand, keyed by its exact
    /// stack incarnation. Copies and spell snapshots do not carry this noncopiable provenance.
    #[serde(serialize_with = "serialize_hand_cast_holders_as_ordered_pairs")]
    pub(crate) hand_cast_holders: BTreeMap<(ObjectId, Option<u64>), PlayerId>,
    /// One-shot Rebound opportunities captured at stack exit; the matching controller's actual
    /// upkeep consumes them.
    pub(crate) scheduled_rebounds: Vec<ScheduledRebound>,
    /// One receipt for each activation-observing trigger, keyed by the trigger's virtual id.
    pub(crate) captured_activated_abilities: BTreeMap<ObjectId, CapturedActivatedAbility>,
    /// CR 406.6 / 607.2a source-incarnation links to exact objects exiled by the paired ability.
    pub(crate) linked_exile_records: BTreeMap<LinkedExileKey, Vec<LinkedExiledObject>>,
    /// Life that zone-change replacements already applied by committed moves still owe
    /// ("exile it instead and you gain 2 life"), with replacements of the gain itself applied.
    /// Gained with that event set, before its triggers.
    pub(crate) pending_replacement_life_gains: Vec<(PlayerId, u32)>,
    /// CR 616.1 order choices for the running command. Inert, and so not state, between commands.
    #[serde(skip)]
    pub(crate) replacement_order: crate::engine::replacement_order::ReplacementOrder,
    /// A single resolving linked-play occurrence remains open across nested cast/entry choices.
    pub(crate) pending_linked_exile_play: Option<Box<PendingLinkedExilePlay>>,
    /// CR 702.75a: players who may privately look at each exact face-down Hideaway exile.
    /// Permission is independent of the linked ability's authority to play or cast the card.
    pub(crate) hideaway_look_permissions:
        BTreeMap<(LinkedExileKey, ObjectId, u64), BTreeSet<PlayerId>>,
    /// CR 607.2d linked as-enters choices of every quality, in entry order. They are not
    /// copiable values and never enter copy snapshots.
    pub(crate) linked_choices: Vec<LinkedChoiceRecord>,
    /// Generation-bound temporary copy effects. Only their copiable-value baseline is restored;
    /// expiry metadata is never part of another object's copy snapshot.
    pub(crate) active_temporary_copies: Vec<ActiveTemporaryCopy>,
    /// CR 310.11a: public protector chosen for each battlefield Siege. The zone-change funnel
    /// removes this mapping so a returned Battle must choose again.
    pub battle_protectors: HashMap<ObjectId, PlayerId>,
    pub stack: Vec<StackItem>,
    pub stack_presentations: HashMap<ObjectId, StackPresentation>,
    /// Index into players for who holds priority
    pub priority_idx: usize,
    pub active_player_idx: usize,
    /// Individual extra turns in newest-first order. Each entry represents one actual turn.
    pub(crate) extra_turn_queue: Vec<PlayerId>,
    /// The normal seat whose turn follows the current extra-turn chain, if any.
    pub(crate) normal_turn_resume_player: Option<PlayerId>,
    /// CR 500.8 additional phases created during the current turn.
    pub(crate) phase_schedule: PhaseSchedule,
    /// CR 725.1: an effect ended the turn while this stack object was resolving. Set by the
    /// instruction and consumed once that resolution has completed.
    pub(crate) turn_ending: Option<TurnEnding>,
    pub turn_step: TurnStep,
    pub turn: u32,
    /// Monotonic across every player's turn; unlike `turn`, this never repeats across seats.
    pub turn_instance: u64,
    pub next_object_id: ObjectId,
    pub command_index: u64,
    /// Deterministic opaque identity for the next engine-owned CR 601 casting transaction.
    pub next_spell_cast_transaction_id: u64,
    /// Caster-private, serializable portion of the one in-progress spell proposal. The locked
    /// debit plan remains engine-internal; this state is enough for diagnostics and LegalActions.
    pub pending_spell_cast: Option<PendingSpellCastState>,
    /// Monotonic transaction identity for a payment-bearing declare-attackers action.
    pub next_attack_declaration_transaction_id: u64,
    /// Public procedure and payer-private payment projection for the pending attack declaration.
    pub pending_attack_declaration: Option<tricerules_proto::ruled::v1::PendingAttackDeclaration>,
    pub next_ability_activation_transaction_id: u64,
    /// Public procedure plus server-owned recipient offers. LegalActions projects each seat.
    pub pending_ability_activation: Option<tricerules_proto::ruled::v1::PendingAbilityActivation>,
    /// Consecutive priority passes; reset when a spell/ability is added to stack
    pub passes_since_stack_change: u32,
    /// Combat priority is owed only after losses, departures, SBAs and trigger choices settle.
    pub(crate) combat_damage_priority_pending: bool,
    /// Number of lands played this turn from any legal zone; compared against max (1 + extras).
    pub lands_played_this_turn: u32,
    /// Successful limited activations in the current turn, keyed to full object and ability
    /// identity. Control changes do not affect the key (CR 602.5b).
    pub activation_uses_this_turn: HashMap<ActivationUseKey, u32>,
    /// Resolved as-though permissions, expiring at the next cleanup step.
    pub(crate) chain_veil_permissions: Vec<ChainVeilPermission>,
    pub(crate) next_chain_veil_permission_id: u64,
    /// Successful once-per-object activations. Old-generation entries are inert after a zone
    /// change and remain deterministic replay evidence for the lifetime of the game.
    pub activation_uses_per_object: HashMap<PersistentActivationUseKey, u32>,
    pub(crate) activated_ability_slots: BTreeMap<ObjectId, ActivatedAbilitySlotLedger>,
    /// Persistent "triggers only once" usage. Generation-aware keys make leave-and-return a
    /// fresh object without copying or resetting usage on control changes or turn boundaries.
    #[serde(serialize_with = "crate::diagnostic_json::serialize_set")]
    pub triggered_once: HashSet<TriggerUseKey>,
    /// Printed trigger caps for the current actual turn instance, independent of active seat.
    /// Including the instance also makes direct deterministic turn-boundary fixtures safe.
    pub trigger_uses_this_turn: HashMap<(u64, TriggerUseKey), u32>,
    /// CR 603.2h: the "Do this only once each turn" actions each player has taken this turn. The
    /// player is part of the key because the rule asks about the source's current controller.
    #[serde(serialize_with = "crate::diagnostic_json::serialize_set")]
    pub(crate) once_each_turn_actions: HashSet<(PlayerId, TriggerUseKey)>,
    /// The modes chosen so far for each ability that says "choose one that hasn't been chosen".
    /// A mode counts as soon as it is chosen, whatever becomes of the ability.
    pub modes_chosen: HashMap<ModeMemoryKey, BTreeSet<ModeId>>,
    pub next_trigger_grant_id: u64,
    /// Internal committed tap instruction identity; shared by simultaneous transitions only.
    pub next_tap_action_id: u64,
    pub active_exile_play_permissions: Vec<ActiveExilePlayPermission>,
    /// CR 400.7k: only discard references may follow a declined madness card from exile.
    /// The next unrelated move clears the link; ordinary targets keep their original generation.
    pub(crate) discard_reference_successors: BTreeMap<(ObjectId, u64), u64>,
    pub next_exile_play_permission_group_id: u64,
    /// CR 611.2a: keywords given to exact graveyard cards until end of turn. An entry whose card
    /// has changed zones is inert (CR 400.7); cleanup removes every entry (CR 514.2).
    pub graveyard_keyword_grants: Vec<ActiveGraveyardKeywordGrant>,
    pub turn_history: TurnHistory,
    /// An instruction made a player lose the game. The player leaves as soon as that spell or
    /// ability is finished, before state-based actions and priority (CR 104.3e, 800.4a).
    pub(crate) instructed_loss: bool,
    /// Active combat, if in declare/damage
    pub combat: Option<CombatState>,
    /// The authoritative terminal result, including a draw with no winning player.
    pub outcome: Option<GameOutcome>,
    /// CR 514.1: active player who must discard during their cleanup step, if any.
    pub cleanup_discard_player: Option<PlayerId>,
    /// CR 514.3: a trigger occurred during cleanup, so players receive priority and another
    /// cleanup step follows once the stack is empty and everyone passes.
    pub cleanup_priority_active: bool,
    /// Whether an SBA was performed during the current cleanup step (CR 514.3a), including when
    /// no trigger remains to put on the stack.
    pub(crate) cleanup_sba_performed: bool,
    /// Pre-game flow; `None` once the duel has started (upkeep of turn 1).
    pub opening: Option<OpeningSequence>,
    /// Seat index of the player who takes the first turn (CR 103.8: only they skip their first draw step).
    pub starting_player_idx: usize,
    /// Triggered abilities that have fired and are awaiting target selection before going on the
    /// stack (CR 603.3d). Queue supports simultaneous triggers (CR 603.3b APNAP ordering);
    /// processed front-to-back, one target choice at a time.
    pub pending_triggers: VecDeque<PendingTrigger>,
    /// Triggered abilities collected from simultaneous events but not yet put on the stack. A queue
    /// of *groups* because several events can fire while one command is applied (a resolution and
    /// the SBA cascade it causes); CR 603.3b applies per event, so each group is ordered
    /// independently. Drained by `flush_staged_triggers` at the two points where the engine is
    /// between actions.
    pub staged_trigger_groups: VecDeque<StagedTriggerGroup>,
    /// Original Millennium Calendar state-trigger abilities by stack-object id. The entry stays
    /// live after the engine pops an ability for resolution and through any parked continuation;
    /// it is removed only when that original leaves the stack or finishes resolving. Copies do
    /// not acquire an entry and therefore do not suppress a new original trigger.
    pub(crate) millennium_calendar_state_trigger_stack_keys: BTreeMap<ObjectId, TriggerUseKey>,
    /// Generation-bound one-shot event observers. Both delayed triggers and paired one-shot
    /// effects use this closed dispatcher so object identity and event matching cannot drift.
    pub active_event_observers: Vec<ActiveEventObserver>,
    /// Battlefield incarnations that entered after being cast for their Warp cost. The public
    /// annotation is generation-bound so blink, bounce, and recast create an ordinary permanent.
    #[serde(serialize_with = "crate::diagnostic_json::serialize_set")]
    pub(crate) warped_permanent_incarnations: HashSet<(ObjectId, u64)>,
    /// Cards their warp ability exiled, by incarnation in exile ("a warped creature card").
    #[serde(serialize_with = "crate::diagnostic_json::serialize_set")]
    pub(crate) warped_exile_incarnations: HashSet<(ObjectId, u64)>,
    /// Exact multi-object contexts keyed by the delayed trigger's primary observed object.
    /// Mobilize keeps its whole token cohort here without making ubiquitous TriggerContext
    /// values heap-owning or reconstructing identity from card names.
    pub observed_object_cohorts: HashMap<(ObjectId, u64), Vec<TriggerObjectRef>>,
    /// Rules-only exact hand incarnations, keyed by the resolving activation occurrence.
    pub(crate) memory_jar_cohorts: BTreeMap<ObjectId, MemoryJarCohort>,
    /// Immediate observer work discovered by low-level state transitions. The engine drains this
    /// before the next resolving instruction or priority boundary.
    pub(crate) pending_immediate_observer_actions: Vec<ImmediateObserverAction>,
    pub(crate) pending_observer_return_batch: Option<PendingObserverReturnBatch>,
    /// The outstanding CR 603.3b ordering prompt, or `None`. At most one at a time; while set it
    /// blocks every command but `SubmitTriggerOrder`.
    pub pending_trigger_order: Option<PendingTriggerOrder>,
    /// A rules resolution paused mid-way awaiting a player choice (CR 608), or `None`.
    /// At most one at a time; while set it blocks priority (like a [`PendingTrigger`]) until the
    /// deciding player submits their choice. See [`PendingResolution`].
    pub pending_resolution: Option<PendingResolution>,
    /// The resolving Program (by stack item) and the player whose library it has searched and not
    /// yet shuffled. Further searches before that shuffle are part of the same search (CR 701.23h).
    pub(crate) unshuffled_program_search: Option<(ObjectId, PlayerId)>,
    /// Pre-cleanup control information for each departed targeted player, retained for later
    /// instructions that resolve after their control effects have ended (CR 800.4i).
    pub(crate) departed_targeted_player_control_cohorts:
        HashMap<PlayerId, TargetedPlayerControlCohort>,
    /// Next nonzero prompt ID for each chooser. Monotonic and per player for deterministic replay.
    #[serde(skip_serializing)]
    pub(crate) next_resolution_prompt_id: BTreeMap<PlayerId, u64>,
    /// Damage or battlefield-entry processing parked behind a public CR 616 ordering choice. The
    /// parallel `pending_resolution` owns the generic prompt/continuation metadata.
    pub(crate) pending_replacement_event:
        Option<crate::engine::replacement::PendingReplacementEvent>,
    /// (active drawer, draw-step occurrence, successful draws in this occurrence).
    pub(crate) draw_step_progress: Option<(PlayerId, u64, u32)>,
    /// Active continuous effects (CR 611/613). Effects are pushed here at resolution and drained
    /// at cleanup or when their source leaves the battlefield. P/T and other characteristics are
    /// recomputed from base + this list on demand — `GameObject.power/toughness` always hold the
    /// printed base value and are never mutated by effects.
    pub continuous_effects: Vec<ContinuousEffect>,
    /// Stack spells whose characteristic-changing mana-spending effects carry to the permanent
    /// they become under CR 400.7a. Cleared at the spell's next zone change.
    pub spell_effects_carry_to_permanent: HashSet<ObjectId>,
    pub static_emblems: Vec<StaticEmblemInstance>,
    /// CR 502.3 / 611.2a rules-changing effects that suppress one permanent's next controller
    /// untap. The generation is part of identity because relay-compatible ObjectIds survive zone
    /// changes (CR 400.7). A set intentionally coalesces repeated applications: every identical
    /// "next untap step" restriction expires during the same applicable step.
    #[serde(serialize_with = "crate::diagnostic_json::serialize_set")]
    pub skip_next_untap: HashSet<(ObjectId, u64)>,
    /// Active CR 615 prevention effects. Healing Salve and Fog are both represented here so every
    /// producer enters one event pipeline and finite effects have stable opaque identities.
    pub damage_prevention_effects: Vec<ActiveDamagePrevention>,
    /// Active CR 614 replacements that double or raise damage, kept separate from CR 615 prevention.
    pub damage_modifications: Vec<ActiveDamageModification>,
    pub next_damage_modification_id: u32,
    /// Active CR 615.12 prohibitions, deliberately separate from prevention effects.
    pub damage_prevention_prohibitions: Vec<DamagePreventionProhibition>,
    pub next_damage_prevention_effect_id: u32,
    /// Damage prevented so far by each shield a delayed ability counts, keyed by the shield's
    /// effect id. It outlives the shield: Sacred Boon's is used up or expires before its counters
    /// are placed.
    pub(crate) prevented_damage_tallies: BTreeMap<u32, u32>,
    /// Active "if this permanent would die this turn, exile it instead" replacements.
    pub death_replacement_effects: Vec<ActiveDeathReplacement>,
    /// Opaque ids exposed by replacement-order prompts. Separate from effect identities so stale
    /// submissions cannot name a newly-applicable effect after recomputation.
    pub next_replacement_application_id: u32,
    /// Session-stable restriction groups, including presentation and source-bound origin.
    /// Ordinary restrictions are interned; source-bound activations receive distinct groups.
    pub mana_restriction_groups: ManaRestrictionGroups,
    /// Mana abilities the priority player has activated this priority window that are still
    /// inconsequential and may be rewound by `UndoManaAbility` (CR 605 float courtesy). Newest
    /// last. Cleared by any consequential action (see [`UndoableManaAbility`]); empty whenever no
    /// fresh float is undoable.
    pub undoable_mana_abilities: Vec<UndoableManaAbility>,
    /// Permanents that *became untapped* (CR 701.20) during the command currently being applied.
    /// An edge log, not rules state: [`crate::engine::set_tapped`] appends here only when it
    /// actually flips a permanent from tapped to untapped, and `apply_command` drains it into the
    /// response batch's `PermanentsUntapped` event. Nothing in the rules ever reads it, so it is
    /// deliberately excluded from snapshots — a reconnecting client learns tap state from the
    /// zone view instead.
    pub untapped_this_command: Vec<ObjectId>,
}

/// Source-departure last-known attachment identity, captured before a simultaneous zone-change
/// instruction commits any of its moves.
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AttachedObjectLki {
    pub(crate) object_id: ObjectId,
    pub(crate) zone_change_generation: u64,
    pub(crate) owner: PlayerId,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct PendingSpellCastState {
    pub transaction_id: u64,
    pub caster: PlayerId,
    pub reserved_object_id: ObjectId,
    pub announcement: tricerules_proto::ruled::v1::SpellCastAnnouncement,
    pub locked_total_cost: String,
    pub original_zone: Zone,
    pub original_holder: PlayerId,
    pub original_position: usize,
    pub original_zone_change_generation: u64,
    pub original_zone_change_generation_present: bool,
    pub resolution_time_offer: bool,
}

impl GameState {
    /// Count `amount` as prevented by `shield`, if a delayed ability reads that shield.
    pub(crate) fn tally_prevented_damage(&mut self, shield: u32, amount: u32) {
        if let Some(prevented) = self.prevented_damage_tallies.get_mut(&shield) {
            *prevented = prevented.saturating_add(amount);
        }
    }

    /// The current Class level for a battlefield object. An absent or stale designation is level
    /// 1, including for a permanent that has just become a copy of a Class.
    pub fn class_level(&self, object_id: ObjectId) -> u32 {
        let Some(object) = self
            .objects
            .get(&object_id)
            .filter(|object| object.zone == Zone::Battlefield)
        else {
            return 1;
        };
        let generation = self
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        self.class_levels
            .get(&object_id)
            .filter(|designation| {
                designation.zone_change_generation == generation && object.zone == Zone::Battlefield
            })
            .map_or(1, |designation| designation.level)
    }

    /// Whether this exact battlefield object incarnation has solved its Case.
    pub fn is_case_solved(&self, object_id: ObjectId) -> bool {
        self.has_designation(
            object_id,
            tricerules_card_model::PermanentDesignation::Solved,
        )
    }

    pub fn is_terminal(&self) -> bool {
        self.outcome.is_some()
    }

    pub fn winner(&self) -> Option<PlayerId> {
        match self.outcome {
            Some(GameOutcome::Winner(player)) => Some(player),
            Some(GameOutcome::Draw) | None => None,
        }
    }

    /// Tokens and copies of cards are objects, but never cards (CR 108.2).
    pub(crate) fn is_card_object(&self, oid: ObjectId) -> bool {
        self.objects
            .get(&oid)
            .is_some_and(|object| !object.is_token())
            && !self.card_copies.contains_key(&oid)
    }

    /// Physical library order excludes noncard objects awaiting normal SBAs (CR 108.2/111.7).
    pub(crate) fn library_card_objects(
        &self,
        player: PlayerId,
    ) -> impl Iterator<Item = ObjectId> + '_ {
        self.players
            .iter()
            .find(|candidate| candidate.id == player)
            .into_iter()
            .flat_map(|player| player.library.iter().copied())
            .filter(|oid| self.is_card_object(*oid))
    }

    pub(crate) fn allocate_trigger_grant_origin(&mut self) -> TriggerAbilityOrigin {
        self.allocate_resolving_grant_origin(None, None)
    }

    pub(crate) fn allocate_trigger_grant_origin_with_definition(
        &mut self,
        definition: Option<AbilityDefinitionId>,
    ) -> TriggerAbilityOrigin {
        self.allocate_resolving_grant_origin(definition, None)
    }

    /// A fresh resolving-grant occurrence. `presentation` places the granted node on the
    /// granting card when a resolving stack item creates the grant.
    pub(crate) fn allocate_resolving_grant_origin(
        &mut self,
        definition: Option<AbilityDefinitionId>,
        presentation: Option<PresentationNode>,
    ) -> TriggerAbilityOrigin {
        let origin = TriggerAbilityOrigin::ResolvingGrant {
            occurrence: self.next_trigger_grant_id,
            definition,
            presentation,
        };
        self.next_trigger_grant_id += 1;
        origin
    }

    /// Install a grant with its stable identity. Static grants supply their authored origin;
    /// each resolving grant gets a fresh occurrence, including two grants in the same command.
    pub fn add_triggered_ability_grant(&mut self, mut effect: ContinuousEffect) {
        assert!(matches!(
            effect.kind,
            ContinuousEffectKind::GrantTriggeredAbility(_)
        ));
        if effect.trigger_grant_origin.is_none() {
            effect.trigger_grant_origin = Some(self.allocate_trigger_grant_origin());
        }
        self.continuous_effects.push(effect);
    }

    /// Resolving grants need creation identity even when their definitions and timestamps match.
    /// Static producers supply the granting source incarnation and full child definition instead.
    pub fn add_activated_ability_grant(&mut self, mut effect: ContinuousEffect) {
        assert!(matches!(
            effect.kind,
            ContinuousEffectKind::GrantActivatedAbility(_)
        ));
        if effect.trigger_grant_origin.is_none() {
            effect.trigger_grant_origin = Some(self.allocate_trigger_grant_origin());
        }
        assert!(matches!(
            effect.trigger_grant_origin,
            Some(
                TriggerAbilityOrigin::StaticGrant { .. }
                    | TriggerAbilityOrigin::ResolvingGrant { .. }
            )
        ));
        self.continuous_effects.push(effect);
    }

    pub fn add_damage_prevention_shield(&mut self, recipient: ObjectId, amount: u32) {
        let id = self.next_damage_prevention_effect_id;
        self.next_damage_prevention_effect_id = id.saturating_add(1);
        self.damage_prevention_effects.push(ActiveDamagePrevention {
            id,
            static_origin: None,
            source_id: None,
            source_label: "Prevention shield".to_string(),
            source_presentation: ReplacementSourcePresentation::default(),
            scope: DamagePreventionScope::Recipient(recipient),
            damage: DamageClass::Any,
            amount: DamagePreventionAmount::Remaining(amount),
            duration: EffectDuration::UntilEndOfTurn,
            additional_effect: None,
        });
    }

    pub fn remaining_damage_prevention(&self, recipient: ObjectId) -> u32 {
        self.damage_prevention_effects
            .iter()
            .filter_map(|effect| match (&effect.scope, effect.amount) {
                (
                    &DamagePreventionScope::Recipient(target),
                    DamagePreventionAmount::Remaining(amount),
                ) if target == recipient => Some(amount),
                _ => None,
            })
            .sum()
    }

    pub fn player_idx(&self, pid: PlayerId) -> Option<usize> {
        self.players.iter().position(|p| p.id == pid)
    }

    /// Whether two players are opponents (CR 102.2-102.3).
    ///
    /// The current engine has no teams, so every distinct player is an opponent. Keep this
    /// relationship separate from player validity, seat order, and [`PlayerState::has_lost`]:
    /// callers that enumerate legal or affected players remain responsible for those concerns.
    /// When a concrete team format is implemented, team membership belongs behind this method.
    pub(crate) fn are_opponents(&self, first: PlayerId, second: PlayerId) -> bool {
        first != second
    }

    pub fn active_player_id(&self) -> PlayerId {
        self.players[self.active_player_idx].id
    }

    pub fn priority_player_id(&self) -> PlayerId {
        self.players[self.priority_idx].id
    }

    /// The outstanding player decision the engine is waiting on, if any — the single source of
    /// "what is the game blocked on".
    ///
    /// All three block the same way and for the same reason: each is a choice the rules require
    /// *before* any player receives priority, so letting another command through would build a
    /// wrong or half-finished stack. `dispatch_command` rejects everything but the matching answer
    /// (and `Concede`, CR 104.3a).
    ///
    /// Precedence matters, and all three cases are live at once during a multi-trigger ordering:
    /// a parked resolution outranks everything, because the spell that produced the triggers is
    /// still resolving (CR 603.3: they wait for the next time a player would receive priority).
    /// A parked *target* then outranks the ordering prompt: the trigger just chosen is mid-placement
    /// and CR 603.3d resolves its target before the next one is picked, so `pending_trigger_order`
    /// legitimately still holds the remaining candidates while a target is outstanding.
    pub fn blocking_choice(&self) -> Option<BlockingChoice> {
        if self.pending_resolution.is_some() {
            return Some(BlockingChoice::Resolution);
        }
        if self.pending_attack_declaration.is_some() {
            return Some(BlockingChoice::AttackDeclaration);
        }
        if self.pending_ability_activation.is_some() {
            return Some(BlockingChoice::AbilityActivation);
        }
        if !self.pending_triggers.is_empty() {
            return Some(BlockingChoice::TriggerTarget);
        }
        if self.pending_trigger_order.is_some() {
            return Some(BlockingChoice::TriggerOrder);
        }
        if self
            .combat
            .as_ref()
            .is_some_and(|combat| combat.assign_combat_damage_phase)
        {
            return Some(BlockingChoice::CombatDamage);
        }
        None
    }

    /// Seat order rotated to start at the active player (CR 101.4 APNAP). Lower rank goes on the
    /// stack first (CR 603.3b).
    ///
    /// The single source of APNAP ranking for triggers. Two call sites previously rolled their own
    /// `(controller != active) as u8` key, which is a *boolean*: with three or more seats it does
    /// not separate the nonactive players from each other, so their triggers interleaved.
    pub fn apnap_rank(&self, player: PlayerId) -> usize {
        let seats = self.players.len();
        let Some(idx) = self.player_idx(player) else {
            return seats;
        };
        (idx + seats - self.active_player_idx) % seats
    }

    pub(crate) fn dispatch_event_observers(
        &mut self,
        event: ObservedGameEvent,
    ) -> Vec<(Option<TriggerObjectRef>, DelayedTriggerPayload)> {
        let mut waiting = std::mem::take(&mut self.active_event_observers);
        let mut delayed = Vec::new();
        for mut observer in waiting.drain(..) {
            let watched = observer.watched;
            let identity_matches = |observed: TriggerObjectRef| {
                watched.is_some_and(|watched| {
                    observed.object_id == watched.object_id
                        && observed.zone_change_generation == watched.zone_change_generation
                })
            };
            let mut expired = false;
            let matched = match (&mut observer.matcher, event) {
                (
                    EventObserverMatcher::WhenWatchedObjectDiesOrIsExiled,
                    ObservedGameEvent::BattlefieldDeparture {
                        object,
                        destination,
                        was_creature,
                    },
                ) if identity_matches(object) => {
                    expired = destination != Zone::Exile
                        && !(destination == Zone::Graveyard && was_creature);
                    !expired
                }
                (
                    EventObserverMatcher::AtBeginningOfNextEndStep,
                    ObservedGameEvent::BeginningOfEndStep { .. },
                )
                | (
                    EventObserverMatcher::AtEndOfCombat,
                    ObservedGameEvent::BeginningOfEndOfCombat,
                ) => true,
                (
                    EventObserverMatcher::AtBeginningOfControllerNextEndStep { controller },
                    ObservedGameEvent::BeginningOfEndStep { active_player, .. },
                ) => active_player == *controller,
                (
                    EventObserverMatcher::AddedCombatBegins { combat },
                    ObservedGameEvent::BeginningOfCombat { added },
                ) => added == Some(*combat),
                // An added phase that never began is forgotten with its turn's schedule.
                (
                    EventObserverMatcher::AddedCombatBegins { .. },
                    ObservedGameEvent::TurnEnded { .. },
                ) => {
                    expired = true;
                    false
                }
                (
                    EventObserverMatcher::ControllerNextAttacksThisTurn { controller },
                    ObservedGameEvent::AttackersDeclared { attacking_player },
                ) => attacking_player == *controller,
                (
                    EventObserverMatcher::AtBeginningOfControllerNextTurnEndStep {
                        controller,
                        created_turn_instance,
                        target_turn_instance,
                    },
                    ObservedGameEvent::TurnBegan {
                        active_player,
                        turn_instance,
                    },
                ) if active_player == *controller
                    && turn_instance > *created_turn_instance
                    && target_turn_instance.is_none() =>
                {
                    *target_turn_instance = Some(turn_instance);
                    false
                }
                (
                    EventObserverMatcher::AtBeginningOfNextTurnUpkeep {
                        created_turn_instance,
                        target_turn_instance,
                    },
                    ObservedGameEvent::TurnBegan { turn_instance, .. },
                ) if turn_instance > *created_turn_instance && target_turn_instance.is_none() => {
                    *target_turn_instance = Some(turn_instance);
                    false
                }
                (
                    EventObserverMatcher::AtBeginningOfNextTurnUpkeep {
                        target_turn_instance: Some(target_turn_instance),
                        ..
                    },
                    ObservedGameEvent::BeginningOfUpkeep { turn_instance, .. },
                ) if turn_instance == *target_turn_instance => true,
                (
                    EventObserverMatcher::AtBeginningOfNextTurnUpkeep {
                        target_turn_instance: Some(target_turn_instance),
                        ..
                    },
                    ObservedGameEvent::TurnEnded { turn_instance, .. },
                ) if turn_instance == *target_turn_instance => {
                    expired = true;
                    false
                }
                (
                    EventObserverMatcher::AtBeginningOfControllerNextTurnEndStep {
                        controller,
                        target_turn_instance: Some(target_turn_instance),
                        ..
                    },
                    ObservedGameEvent::BeginningOfEndStep {
                        active_player,
                        turn_instance,
                    },
                ) => active_player == *controller && turn_instance == *target_turn_instance,
                (
                    EventObserverMatcher::AtBeginningOfControllerNextTurnEndStep {
                        target_turn_instance: Some(target_turn_instance),
                        ..
                    },
                    ObservedGameEvent::TurnEnded { turn_instance, .. },
                ) if turn_instance == *target_turn_instance => {
                    expired = true;
                    false
                }
                (
                    EventObserverMatcher::WhenWatchedObjectDiesThisTurn,
                    ObservedGameEvent::Dies(observed),
                )
                | (
                    EventObserverMatcher::WhenWatchedObjectLeavesBattlefield,
                    ObservedGameEvent::LeavesBattlefield(observed),
                ) => identity_matches(observed),
                (
                    EventObserverMatcher::WhenControllerLosesControlOf,
                    ObservedGameEvent::ControllerChanged {
                        object,
                        old_controller,
                        new_controller,
                    },
                ) => observer.watched.is_some_and(|watched| {
                    identity_matches(object)
                        && old_controller == watched.controller_at_event
                        && new_controller != Some(watched.controller_at_event)
                }),
                _ => false,
            };
            if expired {
                continue;
            }
            if !matched {
                self.active_event_observers.push(observer);
                continue;
            }
            match observer.payload {
                EventObserverPayload::StageDelayedTrigger(payload) => {
                    delayed.push((watched, *payload));
                }
                EventObserverPayload::ReturnExiledObject { exiled } => {
                    self.pending_immediate_observer_actions
                        .push(ImmediateObserverAction::ReturnExiledObject { exiled });
                }
            }
        }
        delayed
    }

    pub(crate) fn stage_delayed_batch(
        &mut self,
        delayed: Vec<(Option<TriggerObjectRef>, DelayedTriggerPayload)>,
    ) {
        let mut triggers = delayed
            .into_iter()
            .map(|(watched, delayed)| {
                let object_id = self.next_object_id;
                self.next_object_id += 1;
                let ability_text = delayed.ability_text();
                let ability_origin = delayed.program_definition.clone().map(|definition| {
                    self.allocate_trigger_grant_origin_with_definition(Some(definition))
                });
                StagedTrigger {
                    object_id,
                    source_permanent_id: Some(delayed.source.object_id),
                    source_owner: self
                        .objects
                        .get(&delayed.source.object_id)
                        .map(|object| object.owner)
                        .unwrap_or(delayed.controller),
                    source_face_index: delayed.source_face_index,
                    source_zone_change: delayed.source.zone_change_generation,
                    source_face_change: 0,
                    card_id: delayed.card_id,
                    card_name: delayed.card_name,
                    controller: delayed.controller,
                    ability_index: 0,
                    // Legacy delayed abilities keep no authored origin. An authored child
                    // program receives a fresh occurrence while preserving its exact definition.
                    ability_origin,
                    ability_text,
                    presentation: delayed.presentation,
                    trigger_context: TriggerContext {
                        observed_object: watched,
                        affected_player: delayed.affected_player,
                        memory_jar_cohort: delayed.memory_jar_cohort,
                        delayed_phasing_cohort: delayed.delayed_phasing_cohort,
                        ..TriggerContext::default()
                    },
                    may: delayed.ability.may,
                    ability: delayed.ability,
                }
            })
            .collect::<Vec<_>>();
        triggers.sort_by_key(|trigger| self.apnap_rank(trigger.controller));
        if !triggers.is_empty() {
            self.staged_trigger_groups
                .push_back(StagedTriggerGroup { triggers });
        }
    }

    /// Every defending player under the current duel/free-for-all combat policy (CR 506.2): each
    /// nonactive player still in the game, in APNAP order (CR 101.4). Exactly one element in 1v1.
    /// Team variants and multiplayer options choose defenders differently and must replace this
    /// policy rather than treating seat-generic ordering as complete format support.
    pub fn defending_player_ids(&self) -> Vec<PlayerId> {
        defending_player_ids_of(&self.players, self.active_player_idx)
    }

    /// Whether `player` is a defending player this turn — the "is this your call?" question, asked
    /// by every command guard that gates a blocking decision. Seat-count generic.
    pub fn is_defending_player(&self, player: PlayerId) -> bool {
        self.defending_player_ids().contains(&player)
    }

    /// Next player still in the game, scanning forward from a seat and wrapping once.
    pub fn next_in_game_player_idx(&self, from: usize) -> Option<usize> {
        if self.players.is_empty() {
            return None;
        }
        (1..=self.players.len())
            .map(|offset| (from + offset) % self.players.len())
            .find(|&idx| !self.players[idx].has_lost)
    }

    /// The defending player, but only when there is exactly one.
    ///
    /// A convenience for duel-only callers and synthetic fixtures. Multiplayer combat uses each
    /// attacker's recorded defending player instead.
    pub fn sole_defending_player_id(&self) -> Option<PlayerId> {
        let defenders = self.defending_player_ids();
        match defenders.len() {
            1 => Some(defenders[0]),
            _ => None,
        }
    }
}

/// Seat-generic body of [`GameState::defending_player_ids`], split out so multi-seat behaviour is
/// unit-testable without building a whole [`GameState`].
fn defending_player_ids_of(players: &[PlayerState], active_player_idx: usize) -> Vec<PlayerId> {
    let seats = players.len();
    (1..seats)
        .map(|offset| &players[(active_player_idx + offset) % seats])
        .filter(|p| !p.has_lost)
        .map(|p| p.id)
        .collect()
}

/// Seat-order unit tests.
///
/// These exercise three and four seats independently of the constructor's supported range.
/// Four seats remain a helper-level check until a complete four-seat scenario is added.
#[cfg(test)]
mod seat_order_tests {
    use super::*;

    fn seats(ids: &[PlayerId]) -> Vec<PlayerState> {
        ids.iter().map(|&id| PlayerState::new(id, 20)).collect()
    }

    #[test]
    fn next_unresolved_scans_forward_and_wraps() {
        assert_eq!(next_unresolved_from(&[false, false], 0), Some(0));
        assert_eq!(next_unresolved_from(&[false, false], 1), Some(1));
        // Wraps past the end back to seat 0.
        assert_eq!(next_unresolved_from(&[false, true, true], 1), Some(0));
        // Skips resolved seats in between.
        assert_eq!(next_unresolved_from(&[true, true, false, true], 1), Some(2));
        // Starting seat counts itself first.
        assert_eq!(next_unresolved_from(&[true, false, false], 1), Some(1));
    }

    #[test]
    fn next_unresolved_is_none_once_every_seat_is_done() {
        assert_eq!(next_unresolved_from(&[true, true], 0), None);
        assert_eq!(next_unresolved_from(&[true, true, true, true], 3), None);
        assert_eq!(next_unresolved_from(&[], 0), None);
    }

    #[test]
    fn defenders_are_every_other_seat_in_apnap_order() {
        let players = seats(&[5, 6, 7, 8]);
        assert_eq!(defending_player_ids_of(&players, 0), vec![6, 7, 8]);
        // Rotating the active player rotates the order, it does not just reverse it.
        assert_eq!(defending_player_ids_of(&players, 2), vec![8, 5, 6]);
        assert_eq!(defending_player_ids_of(&seats(&[5, 6]), 1), vec![5]);
    }

    #[test]
    fn defenders_exclude_players_who_have_lost() {
        let mut players = seats(&[5, 6, 7]);
        players[1].has_lost = true;
        assert_eq!(defending_player_ids_of(&players, 0), vec![7]);
        // With every opponent gone there is no defending player at all.
        players[2].has_lost = true;
        assert!(defending_player_ids_of(&players, 0).is_empty());
    }
}

#[cfg(test)]
mod event_observer_tests {
    use super::*;
    use crate::engine::GameEngine;

    fn watched() -> TriggerObjectRef {
        TriggerObjectRef {
            object_id: 161,
            zone_change_generation: 2,
            controller_at_event: 0,
        }
    }

    fn controller_next_turn_observer(created_turn_instance: u64) -> ActiveEventObserver {
        ActiveEventObserver {
            watched: Some(watched()),
            matcher: EventObserverMatcher::AtBeginningOfControllerNextTurnEndStep {
                controller: 0,
                created_turn_instance,
                target_turn_instance: None,
            },
            payload: EventObserverPayload::ReturnExiledObject { exiled: watched() },
        }
    }

    fn next_turn_upkeep_observer(created_turn_instance: u64) -> ActiveEventObserver {
        ActiveEventObserver {
            watched: None,
            matcher: EventObserverMatcher::AtBeginningOfNextTurnUpkeep {
                created_turn_instance,
                target_turn_instance: None,
            },
            payload: EventObserverPayload::ReturnExiledObject { exiled: watched() },
        }
    }

    #[test]
    fn next_turn_upkeep_observer_arms_for_first_later_turn_and_fires_at_its_upkeep() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            161_012,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new");
        engine
            .state
            .active_event_observers
            .push(next_turn_upkeep_observer(7));

        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::BeginningOfUpkeep {
                active_player: 0,
                turn_instance: 7,
            });
        assert!(matches!(
            engine.state.active_event_observers[0].matcher,
            EventObserverMatcher::AtBeginningOfNextTurnUpkeep {
                target_turn_instance: None,
                ..
            }
        ));

        // A fully skipped would-be turn has no TurnBegan event; the first actual later turn is
        // the next turn for this delayed trigger.
        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::TurnBegan {
                active_player: 1,
                turn_instance: 9,
            });
        assert!(matches!(
            engine.state.active_event_observers[0].matcher,
            EventObserverMatcher::AtBeginningOfNextTurnUpkeep {
                target_turn_instance: Some(9),
                ..
            }
        ));

        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::BeginningOfUpkeep {
                active_player: 1,
                turn_instance: 9,
            });
        assert!(engine.state.active_event_observers.is_empty());
        assert_eq!(engine.state.pending_immediate_observer_actions.len(), 1);
    }

    #[test]
    fn next_turn_upkeep_observer_expires_when_armed_turn_ends_without_upkeep() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            161_013,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new");
        engine
            .state
            .active_event_observers
            .push(next_turn_upkeep_observer(11));
        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::TurnBegan {
                active_player: 1,
                turn_instance: 12,
            });
        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::TurnEnded {
                active_player: 1,
                turn_instance: 12,
            });
        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::BeginningOfUpkeep {
                active_player: 0,
                turn_instance: 13,
            });

        assert!(engine.state.active_event_observers.is_empty());
        assert!(engine.state.pending_immediate_observer_actions.is_empty());
    }

    #[test]
    fn controller_next_turn_observer_arms_on_the_next_actual_turn() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            161_010,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new");
        engine
            .state
            .active_event_observers
            .push(controller_next_turn_observer(7));

        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::TurnBegan {
                active_player: 1,
                turn_instance: 8,
            });
        assert!(matches!(
            engine.state.active_event_observers[0].matcher,
            EventObserverMatcher::AtBeginningOfControllerNextTurnEndStep {
                target_turn_instance: None,
                ..
            }
        ));

        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::TurnBegan {
                active_player: 0,
                turn_instance: 9,
            });
        assert!(matches!(
            engine.state.active_event_observers[0].matcher,
            EventObserverMatcher::AtBeginningOfControllerNextTurnEndStep {
                target_turn_instance: Some(9),
                ..
            }
        ));
        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::BeginningOfEndStep {
                active_player: 0,
                turn_instance: 9,
            });
        assert!(engine.state.active_event_observers.is_empty());
        assert_eq!(engine.state.pending_immediate_observer_actions.len(), 1);
    }

    #[test]
    fn controller_next_turn_observer_expires_if_its_armed_turn_has_no_end_step() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            161_011,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new");
        engine
            .state
            .active_event_observers
            .push(controller_next_turn_observer(12));
        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::TurnBegan {
                active_player: 0,
                turn_instance: 13,
            });
        engine
            .state
            .dispatch_event_observers(ObservedGameEvent::TurnEnded {
                active_player: 0,
                turn_instance: 13,
            });

        assert!(engine.state.active_event_observers.is_empty());
        assert!(engine.state.pending_immediate_observer_actions.is_empty());
    }
}
