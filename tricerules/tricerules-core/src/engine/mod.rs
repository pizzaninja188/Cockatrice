//! Core rules processing (vanilla core — simplified combat & mana).

use crate::custom;
use crate::state::{
    AbilityDefinitionId, ActivatedAbilityOccurrence, ActivatedAbilitySlot,
    ActivatedAbilitySlotLedger, ActivationCostCommandKind, ActivationUseIdentity, ActivationUseKey,
    ActiveDamageModification, ActiveDamagePrevention, ActiveDeathReplacement, ActiveEventObserver,
    ActiveExilePlayPermission, AffectedScope, AttachmentRecipient, AttackingTokenBatch,
    BattlefieldEntryCompletion, BattlefieldEntryEvent, BlockingChoice, CardResultCohort,
    CardResultEntry, CardResultOutputVisibility, CardResultProvenance, CastCostObjectReceipt,
    CastCostReceipt, ChainVeilPermission, ChosenMode, ClassLevelDesignation,
    CombatAttackAssignment, CombatDefenderTarget, CombatState, ContinuousEffect, CopiableValues,
    CopyTargetChoiceProgress, CopyTargetObjectOffer, CopyTargetOccurrence,
    CounterPlacementCompletion, DamagePreventionAmount, DamagePreventionProhibition,
    DamagePreventionScope, DelayedTriggerPayload, EntryReplacementApplication,
    EntryReplacementEffectId, EventObserverMatcher, EventObserverPayload, ExilePlayPermissionScope,
    FaceDownEffect, GameObject, GameState, ImmediateObserverAction, LinkedChoiceRecord,
    LinkedChoiceValue, LinkedExileKey, LinkedExileOccurrence, LinkedExiledObject, ObjectId,
    ObservedGameEvent, ObserverReturnEntry, OpeningSequence, OperationInput, OperationResults,
    ParkedStackResolution, PendingAmass, PendingBattlefieldEntry, PendingCopyCandidate,
    PendingEntryTimestampOrder, PendingHandChoice, PendingInvestigate, PendingLibraryLookStage,
    PendingLibraryPartitionKind, PendingLibraryPartitionStage, PendingManaPayment,
    PendingObserverReturnBatch, PendingPlayerDiscardChoice, PendingPlayerSetDiscard,
    PendingProgramCohortPartitionStage, PendingProgramPartitionMoveStage, PendingResolution,
    PendingResolutionBranch, PendingResolutionBranchStage, PendingResolutionPresentation,
    PendingRevealedHandChoice, PendingTokenEntryBatch, PendingTrigger, PendingTriggerOrder,
    PendingWardPayment, PersistentActivationUseKey, PlayerId, PlayerState,
    PreparedPermanentDesignation, ProgramCardPartition, ProgramCardRef, ProgramPartitionMovePlan,
    ProgramRunState, ProgramValue, ReplacementPriority, ResolutionContinuation, ResolutionFacts,
    RoomState, SimultaneousEntryBatch, SpellCastMethod, StackItem, StackObjectRef,
    StackPresentation, StackTarget, StagedTrigger, StagedTriggerGroup, StaticEmblemInstance,
    TokenBattlefieldEntry, TokenEntryBatchOptions, TriggerAbilityOrigin, TriggerContext,
    TriggerObjectRef, TriggerStackObjectRef, TriggerUseKey, TurnHistory, TurnObjectFact, TurnStep,
    UndoableManaAbility, Zone,
};
use crate::state::{
    AppliedCopyException, DoubleFacedToken, PhaseSchedule, TargetingSourceKind, TokenCopySnapshot,
};
use prost::Message;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use thiserror::Error;
use tricerules_card_model::mana::{ColorPip, FixedMana, ManaCost, ManaSymbol};
use tricerules_card_model::primitives::{
    AbilityCost, AbilitySourceZone, ActivatedAbilityDef, ActivatedCostModifier, ActivatedKeyword,
    AdditionalCost, Amount, AttachmentFilter, AttachmentKind, AttackGroupDestination,
    AttackGroupTriggerTiming, BasePowerToughnessValue, BasicLandType, BattlefieldPermanentFilter,
    CardResultAction, CardSearchZone, CardTypeFilter, CastCostGroupDef, CastCostOptionDef,
    CastCostOptionRef, CastCostReceiptCondition, CastOrdinalScope, CastTriggerPlayer,
    ChooseCardSource, ChosenCostCard, Cohort, CohortAggregate, Color,
    CombatDamageTriggerCardinality, CombatRestriction, CombatRestrictionDuration,
    CombatRestrictionScope, ConditionObjectRef, ConditionPlayerSet, ConditionalSearchDestination,
    ContinuousEffectKind, ControllerReference, CountExpression, CounterKind,
    CounterPlacementReplacementDef, CounterRemovalPaymentSource, CreatureEventFilter,
    CreatureScopeController, CreatureScopeFilter, DamageClass, DamageDivision, DamageModification,
    DamagePreventionAdditionalEffect, DamagePreventionSubject, DamageRecipientScope,
    DamageSourceScope, DelayedTokenSacrificeTiming, EffectDuration, EffectSubject,
    EntersTappedAffected, EntersWithCountersAffected, EntryCost, Evasion, EvidenceMinimum,
    FaceChangeAction, GainControlDuration, GameCondition, HandCardAction, HandCardChooser,
    HandChoiceVisibility, Keyword, KeywordCostPower, LibraryBottomOrder, LibraryPartitionKind,
    LibraryPlacement, LifeAmount, LifeChangeKind, ManaAmount, ManaSpendFilter, MassPlayerSet,
    ObjectCastCostKind, ObjectCharacteristic, ObjectContributionKind, ObjectFilter,
    ObjectPaymentConstraint, PermanentEventFilter, PermanentTypeFilter, PlayerComparisonMetric,
    PlayerCountAggregate, PlayerLifeAggregate, PlayerPredicate, PlayerQuantifier, PlayerRecipient,
    PowerToughnessCharacteristic, PreventedDamageSourceFilter, PreventionAmountBasis,
    ProhibitedPermanentChange, ProhibitedPermanentScope, ProtectionGrant, ProtectionQuality,
    ProtectionSubject, PtScale, PtScaleBasis, RelativePlayerSet, ResolutionCost,
    ResolvingEffectDuration, ResolvingPermanentModifier, ReturnController, SearchDestination,
    SearchSelectionSlot, SearchZoneSelection, SpecialActionManaPurpose, SpellCastFilter,
    SpellCastOrigin, SpellCostFilter, SpellCostModifier, SpellEffectKind, SpellKeyword,
    SpellManaSpentComparison, StackSpellFilter, StaticAbilityDef, StaticDamagePreventionAmount,
    StaticEmblemEffect, TapTriggerCardinality, TargetController, TargetKind, TargetOwner,
    TargetingCostAction, TargetingCostProtected, TargetingDef, TargetingSourceFilter,
    TriggerCondition, TriggeredAbilityDef, TriggeredCardReference, ZoneCardFilter,
};
use tricerules_card_model::primitives::{ManaSpendPermission, TokenCopySource};
use tricerules_card_model::{
    is_creature_type, mode_fallback, CardDefinition, CardFace, CardRegistry,
    CharacteristicDefiningAbility, FaceRef, Layout, ModalDef,
};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{
    IpcResponse, LegalActions, RuledCommand, RuledEvent, RuledEventBatch,
};

/// CR 402.2 / 514.1: default maximum hand size before `StaticAbilityDef::MaximumHandSize` rules.
const MAX_HAND_SIZE: usize = 7;
mod commander;
#[cfg(test)]
mod commander_tests;
/// A malformed or future policy must never make one command spin forever. Reaching the cap leaves
/// the engine at its current valid priority window and publishes that settled state.
const MAX_AUTOMATIC_PRIORITY_PASSES: usize = 128;

fn attachment_recipient_proto(recipient: AttachmentRecipient) -> rv1::AttachmentRecipient {
    let recipient = match recipient {
        AttachmentRecipient::Object(object_id) => {
            rv1::attachment_recipient::Recipient::ObjectId(object_id)
        }
        AttachmentRecipient::Player(player_id) => {
            rv1::attachment_recipient::Recipient::PlayerId(player_id)
        }
    };
    rv1::AttachmentRecipient {
        recipient: Some(recipient),
    }
}

#[derive(Clone, Copy)]
struct AmountContext<'a> {
    affected_player: Option<PlayerId>,
    /// Borrowed only by the entering object's intrinsic replacement evaluator.
    entry_cast_cost_receipts: &'a [crate::state::CastCostReceipt],
    entry_cast_cost_origin: Option<&'a crate::state::CastCostAbilityOrigin>,
    /// Supplied only by the entering object's intrinsic replacement evaluator, which reads the
    /// proposed entry's receipt before any permanent incarnation exists.
    entry_mana_spent: Option<crate::state::ManaSpent>,
    stack_item: Option<&'a StackItem>,
    controller: PlayerId,
    source_object_id: ObjectId,
    source_zone_change: u64,
    /// The instant/sorcery object logically still resolving on the stack. The engine seats spell
    /// cards in their destination before dispatching effects, so graveyard counts must exclude
    /// this object until CR 608.2n's final move would occur.
    resolving_spell_id: Option<ObjectId>,
    chosen_x: u32,
    previous_effect_result: Option<&'a dyn ResolutionFacts>,
}

impl<'a> AmountContext<'a> {
    fn from_condition(context: ConditionContext<'a>) -> Self {
        Self {
            affected_player: None,
            entry_cast_cost_receipts: &[],
            entry_cast_cost_origin: None,
            entry_mana_spent: None,
            stack_item: context.stack_item,
            controller: context.controller,
            source_object_id: context.source_object_id,
            source_zone_change: context.source_zone_change,
            resolving_spell_id: context.resolving_spell_id,
            chosen_x: 0,
            previous_effect_result: None,
        }
    }
    fn for_stack_item(item: &'a StackItem, controller: PlayerId) -> Self {
        Self {
            affected_player: None,
            entry_cast_cost_receipts: &[],
            entry_cast_cost_origin: None,
            entry_mana_spent: None,
            stack_item: Some(item),
            controller,
            source_object_id: item.source_permanent_id.unwrap_or(item.id),
            source_zone_change: item.source_zone_change,
            resolving_spell_id: item.ability_text.is_none().then_some(item.id),
            chosen_x: item.chosen_x,
            previous_effect_result: None,
        }
    }

    fn with_affected_player(mut self, player: PlayerId) -> Self {
        self.affected_player = Some(player);
        self
    }

    fn with_previous_effect_result(mut self, result: &'a dyn ResolutionFacts) -> Self {
        self.previous_effect_result = Some(result);
        self
    }
}

#[derive(Clone, Copy)]
struct ConditionContext<'a> {
    controller: PlayerId,
    source_object_id: ObjectId,
    source_zone_change: u64,
    resolving_spell_id: Option<ObjectId>,
    stack_item: Option<&'a StackItem>,
    previous_effect_result: Option<&'a dyn ResolutionFacts>,
}

impl<'a> ConditionContext<'a> {
    fn for_stack_item(item: &'a StackItem) -> Self {
        Self {
            controller: item.controller,
            source_object_id: item.source_permanent_id.unwrap_or(item.id),
            source_zone_change: item.source_zone_change,
            resolving_spell_id: item.ability_text.is_none().then_some(item.id),
            stack_item: Some(item),
            previous_effect_result: None,
        }
    }

    fn with_previous_effect_result(mut self, result: &'a dyn ResolutionFacts) -> Self {
        self.previous_effect_result = Some(result);
        self
    }
}

use card_predicates::zone_card_matches_filter;

mod action_availability;
mod activation;
#[cfg(test)]
mod activation_tests;
pub(crate) mod automation;
mod blight;
#[cfg(test)]
mod board_scaling_tests;
mod card_predicates;
mod casting;
mod characteristics;
mod combat;
mod continuous;
use continuous::EffectiveActivatedAbility;
pub(crate) mod connive;
mod copying;
pub(crate) use copying::CopyEffectDuration;
mod counter_distribution;
mod counters;
mod custom_resolution;
pub(crate) mod damage;
mod designations;
mod dev;
mod diagnostics;
mod discard;
pub(crate) mod draw;
mod each_player_permanents;
mod entry_order;
mod events;
mod face_down;
mod graveyard_keywords;
mod history;
#[cfg(test)]
mod issue_169_taps;
mod legal_actions;
mod library_choices;
mod life_numeric;
mod linked_choices;
mod mana_ability_riders;
mod mana_spending;
mod mass_sacrifice;
#[cfg(test)]
mod mayhem_tests;
mod modal_choice;
#[cfg(test)]
mod multikicker_tests;
mod resolution_cast;
#[cfg(test)]
mod resolution_cast_tests;

mod alternative_costs;
#[cfg(test)]
mod as_foretold_tests;
#[cfg(test)]
mod entry_trigger_suppression_tests;
#[cfg(test)]
mod hand_free_cast_tests;
mod named_card_search;
mod opening;
#[cfg(test)]
mod opening_gemstone_tests;
mod paradigm;
mod payment;
mod phasing;
mod play_permissions;
mod plot;
mod preparation;
mod presentation;
mod priority;
pub(crate) mod proliferate;
mod read_memo;
mod rebound;
pub(crate) mod replacement;
pub(crate) mod replacement_order;
mod resolution;
pub(crate) mod reveals;
mod sagas;
mod speed;
mod spell_entry_counters;
mod spell_keywords;
mod state_based;
mod targeting;
mod triggers;
mod turn_face_up;
mod turn_structure;
#[cfg(test)]
mod untap_clock_tests;
mod warp;
mod zone_events;
pub use mass_sacrifice::PendingMassSacrifice;

#[cfg(test)]
mod zone_card_filter_tests;

#[cfg(test)]
mod face_change_tests {
    use super::*;
    use crate::engine::resolution::move_object_to_zone;

    fn engine_with(cards: &[&str]) -> GameEngine {
        let mut p0: Vec<String> = cards.iter().map(|card| (*card).to_string()).collect();
        p0.extend(std::iter::repeat_n("forest".to_string(), 8));
        GameEngine::new(
            tricerules_cards::registry::global(),
            341,
            &[0, 1],
            20,
            Some(vec![p0, vec!["forest".to_string(); 12]]),
            true,
        )
        .expect("engine")
    }

    fn put_on_battlefield(engine: &mut GameEngine, card_id: &str) -> ObjectId {
        let oid = engine
            .state
            .objects
            .values()
            .find(|object| object.owner == 0 && object.card_id == card_id)
            .expect("card in deck")
            .id;
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            oid,
            Zone::Battlefield,
            Some(0),
        )
        .expect("move to battlefield");
        oid
    }

    fn commander_engine_deck(mainboard: &[&str], commanders: &[&str]) -> EngineDeck {
        EngineDeck {
            mainboard: mainboard.iter().map(|name| (*name).to_owned()).collect(),
            commanders: commanders.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    #[test]
    fn declared_commander_designation_survives_zones_and_excludes_same_name_copies() {
        let mut engine = GameEngine::new_with_commander_decks(
            tricerules_cards::registry::global(),
            821,
            &[0, 1],
            20,
            Some(vec![
                commander_engine_deck(
                    &["kami_of_the_crescent_moon"; 10],
                    &["kami_of_the_crescent_moon"],
                ),
                commander_engine_deck(&["forest"; 10], &[]),
            ]),
            true,
        )
        .unwrap();
        let commander = engine.state.players[0].command_zone[0];
        let ordinary = engine.state.players[0].hand[0];
        assert_eq!(
            engine.state.objects[&commander].card_id,
            engine.state.objects[&ordinary].card_id
        );
        assert_eq!(
            engine.state.players[0].declared_commander_object_ids,
            [commander]
        );
        assert!(!engine.state.players[0]
            .declared_commander_object_ids
            .contains(&ordinary));
        for zone in [
            Zone::Battlefield,
            Zone::Hand,
            Zone::Library,
            Zone::Exile,
            Zone::Command,
        ] {
            resolution::move_object_to_zone(
                &mut engine.state,
                engine.registry,
                commander,
                zone,
                Some(1),
            )
            .unwrap();
            assert_eq!(
                engine.state.players[0].declared_commander_object_ids,
                [commander]
            );
            assert!(engine.state.players[1]
                .declared_commander_object_ids
                .is_empty());
        }
        let copied = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let mut copy = engine.state.objects[&commander].clone();
        copy.id = copied;
        copy.zone = Zone::Battlefield;
        copy.copiable_values = engine.copiable_values_for(commander);
        engine.state.objects.insert(copied, copy);
        engine.state.players[0].battlefield.push(copied);
        assert_eq!(
            engine.state.objects[&copied].card_id,
            engine.state.objects[&commander].card_id
        );
        assert!(!engine.state.players[0]
            .declared_commander_object_ids
            .contains(&copied));
        assert_eq!(
            engine.state.players[0].declared_commander_object_ids,
            [commander]
        );
    }

    #[test]
    fn commander_identity_stays_outside_library_and_drives_dynamic_mana_for_current_controller() {
        let mainboard = [
            "arcane_signet",
            "command_tower",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
        ];
        let mut engine = GameEngine::new_with_commander_decks(
            tricerules_cards::registry::global(),
            821,
            &[0, 1],
            20,
            Some(vec![
                commander_engine_deck(&mainboard, &["atraxa,_praetors_voice"]),
                commander_engine_deck(&["forest"; 10], &["kami_of_the_crescent_moon"]),
            ]),
            true,
        )
        .expect("Commander decks resolve");

        assert_eq!(
            engine.state.players[0].color_identity,
            [Color::White, Color::Blue, Color::Black, Color::Green]
        );
        assert_eq!(engine.state.players[1].color_identity, [Color::Blue]);
        assert_eq!(engine.state.players[0].command_zone.len(), 1);
        assert_eq!(engine.state.players[1].command_zone.len(), 1);
        assert_eq!(engine.state.players[0].library.len(), 3);
        assert!(engine.state.players[0]
            .command_zone
            .iter()
            .all(|object_id| {
                engine.state.objects[object_id].zone == Zone::Command
                    && engine.state.objects[object_id].owner == 0
            }));

        let expected = [
            ManaAmount {
                w: 1,
                ..Default::default()
            },
            ManaAmount {
                u: 1,
                ..Default::default()
            },
            ManaAmount {
                b: 1,
                ..Default::default()
            },
            ManaAmount {
                g: 1,
                ..Default::default()
            },
        ];
        for card_id in ["arcane_signet", "command_tower"] {
            let source = put_on_battlefield(&mut engine, card_id);
            let ability = &engine
                .registry
                .get(card_id)
                .unwrap()
                .primary_face()
                .activated_abilities[0];
            assert_eq!(
                engine.active_mana_options(source, ability),
                Some(expected.to_vec())
            );
            // Color identity follows the source's current controller, not its owner.
            engine.state.players[0]
                .battlefield
                .retain(|object_id| *object_id != source);
            engine.state.players[1].battlefield.push(source);
            {
                let object = engine.state.objects.get_mut(&source).unwrap();
                object.base_controller = 1;
                object.controller = 1;
            }
            assert_eq!(
                engine.active_mana_options(source, ability),
                Some(vec![ManaAmount {
                    u: 1,
                    ..Default::default()
                }])
            );
            {
                let object = engine.state.objects.get_mut(&source).unwrap();
                object.base_controller = 0;
                object.controller = 0;
            }
            engine.state.players[1]
                .battlefield
                .retain(|object_id| *object_id != source);
            engine.state.players[0].battlefield.push(source);
        }
    }

    #[test]
    fn commander_identity_is_frozen_across_zone_and_color_changes() {
        let mainboard = [
            "arcane_signet",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
            "forest",
        ];
        let mut engine = GameEngine::new_with_commander_decks(
            tricerules_cards::registry::global(),
            823,
            &[0, 1],
            20,
            Some(vec![
                commander_engine_deck(&mainboard, &["atraxa,_praetors_voice"]),
                commander_engine_deck(&["forest"; 9], &[]),
            ]),
            true,
        )
        .expect("Commander declaration resolves");
        let identity = engine.state.players[0].color_identity.clone();
        assert_eq!(
            identity,
            [Color::White, Color::Blue, Color::Black, Color::Green]
        );

        let commander = engine.state.players[0].command_zone[0];
        let signet = put_on_battlefield(&mut engine, "arcane_signet");
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            commander,
            Zone::Battlefield,
            Some(0),
        )
        .expect("commander moves to battlefield");
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(commander),
            kind: ContinuousEffectKind::Layer5SetColors(vec![Color::Red]),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 0,
        });
        assert_eq!(
            engine
                .characteristics(commander)
                .expect("battlefield characteristics")
                .colors,
            [Color::Red]
        );
        assert_eq!(engine.state.players[0].color_identity, identity);

        let signet_ability = &engine
            .registry
            .get("arcane_signet")
            .unwrap()
            .primary_face()
            .activated_abilities[0];
        let options = engine.active_mana_options(signet, signet_ability).unwrap();
        assert_eq!(
            options,
            vec![
                ManaAmount {
                    w: 1,
                    ..Default::default()
                },
                ManaAmount {
                    u: 1,
                    ..Default::default()
                },
                ManaAmount {
                    b: 1,
                    ..Default::default()
                },
                ManaAmount {
                    g: 1,
                    ..Default::default()
                },
            ]
        );

        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            commander,
            Zone::Graveyard,
            None,
        )
        .expect("commander leaves battlefield");
        assert_eq!(engine.state.players[0].color_identity, identity);
        for zone in [Zone::Graveyard, Zone::Hand, Zone::Library] {
            if engine.state.objects[&commander].zone != zone {
                move_object_to_zone(&mut engine.state, engine.registry, commander, zone, None)
                    .expect("commander moves through engine zone handling");
            }
            assert!(engine.state.players[0].command_zone.is_empty());
            assert!(engine.state.players[0].has_declared_commander);
            assert_eq!(
                engine.activated_life_cost(0, &[AbilityCost::PayCommanderColorIdentityLife]),
                Some(4)
            );
        }
        assert_eq!(
            engine.active_mana_options(signet, signet_ability),
            Some(options)
        );
    }

    #[test]
    fn commander_setup_only_definition_cannot_enter_a_mainboard() {
        let registry = Box::leak(Box::new(
            tricerules_cards::CardRegistry::from_chunks_and_tokens(&[
                r#"(id: "setup_only_fixture", name: "Setup Only Fixture", face_id: "setup_only_fixture",
                    types: ["Creature"], power: 1, toughness: 1, commander_setup_only: true)"#,
            ], &[]).expect("setup-only fixture"),
        ));
        let result = GameEngine::new_with_commander_decks(
            registry,
            23,
            &[0, 1],
            20,
            Some(vec![
                commander_engine_deck(&["setup_only_fixture"], &[]),
                commander_engine_deck(&[], &[]),
            ]),
            false,
        );
        assert!(matches!(
            result,
            Err(EngineError::Illegal(
                "Commander setup-only card cannot be used in a mainboard"
            ))
        ));
    }

    #[test]
    fn war_room_initial_declaration_distinguishes_colorless_from_absent_commander() {
        let engine = GameEngine::new_with_commander_decks(
            tricerules_cards::registry::global(),
            510_030,
            &[7, 19],
            20,
            Some(vec![
                commander_engine_deck(&["forest"; 10], &["viv_vision,_teen_synthezoid"]),
                commander_engine_deck(&["forest"; 10], &[]),
            ]),
            true,
        )
        .unwrap();
        assert!(engine.state.players[0].color_identity.is_empty());
        assert!(engine.state.players[1].color_identity.is_empty());
        assert!(engine.state.players[0].has_declared_commander);
        assert!(!engine.state.players[1].has_declared_commander);
        assert_eq!(
            engine.activated_life_cost(7, &[AbilityCost::PayCommanderColorIdentityLife]),
            Some(0)
        );
        assert_eq!(
            engine.activated_life_cost(19, &[AbilityCost::PayCommanderColorIdentityLife]),
            None
        );
        assert_eq!(
            engine.activated_life_cost(
                7,
                &[
                    AbilityCost::PayLife { amount: 2 },
                    AbilityCost::PayCommanderColorIdentityLife,
                    AbilityCost::PayLife { amount: 3 }
                ]
            ),
            Some(5)
        );
        assert_eq!(
            engine.activated_life_cost(
                7,
                &[
                    AbilityCost::PayLife { amount: u32::MAX },
                    AbilityCost::PayLife { amount: 1 }
                ]
            ),
            None
        );
    }

    #[test]
    fn commander_mana_without_a_declared_identity_remains_a_zero_output_mana_ability() {
        let mut engine = GameEngine::new_with_commander_decks(
            tricerules_cards::registry::global(),
            822,
            &[0, 1],
            20,
            Some(vec![
                commander_engine_deck(
                    &[
                        "arcane_signet",
                        "forest",
                        "forest",
                        "forest",
                        "forest",
                        "forest",
                        "forest",
                        "forest",
                    ],
                    &[],
                ),
                commander_engine_deck(&["forest"; 8], &[]),
            ]),
            true,
        )
        .expect("no-commander setup is explicit");
        let source = put_on_battlefield(&mut engine, "arcane_signet");
        let ability = &engine
            .registry
            .get("arcane_signet")
            .unwrap()
            .primary_face()
            .activated_abilities[0];
        assert!(ability.is_mana_ability());
        assert_eq!(
            engine.active_mana_options(source, ability),
            Some(vec![ManaAmount::default()])
        );
        let info = legal_actions::activated_ability_info(
            &engine,
            source,
            &EffectiveActivatedAbility::authored(
                0,
                ability.clone(),
                engine.ability_definition(source, 0, vec![ability.ability_id.clone()]),
            ),
        );
        assert!(info.is_mana_ability);
        assert!(info.mana_produced.is_empty());
    }

    #[test]
    fn issue_176_mana_value_tracks_faces_copies_rooms_and_face_down() {
        let mut engine = engine_with(&[
            "village_ironsmith_ironfang",
            "akki_lavarunner_tok-tok,_volcano_born",
            "derelict_attic_widows_walk",
            "cragcrown_pathway_timbercrown_pathway",
            "grizzly_bears",
        ]);
        let bear = put_on_battlefield(&mut engine, "grizzly_bears");
        let transformed = put_on_battlefield(&mut engine, "village_ironsmith_ironfang");
        engine
            .state
            .objects
            .get_mut(&transformed)
            .unwrap()
            .face_up_index = 1;
        assert_eq!(engine.characteristics(transformed).unwrap().mana_value, 2);
        let values = engine.copiable_values_for(transformed).unwrap();
        engine.state.objects.get_mut(&bear).unwrap().copiable_values = Some(values);
        assert_eq!(
            engine.characteristics(bear).unwrap().mana_value,
            0,
            "copy of a back face has no mana cost"
        );

        let flip = put_on_battlefield(&mut engine, "akki_lavarunner_tok-tok,_volcano_born");
        engine.state.objects.get_mut(&flip).unwrap().face_up_index = 1;
        assert_eq!(engine.characteristics(flip).unwrap().mana_value, 4);
        let values = engine.copiable_values_for(flip).unwrap();
        engine.state.objects.get_mut(&bear).unwrap().copiable_values = Some(values);
        assert_eq!(
            engine.characteristics(bear).unwrap().mana_value,
            4,
            "flip copies retain the mana cost"
        );
        engine.state.objects.get_mut(&bear).unwrap().face_down = true;
        assert_eq!(engine.characteristics(bear).unwrap().mana_value, 0);
        let face_down = engine.copiable_values_for(bear).unwrap();
        let object = engine.state.objects.get_mut(&bear).unwrap();
        object.face_down = false;
        object.copiable_values = None;
        object.token_origin = Some(face_down);
        assert_eq!(engine.characteristics(bear).unwrap().mana_value, 0);
        let values = engine.copiable_values_for(flip).unwrap();
        engine.state.objects.get_mut(&bear).unwrap().token_origin = Some(values);
        assert_eq!(
            engine.characteristics(bear).unwrap().mana_value,
            4,
            "token status does not erase a copied mana cost"
        );

        let room = put_on_battlefield(&mut engine, "derelict_attic_widows_walk");
        engine.state.room_states.insert(room, RoomState::default());
        assert_eq!(engine.characteristics(room).unwrap().mana_value, 0);
        engine.transition_room_door(room, 0).unwrap();
        assert_eq!(engine.characteristics(room).unwrap().mana_value, 3);
        engine.transition_room_door(room, 1).unwrap();
        assert_eq!(engine.characteristics(room).unwrap().mana_value, 7);

        let land = put_on_battlefield(&mut engine, "cragcrown_pathway_timbercrown_pathway");
        engine.state.objects.get_mut(&land).unwrap().face_up_index = 1;
        assert_eq!(engine.characteristics(land).unwrap().mana_value, 0);
    }

    #[test]
    fn runtime_token_room_keeps_both_doors_and_starts_locked() {
        let mut engine = engine_with(&["derelict_attic_widows_walk"]);
        let oid = put_on_battlefield(&mut engine, "derelict_attic_widows_walk");
        let values = engine.copiable_values_for(oid).unwrap();
        let object = engine.state.objects.get_mut(&oid).unwrap();
        object.card_id = "inline_room".into();
        object.token_origin = Some(values);
        engine.state.room_states.insert(oid, RoomState::default());
        assert_eq!(engine.room_faces(oid).map(<[CardFace]>::len), Some(2));
        assert!(engine.effective_face(oid).unwrap().name.is_empty());
        engine.transition_room_door(oid, 0).unwrap();
        assert_eq!(engine.effective_face(oid).unwrap().name, "Derelict Attic");
    }

    #[test]
    fn internal_transform_and_flip_obey_layout_semantics() {
        let mut engine = engine_with(&[
            "cragcrown_pathway_timbercrown_pathway",
            "akki_lavarunner_tok-tok,_volcano_born",
            "fire_ice",
        ]);
        let mdfc = put_on_battlefield(&mut engine, "cragcrown_pathway_timbercrown_pathway");
        let flip = put_on_battlefield(&mut engine, "akki_lavarunner_tok-tok,_volcano_born");
        let split = put_on_battlefield(&mut engine, "fire_ice");
        let mut events = vec![];

        assert!(engine
            .change_permanent_face(mdfc, FaceChangeAction::Transform, &mut events)
            .unwrap());
        assert_eq!(engine.state.objects[&mdfc].face_up_index, 1);
        assert!(engine
            .change_permanent_face(flip, FaceChangeAction::Flip, &mut events)
            .unwrap());
        assert_eq!(engine.state.objects[&flip].face_up_index, 1);
        let tok_tok = engine
            .characteristics(flip)
            .expect("flipped characteristics");
        assert_eq!(tok_tok.power, Some(2));
        assert_eq!(tok_tok.toughness, Some(2));
        assert!(!engine
            .change_permanent_face(flip, FaceChangeAction::Flip, &mut events)
            .unwrap());
        assert_eq!(
            engine.state.objects[&flip].face_up_index, 1,
            "flip is one-way"
        );
        assert!(!engine
            .change_permanent_face(split, FaceChangeAction::Transform, &mut events)
            .unwrap());
        assert_eq!(engine.state.objects[&split].face_up_index, 0);
    }

    #[test]
    fn issue_237_intrinsic_faces_are_distinct_from_copy_provenance() {
        let mut engine = engine_with(&["reckless_waif_merciless_predator", "clone"]);
        let waif = put_on_battlefield(&mut engine, "reckless_waif_merciless_predator");
        let clone = put_on_battlefield(&mut engine, "clone");
        let values = engine.copiable_values_for(waif).unwrap();
        engine
            .state
            .objects
            .get_mut(&clone)
            .unwrap()
            .copiable_values = Some(values);
        let snapshot =
            copying::token_copy_snapshot_from(&engine.state, engine.registry, clone).unwrap();
        assert!(
            snapshot.faces.is_none(),
            "single-faced Clone does not acquire intrinsic faces"
        );
        let object = engine.state.objects.get_mut(&clone).unwrap();
        object.token_origin = Some(snapshot.values);
        object.copiable_values = None;
        assert!(!engine
            .change_permanent_face(clone, FaceChangeAction::Transform, &mut vec![])
            .unwrap());

        engine.state.objects.get_mut(&waif).unwrap().face_down = true;
        let hidden =
            copying::token_copy_snapshot_from(&engine.state, engine.registry, waif).unwrap();
        assert!(hidden.faces.is_none());
        assert_eq!(hidden.token_id, "anonymous_creature_token");
        assert!(hidden.values.source_card_id.is_empty());
    }

    #[test]
    fn issue_237_owned_modal_faces_and_copy_overlay_obey_transform_rules() {
        let mut engine = engine_with(&["cragcrown_pathway_timbercrown_pathway", "grizzly_bears"]);
        let token = put_on_battlefield(&mut engine, "cragcrown_pathway_timbercrown_pathway");
        let bear = put_on_battlefield(&mut engine, "grizzly_bears");
        let snapshot =
            copying::token_copy_snapshot_from(&engine.state, engine.registry, token).unwrap();
        let object = engine.state.objects.get_mut(&token).unwrap();
        object.token_faces = snapshot.faces;
        object.token_origin = Some(snapshot.values);
        object.card_id = "owned_modal_token".into();
        let mut events = vec![];
        assert!(engine
            .change_permanent_face(token, FaceChangeAction::Transform, &mut events)
            .unwrap());
        assert_eq!(
            engine.effective_face(token).unwrap().name,
            "Timbercrown Pathway"
        );
        assert_eq!(
            events.len(),
            1,
            "transform emits only FaceChanged, never entry"
        );
        let bear_values = engine.copiable_values_for(bear).unwrap();
        engine
            .state
            .objects
            .get_mut(&token)
            .unwrap()
            .copiable_values = Some(bear_values);
        let copied =
            copying::token_copy_snapshot_from(&engine.state, engine.registry, token).unwrap();
        let faces = copied.faces.unwrap();
        assert_eq!(
            faces.faces[0].face.name, faces.faces[1].face.name,
            "source copy effect applies to both copied faces"
        );
        assert_eq!(faces.faces[0].face.name, "Grizzly Bears");
        assert!(engine
            .change_permanent_face(token, FaceChangeAction::Transform, &mut events)
            .unwrap());
        assert_eq!(
            engine.effective_power(token),
            Some(2),
            "later overlay survives transformation"
        );
        let object = engine.state.objects.get_mut(&token).unwrap();
        let forbidden = &mut object.token_faces.as_mut().unwrap().faces[1].face;
        forbidden.types = vec!["Sorcery".into()];
        forbidden.is_land = false;
        forbidden.is_sorcery = true;
        assert!(
            !engine
                .change_permanent_face(token, FaceChangeAction::Transform, &mut events)
                .unwrap(),
            "copy overlay cannot permit transformation into a nonpermanent face"
        );
        assert_eq!(engine.state.objects[&token].face_up_index, 0);
    }

    #[test]
    fn issue_237_token_transform_refreshes_statics_without_resetting_identity() {
        let mut engine = engine_with(&["reckless_waif_merciless_predator", "grizzly_bears"]);
        let token = put_on_battlefield(&mut engine, "reckless_waif_merciless_predator");
        let bear = put_on_battlefield(&mut engine, "grizzly_bears");
        let snapshot =
            copying::token_copy_snapshot_from(&engine.state, engine.registry, token).unwrap();
        let statics = engine
            .registry
            .get("glorious_anthem")
            .unwrap()
            .primary_face()
            .static_abilities
            .clone();
        let object = engine.state.objects.get_mut(&token).unwrap();
        object.token_origin = Some(snapshot.values);
        object.token_faces = snapshot.faces;
        object.token_faces.as_mut().unwrap().faces[1]
            .face
            .static_abilities = statics;
        object.set_counter(CounterKind::PlusOnePlusOne, 2);
        object.damage = 1;
        let generation = engine.state.zone_change_generation[&token];
        let mut events = vec![];
        assert!(engine
            .change_permanent_face(token, FaceChangeAction::Transform, &mut events)
            .unwrap());
        assert_eq!(engine.effective_power(bear), Some(3));
        assert_eq!(
            engine.state.objects[&token].counter_count(CounterKind::PlusOnePlusOne),
            2
        );
        assert_eq!(engine.state.objects[&token].damage, 1);
        assert_eq!(engine.state.zone_change_generation[&token], generation);
        assert!(engine
            .change_permanent_face(token, FaceChangeAction::Transform, &mut events)
            .unwrap());
        assert_eq!(engine.effective_power(bear), Some(2));
        assert_eq!(events.len(), 2);
        assert!(events
            .iter()
            .all(|event| matches!(event.ev, Some(rv1::ruled_event::Ev::FaceChanged(_)))));
    }

    #[test]
    fn leaving_battlefield_resets_face_status() {
        let mut engine = engine_with(&["reckless_waif_merciless_predator"]);
        let oid = put_on_battlefield(&mut engine, "reckless_waif_merciless_predator");
        let mut events = vec![];
        engine
            .change_permanent_face(oid, FaceChangeAction::Transform, &mut events)
            .unwrap();
        let predator = engine
            .characteristics(oid)
            .expect("transformed characteristics");
        assert_eq!(predator.power, Some(3));
        assert_eq!(predator.toughness, Some(2));
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            oid,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        assert_eq!(engine.state.objects[&oid].face_up_index, 0);
    }
}

// Re-export the two helpers that are called from outside the `engine` module tree
// (`crate::custom`) so their long-standing `crate::engine::<fn>` paths keep resolving.
pub use characteristics::Characteristics;
pub(crate) use opening::{
    choose_random_object_for_current_command, shuffle_object_ids_for_current_command,
    shuffle_player_library_for_current_command,
};
pub(crate) use resolution::move_object_to_zone;
pub(crate) use resolution::permanent_moved_event;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("unknown player {0}")]
    UnknownPlayer(PlayerId),
    #[error("illegal command: {0}")]
    Illegal(&'static str),
    #[error("missing card data {0}")]
    MissingCard(String),
    #[error("life numeric range exceeded: {0}")]
    LifeNumericRange(&'static str),
    #[error("power/toughness numeric range exceeded: {0}")]
    PowerToughnessNumericRange(&'static str),
    #[error("damage numeric range exceeded: {0}")]
    DamageNumericRange(&'static str),
    /// Internal: a player must order this command's replacement effects. Never leaves
    /// `apply_command`, which asks instead (see `engine::replacement_order`).
    #[error("a replacement order must be chosen")]
    ReplacementOrderRequired,
    #[error("resolution program invariant failed: {0}")]
    ProgramInvariant(&'static str),
}

fn requires_complete_command_rollback(error: &EngineError) -> bool {
    matches!(
        error,
        EngineError::LifeNumericRange(_)
            | EngineError::PowerToughnessNumericRange(_)
            | EngineError::DamageNumericRange(_)
            | EngineError::ProgramInvariant(_)
    )
}

/// Internal game events emitted at state-change sites to drive the unified trigger-collection pass
/// (CR 603.2). Each variant carries the minimum data needed to identify which triggers match.
#[derive(serde::Serialize, Clone, Debug)]
struct TriggerSourceSnapshot {
    copy_snapshot: Option<Box<TokenCopySnapshot>>,
    /// Exact linked-exile pair occurrence captured with the source's event-time abilities.
    linked_exile_occurrence: Option<LinkedExileOccurrence>,
    /// The linked as-enters choices of the source's current ability occurrence.
    linked_choices: Vec<LinkedChoiceRecord>,
    counters: BTreeMap<CounterKind, u32>,
    designations: Vec<tricerules_card_model::PermanentDesignation>,
    keywords: Vec<Keyword>,
    /// Derived event-time types, captured before any member of a simultaneous departure moves.
    types: Vec<String>,
    supertypes: Vec<String>,
    owner: PlayerId,
    is_token: bool,
    all_creature_types: bool,
    colors: Vec<Color>,
    power_toughness: (Option<i64>, Option<i64>),
    power_above_base: bool,
    object_id: ObjectId,
    card_id: String,
    face_name: String,
    source_concealed: bool,
    controller: PlayerId,
    face_index: usize,
    zone_change_generation: u64,
    face_change_generation: u64,
    attached_to: Option<AttachmentSnapshot>,
    /// Tap payment receipts may be collected after another debit changed the board. Their
    /// ability list already excludes false trigger-time conditions; resolution still rechecks.
    event_conditions_checked: bool,
    triggered_abilities: Vec<(usize, TriggeredAbilityDef, TriggerAbilityOrigin)>,
}

/// One rules instruction, not a whole command or trigger-flush batch. Solitary Sanctuary and
/// Sharae share its actor and post-action observers, but use different trigger cardinalities.
#[derive(Debug)]
struct TapActionSnapshot {
    id: u64,
    actor: PlayerId,
    cast_cost_kind: Option<ObjectCastCostKind>,
    sources: Vec<TriggerSourceSnapshot>,
}

/// Event-time attachment identity captured with a trigger source. Object recipients include
/// their zone-change generation so a leave-and-return permanent cannot satisfy the old relation.
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
enum AttachmentSnapshot {
    Object(ObjectId, u64),
    Player(PlayerId),
}

/// One declared attacker, attacked recipient, and derived defending player (CR 508.1b).
#[derive(Clone, Copy, Debug)]
struct AttackEdgeSnapshot {
    attacker: TriggerObjectRef,
    defender: CombatDefenderTarget,
    defending_player: PlayerId,
}

/// One attacker-blocker relation as it existed at the declaration event. Both endpoints retain
/// generation and controller identity so resolving abilities neither bind to a returned object
/// nor lose the event's controller when the related permanent has left the battlefield.
#[derive(Clone, Copy)]
struct BlockEdgeSnapshot {
    attacker: TriggerObjectRef,
    blocker: TriggerObjectRef,
}

#[derive(Clone)]
struct SpellCopyFact {
    /// Virtual stack occurrence, without a physical card generation (CR 707.10).
    occurrence: StackObjectRef,
    controller: PlayerId,
    matched_card_types: Vec<CardTypeFilter>,
}

#[derive(Clone)]
enum GameEvent {
    Discarded(crate::state::DiscardBatch),
    /// One completed waterbend, earthbend, firebend or airbend (Avatar Aang).
    Bent {
        player: PlayerId,
    },
    /// CR 701.59a: one completed collect evidence action, however many cards it exiled.
    EvidenceCollected {
        player: PlayerId,
    },
    /// CR 701.34a: a completed Proliferate action is distinct even when it affects no recipients.
    Proliferated {
        player: PlayerId,
    },
    /// CR 701.68d: completion, independently of the resulting counter count.
    Blighted(crate::state::BlightReceipt),
    ZoneChanges(zone_events::ZoneEventBatch),
    EntersBattlefield {
        object_id: ObjectId,
        chosen_x: u32,
        entry_cause: Option<crate::state::TriggerUseKey>,
    },
    /// One completed search operation. Keep the searcher distinct from the library owner so
    /// "an opponent searches their library" cannot match a search of somebody else's library.
    LibrarySearched {
        searcher: PlayerId,
        library_owner: PlayerId,
    },
    /// CR 122.6, 714.2b: one atomic counter-placement edge. Chapter triggers inspect the exact
    /// generation and before/after lore counts rather than reconstructing an event from state.
    CountersPlaced {
        /// Who put the counters there (CR 122.6a for an entering permanent).
        actor: PlayerId,
        object: TriggerObjectRef,
        kind: CounterKind,
        before: u32,
        after: u32,
        read_ahead_entry: bool,
    },
    /// CR 708.8: a face-down permanent was turned face up. Matched after the change, against
    /// the abilities of the face-up permanent.
    TurnedFaceUp {
        object: TriggerObjectRef,
        /// The X paid in the cost that turned it face up; zero for a cost without X or an effect.
        chosen_x: u32,
    },
    /// CR 701.27: a permanent transformed. Matched after the change, against the abilities of the
    /// face now up (CR 701.27f).
    Transformed {
        object: TriggerObjectRef,
    },
    /// CR 702.170a / 702.170c: an exiled card became plotted. Matched against that card's
    /// abilities that function from exile.
    BecamePlotted {
        object: TriggerObjectRef,
    },
    /// CR 702.29c: a card was discarded to pay the cost of its own cycling ability. `card` is the
    /// incarnation the discard made of it, in whatever zone it ended up. Emitted with the
    /// ability's other cost events, alongside its `Discarded`.
    Cycled {
        card: TriggerObjectRef,
        /// The X paid in the cycling cost; zero for a cost without X.
        chosen_x: u32,
    },
    /// One actual untapped-to-tapped status edge. The generation and controller are captured at
    /// the event boundary so attached-object triggers never rebind after a zone change.
    BecameTapped {
        object: TriggerObjectRef,
        is_creature: bool,
        action: Arc<TapActionSnapshot>,
    },
    /// CR 702.171c / 702.122b: one creature was tapped to pay the cost of a permanent's saddle
    /// or crew ability. Emitted with the ability's other cost events, after its `BecameTapped`.
    TappedForKeywordCost(crate::state::KeywordCostTapFact),
    /// CR 702.171b: an effect made this permanent incarnation saddled (it may already have been).
    /// `first_this_turn` is captured with the event, so a later saddling never reads as first.
    BecameSaddled {
        object: TriggerObjectRef,
        first_this_turn: bool,
    },
    /// A source moved from the battlefield to another zone. The complete pre-move snapshot is
    /// required by CR 603.10a lookback, including when several observers leave simultaneously.
    LeavesBattlefield {
        source: TriggerSourceSnapshot,
    },
    /// A controller performed the sacrifice action. This remains distinct from destruction and
    /// other battlefield-to-graveyard events even when a replacement changes the destination.
    Sacrificed {
        source: TriggerSourceSnapshot,
        player: PlayerId,
    },
    /// CR 709.5c: one locked-to-unlocked designation edge. `fully_unlocked` is computed from the
    /// same mutation so the door's own trigger and eerie observers share one APNAP group.
    RoomDoorUnlocked {
        object_id: ObjectId,
        face_index: usize,
        player: PlayerId,
        fully_unlocked: bool,
    },
    /// CR 716.2a: a Class-level designation changed on this exact battlefield object.
    ClassLevelChanged {
        source: TriggerObjectRef,
        from_level: u32,
        to_level: u32,
    },
    /// `card_id` and `controller` must be captured before the zone move (object may be gone).
    Dies {
        source: TriggerSourceSnapshot,
        was_creature: bool,
    },
    /// CR 508.1m: one simultaneous declaration group. Keeping the attacking player and complete
    /// member set together lets source-participating triggers count across every defending
    /// destination, and gives future controller-wide or filtered attack predicates the same
    /// canonical event instead of reconstructing a group from per-creature edges.
    AttackersDeclared {
        attacking_player: PlayerId,
        attacks: Vec<AttackEdgeSnapshot>,
    },
    /// CR 509.3b/d: the complete simultaneous blocker declaration, represented as individual
    /// edges because both "blocks" and "becomes blocked by a creature" trigger once per edge.
    BlockersDeclared {
        edges: Vec<BlockEdgeSnapshot>,
    },
    /// One source-recipient occurrence of damage that was actually dealt after prevention.
    DamageDealt {
        event: damage::DamageEvent,
    },
    /// The engine reached the trigger-collection boundary for one typed phase or step. This is
    /// deliberately separate from the public `PhaseChanged` event: the latter updates clients,
    /// while this event snapshots every battlefield trigger source before priority. Draw-step
    /// collection happens after the turn-based draw (CR 504.1-2), preserving that load-bearing
    /// ordering while using the same vocabulary as the other phase boundaries.
    PhaseBegan {
        phase: rv1::PhaseId,
        active_player: PlayerId,
    },
    /// CR 502.3: one committed active-player untap action. The count excludes replacement,
    /// prohibited and no-op attempts and is consumed by "untap one or more" triggers.
    UntapStepCompleted {
        active_player: PlayerId,
        untapped_count: u32,
    },
    /// One card successfully moved from a library to a hand. `ordinal` is that player's
    /// one-based draw number in the current turn after this committed draw.
    CardDrawn {
        drawer: PlayerId,
        ordinal: u32,
    },
    /// A player gained life (CR 118.3). One event per life-gain *event*, not per point: gaining 3
    /// life fires this once, while two lifelink creatures dealing damage in the same combat-damage
    /// step fire it twice. Emitted only by `resolution::life::apply_life_gain`, the single funnel
    /// for every gain edge. The amount is deliberately not carried — no trigger reads it; a
    /// "gain that much" payoff adds it with its first card.
    LifeGained {
        player: PlayerId,
        /// Captured before the gain commits, so batched simultaneous lifelink events keep their
        /// distinct first/second order even when triggers are collected together afterward.
        first_this_turn: bool,
    },
    /// CR 701.25d: one completed surveil action. This is emitted after the complete library
    /// partition, including any retained-card ordering, even when the library was empty.
    Surveilled {
        player: PlayerId,
    },
    /// CR 701.16a: one completed investigate action, after its Clue token entered (or a token
    /// replacement left nothing to enter). "Investigate twice" emits two events. Erdwal
    /// Illuminator and Wernog, Rider's Chaplain observe investigating; no trigger reads it yet.
    Investigated {
        player: PlayerId,
    },
    /// CR 701.44b: one completed explore action. The exact permanent generation and controller
    /// are retained even when no counter or library action was possible.
    Explored {
        object: TriggerObjectRef,
    },
    /// CR 701.50f: one completed connive action (connive 0 emits none, CR 701.50e). The exact
    /// permanent generation and its event-time controller are retained even when it left the
    /// battlefield first (CR 701.50b). Glorious Purpose and Ultron, Unlimited observe conniving;
    /// no trigger reads it yet.
    Connived {
        object: TriggerObjectRef,
    },
    /// CR 700.13: one completed original cast, activation, or triggered stack placement.
    /// Internal only; target identities and private information never enter a history payload.
    CrimeCommitted {
        player: PlayerId,
    },
    /// CR 601.2i: a completed cast with immutable event-time characteristics.
    SpellCast {
        fact: crate::state::SpellCastFact,
    },
    /// A committed spell copy is an occurrence without a cast or a cast-history entry.
    SpellCopied {
        fact: SpellCopyFact,
    },
    /// CR 602.2b: all costs of this nonmana ability have committed and it is on the stack.
    AbilityActivated {
        controller: PlayerId,
        stack_object: StackObjectRef,
    },
    /// CR 700.14: one committed spell mana debit. No protocol event or client spending ledger.
    ManaSpentCastingSpell {
        player: PlayerId,
        before: u64,
        after: u64,
    },
    /// A spell or ability has legally acquired its final targets. `targets` intentionally keeps
    /// duplicates for the stack object's own semantics; trigger collection deduplicates watched
    /// objects so one object becoming a target multiple times fires each watcher only once.
    TargetsChosen {
        controller: PlayerId,
        source: TargetingSourceKind,
        stack_object: StackObjectRef,
        targets: Vec<StackTarget>,
        /// Earlier targeting this turn of the permanents named here, captured when the event was
        /// built so that recording this event cannot make it look like a repeat.
        earlier_targeting: Vec<crate::state::TargetedPermanentFact>,
    },
}

fn leaves_and_dies_events(
    source: TriggerSourceSnapshot,
    was_creature: bool,
    died: bool,
) -> Vec<GameEvent> {
    let mut events = vec![GameEvent::LeavesBattlefield {
        source: source.clone(),
    }];
    if died {
        events.push(GameEvent::Dies {
            source,
            was_creature,
        });
    }
    events
}

fn sacrifice_events(
    source: TriggerSourceSnapshot,
    was_creature: bool,
    player: PlayerId,
    died: bool,
) -> Vec<GameEvent> {
    let mut events = vec![GameEvent::Sacrificed {
        source: source.clone(),
        player,
    }];
    events.extend(leaves_and_dies_events(source, was_creature, died));
    events
}

/// Engine-resolved deck identity. Commander declarations remain physically separate from the
/// mainboard and are the only input used to derive the player's color identity.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EngineDeck {
    pub mainboard: Vec<String>,
    pub commanders: Vec<String>,
}

#[derive(Clone)]
pub struct GameEngine {
    pub state: GameState,
    pending_spell_cast_internal: Option<casting::PendingSpellCastInternal>,
    pending_ability_activation_internal: Option<activation::PendingAbilityActivationInternal>,
    pending_counter_cost_internal: Option<activation::PendingCounterCostInternal>,
    /// Boxed: it holds two whole game states, which would otherwise take most of every engine value.
    pending_attack_declaration_internal: Option<Box<combat::PendingAttackDeclarationInternal>>,
    /// Shared process-wide registry (`tricerules_cards::registry::global()`); read-only.
    registry: &'static CardRegistry,
    /// Debug-only: whether this session accepts `DevCommand` (see `engine::dev`). Off unless the
    /// sidecar explicitly enabled it; never settable by a command.
    dev_commands_enabled: bool,
    /// Last hand/library object-id sequence broadcast per player, backing the zone view's
    /// `private_zones_unchanged` (see [`GameEngine::ev_zone_view_sync_tracked`]).
    ///
    /// Engine-local rather than part of [`GameState`]: it never affects a rules decision, only
    /// which bytes a batch carries. It stays replay-safe because it is a pure function of the
    /// applied command sequence — a replay from a fresh engine walks the same commands and so
    /// omits the same views. Empty here means "nothing broadcast yet", which is what forces the
    /// first view of a session to be full.
    private_zone_cache: HashMap<PlayerId, PrivateZoneSnapshot>,
    /// Inputs that produced the last full public battlefield view. Kept outside `GameState`
    /// because it controls emission only and can never affect a rules decision.
    battlefield_view_cache: Option<BattlefieldViewSnapshot>,
    /// Derived companion to `battlefield_view_cache`. Its inputs are included in that snapshot,
    /// so an unchanged battlefield view can reuse this without another characteristics pass.
    first_strike_step_pending_cache: bool,
    /// Derived-query cache, active only inside a [`read_memo::ReadMemoScope`]. Never part of
    /// state or replay; a clone starts empty.
    read_memo: read_memo::ReadMemo,
}

/// A player's concealed-zone contents as last broadcast, compared to decide whether the next
/// zone view may omit them.
///
/// Object ids, not card ids: `GameObject::card_id` is fixed for an object's lifetime (transform
/// moves `face_up_index`, not `card_id`), so the oid sequence determines the card-id sequence
/// exactly — and comparing oids does none of the string cloning the omission exists to avoid.
#[derive(Clone, Default, PartialEq, Eq)]
struct PrivateZoneSnapshot {
    hand: Vec<ObjectId>,
    library: Vec<ObjectId>,
}

/// Cheap, rules-state inputs that completely determine every serialized `BattlefieldObject`.
/// Comparing this before building the protobuf avoids characteristic-layer evaluation, registry
/// ability formatting, keyword scans, and string allocation on unchanged batches.
#[derive(Clone, PartialEq, Eq)]
struct BattlefieldViewSnapshot {
    players: Vec<PlayerBattlefieldSnapshot>,
    duplicant_linked_exile_characteristics: Vec<DuplicantLinkedExileSnapshot>,
    continuous_effects: Vec<ContinuousEffect>,
    static_emblems: Vec<StaticEmblemInstance>,
    activation_uses_this_turn: HashMap<ActivationUseKey, u32>,
    chain_veil_permissions: Vec<ChainVeilPermission>,
    activation_uses_per_object: HashMap<PersistentActivationUseKey, u32>,
    modes_chosen: HashMap<crate::state::ModeMemoryKey, BTreeSet<tricerules_card_model::ModeId>>,
    activated_ability_slots: BTreeMap<ObjectId, ActivatedAbilitySlotLedger>,
    turn_history: TurnHistory,
    active_player: PlayerId,
    turn_step: TurnStep,
    cleanup_priority_active: bool,
    stack_empty: bool,
    combat: Option<BattlefieldCombatSnapshot>,
}

#[derive(Clone, PartialEq, Eq)]
struct DuplicantLinkedExileSnapshot {
    source_object_id: ObjectId,
    source_zone_change_generation: u64,
    source_copy_revision: u64,
    linked_pair: LinkedExileKey,
    linked_objects: Vec<LinkedExileCharacteristicSnapshot>,
}

#[derive(Clone, PartialEq, Eq)]
struct LinkedExileCharacteristicSnapshot {
    object_id: ObjectId,
    recorded_zone_change_generation: u64,
    current_zone_change_generation: u64,
    zone: Option<Zone>,
    types: Option<Vec<String>>,
    all_creature_types: Option<bool>,
    power: Option<i64>,
    toughness: Option<i64>,
}

#[derive(Clone, PartialEq, Eq)]
struct BattlefieldCombatSnapshot {
    attacking: Vec<ObjectId>,
    blocking: Vec<ObjectId>,
    blockers: Vec<(ObjectId, Vec<ObjectId>)>,
    first_strike_damage_done: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct PlayerBattlefieldSnapshot {
    player_id: PlayerId,
    object_ids: Vec<ObjectId>,
    objects: Vec<BattlefieldObjectSnapshot>,
}

#[derive(Clone, PartialEq, Eq)]
struct BattlefieldObjectSnapshot {
    linked_choice_labels: Vec<String>,
    preparation: Option<PreparedPermanentDesignation>,
    phased_out: bool,
    object_id: ObjectId,
    card_id: String,
    owner: PlayerId,
    controller: Option<PlayerId>,
    zone: Zone,
    tapped: bool,
    summoning_sick: bool,
    power: Option<i32>,
    toughness: Option<i32>,
    damage: u32,
    counters: BTreeMap<CounterKind, u32>,
    attached_to: Option<AttachmentRecipient>,
    face_up_index: usize,
    face_down: bool,
    room_state: Option<RoomState>,
    battle_protector: Option<PlayerId>,
    zone_change_generation: u64,
    copy_revision: u64,
}

/// CR 701.19 / 701.20: set `oid`'s tap status directly, returning whether it actually changed.
///
/// Rules-driven untaps use [`attempt_untap`] first so replacement effects are applied. The direct
/// path remains necessary for undoing an uncommitted mana-payment tap: undo restores transaction
/// state and is not a new game event to replace.
///
/// Deliberately **not** used by the zone-change reset in `move_object_to_zone`: CR 400.7 makes
/// that a new object with no tap state, not a permanent becoming untapped.
///
/// A no-op (returning `false`) for an unknown object or one already in the requested state.
///
/// Every *becomes untapped* edge is also recorded in `GameState::untapped_this_command`, which
/// `apply_command` drains into the batch's `PermanentsUntapped` event. Servatrice refuses
/// engine-driven untaps mid-turn (they would stomp a player's manual taps), so without that
/// explicit edge an untap effect leaves the client drawing the permanent sideways while the
/// engine considers it untapped.
fn set_tapped(state: &mut GameState, oid: ObjectId, tapped: bool) -> bool {
    match state.objects.get_mut(&oid) {
        Some(o) if o.tapped != tapped => {
            o.tapped = tapped;
            if !tapped {
                state.untapped_this_command.push(oid);
            }
            true
        }
        _ => false,
    }
}

impl GameEngine {
    fn object_payment_contribution(
        &self,
        oid: ObjectId,
        kind: ObjectContributionKind,
        keyword: Option<ActivatedKeyword>,
    ) -> Option<i64> {
        match kind {
            ObjectContributionKind::ManaValue => {
                let object = self.state.objects.get(&oid)?;
                self.registry
                    .get(&object.card_id)
                    .map(|definition| i64::from(definition.mana_value_outside_stack()))
            }
            ObjectContributionKind::CurrentPower => {
                let characteristics = self.characteristics(oid)?;
                let power = characteristics.signed_power.unwrap_or(0);
                let Some(keyword) = keyword else {
                    return Some(power);
                };
                // CR 609.4: "as though" applies to this payment only. CR 613.11: bonuses from
                // several abilities accumulate; toughness replaces power, so none of them apply.
                let mut bonus = 0_i64;
                for contribution in self.keyword_cost_contributions(oid, keyword) {
                    match contribution {
                        KeywordCostPower::Toughness => {
                            return Some(characteristics.signed_toughness.unwrap_or(0));
                        }
                        KeywordCostPower::PowerPlus(amount) => bonus += i64::from(amount),
                    }
                }
                Some(power + bonus)
            }
        }
    }

    /// The functioning "saddles Mounts and crews Vehicles as though ..." abilities `oid` has for
    /// `keyword`.
    fn keyword_cost_contributions(
        &self,
        oid: ObjectId,
        keyword: ActivatedKeyword,
    ) -> Vec<KeywordCostPower> {
        let contributions =
            continuous::active_static_abilities_from(&self.state, self.registry, oid)
                .into_iter()
                .filter_map(|ability| match ability.definition {
                    StaticAbilityDef::ContributesToKeywordCosts(definition)
                        if definition.keywords.contains(&keyword) =>
                    {
                        Some(definition.contribution)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
        if contributions.is_empty()
            || !characteristics::printed_static_source_is_available(&self.state, self.registry, oid)
        {
            return Vec::new();
        }
        contributions
    }

    /// CR 701.26 / 603.10: finish the simultaneous status changes before observing the event.
    /// Callers supply the instructed player explicitly (not the source spell's controller).
    /// Entry state and rollback restoration deliberately bypass this helper.
    fn tap_permanents(&mut self, actor: PlayerId, objects: &[ObjectId]) -> Vec<GameEvent> {
        self.tap_permanents_for_cast_cost(actor, objects, None)
    }

    fn tap_permanents_for_cast_cost(
        &mut self,
        actor: PlayerId,
        objects: &[ObjectId],
        cast_cost_kind: Option<ObjectCastCostKind>,
    ) -> Vec<GameEvent> {
        let mut changed = Vec::new();
        for &oid in objects {
            if self
                .state
                .objects
                .get(&oid)
                .is_some_and(|o| o.zone == Zone::Battlefield)
                && set_tapped(&mut self.state, oid, true)
            {
                changed.push(oid);
            }
        }
        if changed.is_empty() {
            return Vec::new();
        }
        // `TapActionSnapshot::sources` is read only by `BecameTapped` trigger matching.
        let mut sources = self.battlefield_trigger_observers_apnap();
        for source in &mut sources {
            source.triggered_abilities.retain(|(_, ability, _)| {
                self.trigger_while_condition_holds(source.object_id, source.controller, ability)
                    && self.intervening_if_holds(
                        source.object_id,
                        source.controller,
                        ability.intervening_if.as_ref(),
                    )
            });
            source.event_conditions_checked = true;
        }
        let action = Arc::new(TapActionSnapshot {
            id: self.state.next_tap_action_id,
            actor,
            cast_cost_kind,
            sources,
        });
        self.state.next_tap_action_id += 1;
        changed
            .into_iter()
            .filter_map(|oid| {
                let characteristics = self.characteristics(oid)?;
                Some(GameEvent::BecameTapped {
                    object: TriggerObjectRef {
                        object_id: oid,
                        zone_change_generation: self
                            .state
                            .zone_change_generation
                            .get(&oid)
                            .copied()
                            .unwrap_or(0),
                        controller_at_event: characteristics.controller,
                    },
                    is_creature: characteristics.is_creature(),
                    action: Arc::clone(&action),
                })
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum UntapOutcome {
    NoChange,
    Untapped,
    ReplacedByStun,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct PreparedUntap {
    object_id: ObjectId,
    generation: u64,
    remaining_stun: Option<u32>,
}

/// CR 122.1d / 614.1a: apply replacements to one rules-driven untap attempt.
///
/// Stun counters create an applicable replacement only while the permanent is tapped. Removing
/// one counter replaces the entire event, so the permanent stays tapped and no
/// `PermanentsUntapped` edge is published. The application list currently contains only the
/// intrinsic stun-counter rule; when another untap replacement is modeled, this is the shared
/// collection boundary that will feed the existing CR 616 ordering prompt.
pub(super) fn attempt_untap(engine: &mut GameEngine, oid: ObjectId) -> UntapOutcome {
    prepare_untap(engine, oid)
        .map(|plan| commit_untap(engine, plan))
        .unwrap_or(UntapOutcome::NoChange)
}

/// Freeze prohibition and replacement outcomes before a simultaneous action mutates state.
pub(super) fn prepare_untap(engine: &GameEngine, oid: ObjectId) -> Option<PreparedUntap> {
    let object = engine.state.objects.get(&oid)?;
    if object.zone != Zone::Battlefield || !object.tapped {
        return None;
    }
    if engine.characteristics(oid).is_some_and(|c| {
        engine.state.continuous_effects.iter().any(|effect| {
            effect.kind == ContinuousEffectKind::ProhibitUntap
                && characteristics::effect_affects(&engine.state, engine.registry, effect, oid, &c)
        })
    }) {
        return None;
    }
    let stun = object.counter_count(CounterKind::Stun);
    Some(PreparedUntap {
        object_id: oid,
        generation: engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
        remaining_stun: (stun > 0).then(|| stun - 1),
    })
}

/// Prepare an entire rules-driven untap cohort before committing any member.
///
/// The caller supplies only objects it has already selected, including any receipt-generation
/// checks required by that effect. Preparation snapshots current prohibitions and stun
/// replacements for the full cohort; commits still enforce each plan's exact object generation.
pub(super) fn prepare_and_commit_untaps(
    engine: &mut GameEngine,
    object_ids: &[ObjectId],
) -> Vec<ObjectId> {
    let plans = object_ids
        .iter()
        .copied()
        .filter_map(|oid| prepare_untap(engine, oid))
        .collect::<Vec<_>>();

    plans
        .into_iter()
        .filter_map(|plan| {
            let oid = plan.object_id;
            (commit_untap(engine, plan) == UntapOutcome::Untapped).then_some(oid)
        })
        .collect()
}

/// Commit the prepared event for its exact incarnation without re-reading live rule conditions.
pub(super) fn commit_untap(engine: &mut GameEngine, plan: PreparedUntap) -> UntapOutcome {
    let state = &mut engine.state;
    let oid = plan.object_id;
    let Some(object) = state.objects.get(&oid) else {
        return UntapOutcome::NoChange;
    };
    if object.zone != Zone::Battlefield
        || !object.tapped
        || state.zone_change_generation.get(&oid).copied().unwrap_or(0) != plan.generation
    {
        return UntapOutcome::NoChange;
    }
    if let Some(remaining) = plan.remaining_stun {
        state
            .objects
            .get_mut(&oid)
            .expect("untap object remained present")
            .set_counter(CounterKind::Stun, remaining);
        return UntapOutcome::ReplacedByStun;
    }

    if set_tapped(state, oid, false) {
        UntapOutcome::Untapped
    } else {
        UntapOutcome::NoChange
    }
}

/// Build a fresh [`GameObject`] for `card_id` owned by `owner`, seeded from `face`.
///
/// Callers pass the front face (CR 712.4a: a card outside the battlefield shows its front face,
/// whose printed P/T and combat requirements seed the object). Shared by initial library
/// construction and dev conjuring, so a new per-object characteristic is wired up in one place.
///
/// Tokens deliberately do not use this: `create_tokens` forces the combat-requirement flags to
/// false rather than reading them from the token definition.
fn new_object_from_card(
    oid: ObjectId,
    owner: PlayerId,
    card_id: &str,
    zone: Zone,
    face: FaceRef<'_>,
) -> GameObject {
    GameObject {
        id: oid,
        owner,
        // CR 110.2: a card outside the battlefield has no controller; seeding it to the owner
        // keeps the base value meaningful the moment it enters. `move_object_to_zone` sets the
        // real controller on battlefield entry.
        base_controller: owner,
        controller: owner,
        card_id: card_id.to_string(),
        prototyped: false,
        token_origin: None,
        token_faces: None,
        copiable_values: None,
        copy_revision: 0,
        active_copy_occurrence: None,
        zone,
        tapped: false,
        summoning_sick: face.is_creature,
        power: face.power,
        toughness: face.toughness,
        damage: 0,
        deathtouch_damage: false,
        counters: BTreeMap::new(),
        counter_timestamps: BTreeMap::new(),
        attached_to: None,
        regeneration_shields: 0,
        face_up_index: 0,
        face_down: false,
        face_down_effect: None,
        phase_status: None,
    }
}

/// Free-for-all seat counts admitted by the live sidecar. Team formats remain separate and unsupported.
const SUPPORTED_PLAYER_COUNT: std::ops::RangeInclusive<usize> = 2..=4;

impl GameEngine {
    fn clear_all_mana_pools(&mut self) {
        for p in &mut self.state.players {
            p.mana_pool.clear();
        }
    }

    /// CR 106.4 as a phase outside the turn's end finishes: mana kept until end of turn survives.
    fn clear_phase_mana_pools(&mut self) {
        for p in &mut self.state.players {
            p.mana_pool
                .clear_through(tricerules_card_model::primitives::ManaRetention::EndOfCombat);
        }
    }

    /// Empty ordinary step-scoped mana while preserving mana explicitly retained through combat.
    fn clear_step_mana_pools(&mut self) {
        for p in &mut self.state.players {
            p.mana_pool
                .clear_through(tricerules_card_model::primitives::ManaRetention::EndOfStep);
        }
    }

    /// Optional `decks` per player (tricerules id strings); if missing/empty, uses the default M2 test deck.
    ///
    /// When `skip_opening_sequence` is true (scenario tests), opening hands are dealt immediately
    /// like the legacy engine (no choose-first / mulligan prompts).
    pub fn new(
        registry: &'static CardRegistry,
        seed: u64,
        player_ids: &[PlayerId],
        starting_life: i32,
        decks: Option<Vec<Vec<String>>>,
        skip_opening_sequence: bool,
    ) -> Result<Self, EngineError> {
        let decks = decks.map(|decks| {
            decks
                .into_iter()
                .map(|mainboard| EngineDeck {
                    mainboard,
                    commanders: Vec::new(),
                })
                .collect()
        });
        Self::new_with_commander_decks(
            registry,
            seed,
            player_ids,
            starting_life,
            decks,
            skip_opening_sequence,
        )
    }

    /// Create an engine using a validated registry and explicit Commander declarations.
    pub fn new_with_commander_decks(
        registry: &'static CardRegistry,
        seed: u64,
        player_ids: &[PlayerId],
        starting_life: i32,
        decks: Option<Vec<EngineDeck>>,
        skip_opening_sequence: bool,
    ) -> Result<Self, EngineError> {
        Self::new_with_registry(
            seed,
            player_ids,
            starting_life,
            decks,
            skip_opening_sequence,
            registry,
        )
    }

    fn new_with_registry(
        seed: u64,
        player_ids: &[PlayerId],
        starting_life: i32,
        decks: Option<Vec<EngineDeck>>,
        skip_opening_sequence: bool,
        registry: &'static CardRegistry,
    ) -> Result<Self, EngineError> {
        if !SUPPORTED_PLAYER_COUNT.contains(&player_ids.len()) {
            return Err(EngineError::Illegal("free-for-all requires 2 to 4 players"));
        }
        let mut objects = HashMap::new();
        // Player targets in commands use raw `PlayerId` values as `TargetRef.object_id`. Game
        // objects must use disjoint ids so e.g. P1 (id 1) is never confused with object id 1.
        let max_pid: i32 = player_ids.iter().copied().max().unwrap_or(0);
        let mut next_object_id: ObjectId = (max_pid.max(0) as u32).saturating_add(1);
        let mut players = Vec::new();

        for (i, &pid) in player_ids.iter().enumerate() {
            let mut p = PlayerState::new(pid, starting_life);
            let submitted_deck = decks.as_ref().and_then(|decks| decks.get(i));
            p.has_declared_commander =
                submitted_deck.is_some_and(|deck| !deck.commanders.is_empty());
            let deck_list = submitted_deck
                .filter(|deck| !deck.mainboard.is_empty())
                .map(|deck| deck.mainboard.clone())
                .unwrap_or_else(|| events::default_deck_list(i));
            for card_id in deck_list {
                let def = registry
                    .get(&card_id)
                    .ok_or_else(|| EngineError::MissingCard(card_id.clone()))?;
                if def.commander_setup_only {
                    return Err(EngineError::Illegal(
                        "Commander setup-only card cannot be used in a mainboard",
                    ));
                }
                // A library card shows its front face (CR 712.4a), which is also the face whose
                // printed P/T and combat requirements seed the object.
                let oid = next_object_id;
                next_object_id += 1;
                objects.insert(
                    oid,
                    new_object_from_card(oid, pid, &card_id, Zone::Library, def.primary_face()),
                );
                p.library.push_back(oid);
            }
            let mut commander_colors = Vec::new();
            for card_id in submitted_deck
                .map(|deck| deck.commanders.as_slice())
                .unwrap_or_default()
            {
                let def = registry
                    .get(card_id)
                    .ok_or_else(|| EngineError::MissingCard(card_id.clone()))?;
                for color in def.color_identity() {
                    if !commander_colors.contains(&color) {
                        commander_colors.push(color);
                    }
                }
                let oid = next_object_id;
                next_object_id += 1;
                objects.insert(
                    oid,
                    new_object_from_card(oid, pid, card_id, Zone::Command, def.primary_face()),
                );
                p.command_zone.push(oid);
                p.declared_commander_object_ids.push(oid);
            }
            p.color_identity = [
                Color::White,
                Color::Blue,
                Color::Black,
                Color::Red,
                Color::Green,
            ]
            .into_iter()
            .filter(|color| commander_colors.contains(color))
            .collect();
            let mut rng = StdRng::seed_from_u64(
                seed.wrapping_add(i as u64)
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15),
            );
            let mut lib: Vec<ObjectId> = p.library.iter().copied().collect();
            lib.shuffle(&mut rng);
            p.library = lib.into_iter().collect();
            if skip_opening_sequence {
                for _ in 0..crate::state::STARTING_HAND_SIZE {
                    resolution::deal_opening_card(&mut p, &mut objects)?;
                }
            }
            players.push(p);
        }

        let opening = if skip_opening_sequence {
            None
        } else {
            let chooser = player_ids[(seed as usize).wrapping_rem(player_ids.len())];
            Some(OpeningSequence {
                chooser,
                starting_player: None,
                original_starting_player: None,
                mulligan_actor: None,
                bottom: None,
                mulligans_taken: vec![0; player_ids.len()],
                resolved: vec![false; player_ids.len()],
                hand_window: None,
            })
        };
        let chooser_idx = opening
            .as_ref()
            .and_then(|o| player_ids.iter().position(|&id| id == o.chooser))
            .unwrap_or(0);

        let state = GameState {
            seed,
            starting_life,
            automation: BTreeMap::new(),
            players,
            objects,
            last_known_information: Default::default(),
            zone_change_generation: HashMap::new(),
            move_disclosure_receipts: HashMap::new(),
            commander_sba_checked_generations: HashMap::new(),
            battlefield_entry_timestamps: HashMap::new(),
            next_game_rule_timestamp: 0,
            face_change_generation: HashMap::new(),
            room_states: HashMap::new(),
            class_levels: HashMap::new(),
            permanent_designations: BTreeMap::new(),
            prepared_permanents: Default::default(),
            card_copies: Default::default(),
            once_each_turn_uses: Default::default(),
            trigger_object_groups: Vec::new(),
            performed_actions: Vec::new(),
            captured_spell_copies: Default::default(),
            rebound_spell_grants: BTreeSet::new(),
            exiled_instead_of_graveyard_spells: BTreeSet::new(),
            spell_entry_counter_grants: Vec::new(),
            hand_cast_holders: BTreeMap::new(),
            scheduled_rebounds: Vec::new(),
            captured_activated_abilities: Default::default(),
            linked_exile_records: Default::default(),
            pending_replacement_life_gains: Vec::new(),
            replacement_order: Default::default(),
            pending_linked_exile_play: None,
            hideaway_look_permissions: Default::default(),
            linked_choices: Vec::new(),
            active_temporary_copies: Vec::new(),
            battle_protectors: HashMap::new(),
            stack: Vec::new(),
            stack_presentations: HashMap::new(),
            priority_idx: if skip_opening_sequence {
                0
            } else {
                chooser_idx
            },
            active_player_idx: if skip_opening_sequence {
                0
            } else {
                chooser_idx
            },
            extra_turn_queue: Vec::new(),
            normal_turn_resume_player: None,
            phase_schedule: PhaseSchedule::default(),
            turn_ending: None,
            turn_step: TurnStep::Upkeep,
            turn: 1,
            turn_instance: 1,
            next_object_id,
            command_index: 0,
            next_spell_cast_transaction_id: 1,
            pending_spell_cast: None,
            next_attack_declaration_transaction_id: 1,
            pending_attack_declaration: None,
            next_ability_activation_transaction_id: 1,
            pending_ability_activation: None,
            passes_since_stack_change: 0,
            combat_damage_priority_pending: false,
            lands_played_this_turn: 0,
            activation_uses_this_turn: HashMap::new(),
            chain_veil_permissions: Vec::new(),
            next_chain_veil_permission_id: 1,
            activation_uses_per_object: HashMap::new(),
            activated_ability_slots: BTreeMap::new(),
            triggered_once: HashSet::new(),
            trigger_uses_this_turn: HashMap::new(),
            once_each_turn_actions: Default::default(),
            modes_chosen: HashMap::new(),
            next_trigger_grant_id: 0,
            next_tap_action_id: 0,
            active_exile_play_permissions: Vec::new(),
            discard_reference_successors: BTreeMap::new(),
            next_exile_play_permission_group_id: 1,
            graveyard_keyword_grants: Vec::new(),
            turn_history: TurnHistory::default(),
            instructed_loss: false,
            combat: None,
            outcome: None,
            cleanup_discard_player: None,
            cleanup_priority_active: false,
            cleanup_sba_performed: false,
            opening,
            starting_player_idx: 0,
            pending_triggers: VecDeque::new(),
            staged_trigger_groups: VecDeque::new(),
            millennium_calendar_state_trigger_stack_keys: BTreeMap::new(),
            active_event_observers: Vec::new(),
            warped_permanent_incarnations: HashSet::new(),
            warped_exile_incarnations: HashSet::new(),
            spell_entry_facts: HashMap::new(),
            entered_spell_cast_receipts: HashMap::new(),
            observed_object_cohorts: HashMap::new(),
            memory_jar_cohorts: BTreeMap::new(),
            pending_immediate_observer_actions: Vec::new(),
            pending_observer_return_batch: None,
            pending_trigger_order: None,
            pending_resolution: None,
            unshuffled_program_search: None,
            departed_targeted_player_control_cohorts: HashMap::new(),
            next_resolution_prompt_id: BTreeMap::new(),
            pending_replacement_event: None,
            draw_step_progress: None,
            continuous_effects: Vec::new(),
            spell_effects_carry_to_permanent: HashSet::new(),
            static_emblems: Vec::new(),
            skip_next_untap: HashSet::new(),
            damage_prevention_effects: Vec::new(),
            prevented_damage_tallies: BTreeMap::new(),
            damage_modifications: Vec::new(),
            next_damage_modification_id: 1,
            damage_prevention_prohibitions: Vec::new(),
            next_damage_prevention_effect_id: 1,
            death_replacement_effects: Vec::new(),
            next_replacement_application_id: 1,
            mana_restriction_groups: Default::default(),
            undoable_mana_abilities: Vec::new(),
            untapped_this_command: Vec::new(),
        };
        let mut eng = GameEngine {
            state,
            pending_spell_cast_internal: None,
            pending_ability_activation_internal: None,
            pending_counter_cost_internal: None,
            pending_attack_declaration_internal: None,
            registry,
            dev_commands_enabled: false,
            private_zone_cache: HashMap::new(),
            battlefield_view_cache: None,
            first_strike_step_pending_cache: false,
            read_memo: Default::default(),
        };
        let mut e = vec![];
        let _ = eng.apply_sbas(&mut e);
        Ok(eng)
    }

    pub fn new_with_default_decks(
        registry: &'static CardRegistry,
        seed: u64,
        player_ids: &[PlayerId],
        starting_life: i32,
    ) -> Result<Self, EngineError> {
        Self::new(registry, seed, player_ids, starting_life, None, true)
    }

    /// Debug-only: allow `DevCommand` in this session (see `engine::dev`).
    ///
    /// Deliberately an opt-in setter rather than a `new` parameter: `new` has dozens of call
    /// sites across the scenario suite, and this way only the tests that actually exercise dev
    /// commands mention them. Callable only by the sidecar at session start — never by a command,
    /// so the gate cannot be flipped from the wire.
    pub fn enable_dev_commands(&mut self) {
        self.dev_commands_enabled = true;
    }

    /// The face whose printed characteristics and abilities this permanent currently has after
    /// CR 613 layer 1. The physical `card_id` deliberately remains unchanged.
    pub(super) fn effective_face(&self, oid: ObjectId) -> Option<Cow<'_, CardFace>> {
        effective_face_from(&self.state, self.registry, oid)
    }

    /// Registry identity corresponding to [`Self::effective_face`]. Stack items use this to
    /// resolve copied activated and triggered abilities after the physical Clone has left play.
    pub(super) fn effective_card_identity(&self, oid: ObjectId) -> Option<(&str, usize)> {
        let object = self.state.objects.get(&oid)?;
        if let Some(values) = object
            .copiable_values
            .as_ref()
            .or(object.token_origin.as_ref())
        {
            return Some((&values.source_card_id, values.source_face_index));
        }
        Some((&object.card_id, object.face_up_index))
    }

    /// Capture the source's CR 707.2 values. Existing copy-layer values are copied directly;
    /// counters, damage, attachments, status, and later continuous effects live outside this data.
    pub(super) fn copiable_values_for(&self, oid: ObjectId) -> Option<CopiableValues> {
        copying::copiable_values_from(&self.state, self.registry, oid)
    }

    /// CR 400.7: determine whether a stack item's source is still the same game object. The
    /// relay-facing ObjectId remains stable across zones, so the generation is the identity
    /// discriminator used by source-bound effects.
    pub(super) fn source_is_current_object(&self, item: &StackItem) -> bool {
        let Some(source_id) = item.source_permanent_id else {
            return true;
        };
        self.object_is_current_battlefield_generation(source_id, item.source_zone_change)
    }

    pub(super) fn object_is_current_battlefield_generation(
        &self,
        object_id: ObjectId,
        generation: u64,
    ) -> bool {
        self.state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Battlefield && object.phase_status.is_none())
            && self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0)
                == generation
    }

    /// The index and values of the face `action` would turn this permanent to, or `None` when the permanent can't be changed that way (CR 701.27c-d, 710).
    pub(super) fn face_change_destination(
        &self,
        permanent_id: ObjectId,
        action: FaceChangeAction,
    ) -> Option<(usize, &CardFace)> {
        let obj = self.state.objects.get(&permanent_id)?;
        if obj.zone != Zone::Battlefield {
            return None;
        }
        let current_face = obj.face_up_index;
        let definition = self.registry.get(&obj.card_id);
        let intrinsic_layout = if obj.is_token() {
            obj.token_faces.as_ref().map(|faces| faces.layout)
        } else {
            definition.map(|def| def.layout)
        };
        let new_face = match action {
            FaceChangeAction::Transform
                if matches!(intrinsic_layout, Some(Layout::Transform | Layout::ModalDfc)) =>
            {
                if current_face == 0 {
                    1
                } else {
                    0
                }
            }
            FaceChangeAction::Flip
                if definition.is_some_and(|def| def.layout == Layout::Flip)
                    && current_face == 0 =>
            {
                1
            }
            _ => return None,
        };
        let intrinsic_face = obj
            .token_faces
            .as_ref()
            .and_then(|faces| faces.faces.get(new_face).map(|values| &values.face))
            .or_else(|| definition.and_then(|def| def.face(new_face)));
        // CR 701.27d examines the destination face, even while a copy effect overrides it.
        if action == FaceChangeAction::Transform
            && !intrinsic_face.is_some_and(CardFace::is_permanent)
        {
            return None;
        }
        let face = obj
            .copiable_values
            .as_ref()
            .map(|values| &values.face)
            .or(intrinsic_face)?;
        Some((new_face, face))
    }

    /// Central CR 701.27 / 710 face-change primitive. Ineligible actions are no-ops. Transforming
    /// fires its own event here, so every instruction that transforms a permanent is observed.
    pub(super) fn change_permanent_face(
        &mut self,
        permanent_id: ObjectId,
        action: FaceChangeAction,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some((new_face, face)) = self.face_change_destination(permanent_id, action) else {
            return Ok(false);
        };
        let new_face_values = (face.power, face.toughness);
        let controller = self.state.objects[&permanent_id].controller;

        if let Some(o) = self.state.objects.get_mut(&permanent_id) {
            o.face_up_index = new_face;
            if let Some(faces) = &o.token_faces {
                o.token_origin = Some(faces.faces[new_face].clone());
            }
            o.power = new_face_values.0;
            o.toughness = new_face_values.1;
        }
        *self
            .state
            .face_change_generation
            .entry(permanent_id)
            .or_insert(0) += 1;
        self.refresh_static_abilities(permanent_id);
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::FaceChanged(rv1::FaceChanged {
                object_id: permanent_id,
                controller_player_id: controller,
                face_up_index: new_face as u32,
                face_down: false,
            })),
        });
        self.reconcile_combat_characteristics(events);
        if action == FaceChangeAction::Transform {
            if let Some(object) = self.trigger_object_ref(permanent_id) {
                self.fire_triggers(&[GameEvent::Transformed { object }], events);
            }
        }
        Ok(true)
    }

    pub fn apply_command(
        &mut self,
        player: PlayerId,
        cmd: &RuledCommand,
    ) -> Result<RuledEventBatch, EngineError> {
        if self.state.is_terminal() {
            return Err(EngineError::Illegal("game over"));
        }
        let player_index = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        if self.state.players[player_index].has_lost {
            return Err(EngineError::Illegal("player has left the game"));
        }
        use rv1::ruled_command::Cmd;
        if let Some(Cmd::CanonicalGameplay(canonical)) = cmd.cmd.as_ref() {
            self.validate_auto_pass_policies(&canonical.auto_pass_policies)?;
            let inner = RuledCommand::decode(canonical.command.as_slice())
                .map_err(|_| EngineError::Illegal("invalid canonical gameplay command"))?;
            return self.apply_gameplay_command(
                player,
                &inner,
                Some(&canonical.auto_pass_policies),
            );
        }
        self.apply_gameplay_command(player, cmd, None)
    }

    fn execute_permanent_action(
        &mut self,
        player: PlayerId,
        command: &rv1::ExecutePermanentAction,
    ) -> Result<RuledEventBatch, EngineError> {
        match rv1::PermanentActionKind::try_from(command.kind).ok() {
            Some(rv1::PermanentActionKind::TurnFaceUp) => {
                self.execute_turn_face_up(player, command)
            }
            Some(rv1::PermanentActionKind::UnlockRoomDoor) => {
                self.execute_unlock_room_door(player, command)
            }
            Some(rv1::PermanentActionKind::Plot) => self.execute_plot(player, command),
            _ => Err(EngineError::Illegal("unknown permanent action")),
        }
    }

    /// CR 116.2k / 702.170a: pay the plot cost, then exile the card as plotted.
    fn execute_plot(
        &mut self,
        player: PlayerId,
        command: &rv1::ExecutePermanentAction,
    ) -> Result<RuledEventBatch, EngineError> {
        let (prepared, _) = self.prepare_permanent_action_payment(player, command)?;
        let selection = command.payment.as_ref().ok_or(EngineError::Illegal(
            "permanent action payment was not previewed",
        ))?;
        let life =
            self.validate_explicit_payment(player, command.object_id, false, &prepared, selection)?;
        let plan = prepared.finish_explicit_with_permission(
            &self.state,
            selection,
            life,
            self.mana_spend_permission(player),
        )?;
        // Payment validation is read-only; re-check the source before committing anything.
        let option = self.plot_option(player, command)?;
        let generation = self
            .state
            .zone_change_generation
            .get(&command.object_id)
            .copied()
            .unwrap_or(0);
        if generation != command.expected_zone_change_generation
            || !self.plot_timing_available(player)
            || self.state.priority_player_id() != player
        {
            return Err(EngineError::Illegal("stale plot action"));
        }
        let payment = self.commit_cost_transaction(plan)?;
        let mut events = payment.move_events;
        self.perform_plot_action(player, command.object_id, &option.cost, &mut events)?;
        Ok(events::finish_with_events(self, events))
    }

    fn execute_turn_face_up(
        &mut self,
        player: PlayerId,
        command: &rv1::ExecutePermanentAction,
    ) -> Result<RuledEventBatch, EngineError> {
        let (prepared, _) = self.prepare_permanent_action_payment(player, command)?;
        let selection = command.payment.as_ref().ok_or(EngineError::Illegal(
            "permanent action payment was not previewed",
        ))?;
        let life =
            self.validate_explicit_payment(player, command.object_id, false, &prepared, selection)?;
        let plan = prepared.finish_explicit_with_permission(
            &self.state,
            selection,
            life,
            self.mana_spend_permission(player),
        )?;
        if self.state.priority_player_id() != player {
            return Err(EngineError::Illegal("you do not have priority"));
        }
        let object = self
            .state
            .objects
            .get(&command.object_id)
            .ok_or(EngineError::Illegal("no such permanent"))?;
        let current_generation = self
            .state
            .zone_change_generation
            .get(&command.object_id)
            .copied()
            .unwrap_or(0);
        if current_generation != command.expected_zone_change_generation {
            return Err(EngineError::Illegal("stale face-up action"));
        }
        if object.zone != Zone::Battlefield || object.controller != player || !object.face_down {
            return Err(EngineError::Illegal("permanent cannot be turned face up"));
        }
        if self
            .permanent_change_prohibited(command.object_id, ProhibitedPermanentChange::TurnFaceUp)
        {
            return Err(EngineError::Illegal(
                "turning this permanent face up is prohibited",
            ));
        }
        let option = self.face_up_option(
            command.object_id,
            command.face_up_procedure,
            command.x_value,
        )?;
        let payment = self.commit_cost_transaction(plan)?;
        let mut events = payment.move_events;
        // CR 702.168d / 701.40b: show every player the cost the procedure paid.
        let procedure = match option.procedure {
            rv1::FaceUpProcedure::Disguise => "its disguise cost",
            _ => "its mana cost",
        };
        events.push(events::ev_log(format!(
            "P{player} turns a face-down permanent face up for {procedure} {}",
            option.cost
        )));
        let outcome = self.turn_permanent_face_up(command.object_id, &mut events);
        debug_assert!(
            matches!(outcome, turn_face_up::FaceUpOutcome::TurnedFaceUp(_)),
            "a validated face-up special action turns its permanent card face up"
        );
        if let turn_face_up::FaceUpOutcome::TurnedFaceUp(object) = outcome {
            self.finish_turning_face_up(vec![object], command.x_value, None, &mut events)?;
        }
        Ok(events::finish_with_events(self, events))
    }

    fn execute_unlock_room_door(
        &mut self,
        player: PlayerId,
        command: &rv1::ExecutePermanentAction,
    ) -> Result<RuledEventBatch, EngineError> {
        let (prepared, _) = self.prepare_permanent_action_payment(player, command)?;
        let selection = command.payment.as_ref().ok_or(EngineError::Illegal(
            "permanent action payment was not previewed",
        ))?;
        let life =
            self.validate_explicit_payment(player, command.object_id, false, &prepared, selection)?;
        let plan = prepared.finish_explicit_with_permission(
            &self.state,
            selection,
            life,
            self.mana_spend_permission(player),
        )?;
        if self.state.priority_player_id() != player {
            return Err(EngineError::Illegal("you do not have priority"));
        }
        if self.state.active_player_id() != player
            || !matches!(self.state.turn_step, TurnStep::Main1 | TurnStep::Main2)
            || !self.state.stack.is_empty()
        {
            return Err(EngineError::Illegal(
                "a Room door may be unlocked only during your main phase with an empty stack",
            ));
        }
        let face_index = command
            .face_index
            .map(|index| index as usize)
            .ok_or(EngineError::Illegal("Room door action has no face index"))?;
        let object = self
            .state
            .objects
            .get(&command.object_id)
            .ok_or(EngineError::Illegal("no such permanent"))?;
        let generation = self
            .state
            .zone_change_generation
            .get(&command.object_id)
            .copied()
            .unwrap_or(0);
        if generation != command.expected_zone_change_generation {
            return Err(EngineError::Illegal("stale Room unlock action"));
        }
        if object.zone != Zone::Battlefield || object.controller != player {
            return Err(EngineError::Illegal("you do not control that Room"));
        }
        let room = self
            .state
            .room_states
            .get(&command.object_id)
            .copied()
            .ok_or(EngineError::Illegal("permanent is not a Room"))?;
        if room.unlocked.get(face_index).copied() != Some(false) {
            return Err(EngineError::Illegal("that Room door is already unlocked"));
        }
        let _door = self
            .room_faces(command.object_id)
            .and_then(|faces| faces.get(face_index))
            .ok_or(EngineError::Illegal("invalid Room door face"))?;
        let payment = self.commit_cost_transaction(plan)?;

        let mut out = payment.move_events;
        let unlock_event = self.transition_room_door(command.object_id, face_index)?;
        self.fire_triggers(&[unlock_event], &mut out);
        Ok(events::finish_with_events(self, out))
    }

    fn change_class_level(
        &mut self,
        object_id: ObjectId,
        source_zone_change: u64,
        new_level: u32,
    ) -> Option<GameEvent> {
        let controller = self
            .state
            .objects
            .get(&object_id)
            .filter(|object| object.zone == Zone::Battlefield)?
            .controller;
        let current_generation = self
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        if current_generation != source_zone_change || new_level == 0 {
            return None;
        }

        let old_level = self.state.class_level(object_id);
        if old_level == new_level {
            return None;
        }
        if new_level == 1 {
            self.state.class_levels.remove(&object_id);
        } else {
            self.state.class_levels.insert(
                object_id,
                ClassLevelDesignation {
                    zone_change_generation: current_generation,
                    level: new_level,
                },
            );
        }
        Some(GameEvent::ClassLevelChanged {
            source: TriggerObjectRef {
                object_id,
                zone_change_generation: current_generation,
                controller_at_event: controller,
            },
            from_level: old_level,
            to_level: new_level,
        })
    }

    fn transition_room_door(
        &mut self,
        object_id: ObjectId,
        face_index: usize,
    ) -> Result<GameEvent, EngineError> {
        let controller = self
            .state
            .objects
            .get(&object_id)
            .filter(|object| object.zone == Zone::Battlefield)
            .map(|object| object.controller)
            .ok_or(EngineError::Illegal("Room is not on the battlefield"))?;
        let room = self
            .state
            .room_states
            .get_mut(&object_id)
            .ok_or(EngineError::Illegal("permanent is not a Room"))?;
        let was_fully_unlocked = room.fully_unlocked();
        let door = room
            .unlocked
            .get_mut(face_index)
            .ok_or(EngineError::Illegal("invalid Room door face"))?;
        if *door {
            return Err(EngineError::Illegal("that Room door is already unlocked"));
        }
        *door = true;
        let fully_unlocked = !was_fully_unlocked && room.fully_unlocked();
        self.refresh_source_static_abilities(object_id);
        *self
            .state
            .face_change_generation
            .entry(object_id)
            .or_insert(0) += 1;
        Ok(GameEvent::RoomDoorUnlocked {
            object_id,
            face_index,
            player: controller,
            fully_unlocked,
        })
    }

    fn room_faces(&self, object_id: ObjectId) -> Option<&[CardFace]> {
        room_faces_from(&self.state, self.registry, object_id)
    }

    fn refresh_source_static_abilities(&mut self, object_id: ObjectId) {
        self.state.continuous_effects.retain(|effect| {
            !(effect.source_id == Some(object_id)
                && effect.duration == EffectDuration::WhileSourceOnBattlefield
                && matches!(
                    effect.trigger_grant_origin,
                    Some(TriggerAbilityOrigin::StaticGrant { .. })
                ))
        });
        self.state.damage_prevention_effects.retain(|effect| {
            !(effect.source_id == Some(object_id)
                && effect.duration == EffectDuration::WhileSourceOnBattlefield
                && effect.static_origin.is_some())
        });
        self.state.damage_modifications.retain(|effect| {
            !(effect.source_id == Some(object_id)
                && effect.duration == EffectDuration::WhileSourceOnBattlefield
                && effect.static_origin.is_some())
        });
        self.emit_static_abilities_on_enter(object_id);
    }

    fn apply_gameplay_command(
        &mut self,
        player: PlayerId,
        cmd: &RuledCommand,
        auto_pass_policies: Option<&[rv1::AutoPassPolicy]>,
    ) -> Result<RuledEventBatch, EngineError> {
        use rv1::ruled_command::Cmd;
        if matches!(
            cmd.cmd.as_ref(),
            Some(Cmd::SetAutoPassPolicy(_) | Cmd::CanonicalGameplay(_))
        ) {
            return Err(EngineError::Illegal(
                "UI-only or nested canonical command is not gameplay",
            ));
        }
        if matches!(
            cmd.cmd.as_ref(),
            Some(
                Cmd::PreviewDeclareBlockers(_)
                    | Cmd::PreviewDeclareAttackers(_)
                    | Cmd::PreviewPayment(_)
            )
        ) {
            return Err(EngineError::Illegal("preview is not a game command"));
        }
        match cmd.cmd.as_ref() {
            Some(Cmd::SubmitResolutionChoice(answer)) => {
                self.validate_resolution_prompt_id(player, answer.resolution_prompt_id)?;
            }
            Some(Cmd::PlayLand(command)) => {
                self.validate_play_land_prompt_id(player, command)?;
            }
            _ => {}
        }
        if self.command_is_suspended()
            && !matches!(
                cmd.cmd.as_ref(),
                Some(
                    Cmd::SubmitResolutionChoice(_)
                        | Cmd::Concede(_)
                        | Cmd::UpdateAutomation(_)
                        | Cmd::ContinueAutomation(_)
                )
            )
        {
            return Err(EngineError::Illegal(
                "choose the replacement effect that applies next before acting",
            ));
        }
        // The dev-command gate (see `engine::dev`). Rejecting here rather than inside
        // `dispatch_command` is deliberate: the command never reaches state, `command_index` below
        // is left untouched, and Servatrice — which appends to the replay log only on an ok
        // response — never records it. A refused dev command is therefore invisible to replay by
        // construction, so a replay of a production session can never resurrect one.
        if !self.dev_commands_enabled && matches!(cmd.cmd.as_ref(), Some(Cmd::DevCommand(_))) {
            return Err(EngineError::Illegal("dev commands are not enabled"));
        }
        // `set_tapped` appends to this while the command runs; anything left over from an earlier
        // command (or from a rejected one, which never drains) is stale by definition.
        // An earlier instruction can change the numeric domain before a later gain, P/T change,
        // or damage replacement. Capture the whole command; restore typed numeric and bounded
        // authored-program invariant failures below.
        let mut numeric_checkpoint = self.numeric_checkpoint();
        self.state.untapped_this_command.clear();
        let was_suspended = self.command_is_suspended();
        let mut result =
            self.run_submitted_command(player, cmd, auto_pass_policies, &numeric_checkpoint);
        if let Err(error) = &result {
            if was_suspended || requires_complete_command_rollback(error) {
                self.restore_numeric_checkpoint(numeric_checkpoint);
                return result;
            }
            numeric_checkpoint.restore_move_disclosure_receipts(&mut self.state);
        }
        if let Ok(batch) = result.as_mut() {
            if let Err(error) = self.publish_resolution_prompt_ids(&mut batch.events) {
                self.restore_numeric_checkpoint(numeric_checkpoint);
                return Err(error);
            }
            self.refresh_resolution_prompt_state(batch);
            self.reconcile_automation(player, cmd, batch);
        }
        // Replay determinism: `command_index` seeds shuffles (mulligan/search) and stamps
        // continuous-effect timestamps (CR 613.7). Only a command that is actually applied may
        // advance it — a rejected command must leave it untouched, otherwise replay (which
        // re-applies only the accepted commands) would compute different shuffles/timestamps and
        // diverge from live play.
        if let Ok(batch) = result.as_mut() {
            reveals::identify_reveals(batch, self.state.command_index);
            self.state.command_index += 1;
            self.publish_automation(auto_pass_policies.unwrap_or(&[]), batch);
        }
        // CR 701.20: report the becomes-untapped edges this command produced, so Servatrice can
        // apply them without having to guess which mid-turn untaps are legitimate. Drained (not
        // just read) so the next command starts from an empty log.
        let untapped = std::mem::take(&mut self.state.untapped_this_command);
        if let Ok(batch) = result.as_mut() {
            if !untapped.is_empty() {
                batch.events.push(RuledEvent {
                    ev: Some(rv1::ruled_event::Ev::PermanentsUntapped(
                        rv1::PermanentsUntapped {
                            object_ids: untapped,
                        },
                    )),
                });
            }
        }
        // CR 603.3b: staged triggers are placed before the command returns, unless a player choice
        // is legitimately holding them. Anything left staged means a path fired triggers without
        // reaching a flush point, which would silently swallow them — fail loudly in debug instead
        // of shipping a game that quietly drops abilities.
        debug_assert!(
            self.state.staged_trigger_groups.is_empty()
                || self.state.blocking_choice().is_some()
                || self.state.pending_spell_cast.is_some()
                || self.state.opening.is_some(),
            "triggers left staged with nothing blocking them"
        );
        result
    }

    fn validate_auto_pass_policies(
        &self,
        policies: &[rv1::AutoPassPolicy],
    ) -> Result<(), EngineError> {
        let mut previous_player_id = None;
        let mut seen_players = HashSet::new();
        for policy in policies {
            if self.state.player_idx(policy.player_id).is_none() {
                return Err(EngineError::Illegal("auto-pass policy has unknown player"));
            }
            if previous_player_id.is_some_and(|previous| policy.player_id <= previous) {
                return Err(EngineError::Illegal(
                    "auto-pass policies must be sorted and unique",
                ));
            }
            if !seen_players.insert(policy.player_id) {
                return Err(EngineError::Illegal("duplicate auto-pass policy player"));
            }
            previous_player_id = Some(policy.player_id);
            Self::validate_auto_pass_stop_list(&policy.stop_on_own_turn)?;
            Self::validate_auto_pass_stop_list(&policy.stop_on_opponent_turn)?;
        }
        Ok(())
    }

    fn validate_auto_pass_stop_list(stops: &[i32]) -> Result<(), EngineError> {
        let mut seen = HashSet::new();
        for &raw_phase in stops {
            let phase = rv1::PhaseId::try_from(raw_phase)
                .map_err(|_| EngineError::Illegal("auto-pass policy has invalid phase"))?;
            if !matches!(
                phase,
                rv1::PhaseId::Upkeep
                    | rv1::PhaseId::Draw
                    | rv1::PhaseId::Main1
                    | rv1::PhaseId::BeginCombat
                    | rv1::PhaseId::DeclareAttackers
                    | rv1::PhaseId::DeclareBlockers
                    | rv1::PhaseId::FirstStrikeDamage
                    | rv1::PhaseId::CombatDamage
                    | rv1::PhaseId::EndCombat
                    | rv1::PhaseId::Main2
                    | rv1::PhaseId::EndStep
            ) {
                return Err(EngineError::Illegal(
                    "auto-pass policy has non-stoppable phase",
                ));
            }
            if !seen.insert(raw_phase) {
                return Err(EngineError::Illegal("duplicate auto-pass policy phase"));
            }
        }
        Ok(())
    }

    fn current_phase_id(&self) -> rv1::PhaseId {
        // Damage is divided as a damage step begins, which the turn step has not reached yet.
        if self
            .state
            .combat
            .as_ref()
            .is_some_and(|combat| combat.assign_combat_damage_phase)
        {
            return rv1::PhaseId::AssignCombatDamage;
        }
        match self.state.turn_step {
            TurnStep::Untap => rv1::PhaseId::Untap,
            TurnStep::Upkeep => rv1::PhaseId::Upkeep,
            TurnStep::Draw => rv1::PhaseId::Draw,
            TurnStep::Main1 => rv1::PhaseId::Main1,
            TurnStep::BeginCombat => rv1::PhaseId::BeginCombat,
            TurnStep::DeclareAttackers => rv1::PhaseId::DeclareAttackers,
            TurnStep::DeclareBlockers => rv1::PhaseId::DeclareBlockers,
            TurnStep::FirstStrikeDamage => rv1::PhaseId::FirstStrikeDamage,
            TurnStep::CombatDamage => rv1::PhaseId::CombatDamage,
            TurnStep::EndCombat => rv1::PhaseId::EndCombat,
            TurnStep::Main2 => rv1::PhaseId::Main2,
            TurnStep::EndStep => rv1::PhaseId::EndStep,
            TurnStep::Cleanup => rv1::PhaseId::Cleanup,
        }
    }

    fn policy_stops_at_current_phase(&self, policy: &rv1::AutoPassPolicy) -> bool {
        let stops = if policy.player_id == self.state.active_player_id() {
            &policy.stop_on_own_turn
        } else {
            &policy.stop_on_opponent_turn
        };
        let phase = self.current_phase_id();
        if matches!(
            phase,
            rv1::PhaseId::FirstStrikeDamage | rv1::PhaseId::CombatDamage
        ) {
            return stops.contains(&(rv1::PhaseId::FirstStrikeDamage as i32))
                || stops.contains(&(rv1::PhaseId::CombatDamage as i32));
        }
        stops.contains(&(phase as i32))
    }

    fn can_automatically_pass_priority(&self, policies: &[rv1::AutoPassPolicy]) -> bool {
        // Explicit automation is serviced through bounded, cancellable relay continuations.
        if self
            .state
            .automation
            .contains_key(&self.state.priority_player_id())
        {
            return false;
        }
        if self.state.is_terminal()
            || self.state.opening.is_some()
            || self.state.blocking_choice().is_some()
            || self.state.pending_spell_cast.is_some()
            || !self.state.stack.is_empty()
            || self.state.cleanup_discard_player.is_some()
        {
            return false;
        }
        if self.state.combat.as_ref().is_some_and(|combat| {
            (self.state.turn_step == TurnStep::DeclareAttackers && !combat.attackers_declared)
                || (self.state.turn_step == TurnStep::DeclareBlockers && !combat.blockers_declared)
        }) {
            return false;
        }
        let priority_player = self.state.priority_player_id();
        let Some(policy) = policies
            .iter()
            .find(|policy| policy.player_id == priority_player)
        else {
            return false;
        };
        !self.policy_stops_at_current_phase(policy)
    }

    fn settle_automatic_priority(
        &mut self,
        policies: &[rv1::AutoPassPolicy],
        batch: &mut RuledEventBatch,
        zone_view_cache_before: (
            HashMap<PlayerId, PrivateZoneSnapshot>,
            Option<BattlefieldViewSnapshot>,
            bool,
        ),
        pass_limit: usize,
        automatic_passes: &mut usize,
    ) -> Result<(), EngineError> {
        use rv1::ruled_event::Ev;

        if self.state.is_terminal() {
            return Ok(());
        }

        // The pass that resolves a stack object closes that priority round. Keep the fresh
        // active-player window visible instead of applying their phase auto-pass policy a second
        // time to the same canonical command.
        let resolved_stack_object = batch
            .events
            .iter()
            .any(|event| matches!(event.ev.as_ref(), Some(Ev::StackResolved(_))));
        while !resolved_stack_object
            && *automatic_passes < pass_limit
            && self.can_automatically_pass_priority(policies)
        {
            let priority_player = self.state.priority_player_id();
            let mut next = self.pass_priority(priority_player)?;
            if self.state.is_terminal() {
                next = self.finish_terminal_batch(next);
                batch.events.extend(next.events);
                *automatic_passes += 1;
                break;
            }
            self.sweep_life();
            if self.state.is_terminal() {
                next = self.finish_terminal_batch(next);
                batch.events.extend(next.events);
                *automatic_passes += 1;
                break;
            }
            self.reconcile_departed_players(&mut next.events)?;
            if self.state.combat_damage_priority_pending && self.state.pending_resolution.is_none()
            {
                self.apply_sbas(&mut next.events)?;
            }
            // Internal passes bypass dispatch_command's normal post-command trigger flush. A
            // beginning-of-step trigger must reach the stack (or its ordering/target prompt)
            // before the settlement policy decides whether another priority pass is harmless.
            self.flush_staged_triggers(&mut next.events);
            self.publish_settled_combat_priority(&mut next.events);
            batch.events.extend(next.events);
            *automatic_passes += 1;
        }
        let mut published_phase_count = 0;
        let mut published_priority_count = 0;
        let mut published_zone_view_count = 0;
        let mut published_mana_pool_count = 0;
        for event in &batch.events {
            match event.ev.as_ref() {
                Some(Ev::PhaseChanged(_)) => published_phase_count += 1,
                Some(Ev::PriorityChanged(_)) => published_priority_count += 1,
                Some(Ev::ZoneView(_)) => published_zone_view_count += 1,
                Some(Ev::ManaPoolUpdated(_)) => published_mana_pool_count += 1,
                _ => {}
            }
        }
        if *automatic_passes == 0
            && published_phase_count <= 1
            && published_priority_count <= 1
            && published_zone_view_count <= 1
            && published_mana_pool_count <= self.state.players.len()
        {
            return Ok(());
        }
        let mut saw_phase = false;
        let mut saw_priority = false;
        batch.events.retain(|event| match event.ev.as_ref() {
            Some(Ev::PhaseChanged(_)) => {
                saw_phase = true;
                false
            }
            Some(Ev::PriorityChanged(_)) => {
                saw_priority = true;
                false
            }
            Some(Ev::ZoneView(_) | Ev::ManaPoolUpdated(_)) => false,
            _ => true,
        });
        if saw_phase {
            batch
                .events
                .insert(0, events::ev_phase(self, self.current_phase_id()));
        }
        // Priority also names who divides combat damage.
        if saw_priority
            && !self.state.is_terminal()
            && matches!(
                self.state.blocking_choice(),
                None | Some(BlockingChoice::CombatDamage)
            )
        {
            batch.events.push(events::ev_priority_changed(self));
        }
        (
            self.private_zone_cache,
            self.battlefield_view_cache,
            self.first_strike_step_pending_cache,
        ) = zone_view_cache_before;
        self.reconcile_activated_ability_slots();
        batch.events.push(self.ev_zone_view_sync_tracked());
        for player_index in 0..self.state.players.len() {
            batch.events.push(self.ev_mana_pool_updated(player_index));
        }
        legal_actions::fill_legal(batch, self);
        Ok(())
    }

    /// Apply a single accepted command, mutating state and producing its event batch. Called by
    /// [`apply_command`], which owns the `command_index` bookkeeping and the pre-dispatch rejects.
    fn dispatch_command(
        &mut self,
        player: PlayerId,
        cmd: &RuledCommand,
    ) -> Result<RuledEventBatch, EngineError> {
        use rv1::ruled_command::Cmd;
        // CR 104.3a: a player may concede at any time. Handle it before the opening early-return so
        // a player can bail out of the choose-first / mulligan sequence.
        if matches!(cmd.cmd.as_ref(), Some(Cmd::Concede(_))) {
            let batch = self.concede_batch(player)?;
            if self.state.is_terminal() {
                return Ok(batch);
            }
            return self.settle_command_batch(batch);
        }
        // Refuse dev commands explicitly rather than letting them fall into the two guards below.
        // During the opening procedure a zone move would desync the mulligan bookkeeping, and a
        // a parked resolution holds candidate object ids that a zone move could invalidate.
        // Explicit beats implicit here: `apply_opening_command`'s rejection message would be
        // misleading, and the parked-resolution guard is an allowlist that would silently widen
        // if a future command joined it.
        if matches!(cmd.cmd.as_ref(), Some(Cmd::DevCommand(_)))
            && (self.state.opening.is_some() || self.state.blocking_choice().is_some())
        {
            return Err(EngineError::Illegal(
                "dev command not allowed during opening or an outstanding choice",
            ));
        }
        if self.state.opening.is_some() {
            if let Some(Cmd::SubmitResolutionChoice(choice)) = cmd.cmd.as_ref() {
                self.validate_pending_opening_hand_entry()?;
                let batch = self.submit_resolution_choice(player, choice)?;
                return self.settle_command_batch(batch);
            }
            return self.apply_opening_command(player, cmd);
        }
        let mana_ability_choice_player = self
            .state
            .pending_resolution
            .as_ref()
            .and_then(|choice| choice.continuation.mana_ability_choice_player());
        let mana_ability_choice_is_pending = mana_ability_choice_player.is_some();
        if mana_ability_choice_is_pending
            && !matches!(
                cmd.cmd.as_ref(),
                Some(Cmd::SubmitResolutionChoice(_) | Cmd::Concede(_))
            )
        {
            return Err(EngineError::Illegal(
                "finish the mana ability's choice before continuing payment",
            ));
        }
        if let Some(pending) = self.state.pending_spell_cast.as_ref() {
            let stackless_mana_ability_choice =
                matches!(cmd.cmd.as_ref(), Some(Cmd::SubmitResolutionChoice(_)))
                    && self
                        .state
                        .pending_resolution
                        .as_ref()
                        .is_some_and(|choice| {
                            choice.deciding_player == player
                                && mana_ability_choice_player == Some(player)
                        });
            let allowed = pending.caster == player
                && (matches!(
                    cmd.cmd.as_ref(),
                    Some(
                        Cmd::ActivateAbility(_)
                            | Cmd::UndoManaAbility(_)
                            | Cmd::CommitSpellCast(_)
                            | Cmd::CancelSpellCast(_)
                    )
                ) || stackless_mana_ability_choice);
            if !allowed {
                return Err(EngineError::Illegal(
                    "only the caster's mana payment actions are legal while casting",
                ));
            }
        }
        if let Some(pending) = self.state.pending_ability_activation.as_ref() {
            let counter_cost_choice = self.state.pending_resolution.as_ref().is_some_and(
                |choice| {
                    choice.deciding_player == player
                        && matches!(
                            &choice.continuation,
                            ResolutionContinuation::CounterReplacement {
                                completion: CounterPlacementCompletion::ActivationCost { replay },
                                ..
                            } if replay.command_kind == ActivationCostCommandKind::Staged
                                && replay.actor == player
                                && replay.transaction_id == Some(pending.transaction_id)
                                && replay.expected_revision == Some(pending.revision)
                                && replay.source_object_id == pending.source_object_id
                                && replay.source_zone_change_generation
                                    == pending.source_zone_change_generation
                        )
                },
            );
            let allowed = matches!(
                cmd.cmd.as_ref(),
                Some(Cmd::SubmitAbilityActivationChoice(_))
            ) && pending.stage() != rv1::AbilityActivationStage::Payment
                && pending.deciding_player_id == player
                || matches!(cmd.cmd.as_ref(), Some(Cmd::CancelAbilityActivation(_)))
                    && pending.actor_player_id == player
                || matches!(cmd.cmd.as_ref(), Some(Cmd::CommitAbilityActivation(_)))
                    && self.paying_ability_activation(player)
                || matches!(
                    cmd.cmd.as_ref(),
                    Some(Cmd::ActivateAbility(_) | Cmd::UndoManaAbility(_))
                ) && self.paying_ability_activation(player)
                || matches!(cmd.cmd.as_ref(), Some(Cmd::SubmitResolutionChoice(_)))
                    && mana_ability_choice_is_pending
                    && self
                        .state
                        .pending_resolution
                        .as_ref()
                        .is_some_and(|choice| choice.deciding_player == player)
                || matches!(cmd.cmd.as_ref(), Some(Cmd::SubmitResolutionChoice(_)))
                    && counter_cost_choice;
            if !allowed {
                return Err(EngineError::Illegal(
                    "finish the pending ability activation before acting",
                ));
            }
        }
        // An outstanding player decision blocks every action but the one that answers it (or
        // conceding, CR 104.3a). All three are decisions the rules require *before* any player
        // receives priority, so letting anything else through would act against a wrong or
        // half-built stack — a player could cast, attack or discard while their own triggers were
        // still off the stack.
        if let Some(blocking) = self.state.blocking_choice() {
            let answered = match blocking {
                BlockingChoice::AbilityActivation => {
                    matches!(
                        cmd.cmd.as_ref(),
                        Some(
                            Cmd::SubmitAbilityActivationChoice(_)
                                | Cmd::CancelAbilityActivation(_)
                                | Cmd::CommitAbilityActivation(_)
                        )
                    ) || self.paying_ability_activation(player)
                        && matches!(
                            cmd.cmd.as_ref(),
                            Some(Cmd::ActivateAbility(_) | Cmd::UndoManaAbility(_))
                        )
                }
                BlockingChoice::Resolution => {
                    matches!(cmd.cmd.as_ref(), Some(Cmd::SubmitResolutionChoice(_)))
                        || self
                            .special_cast_permission(player)
                            .is_some_and(|permission| {
                                permission.scope == ExilePlayPermissionScope::PlayCard
                            })
                            && matches!(cmd.cmd.as_ref(), Some(Cmd::PlayLand(_)))
                        || self.state.pending_spell_cast.is_some()
                            && matches!(
                                cmd.cmd.as_ref(),
                                Some(Cmd::CommitSpellCast(_) | Cmd::CancelSpellCast(_))
                            )
                        || matches!(
                            cmd.cmd.as_ref(),
                            Some(Cmd::ActivateAbility(_)) | Some(Cmd::UndoManaAbility(_))
                        ) && (self
                            .state
                            .pending_spell_cast
                            .as_ref()
                            .is_some_and(|pending| pending.caster == player)
                            || self.resolving_mana_payment_for(player))
                }
                BlockingChoice::AttackDeclaration => {
                    self.state
                        .pending_attack_declaration
                        .as_ref()
                        .is_some_and(|pending| pending.attacking_player_id == player)
                        && matches!(
                            cmd.cmd.as_ref(),
                            Some(Cmd::CommitAttackDeclaration(_) | Cmd::CancelAttackDeclaration(_))
                                | Some(Cmd::ActivateAbility(_))
                                | Some(Cmd::UndoManaAbility(_))
                        )
                }
                BlockingChoice::TriggerOrder => {
                    matches!(cmd.cmd.as_ref(), Some(Cmd::SubmitTriggerOrder(_)))
                }
                BlockingChoice::TriggerTarget => {
                    matches!(cmd.cmd.as_ref(), Some(Cmd::ChooseTriggerTarget(_)))
                }
                BlockingChoice::CombatDamage => {
                    matches!(cmd.cmd.as_ref(), Some(Cmd::AssignCombatDamage(_)))
                }
            };
            if !answered {
                return Err(EngineError::Illegal(match blocking {
                    BlockingChoice::AbilityActivation => {
                        "finish the pending ability activation before acting"
                    }
                    BlockingChoice::Resolution => "resolve the pending choice before acting",
                    BlockingChoice::AttackDeclaration => {
                        "pay or cancel the pending attack declaration before acting"
                    }
                    BlockingChoice::TriggerOrder => {
                        "order your simultaneous triggers before acting"
                    }
                    BlockingChoice::TriggerTarget => "choose the trigger's target before acting",
                    BlockingChoice::CombatDamage => "assign combat damage before acting",
                }));
            }
        }
        // CR 605 float-undo courtesy: a mana ability stays undoable only across further mana-ability
        // activations (or another undo). Every other command makes the float consequential, so drop
        // the undo history before it runs. ActivateAbility is preserved here and cleared inside the
        // non-mana branch (a non-mana activation is itself consequential).
        let preserves_payment_undo =
            matches!(cmd.cmd.as_ref(), Some(Cmd::SubmitResolutionChoice(_)))
                && self
                    .state
                    .pending_resolution
                    .as_ref()
                    .is_some_and(|pending| {
                        pending.continuation.mana_window_undo_start().is_some()
                            || matches!(
                                &pending.continuation,
                                ResolutionContinuation::CounterReplacement {
                                    completion: CounterPlacementCompletion::ActivationCost { .. },
                                    ..
                                }
                            )
                    });
        let preserves_spell_payment_undo = matches!(
            cmd.cmd.as_ref(),
            Some(Cmd::CommitSpellCast(_) | Cmd::CancelSpellCast(_))
        ) && self.state.pending_spell_cast.is_some();
        let preserves_ability_payment_undo = matches!(
            cmd.cmd.as_ref(),
            Some(Cmd::CommitAbilityActivation(_) | Cmd::CancelAbilityActivation(_))
        ) && self.state.pending_ability_activation.is_some();
        if !preserves_payment_undo
            && !preserves_spell_payment_undo
            && !preserves_ability_payment_undo
            && !matches!(
                cmd.cmd.as_ref(),
                Some(Cmd::ActivateAbility(_)) | Some(Cmd::UndoManaAbility(_))
            )
        {
            self.state.undoable_mana_abilities.clear();
        }
        let res = match cmd.cmd.as_ref() {
            None => return Err(EngineError::Illegal("empty command")),
            Some(
                Cmd::PreviewDeclareBlockers(_)
                | Cmd::PreviewDeclareAttackers(_)
                | Cmd::PreviewPayment(_),
            ) => {
                unreachable!("preview rejected before command_index bump")
            }
            Some(
                Cmd::SetAutoPassPolicy(_)
                | Cmd::CanonicalGameplay(_)
                | Cmd::UpdateAutomation(_)
                | Cmd::ContinueAutomation(_),
            ) => {
                unreachable!("UI-only and canonical commands rejected before dispatch")
            }
            Some(Cmd::Mulligan(_)) => {
                return Err(EngineError::Illegal("mulligan only during opening"));
            }
            Some(Cmd::ChooseStartingPlayer(_))
            | Some(Cmd::PutOpeningHandOnBottom(_))
            | Some(Cmd::BeginGameOnBattlefield(_))
            | Some(Cmd::FinishOpeningHandActions(_)) => {
                return Err(EngineError::Illegal("opening-only command"));
            }
            Some(Cmd::Concede(_)) => self.concede_batch(player),
            Some(Cmd::DeclareAttackers(a)) => {
                if self.state.turn_step != TurnStep::DeclareAttackers
                    || self.state.active_player_id() != player
                {
                    return Err(EngineError::Illegal("declare attackers not legal"));
                }
                self.set_attackers(&a.assignments, player)
            }
            Some(Cmd::DeclareBlockers(b)) => {
                if self.state.turn_step != TurnStep::DeclareBlockers
                    || !self.state.is_defending_player(player)
                {
                    return Err(EngineError::Illegal("declare blockers not legal"));
                }
                self.set_blockers(player, &b.block_pairs)
            }
            Some(Cmd::PassPriority(_)) => {
                if self.state.turn_step == TurnStep::DeclareAttackers
                    && self.state.active_player_id() == player
                    && self
                        .state
                        .combat
                        .as_ref()
                        .map(|c| !c.attackers_declared)
                        .unwrap_or(false)
                {
                    self.set_attackers(&[], player)
                } else if self.state.turn_step == TurnStep::DeclareBlockers
                    && self.state.is_defending_player(player)
                    && self
                        .state
                        .combat
                        .as_ref()
                        .map(|c| !c.blockers_declared)
                        .unwrap_or(false)
                {
                    self.set_blockers(player, &[])
                } else {
                    self.pass_priority(player)
                }
            }
            Some(Cmd::PrimitiveYieldStructured(_)) => self.primitive_yield_structured(player),
            Some(Cmd::CastSpell(cs)) => self.cast_spell(player, cs),
            Some(Cmd::BeginSpellCast(command)) => self.begin_spell_cast(player, command),
            Some(Cmd::CommitSpellCast(command)) => self.commit_spell_cast(player, command),
            Some(Cmd::CancelSpellCast(command)) => self.cancel_spell_cast(player, command),
            Some(Cmd::BeginAbilityActivation(command)) => {
                self.begin_ability_activation(player, command)
            }
            Some(Cmd::SubmitAbilityActivationChoice(command)) => {
                self.submit_ability_activation_choice(player, command)
            }
            Some(Cmd::CancelAbilityActivation(command)) => {
                self.cancel_ability_activation(player, command)
            }
            Some(Cmd::CommitAbilityActivation(command)) => {
                self.commit_ability_activation(player, command)
            }
            Some(Cmd::CommitAttackDeclaration(command)) => {
                self.commit_attack_declaration(player, command)
            }
            Some(Cmd::CancelAttackDeclaration(command)) => {
                self.cancel_attack_declaration(player, command)
            }
            Some(Cmd::ActivateAbility(aa)) => self.activate_ability(player, aa),
            Some(Cmd::ExecutePermanentAction(command)) => {
                self.execute_permanent_action(player, command)
            }
            Some(Cmd::UndoManaAbility(command)) => self.undo_mana_ability(player, command),
            Some(Cmd::ChooseTriggerTarget(ctt)) => {
                self.choose_trigger_target(player, &ctt.targets, &ctt.selected_modes, ctt.decline)
            }
            Some(Cmd::SubmitResolutionChoice(s)) => self.submit_resolution_choice(player, s),
            Some(Cmd::SubmitTriggerOrder(s)) => {
                self.submit_trigger_order(player, s.trigger_object_id)
            }
            Some(Cmd::PlayLand(pl)) => self.play_land(player, pl),
            // Gated in `apply_command`; unreachable here unless the session enabled dev commands.
            Some(Cmd::DevCommand(dc)) => self.apply_dev_command(player, dc),
            Some(Cmd::DiscardToHandSize(d)) => self.discard_to_hand_size(player, d),
            Some(Cmd::AssignCombatDamage(acd)) => {
                let pairs: Vec<(ObjectId, u32)> = acd
                    .assignments
                    .iter()
                    .map(|p| (p.recipient_id, p.damage))
                    .collect();
                self.assign_combat_damage(
                    player,
                    acd.source_id,
                    &pairs,
                    acd.defending_player_damage,
                )
            }
        };
        self.settle_command_batch(res?)
    }

    /// Concessions may complete a parked resolution and owe the same observer/SBA/trigger boundary.
    fn settle_command_batch(
        &mut self,
        mut b: RuledEventBatch,
    ) -> Result<RuledEventBatch, EngineError> {
        if self.state.is_terminal() {
            return Ok(self.finish_terminal_batch(b));
        }
        self.drain_immediate_observer_actions(None, &mut b.events)?;
        self.continue_combat_damage_assignment(&mut b.events)?;
        self.reconcile_pending_ability_activation(&mut b.events);
        if self.state.is_terminal() {
            return Ok(self.finish_terminal_batch(b));
        }
        // CR 704.4: SBAs are not checked while a resolution is parked mid-resolution; they
        // run when it completes, including the CR 121.4/704.5b library-loss action. Zone view +
        // legal actions still refresh so the deciding player's client sees the drawn/revealed
        // cards and the choice prompt. Spell payment is another incomplete rules transaction: a
        // mana ability can lower life to 0 during payment, but CR 601.2h must finish before SBAs
        // eliminate that caster or change priority. Nor does anyone have priority while a combat
        // damage step's damage is being divided (CR 510.1, 704.3): they run once it is dealt.
        if self.state.opening.is_none()
            && self.state.blocking_choice() != Some(BlockingChoice::CombatDamage)
            && self.state.pending_resolution.is_none()
            && self.state.pending_spell_cast.is_none()
            && self.state.pending_attack_declaration.is_none()
            && self.state.pending_ability_activation.is_none()
        {
            // CR 725.1: a resolution that ended the turn has now completed. The process skips to
            // the cleanup step before anyone could receive priority after that resolution.
            self.finish_ending_the_turn(&mut b.events)?;
            if self.state.is_terminal() {
                return Ok(self.finish_terminal_batch(b));
            }
            self.settle_instructed_loss(&mut b.events)?;
            self.commit_pending_library_losses();
            self.sweep_life();
            if self.state.is_terminal() {
                return Ok(self.finish_terminal_batch(b));
            }
            self.reconcile_departed_players(&mut b.events)?;
            let mut d = vec![];
            self.apply_sbas(&mut d)?;
            // CR 704.3 then 603.3b: state-based actions are performed first, and only then are
            // waiting triggers put on the stack — including the ones those SBAs just fired. Before
            // `ev_zone_view_sync` so a trigger's StackPushed still precedes the zone view, exactly
            // as it did when triggers were pushed at collection time.
            self.flush_staged_triggers(&mut d);
            b.events.extend(d);
        }
        if self.state.is_terminal() {
            return Ok(self.finish_terminal_batch(b));
        }
        self.refresh_or_retire_pending_trigger_offer(&mut b.events);
        self.reconcile_combat_characteristics(&mut b.events);
        self.publish_settled_combat_priority(&mut b.events);
        self.reconcile_activated_ability_slots();
        b.events.push(self.ev_zone_view_sync_tracked());
        // CR 106: emit each player's authoritative mana pool so the relay/clients mirror it onto
        // their mana-pool counters. An absolute snapshot per batch covers production (mana
        // abilities), payment (pay_mana), and emptying (the clear_*_mana_pools calls on step/phase change)
        // in one place — clients never track mana locally, so a tampered client can't mint mana.
        for i in 0..self.state.players.len() {
            b.events.push(self.ev_mana_pool_updated(i));
        }
        legal_actions::fill_legal(&mut b, self);
        Ok(b)
    }

    pub fn player_command_ipc(&mut self, player: PlayerId, bytes: &[u8]) -> IpcResponse {
        // Per-command responses: the version handshake fields are SessionStart-only, so
        // leave them at their defaults here.
        match RuledCommand::decode(bytes) {
            Ok(cmd) => match self.apply_command(player, &cmd) {
                Ok(batch) => IpcResponse {
                    ok: true,
                    error: String::new(),
                    batch: Some(batch),
                    missing_card_names: vec![],
                    ..Default::default()
                },
                Err(e) => IpcResponse {
                    ok: false,
                    error: e.to_string(),
                    batch: None,
                    missing_card_names: vec![],
                    ..Default::default()
                },
            },
            Err(e) => IpcResponse {
                ok: false,
                error: format!("decode: {e}"),
                batch: None,
                missing_card_names: vec![],
                ..Default::default()
            },
        }
    }
}

/// The Room faces this object has: its copiable values' or token's, else its own Room card's.
fn room_faces_from<'a>(
    state: &'a GameState,
    registry: &'static CardRegistry,
    object_id: ObjectId,
) -> Option<&'a [CardFace]> {
    let object = state.objects.get(&object_id)?;
    object
        .copiable_values
        .as_ref()
        .or(object.token_origin.as_ref())
        .map(|values| values.room_faces.as_deref())
        .unwrap_or_else(|| {
            let definition = registry.get(&object.card_id)?;
            (definition.layout == Layout::Room).then_some(definition.faces.as_slice())
        })
}

fn effective_face_from<'a>(
    state: &'a GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Option<Cow<'a, CardFace>> {
    let object = state.objects.get(&oid)?;
    if object.zone == Zone::Battlefield {
        if let Some(faces) = room_faces_from(state, registry, oid) {
            let unlocked: Vec<_> = state
                .room_states
                .get(&oid)
                .copied()
                .unwrap_or_default()
                .unlocked_indices()
                .collect();
            return CardDefinition::synthesize_room_permanent_face(faces, &unlocked)
                .map(Cow::Owned);
        }
    }
    if let Some(values) = object
        .copiable_values
        .as_ref()
        .or(object.token_origin.as_ref())
    {
        return Some(Cow::Borrowed(&values.face));
    }
    if !matches!(object.zone, Zone::Battlefield | Zone::Stack) {
        // CR 710.2, 712.8a, 715.4: outside the battlefield and stack a card has its front or
        // normal face's characteristics; a face that was up on the battlefield does not carry
        // over. Split cards and Rooms combine both halves in the characteristics evaluator.
        return Some(Cow::Borrowed(registry.get(&object.card_id)?.primary_face()));
    }
    let face = registry.get(&object.card_id)?.face(object.face_up_index)?;
    if object.prototyped && matches!(object.zone, Zone::Stack | Zone::Battlefield) {
        Some(Cow::Owned(face.prototyped_face()?))
    } else {
        Some(Cow::Borrowed(face))
    }
}

/// Fixture adapter for legacy in-crate tests that construct an answer after receiving the
/// corresponding engine-owned offer. It copies only that active local offer's assigned ID into a
/// missing field; explicit IDs are preserved. Tests of missing, stale, or foreign correlations
/// must call `GameEngine::apply_command` directly. Production builds do not include this adapter.
#[cfg(test)]
pub(crate) trait ScenarioCommandExt {
    fn apply_scenario_command(
        &mut self,
        player: PlayerId,
        command: &RuledCommand,
    ) -> Result<RuledEventBatch, EngineError>;
}

#[cfg(test)]
impl ScenarioCommandExt for GameEngine {
    fn apply_scenario_command(
        &mut self,
        player: PlayerId,
        command: &RuledCommand,
    ) -> Result<RuledEventBatch, EngineError> {
        let mut command = command.clone();
        let active_id = self
            .state
            .pending_resolution
            .as_ref()
            .filter(|pending| pending.deciding_player == player)
            .map(|pending| pending.resolution_prompt_id.get())
            .filter(|id| *id != 0);
        if let Some(active_id) = active_id {
            match command.cmd.as_mut() {
                Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(answer))
                    if answer.resolution_prompt_id == 0 =>
                {
                    answer.resolution_prompt_id = active_id;
                }
                Some(rv1::ruled_command::Cmd::PlayLand(answer))
                    if answer.resolution_prompt_id == 0
                        && self.state.blocking_choice() == Some(BlockingChoice::Resolution)
                        && self
                            .special_cast_permission(player)
                            .is_some_and(|permission| {
                                permission.scope == ExilePlayPermissionScope::PlayCard
                            }) =>
                {
                    answer.resolution_prompt_id = active_id;
                }
                _ => {}
            }
        }
        self.apply_command(player, &command)
    }
}
