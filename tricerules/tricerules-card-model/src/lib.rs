//! Stable card vocabulary, primitives, validation, and registry interface.

pub mod card_def;
pub mod face_down;
pub mod identity;
pub mod mana;
pub mod oracle_fragment;
pub mod presentation;
pub mod presentation_path;
pub mod presentation_visit;
pub mod primitives;
pub mod registry;
pub mod slug;
pub mod speed;
pub mod token_def;

pub use card_def::{
    is_creature_type, AddedTriggeredAbility, CardDefinition, CardFace,
    CharacteristicDefiningAbility, ClassLevelBar, FaceRef, IdentifiedStaticAbility, Layout,
    ModalDef, ModeDef, ModeMemory, PrintedOutsideStack, PrototypeCharacteristics,
    RetainedActivatedAbility, CARD_TYPES, CREATURE_TYPES,
};
pub use identity::{
    ability_fallback, choice_fallback, external_oracle_lines, is_non_game_layout, mode_fallback,
    normalize_name, resolve_external_presentation, select_oracle_spans, AbilityDefinitionId,
    AbilityId, AbilityLinkId, AbilityPresentation, CardFaceDefinitionId, CardFaceId, ChoiceId,
    ChoicePresentation, ExiledCohortId, IdentifiedAbility, ModeId, OracleId, OracleNameIndex,
    OracleTextSpan, ProgramOwnerId,
};
pub use mana::{ColorPip, FixedMana, ManaCost, ManaSymbol};
pub use oracle_fragment::{resolve_oracle_fragment, FragmentError, OracleFragmentPart};
pub use presentation::PresentationFaceMetadata;
pub use presentation_path::{PresentationPath, PresentationPathComponent, PresentationPathKind};
pub use presentation_visit::{
    duplicate_face_presentation_paths, face_presentation_paths, visit_face_presentations,
    NodePresentation, PresentationNode, PresentationSubject,
};
pub use primitives::{
    AbilityCost, AbilitySourceZone, ActivatedAbilityDef, ActivatedKeyword, ActivationTiming,
    AdditionalCost, Amount, AttackGroupDestination, AttackGroupTriggerTiming, AuthoredBlock,
    BasePowerToughnessValue, BasicLandType, BattlefieldCreatureCountFilter,
    BattlefieldPermanentFilter, BeholdCriterion, CardProgram, CardResultAction, CardResultFilter,
    CardResultSource, CardSearchZone, Cardinality, CastCostConditionalAmount, CastCostGroupDef,
    CastCostOptionDef, CastCostOptionRef, CastCostReceiptCondition, CastOrdinalScope,
    CastTriggerPlayer, Cohort, CohortAggregate, CohortExcludedObject, Color,
    CombatDamageTriggerCardinality, CombatRole, CompiledBlock, CompiledInstruction,
    CompiledInstructionKind, CompiledProgram, CompiledProgramCondition,
    CompiledProgramResultCondition, CompiledSlot, ConditionalManaOutput,
    ConditionalSearchDestination, ContinuousEffectKind, ControllerReference, CountExpression,
    CounterKind, CounterRemovalPaymentSource, CraftMaterials, CreatureTypeChange,
    DelayedTokenSacrificeTiming, DiscardResultOutcome, DiscardedCardFilter,
    DrawCountChoiceAlternative, EffectContext, EffectDuration, EffectOp, EnduringPermanent,
    Evasion, GainControlDuration, GameCondition, GraveyardKeyword, GraveyardKeywordCost,
    Instruction, InstructionKind, Keyword, LibraryPartitionKind, ManaAmount, ManaChoice,
    ManaSpendFilter, ManaSpendingEffect, ManaSpendingRestriction, MassPlayerSet,
    ObjectCastCostKind, ObjectCharacteristic, ObjectContributionKind, ObjectPaymentConstraint,
    PermanentChoiceConstraint, PermanentDesignation, PermanentTypeFilter, PlayerComparisonMetric,
    PlayerOutcomeFilter, PlayerPredicate, PowerComparison, PowerToughnessCharacteristic,
    PowerToughnessCounter, ProgramCondition, ProgramRequiredInput, ProgramResultCondition,
    ProgramTargetBinding, ProgramTargetProjection, ProgramTargetReference, ProgramTargetRole,
    PtScale, PtScaleBasis, QuantityTerm, RelativePlayerSet, ResolvingEffectDuration,
    ResolvingPermanentModifier, ResultSlotId, ResultType, SearchDestination, SearchZoneSelection,
    SpecialActionManaPurpose, SpellCastFilter, SpellCastOrigin, SpellCostModifier, SpellEffectKind,
    SpellKeyword, StaticEmblemEffect, TargetMatchFilter, TargetObjectExclusion,
    TokenCopyCreatureSubtypeChange, TokenCopyException, TokenCopySubtypeMode, TriggerCondition,
    TriggeredAbilityDef, TypeLineAddition, TypeLineReplacement, ZoneCardCharacteristics,
    ZoneCardFilter,
};
pub use registry::CardRegistry;
pub use slug::{portable_file_stem, slugify};
pub use token_def::TokenDefinition;
