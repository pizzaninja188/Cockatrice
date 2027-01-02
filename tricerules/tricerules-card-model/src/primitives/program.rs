//! Finite, typed resolution programs for cards whose ordered actions need explicit results.
//!
//! Programs reuse the ordinary effect vocabulary for leaf actions. Their compiler gives results
//! stable slots and requires every branch to declare the values it yields to its parent.
//! The initial runner is deliberately narrower than that vocabulary: target groups bind only the
//! finite authored role signatures compiled below, while the remaining supported instructions
//! are controller-scoped spell/ability sequences. Ordinary instruction amounts, private
//! hand-choice counts and counter payments included, share one live rule
//! (`validate_program_live_amount`): a fixed literal or a public quantity read as the instruction
//! resolves. Draw also admits explicitly bound non-identifying counts from a Program discard
//! result. Live battlefield creature-count, battlefield aggregate, and graveyard aggregate
//! conditions share one validated admission path across `If`, `Choose`, and conditional search
//! predicates. `If` also admits the global `Void` predicate and, on ability programs, a recursive
//! source-owned condition family built from bounded `SourceCounterCount` and
//! `SourceTotalCounterCount`, exact live `ObjectMatches(Source, AnyPermanent)`, and nonempty
//! `AllOf`/`AnyOf` composition. The ability-only
//! source family does not extend to spell Programs or conditional-search predicates. `Choose`
//! separately checks branch applicability before selection, including whether a free draw can
//! start under the current draw limit; conditional-search predicates remain narrower than `If`.
//! Permanent choices cannot use event-bound filters or cross-object constraints.
//! Widening these rules needs a separately typed context/result contract.

use super::{
    is_private_affected_player_discard_profile, Amount, AttachedTokenHosts, CardResultAction,
    CardResultFilter, CardResultSource, CardSearchZone, CardTypeFilter, CastCostGroupDef,
    CastCostReceiptCondition, ChooseCardSource, CohortPartitionSelection, ConditionObjectRef,
    CountExpression, CreatureScopeController, CreatureScopeFilter, EffectContext, EffectSubject,
    GameCondition, GraveyardDestination, LibraryBottomOrder, LifeAmount, ObjectCharacteristic,
    ObjectFilter, PermanentChoiceConstraint, PlayerRecipient, ProgramBoundResultAggregation,
    QuantityTerm, RelativePlayerSet, ResolutionBranchRequirement, ResolutionCost,
    ResolvingEffectDuration, SearchDestination, SearchSelectionBounds, SearchSelectionConstraint,
    SearchZoneSelection, SpellEffectKind, TargetGroupSchema, TargetKind, TargetSchema,
    TargetingDef, TokenCopySource, ZoneCardFilter,
};
use crate::{
    choice_fallback, AbilityId, AbilityLinkId, ChoiceId, ChoicePresentation, ModeId, ProgramOwnerId,
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardProgram {
    pub body: AuthoredBlock,
    /// Stable instruction-to-group role references for this exact program owner.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_bindings: Vec<ProgramTargetReference>,
    /// Owner-local source names for one target group and filter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_aliases: Vec<ProgramTargetAlias>,
}

/// One CardProgram-local target group and its reusable source filter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramTargetAlias {
    pub name: String,
    pub group_index: u32,
    pub filter: ObjectFilter,
}

/// The finite target roles that authored resolution programs may bind to target groups.
///
/// These names are authoring coordinates; each accepted operation maps its one semantic role to
/// an existing `TargetRole` during compilation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProgramTargetRole {
    Target,
    Spell,
    Source,
    Subject,
    StackAbility,
}

/// Stable source reference from a target group to one authored program instruction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramTargetReference {
    pub instruction_id: String,
    pub role: ProgramTargetRole,
    pub target_group_index: u32,
}

/// Selects the target coordinates owned by a compiled program.
///
/// A mode-local projection uses its stable `ModeId` inside the exact parent carried by
/// `CompiledProgram::owner`; it never refers to the stack-wide flattened mode or target index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgramTargetProjection {
    OwnerLocal,
    ModeLocal { mode_id: ModeId },
}

/// Event-time values a compiled ability program requires from its captured trigger context.
///
/// This is a producer/consumer contract: registry admission proves that the trigger can supply
/// each value, and the engine checks the captured value before instruction zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ProgramRequiredInput {
    TriggerAffectedPlayer,
    TriggerObservedObject,
    /// Exact object reference captured by the structurally admitted delayed observer. Unlike an
    /// observed-object snapshot, this reference may be stale or absent from its former zone when
    /// the delayed ability resolves; only the captured identity must have been supplied.
    CapturedTriggerObjectRef,
    /// Exact event object consumed by the guarded linked-Exile TriggerObject leaf. This remains
    /// distinct from the ETB token-copy snapshot and the delayed exact-reference contract above.
    TriggerLinkedExileObject,
    /// Exact spell or ability reference that chose a permanent carrying a Ward ability. The
    /// captured identity remains present even when that stack object has since left the stack.
    TriggerTargetingStackObject,
    /// Exact activated-ability occurrence observed by the owning nonmana activation trigger.
    TriggerActivatedStackObject,
    /// The battlefield incarnation a dies or leaves-the-battlefield trigger observed, whose
    /// current or last-known characteristics an amount reads (`ConditionObjectRef::TriggerObject`).
    TriggerBattlefieldObject,
    /// A permanent the trigger observed entering or leaving the battlefield, acted on through
    /// its current incarnation or last-known controller (Warden of the Grove's "it endures X").
    TriggerPermanentObject,
    /// The group of permanents a grouped entry trigger observed, among which a choice is made
    /// (Frantic Scapegoat's "one of the other creatures").
    TriggerObjectGroup,
}

impl ProgramOwnerId {
    pub fn effect_context(&self) -> EffectContext {
        match self {
            Self::Face(_) | Self::FaceMode { .. } => EffectContext::Spell,
            Self::Ability(_) | Self::AbilityMode { .. } => EffectContext::Ability,
        }
    }

    pub fn target_projection(&self) -> ProgramTargetProjection {
        match self {
            Self::Face(_) | Self::Ability(_) => ProgramTargetProjection::OwnerLocal,
            Self::FaceMode { mode_id, .. } | Self::AbilityMode { mode_id, .. } => {
                ProgramTargetProjection::ModeLocal {
                    mode_id: mode_id.clone(),
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthoredBlock {
    #[serde(default)]
    pub steps: Vec<Instruction>,
    #[serde(default)]
    pub yields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instruction {
    pub id: String,
    #[serde(default)]
    pub bind: Vec<String>,
    #[serde(default)]
    pub input: Option<String>,
    pub kind: InstructionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstructionKind {
    ImportCastPayment,
    Perform(Box<EffectOp>),
    If {
        condition: Box<GameCondition>,
        yes: AuthoredBlock,
        no: AuthoredBlock,
    },
    IfResult {
        condition: ProgramResultCondition,
        yes: AuthoredBlock,
        no: AuthoredBlock,
    },
    DrawCountChoice {
        choice: ChoiceId,
        chooser: PlayerRecipient,
        #[serde(default)]
        presentation: ChoicePresentation,
        who: PlayerRecipient,
        alternatives: Vec<DrawCountChoiceAlternative>,
    },
    Choose {
        choice: ChoiceId,
        chooser: PlayerRecipient,
        optional: bool,
        branches: Vec<AuthoredChooseBranch>,
        otherwise: AuthoredBlock,
    },
    /// CR 701.63a: `subject` endures `amount`. Its controller (last-known if it has left) puts
    /// that many +1/+1 counters on it or creates one N/N white Spirit creature token. Counters
    /// are offered only while the permanent can receive them (the rulings' forced Spirit), and
    /// endure 0 does nothing (CR 701.63b). The instruction id is also its choice id. It compiles
    /// to the ordinary `Choose` node, so delegation, replay and prompts stay shared.
    Endure {
        #[serde(default)]
        subject: EnduringPermanent,
        amount: Amount,
    },
}

/// The permanent an `Endure` instruction names. Fortress Kin-Guard and Anafenza endure
/// themselves; Warden of the Grove makes the creature whose entry it observed endure.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnduringPermanent {
    #[default]
    Source,
    TriggerObject,
}

impl EnduringPermanent {
    pub fn subject(self) -> EffectSubject {
        match self {
            Self::Source => EffectSubject::Source,
            Self::TriggerObject => EffectSubject::TriggerObject,
        }
    }

    /// CR 701.63a: the enduring permanent's controller chooses and creates the Spirit.
    pub fn controller(self) -> PlayerRecipient {
        match self {
            Self::Source => PlayerRecipient::SourceController,
            Self::TriggerObject => PlayerRecipient::TriggerObjectController,
        }
    }

    /// The two exact alternatives of one endure action, in offered order: the counters, then
    /// the Spirit. Compilation, presentation and registry walkers all read this one shape.
    pub fn alternatives(self, amount: &Amount) -> [SpellEffectKind; 2] {
        [
            SpellEffectKind::PutCounters {
                counter: super::CounterKind::PlusOnePlusOne,
                count: amount.clone(),
                subject: self.subject(),
            },
            SpellEffectKind::CreateTokens {
                token: super::ENDURE_SPIRIT_TOKEN_ID.to_string(),
                count: Amount::Fixed(1),
                who: self.controller(),
                tapped: false,
                sacrifice_timing: None,
                power_toughness: Some(amount.clone()),
            },
        ]
    }
}

/// Branch ids of the compiled endure choice, matching [`EnduringPermanent::alternatives`].
pub const ENDURE_COUNTERS_BRANCH: &str = "counters";
pub const ENDURE_SPIRIT_BRANCH: &str = "spirit";

/// One ordered finite draw-count option in an authored `DrawCountChoice` shorthand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrawCountChoiceAlternative {
    pub branch_id: ChoiceId,
    pub count: u32,
}

/// One player-selected branch in an authored `Choose` control-flow node. Its body is a scoped
/// program block, not an adapter around the legacy flat effect list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthoredChooseBranch {
    pub branch_id: ChoiceId,
    #[serde(default)]
    pub presentation: ChoicePresentation,
    pub cost: ResolutionCost,
    #[serde(default)]
    pub requirement: ResolutionBranchRequirement,
    pub body: AuthoredBlock,
}

/// Internal finite condition form shared by authored and compiled instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramCondition {
    Game(GameCondition),
    Result(ProgramResultCondition),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ProgramResultCondition {
    CardResultCount {
        result: String,
        #[serde(default)]
        card_type: Option<CardTypeFilter>,
        #[serde(default)]
        min: Option<u32>,
        #[serde(default)]
        max: Option<u32>,
    },
    DiscardCount {
        result: String,
        players: RelativePlayerSet,
        #[serde(default)]
        card_type: Option<CardTypeFilter>,
        #[serde(default)]
        min: Option<u32>,
        #[serde(default)]
        max: Option<u32>,
    },
    DiscardOutcome {
        result: String,
        outcome: DiscardResultOutcome,
    },
    CounterPayment {
        result: String,
        outcome: CounterPaymentOutcome,
    },
    CounteredAbilitySourceMatches {
        result: String,
    },
    /// How many permanents an earlier instruction published. After "you may suspect one of the
    /// other creatures", `min: 1` is "if you do".
    PermanentCount {
        result: String,
        #[serde(default)]
        min: Option<u32>,
        #[serde(default)]
        max: Option<u32>,
    },
    /// The size of any typed `Count` result. `min: 1` over a damage step's excess is "if excess
    /// damage was dealt this way" (Vikya, Scorching Stalwart; Torch the Witness).
    Count {
        result: String,
        #[serde(default)]
        min: Option<u32>,
        #[serde(default)]
        max: Option<u32>,
    },
}

/// The semantic outcome of one typed discard operation. Empty selection is a decline only for an
/// optional exact discard; lack of enough eligible cards is a separate unpayable result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiscardResultOutcome {
    Performed,
    ChosenToPay,
    Declined,
    Unpayable,
}

/// The payment state for a fixed-cost soft-counter instruction. `ForcedUnpaid` records that an
/// already-offered payer left the game before answering; `NotOffered` records a completed
/// instruction that found no current captured stack target, including when an earlier instruction
/// removed it, or a skipped target group while another legal group keeps the program resolving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CounterPaymentOutcome {
    NotOffered,
    Declined,
    Paid,
    ForcedUnpaid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompiledProgramCondition {
    Game(GameCondition),
    Result(CompiledProgramResultCondition),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompiledProgramResultCondition {
    CardResultCount {
        result: ResultSlotId,
        card_type: Option<CardTypeFilter>,
        min: Option<u32>,
        max: Option<u32>,
    },
    DiscardCount {
        result: ResultSlotId,
        players: RelativePlayerSet,
        card_type: Option<CardTypeFilter>,
        min: Option<u32>,
        max: Option<u32>,
    },
    DiscardOutcome {
        result: ResultSlotId,
        outcome: DiscardResultOutcome,
    },
    CounterPayment {
        result: ResultSlotId,
        outcome: CounterPaymentOutcome,
    },
    CounteredAbilitySourceMatches {
        result: ResultSlotId,
    },
    PermanentCount {
        result: ResultSlotId,
        min: Option<u32>,
        max: Option<u32>,
    },
    Count {
        result: ResultSlotId,
        min: Option<u32>,
        max: Option<u32>,
    },
}

/// Program leaves deliberately share the ordinary effect schema. The compiler below admits only
/// its finite supported subset, while registry validation rejects program-only leaves in lists.
pub type EffectOp = SpellEffectKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ResultSlotId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cardinality {
    pub min: u32,
    pub max: Option<u32>,
}

/// Producer meaning attached to a shared scalar count slot. Specialized consumers may require a
/// specific meaning; generic scalar consumers accept any resolved Count value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CountResultKind {
    RevealedPrefix,
    JoinForcesManaPaid,
    TappedPermanents,
    /// Damage dealt beyond lethal damage, loyalty or defense (CR 120.10): Archaic's Agony exiles
    /// that many cards and Hell to Pay creates that many Treasures.
    ExcessDamage,
    /// The part of [`Self::ExcessDamage`] dealt to permanents that were creatures as the damage was
    /// dealt: "if excess damage was dealt to a creature this way" (Vikya, Scorching Stalwart).
    ExcessDamageToCreatures,
    /// Permanents whose controller one `PlayerGainsControl` changed.
    PermanentsGained,
    /// Cards one surveil put on top of the library (CR 701.25a): "for each card you put on top of
    /// your library" (Starving Revenant). Only how many is public, so the result holds no cards.
    SurveilledCardsKeptOnTop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResultType {
    CounterPaymentOutcome,
    /// Optional controller captured from one exact legal stack spell target.
    TargetedSpellController,
    /// Optional generation-bound source permanent from a successfully countered ability.
    CounteredAbilitySource {
        cardinality: Cardinality,
    },
    /// Optional exact-generation receipt from one authored counter placement on Source.
    /// A completed empty result is distinct from an unwritten output slot.
    CounterPlacementReceipt {
        counter: super::CounterKind,
        object: super::ConditionObjectRef,
        cardinality: Cardinality,
    },
    DrawReceipt {
        who: PlayerRecipient,
        cardinality: Cardinality,
    },
    DiscardResult {
        who: PlayerRecipient,
        cardinality: Cardinality,
        optional_payment: bool,
    },
    PermanentSelection {
        chooser: PlayerRecipient,
        filter: Box<ObjectFilter>,
        cardinality: Cardinality,
    },
    /// Exact-generation permanent receipts from one Program Proliferate instruction. This
    /// sealed origin cannot be authored or widened to an arbitrary permanent set.
    ProliferatedPermanentCohort {
        cardinality: Cardinality,
    },
    /// Exact-generation subset chosen from a preceding Program Proliferate receipt cohort.
    /// Only this typed subset may be consumed by Program PhaseOut.
    ProliferatedPermanentSelection {
        cardinality: Cardinality,
    },
    /// Exact face-down permanent committed by one Manifest Dread instruction. `None` is a
    /// completed empty result; the typed slot remains distinct from an unwritten output.
    ManifestedPermanent {
        cardinality: Cardinality,
    },
    /// Exact post-move object from a singleton-target Exile, carried to its delayed observer.
    ExiledObject {
        cardinality: Cardinality,
    },
    /// Every permanent one `ExilePermanents` instruction exiled, as the exact exiled object.
    ExiledCohort,
    HandSelection {
        cardinality: Cardinality,
        ordered: bool,
    },
    CardResultCohort {
        action: CardResultAction,
        who: PlayerRecipient,
        cardinality: Cardinality,
    },
    /// Exact linked-exile choice facts from one named producer/link pair. The selected card's
    /// owner is carried by its runtime cohort entry, so this origin intentionally has no
    /// `PlayerRecipient`.
    LinkedExileCardResultCohort {
        producer_ability_id: crate::AbilityId,
        linked_exile_id: crate::AbilityLinkId,
        cardinality: Cardinality,
    },
    /// Exact new linked-exile TriggerObject member from Mimic Vat's `imprint` occurrence.
    /// `None` is a meaningful attempted-exile receipt: the paired return instruction still runs.
    TriggerObjectLinkedExileReceipt {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
        cardinality: Cardinality,
    },
    /// Card-action facts tied to the producer's exact target-group binding, such as chosen
    /// Destroy or targeted-player Discard. Runtime values reuse CardResultCohort.
    TargetCardResultCohort {
        action: CardResultAction,
        cardinality: Cardinality,
        target_group_index: u32,
    },
    /// Exact card objects used to pay the owning spell's one admitted mandatory discard cost.
    /// The payment payer is intentionally not represented as an effect recipient.
    CastPaymentCohort {
        action: CardResultAction,
        cardinality: Cardinality,
    },
    FoundLibraryCohort,
    RevealedLibraryCohort,
    /// Empty library or the exact revealed library object and captured mana value.
    RevealedCardReceipt,
    Count(CountResultKind),
    CardPartition,
    /// Exact replacement-expanded TriggerObject token cohort from one admitted copy effect.
    TokenCopyBatch,
    /// Exact replacement-expanded ordinary token cohort from a typed `CreateTokens` instruction.
    /// Empty completion is a recorded result, distinct from an unwritten slot.
    CreatedTokenBatch {
        cardinality: Cardinality,
    },
    /// Exact generations of the battlefield permanents one damage instruction actually dealt
    /// nonzero damage to, after replacement and prevention (CR 120.3, 615). Players dealt damage
    /// are not members. A completed empty receipt is distinct from an unwritten slot.
    DamagedPermanents,
    /// What each player asked by one per-player instruction did, for a following "each player who
    /// does", "who didn't" or "who can't". `discarded_cards` marks a `Discard`, whose outcomes also
    /// tell which cards each player discarded. With `repeated`, a player has one entry for each
    /// time the action was asked of or done by them, so only an instruction that acts "for each"
    /// entry may read it.
    PlayerOutcomes {
        discarded_cards: bool,
        repeated: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledSlot {
    pub id: ResultSlotId,
    pub name: String,
    pub result_type: ResultType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledBlock {
    pub steps: Vec<CompiledInstruction>,
    pub yields: Vec<ResultSlotId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledInstruction {
    /// Stable pre-order address assigned once by the compiler across the entire conditional tree.
    #[serde(default)]
    pub instruction_address: u32,
    pub id: String,
    pub outputs: Vec<ResultSlotId>,
    pub input: Option<ResultSlotId>,
    pub kind: CompiledInstructionKind,
}

/// Owner-local target role binding compiled from the owner's validated TargetingDef.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramTargetBinding {
    pub instruction_address: u32,
    pub target_group_index: u32,
    pub role_index: u32,
}

/// Non-targeting target-group input consumed by a program instruction, such as resolving the
/// controller of a selected target group. The group itself is still declared by `TargetingDef`;
/// this input does not add a target role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramGroupInput {
    pub instruction_address: u32,
    pub group_index: u32,
}

#[derive(Clone, Copy)]
struct ExilePowerSumInput {
    input: Option<ResultSlotId>,
    unfiltered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompiledInstructionKind {
    ImportCastPayment,
    Perform(Box<EffectOp>),
    If {
        condition: Box<CompiledProgramCondition>,
        yes: CompiledBlock,
        no: CompiledBlock,
    },
    Choose {
        choice: ChoiceId,
        chooser: PlayerRecipient,
        optional: bool,
        departure_policy: ChooseDeparturePolicy,
        branches: Vec<CompiledChooseBranch>,
        otherwise: CompiledBlock,
    },
}

/// Compiled CR 800.4 departure behavior for one parked Program choice. Ordinary choices retain
/// the existing delegate flow; supported optional action-cost choices fall through unpaid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChooseDeparturePolicy {
    DelegateNonCostChoice,
    OptionalCostFallsThrough,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledChooseBranch {
    pub branch_id: ChoiceId,
    pub presentation: ChoicePresentation,
    pub cost: ResolutionCost,
    pub requirement: CompiledChooseRequirement,
    pub body: CompiledBlock,
}

impl CompiledChooseBranch {
    /// Render the same public fallback wording used by the existing resolution-branch contract.
    /// Branch and instruction IDs remain internal selectors for program control flow.
    pub fn fallback_label(&self) -> String {
        match &self.cost {
            ResolutionCost::None if self.body.steps.is_empty() => "Continue".into(),
            ResolutionCost::None => {
                let effects = self
                    .body
                    .steps
                    .iter()
                    .map(|instruction| match &instruction.kind {
                        CompiledInstructionKind::Perform(effect) => Some((**effect).clone()),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>();
                effects
                    .as_deref()
                    .and_then(super::presentation::branch_label)
                    .unwrap_or_else(|| choice_fallback("Choice", &self.branch_id))
            }
            cost => cost
                .payment_label()
                .unwrap_or_else(|| choice_fallback("Choice", &self.branch_id)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompiledChooseRequirement {
    Always,
    GameCondition(GameCondition),
    CastCostReceipt(CastCostReceiptCondition),
    /// `subject` can receive counters at this resolution point and `count` resolves to at
    /// least one, so the counter placement would put a counter on it.
    CanReceiveCounters {
        subject: EffectSubject,
        count: Amount,
    },
    /// `amount` resolves to at least one at this resolution point. Endure 0 offers neither
    /// alternative (CR 701.63b).
    AmountIsPositive(Amount),
    /// The event-captured TriggerObject remains a legal linked-Exile subject under the existing
    /// object-generation and zone rules.
    TriggerObjectCanBeLinkedExiled,
    /// The branch starts by changing the source's face, and that change can happen now.
    SourceFaceCanChange(super::FaceChangeAction),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledProgram {
    pub owner: ProgramOwnerId,
    pub context: EffectContext,
    pub target_projection: ProgramTargetProjection,
    #[serde(default)]
    pub required_inputs: Vec<ProgramRequiredInput>,
    #[serde(default)]
    pub target_bindings: Vec<ProgramTargetBinding>,
    /// Non-targeting target-group operands keyed to their compiled instruction address.
    #[serde(default)]
    pub group_inputs: Vec<ProgramGroupInput>,
    pub body: CompiledBlock,
    pub slots: Vec<CompiledSlot>,
}

impl InstructionKind {
    /// The authored blocks nested directly inside this instruction.
    pub(super) fn child_blocks(&self) -> Vec<&AuthoredBlock> {
        match self {
            Self::If { yes, no, .. } | Self::IfResult { yes, no, .. } => vec![yes, no],
            Self::Choose {
                branches,
                otherwise,
                ..
            } => std::iter::once(otherwise)
                .chain(branches.iter().map(|branch| &branch.body))
                .collect(),
            Self::Perform(_)
            | Self::Endure { .. }
            | Self::ImportCastPayment
            | Self::DrawCountChoice { .. } => Vec::new(),
        }
    }
}

impl CardProgram {
    /// Whether this spell's own text exiles it as it resolves ("Exile Step Between Worlds").
    /// The compiler keeps that instruction out of nested blocks, so the answer is unconditional.
    pub fn exiles_resolving_spell(&self) -> bool {
        self.body.steps.iter().any(is_resolving_spell_exile)
    }
}

fn is_resolving_spell_exile(instruction: &Instruction) -> bool {
    matches!(&instruction.kind, InstructionKind::Perform(effect)
        if **effect == SpellEffectKind::ExileResolvingSpell)
}

fn validate_no_nested_resolving_spell_exile(block: &AuthoredBlock) -> Result<(), String> {
    for child in block.steps.iter().flat_map(|step| step.kind.child_blocks()) {
        if child.steps.iter().any(is_resolving_spell_exile) {
            return Err("ExileResolvingSpell must be a top-level program instruction".into());
        }
        validate_no_nested_resolving_spell_exile(child)?;
    }
    Ok(())
}

fn validate_block_capability_frames(block: &AuthoredBlock) -> Result<(), String> {
    for instruction in &block.steps {
        match &instruction.kind {
            InstructionKind::Perform(effect) => effect.validate_capability_frame("CardProgram")?,
            InstructionKind::Endure { subject, amount } => {
                for alternative in subject.alternatives(amount) {
                    alternative.validate_capability_frame("CardProgram")?;
                }
            }
            kind => {
                for child in kind.child_blocks() {
                    validate_block_capability_frames(child)?;
                }
            }
        }
    }
    Ok(())
}

struct Compiler<'a> {
    owner: ProgramOwnerId,
    context: EffectContext,
    targeting: Option<&'a TargetingDef>,
    target_references: Vec<ProgramTargetReference>,
    cast_payment_profile: Option<ProgramCastPaymentProfile>,
    cast_cost_options: HashMap<ChoiceId, HashSet<ChoiceId>>,
    slots: Vec<CompiledSlot>,
    /// Typed search-result slots, kept compiler-local so consumers can prove the exact producer
    /// while preserving lexical slot scope across nested blocks.
    search_result_slots: HashSet<ResultSlotId>,
    instruction_ids: HashSet<String>,
    choice_ids: HashSet<ChoiceId>,
    required_inputs: std::collections::BTreeSet<ProgramRequiredInput>,
    allow_trigger_object_linked_exile: bool,
    allow_linked_exile_receipt: bool,
    /// Whether the block being compiled runs only after its controller paid {X}.
    pays_x: bool,
    next_instruction_address: u32,
}

/// The only cast-payment import profile currently compiled for an authored Program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProgramCastPaymentProfile {
    MandatorySingleDiscard,
}

impl CompiledProgram {
    pub fn compile(
        owner: ProgramOwnerId,
        context: EffectContext,
        program: &CardProgram,
    ) -> Result<Self, String> {
        Self::compile_with_targeting(owner, context, program, None)
    }

    /// Compile one authored program against its program-owned target-group declaration.
    pub fn compile_with_targeting(
        owner: ProgramOwnerId,
        context: EffectContext,
        program: &CardProgram,
        targeting: Option<&TargetingDef>,
    ) -> Result<Self, String> {
        Self::compile_with_targeting_and_cast_cost_groups(owner, context, program, targeting, &[])
    }

    /// Compile one exact program owner with the cast-cost identities available to that owner.
    /// Face modes share their parent face's cast-cost groups, but never borrow a sibling face's
    /// receipt namespace. Ability programs pass their source face's groups and reject spell-only
    /// receipt predicates below.
    pub(crate) fn compile_with_targeting_and_cast_cost_groups(
        owner: ProgramOwnerId,
        context: EffectContext,
        program: &CardProgram,
        targeting: Option<&TargetingDef>,
        cast_cost_groups: &[CastCostGroupDef],
    ) -> Result<Self, String> {
        Self::compile_with_targeting_cast_cost_groups_and_payment_profile(
            owner,
            context,
            program,
            targeting,
            cast_cost_groups,
            None,
        )
    }

    /// Compile an exact face owner with one closed, face-validated cast-payment import profile.
    pub(crate) fn compile_with_targeting_cast_cost_groups_and_payment_profile(
        owner: ProgramOwnerId,
        context: EffectContext,
        program: &CardProgram,
        targeting: Option<&TargetingDef>,
        cast_cost_groups: &[CastCostGroupDef],
        cast_payment_profile: Option<ProgramCastPaymentProfile>,
    ) -> Result<Self, String> {
        validate_block_capability_frames(&program.body)?;
        validate_no_nested_resolving_spell_exile(&program.body)?;
        let source_program = normalize_authored_program(program, targeting)?;
        let source_program = source_program.as_ref();
        let mut compiled = Self::compile_internal(
            owner,
            context,
            source_program,
            targeting,
            cast_cost_groups,
            cast_payment_profile,
        )?;
        if context == EffectContext::Spell
            && targeting.is_some_and(TargetingDef::requires_opponent_choice)
        {
            return Err("opponent target choices require a supported activated ability".into());
        }
        if let Some(targeting) = targeting {
            for reference in &source_program.target_bindings {
                if reference.target_group_index as usize >= targeting.groups.len() {
                    return Err("program target binding references an unknown target group".into());
                }
                let (instruction_address, effect) =
                    find_instruction_by_id(&compiled.body, &reference.instruction_id).ok_or_else(
                        || {
                            format!(
                                "target binding references unknown program instruction '{}'",
                                reference.instruction_id
                            )
                        },
                    )?;
                let role_index =
                    authored_target_role_index(effect, reference.role).ok_or_else(|| {
                        format!(
                            "program instruction '{}' does not expose target role {:?}",
                            reference.instruction_id, reference.role
                        )
                    })?;
                compiled.target_bindings.push(ProgramTargetBinding {
                    instruction_address,
                    target_group_index: reference.target_group_index,
                    role_index: u32::try_from(role_index)
                        .map_err(|_| "target role index exceeds u32".to_string())?,
                });
            }
        } else if !source_program.target_bindings.is_empty() {
            return Err("program target binding requires an authored target group".into());
        }
        validate_targeted_player_damage_pairs(&compiled)?;
        let schema = TargetSchema::compile_program(&compiled, targeting)?;
        validate_spell_target_damage_history_profile(&compiled, &schema, targeting)?;
        let (group_inputs, exile_power_sums) = compile_group_inputs(&compiled, context, &schema)?;
        validate_target_card_result_groups(&compiled, &schema, &exile_power_sums)?;
        compiled.group_inputs = group_inputs;
        Ok(compiled)
    }

    fn compile_internal(
        owner: ProgramOwnerId,
        context: EffectContext,
        program: &CardProgram,
        targeting: Option<&TargetingDef>,
        cast_cost_groups: &[CastCostGroupDef],
        cast_payment_profile: Option<ProgramCastPaymentProfile>,
    ) -> Result<Self, String> {
        if owner.effect_context() != context {
            return Err("program owner does not match the supplied effect context".into());
        }
        if program.body.steps.is_empty() {
            return Err("program body must contain at least one instruction".into());
        }
        let target_projection = owner.target_projection();
        let mut compiler = Compiler {
            owner: owner.clone(),
            context,
            targeting,
            target_references: program.target_bindings.clone(),
            cast_payment_profile,
            cast_cost_options: cast_cost_groups
                .iter()
                .map(|group| {
                    (
                        group.group_id.clone(),
                        group
                            .options
                            .iter()
                            .map(|option| option.option_id().clone())
                            .collect(),
                    )
                })
                .collect(),
            slots: Vec::new(),
            search_result_slots: HashSet::new(),
            instruction_ids: HashSet::new(),
            choice_ids: HashSet::new(),
            required_inputs: std::collections::BTreeSet::new(),
            allow_trigger_object_linked_exile: false,
            allow_linked_exile_receipt: false,
            pays_x: false,
            next_instruction_address: 0,
        };
        let (body, _) = compiler.compile_block(&program.body, &HashMap::new())?;
        Ok(Self {
            owner,
            context,
            target_projection,
            required_inputs: compiler.required_inputs.into_iter().collect(),
            target_bindings: Vec::new(),
            group_inputs: Vec::new(),
            body,
            slots: compiler.slots,
        })
    }

    pub fn slot(&self, id: ResultSlotId) -> Option<&CompiledSlot> {
        self.slots.get(id.0 as usize)
    }
}

struct ProgramSourceLowering<'a> {
    aliases: HashMap<&'a str, &'a ProgramTargetAlias>,
    effect_uses: HashSet<String>,
    bindings: Vec<ProgramTargetReference>,
}

/// Normalize source conveniences for this exact Program owner before compilation. The recursive
/// block walk deliberately stops at nested delayed-Program owners; registry compilation normalizes
/// those children separately with their own context and inputs.
fn normalize_authored_program<'a>(
    program: &'a CardProgram,
    targeting: Option<&TargetingDef>,
) -> Result<Cow<'a, CardProgram>, String> {
    if program.target_aliases.is_empty()
        && !authored_block_contains_draw_count_choice(&program.body)
    {
        return Ok(Cow::Borrowed(program));
    }

    let mut aliases = HashMap::new();
    let mut alias_groups = HashSet::new();
    if !program.target_aliases.is_empty() {
        let targeting = targeting
            .ok_or_else(|| "program target aliases require an authored target group".to_string())?;
        for alias in &program.target_aliases {
            if alias.name.trim().is_empty() || alias.name.contains(char::is_whitespace) {
                return Err(
                    "program target alias names must be nonempty and contain no whitespace".into(),
                );
            }
            if aliases.insert(alias.name.as_str(), alias).is_some() {
                return Err(format!("duplicate program target alias '{}'", alias.name));
            }
            if !alias_groups.insert(alias.group_index) {
                return Err("program target aliases must use distinct target groups".into());
            }
            let group = targeting
                .groups
                .get(alias.group_index as usize)
                .ok_or_else(|| {
                    format!(
                        "program target alias '{}' references an unknown target group",
                        alias.name
                    )
                })?;
            if group.max != 1 || group.min > 1 {
                return Err(format!(
                    "program target alias '{}' requires a target group with bounds 0..1 or 1..1",
                    alias.name
                ));
            }
        }
    }
    let mut lowered = program.clone();
    let mut state = ProgramSourceLowering {
        aliases,
        effect_uses: HashSet::new(),
        bindings: Vec::new(),
    };
    normalize_program_block(&mut lowered.body, &mut state)?;
    for alias in program.target_aliases.iter() {
        if !state.effect_uses.contains(&alias.name) {
            return Err(format!(
                "program target alias '{}' must bind at least one supported effect target",
                alias.name
            ));
        }
    }
    for generated in &state.bindings {
        if program
            .target_bindings
            .iter()
            .any(|existing| existing.instruction_id == generated.instruction_id)
        {
            return Err(format!(
                "program instruction '{}' cannot combine an explicit target binding with a target alias",
                generated.instruction_id
            ));
        }
    }
    lowered.target_bindings.extend(state.bindings);
    Ok(Cow::Owned(lowered))
}

fn authored_block_contains_draw_count_choice(block: &AuthoredBlock) -> bool {
    block
        .steps
        .iter()
        .any(|instruction| match &instruction.kind {
            InstructionKind::DrawCountChoice { .. } => true,
            InstructionKind::If { yes, no, .. } | InstructionKind::IfResult { yes, no, .. } => {
                authored_block_contains_draw_count_choice(yes)
                    || authored_block_contains_draw_count_choice(no)
            }
            InstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                branches
                    .iter()
                    .any(|branch| authored_block_contains_draw_count_choice(&branch.body))
                    || authored_block_contains_draw_count_choice(otherwise)
            }
            _ => false,
        })
}

fn normalize_program_block(
    block: &mut AuthoredBlock,
    state: &mut ProgramSourceLowering<'_>,
) -> Result<(), String> {
    for instruction in &mut block.steps {
        match &mut instruction.kind {
            InstructionKind::Perform(effect) => {
                if !state.aliases.is_empty() {
                    let mut uses = Vec::new();
                    lower_alias_effect(effect, state, &mut uses)?;
                    if uses.len() > 1 {
                        return Err(format!(
                            "program instruction '{}' has ambiguous target alias roles",
                            instruction.id
                        ));
                    }
                    if let Some(alias_name) = uses.pop() {
                        let alias = state
                            .aliases
                            .get(alias_name.as_str())
                            .expect("lowered alias came from the validated table");
                        let roles = [
                            ProgramTargetRole::Target,
                            ProgramTargetRole::Spell,
                            ProgramTargetRole::Source,
                            ProgramTargetRole::Subject,
                            ProgramTargetRole::StackAbility,
                        ]
                        .into_iter()
                        .filter(|role| authored_target_role_index(effect, *role).is_some())
                        .collect::<Vec<_>>();
                        if roles.len() != 1 {
                            return Err(format!(
                                "program instruction '{}' does not expose one unambiguous target role for alias '{}'",
                                instruction.id, alias_name
                            ));
                        }
                        state.bindings.push(ProgramTargetReference {
                            instruction_id: instruction.id.clone(),
                            role: roles[0],
                            target_group_index: alias.group_index,
                        });
                    }
                }
            }
            InstructionKind::If { condition, yes, no } => {
                if !state.aliases.is_empty() {
                    lower_alias_condition(condition, state)?;
                }
                normalize_program_block(yes, state)?;
                normalize_program_block(no, state)?;
            }
            InstructionKind::IfResult { yes, no, .. } => {
                normalize_program_block(yes, state)?;
                normalize_program_block(no, state)?;
            }
            InstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    if !state.aliases.is_empty() {
                        if let ResolutionBranchRequirement::GameCondition(condition) =
                            &mut branch.requirement
                        {
                            lower_alias_condition(condition, state)?;
                        }
                    }
                    normalize_program_block(&mut branch.body, state)?;
                }
                normalize_program_block(otherwise, state)?;
            }
            InstructionKind::DrawCountChoice {
                choice,
                chooser,
                presentation,
                who,
                alternatives,
            } => {
                if instruction.input.is_some() || !instruction.bind.is_empty() {
                    return Err(format!(
                        "DrawCountChoice instruction '{}' cannot consume or bind Program results",
                        instruction.id
                    ));
                }
                let branches =
                    expand_draw_count_choice(&instruction.id, presentation, *who, alternatives)?;
                instruction.kind = InstructionKind::Choose {
                    choice: choice.clone(),
                    chooser: *chooser,
                    optional: false,
                    branches,
                    otherwise: AuthoredBlock {
                        steps: Vec::new(),
                        yields: Vec::new(),
                    },
                };
            }
            InstructionKind::ImportCastPayment | InstructionKind::Endure { .. } => {}
        }
    }
    Ok(())
}

fn expand_draw_count_choice(
    instruction_id: &str,
    presentation: &ChoicePresentation,
    who: PlayerRecipient,
    alternatives: &[DrawCountChoiceAlternative],
) -> Result<Vec<AuthoredChooseBranch>, String> {
    if alternatives.is_empty() {
        return Err(format!(
            "DrawCountChoice instruction '{instruction_id}' requires at least the zero-draw alternative"
        ));
    }

    let mut branches = Vec::with_capacity(alternatives.len());
    for (index, alternative) in alternatives.iter().enumerate() {
        let expected_count = u32::try_from(index)
            .map_err(|_| "DrawCountChoice alternative count exceeds u32".to_string())?;
        if alternative.count != expected_count {
            return Err(format!(
                "DrawCountChoice instruction '{instruction_id}' alternatives must be contiguous from zero; expected count {expected_count}, found {}",
                alternative.count
            ));
        }
        let child_id = alternative.branch_id.as_str().to_owned();
        branches.push(AuthoredChooseBranch {
            branch_id: alternative.branch_id.clone(),
            presentation: presentation.clone(),
            cost: ResolutionCost::None,
            requirement: ResolutionBranchRequirement::Always,
            body: AuthoredBlock {
                steps: vec![Instruction {
                    id: child_id,
                    bind: Vec::new(),
                    input: None,
                    kind: InstructionKind::Perform(Box::new(SpellEffectKind::Draw {
                        who,
                        count: Amount::Fixed(alternative.count),
                    })),
                }],
                yields: Vec::new(),
            },
        });
    }
    Ok(branches)
}

fn lower_alias_condition(
    condition: &mut GameCondition,
    state: &mut ProgramSourceLowering<'_>,
) -> Result<(), String> {
    match condition {
        GameCondition::AllOf(branches) | GameCondition::AnyOf(branches) => {
            for branch in branches {
                lower_alias_condition(branch, state)?;
            }
        }
        GameCondition::ObjectWasDealtDamageThisTurn { object }
        | GameCondition::ObjectAttackedOrBlockedThisCombat { object }
        | GameCondition::ObjectTapped { object, .. }
        | GameCondition::ObjectInCombat { object, .. }
        | GameCondition::ObjectMatches { object, .. }
        | GameCondition::ObjectControlledBy { object, .. } => {
            lower_alias_condition_object(object, state)?;
        }
        GameCondition::Quantity { count, .. } => {
            for object in count.object_refs_mut() {
                lower_alias_condition_object(object, state)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn lower_alias_condition_object(
    object: &mut ConditionObjectRef,
    state: &mut ProgramSourceLowering<'_>,
) -> Result<(), String> {
    let ConditionObjectRef::TargetAlias(name) = object else {
        return Ok(());
    };
    let alias = state
        .aliases
        .get(name.as_str())
        .ok_or_else(|| format!("unknown program target alias '{name}'"))?;
    *object = ConditionObjectRef::ChosenTarget {
        group_index: alias.group_index,
        target_index: 0,
    };
    Ok(())
}

fn lower_alias_subject(
    subject: &mut EffectSubject,
    state: &mut ProgramSourceLowering,
    uses: &mut Vec<String>,
) -> Result<(), String> {
    let EffectSubject::TargetAlias(name) = subject else {
        return Ok(());
    };
    let alias = state
        .aliases
        .get(name.as_str())
        .ok_or_else(|| format!("unknown program target alias '{name}'"))?;
    uses.push(name.clone());
    state.effect_uses.insert(name.clone());
    *subject = EffectSubject::Chosen(Box::new(alias.filter.clone()));
    Ok(())
}

fn lower_alias_effect(
    effect: &mut SpellEffectKind,
    state: &mut ProgramSourceLowering,
    uses: &mut Vec<String>,
) -> Result<(), String> {
    match effect {
        SpellEffectKind::Tap { subject }
        | SpellEffectKind::Untap { subject }
        | SpellEffectKind::SetSuspected { subject, .. }
        | SpellEffectKind::PutCounters { subject, .. }
        | SpellEffectKind::DoubleCounters { subject, .. }
        | SpellEffectKind::PumpTarget { subject, .. }
        | SpellEffectKind::CreateAttachedTokens {
            attached_to: AttachedTokenHosts::Subject(subject),
            ..
        }
        | SpellEffectKind::ReturnToOwnersHand { subject }
        | SpellEffectKind::PutInOwnersLibrary { subject, .. }
        | SpellEffectKind::Destroy { subject }
        | SpellEffectKind::Exile {
            subject,
            linked_exile_id: None,
        } => lower_alias_subject(subject, state, uses)?,
        SpellEffectKind::AttachEquipment { creature, .. } => {
            lower_alias_subject(creature, state, uses)?;
        }
        SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { subjects } => {
            for subject in subjects {
                lower_alias_subject(subject, state, uses)?;
            }
        }
        SpellEffectKind::ChoosePermanents { constraints, .. } => {
            for constraint in constraints {
                if let PermanentChoiceConstraint::EquipmentAttachableTo { recipient } = constraint {
                    lower_alias_condition_object(recipient, state)?;
                }
            }
        }
        SpellEffectKind::Conditional { condition, effect } => {
            lower_alias_condition(condition, state)?;
            lower_alias_effect(effect, state, uses)?;
        }
        SpellEffectKind::WinGameIf { condition } => lower_alias_condition(condition, state)?,
        SpellEffectKind::ConditionalCastCost { effect, .. } => {
            lower_alias_effect(effect, state, uses)?;
        }
        _ => {}
    }
    Ok(())
}

fn spell_destroy_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
) -> Result<u32, String> {
    let reference = single_instruction_target_binding(
        instruction_id,
        references,
        ProgramTargetRole::Subject,
        "spell_program Destroy",
    )?;
    Ok(reference.target_group_index)
}

fn spell_hand_discard_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
) -> Result<u32, String> {
    let reference = single_instruction_target_binding(
        instruction_id,
        references,
        ProgramTargetRole::Target,
        "spell_program ChooseHandCards",
    )?;
    Ok(reference.target_group_index)
}

fn chosen_single_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
    targeting: Option<&TargetingDef>,
    role: ProgramTargetRole,
    operation: &str,
) -> Result<(u32, u32), String> {
    chosen_target_group(
        instruction_id,
        references,
        targeting,
        role,
        operation,
        false,
    )
}

fn chosen_optional_single_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
    targeting: Option<&TargetingDef>,
    role: ProgramTargetRole,
    operation: &str,
) -> Result<(u32, u32), String> {
    chosen_target_group(instruction_id, references, targeting, role, operation, true)
}

fn chosen_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
    targeting: Option<&TargetingDef>,
    role: ProgramTargetRole,
    operation: &str,
    allow_optional: bool,
) -> Result<(u32, u32), String> {
    let reference = single_instruction_target_binding(instruction_id, references, role, operation)?;
    let targeting =
        targeting.ok_or_else(|| format!("{operation} requires an authored target group"))?;
    let group = targeting
        .groups
        .get(reference.target_group_index as usize)
        .ok_or_else(|| "program target binding references an unknown target group".to_string())?;
    if group.max != 1 || group.min > 1 || (!allow_optional && group.min != 1) {
        return Err(format!(
            "{operation} requires one {} single-target group",
            if allow_optional {
                "optional or required"
            } else {
                "required"
            }
        ));
    }
    Ok((reference.target_group_index, group.max))
}

fn targeted_opponent_singleton_choice_group(effect: &SpellEffectKind) -> Option<u32> {
    let SpellEffectKind::ChoosePermanents {
        chooser:
            PlayerRecipient::TargetedPlayer {
                group_index,
                kind: TargetKind::OpponentPlayer,
            },
        filter,
        min: 1,
        max: 1,
        constraints,
    } = effect
    else {
        return None;
    };
    // "A permanent they control", or a kind of one (Azula, Cunning Usurper's nontoken creature).
    let their_permanents = filter.controller == super::TargetController::You
        && filter.any_of.is_none()
        && filter.excluded_objects.is_empty();
    (their_permanents && constraints.is_empty()).then_some(*group_index)
}

/// The group that targets the opponent who chooses a [`SpellEffectKind::ChooseCard`] card.
fn targeted_opponent_card_choice_group(effect: &SpellEffectKind) -> Option<u32> {
    match effect {
        SpellEffectKind::ChooseCard {
            chooser:
                PlayerRecipient::TargetedPlayer {
                    group_index,
                    kind: TargetKind::OpponentPlayer,
                },
            ..
        } => Some(*group_index),
        _ => None,
    }
}

fn targeted_opponent_nonland_shuffle_group(effect: &SpellEffectKind) -> Option<u32> {
    match effect {
        SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries {
            players:
                RelativePlayerSet::TargetedPlayer {
                    group_index,
                    kind: TargetKind::OpponentPlayer,
                },
        } => Some(*group_index),
        _ => None,
    }
}

fn single_source_chosen_shuffle_filter(subjects: &[EffectSubject]) -> Option<&ObjectFilter> {
    match subjects {
        [EffectSubject::Source, EffectSubject::Chosen(filter)]
        | [EffectSubject::Chosen(filter), EffectSubject::Source] => Some(filter),
        _ => None,
    }
}

fn single_instruction_target_binding<'a>(
    instruction_id: &str,
    references: &'a [ProgramTargetReference],
    role: ProgramTargetRole,
    operation: &str,
) -> Result<&'a ProgramTargetReference, String> {
    let role_name = match role {
        ProgramTargetRole::Subject => "Subject",
        ProgramTargetRole::Target => "Target",
        ProgramTargetRole::StackAbility => "StackAbility",
        ProgramTargetRole::Spell => "Spell",
        ProgramTargetRole::Source => "Source",
    };
    let mut matches = references
        .iter()
        .filter(|reference| reference.instruction_id == instruction_id);
    let Some(reference) = matches.next() else {
        return Err(format!(
            "{operation} instruction '{instruction_id}' requires one explicit {role_name} target binding"
        ));
    };
    if reference.role != role || matches.next().is_some() {
        return Err(format!(
            "{operation} instruction '{instruction_id}' requires exactly one explicit {role_name} target binding"
        ));
    }
    Ok(reference)
}

fn is_spell_target_damage_history_condition(condition: &GameCondition) -> bool {
    matches!(
        condition,
        GameCondition::ObjectWasDealtDamageThisTurn {
            object: super::ConditionObjectRef::ChosenTarget {
                group_index: 0,
                target_index: 0,
            }
        }
    )
}

fn is_exact_creature_target_filter(filter: &ObjectFilter) -> bool {
    filter
        == &ObjectFilter {
            kind: TargetKind::Creature,
            ..ObjectFilter::default()
        }
}

fn validate_spell_target_damage_history_profile(
    program: &CompiledProgram,
    schema: &TargetSchema<'_, '_>,
    targeting: Option<&TargetingDef>,
) -> Result<(), String> {
    let mut history_if_addresses = Vec::new();
    collect_spell_target_damage_history_if_addresses(&program.body, &mut history_if_addresses);
    if history_if_addresses.is_empty() {
        return Ok(());
    }

    let invalid_profile = || {
        "spell_program target damage history requires a prior Subject-bound Exile of the required singleton Creature group 0".to_string()
    };
    if program.context != EffectContext::Spell || !matches!(&program.owner, ProgramOwnerId::Face(_))
    {
        return Err(invalid_profile());
    }
    let Some(targeting) = targeting else {
        return Err(invalid_profile());
    };
    let ([target_group], [schema_group]) = (targeting.groups.as_slice(), schema.groups.as_slice())
    else {
        return Err(invalid_profile());
    };
    if target_group.chooser != super::TargetChooser::Controller
        || target_group.min != 1
        || target_group.max != 1
        || !target_group.effect_indices.is_empty()
        || !target_group.distinct_from.is_empty()
        || target_group.relation.is_some()
        || target_group.cast_cost_expansion.is_some()
        || schema_group.chooser != super::TargetChooser::Controller
        || schema_group.min != 1
        || schema_group.max != 1
        || !matches!(
            schema_group.bindings.as_slice(),
            [binding]
                if matches!(
                    binding.role,
                    super::TargetRole::Filtered(filter)
                        if is_exact_creature_target_filter(filter)
                )
        )
    {
        return Err(invalid_profile());
    }

    let [target_binding] = program.target_bindings.as_slice() else {
        return Err(invalid_profile());
    };
    if target_binding.target_group_index != 0 || target_binding.role_index != 0 {
        return Err(invalid_profile());
    }
    let bound_exile = matches!(
        find_effect_by_address(&program.body, target_binding.instruction_address),
        Some(SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(filter),
            linked_exile_id: None,
        }) if is_exact_creature_target_filter(filter)
    );
    if !bound_exile
        || history_if_addresses
            .iter()
            .any(|address| *address <= target_binding.instruction_address)
    {
        return Err(invalid_profile());
    }
    Ok(())
}

fn collect_spell_target_damage_history_if_addresses(
    block: &CompiledBlock,
    addresses: &mut Vec<u32>,
) {
    for instruction in &block.steps {
        match &instruction.kind {
            CompiledInstructionKind::If { condition, yes, no } => {
                if matches!(
                    condition.as_ref(),
                    CompiledProgramCondition::Game(condition)
                        if is_spell_target_damage_history_condition(condition)
                ) {
                    addresses.push(instruction.instruction_address);
                }
                collect_spell_target_damage_history_if_addresses(yes, addresses);
                collect_spell_target_damage_history_if_addresses(no, addresses);
            }
            CompiledInstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    collect_spell_target_damage_history_if_addresses(&branch.body, addresses);
                }
                collect_spell_target_damage_history_if_addresses(otherwise, addresses);
            }
            CompiledInstructionKind::Perform(_) | CompiledInstructionKind::ImportCastPayment => {}
        }
    }
}

fn ability_graveyard_exile_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
    targeting: Option<&TargetingDef>,
) -> Result<(u32, u32), String> {
    let reference = single_instruction_target_binding(
        instruction_id,
        references,
        ProgramTargetRole::Target,
        "ability_program MoveGraveyardCards Exile",
    )?;
    let targeting = targeting.ok_or_else(|| {
        "ability_program graveyard Exile result requires an authored target group".to_string()
    })?;
    if targeting.groups.len() != 1 {
        return Err(
            "ability_program graveyard Exile result requires exactly one target group".into(),
        );
    }
    let target_group_index = reference.target_group_index;
    let group = targeting
        .groups
        .get(target_group_index as usize)
        .ok_or_else(|| "program target binding references an unknown target group".to_string())?;
    if group.chooser != super::TargetChooser::Controller
        || group.min != 0
        || group.max != 2
        || group.relation != Some(super::TargetGroupRelation::SameGraveyard)
        || !group.effect_indices.is_empty()
        || !group.distinct_from.is_empty()
        || group.cast_cost_expansion.is_some()
    {
        return Err(
            "ability_program graveyard Exile result requires one controller-chosen 0..2 same-graveyard target group".into(),
        );
    }
    Ok((target_group_index, group.max))
}

fn ability_graveyard_battlefield_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
    targeting: Option<&TargetingDef>,
) -> Result<(u32, u32), String> {
    let reference = single_instruction_target_binding(
        instruction_id,
        references,
        ProgramTargetRole::Target,
        "ability_program MoveGraveyardCards Battlefield",
    )?;
    let targeting = targeting.ok_or_else(|| {
        "ability_program graveyard Battlefield requires an authored target group".to_string()
    })?;
    if targeting.groups.len() != 1 {
        return Err(
            "ability_program graveyard Battlefield requires exactly one target group".into(),
        );
    }
    let target_group_index = reference.target_group_index;
    let group = targeting
        .groups
        .get(target_group_index as usize)
        .ok_or_else(|| "program target binding references an unknown target group".to_string())?;
    if group.chooser != super::TargetChooser::Controller
        || group.min != 1
        || group.max != 1
        || group.relation.is_some()
        || !group.effect_indices.is_empty()
        || !group.distinct_from.is_empty()
        || group.cast_cost_expansion.is_some()
    {
        return Err("ability_program graveyard Battlefield requires one controller-chosen singleton target group".into());
    }
    Ok((target_group_index, group.max))
}

fn counter_target_ability_target_group(
    instruction_id: &str,
    references: &[ProgramTargetReference],
    targeting: Option<&TargetingDef>,
) -> Result<(u32, u32), String> {
    let reference = single_instruction_target_binding(
        instruction_id,
        references,
        ProgramTargetRole::StackAbility,
        "CounterTargetAbility",
    )?;
    let targeting = targeting.ok_or_else(|| {
        "CounterTargetAbility requires an authored StackAbility target group".to_string()
    })?;
    let group = targeting
        .groups
        .get(reference.target_group_index as usize)
        .ok_or_else(|| "program target binding references an unknown target group".to_string())?;
    if !matches!(group.min, 0 | 1) || group.max != 1 {
        return Err("CounterTargetAbility target group must have bounds 0..1 or 1..1".into());
    }
    Ok((reference.target_group_index, group.max))
}

fn validate_target_card_result_groups(
    program: &CompiledProgram,
    schema: &TargetSchema<'_, '_>,
    exile_power_sums: &[ExilePowerSumInput],
) -> Result<(), String> {
    for slot in &program.slots {
        let ResultType::TargetCardResultCohort {
            action,
            target_group_index,
            ..
        } = &slot.result_type
        else {
            continue;
        };
        let group = schema
            .groups
            .get(*target_group_index as usize)
            .ok_or_else(|| "targeted card result references an unknown target group".to_string())?;
        match action {
            CardResultAction::Discard | CardResultAction::Destroy
                if group.min == 1 && group.max == 1 => {}
            CardResultAction::Exile
                if program.context == EffectContext::Spell
                    && matches!(group.min, 0 | 1)
                    && group.max == 1
                    && group.bindings.len() == 1
                    && matches!(group.bindings[0].role, super::TargetRole::Filtered(_)) => {}
            CardResultAction::Exile
                if program.context == EffectContext::Spell
                    && group.bindings.len() == 1
                    && matches!(group.bindings[0].role, super::TargetRole::GraveyardCard(_)) => {}
            CardResultAction::Exile
                if program.context == EffectContext::Ability
                    && schema.groups.len() == 1
                    && group.chooser == super::TargetChooser::Controller
                    && group.min == 0
                    && group.max == 2
                    && group.relation == Some(super::TargetGroupRelation::SameGraveyard)
                    && group.bindings.len() == 1
                    && matches!(group.bindings[0].role, super::TargetRole::GraveyardCard(_)) => {}
            CardResultAction::Exile => {
                return Err(
                    "ability_program graveyard Exile result requires one controller-chosen 0..2 same-graveyard card target group".into(),
                );
            }
            action => {
                let label = match action {
                    CardResultAction::Discard => "ChooseHandCards discard",
                    CardResultAction::Destroy => "Destroy",
                    _ => "targeted card result",
                };
                return Err(format!(
                    "{label} result requires a target group whose bounds are exactly 1..1"
                ));
            }
        }
    }
    for sum in exile_power_sums {
        let invalid = || {
            "Exile Power sum requires an unfiltered typed Exile cohort from an all-Creature target group".to_string()
        };
        if !sum.unfiltered {
            return Err(invalid());
        }
        let slot_id = sum.input.ok_or_else(invalid)?;
        let slot = program
            .slots
            .get(slot_id.0 as usize)
            .filter(|slot| slot.id == slot_id)
            .ok_or_else(invalid)?;
        let ResultType::TargetCardResultCohort {
            action: CardResultAction::Exile,
            target_group_index,
            ..
        } = &slot.result_type
        else {
            return Err(invalid());
        };
        let group = schema
            .groups
            .get(*target_group_index as usize)
            .ok_or_else(invalid)?;
        let [binding] = group.bindings.as_slice() else {
            return Err(invalid());
        };
        let super::TargetRole::Filtered(target_filter) = binding.role else {
            return Err(invalid());
        };
        let address = u32::try_from(binding.effect_index).map_err(|_| invalid())?;
        let target_binding_count = program
            .target_bindings
            .iter()
            .filter(|target| {
                target.instruction_address == address
                    && target.target_group_index == *target_group_index
                    && target.role_index as usize == binding.role_index
            })
            .count();
        let producer = find_instruction_by_address(&program.body, address).ok_or_else(invalid)?;
        let creature_exile = matches!(
            &producer.kind,
            CompiledInstructionKind::Perform(effect)
                if matches!(
                    effect.as_ref(),
                    SpellEffectKind::Exile {
                        subject: EffectSubject::Chosen(filter),
                        linked_exile_id: None,
                    } if filter.all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
                )
        );
        if !target_filter.all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
            || target_binding_count != 1
            || !producer.outputs.contains(&slot_id)
            || !creature_exile
        {
            return Err(invalid());
        }
    }
    Ok(())
}

fn authored_target_role_index(effect: &SpellEffectKind, role: ProgramTargetRole) -> Option<usize> {
    match (effect, role) {
        (SpellEffectKind::Conditional { effect, .. }, role)
        | (SpellEffectKind::ConditionalCastCost { effect, .. }, role) => {
            authored_target_role_index(effect, role)
        }
        (SpellEffectKind::DamageTarget { .. }, ProgramTargetRole::Target)
        | (
            SpellEffectKind::DamagePlayer {
                who:
                    PlayerRecipient::TargetedPlayer {
                        kind: TargetKind::OpponentPlayer,
                        ..
                    },
                ..
            }
            | SpellEffectKind::LoseLife {
                who:
                    PlayerRecipient::TargetedPlayer {
                        kind: TargetKind::OpponentPlayer,
                        ..
                    },
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::Discard {
                who: PlayerRecipient::TargetedPlayer { .. },
                ..
            }
            | SpellEffectKind::Draw {
                who: PlayerRecipient::TargetedPlayer { .. },
                ..
            }
            | SpellEffectKind::Mill {
                who: PlayerRecipient::TargetedPlayer { .. },
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::PumpAll {
                filter:
                    CreatureScopeFilter {
                        controller: Some(CreatureScopeController::TargetedPlayer { .. }),
                        ..
                    },
                ..
            }
            | SpellEffectKind::GrantKeywordsAll {
                filter:
                    CreatureScopeFilter {
                        controller: Some(CreatureScopeController::TargetedPlayer { .. }),
                        ..
                    },
                ..
            },
            ProgramTargetRole::Target,
        )
        | (SpellEffectKind::CounterTargetSpell { .. }, ProgramTargetRole::Spell)
        | (SpellEffectKind::ReturnTargetSpellToOwnersHand { .. }, ProgramTargetRole::Spell)
        | (SpellEffectKind::CounterTargetAbility, ProgramTargetRole::StackAbility)
        | (
            SpellEffectKind::CreateTokenCopies {
                source: TokenCopySource::Chosen(_),
                ..
            },
            ProgramTargetRole::Source,
        )
        | (
            SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Chosen(_),
            },
            ProgramTargetRole::Subject,
        )
        | (
            SpellEffectKind::ChoosePermanents {
                chooser:
                    PlayerRecipient::TargetedPlayer {
                        kind: TargetKind::OpponentPlayer,
                        ..
                    },
                ..
            }
            | SpellEffectKind::ChooseCard {
                chooser:
                    PlayerRecipient::TargetedPlayer {
                        kind: TargetKind::OpponentPlayer,
                        ..
                    },
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries {
                players:
                    RelativePlayerSet::TargetedPlayer {
                        kind: TargetKind::OpponentPlayer,
                        ..
                    },
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::PutInOwnersLibrary {
                subject: EffectSubject::Chosen(_),
                ..
            },
            ProgramTargetRole::Subject,
        )
        | (
            SpellEffectKind::PutCounters {
                subject: EffectSubject::Chosen(_),
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(_),
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::Untap {
                subject: EffectSubject::Chosen(_),
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::PumpTarget {
                subject: EffectSubject::Chosen(_),
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::CreateAttachedTokens {
                attached_to: AttachedTokenHosts::Subject(EffectSubject::Chosen(_)),
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::AttachEquipment {
                equipment: EffectSubject::PreviousEffectObject,
                creature: EffectSubject::Chosen(_),
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::ApplyCombatRestriction {
                scope: super::CombatRestrictionScope::Chosen(_),
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(_),
            },
            ProgramTargetRole::Subject,
        )
        | (
            SpellEffectKind::Exile {
                subject: EffectSubject::Chosen(_),
                linked_exile_id: None,
            },
            ProgramTargetRole::Subject,
        )
        | (
            SpellEffectKind::SetSuspected {
                subject: EffectSubject::Chosen(_),
                ..
            },
            ProgramTargetRole::Subject,
        )
        | (
            SpellEffectKind::TurnFaceUp {
                subject: EffectSubject::Chosen(_),
            },
            ProgramTargetRole::Subject,
        )
        | (
            SpellEffectKind::MoveGraveyardCards {
                destination:
                    GraveyardDestination::Exile
                    | GraveyardDestination::Battlefield { .. }
                    | GraveyardDestination::Hand,
                ..
            },
            ProgramTargetRole::Target,
        )
        | (
            SpellEffectKind::ChooseCohortPartition {
                chooser: PlayerRecipient::TargetedPlayer { .. },
                ..
            },
            ProgramTargetRole::Target,
        )
        | (SpellEffectKind::ChooseHandCards { .. }, ProgramTargetRole::Target) => Some(0),
        (
            SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { subjects },
            ProgramTargetRole::Target,
        ) if single_source_chosen_shuffle_filter(subjects).is_some() => Some(0),
        _ => None,
    }
}

fn find_instruction_by_id<'a>(
    block: &'a CompiledBlock,
    id: &str,
) -> Option<(u32, &'a SpellEffectKind)> {
    for instruction in &block.steps {
        if instruction.id == id {
            if let CompiledInstructionKind::Perform(effect) = &instruction.kind {
                return Some((instruction.instruction_address, effect));
            }
            return None;
        }
        match &instruction.kind {
            CompiledInstructionKind::If { yes, no, .. } => {
                if let Some(found) = find_instruction_by_id(yes, id) {
                    return Some(found);
                }
                if let Some(found) = find_instruction_by_id(no, id) {
                    return Some(found);
                }
            }
            CompiledInstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    if let Some(found) = find_instruction_by_id(&branch.body, id) {
                        return Some(found);
                    }
                }
                if let Some(found) = find_instruction_by_id(otherwise, id) {
                    return Some(found);
                }
            }
            CompiledInstructionKind::Perform(_) | CompiledInstructionKind::ImportCastPayment => {}
        }
    }
    None
}

#[derive(Debug, Clone, Copy)]
struct TargetedPlayerProgramUse {
    instruction_address: u32,
    group_index: u32,
    kind: TargetKind,
    is_damage: bool,
}

fn collect_targeted_player_program_uses(
    block: &CompiledBlock,
    uses: &mut Vec<TargetedPlayerProgramUse>,
) {
    for instruction in &block.steps {
        match &instruction.kind {
            CompiledInstructionKind::ImportCastPayment => {}
            CompiledInstructionKind::Perform(effect) => {
                if let Some((group_index, kind)) =
                    super::targeting::program_targeted_player(effect.as_ref())
                {
                    uses.push(TargetedPlayerProgramUse {
                        instruction_address: instruction.instruction_address,
                        group_index,
                        kind,
                        is_damage: true,
                    });
                }
            }
            CompiledInstructionKind::If { yes, no, .. } => {
                collect_targeted_player_program_uses(yes, uses);
                collect_targeted_player_program_uses(no, uses);
            }
            CompiledInstructionKind::Choose {
                chooser,
                branches,
                otherwise,
                ..
            } => {
                if let PlayerRecipient::TargetedPlayer { group_index, kind } = chooser {
                    uses.push(TargetedPlayerProgramUse {
                        instruction_address: instruction.instruction_address,
                        group_index: *group_index,
                        kind: *kind,
                        is_damage: false,
                    });
                }
                for branch in branches {
                    collect_targeted_player_program_uses(&branch.body, uses);
                }
                collect_targeted_player_program_uses(otherwise, uses);
            }
        }
    }
}

fn validate_targeted_player_damage_pairs(program: &CompiledProgram) -> Result<(), String> {
    let mut uses = Vec::new();
    collect_targeted_player_program_uses(&program.body, &mut uses);
    for damage in uses.iter().filter(|usage| usage.is_damage) {
        if damage.kind != TargetKind::OpponentPlayer {
            return Err(format!(
                "DamagePlayer instruction at address {} supports only an OpponentPlayer target chooser",
                damage.instruction_address
            ));
        }
        let chooser_count = uses
            .iter()
            .filter(|usage| {
                !usage.is_damage
                    && usage.group_index == damage.group_index
                    && usage.kind == damage.kind
            })
            .count();
        if chooser_count != 1 {
            return Err(format!(
                "DamagePlayer instruction at address {} requires exactly one matching TargetedPlayer Choose instruction for group {}",
                damage.instruction_address, damage.group_index
            ));
        }
        let damage_bindings = program
            .target_bindings
            .iter()
            .filter(|binding| binding.instruction_address == damage.instruction_address)
            .collect::<Vec<_>>();
        if damage_bindings.len() != 1
            || damage_bindings[0].target_group_index != damage.group_index
            || damage_bindings[0].role_index != 0
        {
            return Err(format!(
                "DamagePlayer instruction at address {} requires exactly one Target role binding to its own OpponentPlayer target group {}",
                damage.instruction_address, damage.group_index
            ));
        }
    }
    for chooser in uses.iter().filter(|usage| !usage.is_damage) {
        if chooser.kind != TargetKind::OpponentPlayer {
            return Err(format!(
                "TargetedPlayer Choose instruction at address {} supports only OpponentPlayer targets",
                chooser.instruction_address
            ));
        }
        let damage_count = uses
            .iter()
            .filter(|usage| {
                usage.is_damage
                    && usage.group_index == chooser.group_index
                    && usage.kind == chooser.kind
            })
            .count();
        if damage_count != 1 {
            return Err(format!(
                "TargetedPlayer Choose instruction at address {} requires exactly one matching bound DamagePlayer target for group {}",
                chooser.instruction_address, chooser.group_index
            ));
        }
    }
    Ok(())
}

fn find_effect_by_address(block: &CompiledBlock, address: u32) -> Option<&SpellEffectKind> {
    for instruction in &block.steps {
        if instruction.instruction_address == address {
            if let CompiledInstructionKind::Perform(effect) = &instruction.kind {
                return Some(effect.as_ref());
            }
            return None;
        }
        let nested =
            match &instruction.kind {
                CompiledInstructionKind::If { yes, no, .. } => find_effect_by_address(yes, address)
                    .or_else(|| find_effect_by_address(no, address)),
                CompiledInstructionKind::Choose {
                    branches,
                    otherwise,
                    ..
                } => branches
                    .iter()
                    .find_map(|branch| find_effect_by_address(&branch.body, address))
                    .or_else(|| find_effect_by_address(otherwise, address)),
                CompiledInstructionKind::Perform(_)
                | CompiledInstructionKind::ImportCastPayment => None,
            };
        if nested.is_some() {
            return nested;
        }
    }
    None
}

fn find_instruction_by_address(
    block: &CompiledBlock,
    address: u32,
) -> Option<&CompiledInstruction> {
    for instruction in &block.steps {
        if instruction.instruction_address == address {
            return Some(instruction);
        }
        let nested = match &instruction.kind {
            CompiledInstructionKind::If { yes, no, .. } => {
                find_instruction_by_address(yes, address)
                    .or_else(|| find_instruction_by_address(no, address))
            }
            CompiledInstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => branches
                .iter()
                .find_map(|branch| find_instruction_by_address(&branch.body, address))
                .or_else(|| find_instruction_by_address(otherwise, address)),
            CompiledInstructionKind::Perform(_) | CompiledInstructionKind::ImportCastPayment => {
                None
            }
        };
        if nested.is_some() {
            return nested;
        }
    }
    None
}

fn collect_group_inputs(
    block: &CompiledBlock,
    inputs: &mut Vec<ProgramGroupInput>,
    exile_power_sums: &mut Vec<ExilePowerSumInput>,
) {
    for instruction in &block.steps {
        match &instruction.kind {
            CompiledInstructionKind::ImportCastPayment => {}
            CompiledInstructionKind::Perform(effect) => {
                if let Some((filter, characteristic)) =
                    effect.previous_effect_card_result_characteristic_sum()
                {
                    if filter.action == CardResultAction::Exile
                        && characteristic == ObjectCharacteristic::Power
                    {
                        exile_power_sums.push(ExilePowerSumInput {
                            input: instruction.input,
                            unfiltered: filter.card_type.is_none(),
                        });
                    }
                }
                if let SpellEffectKind::DamagePlayer {
                    who: PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::GainLife {
                    who: PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                }
                | SpellEffectKind::CreateTokens {
                    who: PlayerRecipient::ControllerOfTargetGroup { group_index },
                    ..
                } = effect.as_ref()
                {
                    inputs.push(ProgramGroupInput {
                        instruction_address: instruction.instruction_address,
                        group_index: *group_index,
                    });
                }
            }
            CompiledInstructionKind::If { yes, no, .. } => {
                collect_group_inputs(yes, inputs, exile_power_sums);
                collect_group_inputs(no, inputs, exile_power_sums);
            }
            CompiledInstructionKind::Choose {
                branches,
                otherwise,
                ..
            } => {
                for branch in branches {
                    collect_group_inputs(&branch.body, inputs, exile_power_sums);
                }
                collect_group_inputs(otherwise, inputs, exile_power_sums);
            }
        }
    }
}

fn single_object_target_group_binding(
    program: &CompiledProgram,
    group: &TargetGroupSchema<'_, '_>,
    group_index: u32,
) -> Option<u32> {
    if !matches!((group.min, group.max), (0 | 1, 1)) || group.bindings.len() != 1 {
        return None;
    }
    let binding = group.bindings[0];
    if !binding.role.targets_an_object() {
        return None;
    }
    let target_address = u32::try_from(binding.effect_index).ok()?;
    program
        .target_bindings
        .iter()
        .any(|target_binding| {
            target_binding.instruction_address == target_address
                && target_binding.target_group_index == group_index
                && target_binding.role_index as usize == binding.role_index
        })
        .then_some(target_address)
}

fn compile_group_inputs(
    program: &CompiledProgram,
    context: EffectContext,
    schema: &TargetSchema<'_, '_>,
) -> Result<(Vec<ProgramGroupInput>, Vec<ExilePowerSumInput>), String> {
    let mut inputs = Vec::new();
    let mut exile_power_sums = Vec::new();
    collect_group_inputs(&program.body, &mut inputs, &mut exile_power_sums);
    for input in &inputs {
        let group = schema
            .groups
            .get(input.group_index as usize)
            .ok_or_else(|| {
                "ControllerOfTargetGroup recipient references an unknown target group".to_string()
            })?;
        let effect =
            find_effect_by_address(&program.body, input.instruction_address).ok_or_else(|| {
                "ControllerOfTargetGroup recipient instruction is unavailable".to_string()
            })?;
        match effect {
            SpellEffectKind::DamagePlayer { .. } => {
                if context != EffectContext::Spell {
                    return Err(
                        "DamagePlayer ControllerOfTargetGroup in spell_program requires a spell owner"
                            .into(),
                    );
                }
                if group.min != 1 || group.max != 1 || group.bindings.len() != 1 {
                    return Err(
                        "DamagePlayer ControllerOfTargetGroup requires one target in a singleton group bound to its DamageTarget role".into(),
                    );
                }
                let binding = group.bindings[0];
                let target_address = u32::try_from(binding.effect_index)
                    .map_err(|_| "target instruction address exceeds u32".to_string())?;
                let owns_target_role = program.target_bindings.iter().any(|target_binding| {
                    target_binding.instruction_address == target_address
                        && target_binding.target_group_index == input.group_index
                        && target_binding.role_index as usize == binding.role_index
                });
                let genuine_creature_damage_target = owns_target_role
                    && matches!(
                        (binding.role, find_effect_by_address(&program.body, target_address)),
                        (
                            super::TargetRole::Filtered(filter),
                            Some(SpellEffectKind::DamageTarget { target, .. })
                        ) if filter.kind == TargetKind::Creature && target.kind == TargetKind::Creature
                    );
                if !genuine_creature_damage_target {
                    return Err(
                        "DamagePlayer ControllerOfTargetGroup requires the singleton group to bind a Creature DamageTarget role".into(),
                    );
                }
            }
            SpellEffectKind::GainLife { .. } | SpellEffectKind::CreateTokens { .. } => {
                let invalid = || {
                    "a GainLife or CreateTokens ControllerOfTargetGroup requires a singleton group bound to one object-target role".to_string()
                };
                if single_object_target_group_binding(program, group, input.group_index).is_none() {
                    return Err(invalid());
                }
            }
            _ => {
                return Err(
                    "ControllerOfTargetGroup is supported only by validated spell recipients"
                        .into(),
                );
            }
        }
    }
    Ok((inputs, exile_power_sums))
}

impl Compiler<'_> {
    /// CR 701.63: one endure action is the ordinary resolution `Choose` between its two exact
    /// alternatives. The leaves compile through the normal Perform path, so every effect-level
    /// admission rule (inputs, recipients, amounts) applies to them as authored effects.
    fn compile_endure(
        &mut self,
        instruction: &Instruction,
        subject: EnduringPermanent,
        amount: &Amount,
    ) -> Result<CompiledInstructionKind, String> {
        let id = &instruction.id;
        if instruction.input.is_some() || !instruction.bind.is_empty() {
            return Err(format!(
                "Endure instruction '{id}' cannot consume or bind Program results"
            ));
        }
        if self.context != EffectContext::Ability {
            return Err(format!(
                "Endure instruction '{id}' requires an ability program, whose source or event object endures"
            ));
        }
        if *amount == Amount::Fixed(0) {
            return Err(format!(
                "Endure instruction '{id}' cannot endure a fixed 0, which does nothing (CR 701.63b)"
            ));
        }
        let choice = ChoiceId::new(id.clone())
            .map_err(|reason| format!("Endure instruction '{id}': {reason}"))?;
        if !self.choice_ids.insert(choice.clone()) {
            return Err(format!("duplicate Choose choice id '{choice}' in program"));
        }
        let [counters, spirit] = subject.alternatives(amount);
        let requirements = [
            CompiledChooseRequirement::CanReceiveCounters {
                subject: subject.subject(),
                count: amount.clone(),
            },
            CompiledChooseRequirement::AmountIsPositive(amount.clone()),
        ];
        // The typed instruction fixes both leaves, so it admits them itself instead of
        // widening the general operation whitelist: only the amount and the subject vary.
        validate_program_amount(amount)
            .map_err(|reason| format!("Endure instruction '{id}' amount: {reason}"))?;
        if subject == EnduringPermanent::TriggerObject {
            self.required_inputs
                .insert(ProgramRequiredInput::TriggerPermanentObject);
        }
        let mut branches = Vec::with_capacity(2);
        for ((branch_id, effect), requirement) in [
            (ENDURE_COUNTERS_BRANCH, counters),
            (ENDURE_SPIRIT_BRANCH, spirit),
        ]
        .into_iter()
        .zip(requirements)
        {
            effect
                .validate(self.context)
                .map_err(|reason| format!("Endure instruction '{id}' {branch_id}: {reason}"))?;
            let leaf_id = format!("{id}_{branch_id}");
            if !self.instruction_ids.insert(leaf_id.clone()) {
                return Err(format!("duplicate or empty instruction id '{leaf_id}'"));
            }
            let instruction_address = self.next_instruction_address;
            self.next_instruction_address = self
                .next_instruction_address
                .checked_add(1)
                .ok_or_else(|| "program instruction address exceeds u32".to_string())?;
            branches.push(CompiledChooseBranch {
                branch_id: ChoiceId::new(branch_id).expect("static endure branch id"),
                presentation: ChoicePresentation::Generated,
                cost: ResolutionCost::None,
                requirement,
                body: CompiledBlock {
                    steps: vec![CompiledInstruction {
                        instruction_address,
                        id: leaf_id,
                        outputs: Vec::new(),
                        input: None,
                        kind: CompiledInstructionKind::Perform(Box::new(effect)),
                    }],
                    yields: Vec::new(),
                },
            });
        }
        Ok(CompiledInstructionKind::Choose {
            choice,
            chooser: subject.controller(),
            optional: false,
            departure_policy: ChooseDeparturePolicy::DelegateNonCostChoice,
            branches,
            otherwise: CompiledBlock {
                steps: Vec::new(),
                yields: Vec::new(),
            },
        })
    }

    fn compile_block(
        &mut self,
        authored: &AuthoredBlock,
        inherited: &HashMap<String, ResultSlotId>,
    ) -> Result<(CompiledBlock, Vec<ResultType>), String> {
        let mut names = inherited.clone();
        let mut steps: Vec<CompiledInstruction> = Vec::with_capacity(authored.steps.len());
        for instruction in &authored.steps {
            if instruction.id.trim().is_empty()
                || !self.instruction_ids.insert(instruction.id.clone())
            {
                return Err(format!(
                    "duplicate or empty instruction id '{}'",
                    instruction.id
                ));
            }
            let instruction_address = self.next_instruction_address;
            self.next_instruction_address = self
                .next_instruction_address
                .checked_add(1)
                .ok_or_else(|| "program instruction address exceeds u32".to_string())?;
            let (input, result_types, kind) = match &instruction.kind {
                InstructionKind::ImportCastPayment => {
                    if instruction.input.is_some() {
                        return Err(format!(
                            "ImportCastPayment instruction '{}' cannot consume an input result",
                            instruction.id
                        ));
                    }
                    if instruction.bind.len() != 1 {
                        return Err(format!(
                            "ImportCastPayment instruction '{}' must bind its typed cohort result",
                            instruction.id
                        ));
                    }
                    if self.context != EffectContext::Spell
                        || self.cast_payment_profile
                            != Some(ProgramCastPaymentProfile::MandatorySingleDiscard)
                    {
                        return Err(
                            "ImportCastPayment requires a validated mandatory single-discard spell cost profile"
                                .into(),
                        );
                    }
                    (
                        None,
                        vec![ResultType::CastPaymentCohort {
                            action: CardResultAction::Discard,
                            cardinality: Cardinality {
                                min: 1,
                                max: Some(1),
                            },
                        }],
                        CompiledInstructionKind::ImportCastPayment,
                    )
                }
                InstructionKind::DrawCountChoice { .. } => {
                    return Err(format!(
                        "DrawCountChoice instruction '{}' was not normalized before compilation",
                        instruction.id
                    ));
                }
                InstructionKind::Endure { subject, amount } => (
                    None,
                    Vec::new(),
                    self.compile_endure(instruction, *subject, amount)?,
                ),
                InstructionKind::Perform(effect) => {
                    if effect.contains_chain_veil_permission() {
                        return Err("Chain Veil permission is not admitted in a Program".into());
                    }
                    if effect.contains_flat_triggering_spell_instruction() {
                        return Err("an instruction about the triggering spell itself is not admitted in a Program".into());
                    }
                    if effect.contains_memory_jar_leaf() {
                        return Err("Memory Jar hand cohorts cannot occur in a Program".into());
                    }
                    if effect.contains_type_choice_sacrifice() {
                        return Err(
                            "ChoosePermanentsByTypeAndSacrificeRest is not admitted in a CardProgram"
                                .into(),
                        );
                    }
                    if effect.contains_chosen_counter_add() {
                        return Err(
                            "AddOneCounterOfChosenKindToTarget is not admitted in a CardProgram"
                                .into(),
                        );
                    }
                    let validated = compile_operation(self, instruction, effect, &names, &steps)?;
                    // CR 607.2i: an amount set by a cast cost reads this spell's own cost choice.
                    for amount in effect.amounts().filter_map(Amount::cast_cost_amount) {
                        let condition = &amount.condition;
                        if !self
                            .cast_cost_options
                            .get(&condition.group_id)
                            .is_some_and(|options| options.contains(&condition.option_id))
                        {
                            return Err(format!(
                                "instruction '{}' amount references an unknown owning cast-cost option",
                                instruction.id
                            ));
                        }
                    }
                    self.required_inputs.extend(validated.required_inputs);
                    (
                        validated.input,
                        validated.result_types,
                        CompiledInstructionKind::Perform(validated.effect),
                    )
                }
                InstructionKind::If { condition, yes, no } => {
                    if instruction.input.is_some() {
                        return Err(format!(
                            "If instruction '{}' cannot consume an input result",
                            instruction.id
                        ));
                    }
                    // Keep this family ability-owned and coherent: only the source itself may be
                    // inspected, and composites cannot mix source facts with unrelated contexts.
                    let condition = if self.context == EffectContext::Ability
                        && is_ability_source_condition_family(condition)
                    {
                        condition.validate_live().map_err(|reason| {
                            format!("If instruction '{}': {reason}", instruction.id)
                        })?;
                        CompiledProgramCondition::Game(condition.as_ref().clone())
                    } else if matches!(condition.as_ref(), GameCondition::Void) {
                        condition.validate_live().map_err(|reason| {
                            format!("If instruction '{}': {reason}", instruction.id)
                        })?;
                        CompiledProgramCondition::Game(condition.as_ref().clone())
                    } else if self.context == EffectContext::Spell
                        && matches!(&self.owner, ProgramOwnerId::Face(_))
                        && is_spell_target_damage_history_condition(condition)
                    {
                        // Only a spell face uses the flattened stack target record read by this
                        // history query; modal mode targets are stored in chosen_modes instead.
                        // The final compiled face schema binds this to one prior Subject-bound
                        // Creature Exile; unsupported target/history shapes remain rejected.
                        condition.validate_live().map_err(|reason| {
                            format!("If instruction '{}': {reason}", instruction.id)
                        })?;
                        CompiledProgramCondition::Game(condition.as_ref().clone())
                    } else if self.context == EffectContext::Spell
                        && matches!(&self.owner, ProgramOwnerId::Face(_))
                        && matches!(condition.as_ref(), GameCondition::CastSnapshot { .. })
                    {
                        // A non-modal spell face may branch directly on a cast condition saved
                        // when it was cast. Keep this owner-specific exception out of the shared
                        // Program condition validator and Choose requirements.
                        condition.validate().map_err(|reason| {
                            format!("If instruction '{}': {reason}", instruction.id)
                        })?;
                        CompiledProgramCondition::Game(condition.as_ref().clone())
                    } else {
                        compile_program_condition(
                            &ProgramCondition::Game(condition.as_ref().clone()),
                            &names,
                            &self.slots,
                        )
                        .map_err(|reason| {
                            format!("If instruction '{}': {reason}", instruction.id)
                        })?
                    };
                    let (yes, yes_types) = self.compile_block(yes, &names)?;
                    let (no, no_types) = self.compile_block(no, &names)?;
                    if yes_types.len() != no_types.len() {
                        return Err(format!(
                            "If instruction '{}' has mismatched explicit yield arity",
                            instruction.id
                        ));
                    }
                    let mut joined = Vec::with_capacity(yes_types.len());
                    for (yes_type, no_type) in yes_types.into_iter().zip(no_types) {
                        joined.push(join_result_types(&yes_type, &no_type).ok_or_else(|| {
                            format!(
                                "If instruction '{}' has mismatched explicit yield types",
                                instruction.id
                            )
                        })?);
                    }
                    (
                        None,
                        joined,
                        CompiledInstructionKind::If {
                            condition: Box::new(condition),
                            yes,
                            no,
                        },
                    )
                }
                InstructionKind::IfResult { condition, yes, no } => {
                    if instruction.input.is_some() {
                        return Err(format!(
                            "IfResult instruction '{}' cannot consume an input result",
                            instruction.id
                        ));
                    }
                    let condition = compile_program_condition(
                        &ProgramCondition::Result(condition.clone()),
                        &names,
                        &self.slots,
                    )
                    .map_err(|reason| {
                        format!("IfResult instruction '{}': {reason}", instruction.id)
                    })?;
                    let (yes, yes_types) = self.compile_block(yes, &names)?;
                    let (no, no_types) = self.compile_block(no, &names)?;
                    if yes_types.len() != no_types.len() {
                        return Err(format!(
                            "IfResult instruction '{}' has mismatched explicit yield arity",
                            instruction.id
                        ));
                    }
                    let mut joined = Vec::with_capacity(yes_types.len());
                    for (yes_type, no_type) in yes_types.into_iter().zip(no_types) {
                        joined.push(join_result_types(&yes_type, &no_type).ok_or_else(|| {
                            format!(
                                "IfResult instruction '{}' has mismatched explicit yield types",
                                instruction.id
                            )
                        })?);
                    }
                    (
                        None,
                        joined,
                        CompiledInstructionKind::If {
                            condition: Box::new(condition),
                            yes,
                            no,
                        },
                    )
                }
                InstructionKind::Choose {
                    choice,
                    chooser,
                    optional,
                    branches,
                    otherwise,
                } => {
                    if instruction.input.is_some() {
                        return Err(format!(
                            "Choose instruction '{}' cannot consume an input result",
                            instruction.id
                        ));
                    }
                    choice.validate().map_err(|reason| {
                        format!("Choose instruction '{}': {reason}", instruction.id)
                    })?;
                    if !self.choice_ids.insert(choice.clone()) {
                        return Err(format!(
                            "duplicate Choose choice id '{}' in program",
                            choice
                        ));
                    }
                    let targeted_opponent_chooser = matches!(
                        chooser,
                        PlayerRecipient::TargetedPlayer {
                            kind: TargetKind::OpponentPlayer,
                            ..
                        } if *optional
                            && matches!(self.context, EffectContext::Spell | EffectContext::Ability)
                    );
                    // Ward with alternatives (Titania, Rugged Rumbler): the player whose spell or
                    // ability is being countered pays from their own hand.
                    let affected_player_discards = *optional
                        && *chooser == PlayerRecipient::AffectedPlayer
                        && self.context == EffectContext::Ability;
                    let chooser_supported = *chooser == PlayerRecipient::Controller
                        || targeted_opponent_chooser
                        || (matches!(
                            chooser,
                            PlayerRecipient::SourceController | PlayerRecipient::AffectedPlayer
                        ) && self.context == EffectContext::Ability);
                    if !chooser_supported {
                        return Err(format!(
                            "Choose instruction '{}' supports Controller, SourceController/AffectedPlayer on an ability program, or an optional OpponentPlayer target on a spell or ability program, as chooser",
                            instruction.id
                        ));
                    }
                    if *chooser == PlayerRecipient::AffectedPlayer {
                        self.required_inputs
                            .insert(ProgramRequiredInput::TriggerAffectedPlayer);
                    }
                    if branches.is_empty() {
                        return Err(format!(
                            "Choose instruction '{}' requires at least one branch",
                            instruction.id
                        ));
                    }

                    let mut branch_ids = HashSet::new();
                    let mut has_free_branch = false;
                    let mut has_paid_branch = false;
                    let mut compiled_branches = Vec::with_capacity(branches.len());
                    let mut joined_types: Option<Vec<ResultType>> = None;
                    let mut optional_cost_falls_through = false;
                    for branch in branches {
                        branch.branch_id.validate().map_err(|reason| {
                            format!("Choose instruction '{}' branch: {reason}", instruction.id)
                        })?;
                        if !branch_ids.insert(branch.branch_id.clone()) {
                            return Err(format!(
                                "Choose instruction '{}' has duplicate branch id '{}'",
                                instruction.id, branch.branch_id
                            ));
                        }
                        branch.presentation.validate().map_err(|reason| {
                            format!(
                                "Choose instruction '{}' branch '{}': {reason}",
                                instruction.id, branch.branch_id
                            )
                        })?;
                        // "Unless they sacrifice ... or discard a card" (Thornplate Intimidator):
                        // the target pays from its own permanents and hand. No other player may
                        // pay for a player who left (CR 800.4f), so the choice falls through.
                        if affected_player_discards
                            && matches!(&branch.cost, ResolutionCost::DiscardCard { .. })
                        {
                            optional_cost_falls_through = true;
                        }
                        if targeted_opponent_chooser
                            && !matches!(&branch.cost, ResolutionCost::None)
                        {
                            if !matches!(
                                &branch.cost,
                                ResolutionCost::DiscardCard { .. }
                                    | ResolutionCost::SacrificePermanent {
                                        source_only: false,
                                        ..
                                    }
                            ) || matches!(&branch.cost, ResolutionCost::SacrificePermanent { filter, .. } if filter.has_source_relation())
                            {
                                return Err(format!(
                                    "Choose instruction '{}' branch '{}' supports only a free, discard or sacrifice cost for an optional OpponentPlayer target chooser",
                                    instruction.id, branch.branch_id
                                ));
                            }
                            optional_cost_falls_through = true;
                        }
                        match &branch.cost {
                            ResolutionCost::None => has_free_branch = true,
                            // "You may pay {X}. When you do, ..." (Fire Lord Sozin): the payer
                            // chooses X by paying it, and may pay an X of 0 (CR 107.1b, 118.5).
                            ResolutionCost::Mana(cost)
                                if cost.pips == [crate::ManaSymbol::X]
                                    && *optional
                                    && *chooser == PlayerRecipient::Controller
                                    && self.context == EffectContext::Ability =>
                            {
                                has_paid_branch = true;
                            }
                            ResolutionCost::Mana(cost) | ResolutionCost::Waterbend(cost) => {
                                has_paid_branch = true;
                                if cost.pips.is_empty()
                                    || cost
                                        .pips
                                        .iter()
                                        .any(|pip| matches!(pip, crate::ManaSymbol::X))
                                {
                                    return Err(format!(
                                        "Choose instruction '{}' branch '{}' requires a nonempty fixed mana cost without X, or exactly {{X}} for an optional controller payment of an ability",
                                        instruction.id, branch.branch_id
                                    ));
                                }
                            }
                            // "You may discard a [type] card. If/When you do": the payment
                            // service filters the payer's own hand by card type, with no source
                            // dependency, so spells (Hypothesizzle) and abilities (Crypt Lurker)
                            // share it.
                            ResolutionCost::DiscardCard { .. }
                                if *optional
                                    && (*chooser == PlayerRecipient::Controller
                                        || targeted_opponent_chooser
                                        || affected_player_discards) =>
                            {
                                has_paid_branch = true;
                            }
                            ResolutionCost::PutHandCardOnLibraryBottom
                                if *chooser == PlayerRecipient::Controller
                                    && self.context == EffectContext::Spell =>
                            {
                                has_paid_branch = true;
                            }
                            ResolutionCost::Blight { count }
                                if *chooser == PlayerRecipient::Controller
                                    && self.context == EffectContext::Ability
                                    && *count > 0 =>
                            {
                                has_paid_branch = true;
                            }
                            // A resolving spell has no source permanent, so it neither
                            // sacrifices "this" permanent nor relates a candidate to one
                            // (excluding it, its attached object, or a keyword cost it paid);
                            // any other matching permanent is a context-free payment
                            // (Lithobraking, Crypt Lurker).
                            ResolutionCost::SacrificePermanent {
                                filter,
                                source_only,
                            } if (*chooser == PlayerRecipient::Controller
                                || targeted_opponent_chooser)
                                && (self.context == EffectContext::Ability
                                    || (!*source_only && !filter.has_source_relation())) =>
                            {
                                if program_sacrifice_has_any_of_branch_exclusions(filter) {
                                    return Err(format!(
                                        "Choose instruction '{}' branch '{}' sacrifice cost uses excluded_objects inside any_of, which typed Program does not support",
                                        instruction.id, branch.branch_id
                                    ));
                                }
                                super::effects::validate_resolution_sacrifice_cost(
                                    filter,
                                    *source_only,
                                )
                                .map_err(|reason| {
                                    format!(
                                        "Choose instruction '{}' branch '{}' sacrifice cost: {reason}",
                                        instruction.id, branch.branch_id
                                    )
                                })?;
                                has_paid_branch = true;
                            }
                            ResolutionCost::TapPermanents {
                                count: 1, filter, ..
                            } if *chooser == PlayerRecipient::Controller
                                && self.context == EffectContext::Ability =>
                            {
                                validate_program_tap_permanent_cost_filter(filter).map_err(
                                    |reason| {
                                        format!(
                                            "Choose instruction '{}' branch '{}' tap cost: {reason}",
                                            instruction.id, branch.branch_id
                                        )
                                    },
                                )?;
                                has_paid_branch = true;
                            }
                            ResolutionCost::ExileGraveyardCards { .. } if !*optional => {
                                return Err(format!(
                                    "Choose instruction '{}' graveyard-exile cost requires an optional Choose",
                                    instruction.id
                                ));
                            }
                            ResolutionCost::ExileGraveyardCards { count, filter }
                                if *optional && *chooser == PlayerRecipient::Controller =>
                            {
                                if *count == 0 {
                                    return Err(format!(
                                        "Choose instruction '{}' graveyard-exile cost requires a positive count",
                                        instruction.id
                                    ));
                                }
                                filter.as_ref().map_or(Ok(()), ZoneCardFilter::validate).map_err(
                                    |reason| {
                                        format!(
                                            "Choose instruction '{}' graveyard-exile cost: {reason}",
                                            instruction.id
                                        )
                                    },
                                )?;
                                has_paid_branch = true;
                            }
                            // "You may collect evidence N" (CR 701.59b: only a payer who can
                            // reach N may choose to). Declining is always possible.
                            ResolutionCost::CollectEvidence { minimum }
                                if *optional && *chooser == PlayerRecipient::Controller =>
                            {
                                if *minimum == 0 {
                                    return Err(format!(
                                        "Choose instruction '{}' collect evidence cost requires a positive amount",
                                        instruction.id
                                    ));
                                }
                                has_paid_branch = true;
                            }
                            unsupported => {
                                return Err(format!(
                                    "Choose instruction '{}' does not support resolution cost {unsupported:?}",
                                    instruction.id
                                ));
                            }
                        }

                        let requirement = match &branch.requirement {
                            ResolutionBranchRequirement::Always => {
                                CompiledChooseRequirement::Always
                            }
                            ResolutionBranchRequirement::GameCondition(condition) => {
                                let compiled = if self.context == EffectContext::Ability
                                    && is_ability_source_condition_family(condition)
                                {
                                    condition.validate_live().map_err(|reason| {
                                        format!(
                                            "Choose instruction '{}' branch '{}': {reason}",
                                            instruction.id, branch.branch_id
                                        )
                                    })?;
                                    CompiledProgramCondition::Game(condition.clone())
                                } else {
                                    compile_program_condition(
                                        &ProgramCondition::Game(condition.clone()),
                                        &names,
                                        &self.slots,
                                    )
                                    .map_err(|reason| {
                                        format!(
                                            "Choose instruction '{}' branch '{}': {reason}",
                                            instruction.id, branch.branch_id
                                        )
                                    })?
                                };
                                let CompiledProgramCondition::Game(condition) = compiled else {
                                    unreachable!(
                                        "game branch requirement compiles as a game condition"
                                    )
                                };
                                CompiledChooseRequirement::GameCondition(condition)
                            }
                            ResolutionBranchRequirement::CastCostReceipt(condition) => {
                                if self.context != EffectContext::Spell {
                                    return Err(format!(
                                        "Choose instruction '{}' cast-cost requirements require a spell program owner",
                                        instruction.id
                                    ));
                                }
                                let Some(options) = self.cast_cost_options.get(&condition.group_id)
                                else {
                                    return Err(format!(
                                        "Choose instruction '{}' references an unknown owning cast-cost group",
                                        instruction.id
                                    ));
                                };
                                if !options.contains(&condition.option_id) {
                                    return Err(format!(
                                        "Choose instruction '{}' references an unknown option in its owning cast-cost group",
                                        instruction.id
                                    ));
                                }
                                CompiledChooseRequirement::CastCostReceipt(condition.clone())
                            }
                            ResolutionBranchRequirement::EffectsApplicable
                                if self.context == EffectContext::Ability
                                    && leading_face_change(&branch.body).is_some() =>
                            {
                                CompiledChooseRequirement::SourceFaceCanChange(
                                    leading_face_change(&branch.body).expect("checked above"),
                                )
                            }
                            ResolutionBranchRequirement::EffectsApplicable => {
                                let linked_exile_receipt_body =
                                    is_linked_exile_receipt_body(&branch.body);
                                let exact_linked_exile_body =
                                    exact_trigger_object_linked_exile_body(&branch.body)
                                        || linked_exile_receipt_body;
                                let exact_linked_exile_profile = exact_linked_exile_body
                                    && *chooser == PlayerRecipient::Controller
                                    && *optional
                                    && branches.len() == 1
                                    && branch.cost == ResolutionCost::None
                                    && otherwise.steps.is_empty()
                                    && otherwise.yields.is_empty();
                                if self.context != EffectContext::Ability
                                    || (!exact_source_counter_body(&branch.body)
                                        && !exact_linked_exile_profile)
                                {
                                    return Err(format!(
                                        "Choose instruction '{}' supports EffectsApplicable only for an ability branch containing one resultless positive fixed Source PutCounters instruction or the exact optional Controller linked-Exile TriggerObject branch",
                                        instruction.id
                                    ));
                                }
                                if exact_linked_exile_profile && linked_exile_receipt_body {
                                    optional_cost_falls_through = true;
                                }
                                if exact_linked_exile_profile {
                                    CompiledChooseRequirement::TriggerObjectCanBeLinkedExiled
                                } else {
                                    source_counter_requirement(&branch.body)
                                }
                            }
                        };

                        let previous_linked_exile_permission =
                            self.allow_trigger_object_linked_exile;
                        let previous_receipt_permission = self.allow_linked_exile_receipt;
                        self.allow_trigger_object_linked_exile = matches!(
                            &requirement,
                            CompiledChooseRequirement::TriggerObjectCanBeLinkedExiled
                        );
                        self.allow_linked_exile_receipt =
                            is_linked_exile_receipt_body(&branch.body)
                                && matches!(
                                    &requirement,
                                    CompiledChooseRequirement::TriggerObjectCanBeLinkedExiled
                                );
                        let previous_pays_x = self.pays_x;
                        self.pays_x |=
                            matches!(&branch.cost, ResolutionCost::Mana(cost) if cost.has_x());
                        let compiled_body = self.compile_block(&branch.body, &names);
                        self.pays_x = previous_pays_x;
                        self.allow_trigger_object_linked_exile = previous_linked_exile_permission;
                        self.allow_linked_exile_receipt = previous_receipt_permission;
                        let (body, body_types) = compiled_body?;
                        joined_types = Some(match joined_types {
                            None => body_types,
                            Some(current) => {
                                join_choose_yield_types(&instruction.id, current, body_types)?
                            }
                        });
                        compiled_branches.push(CompiledChooseBranch {
                            branch_id: branch.branch_id.clone(),
                            presentation: branch.presentation.clone(),
                            cost: branch.cost.clone(),
                            requirement,
                            body,
                        });
                    }
                    if has_free_branch && has_paid_branch {
                        return Err(format!(
                            "Choose instruction '{}' cannot mix free and paid sibling branches",
                            instruction.id
                        ));
                    }

                    let (otherwise, otherwise_types) = self.compile_block(otherwise, &names)?;
                    let result_types = join_choose_yield_types(
                        &instruction.id,
                        joined_types.unwrap_or_default(),
                        otherwise_types,
                    )?;
                    (
                        None,
                        result_types,
                        CompiledInstructionKind::Choose {
                            choice: choice.clone(),
                            chooser: *chooser,
                            optional: *optional,
                            departure_policy: if optional_cost_falls_through {
                                ChooseDeparturePolicy::OptionalCostFallsThrough
                            } else {
                                ChooseDeparturePolicy::DelegateNonCostChoice
                            },
                            branches: compiled_branches,
                            otherwise,
                        },
                    )
                }
            };
            if matches!(
                &instruction.kind,
                InstructionKind::Perform(effect) if is_performed_reflexive_consumer(effect)
            ) {
                // CR 603.12: "when you do" refers to one action this same resolution just took,
                // so the receipt must come from a direct, input-free action in this block.
                let input_slot = input.ok_or_else(|| {
                    format!(
                        "CreateReflexiveTrigger instruction '{}' with when: Performed requires an explicitly bound performed-action receipt from this block",
                        instruction.id
                    )
                })?;
                let producer = same_block_direct_perform_producer(&steps, Some(input_slot))
                    .filter(|producer| producer.input.is_none())
                    .ok_or_else(|| {
                        format!(
                            "CreateReflexiveTrigger instruction '{}' must consume a direct performed-action receipt from the same block",
                            instruction.id
                        )
                    })?;
                validate_performed_discard(producer)?;
                if let InstructionKind::Perform(effect) = &instruction.kind {
                    validate_performed_action_amounts(effect, input_slot, &self.slots)?;
                }
            } else if matches!(
                &instruction.kind,
                InstructionKind::Perform(effect) if effect.contains_performed_action_reference()
            ) {
                return Err(format!(
                    "instruction '{}' reads a PerformedAction result, which only a reflexive ability created with when: Performed has",
                    instruction.id
                ));
            }
            let outputs = bind_outputs(
                &instruction.id,
                &instruction.bind,
                &result_types,
                &mut names,
                &mut self.slots,
            )?;
            if matches!(
                &instruction.kind,
                InstructionKind::Perform(effect)
                    if !instruction.bind.is_empty()
                        && effect
                            .typed_resultful_battlefield_search_result_type()
                            .is_some()
            ) {
                let [output] = outputs.as_slice() else {
                    return Err(format!(
                        "instruction '{}' must bind exactly one typed Battlefield search result",
                        instruction.id
                    ));
                };
                self.search_result_slots.insert(*output);
            }
            steps.push(CompiledInstruction {
                instruction_address,
                id: instruction.id.clone(),
                outputs,
                input,
                kind,
            });
        }
        let mut yields = Vec::with_capacity(authored.yields.len());
        let mut result_types = Vec::with_capacity(authored.yields.len());
        for name in &authored.yields {
            let slot = names
                .get(name)
                .copied()
                .ok_or_else(|| format!("block yields result '{name}' outside its scope"))?;
            let result_type = self
                .slots
                .get(slot.0 as usize)
                .ok_or_else(|| format!("block yields unknown result '{name}'"))?
                .result_type
                .clone();
            yields.push(slot);
            result_types.push(result_type);
        }
        Ok((CompiledBlock { steps, yields }, result_types))
    }
}

fn compile_program_condition(
    condition: &ProgramCondition,
    names: &HashMap<String, ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<CompiledProgramCondition, String> {
    match condition {
        ProgramCondition::Game(condition) => {
            validate_program_condition(condition)?;
            Ok(CompiledProgramCondition::Game(condition.clone()))
        }
        ProgramCondition::Result(ProgramResultCondition::CardResultCount {
            result,
            card_type,
            min,
            max,
        }) => {
            if min.is_none() && max.is_none() {
                return Err("card result count requires a minimum or maximum".into());
            }
            if min
                .zip(*max)
                .is_some_and(|(minimum, maximum)| minimum > maximum)
            {
                return Err("card result count minimum cannot exceed its maximum".into());
            }
            let slot = result_slot(result, names, slots)?;
            let cardinality = match &slots[slot.0 as usize].result_type {
                // A drawn card is hidden, so only the number one player drew is readable.
                ResultType::DrawReceipt {
                    who: PlayerRecipient::Controller | PlayerRecipient::AffectedPlayer,
                    cardinality,
                } if card_type.is_none() => cardinality,
                ResultType::CardResultCohort { cardinality, .. }
                | ResultType::TargetCardResultCohort { cardinality, .. }
                | ResultType::CastPaymentCohort { cardinality, .. }
                | ResultType::LinkedExileCardResultCohort { cardinality, .. } => cardinality,
                _ => {
                    return Err(format!(
                        "result '{result}' is not a compatible card-result cohort"
                    ));
                }
            };
            if cardinality.max.is_some_and(|upper| {
                min.is_some_and(|minimum| minimum > upper) || max.is_some_and(|bound| bound > upper)
            }) {
                return Err(format!(
                    "card result '{result}' predicate exceeds its typed cohort cardinality"
                ));
            }
            Ok(CompiledProgramCondition::Result(
                CompiledProgramResultCondition::CardResultCount {
                    result: slot,
                    card_type: *card_type,
                    min: *min,
                    max: *max,
                },
            ))
        }
        ProgramCondition::Result(ProgramResultCondition::DiscardCount {
            result,
            players,
            card_type,
            min,
            max,
        }) => {
            if min.is_none() && max.is_none() {
                return Err("discard result count requires a minimum or maximum".into());
            }
            if min
                .zip(*max)
                .is_some_and(|(minimum, maximum)| minimum > maximum)
            {
                return Err("discard result count minimum cannot exceed its maximum".into());
            }
            let slot = result_slot(result, names, slots)?;
            let ResultType::DiscardResult {
                who, cardinality, ..
            } = &slots[slot.0 as usize].result_type
            else {
                return Err(format!(
                    "result '{result}' is not a compatible discard result"
                ));
            };
            let controller_count_from_each_player = *who == PlayerRecipient::EachPlayer
                && *players == RelativePlayerSet::Controller
                && card_type.is_none()
                && *min == Some(1)
                && max.is_none();
            if (*who != PlayerRecipient::Controller || *players != RelativePlayerSet::Controller)
                && !controller_count_from_each_player
            {
                return Err(format!(
                    "discard result '{result}' does not expose the requested player cohort"
                ));
            }
            if cardinality.max.is_some_and(|upper| {
                min.is_some_and(|minimum| minimum > upper) || max.is_some_and(|bound| bound > upper)
            }) {
                return Err(format!(
                    "discard result '{result}' predicate exceeds its typed cohort cardinality"
                ));
            }
            Ok(CompiledProgramCondition::Result(
                CompiledProgramResultCondition::DiscardCount {
                    result: slot,
                    players: *players,
                    card_type: *card_type,
                    min: *min,
                    max: *max,
                },
            ))
        }
        ProgramCondition::Result(ProgramResultCondition::DiscardOutcome { result, outcome }) => {
            let slot = result_slot(result, names, slots)?;
            let ResultType::DiscardResult {
                optional_payment, ..
            } = &slots[slot.0 as usize].result_type
            else {
                return Err(format!(
                    "result '{result}' is not a compatible discard result"
                ));
            };
            if !optional_payment && *outcome != DiscardResultOutcome::Performed {
                return Err(format!(
                    "result '{result}' does not represent an optional discard payment"
                ));
            }
            Ok(CompiledProgramCondition::Result(
                CompiledProgramResultCondition::DiscardOutcome {
                    result: slot,
                    outcome: *outcome,
                },
            ))
        }
        ProgramCondition::Result(ProgramResultCondition::CounterPayment { result, outcome }) => {
            let slot = result_slot(result, names, slots)?;
            if !matches!(
                &slots[slot.0 as usize].result_type,
                ResultType::CounterPaymentOutcome
            ) {
                return Err(format!(
                    "result '{result}' is not a compatible counter-payment result"
                ));
            }
            Ok(CompiledProgramCondition::Result(
                CompiledProgramResultCondition::CounterPayment {
                    result: slot,
                    outcome: *outcome,
                },
            ))
        }
        ProgramCondition::Result(ProgramResultCondition::CounteredAbilitySourceMatches {
            result,
        }) => {
            let slot = result_slot(result, names, slots)?;
            if !matches!(
                &slots[slot.0 as usize].result_type,
                ResultType::CounteredAbilitySource {
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }
            ) {
                return Err(format!(
                    "result '{result}' is not a compatible CounteredAbilitySource"
                ));
            }
            Ok(CompiledProgramCondition::Result(
                CompiledProgramResultCondition::CounteredAbilitySourceMatches { result: slot },
            ))
        }
        ProgramCondition::Result(ProgramResultCondition::Count { result, min, max }) => {
            if min.is_none() && max.is_none() {
                return Err("count result requires a minimum or maximum".into());
            }
            if min
                .zip(*max)
                .is_some_and(|(minimum, maximum)| minimum > maximum)
            {
                return Err("count result minimum cannot exceed its maximum".into());
            }
            let slot = result_slot(result, names, slots)?;
            if !matches!(&slots[slot.0 as usize].result_type, ResultType::Count(_)) {
                return Err(format!("result '{result}' is not a Count"));
            }
            Ok(CompiledProgramCondition::Result(
                CompiledProgramResultCondition::Count {
                    result: slot,
                    min: *min,
                    max: *max,
                },
            ))
        }
        ProgramCondition::Result(ProgramResultCondition::PermanentCount { result, min, max }) => {
            if min.is_none() && max.is_none() {
                return Err("permanent result count requires a minimum or maximum".into());
            }
            if min
                .zip(*max)
                .is_some_and(|(minimum, maximum)| minimum > maximum)
            {
                return Err("permanent result count minimum cannot exceed its maximum".into());
            }
            let slot = result_slot(result, names, slots)?;
            let ResultType::PermanentSelection { cardinality, .. } =
                &slots[slot.0 as usize].result_type
            else {
                return Err(format!(
                    "result '{result}' is not a compatible PermanentSelection"
                ));
            };
            if cardinality
                .max
                .zip(*min)
                .is_some_and(|(largest, minimum)| minimum > largest)
            {
                return Err(format!(
                    "permanent result '{result}' predicate exceeds its typed cardinality"
                ));
            }
            Ok(CompiledProgramCondition::Result(
                CompiledProgramResultCondition::PermanentCount {
                    result: slot,
                    min: *min,
                    max: *max,
                },
            ))
        }
    }
}

/// Suspecting publishes the permanent that became suspected, or nothing when it already was, was
/// gone, or can't become suspected (CR 701.60d). Ending the designation publishes nothing.
fn newly_suspected_result(suspected: bool) -> Vec<ResultType> {
    if !suspected {
        return Vec::new();
    }
    vec![ResultType::PermanentSelection {
        chooser: PlayerRecipient::Controller,
        filter: Box::new(ObjectFilter {
            kind: TargetKind::AnyPermanent,
            ..ObjectFilter::default()
        }),
        cardinality: Cardinality {
            min: 0,
            max: Some(1),
        },
    }]
}

fn result_slot(
    name: &str,
    names: &HashMap<String, ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<ResultSlotId, String> {
    let slot = names
        .get(name)
        .copied()
        .ok_or_else(|| format!("result '{name}' is not in scope"))?;
    if slots.get(slot.0 as usize).is_none() {
        return Err(format!("result '{name}' is unknown"));
    }
    Ok(slot)
}

fn is_performed_reflexive_consumer(effect: &SpellEffectKind) -> bool {
    matches!(
        effect,
        SpellEffectKind::CreateReflexiveTrigger { when: Some(_), .. }
    )
}

/// Result types whose value records whether their action was performed in full. Adding an
/// action here requires its runtime receipt to report completion (`performed_in_full`).
fn is_performed_action_receipt(result_type: &ResultType) -> bool {
    matches!(
        result_type,
        ResultType::CounterPlacementReceipt { .. }
            | ResultType::CreatedTokenBatch { .. }
            | ResultType::DiscardResult {
                who: PlayerRecipient::Controller,
                ..
            }
            | ResultType::CardResultCohort {
                action: CardResultAction::Mill | CardResultAction::Sacrifice,
                ..
            }
    )
}

/// A discard receipt records which cards were discarded, not how many were asked for, so it is a
/// performed action only where discarding any card is the whole instruction. A mandatory discard
/// of several cards can fall short (CR 609.3) and would need a completion record like a mill's.
fn validate_performed_discard(producer: &CompiledInstruction) -> Result<(), String> {
    let CompiledInstructionKind::Perform(effect) = &producer.kind else {
        return Ok(());
    };
    match effect.as_ref() {
        // The sacrifice cohort says nothing about a player who discarded instead.
        SpellEffectKind::ChooseAndSacrifice {
            or_discard: true, ..
        } => Err(
            "CreateReflexiveTrigger(when: Performed) cannot read a sacrifice that offers a discard instead"
                .into(),
        ),
        SpellEffectKind::Discard { quantity, .. }
            if !matches!(
                quantity,
                super::DiscardQuantity::Exact(1)
                    | super::DiscardQuantity::OptionalExact(_)
                    | super::DiscardQuantity::UpTo(_)
                    | super::DiscardQuantity::AnyNumber
            ) =>
        {
            Err(
                "CreateReflexiveTrigger(when: Performed) needs a discard of one card, an optional exact discard, or a discard of up to or any number of cards"
                    .into(),
            )
        }
        _ => Ok(()),
    }
}

/// Every amount of a reflexive child that reads the performed action must describe the receipt
/// its gate consumes: the same action and players, and a characteristic that receipt records.
fn validate_performed_action_amounts(
    effect: &SpellEffectKind,
    input: ResultSlotId,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    let SpellEffectKind::CreateReflexiveTrigger { ability, .. } = effect else {
        return Ok(());
    };
    for amount in ability.performed_action_amounts() {
        let slot = slots
            .get(input.0 as usize)
            .ok_or_else(|| "PerformedAction receipt slot is unavailable".to_string())?;
        let filter = match amount.card_result_characteristic_sum() {
            Some((filter, characteristic))
                if card_result_records_characteristic(
                    &slot.result_type,
                    filter.action,
                    characteristic,
                ) =>
            {
                filter
            }
            Some(_) => {
                return Err(
                    "the performed action's receipt does not record that characteristic".into(),
                )
            }
            None => amount.card_result_total().ok_or_else(|| {
                "a PerformedAction amount supports only a characteristic sum or a total count"
                    .to_string()
            })?,
        };
        if filter.card_type.is_some() && !bound_card_result_type_filter_is_safe(&slot.result_type) {
            return Err("PerformedAction card_type is unsafe for this receipt".into());
        }
        let expected = CardResultFilter {
            source: CardResultSource::PerformedAction,
            ..project_bound_card_result_filter(slot, filter.card_type)?
        };
        if *filter != expected {
            return Err(
                "a PerformedAction filter must match the receipt that created its ability".into(),
            );
        }
    }
    Ok(())
}

/// Whether a card receipt by `action` records `characteristic` for its members.
fn card_result_records_characteristic(
    result_type: &ResultType,
    expected_action: CardResultAction,
    characteristic: ObjectCharacteristic,
) -> bool {
    match result_type {
        ResultType::CardResultCohort { action, .. }
        | ResultType::TargetCardResultCohort { action, .. } => {
            // Their members record a mana value only for a public mill.
            *action == expected_action
                && (characteristic != ObjectCharacteristic::ManaValue
                    || *action == CardResultAction::Mill)
        }
        // A discard receipt records mana values, not power and toughness.
        ResultType::DiscardResult { .. } => {
            expected_action == CardResultAction::Discard
                && characteristic == ObjectCharacteristic::ManaValue
        }
        _ => false,
    }
}

/// CR 603.12: the Program owns only where a reflexive child may be created and what its receipt
/// gate consumes. The child itself is an ordinary reflexive triggered ability: its effects,
/// targeting and CR 603.4 condition are validated by `ReflexiveTriggeredAbilityDef`, the same
/// rule for a resultless child after a paid branch and a `when: Performed` child. Spells and
/// abilities both create one; a spell is the source of its reflexive ability (CR 603.7d).
fn validate_program_reflexive_trigger(effect: &SpellEffectKind) -> Result<(), String> {
    let SpellEffectKind::CreateReflexiveTrigger { when, .. } = effect else {
        return Err("expected a CreateReflexiveTrigger program leaf".into());
    };
    match when {
        // Created unconditionally by the action that precedes it, usually a paid branch.
        None => Ok(()),
        // The receipt binding is checked by the caller against the instruction's typed input.
        Some(
            super::ResolutionReceiptCondition::Performed
            | super::ResolutionReceiptCondition::DiscardedCard { .. },
        ) => Ok(()),
    }
}

fn previous_effect_card_result_characteristic_sum_filter(
    effect: &EffectOp,
) -> Option<&CardResultFilter> {
    effect
        .result_consuming_amount()?
        .card_result_characteristic_sum()
        .map(|(filter, _)| filter)
        .filter(|filter| filter.source == CardResultSource::PreviousEffect)
}

fn program_gain_life_result_count_profile(amount: &Amount) -> Option<(&CardResultFilter, u32)> {
    match amount {
        Amount::Count(CountExpression::CardsMatchingResult { filter }) => Some((filter, 1)),
        Amount::Count(CountExpression::Affine { constant: 0, terms }) => match terms.as_slice() {
            [QuantityTerm {
                coefficient,
                quantity: CountExpression::CardsMatchingResult { filter },
            }] if *coefficient > 0 => Some((filter, u32::try_from(*coefficient).ok()?)),
            _ => None,
        },
        _ => None,
    }
}

fn program_draw_result_count_profile(
    amount: &Amount,
) -> Option<(&CardResultFilter, ProgramBoundResultAggregation)> {
    let Amount::Count(expression) = amount else {
        return None;
    };
    match expression {
        CountExpression::CardsMatchingResult { filter } => {
            Some((filter, ProgramBoundResultAggregation::Total))
        }
        CountExpression::CardsMatchingResultForAffectedPlayer { filter } => {
            Some((filter, ProgramBoundResultAggregation::ForAffectedPlayer))
        }
        CountExpression::MaximumCardsMatchingResult { filter } => {
            Some((filter, ProgramBoundResultAggregation::MaximumPerPlayer))
        }
        _ => None,
    }
}

fn result_cardinality(result_type: &ResultType) -> Option<&Cardinality> {
    match result_type {
        ResultType::DiscardResult { cardinality, .. }
        | ResultType::CardResultCohort { cardinality, .. }
        | ResultType::LinkedExileCardResultCohort { cardinality, .. }
        | ResultType::TargetCardResultCohort { cardinality, .. } => Some(cardinality),
        _ => None,
    }
}

fn project_bound_card_result_filter(
    slot: &CompiledSlot,
    card_type: Option<CardTypeFilter>,
) -> Result<CardResultFilter, String> {
    let (action, players) = match &slot.result_type {
        ResultType::CardResultCohort { action, who, .. } => (
            *action,
            if *who == PlayerRecipient::Controller {
                RelativePlayerSet::Controller
            } else {
                RelativePlayerSet::All
            },
        ),
        ResultType::TargetCardResultCohort { action, .. } => (*action, RelativePlayerSet::All),
        ResultType::LinkedExileCardResultCohort { .. } => (
            CardResultAction::ChooseLinkedExiledCard,
            RelativePlayerSet::All,
        ),
        ResultType::DiscardResult { who, .. } => (
            CardResultAction::Discard,
            match who {
                PlayerRecipient::Controller => RelativePlayerSet::Controller,
                // A targeted player's result holds only that player's cards.
                PlayerRecipient::EachPlayer | PlayerRecipient::TargetedPlayer { .. } => {
                    RelativePlayerSet::All
                }
                _ => {
                    return Err(
                        "BoundCardResultCount requires a Controller, EachPlayer or TargetedPlayer DiscardResult"
                            .into(),
                    );
                }
            },
        ),
        ResultType::CastPaymentCohort { action, .. } => (*action, RelativePlayerSet::Controller),
        _ => {
            return Err(
                "BoundCardResultCount requires a compatible typed previous-effect card-result slot"
                    .into(),
            );
        }
    };
    Ok(CardResultFilter {
        source: CardResultSource::PreviousEffect,
        action,
        players,
        card_type,
        required_designations: Vec::new(),
    })
}

fn lower_bound_card_result_count(
    effect: &mut SpellEffectKind,
    input: Option<ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    if !effect.contains_bound_card_result_count() {
        return Ok(());
    }
    let input = input.ok_or_else(|| {
        "BoundCardResultCount requires an explicitly bound typed Program input".to_string()
    })?;
    let slot = slots
        .get(input.0 as usize)
        .ok_or_else(|| "BoundCardResultCount input slot is unavailable".to_string())?;

    let expression = match effect {
        SpellEffectKind::GainLife {
            amount: Amount::Count(expression),
            ..
        }
        | SpellEffectKind::Draw {
            count: Amount::Count(expression),
            ..
        }
        | SpellEffectKind::DamagePlayer {
            amount: Amount::Count(expression),
            who: PlayerRecipient::EachOpponent,
        } => expression,
        _ => return Ok(()),
    };
    lower_bound_card_result_count_expression(expression, slot)
}

fn lower_bound_card_result_count_expression(
    expression: &mut CountExpression,
    slot: &CompiledSlot,
) -> Result<(), String> {
    match expression {
        CountExpression::BoundCardResultCount {
            aggregation,
            card_type,
        } => {
            let filter = project_bound_card_result_filter(slot, *card_type)?;
            *expression = match aggregation {
                ProgramBoundResultAggregation::Total => {
                    CountExpression::CardsMatchingResult { filter }
                }
                ProgramBoundResultAggregation::ForAffectedPlayer => {
                    CountExpression::CardsMatchingResultForAffectedPlayer { filter }
                }
                ProgramBoundResultAggregation::MaximumPerPlayer => {
                    CountExpression::MaximumCardsMatchingResult { filter }
                }
            };
        }
        CountExpression::Affine { terms, .. } => {
            for term in terms {
                lower_bound_card_result_count_expression(&mut term.quantity, slot)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn bound_card_result_type_filter_is_safe(result_type: &ResultType) -> bool {
    match result_type {
        ResultType::CardResultCohort {
            action: CardResultAction::Mill,
            ..
        }
        | ResultType::TargetCardResultCohort {
            action: CardResultAction::Discard,
            ..
        }
        | ResultType::LinkedExileCardResultCohort { .. }
        | ResultType::DiscardResult { .. } => true,
        // This currently comes only from the ability-owned, face-up graveyard-to-Exile path.
        ResultType::TargetCardResultCohort {
            action: CardResultAction::Exile,
            ..
        } => true,
        _ => false,
    }
}

fn validate_program_draw_result_count_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    let EffectOp::Draw { who, count } = effect else {
        return Ok(());
    };
    if count.card_result_filter().is_none() {
        return Ok(());
    }
    let (filter, profile) = program_draw_result_count_profile(count).ok_or_else(|| {
        "Program Draw result counts support only a direct count, an affected-player count, or a per-player maximum".to_string()
    })?;
    let input = input.ok_or_else(|| {
        "Program Draw result count requires an explicitly bound card-result input".to_string()
    })?;
    let slot = slots
        .get(input.0 as usize)
        .ok_or_else(|| "Program Draw card-result input slot is unavailable".to_string())?;
    let (expected_who, expected_players) = match profile {
        // "Target player discards ..., then draws that many": the drawer must be the same target.
        ProgramBoundResultAggregation::Total
            if matches!(who, PlayerRecipient::TargetedPlayer { .. }) =>
        {
            (*who, RelativePlayerSet::All)
        }
        ProgramBoundResultAggregation::Total => {
            (PlayerRecipient::Controller, RelativePlayerSet::Controller)
        }
        ProgramBoundResultAggregation::ForAffectedPlayer
        | ProgramBoundResultAggregation::MaximumPerPlayer => {
            (PlayerRecipient::EachPlayer, RelativePlayerSet::All)
        }
    };
    // "Discard ..., then draw that many" (Tolarian Winds) and "sacrifice ..., then draw that many"
    // (Pitiless Carnage) read the same shape of receipt.
    let matching_producer = match &slot.result_type {
        ResultType::DiscardResult {
            who: producer_who,
            cardinality: Cardinality { min: 0, .. },
            ..
        } => filter.action == CardResultAction::Discard && *producer_who == expected_who,
        ResultType::CardResultCohort {
            action: CardResultAction::Sacrifice,
            who: producer_who,
            cardinality: Cardinality { min: 0, .. },
        } => {
            filter.action == CardResultAction::Sacrifice
                && profile == ProgramBoundResultAggregation::Total
                && *producer_who == expected_who
        }
        _ => false,
    };
    if filter.source != CardResultSource::PreviousEffect
        || filter.players != expected_players
        || filter.card_type.is_some()
        || *who != expected_who
        || !matching_producer
    {
        return Err(
            "Program Draw result count must use an unfiltered discard or sacrifice result with the matching producer, player set, and Draw recipient".into(),
        );
    }
    count.validate()
}

fn validate_program_gain_life_result_count_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    let EffectOp::GainLife { amount, .. } = effect else {
        return Ok(());
    };
    if amount.card_result_filter().is_none() || amount.card_result_characteristic_sum().is_some() {
        return Ok(());
    }
    let Some((filter, coefficient)) = program_gain_life_result_count_profile(amount) else {
        return Err(
            "Program GainLife result counts support only a direct result count or one positive zero-constant affine term".into(),
        );
    };

    let input = input.ok_or_else(|| {
        "Program GainLife result count requires an explicitly bound input result".to_string()
    })?;
    let slot = slots
        .get(input.0 as usize)
        .ok_or_else(|| "Program GainLife input result slot is unavailable".to_string())?;
    if matches!(slot.result_type, ResultType::CastPaymentCohort { .. }) {
        return Err(
            "Program GainLife BoundCardResultCount excludes CastPaymentCohort because payment card types can expose hidden cast-cost discards".into(),
        );
    }
    if filter.card_type.is_some() && !bound_card_result_type_filter_is_safe(&slot.result_type) {
        return Err(
            "Program GainLife BoundCardResultCount card_type is unsafe for this result cohort"
                .into(),
        );
    }
    let expected_filter = project_bound_card_result_filter(slot, filter.card_type)?;
    if *filter != expected_filter {
        return Err(
            "Program GainLife result count must match its explicitly bound typed result cohort"
                .into(),
        );
    }
    let max = result_cardinality(&slot.result_type)
        .and_then(|cardinality| cardinality.max)
        .ok_or_else(|| {
            "Program GainLife result count requires a finite typed result-slot cardinality"
                .to_string()
        })?;
    if coefficient.checked_mul(max).is_none() {
        return Err("Program GainLife result count can exceed u32::MAX".into());
    }
    Ok(())
}

fn same_block_direct_perform_producer(
    steps: &[CompiledInstruction],
    input: Option<ResultSlotId>,
) -> Option<&CompiledInstruction> {
    let input = input?;
    steps.iter().find(|step| {
        step.outputs.as_slice() == [input]
            && matches!(&step.kind, CompiledInstructionKind::Perform(_))
    })
}

/// Admit and check the bound card result of an effect that reads a characteristic sum from it.
/// Every amount consumer shares this contract; an effect without such a sum passes unchanged.
fn require_card_result_characteristic_sum_input(
    effect: &EffectOp,
    dependency: &mut OperationDependency,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    let Some((filter, characteristic)) = effect.previous_effect_card_result_characteristic_sum()
    else {
        return Ok(());
    };
    dependency.require(&|actual| {
        card_result_records_characteristic(actual, filter.action, characteristic)
    })?;
    validate_program_card_result_characteristic_sum_input(effect, dependency.slot, slots)
}

fn validate_program_card_result_characteristic_sum_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    let Some(filter) = previous_effect_card_result_characteristic_sum_filter(effect) else {
        return Ok(());
    };
    let slot_id = input.ok_or_else(|| {
        "CardResultCharacteristicSum requires an explicitly bound typed previous-effect input"
            .to_string()
    })?;
    let slot = slots
        .get(slot_id.0 as usize)
        .ok_or_else(|| "CardResultCharacteristicSum input slot is unavailable".to_string())?;
    if !matches!(
        slot.result_type,
        ResultType::CardResultCohort { .. }
            | ResultType::TargetCardResultCohort { .. }
            | ResultType::DiscardResult { .. }
    ) {
        return Err("CardResultCharacteristicSum requires a typed card-result cohort input".into());
    }
    if filter.card_type.is_some() && !bound_card_result_type_filter_is_safe(&slot.result_type) {
        return Err(
            "CardResultCharacteristicSum card_type is unsafe for this result cohort".into(),
        );
    }
    if *filter != project_bound_card_result_filter(slot, filter.card_type)? {
        return Err(
            "CardResultCharacteristicSum filter must match its explicitly bound result cohort"
                .into(),
        );
    }
    Ok(())
}

fn is_exiled_object_delayed_consumer(effect: &EffectOp) -> bool {
    matches!(
        effect,
        EffectOp::CreateDelayedTrigger {
            subject: Some(EffectSubject::PreviousEffectObject),
            affected_player: None,
            ability,
        } if ability.trigger == super::TriggerCondition::AtBeginningOfNextEndStep
    )
}

fn validate_return_to_owners_hand_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    let invalid = || {
        "library resolution requires a compatible singleton PermanentSelection input".to_string()
    };
    let selection_input = match effect {
        EffectOp::ReturnToOwnersHand {
            subject: EffectSubject::PreviousEffectObject,
        } => input.ok_or_else(invalid)?,
        _ => return Ok(()),
    };

    let Some(ResultType::PermanentSelection {
        cardinality: Cardinality { max: Some(1), .. },
        ..
    }) = slots
        .get(selection_input.0 as usize)
        .map(|slot| &slot.result_type)
    else {
        return Err(invalid());
    };
    Ok(())
}

fn validate_resultful_direct_battlefield_search(
    effect: &SpellEffectKind,
    context: EffectContext,
) -> Result<Vec<ResultType>, String> {
    let result_type = effect
        .typed_resultful_battlefield_search_result_type()
        .ok_or_else(|| {
            "typed Battlefield SearchLibrary result must be a bounded, mandatory Controller search for a permanent card entering the Battlefield".to_string()
        })?;
    effect.validate_typed_program_search_result(context)?;
    Ok(vec![result_type])
}

fn is_search_result_behold_consumer(effect: &SpellEffectKind) -> bool {
    matches!(
        effect,
        SpellEffectKind::MayBehold {
            who: PlayerRecipient::Controller,
            if_beheld,
            ..
        } if if_beheld.as_slice() == [SpellEffectKind::Untap {
                subject: EffectSubject::PreviousEffectObject,
            }]
    )
}

fn is_search_result_untap_consumer(effect: &SpellEffectKind) -> bool {
    matches!(
        effect,
        SpellEffectKind::Untap {
            subject: EffectSubject::PreviousEffectObject,
        }
    )
}

fn validate_search_result_input(
    effect: &SpellEffectKind,
    input: Option<ResultSlotId>,
    search_result_slots: &HashSet<ResultSlotId>,
    slots: &[CompiledSlot],
) -> Result<(), String> {
    if !is_search_result_behold_consumer(effect) && !is_search_result_untap_consumer(effect) {
        return Ok(());
    }
    let invalid = || {
        "direct Battlefield search consumer must use its bound singleton permanent search result"
            .to_string()
    };
    let input = input.ok_or_else(invalid)?;
    let singleton_permanent_search_result = slots.get(input.0 as usize).is_some_and(|slot| {
        matches!(
            &slot.result_type,
            ResultType::PermanentSelection {
                cardinality: Cardinality { max: Some(1), .. },
                ..
            }
        )
    });
    if !search_result_slots.contains(&input) || !singleton_permanent_search_result {
        return Err(invalid());
    }
    Ok(())
}

fn validate_tap_chosen_permanents_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    steps: &[CompiledInstruction],
    slots: &[CompiledSlot],
) -> Result<(), String> {
    if !matches!(effect, EffectOp::TapChosenPermanents) {
        return Ok(());
    }
    let invalid =
        || "TapChosenPermanents requires a direct ChoosePermanents selection input".to_string();
    let input = input.ok_or_else(invalid)?;
    let producer = same_block_direct_perform_producer(steps, Some(input)).ok_or_else(invalid)?;
    let CompiledInstructionKind::Perform(producer_effect) = &producer.kind else {
        return Err(invalid());
    };
    let SpellEffectKind::ChoosePermanents {
        chooser,
        filter,
        max,
        ..
    } = producer_effect.as_ref()
    else {
        return Err(invalid());
    };
    let Some(ResultType::PermanentSelection {
        chooser: result_chooser,
        filter: result_filter,
        cardinality,
    }) = slots.get(input.0 as usize).map(|slot| &slot.result_type)
    else {
        return Err(invalid());
    };
    if chooser != result_chooser
        || filter != result_filter.as_ref()
        || cardinality.min != 0
        || cardinality.max != Some(*max)
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_proliferated_choice_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    steps: &[CompiledInstruction],
    slots: &[CompiledSlot],
) -> Result<(), String> {
    if !matches!(effect, EffectOp::ChooseProliferatedPermanents) {
        return Ok(());
    }
    let invalid = || {
        "ChooseProliferatedPermanents requires the immediately preceding typed Program Proliferate cohort".to_string()
    };
    let input = input.ok_or_else(invalid)?;
    let Some(ResultType::ProliferatedPermanentCohort {
        cardinality: Cardinality { min: 0, max: None },
    }) = slots.get(input.0 as usize).map(|slot| &slot.result_type)
    else {
        return Err(invalid());
    };
    let Some(producer) = steps.last() else {
        return Err(invalid());
    };
    if producer.outputs.as_slice() != [input]
        || producer.input.is_some()
        || !matches!(
            &producer.kind,
            CompiledInstructionKind::Perform(producer_effect)
                if matches!(producer_effect.as_ref(), EffectOp::Proliferate)
        )
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_proliferated_phase_out_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    steps: &[CompiledInstruction],
    slots: &[CompiledSlot],
) -> Result<(), String> {
    if !matches!(
        effect,
        EffectOp::PhaseOut {
            subject: EffectSubject::PreviousEffectObjects,
        }
    ) {
        return Ok(());
    }
    let invalid = || {
        "Program PhaseOut requires the immediately preceding typed ProliferatedPermanentSelection"
            .to_string()
    };
    let input = input.ok_or_else(invalid)?;
    let Some(ResultType::ProliferatedPermanentSelection {
        cardinality: Cardinality { min: 0, max: None },
    }) = slots.get(input.0 as usize).map(|slot| &slot.result_type)
    else {
        return Err(invalid());
    };
    let Some(producer) = steps.last() else {
        return Err(invalid());
    };
    let CompiledInstructionKind::Perform(producer_effect) = &producer.kind else {
        return Err(invalid());
    };
    if producer.outputs.as_slice() != [input]
        || !matches!(
            producer_effect.as_ref(),
            EffectOp::ChooseProliferatedPermanents
        )
    {
        return Err(invalid());
    }
    validate_proliferated_choice_input(
        producer_effect,
        producer.input,
        &steps[..steps.len() - 1],
        slots,
    )
}

struct ValidatedOperation {
    effect: Box<EffectOp>,
    input: Option<ResultSlotId>,
    result_types: Vec<ResultType>,
    required_inputs: std::collections::BTreeSet<ProgramRequiredInput>,
}

/// A resolved name is not an admitted dependency until its operation checks the type.
struct OperationDependency<'a> {
    slot: Option<ResultSlotId>,
    name: Option<&'a str>,
    slots: &'a [CompiledSlot],
    checked: bool,
}

impl<'a> OperationDependency<'a> {
    fn resolve(
        name: Option<&'a str>,
        names: &HashMap<String, ResultSlotId>,
        slots: &'a [CompiledSlot],
    ) -> Result<Self, String> {
        let slot = name
            .map(|name| {
                names
                    .get(name)
                    .copied()
                    .ok_or_else(|| format!("input result '{name}' is not in scope"))
            })
            .transpose()?;
        Ok(Self {
            slot,
            name,
            slots,
            checked: false,
        })
    }

    fn require(&mut self, accepts: &dyn Fn(&ResultType) -> bool) -> Result<(), String> {
        let name = self
            .name
            .ok_or("instruction requires an explicitly bound input result")?;
        let actual = self
            .slot
            .and_then(|slot| self.slots.get(slot.0 as usize))
            .ok_or_else(|| format!("input result '{name}' is unknown"))?;
        self.checked = true;
        if !accepts(&actual.result_type) {
            return Err(format!(
                "input result '{name}' has the wrong type for this instruction"
            ));
        }
        Ok(())
    }

    /// The input must be the outcomes of a per-player instruction, and of a `Discard` when
    /// `filter` asks which cards were discarded.
    fn require_player_outcomes(
        &mut self,
        filter: super::PlayerOutcomeFilter,
    ) -> Result<(), String> {
        self.require(&|actual| {
            matches!(actual, ResultType::PlayerOutcomes { discarded_cards, repeated: false }
                if *discarded_cards || !filter.reads_discarded_cards())
        })
    }

    /// As [`Self::require_player_outcomes`], for an instruction that a player with several entries
    /// follows once for each: "for each card exiled from their hand this way" (Deadly Cover-Up).
    fn require_player_outcome_entries(
        &mut self,
        filter: super::PlayerOutcomeFilter,
    ) -> Result<(), String> {
        self.require(&|actual| {
            matches!(actual, ResultType::PlayerOutcomes { discarded_cards, .. }
                if *discarded_cards || !filter.reads_discarded_cards())
        })
    }

    fn finish(&self) -> Result<(), String> {
        if self.slot.is_some() && !self.checked {
            Err("instruction does not accept an input result".into())
        } else {
            Ok(())
        }
    }
}

fn is_equipment_attach_filter(filter: &ObjectFilter) -> bool {
    filter.all_terminal_filters_match(|leaf| {
        leaf.kind == TargetKind::AnyPermanent
            && leaf
                .required_subtypes
                .iter()
                .any(|subtype| subtype == "Equipment")
    })
}

fn equipment_choice_target(effect: &EffectOp) -> Option<(u32, u32)> {
    let SpellEffectKind::ChoosePermanents {
        chooser: PlayerRecipient::Controller,
        filter,
        min,
        max: 1,
        constraints,
    } = effect
    else {
        return None;
    };
    if *min > 1 || !is_equipment_attach_filter(filter) {
        return None;
    }
    let [super::PermanentChoiceConstraint::EquipmentAttachableTo {
        recipient:
            super::ConditionObjectRef::ChosenTarget {
                group_index,
                target_index,
            },
    }] = constraints.as_slice()
    else {
        return None;
    };
    Some((*group_index, *target_index))
}

fn validate_equipment_selection_input(
    effect: &EffectOp,
    input: Option<ResultSlotId>,
    steps: &[CompiledInstruction],
    slots: &[CompiledSlot],
    target_group_index: Option<u32>,
) -> Result<(), String> {
    if let SpellEffectKind::AttachEquipment {
        equipment: EffectSubject::PreviousEffectObject,
        creature: EffectSubject::Chosen(_),
    } = effect
    {
        let attach_group = target_group_index.ok_or_else(|| {
            "selected Equipment attachment requires its chosen creature target binding".to_string()
        })?;
        let slot = input.ok_or_else(|| {
            "selected Equipment attachment requires its typed selection input".to_string()
        })?;
        let producer = same_block_direct_perform_producer(steps, Some(slot)).ok_or_else(|| {
            "selected Equipment attachment requires a same-block ChoosePermanents instruction"
                .to_string()
        })?;
        let producer_effect = match &producer.kind {
            CompiledInstructionKind::Perform(producer) => producer.as_ref(),
            _ => {
                return Err(
                    "selected Equipment attachment requires a ChoosePermanents producer".into(),
                )
            }
        };
        let Some((choice_group, choice_target)) = equipment_choice_target(producer_effect) else {
            return Err("selected Equipment attachment requires one Equipment choice constrained to its creature target".into());
        };
        if choice_group != attach_group
            || choice_target != 0
            || !matches!(
                slots.get(slot.0 as usize).map(|slot| &slot.result_type),
                Some(ResultType::PermanentSelection {
                    chooser: PlayerRecipient::Controller,
                    filter,
                    cardinality: Cardinality { min: 0, max: Some(1) },
                }) if matches!(producer_effect,
                    SpellEffectKind::ChoosePermanents { filter: producer_filter, .. }
                        if filter.as_ref() == producer_filter)
            )
        {
            return Err("selected Equipment attachment must consume exactly one same-block Equipment selection constrained to its chosen creature target".into());
        }
    }
    Ok(())
}

fn bind_outputs(
    instruction_id: &str,
    names_to_bind: &[String],
    result_types: &[ResultType],
    names: &mut HashMap<String, ResultSlotId>,
    slots: &mut Vec<CompiledSlot>,
) -> Result<Vec<ResultSlotId>, String> {
    if names_to_bind.is_empty() {
        return Ok(Vec::new());
    }
    if names_to_bind.len() != result_types.len() {
        return Err(format!(
            "instruction '{instruction_id}' binds {} names for {} results",
            names_to_bind.len(),
            result_types.len()
        ));
    }
    let mut outputs = Vec::with_capacity(names_to_bind.len());
    for (name, result_type) in names_to_bind.iter().zip(result_types) {
        if name.trim().is_empty() || names.contains_key(name) {
            return Err(format!(
                "instruction '{instruction_id}' binds empty or already scoped result '{name}'"
            ));
        }
        let id = ResultSlotId(
            u32::try_from(slots.len()).map_err(|_| "program has too many result slots")?,
        );
        slots.push(CompiledSlot {
            id,
            name: name.clone(),
            result_type: result_type.clone(),
        });
        names.insert(name.clone(), id);
        outputs.push(id);
    }
    Ok(outputs)
}

fn join_result_types(left: &ResultType, right: &ResultType) -> Option<ResultType> {
    fn union(left: Cardinality, right: Cardinality) -> Cardinality {
        Cardinality {
            min: left.min.min(right.min),
            max: match (left.max, right.max) {
                (Some(a), Some(b)) => Some(a.max(b)),
                _ => None,
            },
        }
    }
    Some(match (left, right) {
        (ResultType::CounterPaymentOutcome, ResultType::CounterPaymentOutcome) => {
            ResultType::CounterPaymentOutcome
        }
        (ResultType::TargetedSpellController, ResultType::TargetedSpellController) => {
            ResultType::TargetedSpellController
        }
        (
            ResultType::CounteredAbilitySource { cardinality: a },
            ResultType::CounteredAbilitySource { cardinality: b },
        ) => ResultType::CounteredAbilitySource {
            cardinality: union(*a, *b),
        },
        (
            ResultType::CounterPlacementReceipt {
                counter: ac,
                object: ao,
                cardinality: a,
            },
            ResultType::CounterPlacementReceipt {
                counter: bc,
                object: bo,
                cardinality: b,
            },
        ) if ac == bc && ao == bo => ResultType::CounterPlacementReceipt {
            counter: *ac,
            object: ao.clone(),
            cardinality: union(*a, *b),
        },
        (
            ResultType::ExiledObject { cardinality: a },
            ResultType::ExiledObject { cardinality: b },
        ) => ResultType::ExiledObject {
            cardinality: union(*a, *b),
        },
        (
            ResultType::DrawReceipt {
                who: a,
                cardinality: ac,
            },
            ResultType::DrawReceipt {
                who: b,
                cardinality: bc,
            },
        ) if a == b => ResultType::DrawReceipt {
            who: *a,
            cardinality: union(*ac, *bc),
        },
        (
            ResultType::DiscardResult {
                who: a,
                cardinality: ac,
                optional_payment: ao,
            },
            ResultType::DiscardResult {
                who: b,
                cardinality: bc,
                optional_payment: bo,
            },
        ) if a == b && ao == bo => ResultType::DiscardResult {
            who: *a,
            cardinality: union(*ac, *bc),
            optional_payment: *ao,
        },
        (
            ResultType::PermanentSelection {
                chooser: a,
                filter: af,
                cardinality: ac,
            },
            ResultType::PermanentSelection {
                chooser: b,
                filter: bf,
                cardinality: bc,
            },
        ) if a == b && af == bf => ResultType::PermanentSelection {
            chooser: *a,
            filter: af.clone(),
            cardinality: union(*ac, *bc),
        },
        (
            ResultType::ProliferatedPermanentCohort { cardinality: a },
            ResultType::ProliferatedPermanentCohort { cardinality: b },
        ) => ResultType::ProliferatedPermanentCohort {
            cardinality: union(*a, *b),
        },
        (
            ResultType::ProliferatedPermanentSelection { cardinality: a },
            ResultType::ProliferatedPermanentSelection { cardinality: b },
        ) => ResultType::ProliferatedPermanentSelection {
            cardinality: union(*a, *b),
        },
        (
            ResultType::HandSelection {
                cardinality: ac,
                ordered: ao,
            },
            ResultType::HandSelection {
                cardinality: bc,
                ordered: bo,
            },
        ) if ao == bo => ResultType::HandSelection {
            cardinality: union(*ac, *bc),
            ordered: *ao,
        },
        (
            ResultType::CardResultCohort {
                action: aa,
                who: aw,
                cardinality: ac,
            },
            ResultType::CardResultCohort {
                action: ba,
                who: bw,
                cardinality: bc,
            },
        ) if aa == ba && aw == bw => ResultType::CardResultCohort {
            action: *aa,
            who: *aw,
            cardinality: union(*ac, *bc),
        },
        (
            ResultType::LinkedExileCardResultCohort {
                producer_ability_id: ap,
                linked_exile_id: al,
                cardinality: ac,
            },
            ResultType::LinkedExileCardResultCohort {
                producer_ability_id: bp,
                linked_exile_id: bl,
                cardinality: bc,
            },
        ) if ap == bp && al == bl => ResultType::LinkedExileCardResultCohort {
            producer_ability_id: ap.clone(),
            linked_exile_id: al.clone(),
            cardinality: union(*ac, *bc),
        },
        (
            ResultType::TargetCardResultCohort {
                action: aa,
                cardinality: ac,
                target_group_index: ag,
            },
            ResultType::TargetCardResultCohort {
                action: ba,
                cardinality: bc,
                target_group_index: bg,
            },
        ) if aa == ba && ag == bg => ResultType::TargetCardResultCohort {
            action: *aa,
            cardinality: union(*ac, *bc),
            target_group_index: *ag,
        },
        (
            ResultType::CastPaymentCohort {
                action: aa,
                cardinality: ac,
            },
            ResultType::CastPaymentCohort {
                action: ba,
                cardinality: bc,
            },
        ) if aa == ba => ResultType::CastPaymentCohort {
            action: *aa,
            cardinality: union(*ac, *bc),
        },
        (ResultType::FoundLibraryCohort, ResultType::FoundLibraryCohort) => {
            ResultType::FoundLibraryCohort
        }
        (ResultType::RevealedLibraryCohort, ResultType::RevealedLibraryCohort) => {
            ResultType::RevealedLibraryCohort
        }
        (ResultType::RevealedCardReceipt, ResultType::RevealedCardReceipt) => {
            ResultType::RevealedCardReceipt
        }
        (ResultType::Count(a), ResultType::Count(b)) if a == b => ResultType::Count(*a),
        (ResultType::CardPartition, ResultType::CardPartition) => ResultType::CardPartition,
        (ResultType::TokenCopyBatch, ResultType::TokenCopyBatch) => ResultType::TokenCopyBatch,
        (a @ ResultType::PlayerOutcomes { .. }, b @ ResultType::PlayerOutcomes { .. })
            if a == b =>
        {
            a.clone()
        }
        (ResultType::DamagedPermanents, ResultType::DamagedPermanents) => {
            ResultType::DamagedPermanents
        }
        (
            ResultType::CreatedTokenBatch { cardinality: a },
            ResultType::CreatedTokenBatch { cardinality: b },
        ) if a == b => ResultType::CreatedTokenBatch { cardinality: *a },
        _ => return None,
    })
}

fn join_choose_yield_types(
    instruction_id: &str,
    left: Vec<ResultType>,
    right: Vec<ResultType>,
) -> Result<Vec<ResultType>, String> {
    if left.len() != right.len() {
        return Err(format!(
            "Choose instruction '{instruction_id}' has mismatched explicit yield arity"
        ));
    }
    left.into_iter()
        .zip(right)
        .map(|(left, right)| {
            join_result_types(&left, &right).ok_or_else(|| {
                format!("Choose instruction '{instruction_id}' has mismatched explicit yield types")
            })
        })
        .collect()
}

/// Compile one operation family, including its explicit dependency, producer proof,
/// target roles, output shape, and captured runtime context. Whole-owner target schema
/// and cross-instruction relationships are checked after the complete program exists.
fn compile_operation(
    compiler: &Compiler<'_>,
    instruction: &Instruction,
    authored_effect: &EffectOp,
    names: &HashMap<String, ResultSlotId>,
    steps: &[CompiledInstruction],
) -> Result<ValidatedOperation, String> {
    let mut dependency =
        OperationDependency::resolve(instruction.input.as_deref(), names, &compiler.slots)?;
    let mut lowered_effect = authored_effect.clone();
    lower_bound_card_result_count(&mut lowered_effect, dependency.slot, &compiler.slots)?;
    let effect = &lowered_effect;
    // No Program step creates a prevention shield, so the reader would always count 0.
    if effect.schedules_damage_prevented_reader() {
        return Err("DamagePreventedThisWay is not supported in a Program".into());
    }
    if effect.watches_added_combat() || effect.compels_removed_attackers() {
        return Err("effects on an added combat phase are not supported in a Program".into());
    }
    let context = compiler.context;
    let result_bind_count = instruction.bind.len();
    let mut required_inputs = std::collections::BTreeSet::new();
    // A trigger object's characteristic is the trigger's typed input, not implicit context:
    // registry admission proves the trigger observes a battlefield object (CR 603.10a).
    if effect.reads_trigger_object() {
        required_inputs.insert(ProgramRequiredInput::TriggerBattlefieldObject);
    }
    let mut admitted_program_input_player = false;
    let mut admitted_program_input_count = false;
    let result_types = (|| {
        match effect {
            SpellEffectKind::CounterTargetAbility
                if matches!(context, EffectContext::Spell | EffectContext::Ability) =>
            {
                let (group_index, group_max) = counter_target_ability_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                )?;
                let target_group_index = Some(group_index);
                let target_group_max = Some(group_max);

                if target_group_index.is_none() || target_group_max != Some(1) {
                    return Err(
                        "CounterTargetAbility requires one optional or required single-target group"
                            .into(),
                    );
                }
                effect.validate(context)?;
                Ok(vec![ResultType::CounteredAbilitySource {
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }])
            }
            SpellEffectKind::CounterTargetAbility => Err(
                "CounterTargetAbility in a resolution program requires a spell or ability owner".into(),
            ),
            // CR 113.6m: the owning triggered ability's validation admits this leaf only from a
            // graveyard source zone; activated Programs reject it (their entry pairs with a cost).
            SpellEffectKind::PutAbilitySourceOntoBattlefield { .. }
            | SpellEffectKind::PutAbilitySourceOntoBattlefieldTappedAndAttacking
                if context == EffectContext::Ability =>
            {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // CR 702.174j. The face's gift links decide where the one gift instruction stands.
            SpellEffectKind::GiveGift { .. } if context == EffectContext::Spell => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::RevealTopCardToHand if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(vec![ResultType::RevealedCardReceipt])
            }
            SpellEffectKind::RevealTopCardToHand => {
                Err("RevealTopCardToHand in a resolution program requires an ability".into())
            }
            SpellEffectKind::RevealUntilArtifact if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(vec![ResultType::Count(CountResultKind::RevealedPrefix)])
            }
            SpellEffectKind::JoinForces => {
                effect.validate(context)?;
                Ok(vec![ResultType::Count(CountResultKind::JoinForcesManaPaid)])
            }
            SpellEffectKind::ManifestDread if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(vec![ResultType::ManifestedPermanent {
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }])
            }
            SpellEffectKind::ManifestDread => {
                Err("ManifestDread in a resolution program requires an ability-owned trigger".into())
            }
            SpellEffectKind::AttachEquipment {
                equipment: EffectSubject::Source,
                creature: EffectSubject::PreviousEffectObject,
            } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::ManifestedPermanent {
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                        }
                    )
                })?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::AttachEquipment {
                equipment: EffectSubject::Source,
                creature: EffectSubject::PreviousEffectObjects,
            } if context == EffectContext::Ability => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::CreatedTokenBatch {
                            cardinality: Cardinality { min: 0, max: None },
                        }
                    )
                })?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::AttachEquipment {
                equipment: EffectSubject::PreviousEffectObject,
                creature: EffectSubject::Chosen(filter),
            } => {
                let (group_index, _group_max) = chosen_optional_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Target,
                    "AttachEquipment",
                )?;
                let target_group_index = Some(group_index);
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::PermanentSelection {
                            chooser: PlayerRecipient::Controller,
                            filter,
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                        } if is_equipment_attach_filter(filter)
                    )
                })?;
                validate_equipment_selection_input(
                    effect,
                    dependency.slot,
                    steps,
                    &compiler.slots,
                    target_group_index,
                )?;

                effect.validate(context)?;
                validate_program_target_filter(filter, "AttachEquipment creature target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::Untap {
                subject: EffectSubject::Chosen(filter),
            } => {
                if matches!(context, EffectContext::Spell | EffectContext::Ability) {
                    let (_group_index, _group_max) = chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "chosen creature effect",
                    )?;
                }

                effect.validate(context)?;
                validate_program_target_filter(filter, "Untap target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::PumpTarget {
                subject: EffectSubject::Chosen(filter),
                ..
            } => {
                if matches!(context, EffectContext::Spell | EffectContext::Ability) {
                    let (_group_index, _group_max) = chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "chosen creature effect",
                    )?;
                }

                effect.validate(context)?;
                validate_program_target_filter(filter, "PumpTarget target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::PumpTarget {
                subject: EffectSubject::Source,
                ..
            } if context == EffectContext::Ability => {
                if matches!(
                    effect,
                    EffectOp::PumpTarget {
                        scale: Some(crate::PtScale {
                            basis: crate::PtScaleBasis::Amount(Amount::Count(
                                CountExpression::ProgramInputCount
                            )),
                            ..
                        }),
                        ..
                    }
                ) {
                    admitted_program_input_count = true;
                    dependency.require(&|actual| matches!(actual, ResultType::Count(_)))?;
                }
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::DamageAttackedPlayerOrPlaneswalker { amount }
                if context == EffectContext::Ability =>
            {
                if matches!(amount, Amount::Count(CountExpression::ProgramInputCount)) {
                    admitted_program_input_count = true;
                    dependency.require(&|actual| matches!(actual, ResultType::Count(_)))?;
                }
                effect.validate(context)?;
                validate_program_amount(amount)?;
                Ok(Vec::new())
            }
            SpellEffectKind::AttachEquipment { .. } => Err(
                "AttachEquipment in a resolution program requires Source and PreviousEffectObject"
                    .into(),
            ),
            // "Exile X target creature cards from graveyards." (Foggy Swamp Visions)
            SpellEffectKind::MoveGraveyardCards {
                destination: GraveyardDestination::Exile,
                linked_exile_id: None,
                entry_modifiers,
                modified_cards: None,
                one_to_battlefield: None,
                attached_to: None,
                ..
            } if context == EffectContext::Spell && entry_modifiers.is_empty() => {
                let reference = single_instruction_target_binding(
                    &instruction.id,
                    &compiler.target_references,
                    ProgramTargetRole::Target,
                    "MoveGraveyardCards Exile",
                )?;
                effect.validate(context)?;
                Ok(vec![ResultType::TargetCardResultCohort {
                    action: CardResultAction::Exile,
                    cardinality: Cardinality { min: 0, max: None },
                    target_group_index: reference.target_group_index,
                }])
            }
            SpellEffectKind::MoveGraveyardCards {
                filter,
                destination: GraveyardDestination::Exile,
                linked_exile_id,
                entry_modifiers,
                modified_cards: None,
                one_to_battlefield: None,
                attached_to: None,
            } if context == EffectContext::Ability => {
                let (group_index, group_max) = ability_graveyard_exile_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                )?;
                let target_group_index = Some(group_index);
                let target_group_max = Some(group_max);
                if result_bind_count != 1 {
                    return Err(format!("ability_program MoveGraveyardCards Exile instruction '{}' must bind its single typed result", instruction.id));
                }

                let target_group_index = target_group_index.ok_or_else(|| {
                    "ability_program MoveGraveyardCards Exile requires one explicit Target binding"
                        .to_string()
                })?;
                let max = target_group_max.ok_or_else(|| {
                    "ability_program graveyard Exile result requires a validated target group"
                        .to_string()
                })?;
                if linked_exile_id.is_some() || !entry_modifiers.is_empty() {
                    return Err(
                        "ability_program MoveGraveyardCards Exile does not support linked exile or entry modifiers".into(),
                    );
                }
                if filter.mana_value_less_than_trigger_object {
                    return Err(
                        "ability_program MoveGraveyardCards Exile cannot depend on a trigger object"
                            .into(),
                    );
                }
                effect.validate(context)?;
                Ok(vec![ResultType::TargetCardResultCohort {
                    action: CardResultAction::Exile,
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(max),
                    },
                    target_group_index,
                }])
            }
            SpellEffectKind::MoveGraveyardCards {
                filter,
                destination: GraveyardDestination::Battlefield { tapped: false },
                linked_exile_id: None,
                entry_modifiers,
                modified_cards: None,
                one_to_battlefield: None,
                attached_to: None,
            } if context == EffectContext::Ability => {
                let (group_index, group_max) = ability_graveyard_battlefield_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                )?;
                let target_group_index = Some(group_index);
                let target_group_max = Some(group_max);

                if target_group_index.is_none() || target_group_max != Some(1) {
                    return Err("ability_program graveyard Battlefield requires one explicit singleton Target binding".into());
                }
                if *filter
                    != (super::GraveyardFilter {
                        card: Some(ZoneCardFilter {
                            card_type: Some(CardTypeFilter::Artifact),
                            ..Default::default()
                        }),
                        ..Default::default()
                    })
                    || !entry_modifiers.is_empty()
                {
                    return Err("ability_program graveyard Battlefield supports only an unmodified artifact card from the controller's graveyard".into());
                }
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // "Return target creature card from your graveyard to the battlefield. Then if that
            // creature ...": the result names the exact permanent that entered (CR 400.7j).
            SpellEffectKind::MoveGraveyardCards {
                destination: GraveyardDestination::Battlefield { .. },
                linked_exile_id: None,
                entry_modifiers,
                one_to_battlefield: None,
                attached_to: None,
                ..
            } if context == EffectContext::Spell && entry_modifiers.is_empty() => {
                chosen_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Target,
                    "spell_program graveyard Battlefield",
                )?;
                effect.validate(context)?;
                Ok(vec![ResultType::PermanentSelection {
                    chooser: PlayerRecipient::Controller,
                    filter: Box::new(ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        ..ObjectFilter::default()
                    }),
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }])
            }
            // "You may [pay a cost]. If you do, return target ... card from your graveyard to your
            // hand" (Toph, Hardheaded Teacher; Eternal Taskmaster; Veinwitch Coven).
            SpellEffectKind::MoveGraveyardCards {
                destination: GraveyardDestination::Hand,
                linked_exile_id: None,
                entry_modifiers,
                modified_cards: None,
                one_to_battlefield: None,
                attached_to: None,
                ..
            } if context == EffectContext::Ability && entry_modifiers.is_empty() => {
                chosen_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Target,
                    "ability_program graveyard Hand",
                )?;
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::MoveGraveyardCards { .. } => Err(
                "MoveGraveyardCards in a resolution program supports only targeted ability-owned graveyard Exile, an ability's single-target return to hand, the singleton artifact Battlefield profile, or a spell's single-target Battlefield return".into(),
            ),
            SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            } if context == EffectContext::Ability
                && filter.as_ref()
                    == &(ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        permanent_types: vec![super::PermanentTypeFilter::Artifact],
                        ..ObjectFilter::default()
                    }) =>
            {
                effect.validate(context)?;
                validate_program_target_filter(filter, "Destroy target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
            } if context == EffectContext::Spell => {
                let target_group_index = Some(spell_destroy_target_group(
                    &instruction.id,
                    &compiler.target_references,
                )?);
                if result_bind_count != 1 {
                    return Err(format!(
                        "spell_program Destroy instruction '{}' must bind its single typed result",
                        instruction.id
                    ));
                }

                let target_group_index = target_group_index.ok_or_else(|| {
                    "spell_program Destroy requires exactly one explicit Subject target binding"
                        .to_string()
                })?;
                effect.validate(context)?;
                validate_program_target_filter(filter, "Destroy target")?;
                Ok(vec![ResultType::TargetCardResultCohort {
                    action: CardResultAction::Destroy,
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                    target_group_index,
                }])
            }
            SpellEffectKind::PutInOwnersLibrary {
                subject: EffectSubject::Chosen(filter),
                ..
            } => {
                chosen_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Subject,
                    "PutInOwnersLibrary",
                )?;
                effect.validate(context)?;
                validate_program_target_filter(filter, "PutInOwnersLibrary target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::PutInOwnersLibrary {
                subject: EffectSubject::AttachedObject,
                placement: super::LibraryPlacement::Shuffle,
            } if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // CR 400.7 / 608.2b: "put this permanent on top of its owner's library" names the
            // exact source incarnation the ability came from. The runtime moves that object
            // only while its zone-change generation is current; a source that already left the
            // battlefield stays where it went (Sensei's Divining Top ruling 2016-06-08). Shuffle
            // is excluded: CR 701.24c would still shuffle a departed source's owner's library,
            // which a single-object placement cannot express.
            SpellEffectKind::PutInOwnersLibrary {
                subject: EffectSubject::Source,
                placement,
            } if context == EffectContext::Ability
                && *placement != super::LibraryPlacement::Shuffle =>
            {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::PutInOwnersLibrary { .. } => Err(
                "PutInOwnersLibrary in a resolution program supports a bound single chosen target, an ability-owned Source placed without shuffling, or an ability-owned AttachedObject Shuffle".into(),
            ),
            SpellEffectKind::Destroy { .. } if context == EffectContext::Spell => Err(
                "spell_program Destroy requires a chosen permanent target with one explicit Subject binding".into(),
            ),
            SpellEffectKind::Destroy { .. } => Err(
                "Destroy in an ability program supports only a chosen Artifact permanent target".into(),
            ),
            SpellEffectKind::ChooseHandCards { count, target, .. }
                if context == EffectContext::Spell =>
            {
                let target_group_index = Some(spell_hand_discard_target_group(
                    &instruction.id,
                    &compiler.target_references,
                )?);
                if result_bind_count != 1 {
                    return Err(format!("spell_program ChooseHandCards instruction '{}' must bind its single typed result", instruction.id));
                }

                if !is_private_affected_player_discard_profile(effect) {
                    return Err(
                        "ChooseHandCards in spell_program supports only a positive, unfiltered, nonoptional affected-player discard from one default AnyPlayer or OpponentPlayer target".into(),
                    );
                }
                let target_group_index = target_group_index.ok_or_else(|| {
                    "spell_program ChooseHandCards requires exactly one explicit Target binding"
                        .to_string()
                })?;
                effect.validate(context)?;
                validate_program_target_filter(target, "ChooseHandCards target")?;
                Ok(vec![ResultType::TargetCardResultCohort {
                    action: CardResultAction::Discard,
                    cardinality: Cardinality {
                        min: 0,
                        max: amount_upper_bound(count),
                    },
                    target_group_index,
                }])
            }
            SpellEffectKind::ChooseHandCards { .. } => Err(
                "ChooseHandCards in a resolution program supports only the exact spell target-discard profile".into(),
            ),
            // The Gitrog, Ravenous Ride: "draw X cards, ... where X is the sacrificed creature's
            // power."
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                ..
            } if effect
                .previous_effect_card_result_characteristic_sum()
                .is_some() =>
            {
                require_card_result_characteristic_sum_input(
                    effect,
                    &mut dependency,
                    &compiler.slots,
                )?;
                effect.validate(context)?;
                Ok(vec![ResultType::DrawReceipt {
                    who: PlayerRecipient::Controller,
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            // "For each of those opponents who didn't discard a card with mana value 4 or greater,
            // draw a card" (Hollow Marauder).
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Count(CountExpression::ProgramInputPlayerCount { outcome: filter }),
            } => {
                admitted_program_input_count = true;
                dependency.require_player_outcomes(*filter)?;
                effect.validate(context)?;
                Ok(vec![ResultType::DrawReceipt {
                    who: PlayerRecipient::Controller,
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            SpellEffectKind::Draw { who, count } => {
                if let PlayerRecipient::ProgramInputPlayers(filter) = who {
                    dependency.require_player_outcome_entries(*filter)?;
                    if !matches!(count, Amount::Fixed(_)) {
                        return Err("a ProgramInputPlayers Draw requires a fixed count".into());
                    }
                }
                if let EffectOp::Draw { count, .. } = authored_effect {
                    if count.card_result_filter().is_some() || count.uses_bound_card_result_count() {
                        dependency.require(&|actual| {
                            matches!(
                                actual,
                                ResultType::DiscardResult { .. }
                                    | ResultType::CardResultCohort {
                                        action: CardResultAction::Sacrifice,
                                        ..
                                    }
                            )
                        })?;
                    } else if *who == PlayerRecipient::EachPlayer
                        && matches!(count, Amount::Count(CountExpression::ProgramInputCount))
                    {
                        admitted_program_input_count = true;
                        dependency.require(&|actual| {
                            matches!(
                                actual,
                                ResultType::Count(CountResultKind::JoinForcesManaPaid)
                            )
                        })?;
                    }
                }
                validate_program_draw_result_count_input(effect, dependency.slot, &compiler.slots)?;
                if matches!(
                    who,
                    PlayerRecipient::AffectedPlayer
                        | PlayerRecipient::EachOtherPlayerThanAffectedPlayer
                ) {
                    required_inputs.insert(ProgramRequiredInput::TriggerAffectedPlayer);
                }

                effect.validate(context)?;
                if matches!(who, PlayerRecipient::TargetedPlayer { .. }) {
                    chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "Draw by a targeted player",
                    )?;
                }
                validate_program_draw_recipient(
                    *who,
                    context,
                    count.card_result_filter().is_some(),
                    matches!(count, Amount::Count(CountExpression::ProgramInputCount)),
                )?;
                if matches!(count, Amount::Count(CountExpression::ProgramInputCount)) {
                    if *who != PlayerRecipient::EachPlayer {
                        return Err(
                            "ProgramInputCount Draw input requires the EachPlayer recipient".into(),
                        );
                    }
                    validate_program_amount(count)?;
                } else if count.card_result_filter().is_some() {
                    // The exact count shape and explicitly bound result slot are checked
                    // together during block compilation.
                    if program_draw_result_count_profile(count).is_none() {
                        return Err(
                            "Program Draw result counts support only a direct count, an affected-player count, or a per-player maximum".into(),
                        );
                    }
                } else {
                    validate_program_amount(count)?;
                    validate_program_live_amount("Draw count", count)?;
                }
                // Replacement effects may expand the committed draw cohort, so the authored count
                // does not bound the receipt.
                Ok(vec![ResultType::DrawReceipt {
                    who: *who,
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            SpellEffectKind::Scry { count, .. } => {
                validate_program_live_amount("Scry count", count)?;
                // CR 701.22b: scry 0 is no scry event. Legacy Scry rejects a useless literal zero,
                // but Programs admit it as a resultless no-op, as they do a live count that
                // resolves to zero. Keep the ordinary validator for every other count.
                if !matches!(count, Amount::Fixed(0)) {
                    effect.validate(context)?;
                }
                Ok(Vec::new())
            }
            SpellEffectKind::Investigate { count, who } => {
                // CR 701.16a: each action creates one Clue. A parked Clue entry resumes through
                // the same parked-stack completion as CreateTokens and publishes the same batch.
                effect.validate(context)?;
                if *who != PlayerRecipient::Controller {
                    return Err(
                        "Investigate in a resolution program supports only the controller".into(),
                    );
                }
                validate_program_amount(count)?;
                validate_program_live_amount("Investigate count", count)?;
                Ok(vec![ResultType::CreatedTokenBatch {
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            SpellEffectKind::LookTopCardMayMove { .. } => {
                effect.validate(context)?;
                if context != EffectContext::Spell {
                    return Err("LookTopCardMayMove in a CardProgram is spell-only".into());
                }
                // This fixed one-card optional look has no typed output. Its exact top-card identity,
                // filter, and private choice are owned by the resolution continuation.
                Ok(Vec::new())
            }
            SpellEffectKind::LookChooseToHand {
                count,
                filter,
                min,
                max,
                reveal,
                bottom_order,
            } => {
                effect.validate(context)?;
                validate_program_amount(count)?;
                if context != EffectContext::Spell {
                    return Err("LookChooseToHand in spell_program is spell-only".into());
                }
                if filter.is_some()
                    || *reveal
                    || *bottom_order != LibraryBottomOrder::Chosen
                    || *min == 0
                    || min != max
                {
                    return Err(
                        "LookChooseToHand in spell_program requires an exact positive unfiltered, unrevealed, chosen-order selection".into(),
                    );
                }
                Ok(Vec::new())
            }
            SpellEffectKind::GainLife { amount, .. } => {
                if let EffectOp::GainLife { amount, who } = authored_effect {
                    if *who != PlayerRecipient::Controller
                        && !matches!(who, PlayerRecipient::ControllerOfTargetGroup { .. })
                        && *who != PlayerRecipient::ProgramInputPlayer
                    {
                        validate_program_recipient(*who, context, "GainLife recipient")?;
                    }
                    if effect
                        .previous_effect_card_result_characteristic_sum()
                        .is_some()
                    {
                        require_card_result_characteristic_sum_input(
                            effect,
                            &mut dependency,
                            &compiler.slots,
                        )?;
                    } else if amount.card_result_filter().is_some() {
                        dependency.require(&|actual| {
                            matches!(
                                actual,
                                ResultType::CardResultCohort {
                                    action: CardResultAction::Mill,
                                    ..
                                } | ResultType::TargetCardResultCohort {
                                    action: CardResultAction::Discard,
                                    ..
                                }
                            )
                        })?;
                    } else if amount.uses_bound_card_result_count() {
                        dependency.require(&|actual| {
                            matches!(
                                actual,
                                ResultType::CardResultCohort { .. }
                                    | ResultType::TargetCardResultCohort { .. }
                                    | ResultType::LinkedExileCardResultCohort { .. }
                                    | ResultType::CastPaymentCohort { .. }
                                    | ResultType::DiscardResult { .. }
                            )
                        })?;
                    }
                }
                validate_program_gain_life_result_count_input(
                    effect,
                    dependency.slot,
                    &compiler.slots,
                )?;

                if amount.card_result_characteristic_sum().is_some() {
                    effect.validate(context)?;
                } else if amount.card_result_filter().is_some() {
                    if program_gain_life_result_count_profile(amount).is_none() {
                        return Err("Program GainLife result counts support only a direct result count or one positive zero-constant affine term".into());
                    }
                    // The one-term affine form is proven by its typed producer contract;
                    // ordinary effect validation continues to reject arbitrary affine result leaves.
                    if matches!(amount, Amount::Count(CountExpression::CardsMatchingResult { .. })) {
                        effect.validate(context)?;
                    }
                } else {
                    effect.validate(context)?;
                    validate_program_amount(amount)?;
                    validate_program_live_amount("GainLife amount", amount)?;
                }
                Ok(Vec::new())
            }
            SpellEffectKind::LoseLife {
                amount: LifeAmount::RevealedCardManaValue,
                who: PlayerRecipient::EachOpponent | PlayerRecipient::Controller,
            } if context == EffectContext::Ability => {
                dependency.require(&|actual| matches!(actual, ResultType::RevealedCardReceipt))?;
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::LoseLife {
                amount: LifeAmount::RevealedCardManaValue,
                ..
            } => Err(
                "LoseLife(RevealedCardManaValue) requires an ability resolution program with a Controller or EachOpponent recipient"
                    .into(),
            ),
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Fixed(_),
                who: PlayerRecipient::ProgramInputPlayer,
            } if context == EffectContext::Spell => {
                // #529 counter-drain cohort (Countersquall, Undermine, Psychic Barrier, Punish
                // Ignorance): the controller captured for the legal stack
                // target by the bound CounterTargetSpell, even when that spell can't be countered.
                admitted_program_input_player = true;
                dependency.require(&|actual| matches!(actual, ResultType::TargetedSpellController))?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            // "Each opponent who can't loses 3 life" (Entropic Battlecruiser).
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Fixed(_),
                who: PlayerRecipient::ProgramInputPlayers(filter),
            } => {
                dependency.require_player_outcome_entries(*filter)?;
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::LoseLife { amount, who }
                if matches!(amount, LifeAmount::Fixed(_))
                    && (*who == PlayerRecipient::EachOpponent
                        || (*who == PlayerRecipient::Controller
                            && matches!(context, EffectContext::Spell | EffectContext::Ability))) =>
            {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // "Target opponent loses N life unless they ...": the same target made this
            // program's Choose, which `validate_targeted_player_damage_pairs` checks.
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Fixed(amount),
                who:
                    PlayerRecipient::TargetedPlayer {
                        kind: TargetKind::OpponentPlayer,
                        ..
                    },
            } if *amount > 0 => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // Ninja's Blades: "That player loses life equal to the discarded card's mana value."
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Amount(_),
                who,
            } if effect
                .previous_effect_card_result_characteristic_sum()
                .is_some() =>
            {
                if *who == PlayerRecipient::AffectedPlayer {
                    required_inputs.insert(ProgramRequiredInput::TriggerAffectedPlayer);
                }
                require_card_result_characteristic_sum_input(
                    effect,
                    &mut dependency,
                    &compiler.slots,
                )?;
                effect.validate(context)?;
                validate_program_recipient(*who, context, "LoseLife recipient")?;
                Ok(Vec::new())
            }
            SpellEffectKind::LoseLife { .. } => Err(
                "LoseLife in a resolution program supports a bound card-result characteristic sum for the Controller or an ability's AffectedPlayer, a fixed EachOpponent amount, a fixed Controller amount on a spell or ability program, a positive fixed amount for the OpponentPlayer target that made its Choose, or a fixed ProgramInputPlayer amount on a spell program".into(),
            ),
            SpellEffectKind::Blight { .. } => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::Proliferate => {
                effect.validate(context)?;
                match result_bind_count {
                    0 => Ok(Vec::new()),
                    1 => Ok(vec![ResultType::ProliferatedPermanentCohort {
                        cardinality: Cardinality { min: 0, max: None },
                    }]),
                    _ => Err("Program Proliferate may bind at most one permanent cohort result".into()),
                }
            }
            SpellEffectKind::ChooseProliferatedPermanents => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::ProliferatedPermanentCohort {
                            cardinality: Cardinality { min: 0, max: None },
                        }
                    )
                })?;
                validate_proliferated_choice_input(effect, dependency.slot, steps, &compiler.slots)?;

                if context != EffectContext::Spell {
                    return Err(
                        "ChooseProliferatedPermanents is supported only in a spell Program".into(),
                    );
                }
                Ok(vec![ResultType::ProliferatedPermanentSelection {
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            SpellEffectKind::PhaseOut {
                subject: EffectSubject::PreviousEffectObjects,
            } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::ProliferatedPermanentSelection {
                            cardinality: Cardinality { min: 0, max: None },
                        }
                    )
                })?;
                validate_proliferated_phase_out_input(effect, dependency.slot, steps, &compiler.slots)?;

                if context != EffectContext::Spell {
                    return Err(
                        "Program PhaseOut of selected proliferated permanents is spell-only".into(),
                    );
                }
                Ok(Vec::new())
            }
            SpellEffectKind::PhaseOut { .. } => Err(
                "PhaseOut in a CardProgram supports only the typed Proliferate selection form".into(),
            ),
            // "Creatures target player controls get +1/+1 and gain haste" (Grub's Command). A mass
            // pump's bonus is fixed here; a scaled one stays in effect lists.
            SpellEffectKind::GrantKeywordsAll { .. } | SpellEffectKind::PumpAll { scale: None, .. } => {
                effect.validate(context)?;
                if effect.targeted_mass_scope().is_some() {
                    chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "a TargetedPlayer creature scope",
                    )?;
                }
                Ok(Vec::new())
            }
            SpellEffectKind::RemoveAllAbilities {
                subject: EffectSubject::PreviousEffectObject,
                duration: ResolvingEffectDuration::WhileSourceOnBattlefield,
            } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::CounteredAbilitySource {
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                        }
                    )
                })?;

                if context != EffectContext::Ability {
                    return Err("effect is not in the resolution-program operation whitelist".into());
                }
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::PreviousEffectObject,
                ..
            } if context == EffectContext::Spell => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::PermanentSelection {
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                            ..
                        }
                    )
                })?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::GrantKeywords {
                subject: EffectSubject::PreviousEffectObject,
                ..
            } => {
                Err("GrantKeywords(PreviousEffectObject) in a resolution program is spell-only".into())
            }
            SpellEffectKind::RemoveAbilitiesAll { .. } => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // The permanents actually destroyed this way, whoever controlled them. Each entry's
            // affected player is the card's owner, whose graveyard received it.
            SpellEffectKind::DestroyAll { .. } => {
                effect.validate(context)?;
                Ok(vec![ResultType::CardResultCohort {
                    action: CardResultAction::Destroy,
                    who: PlayerRecipient::EachPlayer,
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            SpellEffectKind::CreateReflexiveTrigger { .. } => {
                effect.validate(context)?;
                if matches!(effect, SpellEffectKind::CreateReflexiveTrigger { ability, .. }
                    if ability.targeting.as_ref().is_some_and(|targeting| {
                        targeting.groups.iter().any(super::TargetGroupDef::reads_x)
                    }))
                    && !compiler.pays_x
                {
                    return Err("a reflexive target group limited by X must follow a payment of {X}".into());
                }
                if effect.targets_affected_player() {
                    required_inputs.insert(ProgramRequiredInput::TriggerAffectedPlayer);
                }
                if is_performed_reflexive_consumer(effect) {
                    dependency
                        .require(&is_performed_action_receipt)
                        .map_err(|error| {
                            format!(
                                "CreateReflexiveTrigger(when: Performed) needs a performed-action receipt (counter placement, token creation, your own discard, sacrifice or mill): {error}"
                            )
                        })?;
                }
                if matches!(
                    effect,
                    SpellEffectKind::CreateReflexiveTrigger {
                        when: Some(super::ResolutionReceiptCondition::DiscardedCard { .. }),
                        ..
                    }
                ) {
                    dependency
                        .require(&|actual| matches!(actual, ResultType::DiscardResult { .. }))
                        .map_err(|error| {
                            format!(
                                "CreateReflexiveTrigger(when: DiscardedCard) needs your own discard: {error}"
                            )
                        })?;
                }
                validate_program_reflexive_trigger(effect)?;
                Ok(Vec::new())
            }
            SpellEffectKind::Discard { who, quantity } => {
                if *who == PlayerRecipient::AffectedPlayer {
                    required_inputs.insert(ProgramRequiredInput::TriggerAffectedPlayer);
                }

                effect.validate(context)?;
                let player_set_discard = context == EffectContext::Ability
                    && matches!(
                        *who,
                        PlayerRecipient::EachOpponent | PlayerRecipient::EachPlayer
                    )
                    && matches!(quantity, super::DiscardQuantity::Exact(1));
                let spell_each_player_discard = context == EffectContext::Spell
                    && *who == PlayerRecipient::EachPlayer
                    && matches!(
                        quantity,
                        super::DiscardQuantity::AnyNumber | super::DiscardQuantity::All
                    );
                let targeted_discard = matches!(who, PlayerRecipient::TargetedPlayer { .. });
                // "Any number of target opponents each discard a card" (Hollow Marauder) asks every
                // target; any other quantity reads one player from the group.
                let mut plural_discard = false;
                if targeted_discard && effect.targeted_scope_is_plural() {
                    let reference = single_instruction_target_binding(
                        &instruction.id,
                        &compiler.target_references,
                        ProgramTargetRole::Target,
                        "Discard by targeted players",
                    )?;
                    plural_discard = compiler
                        .targeting
                        .and_then(|targeting| {
                            targeting.groups.get(reference.target_group_index as usize)
                        })
                        .is_some_and(|group| group.max != 1);
                } else if targeted_discard {
                    chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "Discard by a targeted player",
                    )?;
                }
                // "Each opponent who can't discards a card" (Momentum Breaker).
                let outcome_filter = match (who, quantity) {
                    (
                        PlayerRecipient::ProgramInputPlayers(filter),
                        super::DiscardQuantity::Exact(_),
                    ) => Some(*filter),
                    _ => None,
                };
                let outcome_discard = outcome_filter.is_some();
                if let Some(filter) = outcome_filter {
                    dependency.require_player_outcomes(filter)?;
                }
                if !player_set_discard
                    && !spell_each_player_discard
                    && !targeted_discard
                    && !outcome_discard
                {
                    validate_program_recipient(*who, context, "Discard recipient")?;
                }
                let optional_payment = matches!(quantity, super::DiscardQuantity::OptionalExact(_));
                let mut results = vec![ResultType::DiscardResult {
                    who: *who,
                    cardinality: Cardinality {
                        min: 0,
                        // Player-set recipients contribute one choice per applicable player to a
                        // combined typed cohort, so the per-player Exact(1) count is not an
                        // aggregate upper bound.
                        max: if player_set_discard || outcome_discard || plural_discard {
                            None
                        } else {
                            discard_upper_bound(quantity)
                        },
                    },
                    optional_payment,
                }];
                if result_bind_count >= 2 {
                    if !matches!(quantity, super::DiscardQuantity::Exact(_)) {
                        return Err(
                            "Discard publishes player outcomes only for an exact quantity".into(),
                        );
                    }
                    results.push(ResultType::PlayerOutcomes {
                        discarded_cards: true,
                        repeated: false,
                    });
                }
                Ok(results)
            }
            SpellEffectKind::ChoosePermanents {
                chooser,
                filter,
                max,
                constraints,
                ..
            } => {
                let target_group_index = if context == EffectContext::Ability
                    && targeted_opponent_singleton_choice_group(effect).is_some()
                {
                    let (group_index, _group_max) = chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "ChoosePermanents targeted-opponent choice",
                    )?;
                    Some(group_index)
                } else {
                    None
                };

                effect.validate(context)?;
                let targeted_group = targeted_opponent_singleton_choice_group(effect);
                if targeted_group.is_some() && context != EffectContext::Ability {
                    return Err(
                        "targeted-opponent ChoosePermanents is supported only on an ability program"
                            .into(),
                    );
                }
                if targeted_group.is_none() {
                    if *chooser != PlayerRecipient::EachPlayer {
                        validate_program_controller(*chooser, "ChoosePermanents chooser")?;
                    }
                } else if target_group_index != targeted_group {
                    return Err(
                        "targeted-opponent ChoosePermanents must bind its player target to the authored target group"
                            .into(),
                    );
                }
                validate_program_choice_filter(filter, context)?;
                let references_no_target = constraints.iter().all(|constraint| {
                    matches!(
                        constraint,
                        PermanentChoiceConstraint::AmongTriggerObjects
                            | PermanentChoiceConstraint::CanBecomeSuspected
                    )
                });
                if constraints.contains(&PermanentChoiceConstraint::AmongTriggerObjects) {
                    if context != EffectContext::Ability {
                        return Err(
                            "a choice among trigger objects requires a triggered ability".into(),
                        );
                    }
                    required_inputs.insert(ProgramRequiredInput::TriggerObjectGroup);
                }
                if !(references_no_target || equipment_choice_target(effect).is_some()) {
                    return Err("ChoosePermanents constraints are not supported in spell_program without typed object references".into());
                }
                // Selection can be limited by the live candidate set, even when the authored minimum
                // is larger.
                Ok(vec![ResultType::PermanentSelection {
                    chooser: *chooser,
                    filter: Box::new(filter.clone()),
                    cardinality: Cardinality {
                        min: 0,
                        // Each player chooses up to `max`, and the result holds all of them.
                        max: (*chooser != PlayerRecipient::EachPlayer).then_some(*max),
                    },
                }])
            }
            SpellEffectKind::UntapChosenPermanents | SpellEffectKind::CloakChosenPermanents => {
                dependency
                    .require(&|actual| matches!(actual, ResultType::PermanentSelection { .. }))?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::TapChosenPermanents => {
                dependency
                    .require(&|actual| matches!(actual, ResultType::PermanentSelection { .. }))?;
                validate_tap_chosen_permanents_input(effect, dependency.slot, steps, &compiler.slots)?;

                effect.validate(context)?;
                Ok(vec![ResultType::Count(CountResultKind::TappedPermanents)])
            }
            SpellEffectKind::Untap {
                subject: EffectSubject::PreviousEffectObject,
            } => {
                dependency
                    .require(&|actual| matches!(actual, ResultType::PermanentSelection { .. }))?;
                validate_search_result_input(
                    effect,
                    dependency.slot,
                    &compiler.search_result_slots,
                    &compiler.slots,
                )?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::SelectHandCards {
                count,
                ordered,
                prompt,
            } => {
                count.validate_effect(context)?;
                validate_program_live_amount("SelectHandCards count", count)?;
                if prompt.trim().is_empty() {
                    return Err("SelectHandCards requires a nonempty prompt".into());
                }
                Ok(vec![ResultType::HandSelection {
                    cardinality: Cardinality {
                        min: 0,
                        max: amount_upper_bound(count),
                    },
                    ordered: *ordered,
                }])
            }
            SpellEffectKind::Mill { count, who } => {
                if *who == PlayerRecipient::AffectedPlayer {
                    required_inputs.insert(ProgramRequiredInput::TriggerAffectedPlayer);
                }

                effect.validate(context)?;
                if matches!(who, PlayerRecipient::TargetedPlayer { .. }) {
                    chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "Mill by a targeted player",
                    )?;
                } else {
                    validate_program_recipient(*who, context, "Mill recipient")?;
                }
                validate_program_amount(count)?;
                Ok(vec![ResultType::CardResultCohort {
                    action: CardResultAction::Mill,
                    who: *who,
                    cardinality: Cardinality {
                        min: 0,
                        max: amount_upper_bound(count),
                    },
                }])
            }
            effect if is_search_result_behold_consumer(effect) => {
                dependency
                    .require(&|actual| matches!(actual, ResultType::PermanentSelection { .. }))?;
                validate_search_result_input(
                    effect,
                    dependency.slot,
                    &compiler.search_result_slots,
                    &compiler.slots,
                )?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::SearchLibrary {
                mana_value_x: Some(_),
                ..
            } => Err("SearchLibrary mana_value_x works only in a spell's effect list".into()),
            SpellEffectKind::SearchLibrary {
                selection_bounds: Some(_),
                destination: SearchDestination::TopOfLibrary,
                conditional_destination: Some(_),
                ..
            } => validate_resultless_conditional_top_search(effect, context),
            SpellEffectKind::SearchLibrary {
                selection_bounds: Some(_),
                destination: SearchDestination::TopOfLibrary,
                ..
            } => validate_resultless_direct_top_library_search(effect, context),
            SpellEffectKind::SearchLibrary {
                selection_bounds: Some(_),
                destination: SearchDestination::Hand | SearchDestination::Graveyard,
                ..
            } => validate_resultless_direct_card_library_search(effect, context),
            SpellEffectKind::SearchLibrary {
                selection_bounds: Some(_),
                destination: SearchDestination::Battlefield { .. },
                ..
            } if effect
                .typed_resultful_battlefield_search_result_type()
                .is_some() =>
            {
                if result_bind_count == 0 {
                    validate_resultless_direct_battlefield_library_search(effect, context)
                } else {
                    validate_resultful_direct_battlefield_search(effect, context)
                }
            }
            SpellEffectKind::SearchLibrary {
                selection_bounds: Some(_),
                destination: SearchDestination::Battlefield { .. },
                ..
            } => validate_resultless_direct_battlefield_library_search(effect, context),
            SpellEffectKind::SearchLibrary {
                selection_bounds: Some(_),
                ..
            } => {
                if result_bind_count != 1 {
                    return Err(format!(
                        "instruction '{}' must bind its typed cohort result",
                        instruction.id
                    ));
                }
                validate_retained_library_search(effect, context)
            }
            SpellEffectKind::SearchLibrary { .. } => {
                Err("SearchLibrary in spell_program requires typed retained selection_bounds".into())
            }
            // Surveil N (Uncharted Voyage surveils 1, Drag the Canal surveils 2): the controller's
            // private top-N partition uses the same continuation for every positive count.
            SpellEffectKind::LibraryPartition {
                count: 1..,
                top_min: 0,
                top_max: None,
                kind: super::LibraryPartitionKind::Surveil,
            } => {
                effect.validate(context)?;
                Ok(vec![ResultType::Count(
                    CountResultKind::SurveilledCardsKeptOnTop,
                )])
            }
            SpellEffectKind::RevealCohort => {
                dependency.require(&|actual| matches!(actual, ResultType::FoundLibraryCohort))?;
                if result_bind_count != 1 {
                    return Err(format!(
                        "instruction '{}' must bind its typed cohort result",
                        instruction.id
                    ));
                }
                Ok(vec![ResultType::RevealedLibraryCohort])
            }
            SpellEffectKind::ChooseCohortPartition { chooser, selection } => {
                dependency.require(&|actual| matches!(actual, ResultType::RevealedLibraryCohort))?;
                if result_bind_count != 1 {
                    return Err(format!(
                        "instruction '{}' must bind its typed cohort result",
                        instruction.id
                    ));
                }

                let PlayerRecipient::TargetedPlayer { kind, .. } = chooser else {
                    return Err(
                        "ChooseCohortPartition requires a targeted player chooser in spell_program"
                            .into(),
                    );
                };
                if *kind != TargetKind::OpponentPlayer {
                    return Err(
                        "ChooseCohortPartition chooser must target an opponent in spell_program".into(),
                    );
                }
                match selection {
                    CohortPartitionSelection::ExactlyUpTo(limit) if *limit > 0 => {}
                    CohortPartitionSelection::ExactlyUpTo(_) => {
                        return Err("ChooseCohortPartition ExactlyUpTo limit must be positive".into())
                    }
                }
                Ok(vec![ResultType::CardPartition])
            }
            SpellEffectKind::MoveCohortPartition {
                selected_to,
                remainder_to,
            } => {
                dependency.require(&|actual| matches!(actual, ResultType::CardPartition))?;

                let valid_destination = |destination| {
                    matches!(
                        destination,
                        SearchDestination::Hand | SearchDestination::Graveyard
                    )
                };
                if !valid_destination(*selected_to)
                    || !valid_destination(*remainder_to)
                    || selected_to == remainder_to
                {
                    return Err(
                        "MoveCohortPartition requires distinct Hand or Graveyard destinations".into(),
                    );
                }
                Ok(Vec::new())
            }
            SpellEffectKind::ShuffleHandAndGraveyardIntoLibrary { .. } => {
                effect.validate(context)?;
                Ok(vec![ResultType::PlayerOutcomes {
                    discarded_cards: false,
                    repeated: false,
                }])
            }
            SpellEffectKind::ExileOwnersCardsWithSameName => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::CardResultCohort {
                            action: CardResultAction::ChooseCard,
                            cardinality: Cardinality { max: Some(1), .. },
                            ..
                        }
                    )
                })?;
                effect.validate(context)?;
                Ok(vec![ResultType::PlayerOutcomes {
                    discarded_cards: false,
                    repeated: true,
                }])
            }
            SpellEffectKind::DistributeCountersAmong { .. } => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ExileResolvingSpell if context == EffectContext::Spell => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ShuffleLibrary { who, .. } => {
                validate_program_controller(*who, "ShuffleLibrary recipient")?;
                Ok(Vec::new())
            }
            SpellEffectKind::ExileTopWithPlayPermission {
                player: PlayerRecipient::Controller,
                count,
                ..
            } if context == EffectContext::Spell
                && matches!(
                    count,
                    Amount::Fixed(1) | Amount::Count(CountExpression::ProgramInputCount)
                ) =>
            {
                if matches!(count, Amount::Count(_)) {
                    admitted_program_input_count = true;
                    dependency.require(&|actual| {
                        matches!(actual, ResultType::Count(CountResultKind::ExcessDamage))
                    })?;
                }
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ExileTopWithPlayPermission { .. } => Err(
                "ExileTopWithPlayPermission in a resolution program supports only one Controller card, or as many as a bound excess-damage count, on a spell".into(),
            ),
            SpellEffectKind::ChooseCard {
                filter,
                destination,
                count,
                chooser,
                linked_exile_id,
                ..
            } => {
                let targeted_group = targeted_opponent_card_choice_group(effect);
                if targeted_group.is_some() {
                    let (group_index, _) = chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "ChooseCard targeted-opponent choice",
                    )?;
                    if targeted_group != Some(group_index) {
                        return Err(
                            "targeted-opponent ChooseCard must bind its player target to the authored target group"
                                .into(),
                        );
                    }
                }
                if linked_exile_id.is_some() && context != EffectContext::Ability {
                    return Err("ChooseCard.linked_exile_id requires an ability".into());
                }
                if matches!(
                    effect,
                    EffectOp::ChooseCard {
                        source: ChooseCardSource::CardResultCohort { .. },
                        ..
                    }
                ) {
                    dependency.require(&|actual| {
                        matches!(
                            actual,
                            ResultType::CardResultCohort {
                                action: CardResultAction::Mill | CardResultAction::Destroy,
                                ..
                            }
                        )
                    })?;
                }

                effect.validate_choose_card()?;
                match destination {
                    super::GraveyardDestination::Hand
                    | super::GraveyardDestination::LibraryTop
                    | super::GraveyardDestination::LibraryBottom => {}
                    // Kaya, Spirits' Justice exiles one card. Several would each need the
                    // single-event exile path.
                    super::GraveyardDestination::Exile if *count == 1 => {}
                    // CR 110.4: only a permanent card can enter the battlefield; it enters
                    // under the instruction's controller (Avatar Destiny's "under your control").
                    super::GraveyardDestination::Battlefield { .. }
                        if filter.proves_permanent_cards() => {}
                    super::GraveyardDestination::Battlefield { .. } => {
                        return Err(
                            "ChooseCard onto the battlefield requires a filter that matches only permanent cards"
                                .into(),
                        )
                    }
                    super::GraveyardDestination::Exile => {
                        return Err(
                            "ChooseCard exiles exactly one card in a resolution program"
                                .into(),
                        )
                    }
                }
                // The chosen cards, or a completed empty choice. "If you don't" reads this receipt
                // (CR 118.12); binding it is optional, as for every result.
                Ok(vec![ResultType::CardResultCohort {
                    action: CardResultAction::ChooseCard,
                    who: *chooser,
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(*count),
                    },
                }])
            }
            SpellEffectKind::PutMilledCardsIntoHand { filter } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::CardResultCohort {
                            action: CardResultAction::Mill,
                            ..
                        }
                    )
                })?;
                filter.validate()?;
                Ok(Vec::new())
            }
            SpellEffectKind::ExileRandomGraveyardCard => Ok(vec![ResultType::CardResultCohort {
                action: CardResultAction::Exile,
                who: PlayerRecipient::Controller,
                cardinality: Cardinality {
                    min: 0,
                    max: Some(1),
                },
            }]),
            SpellEffectKind::AllowPlayingExiledCards { .. } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::CardResultCohort {
                            action: CardResultAction::Exile,
                            ..
                        }
                    )
                })?;
                Ok(Vec::new())
            }
            SpellEffectKind::PutSelectedHandCardsOnLibraryTop => {
                dependency.require(&|actual| {
                    matches!(actual, ResultType::HandSelection { ordered: true, .. })
                })?;
                Ok(Vec::new())
            }
            SpellEffectKind::DamageTarget { amount, target } => {
                effect.validate(context)?;
                if !matches!(amount, Amount::CastCost(_)) {
                    validate_program_amount(amount)?;
                }
                match amount {
                    Amount::Fixed(_) => {}
                    Amount::X if context == EffectContext::Spell => {}
                    // A live board count read as the instruction runs, such as Go Ninja Go's
                    // greatest power among creatures you control. Typed Program-input counts
                    // need an explicit binding and stay rejected here.
                    Amount::Count(count) if *count != CountExpression::ProgramInputCount => {}
                    // Torch the Tower: 3 damage instead of 2 if the spell was bargained.
                    Amount::CastCost(_) if context == EffectContext::Spell => {}
                    _ => {
                        return Err(
                            "DamageTarget amount must be fixed, a live count, or X or a cast cost on a resolving spell"
                                .into(),
                        )
                    }
                }
                validate_program_target_filter(target, "DamageTarget target")?;
                let mut results = vec![ResultType::DamagedPermanents];
                if result_bind_count >= 2 {
                    results.push(ResultType::Count(CountResultKind::ExcessDamage));
                }
                if result_bind_count >= 3 {
                    results.push(ResultType::Count(CountResultKind::ExcessDamageToCreatures));
                }
                Ok(results)
            }
            // CR 120.3: a sweep's receipt holds every permanent it actually damaged (Anger of
            // the Gods, Underworld Fires). Amounts stay fixed or the resolving spell's X.
            SpellEffectKind::DamageAll { amount, and_target, .. } => {
                effect.validate(context)?;
                if and_target.is_some() {
                    return Err("DamageAll and_target requires a direct effect list".into());
                }
                validate_program_amount(amount)?;
                match amount {
                    Amount::Fixed(_) => {}
                    Amount::X if context == EffectContext::Spell => {}
                    _ => {
                        return Err(
                            "DamageAll amount must be fixed or X on a resolving spell".into(),
                        )
                    }
                }
                Ok(vec![ResultType::DamagedPermanents])
            }
            // CR 614.1a: "if a creature dealt damage this way would die this turn, exile it
            // instead" watches the exact receipt members, never a target.
            SpellEffectKind::ExileIfWouldDieThisTurn {
                subject: super::ExileInsteadSubject::DealtDamageThisWay(filter),
            } => {
                dependency.require(&|actual| matches!(actual, ResultType::DamagedPermanents))?;
                super::ExileInsteadSubject::validate_receipt_filter(filter)?;
                Ok(Vec::new())
            }
            // "This creature deals damage equal to its power to each opponent who didn't"
            // (Osseous Sticktwister). The input slot holds the players, so the amount is live.
            SpellEffectKind::DamagePlayer {
                amount,
                who: PlayerRecipient::ProgramInputPlayers(filter),
            } => {
                dependency.require_player_outcomes(*filter)?;
                effect.validate(context)?;
                // An ability always has a source, read live or as it last existed (CR 608.2h).
                let source_characteristic = matches!(
                    amount,
                    Amount::Count(CountExpression::ObjectCharacteristic {
                        object: ConditionObjectRef::Source,
                        ..
                    })
                );
                if context != EffectContext::Ability || !source_characteristic {
                    validate_program_live_amount("DamagePlayer amount", amount)?;
                }
                Ok(Vec::new())
            }
            SpellEffectKind::DamagePlayer {
                amount,
                who: PlayerRecipient::Controller,
            } if matches!(amount, Amount::Count(CountExpression::ProgramInputCount)) => {
                admitted_program_input_count = true;

                dependency.require(&|actual| {
                    matches!(actual, ResultType::Count(CountResultKind::RevealedPrefix))
                })?;

                if context != EffectContext::Ability {
                    return Err(
                        "ProgramInputCount Controller DamagePlayer input is ability-only".into(),
                    );
                }
                effect.validate(context)?;
                validate_program_amount(amount)?;
                Ok(Vec::new())
            }
            // "Discard your hand. ... deals X damage to each opponent, where X is the number of
            // cards discarded this way" (Balin, Loremaster).
            SpellEffectKind::DamagePlayer {
                amount,
                who: PlayerRecipient::EachOpponent,
            } if matches!(
                amount,
                Amount::Count(CountExpression::CardsMatchingResult { .. })
            ) =>
            {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::DiscardResult {
                            who: PlayerRecipient::Controller,
                            ..
                        }
                    )
                })?;
                let expected = dependency
                    .slot
                    .and_then(|slot| compiler.slots.get(slot.0 as usize))
                    .map(|slot| project_bound_card_result_filter(slot, None))
                    .transpose()?;
                if amount.card_result_filter() != expected.as_ref() {
                    return Err(
                        "DamagePlayer EachOpponent result count must be every card its bound discard result holds"
                            .into(),
                    );
                }
                effect.validate(context)?;
                amount.validate()?;
                Ok(Vec::new())
            }
            SpellEffectKind::DamagePlayer {
                amount,
                who: PlayerRecipient::EachOpponent,
            } => {
                require_card_result_characteristic_sum_input(
                    effect,
                    &mut dependency,
                    &compiler.slots,
                )?;

                effect.validate(context)?;
                match amount {
                    Amount::Fixed(value) if *value > 0 => Ok(Vec::new()),
                    amount if amount.card_result_characteristic_sum().is_some() => {
                        amount.validate_effect(context)?;
                        Ok(Vec::new())
                    }
                    _ => Err(
                        "DamagePlayer EachOpponent in spell_program requires a positive fixed amount, a bound discard count or a typed card-result characteristic sum"
                            .into(),
                    ),
                }
            }
            SpellEffectKind::DamagePlayer {
                amount,
                who:
                    PlayerRecipient::TargetedPlayer {
                        kind: TargetKind::OpponentPlayer,
                        ..
                    },
            } => {
                require_card_result_characteristic_sum_input(
                    effect,
                    &mut dependency,
                    &compiler.slots,
                )?;

                effect.validate(context)?;
                match amount {
                    Amount::Fixed(value) if *value > 0 => Ok(Vec::new()),
                    amount if amount.card_result_characteristic_sum().is_some() => {
                        amount.validate_effect(context)?;
                        Ok(Vec::new())
                    }
                    _ => Err(
                        "DamagePlayer TargetedPlayer OpponentPlayer in spell_program requires a positive fixed amount or a typed card-result characteristic sum"
                            .into(),
                    ),
                }
            }
            SpellEffectKind::DamagePlayer {
                amount,
                who: PlayerRecipient::ControllerOfTargetGroup { .. },
            } => {
                if context != EffectContext::Spell {
                    return Err(
                        "DamagePlayer ControllerOfTargetGroup in spell_program is spell-only".into(),
                    );
                }
                effect.validate(context)?;
                validate_program_live_amount("DamagePlayer amount", amount)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CounterTargetSpell {
                unless_controller_pays,
                unless_controller_pays_by_cast_cost,
                ..
            } => {
                effect.validate(context)?;
                if unless_controller_pays_by_cast_cost.is_some() {
                    return Err(
                        "CounterTargetSpell cast-cost payment is outside the typed program input contract"
                            .into(),
                    );
                }
                if let Some(amount) = unless_controller_pays {
                    validate_program_live_amount("CounterTargetSpell payment", amount)?;
                }
                Ok(if unless_controller_pays.is_some() {
                    vec![ResultType::CounterPaymentOutcome]
                } else {
                    if result_bind_count == 0 {
                        Vec::new()
                    } else {
                        if result_bind_count != 1 || context != EffectContext::Spell {
                            return Err("nonpayment CounterTargetSpell may bind one TargetedSpellController result only in a spell Program".into());
                        }
                        vec![ResultType::TargetedSpellController]
                    }
                })
            }
            SpellEffectKind::ReturnTargetSpellToOwnersHand { .. } => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ReturnToOwnersHand { subject } => {
                if matches!(
                    subject,
                    EffectSubject::PreviousEffectObject | EffectSubject::PreviousEffectObjects
                ) {
                    dependency
                        .require(&|actual| matches!(actual, ResultType::PermanentSelection { .. }))?;
                    validate_return_to_owners_hand_input(effect, dependency.slot, &compiler.slots)?;
                }

                effect.validate(context)?;
                match subject {
                    super::EffectSubject::Chosen(filter) => {
                        validate_program_target_filter(filter, "ReturnToOwnersHand target")?;
                    }
                    super::EffectSubject::PreviousEffectObject
                    | super::EffectSubject::PreviousEffectObjects => {}
                    _ => {
                        return Err(
                            "ReturnToOwnersHand requires an owner-local chosen target or its exact typed selection input in a resolution program"
                                .into(),
                        );
                    }
                }
                Ok(Vec::new())
            }
            SpellEffectKind::ExilePermanents { subjects } => {
                if subjects.contains(&super::EffectSubject::PreviousEffectObjects) {
                    dependency.require(&|actual| {
                        matches!(actual, ResultType::PermanentSelection { .. })
                    })?;
                }
                effect.validate(context)?;
                Ok(vec![ResultType::ExiledCohort])
            }
            SpellEffectKind::ReturnExiledCohort { .. } => {
                dependency.require(&|actual| matches!(actual, ResultType::ExiledCohort))?;
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ShuffleNonlandPermanentsIntoOwnersLibraries { .. } => {
                let target_group_index = if context == EffectContext::Ability
                    && targeted_opponent_nonland_shuffle_group(effect).is_some()
                {
                    let (group_index, _group_max) = chosen_single_target_group(
                        &instruction.id,
                        &compiler.target_references,
                        compiler.targeting,
                        ProgramTargetRole::Target,
                        "ShuffleNonlandPermanentsIntoOwnersLibraries",
                    )?;
                    Some(group_index)
                } else {
                    None
                };

                effect.validate(context)?;
                if context != EffectContext::Ability
                    || targeted_opponent_nonland_shuffle_group(effect).is_none()
                    || target_group_index != targeted_opponent_nonland_shuffle_group(effect)
                {
                    return Err(
                        "ShuffleNonlandPermanentsIntoOwnersLibraries supports only its authored targeted-opponent ability group in a resolution program"
                            .into(),
                    );
                }
                Ok(Vec::new())
            }
            SpellEffectKind::ReturnAllToOwnersHand { .. } => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CreateTokens { count, who, .. } => {
                if *who == PlayerRecipient::ProgramInputPlayer {
                    admitted_program_input_player = true;
                    dependency
                        .require(&|actual| matches!(actual, ResultType::TargetedSpellController))?;
                }

                effect.validate(context)?;
                let supported_recipient = *who == PlayerRecipient::Controller
                    || (*who == PlayerRecipient::ProgramInputPlayer && context == EffectContext::Spell)
                    || (*who == PlayerRecipient::SourceController && context == EffectContext::Ability)
                    // "Its controller creates ..." reads the target's last-known controller
                    // (Unyielding Gatekeeper), so an earlier instruction may have moved it.
                    || (matches!(who, PlayerRecipient::ControllerOfTargetGroup { .. })
                        && context == EffectContext::Ability);
                if !supported_recipient {
                    return Err(
                        "CreateTokens supports controller-owned tokens, explicit ProgramInputPlayer tokens in a spell program, or SourceController or ControllerOfTargetGroup tokens on an ability program"
                            .into(),
                    );
                }
                validate_program_live_amount("CreateTokens count", count)?;
                // A dynamic count is read relative to the resolving controller ("your
                // graveyard"), so it is paired only with that controller's own tokens.
                if !matches!(count, Amount::Fixed(_)) && *who != PlayerRecipient::Controller {
                    return Err(
                        "a dynamic CreateTokens count requires Controller token creation".into(),
                    );
                }
                Ok(vec![ResultType::CreatedTokenBatch {
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            // CR 303.4i: the receipt holds only the tokens actually created, so "when you do"
            // stays silent when no host could be enchanted (Curse of the Werefox).
            SpellEffectKind::CreateAttachedTokens { attached_to, .. } => {
                effect.validate(context)?;
                match attached_to {
                    AttachedTokenHosts::Subject(EffectSubject::Chosen(filter)) => {
                        validate_program_target_filter(filter, "CreateAttachedTokens target")?;
                    }
                    AttachedTokenHosts::Subject(EffectSubject::Source)
                        if context == EffectContext::Ability => {}
                    AttachedTokenHosts::Each(_) => {}
                    AttachedTokenHosts::Subject(_) => {
                        return Err(
                            "CreateAttachedTokens in a resolution program supports chosen targets, the ability's source, or a creature scope"
                                .into(),
                        );
                    }
                }
                Ok(vec![ResultType::CreatedTokenBatch {
                    cardinality: Cardinality { min: 0, max: None },
                }])
            }
            SpellEffectKind::CreateTokenCopies {
                count, source, who, ..
            } => {
                if *who != PlayerRecipient::Controller {
                    return Err(
                        "CreateTokenCopies in a resolution program supports only its controller"
                            .into(),
                    );
                }
                if matches!(source, TokenCopySource::TriggerObject) {
                    required_inputs.insert(ProgramRequiredInput::TriggerObservedObject);
                }

                effect.validate(context)?;
                validate_program_amount(count)?;
                validate_program_live_amount("CreateTokenCopies count", count)?;
                match source {
                    super::TokenCopySource::Chosen(filter) => {
                        validate_program_target_filter(filter, "CreateTokenCopies target")?;
                    }
                    super::TokenCopySource::TriggerObject if context == EffectContext::Ability => {}
                    super::TokenCopySource::TriggerObject => {
                        return Err(
                            "TriggerObject token copies require an ability program owner".into(),
                        );
                    }
                    super::TokenCopySource::PreviousEffectObject { .. } => {
                        dependency.require(&|actual| {
                            matches!(
                                actual,
                                ResultType::PermanentSelection {
                                    cardinality: Cardinality { max: Some(1), .. },
                                    ..
                                }
                            )
                        })?;
                    }
                    super::TokenCopySource::ExiledCards => {
                        dependency.require(&|actual| {
                            matches!(
                                actual,
                                ResultType::CardResultCohort {
                                    action: CardResultAction::Exile,
                                    ..
                                } | ResultType::TargetCardResultCohort {
                                    action: CardResultAction::Exile,
                                    ..
                                }
                            )
                        })?;
                    }
                    super::TokenCopySource::Source | super::TokenCopySource::SourceCard => {
                        return Err(
                            "CreateTokenCopies source is not supported in a resolution program".into(),
                        );
                    }
                    super::TokenCopySource::LinkedExile { .. }
                        if context == EffectContext::Ability
                            && top_level_ability_id(&compiler.owner).is_some() => {}
                    super::TokenCopySource::LinkedExile { .. } => {
                        return Err(
                            "LinkedExile token copies require a top-level ability program owner".into(),
                        );
                    }
                }
                Ok(
                    if matches!(
                        source,
                        TokenCopySource::TriggerObject | TokenCopySource::LinkedExile { .. }
                    ) {
                        vec![ResultType::TokenCopyBatch]
                    } else {
                        Vec::new()
                    },
                )
            }
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(filter),
            } if context == EffectContext::Ability => {
                let (group_index, group_max) = chosen_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Target,
                    "Tap",
                )?;
                let target_group_index = Some(group_index);
                let target_group_max = Some(group_max);

                if target_group_index.is_none() || target_group_max != Some(1) {
                    return Err("Tap requires one required single-target group".into());
                }
                effect.validate(context)?;
                validate_program_target_filter(filter, "Tap target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::ShufflePermanentsIntoOwnersLibraries { subjects }
                if context == EffectContext::Ability =>
            {
                let (group_index, group_max) = chosen_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Target,
                    "ShufflePermanentsIntoOwnersLibraries",
                )?;
                let target_group_index = Some(group_index);
                let target_group_max = Some(group_max);

                let Some(filter) = single_source_chosen_shuffle_filter(subjects) else {
                    return Err(
                        "ShufflePermanentsIntoOwnersLibraries in a resolution program requires exactly Source and one Chosen permanent"
                            .into(),
                    );
                };
                if target_group_index.is_none() || target_group_max != Some(1) {
                    return Err(
                        "ShufflePermanentsIntoOwnersLibraries requires one required single-target group"
                            .into(),
                    );
                }
                effect.validate(context)?;
                validate_program_target_filter(filter, "ShufflePermanentsIntoOwnersLibraries target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::PutCounters {
                counter,
                count,
                subject: EffectSubject::Source,
                ..
            } if context == EffectContext::Ability => {
                effect.validate(context)?;
                validate_program_amount(count)?;
                counter.validate()?;
                Ok(vec![ResultType::CounterPlacementReceipt {
                    counter: *counter,
                    object: super::ConditionObjectRef::Source,
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }])
            }
            // CR 608.2c: "Create a token, then put counters on that token" reaches exactly the tokens
            // the bound instruction created (Outlaw Stitcher).
            SpellEffectKind::PutCounters {
                counter,
                count,
                subject: EffectSubject::PreviousEffectObjects,
            } => {
                dependency
                    .require(&|actual| matches!(actual, ResultType::CreatedTokenBatch { .. }))?;
                effect.validate(context)?;
                validate_program_amount(count)?;
                counter.validate()?;
                Ok(Vec::new())
            }
            // "Put a +1/+1 counter on a creature you control" with no target: the permanent this
            // resolution chose (Season of Gathering).
            SpellEffectKind::PutCounters {
                counter,
                count,
                subject: EffectSubject::PreviousEffectObject,
            } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::PermanentSelection {
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                            ..
                        }
                    )
                })?;
                effect.validate(context)?;
                validate_program_amount(count)?;
                counter.validate()?;
                Ok(Vec::new())
            }
            SpellEffectKind::PutCounters {
                count,
                subject: EffectSubject::Chosen(filter),
                ..
            } if matches!(context, EffectContext::Spell | EffectContext::Ability)
                && filter.all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature) =>
            {
                let (group_index, group_max) = chosen_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Target,
                    "PutCounters",
                )?;
                let target_group_index = Some(group_index);
                let target_group_max = Some(group_max);

                if target_group_index.is_none() || target_group_max != Some(1) {
                    return Err("PutCounters requires one required single-target group".into());
                }
                validate_program_live_amount("PutCounters count", count)?;
                effect.validate(context)?;
                validate_program_target_filter(filter, "PutCounters target")?;
                Ok(Vec::new())
            }
            // CR 701.60a: the suspect action on the ability's own source, on one optional or
            // required chosen permanent (Agrus Kos tests the same target before suspecting it), or
            // on the permanent an earlier instruction chose or returned (It Doesn't Add Up).
            SpellEffectKind::SetSuspected {
                subject: EffectSubject::Source,
                suspected,
            } if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(newly_suspected_result(*suspected))
            }
            SpellEffectKind::SetSuspected {
                subject: EffectSubject::PreviousEffectObject,
                suspected,
            } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::PermanentSelection {
                            cardinality: Cardinality { max: Some(1), .. },
                            ..
                        }
                    )
                })?;
                effect.validate(context)?;
                Ok(newly_suspected_result(*suspected))
            }
            SpellEffectKind::SetSuspected {
                subject: EffectSubject::Chosen(filter),
                suspected,
            } if filter.is_permanent_only() => {
                chosen_optional_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Subject,
                    "SetSuspected",
                )?;
                effect.validate(context)?;
                validate_program_target_filter(filter, "SetSuspected target")?;
                Ok(newly_suspected_result(*suspected))
            }
            SpellEffectKind::TurnFaceUp {
                subject: EffectSubject::Chosen(filter),
            } if filter.is_permanent_only() => {
                chosen_optional_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Subject,
                    "TurnFaceUp",
                )?;
                effect.validate(context)?;
                validate_program_target_filter(filter, "TurnFaceUp target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::RemoveAllCounters {
                counter,
                subject: EffectSubject::Source,
            } if context == EffectContext::Ability => {
                effect.validate(context)?;
                if let Some(counter) = counter {
                    counter.validate()?;
                }
                Ok(Vec::new())
            }
            SpellEffectKind::RemoveCounters {
                counter,
                count,
                subject: EffectSubject::Source,
            } if context == EffectContext::Ability && *count > 0 => {
                effect.validate(context)?;
                counter.validate()?;
                Ok(Vec::new())
            }
            SpellEffectKind::Exile {
                subject: EffectSubject::Chosen(filter),
                linked_exile_id: None,
            } if filter.is_permanent_only() => {
                let (group_index, group_max) = chosen_optional_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Subject,
                    "Exile",
                )?;
                let target_group_index = Some(group_index);
                let target_group_max = Some(group_max);

                if target_group_index.is_none() || target_group_max != Some(1) {
                    return Err(
                        "typed Exile result requires one optional or required target group".into(),
                    );
                }
                effect.validate(context)?;
                validate_program_target_filter(filter, "Exile target")?;
                let exiled_object = ResultType::ExiledObject {
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                };
                if result_bind_count == 2 {
                    Ok(vec![
                        exiled_object,
                        ResultType::TargetCardResultCohort {
                            action: CardResultAction::Exile,
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                            target_group_index: group_index,
                        },
                    ])
                } else {
                    Ok(vec![exiled_object])
                }
            }
            // The permanent an earlier choice selected: "target opponent exiles a nontoken creature
            // they control" (Azula, Cunning Usurper).
            SpellEffectKind::Exile {
                subject: EffectSubject::PreviousEffectObject,
                linked_exile_id: Some(_),
            } if context == EffectContext::Ability => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::PermanentSelection {
                            cardinality: Cardinality { max: Some(1), .. },
                            ..
                        }
                    )
                })?;
                validate_search_result_input(
                    effect,
                    dependency.slot,
                    &compiler.search_result_slots,
                    &compiler.slots,
                )?;
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::Exile {
                subject: EffectSubject::TriggerObject,
                linked_exile_id: Some(linked_exile_id),
            } if context == EffectContext::Ability
                && compiler.allow_trigger_object_linked_exile
                && compiler.allow_linked_exile_receipt =>
            {
                required_inputs.insert(ProgramRequiredInput::TriggerLinkedExileObject);

                effect.validate(context)?;
                let producer_ability_id =
                    top_level_ability_id(&compiler.owner)
                        .cloned()
                        .ok_or_else(|| {
                            "TriggerObject linked-exile receipt requires a top-level ability owner"
                                .to_string()
                        })?;
                Ok(vec![ResultType::TriggerObjectLinkedExileReceipt {
                    producer_ability_id,
                    linked_exile_id: linked_exile_id.clone(),
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }])
            }
            SpellEffectKind::Exile {
                subject: EffectSubject::TriggerObject,
                linked_exile_id: Some(_),
            } if context == EffectContext::Ability && compiler.allow_trigger_object_linked_exile => {
                required_inputs.insert(ProgramRequiredInput::TriggerLinkedExileObject);

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ReturnOtherLinkedExiledCards {
                producer_ability_id,
                linked_exile_id,
            } if context == EffectContext::Ability && compiler.allow_linked_exile_receipt => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::TriggerObjectLinkedExileReceipt {
                            producer_ability_id: receipt_producer,
                            linked_exile_id: receipt_link,
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                        } if receipt_producer == producer_ability_id
                            && receipt_link == linked_exile_id
                    )
                })?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ReturnOtherLinkedExiledCards { .. } => Err(
                "ReturnOtherLinkedExiledCards in a resolution program requires an explicitly bound matching TriggerObject linked-exile receipt from a top-level ability".into(),
            ),
            SpellEffectKind::ChooseLinkedExiledCard {
                producer_ability_id,
                linked_exile_id,
                destination: super::LinkedExiledCardDestination::OwnerGraveyard,
                optional: false,
                ..
            } if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(vec![ResultType::LinkedExileCardResultCohort {
                    producer_ability_id: producer_ability_id.clone(),
                    linked_exile_id: linked_exile_id.clone(),
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }])
            }
            SpellEffectKind::ChooseLinkedExiledCard { .. } => Err(
                "ChooseLinkedExiledCard in a resolution program requires a mandatory ability-owned OwnerGraveyard choice"
                    .into(),
            ),
            SpellEffectKind::PlayLinkedExiledCard {
                filter: None,
                play_kind: super::LinkedExiledCardPlayKind::Play,
                return_source_to_owner_hand_if_cast: false,
                ..
            } if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::PlayLinkedExiledCard { .. } => Err(
                "PlayLinkedExiledCard in a resolution program requires a resultless ability Play profile"
                    .into(),
            ),
            SpellEffectKind::Sacrifice {
                subject: EffectSubject::Source,
            } if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(vec![ResultType::CardResultCohort {
                    action: CardResultAction::Sacrifice,
                    who: PlayerRecipient::Controller,
                    cardinality: Cardinality {
                        min: 0,
                        max: Some(1),
                    },
                }])
            }
            // CR 701.21a: each affected player chooses and sacrifices permanents they control.
            // When several cards reach one graveyard at once, the CR 404.3 ordering continuation
            // resumes the parked Program with this receipt. The receipt is deliberately
            // unbounded so it never aliases the source-only sacrifice receipt that "sacrificed
            // this way" reflexive consumers require.
            SpellEffectKind::ChooseAndSacrifice {
                players, rounds, ..
            } => {
                effect.validate(context)?;
                let mut results = vec![ResultType::CardResultCohort {
                    action: CardResultAction::Sacrifice,
                    who: *players,
                    cardinality: Cardinality { min: 0, max: None },
                }];
                if result_bind_count >= 2 {
                    results.push(ResultType::PlayerOutcomes {
                        discarded_cards: false,
                        repeated: rounds.is_some(),
                    });
                }
                Ok(results)
            }
            SpellEffectKind::ApplyCombatRestriction {
                scope: super::CombatRestrictionScope::CreatedTokens,
                ..
            } => {
                dependency
                    .require(&|actual| matches!(actual, ResultType::CreatedTokenBatch { .. }))?;
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ApplyCombatRestriction {
                scope: super::CombatRestrictionScope::Source,
                restriction,
                ..
            } if context == EffectContext::Ability
                && restriction
                    == &(super::CombatRestriction {
                        cant_be_blocked: true,
                        ..Default::default()
                    }) =>
            {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::ApplyCombatRestriction {
                scope: super::CombatRestrictionScope::Chosen(filter),
                restriction,
                ..
            } if context == EffectContext::Spell
                && filter.all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
                && !restriction.is_empty() =>
            {
                let (_group_index, _group_max) = chosen_single_target_group(
                    &instruction.id,
                    &compiler.target_references,
                    compiler.targeting,
                    ProgramTargetRole::Target,
                    "ApplyCombatRestriction",
                )?;

                effect.validate(context)?;
                validate_program_target_filter(filter, "ApplyCombatRestriction target")?;
                Ok(Vec::new())
            }
            SpellEffectKind::ReturnTriggeredCard {
                reference: super::TriggeredCardReference::ExactTriggerObject,
                from,
                destination: super::TriggeredCardDestination::Battlefield,
                tapped: false,
                controller: super::ReturnController::Owner,
                entry_counters,
                set_types: None,
                suspected: false,
            } if context == EffectContext::Ability
                && !from.is_empty()
                && from.as_slice() == [super::EventZone::Exile]
                && entry_counters.is_empty() =>
            {
                required_inputs.insert(ProgramRequiredInput::CapturedTriggerObjectRef);

                effect.validate(context)?;
                Ok(Vec::new())
            }
            // CR 400.7: "return this card to its owner's hand" from the graveyard the source
            // reached after its trigger (Avatar Destiny, Endless Cockroaches). The resolver checks
            // the source's next zone-change generation, so a card that moved again stays put; the
            // hand move never suspends, so the Program continues in the same resolution.
            SpellEffectKind::ReturnTriggeredCard {
                reference: super::TriggeredCardReference::AbilitySource,
                from,
                destination: super::TriggeredCardDestination::Hand,
                tapped: false,
                entry_counters,
                set_types: None,
                suspected: false,
                ..
            } if context == EffectContext::Ability
                && from.as_slice() == [super::EventZone::Graveyard]
                && entry_counters.is_empty() =>
            {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // CR 400.7 / 111.8: "exile target ..., then return it (that card) to the battlefield
            // under its owner's (your) control." The return consumes the exact incarnation an
            // earlier Exile published; an empty or stale receipt returns nothing and nothing is
            // looked up again in the Exile zone.
            SpellEffectKind::ReturnTriggeredCard {
                reference: super::TriggeredCardReference::PreviousEffectObject,
                from,
                destination: super::TriggeredCardDestination::Battlefield,
                tapped: _,
                controller:
                    super::ReturnController::Owner | super::ReturnController::AbilityController,
                entry_counters,
                set_types: None,
                suspected: false,
            } if matches!(context, EffectContext::Spell | EffectContext::Ability)
                && from.as_slice() == [super::EventZone::Exile]
                && entry_counters.is_empty() =>
            {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::ExiledObject {
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                        }
                    )
                })?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CopyTriggeringActivatedAbility if context == EffectContext::Ability => {
                required_inputs.insert(ProgramRequiredInput::TriggerActivatedStackObject);

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CopyTriggeringActivatedAbility => {
                Err("CopyTriggeringActivatedAbility requires an ability-owned trigger Program".into())
            }
            SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost } => {
                required_inputs.insert(ProgramRequiredInput::TriggerAffectedPlayer);
                required_inputs.insert(ProgramRequiredInput::TriggerTargetingStackObject);

                if context != EffectContext::Ability {
                    return Err(
                        "CounterTriggeringStackObjectUnlessPays in a resolution program requires an ability-owned trigger"
                            .into(),
                    );
                }
                cost.validate_ward_cost().map_err(|reason| {
                    format!("CounterTriggeringStackObjectUnlessPays in a resolution program: {reason}")
                })?;
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CounterTriggeringStackObject => {
                required_inputs.insert(ProgramRequiredInput::TriggerAffectedPlayer);
                required_inputs.insert(ProgramRequiredInput::TriggerTargetingStackObject);
                if context != EffectContext::Ability {
                    return Err(
                        "CounterTriggeringStackObject requires an ability-owned trigger".into(),
                    );
                }
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // "Create a 1/1 red Goblin creature token. It gains haste until end of turn." (Krenko,
            // Baron of Tin Street), and the same for token copies (Flameshadow Conjuring).
            SpellEffectKind::ApplyPermanentModifier {
                subject: EffectSubject::PreviousEffectObjects,
                modifier: super::ResolvingPermanentModifier::GrantKeywords(_),
                ..
            } => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::TokenCopyBatch | ResultType::CreatedTokenBatch { .. }
                    )
                })?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CreateDelayedTrigger {
                subject: None,
                affected_player: Some(PlayerRecipient::ProgramInputPlayer),
                ..
            } if context == EffectContext::Spell => {
                admitted_program_input_player = true;

                dependency.require(&|actual| matches!(actual, ResultType::TargetedSpellController))?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CreateDelayedTrigger {
                subject: None,
                affected_player: None,
                ability,
            } if context == EffectContext::Spell
                || ability.trigger == super::TriggerCondition::AtEndOfCombat =>
            {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            SpellEffectKind::CreateDelayedTrigger { .. } if is_token_copy_batch_exile_schedule(effect) => {
                dependency.require(&|actual| matches!(actual, ResultType::TokenCopyBatch))?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            _ if is_exiled_object_delayed_consumer(effect) => {
                dependency.require(&|actual| {
                    matches!(
                        actual,
                        ResultType::ExiledObject {
                            cardinality: Cardinality {
                                min: 0,
                                max: Some(1),
                            },
                        }
                    )
                })?;

                effect.validate(context)?;
                Ok(Vec::new())
            }
            // "You may pay {1}{R}{G}. If you do, after this phase, there is an additional combat
            // phase" (Balthier and Fran).
            SpellEffectKind::AdditionalCombatPhase { .. } if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // CR 701.27: Avatar Aang transforms after a condition, or by choice at his upkeep.
            SpellEffectKind::ChangeSourceFace { .. } if context == EffectContext::Ability => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // Smuggler's Surprise: a modal spell whose other mode follows its milled cards. A limit
            // read from the trigger object stays with the ordinary effect-list owners.
            SpellEffectKind::PutPermanentFromHand {
                max_mana_value: None,
                up_to_count,
                ..
            } => {
                require_card_result_characteristic_sum_input(
                    effect,
                    &mut dependency,
                    &compiler.slots,
                )?;
                effect.validate(context)?;
                if effect
                    .previous_effect_card_result_characteristic_sum()
                    .is_none()
                {
                    validate_program_live_amount("PutPermanentFromHand up_to_count", up_to_count)?;
                }
                Ok(Vec::new())
            }
            SpellEffectKind::GrantKeywordsAllPermanents { .. } => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            // Zuko, Conflicted: one mode adds {R} after its controller loses 2 life.
            SpellEffectKind::AddMana { .. } => {
                effect.validate(context)?;
                Ok(Vec::new())
            }
            _ => Err("effect is not in the resolution-program operation whitelist".into()),
        }
    })();
    if effect.contains_program_input_player() && !admitted_program_input_player {
        return Err("ProgramInputPlayer is supported only by CreateTokens and CreateDelayedTrigger, or a fixed spell LoseLife, through a typed Program input".into());
    }
    if effect
        .result_consuming_amount()
        .is_some_and(Amount::uses_program_input_count)
        && !admitted_program_input_count
    {
        return Err(
            "ProgramInputCount is supported only by direct typed Count Program inputs".into(),
        );
    }
    dependency.finish()?;
    let result_types = result_types?;
    Ok(ValidatedOperation {
        effect: Box::new(lowered_effect),
        input: dependency.slot,
        result_types,
        required_inputs,
    })
}

/// "You may transform [this]. If you do, ...": the face change a branch begins with.
fn leading_face_change(body: &AuthoredBlock) -> Option<super::FaceChangeAction> {
    match &body.steps.first()?.kind {
        InstructionKind::Perform(effect) => match effect.as_ref() {
            SpellEffectKind::ChangeSourceFace { action } => Some(*action),
            _ => None,
        },
        _ => None,
    }
}

/// The only delayed trigger that watches a token-copy batch is the exact Flameshadow / Molten
/// Echoes exile. Keeping the input contract on the whole operation shape prevents a typed slot from
/// silently widening PreviousEffectObjects to arbitrary effect families.
fn is_token_copy_batch_exile_schedule(effect: &SpellEffectKind) -> bool {
    match effect {
        SpellEffectKind::CreateDelayedTrigger {
            subject: Some(EffectSubject::PreviousEffectObjects),
            affected_player: None,
            ability,
        } => {
            matches!(
                ability.trigger,
                super::TriggerCondition::AtBeginningOfNextEndStep
            ) && ability.effect.as_slice() == [SpellEffectKind::ExileObservedObjects]
                && ability.program.is_none()
                && ability.modal.is_none()
                && ability.targeting.is_none()
                && !ability.may
                && ability.intervening_if.is_none()
                && ability.while_condition.is_none()
                && !ability.triggers_only_once
                && ability.max_triggers_per_turn.is_none()
                && !ability.once_each_turn_action
        }
        _ => false,
    }
}

fn validate_program_controller(recipient: PlayerRecipient, role: &str) -> Result<(), String> {
    if recipient == PlayerRecipient::Controller {
        Ok(())
    } else {
        Err(format!(
            "{role} supports only the resolving spell controller in spell_program"
        ))
    }
}

fn validate_retained_library_search(
    effect: &SpellEffectKind,
    context: EffectContext,
) -> Result<Vec<ResultType>, String> {
    let SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter,
        mana_value_x: None,
        selection_constraint,
        slots,
        zones,
        destination,
        conditional_destination,
        shuffle,
        reveal,
        selection_bounds: Some(SearchSelectionBounds { min, max }),
    } = effect
    else {
        return Err("SearchLibrary requires typed retained selection_bounds".into());
    };
    if *max == 0 || min > max || *count != Amount::Fixed(*max) {
        return Err(
            "retained SearchLibrary bounds must satisfy 0 <= min <= max == count and count > 0"
                .into(),
        );
    }
    if *who != PlayerRecipient::Controller
        || *optional
        || filter.is_some()
        || !matches!(
            selection_constraint,
            None | Some(SearchSelectionConstraint::DifferentNames)
        )
        || !slots.is_empty()
        || *zones != SearchZoneSelection::Fixed(vec![CardSearchZone::Library])
        || *destination != SearchDestination::KeepInLibrary
        || conditional_destination.is_some()
        || *shuffle
        || *reveal
    {
        return Err(
            "retained SearchLibrary supports only a mandatory controller library search with fixed bounds, optional DifferentNames, and KeepInLibrary"
                .into(),
        );
    }

    // Reuse the ordinary direct-search validator for its shared positive-count and zone rules,
    // removing only the program-owned fields it intentionally rejects.
    let mut ordinary = effect.clone();
    if let SpellEffectKind::SearchLibrary {
        selection_bounds,
        selection_constraint,
        destination,
        ..
    } = &mut ordinary
    {
        *selection_bounds = None;
        if *selection_constraint == Some(SearchSelectionConstraint::DifferentNames) {
            *selection_constraint = None;
        }
        *destination = SearchDestination::Hand;
    }
    ordinary.validate(context)?;
    Ok(vec![ResultType::FoundLibraryCohort])
}

fn is_resultless_direct_search_base(effect: &SpellEffectKind) -> bool {
    let SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter,
        selection_constraint,
        slots,
        zones,
        conditional_destination,
        shuffle,
        selection_bounds,
        ..
    } = effect
    else {
        return false;
    };

    *who == PlayerRecipient::Controller
        && !*optional
        && *count == Amount::Fixed(1)
        && selection_constraint.is_none()
        && slots.is_empty()
        && *zones == SearchZoneSelection::Fixed(vec![CardSearchZone::Library])
        && conditional_destination.is_none()
        && *shuffle
        && resultless_search_bounds_match(filter, *selection_bounds)
}

fn resultless_search_bounds_match(
    filter: &Option<ZoneCardFilter>,
    selection_bounds: Option<SearchSelectionBounds>,
) -> bool {
    let min = if filter.is_some() { 0 } else { 1 };
    selection_bounds == Some(SearchSelectionBounds { min, max: 1 })
}

fn is_resultless_direct_top_library_search(effect: &SpellEffectKind) -> bool {
    let SpellEffectKind::SearchLibrary { destination, .. } = effect else {
        return false;
    };

    is_resultless_direct_search_base(effect) && *destination == SearchDestination::TopOfLibrary
}

fn validate_resultless_direct_top_library_search(
    effect: &SpellEffectKind,
    context: EffectContext,
) -> Result<Vec<ResultType>, String> {
    if !is_resultless_direct_top_library_search(effect) {
        return Err(
            "program direct TopOfLibrary SearchLibrary supports only a resultless controller search with a validated filter or None, fixed count 1, qualified/unrestricted bounds, and shuffle"
                .into(),
        );
    }

    validate_resultless_direct_search(effect, context)
}

/// A one-card search that ends in its searcher's hand or graveyard (CR 701.23): Demonic Tutor,
/// Lively Dirge.
fn is_resultless_direct_card_library_search(effect: &SpellEffectKind) -> bool {
    let SpellEffectKind::SearchLibrary { destination, .. } = effect else {
        return false;
    };

    is_resultless_direct_search_base(effect)
        && matches!(
            destination,
            SearchDestination::Hand | SearchDestination::Graveyard
        )
}

fn validate_resultless_direct_card_library_search(
    effect: &SpellEffectKind,
    context: EffectContext,
) -> Result<Vec<ResultType>, String> {
    if !is_resultless_direct_card_library_search(effect) {
        return Err(
            "program direct Hand or Graveyard SearchLibrary supports only a resultless controller search with a validated filter or None, fixed count 1, qualified/unrestricted bounds, and shuffle"
                .into(),
        );
    }

    // The authored bounds are consumed by this one-card movement. The normal direct effect
    // validator still checks the actor, filter, zone, count, and destination contracts.
    validate_resultless_direct_search(effect, context)
}

fn is_resultless_direct_battlefield_library_search(effect: &SpellEffectKind) -> bool {
    let SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter,
        mana_value_x: None,
        selection_constraint,
        slots,
        zones,
        destination,
        conditional_destination,
        shuffle: _,
        reveal,
        selection_bounds,
    } = effect
    else {
        return false;
    };

    let count_and_bounds_match = (*count == Amount::Fixed(1)
        && *selection_bounds == Some(SearchSelectionBounds { min: 0, max: 1 }))
        || (*count == Amount::Fixed(2)
            && *selection_bounds == Some(SearchSelectionBounds { min: 0, max: 2 }));

    *who == PlayerRecipient::Controller
        && !*optional
        && count_and_bounds_match
        && filter
            .as_ref()
            .is_some_and(ZoneCardFilter::proves_permanent_cards)
        && selection_constraint.is_none()
        && slots.is_empty()
        && *zones == SearchZoneSelection::Fixed(vec![CardSearchZone::Library])
        && *destination == (SearchDestination::Battlefield { tapped: true })
        && conditional_destination.is_none()
        && !*reveal
}

fn validate_resultless_direct_battlefield_library_search(
    effect: &SpellEffectKind,
    context: EffectContext,
) -> Result<Vec<ResultType>, String> {
    if !is_resultless_direct_battlefield_library_search(effect) {
        return Err(
            "program direct Battlefield SearchLibrary supports only a resultless controller search for permanent cards with count 1/bounds 0..1 or count 2/bounds 0..2, tapped destination, and no reveal"
                .into(),
        );
    }

    validate_resultless_direct_search(effect, context)
}

fn validate_resultless_direct_search(
    effect: &SpellEffectKind,
    context: EffectContext,
) -> Result<Vec<ResultType>, String> {
    // Program selection bounds belong to this typed resultless operation. Normalize only that
    // Program-owned field before applying the ordinary SearchLibrary validator.
    let mut ordinary = effect.clone();
    if let SpellEffectKind::SearchLibrary {
        selection_bounds, ..
    } = &mut ordinary
    {
        *selection_bounds = None;
    }
    ordinary.validate(context)?;
    Ok(Vec::new())
}

/// Keep conditional resultless search to the existing TopOfLibrary-to-tapped-Battlefield
/// transaction while validating its predicate through the same live condition domain as ProgramIf.
fn validate_resultless_conditional_top_search(
    effect: &SpellEffectKind,
    context: EffectContext,
) -> Result<Vec<ResultType>, String> {
    if !is_resultless_conditional_top_search(effect) {
        return Err(
            "program conditional TopOfLibrary SearchLibrary supports only a resultless controller BasicLand search to a tapped Battlefield destination, fixed count 1, bounds 0..1, reveal and shuffle"
                .into(),
        );
    }

    let SpellEffectKind::SearchLibrary {
        conditional_destination: Some(conditional_destination),
        ..
    } = effect
    else {
        unreachable!("the validated conditional search shape has a destination predicate")
    };
    validate_program_condition(&conditional_destination.condition)?;

    // Only Program-owned bounds are normalized away; all ordinary SearchLibrary validation
    // remains authoritative for this otherwise standard search.
    validate_resultless_direct_search(effect, context)
}

fn is_resultless_conditional_top_search(effect: &SpellEffectKind) -> bool {
    let SpellEffectKind::SearchLibrary {
        who,
        optional,
        count,
        filter,
        mana_value_x: None,
        selection_constraint,
        slots,
        zones,
        destination,
        conditional_destination,
        shuffle,
        reveal,
        selection_bounds,
    } = effect
    else {
        return false;
    };
    let basic_land = filter.as_ref().is_some_and(|filter| {
        filter
            == &ZoneCardFilter {
                card_type: Some(CardTypeFilter::BasicLand),
                ..ZoneCardFilter::default()
            }
    });
    let exact_conditional_destination = conditional_destination.as_ref().is_some_and(|actual| {
        actual.destination == (SearchDestination::Battlefield { tapped: true })
    });
    *who == PlayerRecipient::Controller
        && !*optional
        && *count == Amount::Fixed(1)
        && basic_land
        && selection_constraint.is_none()
        && slots.is_empty()
        && *zones == SearchZoneSelection::Fixed(vec![CardSearchZone::Library])
        && *destination == SearchDestination::TopOfLibrary
        && exact_conditional_destination
        && *shuffle
        && *reveal
        && *selection_bounds == Some(SearchSelectionBounds { min: 0, max: 1 })
}

fn validate_program_recipient(
    recipient: PlayerRecipient,
    context: EffectContext,
    role: &str,
) -> Result<(), String> {
    match recipient {
        PlayerRecipient::Controller => Ok(()),
        PlayerRecipient::AffectedPlayer if context == EffectContext::Ability => Ok(()),
        _ if context == EffectContext::Spell => Err(format!(
            "{role} supports only the resolving spell controller in spell_program"
        )),
        _ => Err(format!(
            "{role} uses a recipient outside the finite resolution-program input contract"
        )),
    }
}

fn validate_program_draw_recipient(
    recipient: PlayerRecipient,
    context: EffectContext,
    has_discard_result_count: bool,
    has_program_count_input: bool,
) -> Result<(), String> {
    if recipient == PlayerRecipient::EachPlayer
        && ((context == EffectContext::Spell && has_discard_result_count)
            || has_program_count_input)
    {
        return Ok(());
    }
    if recipient == PlayerRecipient::EachOtherPlayerThanAffectedPlayer
        && context == EffectContext::Ability
    {
        return Ok(());
    }
    if matches!(
        recipient,
        PlayerRecipient::ProgramInputPlayers(_) | PlayerRecipient::TargetedPlayer { .. }
    ) {
        return Ok(());
    }
    validate_program_recipient(recipient, context, "Draw recipient")
}

fn exact_source_counter_body(body: &AuthoredBlock) -> bool {
    if !body.yields.is_empty() {
        return false;
    }
    let [instruction] = body.steps.as_slice() else {
        return false;
    };
    if !instruction.bind.is_empty() || instruction.input.is_some() {
        return false;
    }
    let InstructionKind::Perform(effect) = &instruction.kind else {
        return false;
    };
    matches!(
        effect.as_ref(),
        SpellEffectKind::PutCounters {
            counter: _,
            count: Amount::Fixed(count),
            subject: EffectSubject::Source,
        } if *count > 0
    )
}

/// The compiled requirement of a branch already admitted by [`exact_source_counter_body`].
fn source_counter_requirement(body: &AuthoredBlock) -> CompiledChooseRequirement {
    let [Instruction {
        kind: InstructionKind::Perform(effect),
        ..
    }] = body.steps.as_slice()
    else {
        unreachable!("exact_source_counter_body admitted one Perform step");
    };
    let SpellEffectKind::PutCounters { count, subject, .. } = effect.as_ref() else {
        unreachable!("exact_source_counter_body admitted one PutCounters step");
    };
    CompiledChooseRequirement::CanReceiveCounters {
        subject: subject.clone(),
        count: count.clone(),
    }
}

fn is_trigger_object_linked_exile(effect: &SpellEffectKind) -> bool {
    matches!(
        effect,
        SpellEffectKind::Exile {
            subject: EffectSubject::TriggerObject,
            linked_exile_id: Some(_),
        }
    )
}

fn exact_trigger_object_linked_exile_body(body: &AuthoredBlock) -> bool {
    if !body.yields.is_empty() {
        return false;
    }
    let [instruction] = body.steps.as_slice() else {
        return false;
    };
    if !instruction.bind.is_empty() || instruction.input.is_some() {
        return false;
    }
    let InstructionKind::Perform(effect) = &instruction.kind else {
        return false;
    };
    is_trigger_object_linked_exile(effect.as_ref())
}

fn top_level_ability_id(owner: &ProgramOwnerId) -> Option<&AbilityId> {
    let ProgramOwnerId::Ability(definition) = owner else {
        return None;
    };
    let [ability_id] = definition.ability_path.as_slice() else {
        return None;
    };
    Some(ability_id)
}

fn is_linked_exile_receipt_body(body: &AuthoredBlock) -> bool {
    if !body.yields.is_empty() {
        return false;
    }
    let [producer_instruction, intervening @ .., consumer_instruction] = body.steps.as_slice()
    else {
        return false;
    };
    let InstructionKind::Perform(producer_effect) = &producer_instruction.kind else {
        return false;
    };
    if !is_trigger_object_linked_exile(producer_effect.as_ref()) {
        return false;
    }

    let InstructionKind::Perform(consumer_effect) = &consumer_instruction.kind else {
        return false;
    };
    if !matches!(
        consumer_effect.as_ref(),
        SpellEffectKind::ReturnOtherLinkedExiledCards { .. }
    ) {
        return false;
    }

    for intervening_instruction in intervening {
        let InstructionKind::Perform(intervening_effect) = &intervening_instruction.kind else {
            return false;
        };
        if !intervening_instruction.bind.is_empty()
            || intervening_instruction.input.is_some()
            || matches!(
                intervening_effect.as_ref(),
                SpellEffectKind::Exile { .. }
                    | SpellEffectKind::ReturnOtherLinkedExiledCards { .. }
            )
        {
            return false;
        }
    }

    true
}

fn validate_program_condition(condition: &GameCondition) -> Result<(), String> {
    match condition {
        GameCondition::ControllerLibraryEmpty => {}
        GameCondition::Quantity { count, .. } => validate_program_quantity(count, "condition")?,
        GameCondition::ObjectMatches {
            object: super::ConditionObjectRef::ChosenTarget { .. },
            filter,
        } => {
            filter.validate_characteristic_constraints()?;
        }
        GameCondition::ObjectControlledBy { .. } => {}
        // Turn history (raid), designations ("if you have an enduring story") and live comparisons
        // ("if an opponent controls more lands than you"): these read only the condition
        // controller and facts about each player, never a target, event or result.
        GameCondition::ForPlayers {
            players: super::ConditionPlayerSet::Relative(players),
            ..
        } => validate_program_relative_player_set(*players, "player-fact condition")?,
        GameCondition::AllOf(branches) | GameCondition::AnyOf(branches) => {
            for branch in branches {
                validate_program_condition(branch)?;
            }
        }
        _ => return Err(PROGRAM_CONDITION_UNSUPPORTED.into()),
    }
    condition.validate_live()
}

/// Ability Programs may inspect only a live source permanent, its own bounded counters, of one
/// kind (Replicating Ring) or in total (Twenty-Toed Toad), and its own designations (CR 701.60:
/// Repeat Offender's "if it's suspected").
/// Restricting every composite leaf to this family keeps these conditions independent of target,
/// event, and prior-result context.
fn is_ability_source_condition_family(condition: &GameCondition) -> bool {
    match condition {
        GameCondition::Quantity {
            count:
                CountExpression::SourceCounterCount { .. } | CountExpression::SourceTotalCounterCount,
            ..
        } => true,
        GameCondition::ObjectMatches {
            object: super::ConditionObjectRef::Source,
            filter,
        } => {
            filter.as_ref()
                == &ObjectFilter {
                    kind: TargetKind::AnyPermanent,
                    required_designations: filter.required_designations.clone(),
                    excluded_designations: filter.excluded_designations.clone(),
                    ..ObjectFilter::default()
                }
                && filter.validate_characteristic_constraints().is_ok()
        }
        GameCondition::AllOf(branches) | GameCondition::AnyOf(branches) => {
            !branches.is_empty() && branches.iter().all(is_ability_source_condition_family)
        }
        _ => false,
    }
}

const PROGRAM_CONDITION_UNSUPPORTED: &str = concat!(
    "If condition uses context outside the finite controller-hand/library, validated ",
    "graveyard and battlefield aggregate, relative-player fact, and ",
    "TargetSchema-validated singleton ChosenTarget condition set",
);

fn validate_program_relative_player_set(
    players: RelativePlayerSet,
    role: &str,
) -> Result<(), String> {
    match players {
        RelativePlayerSet::Controller | RelativePlayerSet::Opponents | RelativePlayerSet::All => {
            Ok(())
        }
        RelativePlayerSet::TargetedPlayer { .. } => Err(format!(
            "Program {role} cannot use TargetedPlayer without a resolved target-group binding"
        )),
    }
}

/// The single Program admission rule for a public quantity, shared by conditions and amounts.
/// A Program has no implicit target, trigger-recipient or result context: those inputs need an
/// explicit typed binding, so a quantity that reads one is rejected here.
fn validate_program_quantity(count: &CountExpression, role: &str) -> Result<(), String> {
    if role == "condition" && count.reads_trigger_object() {
        return Err(PROGRAM_CONDITION_UNSUPPORTED.into());
    }
    if count.references_observed_object() {
        return Err("event-observed condition requires a supplying trigger".into());
    }
    if count.references_targeted_player() {
        return Err(format!(
            "Program {role} quantity cannot use TargetedPlayer without a resolved target-group binding"
        ));
    }
    if count.references_affected_player()
        || count.references_observed_object()
        || count.references_chosen_target_player()
        || count.requires_source_context()
        // An exact object is read only through a typed binding: the TargetSchema binds each
        // `ChosenTarget` to one declared object target, and a trigger object is the
        // `TriggerBattlefieldObject` required input.
        || count.object_refs().iter().any(|object| {
            !matches!(
                object,
                ConditionObjectRef::ChosenTarget { .. } | ConditionObjectRef::TriggerObject
            )
        })
    {
        return Err(if role == "condition" {
            PROGRAM_CONDITION_UNSUPPORTED.into()
        } else {
            format!(
                "Program {role} cannot read a trigger player, chosen-target player or source; bind it explicitly"
            )
        });
    }
    count.validate_condition_quantity()
}

/// `effect.validate` has already checked the filter as a source-identified selection. Only an
/// ability has a source whose keyword payers can be chosen from.
fn validate_program_choice_filter(
    filter: &ObjectFilter,
    context: EffectContext,
) -> Result<(), String> {
    if filter.controller.requires_trigger_player() {
        return Err(
            "ChoosePermanents filter cannot use DefendingPlayer or AffectedPlayer in spell_program"
                .into(),
        );
    }
    if filter
        .excluded_objects
        .iter()
        .any(|excluded| *excluded != super::TargetObjectExclusion::Source)
    {
        return Err(
            "ChoosePermanents filter cannot use AttachedObject or TriggerObject in spell_program"
                .into(),
        );
    }
    if let Some(branches) = &filter.any_of {
        for branch in branches {
            validate_program_choice_filter(branch, context)?;
        }
    }
    match context {
        EffectContext::Ability => Ok(()),
        EffectContext::Spell => filter.validate_characteristic_constraints(),
    }
}

fn validate_program_tap_permanent_cost_filter(filter: &ObjectFilter) -> Result<(), String> {
    if filter.any_of.is_some() {
        return Err("filter cannot use any_of".into());
    }
    if filter.controller != super::TargetController::You {
        return Err("filter requires controller You".into());
    }
    if !matches!(filter.kind, TargetKind::Creature | TargetKind::AnyPermanent) {
        return Err("filter kind must be Creature or AnyPermanent".into());
    }
    if filter.has_source_relation() {
        return Err("filter cannot use excluded_objects or tapped_for_source_keyword".into());
    }
    filter.validate_characteristic_constraints()
}

fn program_sacrifice_has_any_of_branch_exclusions(filter: &ObjectFilter) -> bool {
    let Some(branches) = &filter.any_of else {
        return false;
    };

    branches.iter().any(|branch| {
        branch.has_source_relation() || program_sacrifice_has_any_of_branch_exclusions(branch)
    })
}

fn validate_program_target_filter(filter: &ObjectFilter, role: &str) -> Result<(), String> {
    if filter.controller.requires_trigger_player() {
        return Err(format!(
            "{role} cannot depend on a defending or affected player outside its typed program inputs"
        ));
    }
    if filter
        .excluded_objects
        .iter()
        .any(|excluded| *excluded != super::TargetObjectExclusion::Source)
    {
        return Err(format!(
            "{role} cannot depend on an attached or trigger object outside its typed program inputs"
        ));
    }
    if let Some(branches) = &filter.any_of {
        for branch in branches {
            validate_program_target_filter(branch, role)?;
        }
    }
    filter.validate_target_constraints()
}

/// The one Program admission rule for an instruction's amount. A literal, a public quantity
/// (Peer Past the Veil's distinct card types, Sorin's life aggregate, The Final Days' graveyard
/// count) or a bounded conditional or halved form of one is evaluated by the shared executor as
/// the instruction resolves. Quantities that read a trigger player, chosen target, source or an
/// earlier result need an explicit typed binding, which the caller's input branch owns.
fn validate_program_live_amount(role: &str, amount: &Amount) -> Result<(), String> {
    validate_program_amount(amount)?;
    match amount {
        Amount::Fixed(_) => Ok(()),
        _ if amount.uses_own_cast_mana() => Ok(()),
        Amount::Count(count) => validate_program_quantity(count, role),
        Amount::Conditional { condition, .. } => validate_program_condition(condition),
        Amount::DivideRoundedDown { amount, .. } => validate_program_live_amount(role, amount),
        _ => Err(format!(
            "{role} supports a fixed literal or a public quantity in a resolution program"
        )),
    }
}

fn validate_program_amount(amount: &Amount) -> Result<(), String> {
    if matches!(amount, Amount::Count(CountExpression::ProgramInputCount)) {
        return Ok(());
    }
    amount.validate_program_live()?;
    if amount.card_result_filter().is_some() {
        return Err("program amounts cannot read an implicit card result; result consumers require typed bindings".into());
    }
    match amount {
        Amount::Conditional { condition, .. } if condition.own_cast_mana_quantity().is_none() => {
            condition.validate_live()
        }
        Amount::DivideRoundedDown { amount, .. } => validate_program_amount(amount),
        _ => Ok(()),
    }
}

fn amount_upper_bound(amount: &Amount) -> Option<u32> {
    match amount {
        Amount::Fixed(value) => Some(*value),
        Amount::Conditional {
            when_true,
            otherwise,
            ..
        } => Some((*when_true).max(*otherwise)),
        Amount::DivideRoundedDown { amount, .. } => amount_upper_bound(amount),
        Amount::X | Amount::CastCost(_) | Amount::Count(_) | Amount::EventCount => None,
    }
}

fn discard_upper_bound(quantity: &super::DiscardQuantity) -> Option<u32> {
    match quantity {
        super::DiscardQuantity::Exact(count)
        | super::DiscardQuantity::OptionalExact(count)
        | super::DiscardQuantity::UpTo(count) => Some(*count),
        super::DiscardQuantity::AnyNumber | super::DiscardQuantity::All => None,
        super::DiscardQuantity::UnlessOne { count, .. } => Some(*count),
    }
}

#[cfg(test)]
mod result_type_join_tests {
    use super::{join_result_types, CardResultAction, Cardinality, ResultType};

    fn cohort(action: CardResultAction, target_group_index: u32) -> ResultType {
        ResultType::TargetCardResultCohort {
            action,
            cardinality: Cardinality {
                min: 0,
                max: Some(2),
            },
            target_group_index,
        }
    }

    #[test]
    fn targeted_card_cohort_joins_preserve_action_and_group_origin() {
        let exile = cohort(CardResultAction::Exile, 0);
        assert_eq!(
            join_result_types(&exile, &exile),
            Some(exile.clone()),
            "matching Exile cohorts from the same target group can join"
        );
        assert!(
            join_result_types(&exile, &cohort(CardResultAction::Exile, 1)).is_none(),
            "cohorts from different target groups cannot join"
        );
        assert!(
            join_result_types(&exile, &cohort(CardResultAction::Destroy, 0)).is_none(),
            "different card actions cannot join even when they share a target group"
        );
    }
}

#[cfg(test)]
mod scalar_program_input_tests {
    use super::*;

    fn ability_owner() -> ProgramOwnerId {
        ProgramOwnerId::ability(crate::AbilityDefinitionId {
            card_id: "scalar_fixture".into(),
            face_id: crate::CardFaceId::new("scalar_fixture_face").expect("valid face ID"),
            ability_path: vec![AbilityId::new("activated_01").expect("valid ability ID")],
        })
    }

    fn instruction(
        id: &str,
        bind: &[&str],
        input: Option<&str>,
        effect: SpellEffectKind,
    ) -> Instruction {
        Instruction {
            id: id.into(),
            bind: bind.iter().map(|name| (*name).into()).collect(),
            input: input.map(str::to_owned),
            kind: InstructionKind::Perform(Box::new(effect)),
        }
    }

    fn compile_ability(steps: Vec<Instruction>) -> Result<CompiledProgram, String> {
        CompiledProgram::compile(
            ability_owner(),
            EffectContext::Ability,
            &CardProgram {
                target_aliases: Vec::new(),
                body: AuthoredBlock {
                    steps,
                    yields: Vec::new(),
                },
                target_bindings: Vec::new(),
            },
        )
    }

    fn reveal_prefix() -> SpellEffectKind {
        SpellEffectKind::RevealUntilArtifact
    }

    #[test]
    fn payment_characteristic_sum_is_rejected_without_assuming_previous_effect() {
        let gain_life: SpellEffectKind = ron::from_str(
            "GainLife(amount: Count(CardResultCharacteristicSum(filter: (source: Payment, action: Mill, players: Controller), characteristic: ManaValue)))",
        ).expect("the malformed semantic profile still parses");
        let result = compile_ability(vec![
            instruction(
                "mill",
                &["milled"],
                None,
                SpellEffectKind::Mill {
                    count: Amount::Fixed(1),
                    who: PlayerRecipient::Controller,
                },
            ),
            instruction("gain", &[], Some("milled"), gain_life),
        ]);
        assert!(
            result.is_err(),
            "invalid payment mana-value sums must return an error"
        );
    }

    #[test]
    fn performed_action_amounts_need_the_receipt_that_created_their_reflexive_ability() {
        let compile = |quantity: &str, when: &str, action: &str, characteristic: &str| {
            let program: CardProgram = ron::from_str(&format!(
                r#"(body: (steps: [
                    (id: "discard", bind: ["discarded"], kind: Perform(Discard(who: Controller, quantity: {quantity}))),
                    (id: "reflexive", input: {input}, kind: Perform(CreateReflexiveTrigger(when: {when}, ability: (
                        ability_id: "reflexive_01", presentation: Fallback,
                        effect: [Mill(count: Count(CardResultCharacteristicSum(
                            filter: (source: PerformedAction, action: {action}, players: Controller),
                            characteristic: {characteristic},
                        )))],
                    )))),
                ]))"#,
                input = if when == "None" { "None" } else { r#"Some("discarded")"# },
            ))
            .unwrap();
            let owner = ProgramOwnerId::ability(crate::AbilityDefinitionId {
                card_id: "performed_action_fixture".into(),
                face_id: crate::CardFaceId::new("performed_action_fixture").unwrap(),
                ability_path: vec![crate::AbilityId::new("activated_01").unwrap()],
            });
            CompiledProgram::compile(owner, EffectContext::Ability, &program)
        };
        for quantity in ["Exact(1)", "OptionalExact(2)", "UpTo(2)", "AnyNumber"] {
            compile(quantity, "Some(Performed)", "Discard", "ManaValue")
                .unwrap_or_else(|error| panic!("{quantity}: {error}"));
        }
        for (quantity, when, action, characteristic, error) in [
            // A shortfall of a mandatory multi-card discard is not recorded (CR 609.3).
            (
                "Exact(2)",
                "Some(Performed)",
                "Discard",
                "ManaValue",
                "needs a discard",
            ),
            (
                "Exact(1)",
                "None",
                "Discard",
                "ManaValue",
                "only a reflexive ability",
            ),
            (
                "Exact(1)",
                "Some(Performed)",
                "Discard",
                "Power",
                "does not record",
            ),
            (
                "Exact(1)",
                "Some(Performed)",
                "Mill",
                "ManaValue",
                "does not record",
            ),
        ] {
            let actual = compile(quantity, when, action, characteristic).unwrap_err();
            assert!(
                actual.contains(error),
                "{quantity} {when} {action} {characteristic}: {actual}"
            );
        }

        // Outside such an ability nothing supplies the action.
        let mill = "Mill(count: Count(CardResultCharacteristicSum(filter: (source: PerformedAction, action: Discard, players: Controller), characteristic: ManaValue)))";
        let reflexive = |effect: &str| {
            format!(
                r#"CreateReflexiveTrigger(when: Some(Performed), ability: (ability_id: "reflexive_01", presentation: Fallback, effect: [{effect}]))"#
            )
        };
        for list in [
            mill.to_string(),
            reflexive(mill),
            reflexive(&reflexive(mill)),
        ] {
            let effect: SpellEffectKind = ron::from_str(&list).unwrap();
            let error = SpellEffectKind::validate_list(&[effect]).unwrap_err();
            assert!(error.contains("PerformedAction"), "{list}: {error}");
        }
        let nested: SpellEffectKind = ron::from_str(&reflexive(mill)).unwrap();
        assert!(SpellEffectKind::validate_reflexive_list(&[nested]).is_err());
    }

    #[test]
    fn a_discarded_card_type_gate_needs_your_own_bound_discard() {
        let compile = |action: &str, input: Option<&str>| {
            let reflexive = ron::from_str(
                r#"CreateReflexiveTrigger(when: Some(DiscardedCard(card_type: Nonland)), ability: (
                    ability_id: "reflexive_01", presentation: Fallback, effect: [GainLife(amount: 1)],
                ))"#,
            )
            .unwrap();
            compile_ability(vec![
                instruction("act", &["done"], None, ron::from_str(action).unwrap()),
                instruction("reflexive", &[], input, reflexive),
            ])
        };
        for quantity in ["Exact(1)", "OptionalExact(1)", "UpTo(2)"] {
            let discard = format!("Discard(who: Controller, quantity: {quantity})");
            compile(&discard, Some("done")).unwrap_or_else(|error| panic!("{quantity}: {error}"));
        }
        for (action, input, error) in [
            ("Mill(count: 1)", Some("done"), "needs your own discard"),
            (
                "Discard(quantity: Exact(2))",
                Some("done"),
                "needs a discard",
            ),
            (
                "Discard(quantity: Exact(1))",
                None,
                "needs a performed-action",
            ),
        ] {
            let actual = compile(action, input).unwrap_err();
            assert!(actual.contains(error), "{action}: {actual}");
        }

        // A flat effect list, including a reflexive ability's own, has no bound discard to read.
        let flat: [SpellEffectKind; 2] = ron::from_str(
            r#"(Discard(quantity: Exact(1)), CreateReflexiveTrigger(
                when: Some(DiscardedCard(card_type: Nonland)),
                ability: (ability_id: "reflexive_01", presentation: Fallback, effect: [GainLife(amount: 1)]),
            ))"#,
        )
        .unwrap();
        for error in [
            SpellEffectKind::validate_list(&flat).unwrap_err(),
            SpellEffectKind::validate_reflexive_list(&flat).unwrap_err(),
        ] {
            assert!(error.contains("requires a Program"), "{error}");
        }
    }

    #[test]
    fn discarded_mana_value_sum_needs_its_exact_bound_discard_result() {
        let compile_pair = |discarder: &str, characteristic: &str, who: &str, bound: bool| {
            let discard =
                ron::from_str(&format!("Discard(who: {discarder}, quantity: Exact(1))")).unwrap();
            let lose = ron::from_str(&format!(
                "LoseLife(amount: Amount(Count(CardResultCharacteristicSum(filter: (source: PreviousEffect, action: Discard, players: Controller), characteristic: {characteristic}))), who: {who})"
            ))
            .unwrap();
            compile_ability(vec![
                instruction("discard", &["discarded"], None, discard),
                instruction("lose", &[], bound.then_some("discarded"), lose),
            ])
        };
        let compiled = compile_pair("Controller", "ManaValue", "AffectedPlayer", true)
            .expect("Ninja's Blades");
        assert!(compiled
            .required_inputs
            .contains(&ProgramRequiredInput::TriggerAffectedPlayer));
        assert!(compile_pair("Controller", "ManaValue", "Controller", true).is_ok());
        for (discarder, characteristic, who, bound) in [
            ("Controller", "ManaValue", "AffectedPlayer", false),
            ("Controller", "Power", "AffectedPlayer", true),
            ("AffectedPlayer", "ManaValue", "Controller", true),
            ("Controller", "ManaValue", "TriggerObjectController", true),
        ] {
            assert!(
                compile_pair(discarder, characteristic, who, bound).is_err(),
                "{discarder} {characteristic} {who} {bound}"
            );
        }
    }

    #[test]
    fn restricted_program_capabilities_report_their_own_frame_requirement() {
        for (source, capability) in [
            ("EachOpponentMayScry(count: 1)", "EachOpponentMayScry"),
            (
                "ExileTargetAndCopyUnlessAura(subject: Chosen((kind: AnyPermanent)))",
                "ExileTargetAndCopyUnlessAura",
            ),
            (
                "CreateTokenCopies(count: 1, source: Source, copy_exception: Some((power: Some(1), toughness: Some(1))))",
                "CreateTokenCopies copy_exception",
            ),
        ] {
            let effect: SpellEffectKind = ron::from_str(source).expect("valid effect syntax");
            let error = compile_ability(vec![instruction("restricted", &[], None, effect)])
                .expect_err("these capabilities still require their direct ability frame");
            assert!(error.contains(capability), "{capability}: {error}");
        }
    }

    fn reveal_top_card() -> SpellEffectKind {
        SpellEffectKind::RevealTopCardToHand
    }

    fn lose_revealed_card_value() -> SpellEffectKind {
        SpellEffectKind::LoseLife {
            amount: LifeAmount::RevealedCardManaValue,
            who: PlayerRecipient::EachOpponent,
        }
    }

    fn join_forces() -> SpellEffectKind {
        SpellEffectKind::JoinForces
    }

    fn scry_zero() -> SpellEffectKind {
        SpellEffectKind::Scry {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(0),
        }
    }

    fn damage_input(who: PlayerRecipient) -> SpellEffectKind {
        SpellEffectKind::DamagePlayer {
            amount: Amount::Count(CountExpression::ProgramInputCount),
            who,
        }
    }

    fn draw_input(who: PlayerRecipient) -> SpellEffectKind {
        SpellEffectKind::Draw {
            who,
            count: Amount::Count(CountExpression::ProgramInputCount),
        }
    }

    fn source_pump_input() -> SpellEffectKind {
        SpellEffectKind::PumpTarget {
            power: 0,
            toughness: 0,
            scale: Some(crate::PtScale {
                basis: crate::PtScaleBasis::Amount(Amount::Count(
                    CountExpression::ProgramInputCount,
                )),
                power_per_unit: 1,
                toughness_per_unit: 0,
            }),
            subject: EffectSubject::Source,
        }
    }

    fn attacked_recipient_damage_input() -> SpellEffectKind {
        SpellEffectKind::DamageAttackedPlayerOrPlaneswalker {
            amount: Amount::Count(CountExpression::ProgramInputCount),
        }
    }

    fn choose_permanents(min: u32, max: u32) -> SpellEffectKind {
        SpellEffectKind::ChoosePermanents {
            chooser: PlayerRecipient::Controller,
            filter: ObjectFilter {
                kind: TargetKind::AnyPermanent,
                controller: super::super::TargetController::You,
                ..ObjectFilter::default()
            },
            min,
            max,
            constraints: Vec::new(),
        }
    }

    #[test]
    fn mandatory_permanent_selection_can_feed_chosen_tap_count() {
        let program = compile_ability(vec![
            instruction("choose", &["selected"], None, choose_permanents(1, 2)),
            instruction(
                "tap",
                &["count"],
                Some("selected"),
                SpellEffectKind::TapChosenPermanents,
            ),
        ])
        .expect("a valid mandatory permanent selection can feed a chosen tap");

        assert!(matches!(
            program.slots[0].result_type,
            ResultType::PermanentSelection {
                chooser: PlayerRecipient::Controller,
                // Runtime candidate shortages can produce an empty selection even though the
                // authored chooser asks for at least one when enough candidates exist.
                cardinality: Cardinality {
                    min: 0,
                    max: Some(2)
                },
                ..
            }
        ));
    }

    #[test]
    fn targeted_opponent_can_choose_permanents_for_a_chosen_tap_count() {
        let card_program = CardProgram {
            target_aliases: Vec::new(),
            body: AuthoredBlock {
                steps: vec![
                    instruction(
                        "choose",
                        &["selected"],
                        None,
                        SpellEffectKind::ChoosePermanents {
                            chooser: PlayerRecipient::TargetedPlayer {
                                group_index: 0,
                                kind: TargetKind::OpponentPlayer,
                            },
                            filter: ObjectFilter {
                                kind: TargetKind::AnyPermanent,
                                controller: super::super::TargetController::You,
                                ..ObjectFilter::default()
                            },
                            min: 1,
                            max: 1,
                            constraints: Vec::new(),
                        },
                    ),
                    instruction(
                        "tap",
                        &["count"],
                        Some("selected"),
                        SpellEffectKind::TapChosenPermanents,
                    ),
                ],
                yields: Vec::new(),
            },
            target_bindings: vec![ProgramTargetReference {
                instruction_id: "choose".into(),
                role: ProgramTargetRole::Target,
                target_group_index: 0,
            }],
        };
        let targeting = TargetingDef {
            groups: vec![super::super::TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: super::super::TargetChooser::Controller,
                min: 1,
                max: 1,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target opponent".into(),
                effect_indices: Vec::new(),
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };

        let program = CompiledProgram::compile_with_targeting(
            ability_owner(),
            EffectContext::Ability,
            &card_program,
            Some(&targeting),
        )
        .expect("the existing targeted-opponent chooser can feed a chosen tap");

        assert!(matches!(
            program.slots[0].result_type,
            ResultType::PermanentSelection {
                chooser: PlayerRecipient::TargetedPlayer {
                    group_index: 0,
                    kind: TargetKind::OpponentPlayer,
                },
                cardinality: Cardinality {
                    min: 0,
                    max: Some(1)
                },
                ..
            }
        ));
        assert_eq!(program.body.steps[1].input, Some(ResultSlotId(0)));
    }

    #[test]
    fn generic_count_inputs_feed_source_pump_and_attacked_recipient_damage() {
        let source_pump = compile_ability(vec![
            instruction("reveal", &["prefix"], None, reveal_prefix()),
            instruction("pump_source", &[], Some("prefix"), source_pump_input()),
        ])
        .expect("any dominating Count can scale a Source pump");
        assert_eq!(
            source_pump.slots[0].result_type,
            ResultType::Count(CountResultKind::RevealedPrefix)
        );
        assert_eq!(source_pump.body.steps[1].input, Some(ResultSlotId(0)));

        let attacked_damage = compile_ability(vec![
            instruction("join_forces", &["total"], None, join_forces()),
            instruction(
                "damage_attacked_recipient",
                &[],
                Some("total"),
                attacked_recipient_damage_input(),
            ),
        ])
        .expect("any dominating Count can set attack-recipient damage");
        assert_eq!(
            attacked_damage.slots[0].result_type,
            ResultType::Count(CountResultKind::JoinForcesManaPaid)
        );
        assert_eq!(attacked_damage.body.steps[1].input, Some(ResultSlotId(0)));
    }

    #[test]
    fn scalar_results_keep_their_producer_meaning_across_a_targetless_step() {
        let revealed = compile_ability(vec![
            instruction("reveal", &["prefix"], None, reveal_prefix()),
            instruction("intervening_noop", &[], None, scry_zero()),
            instruction(
                "damage",
                &[],
                Some("prefix"),
                damage_input(PlayerRecipient::Controller),
            ),
        ])
        .expect("RevealUntilArtifact count remains available across Scry(0)");
        assert_eq!(
            revealed.slots[0].result_type,
            ResultType::Count(CountResultKind::RevealedPrefix)
        );
        assert_eq!(revealed.body.steps[2].input, Some(ResultSlotId(0)));

        let joined = compile_ability(vec![
            instruction("join_forces", &["total"], None, join_forces()),
            instruction("intervening_noop", &[], None, scry_zero()),
            instruction(
                "draw",
                &[],
                Some("total"),
                draw_input(PlayerRecipient::EachPlayer),
            ),
        ])
        .expect("Join Forces total remains available across Scry(0)");
        assert_eq!(
            joined.slots[0].result_type,
            ResultType::Count(CountResultKind::JoinForcesManaPaid)
        );
        assert_eq!(joined.body.steps[2].input, Some(ResultSlotId(0)));
    }

    #[test]
    fn scalar_input_rejects_missing_and_wrong_producer_semantics() {
        let wrong_join_for_revealed_count = compile_ability(vec![
            instruction("join_forces", &["total"], None, join_forces()),
            instruction(
                "damage",
                &[],
                Some("total"),
                damage_input(PlayerRecipient::Controller),
            ),
        ]);
        assert!(wrong_join_for_revealed_count
            .unwrap_err()
            .contains("wrong type"));

        let wrong_reveal_for_join_count = compile_ability(vec![
            instruction("reveal", &["prefix"], None, reveal_prefix()),
            instruction(
                "draw",
                &[],
                Some("prefix"),
                draw_input(PlayerRecipient::EachPlayer),
            ),
        ]);
        assert!(wrong_reveal_for_join_count
            .unwrap_err()
            .contains("wrong type"));

        let no_producer = compile_ability(vec![instruction(
            "damage",
            &[],
            Some("missing"),
            damage_input(PlayerRecipient::Controller),
        )]);
        assert!(no_producer.unwrap_err().contains("not in scope"));

        let no_explicit_input = compile_ability(vec![
            instruction("reveal", &["prefix"], None, reveal_prefix()),
            instruction(
                "damage",
                &[],
                None,
                damage_input(PlayerRecipient::Controller),
            ),
        ]);
        assert!(no_explicit_input
            .unwrap_err()
            .contains("explicitly bound input"));
    }

    #[test]
    fn sorin_revealed_card_receipt_requires_an_adjacent_typed_producer() {
        let adjacent = compile_ability(vec![
            instruction("reveal", &["card"], None, reveal_top_card()),
            instruction("lose_life", &[], Some("card"), lose_revealed_card_value()),
        ])
        .expect("the exact typed receipt feeds the next LoseLife instruction");
        assert_eq!(
            adjacent.slots[0].result_type,
            ResultType::RevealedCardReceipt
        );
        assert_eq!(adjacent.body.steps[1].input, Some(ResultSlotId(0)));

        let missing = compile_ability(vec![instruction(
            "lose_life",
            &[],
            None,
            lose_revealed_card_value(),
        )]);
        assert!(missing
            .unwrap_err()
            .contains("explicitly bound input result"));

        let wrong_type = compile_ability(vec![
            instruction("join_forces", &["total"], None, join_forces()),
            instruction("lose_life", &[], Some("total"), lose_revealed_card_value()),
        ]);
        assert!(wrong_type.unwrap_err().contains("wrong type"));

        // The typed receipt keeps its value past later instructions.
        for who in [PlayerRecipient::EachOpponent, PlayerRecipient::Controller] {
            let lose_life = SpellEffectKind::LoseLife {
                amount: LifeAmount::RevealedCardManaValue,
                who,
            };
            let nonadjacent = compile_ability(vec![
                instruction("reveal", &["card"], None, reveal_top_card()),
                instruction("intervening_noop", &[], None, scry_zero()),
                instruction("lose_life", &[], Some("card"), lose_life),
            ]);
            assert_eq!(
                nonadjacent.unwrap().body.steps[2].input,
                Some(ResultSlotId(0))
            );
        }
    }

    #[test]
    fn sorin_player_life_aggregate_is_a_resolving_create_tokens_count() {
        for players in [
            RelativePlayerSet::Controller,
            RelativePlayerSet::Opponents,
            RelativePlayerSet::All,
        ] {
            let count = CountExpression::PlayerLifeAggregate {
                players,
                aggregate: crate::primitives::PlayerLifeAggregate::Maximum,
            };
            assert!(
                Amount::Count(count.clone()).validate_live().is_ok(),
                "the life aggregate is valid for a resolving amount over {players:?}"
            );
            assert!(
                count
                    .validate_static_count(
                        crate::primitives::StaticReadConsumer::BattlefieldPtModifier
                    )
                    .is_err(),
                "a resolving life aggregate cannot scale static P/T"
            );

            let program = compile_ability(vec![instruction(
                "create_tokens",
                &[],
                None,
                SpellEffectKind::CreateTokens {
                    token: "test_token".into(),
                    count: Amount::Count(count),
                    who: PlayerRecipient::Controller,
                    tapped: false,
                    sacrifice_timing: None,
                    power_toughness: None,
                },
            )]);
            assert!(
                program.is_ok(),
                "CreateTokens accepts the resolving Maximum life count over {players:?}: {program:?}"
            );
        }
    }

    #[test]
    fn targeted_player_life_aggregate_is_a_live_amount_of_its_own_instruction() {
        let count = CountExpression::PlayerLifeAggregate {
            players: RelativePlayerSet::TargetedPlayer {
                group_index: 0,
                kind: TargetKind::OpponentPlayer,
            },
            aggregate: crate::primitives::PlayerLifeAggregate::Maximum,
        };

        // The owning effect checks that it targets the player it reads.
        assert_eq!(Amount::Count(count).validate_live(), Ok(()));
    }

    #[test]
    fn targeted_player_life_aggregate_rejects_create_tokens_program() {
        let count = CountExpression::PlayerLifeAggregate {
            players: RelativePlayerSet::TargetedPlayer {
                group_index: 0,
                kind: TargetKind::OpponentPlayer,
            },
            aggregate: crate::primitives::PlayerLifeAggregate::Maximum,
        };
        let card_program = CardProgram {
            target_aliases: Vec::new(),
            body: AuthoredBlock {
                steps: vec![
                    instruction(
                        "choose",
                        &["selected"],
                        None,
                        SpellEffectKind::ChoosePermanents {
                            chooser: PlayerRecipient::TargetedPlayer {
                                group_index: 0,
                                kind: TargetKind::OpponentPlayer,
                            },
                            filter: ObjectFilter {
                                kind: TargetKind::AnyPermanent,
                                controller: super::super::TargetController::You,
                                ..ObjectFilter::default()
                            },
                            min: 1,
                            max: 1,
                            constraints: Vec::new(),
                        },
                    ),
                    instruction(
                        "create_tokens",
                        &[],
                        None,
                        SpellEffectKind::CreateTokens {
                            token: "test_token".into(),
                            count: Amount::Count(count),
                            who: PlayerRecipient::Controller,
                            tapped: false,
                            sacrifice_timing: None,
                            power_toughness: None,
                        },
                    ),
                ],
                yields: Vec::new(),
            },
            target_bindings: vec![ProgramTargetReference {
                instruction_id: "choose".into(),
                role: ProgramTargetRole::Target,
                target_group_index: 0,
            }],
        };
        let targeting = TargetingDef {
            groups: vec![super::super::TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: super::super::TargetChooser::Controller,
                min: 1,
                max: 1,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target opponent".into(),
                effect_indices: Vec::new(),
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };
        let program = CompiledProgram::compile_with_targeting(
            ability_owner(),
            EffectContext::Ability,
            &card_program,
            Some(&targeting),
        );

        assert!(
            program.is_err(),
            "CreateTokens does not accept a targeted-opponent life count: {program:?}"
        );
    }

    #[test]
    fn scalar_input_rejects_wrong_recipients_and_nested_count_reads() {
        let wrong_recipient = compile_ability(vec![
            instruction("reveal", &["prefix"], None, reveal_prefix()),
            instruction(
                "damage",
                &[],
                Some("prefix"),
                damage_input(PlayerRecipient::AffectedPlayer),
            ),
        ]);
        assert!(wrong_recipient
            .unwrap_err()
            .contains("supported only by direct typed Count Program inputs"));

        let nested = compile_ability(vec![
            instruction("join_forces", &["total"], None, join_forces()),
            instruction(
                "draw",
                &[],
                Some("total"),
                SpellEffectKind::Draw {
                    who: PlayerRecipient::EachPlayer,
                    count: Amount::DivideRoundedDown {
                        amount: Box::new(Amount::Count(CountExpression::ProgramInputCount)),
                        divisor: 2,
                    },
                },
            ),
        ]);
        assert!(nested
            .unwrap_err()
            .contains("supported only by direct typed Count Program inputs"));
    }
}

#[cfg(test)]
mod target_exile_result_tests {
    use super::*;

    fn swords_power_sum_fixture(
        min: u32,
        card_type: Option<CardTypeFilter>,
    ) -> (ProgramOwnerId, CardProgram, TargetingDef) {
        let owner = ProgramOwnerId::face(
            "swords_target_result_fixture",
            crate::CardFaceId::new("swords_target_result_fixture").expect("valid face id"),
        );
        let program = CardProgram {
            target_aliases: Vec::new(),
            body: AuthoredBlock {
                steps: vec![
                    Instruction {
                        id: "exile".into(),
                        bind: vec!["exiled".into(), "receipt".into()],
                        input: None,
                        kind: InstructionKind::Perform(Box::new(SpellEffectKind::Exile {
                            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                                kind: TargetKind::Creature,
                                ..ObjectFilter::default()
                            })),
                            linked_exile_id: None,
                        })),
                    },
                    Instruction {
                        id: "gain_life".into(),
                        bind: Vec::new(),
                        input: Some("receipt".into()),
                        kind: InstructionKind::Perform(Box::new(SpellEffectKind::GainLife {
                            amount: Amount::Count(CountExpression::CardResultCharacteristicSum {
                                filter: CardResultFilter {
                                    source: CardResultSource::PreviousEffect,
                                    action: CardResultAction::Exile,
                                    players: RelativePlayerSet::All,
                                    card_type,
                                    required_designations: Vec::new(),
                                },
                                characteristic: ObjectCharacteristic::Power,
                            }),
                            who: PlayerRecipient::ControllerOfTargetGroup { group_index: 0 },
                        })),
                    },
                ],
                yields: Vec::new(),
            },
            target_bindings: vec![ProgramTargetReference {
                instruction_id: "exile".into(),
                role: ProgramTargetRole::Subject,
                target_group_index: 0,
            }],
        };
        let targeting = TargetingDef {
            groups: vec![super::super::TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: super::super::TargetChooser::Controller,
                min,
                max: 1,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target creature".into(),
                effect_indices: Vec::new(),
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };
        (owner, program, targeting)
    }

    fn exile_power_sum_amount(card_type: Option<CardTypeFilter>) -> Amount {
        Amount::Count(CountExpression::CardResultCharacteristicSum {
            filter: CardResultFilter {
                source: CardResultSource::PreviousEffect,
                action: CardResultAction::Exile,
                players: RelativePlayerSet::All,
                card_type,
                required_designations: Vec::new(),
            },
            characteristic: ObjectCharacteristic::Power,
        })
    }

    fn replace_exile_target_filter(program: &mut CardProgram, target_filter: ObjectFilter) {
        let InstructionKind::Perform(effect) = &mut program.body.steps[0].kind else {
            panic!("first fixture instruction is the typed Exile producer");
        };
        let SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(filter),
            ..
        } = effect.as_mut()
        else {
            panic!("first fixture instruction targets the exiled permanent");
        };
        **filter = target_filter;
    }

    fn replace_power_sum_consumer(program: &mut CardProgram, consumer: SpellEffectKind) {
        let instruction = program
            .body
            .steps
            .get_mut(1)
            .expect("second fixture instruction consumes the Exile result");
        instruction.kind = InstructionKind::Perform(Box::new(consumer));
    }

    fn compile_gain_life_target_group(
        filter: ObjectFilter,
        min: u32,
        max: u32,
        recipient_group: u32,
    ) -> Result<CompiledProgram, String> {
        let owner = ProgramOwnerId::face(
            "gain_life_target_group_fixture",
            crate::CardFaceId::new("gain_life_target_group_fixture").expect("valid face id"),
        );
        let program = CardProgram {
            target_aliases: Vec::new(),
            body: AuthoredBlock {
                steps: vec![
                    Instruction {
                        id: "damage_target".into(),
                        bind: Vec::new(),
                        input: None,
                        kind: InstructionKind::Perform(Box::new(SpellEffectKind::DamageTarget {
                            amount: Amount::Fixed(1),
                            target: filter,
                        })),
                    },
                    Instruction {
                        id: "gain_life".into(),
                        bind: Vec::new(),
                        input: None,
                        kind: InstructionKind::Perform(Box::new(SpellEffectKind::GainLife {
                            amount: Amount::Fixed(1),
                            who: PlayerRecipient::ControllerOfTargetGroup {
                                group_index: recipient_group,
                            },
                        })),
                    },
                ],
                yields: Vec::new(),
            },
            target_bindings: vec![ProgramTargetReference {
                instruction_id: "damage_target".into(),
                role: ProgramTargetRole::Target,
                target_group_index: 0,
            }],
        };
        let targeting = TargetingDef {
            groups: vec![super::super::TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: super::super::TargetChooser::Controller,
                min,
                max,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose a target".into(),
                effect_indices: Vec::new(),
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };
        CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
    }

    #[test]
    fn gain_life_accepts_a_target_groups_controller_recipient() {
        let effect = ron::from_str::<SpellEffectKind>(
            "GainLife(amount: 1, who: ControllerOfTargetGroup(group_index: 0))",
        )
        .expect("GainLife can name the controller of one authored target group");
        let serialized = ron::to_string(&effect).expect("effect serializes");
        assert!(
            serialized.contains("ControllerOfTargetGroup"),
            "the recipient survives the typed round trip: {serialized}"
        );
        assert_eq!(
            ron::from_str::<SpellEffectKind>(&serialized).unwrap(),
            effect
        );
    }

    #[test]
    fn default_gain_life_recipient_preserves_the_legacy_ron_shape() {
        let legacy = ron::from_str::<SpellEffectKind>("GainLife(amount: 1)")
            .expect("old card data omits the default recipient");
        assert_eq!(
            legacy,
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(1),
                who: PlayerRecipient::Controller,
            }
        );
        let serialized = ron::to_string(&legacy).expect("legacy GainLife serializes");
        assert!(
            !serialized.contains("who"),
            "the default recipient stays omitted from authored RON: {serialized}"
        );
        assert_eq!(
            ron::from_str::<SpellEffectKind>(&serialized).unwrap(),
            legacy,
            "the serialized effect remains readable by the old field shape"
        );
    }

    #[test]
    fn spell_exile_can_bind_existing_object_and_target_card_result_outputs() {
        let owner = ProgramOwnerId::face(
            "exile_result_fixture",
            crate::CardFaceId::new("exile_result_fixture_face").expect("valid face id"),
        );
        let program = CardProgram {
            target_aliases: Vec::new(),
            body: AuthoredBlock {
                steps: vec![Instruction {
                    id: "exile".into(),
                    bind: vec!["exiled".into(), "receipt".into()],
                    input: None,
                    kind: InstructionKind::Perform(Box::new(SpellEffectKind::Exile {
                        subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                            kind: super::super::TargetKind::AnyPermanent,
                            ..ObjectFilter::default()
                        })),
                        linked_exile_id: None,
                    })),
                }],
                yields: Vec::new(),
            },
            target_bindings: vec![ProgramTargetReference {
                instruction_id: "exile".into(),
                role: ProgramTargetRole::Subject,
                target_group_index: 0,
            }],
        };
        let targeting = TargetingDef {
            groups: vec![super::super::TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: super::super::TargetChooser::Controller,
                min: 1,
                max: 1,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target permanent".into(),
                effect_indices: Vec::new(),
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };

        let compiled = CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("chosen permanent Exile can publish both existing typed result forms");

        assert!(matches!(
            compiled.slots[0].result_type,
            ResultType::ExiledObject {
                cardinality: Cardinality {
                    min: 0,
                    max: Some(1)
                }
            }
        ));
        assert!(matches!(
            compiled.slots[1].result_type,
            ResultType::TargetCardResultCohort {
                action: CardResultAction::Exile,
                cardinality: Cardinality {
                    min: 0,
                    max: Some(1)
                },
                target_group_index: 0,
            }
        ));
    }

    #[test]
    fn swords_gain_life_can_consume_its_targeted_exile_power_and_controller() {
        let (owner, program, targeting) = swords_power_sum_fixture(1, None);

        let compiled = CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("the Exile receipt powers life gain for the selected creature's controller");
        assert_eq!(
            compiled.group_inputs,
            [ProgramGroupInput {
                instruction_address: 1,
                group_index: 0,
            }]
        );
    }

    #[test]
    fn exile_power_sum_accepts_optional_group_and_rejects_redundant_card_type() {
        let (owner, program, targeting) = swords_power_sum_fixture(0, None);
        let compiled = CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("a present 0..1 Exile result may be empty and sum to zero");
        assert!(matches!(
            compiled.slots[1].result_type,
            ResultType::TargetCardResultCohort {
                action: CardResultAction::Exile,
                cardinality: Cardinality {
                    min: 0,
                    max: Some(1)
                },
                target_group_index: 0,
            }
        ));

        let (owner, program, targeting) =
            swords_power_sum_fixture(1, Some(CardTypeFilter::Creature));
        assert!(
            CompiledProgram::compile_with_targeting(
                owner,
                EffectContext::Spell,
                &program,
                Some(&targeting),
            )
            .is_err(),
            "the typed Exile cohort's creature proof makes a result card-type filter redundant"
        );
    }

    #[test]
    fn exile_power_sum_accepts_filtered_all_creature_predicates() {
        let (owner, mut program, targeting) = swords_power_sum_fixture(1, None);
        replace_exile_target_filter(
            &mut program,
            ObjectFilter {
                any_of: Some(vec![
                    ObjectFilter {
                        tapped: Some(true),
                        ..ObjectFilter {
                            kind: TargetKind::Creature,
                            ..ObjectFilter::default()
                        }
                    },
                    ObjectFilter {
                        tapped: Some(false),
                        ..ObjectFilter {
                            kind: TargetKind::Creature,
                            ..ObjectFilter::default()
                        }
                    },
                ]),
                ..ObjectFilter::default()
            },
        );

        CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("every terminal target predicate proves Creature");
    }

    #[test]
    fn exile_power_sum_rejects_a_mixed_kind_target_predicate() {
        let (owner, mut program, targeting) = swords_power_sum_fixture(1, None);
        replace_exile_target_filter(
            &mut program,
            ObjectFilter {
                any_of: Some(vec![
                    ObjectFilter {
                        kind: TargetKind::Creature,
                        ..ObjectFilter::default()
                    },
                    ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        ..ObjectFilter::default()
                    },
                ]),
                ..ObjectFilter::default()
            },
        );

        assert!(CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .is_err());
    }

    #[test]
    fn exile_power_sum_supports_an_admitted_damage_amount_consumer() {
        let (owner, mut program, targeting) = swords_power_sum_fixture(1, None);
        replace_power_sum_consumer(
            &mut program,
            SpellEffectKind::DamagePlayer {
                amount: exile_power_sum_amount(None),
                who: PlayerRecipient::EachOpponent,
            },
        );

        CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("DamagePlayer EachOpponent can consume an already typed Exile Power sum");
    }

    #[test]
    fn exile_power_sum_recipient_may_use_a_distinct_object_target_group() {
        let (owner, mut program, mut targeting) = swords_power_sum_fixture(1, None);
        program.body.steps.insert(
            1,
            Instruction {
                id: "destroy_other_target".into(),
                bind: vec!["destroyed".into()],
                input: None,
                kind: InstructionKind::Perform(Box::new(SpellEffectKind::Destroy {
                    subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        permanent_types: vec![super::super::PermanentTypeFilter::Artifact],
                        ..ObjectFilter::default()
                    })),
                })),
            },
        );
        program.target_bindings.push(ProgramTargetReference {
            instruction_id: "destroy_other_target".into(),
            role: ProgramTargetRole::Subject,
            target_group_index: 1,
        });
        let InstructionKind::Perform(effect) = &mut program.body.steps[2].kind else {
            panic!("last fixture instruction consumes the Exile result");
        };
        let SpellEffectKind::GainLife { who, .. } = effect.as_mut() else {
            panic!("the target-group recipient fixture uses GainLife");
        };
        *who = PlayerRecipient::ControllerOfTargetGroup { group_index: 1 };
        targeting.groups.push(super::super::TargetGroupDef {
            controlled_by_chooser: false,
            for_each_opponent: false,
            chooser: super::super::TargetChooser::Controller,
            min: 1,
            max: 1,
            count_from_x: None,
            total_mana_value_at_most: None,
            prompt: "Choose another target permanent".into(),
            effect_indices: Vec::new(),
            distinct_from: Vec::new(),
            relation: None,
            cast_cost_expansion: None,
        });

        let compiled = CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("the sum producer group and life recipient group are independent");
        assert_eq!(
            compiled.group_inputs,
            [ProgramGroupInput {
                instruction_address: 2,
                group_index: 1,
            }]
        );
    }

    #[test]
    fn exile_power_sum_rejects_a_forged_branch_result_group() {
        let (owner, mut program, mut targeting) = swords_power_sum_fixture(1, None);
        program.body.steps.insert(
            1,
            Instruction {
                id: "optional_branch".into(),
                bind: Vec::new(),
                input: None,
                kind: InstructionKind::If {
                    condition: Box::new(GameCondition::Void),
                    yes: AuthoredBlock {
                        steps: vec![Instruction {
                            id: "branch_exile".into(),
                            bind: vec!["branch_object".into(), "branch_receipt".into()],
                            input: None,
                            kind: InstructionKind::Perform(Box::new(SpellEffectKind::Exile {
                                subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                                    kind: TargetKind::Creature,
                                    ..ObjectFilter::default()
                                })),
                                linked_exile_id: None,
                            })),
                        }],
                        yields: Vec::new(),
                    },
                    no: AuthoredBlock {
                        steps: Vec::new(),
                        yields: Vec::new(),
                    },
                },
            },
        );
        program.target_bindings.push(ProgramTargetReference {
            instruction_id: "branch_exile".into(),
            role: ProgramTargetRole::Subject,
            target_group_index: 1,
        });
        targeting.groups.push(super::super::TargetGroupDef {
            controlled_by_chooser: false,
            for_each_opponent: false,
            chooser: super::super::TargetChooser::Controller,
            min: 0,
            max: 1,
            count_from_x: None,
            total_mana_value_at_most: None,
            prompt: "Choose a second target creature".into(),
            effect_indices: Vec::new(),
            distinct_from: Vec::new(),
            relation: None,
            cast_cost_expansion: None,
        });

        let mut compiled = CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("both Exile producers have valid target groups before the slot is forged");
        let ResultType::TargetCardResultCohort {
            target_group_index, ..
        } = &mut compiled.slots[1].result_type
        else {
            panic!("the sum input is the first Exile target-result slot");
        };
        *target_group_index = 1;
        let schema = TargetSchema::compile_program(&compiled, Some(&targeting))
            .expect("the branch target schema is independently valid");
        let (_, exile_power_sums) = compile_group_inputs(&compiled, EffectContext::Spell, &schema)
            .expect("group recipient schema remains valid");

        assert!(validate_target_card_result_groups(&compiled, &schema, &exile_power_sums).is_err());
    }

    #[test]
    fn target_exile_dual_output_rejects_bad_arity_action_and_role() {
        let (owner, mut bad_arity, targeting) = swords_power_sum_fixture(1, None);
        bad_arity.body.steps[0].bind.push("unexpected".into());
        assert!(CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &bad_arity,
            Some(&targeting),
        )
        .is_err());

        let (owner, mut bad_action, targeting) = swords_power_sum_fixture(1, None);
        let SpellEffectKind::GainLife {
            amount: Amount::Count(CountExpression::CardResultCharacteristicSum { filter, .. }),
            ..
        } = (match &mut bad_action.body.steps[1].kind {
            InstructionKind::Perform(effect) => effect.as_mut(),
            _ => unreachable!(),
        })
        else {
            unreachable!();
        };
        filter.action = CardResultAction::Discard;
        assert!(CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &bad_action,
            Some(&targeting),
        )
        .is_err());

        let (owner, mut bad_role, targeting) = swords_power_sum_fixture(1, None);
        bad_role.target_bindings[0].role = ProgramTargetRole::Target;
        assert!(CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &bad_role,
            Some(&targeting),
        )
        .is_err());
    }

    #[test]
    fn gain_life_target_group_rejects_unknown_player_and_multitarget_groups() {
        assert!(compile_gain_life_target_group(
            ObjectFilter {
                kind: TargetKind::Creature,
                ..ObjectFilter::default()
            },
            1,
            1,
            1,
        )
        .is_err());
        assert!(compile_gain_life_target_group(
            ObjectFilter {
                kind: TargetKind::AnyPlayer,
                ..ObjectFilter::default()
            },
            1,
            1,
            0,
        )
        .is_err());
        assert!(compile_gain_life_target_group(
            ObjectFilter {
                kind: TargetKind::Creature,
                ..ObjectFilter::default()
            },
            1,
            2,
            0,
        )
        .is_err());
    }

    #[test]
    fn gain_life_target_group_controller_remains_generic_for_object_targets() {
        let owner = ProgramOwnerId::face(
            "generic_target_controller_fixture",
            crate::CardFaceId::new("generic_target_controller_fixture").expect("valid face id"),
        );
        let program = CardProgram {
            target_aliases: Vec::new(),
            body: AuthoredBlock {
                steps: vec![
                    Instruction {
                        id: "destroy_artifact".into(),
                        bind: vec!["destroyed".into()],
                        input: None,
                        kind: InstructionKind::Perform(Box::new(SpellEffectKind::Destroy {
                            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                                kind: TargetKind::AnyPermanent,
                                permanent_types: vec![super::super::PermanentTypeFilter::Artifact],
                                ..ObjectFilter::default()
                            })),
                        })),
                    },
                    Instruction {
                        id: "gain_life".into(),
                        bind: Vec::new(),
                        input: None,
                        kind: InstructionKind::Perform(Box::new(SpellEffectKind::GainLife {
                            amount: Amount::Fixed(1),
                            who: PlayerRecipient::ControllerOfTargetGroup { group_index: 0 },
                        })),
                    },
                ],
                yields: Vec::new(),
            },
            target_bindings: vec![ProgramTargetReference {
                instruction_id: "destroy_artifact".into(),
                role: ProgramTargetRole::Subject,
                target_group_index: 0,
            }],
        };
        let targeting = TargetingDef {
            groups: vec![super::super::TargetGroupDef {
                controlled_by_chooser: false,
                for_each_opponent: false,
                chooser: super::super::TargetChooser::Controller,
                min: 1,
                max: 1,
                count_from_x: None,
                total_mana_value_at_most: None,
                prompt: "Choose target artifact".into(),
                effect_indices: Vec::new(),
                distinct_from: Vec::new(),
                relation: None,
                cast_cost_expansion: None,
            }],
        };

        let compiled = CompiledProgram::compile_with_targeting(
            owner,
            EffectContext::Spell,
            &program,
            Some(&targeting),
        )
        .expect("target-group controller is reusable for a singleton object-target role");
        assert_eq!(
            compiled.group_inputs,
            [ProgramGroupInput {
                instruction_address: 1,
                group_index: 0,
            }]
        );
    }

    #[test]
    fn chosen_counter_add_is_not_admitted_in_a_card_program() {
        let program = |effect| CardProgram {
            target_aliases: Vec::new(),
            body: AuthoredBlock {
                steps: vec![Instruction {
                    id: "counter".into(),
                    bind: Vec::new(),
                    input: None,
                    kind: InstructionKind::Perform(Box::new(effect)),
                }],
                yields: Vec::new(),
            },
            target_bindings: Vec::new(),
        };
        let owner = ProgramOwnerId::face(
            "counter_fixture",
            crate::CardFaceId::new("counter_fixture").expect("valid face ID"),
        );
        let direct = SpellEffectKind::AddOneCounterOfChosenKindToTarget;
        let wrapped = SpellEffectKind::Conditional {
            condition: GameCondition::ActivePlayer {
                players: super::super::RelativePlayerSet::Opponents,
            },
            effect: Box::new(direct.clone()),
        };

        for effect in [direct, wrapped] {
            let Err(error) =
                CompiledProgram::compile(owner.clone(), EffectContext::Spell, &program(effect))
            else {
                panic!("chosen counter kind has no typed Program frame");
            };
            assert!(
                error.contains("AddOneCounterOfChosenKindToTarget is not admitted"),
                "unexpected compiler rejection: {error}"
            );
        }
    }
}

#[cfg(test)]
mod activated_x_mana_value_limit_program_rejections {
    use super::*;
    use crate::primitives::ManaValueLimit;

    fn ability_definition() -> crate::AbilityDefinitionId {
        crate::AbilityDefinitionId {
            card_id: "ugin_program_fixture".into(),
            face_id: crate::CardFaceId::new("ugin_program_fixture").expect("valid face ID"),
            ability_path: vec![AbilityId::new("activated_01").expect("valid ability ID")],
        }
    }

    fn owners() -> Vec<(ProgramOwnerId, EffectContext)> {
        let face_id = crate::CardFaceId::new("ugin_program_fixture").expect("valid face ID");
        let ability = ability_definition();
        vec![
            (
                ProgramOwnerId::ability(ability.clone()),
                EffectContext::Ability,
            ),
            (
                ProgramOwnerId::ability_mode(
                    ability,
                    ModeId::new("mode_01").expect("valid mode ID"),
                ),
                EffectContext::Ability,
            ),
            (
                ProgramOwnerId::face("ugin_program_fixture", face_id.clone()),
                EffectContext::Spell,
            ),
            (
                ProgramOwnerId::face_mode(
                    "ugin_program_fixture",
                    face_id,
                    ModeId::new("mode_01").expect("valid mode ID"),
                ),
                EffectContext::Spell,
            ),
        ]
    }

    fn operation(effect: SpellEffectKind) -> Instruction {
        Instruction {
            id: "unsupported_operation".into(),
            bind: Vec::new(),
            input: None,
            kind: InstructionKind::Perform(Box::new(effect)),
        }
    }

    fn empty_block() -> AuthoredBlock {
        AuthoredBlock {
            steps: Vec::new(),
            yields: Vec::new(),
        }
    }

    fn program(effect: SpellEffectKind, nesting: u8) -> CardProgram {
        let perform = operation(effect);
        let instruction = match nesting {
            0 => perform,
            1 => Instruction {
                id: "conditional".into(),
                bind: Vec::new(),
                input: None,
                kind: InstructionKind::If {
                    condition: Box::new(GameCondition::Void),
                    yes: AuthoredBlock {
                        steps: vec![perform],
                        yields: Vec::new(),
                    },
                    no: empty_block(),
                },
            },
            2 => {
                let branch = |branch_id: &str| AuthoredChooseBranch {
                    branch_id: ChoiceId::new(branch_id).expect("valid branch ID"),
                    presentation: ChoicePresentation::Generated,
                    cost: ResolutionCost::None,
                    requirement: ResolutionBranchRequirement::Always,
                    body: AuthoredBlock {
                        steps: vec![perform.clone()],
                        yields: Vec::new(),
                    },
                };
                Instruction {
                    id: "choice".into(),
                    bind: Vec::new(),
                    input: None,
                    kind: InstructionKind::Choose {
                        choice: ChoiceId::new("choice").expect("valid choice ID"),
                        chooser: PlayerRecipient::Controller,
                        optional: false,
                        branches: vec![branch("first"), branch("second")],
                        otherwise: empty_block(),
                    },
                }
            }
            _ => panic!("unsupported test nesting"),
        };
        CardProgram {
            body: AuthoredBlock {
                steps: vec![instruction],
                yields: Vec::new(),
            },
            target_bindings: Vec::new(),
            target_aliases: Vec::new(),
        }
    }

    #[test]
    fn exile_all_and_hand_entry_stay_outside_all_program_owner_whitelists() {
        let effects = [
            SpellEffectKind::ExileAll {
                kind: ObjectFilter::default_creature(),
                max_mana_value_limit: Some(ManaValueLimit::ActivatedAbilityX),
                until_source_leaves: false,
            },
            SpellEffectKind::PutPermanentFromHand {
                filter: None,
                max_mana_value: Some(ManaValueLimit::TriggerObject),
                up_to_count: Amount::Fixed(1),
                tapped: false,
                tapped_and_attacking: None,
            },
            SpellEffectKind::MayBehold {
                who: super::PlayerRecipient::Controller,
                choice_id: ChoiceId::new("behold_probe").unwrap(),
                criterion: crate::BeholdCriterion {
                    required_subtype: "Elf".into(),
                },
                if_beheld: vec![SpellEffectKind::ExileAll {
                    kind: ObjectFilter::default_creature(),
                    max_mana_value_limit: Some(ManaValueLimit::ActivatedAbilityX),
                    until_source_leaves: false,
                }],
            },
        ];

        for (owner, context) in owners() {
            for effect in &effects {
                for nesting in 0..=2 {
                    let result = CompiledProgram::compile(
                        owner.clone(),
                        context,
                        &program((*effect).clone(), nesting),
                    );
                    assert!(
                        result.unwrap_err().contains(
                            "effect is not in the resolution-program operation whitelist"
                        ),
                        "owner={owner:?}, nesting={nesting}, effect={effect:?}"
                    );
                }
            }
        }
    }
}
