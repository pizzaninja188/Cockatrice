//! Public game-state conditions and their reusable filters.

use super::*;
use crate::AbilityLinkId;
use serde::{Deserialize, Serialize};

/// A public game-state predicate evaluated by the rules engine at the timing required by its
/// consumer: activation, trigger creation/resolution, or ordinary effect resolution.
///
/// The bounded count shape supports both boolean "a creature died" cards (Life Goes On,
/// Brimstone Volley) and count-sensitive consumers (Bloodcrazed Paladin, Lagomos) without exposing
/// the identities of the cards that moved through a graveyard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCondition {
    /// CR 719.3a: whether the current incarnation of this source permanent has solved its Case.
    /// The designation is noncopiable and lasts until this permanent leaves the battlefield.
    CaseSolved { solved: bool },
    /// Laboratory Maniac's replacement and Jace's resolving ultimate read only this count.
    ControllerLibraryEmpty,
    /// Boolean conjunction across otherwise independent public game-state predicates. Every
    /// branch is evaluated against the same consumer context; Kaito, Bane of Nightmares and
    /// Gideon Blackblade combine turn ownership and loyalty checks through this reusable shape.
    AllOf(Vec<GameCondition>),
    /// Boolean disjunction across otherwise independent public game-state predicates. Every
    /// branch is evaluated against the same consumer context; this is the shared condition shape
    /// for Hidden Lair and the rest of its basic-land-enabled cycle.
    AnyOf(Vec<GameCondition>),
    /// Plasma Bolt and Temporal Intervention: a nonland permanent left the battlefield or
    /// a spell was cast for its Warp cost this turn, by any player.
    Void,
    /// CR 702.173a: a creature that dealt combat damage to a player this turn was, as it did so,
    /// under this controller's control and an Assassin or a commander. Freerunning's own
    /// condition; every freerunning card asks exactly this.
    Freerunning,
    /// The Chain Veil's intervening condition reads the controller's committed activations,
    /// including those whose planeswalker has since left or changed characteristics.
    ControllerHasNotActivatedPlaneswalkerLoyaltyThisTurn,
    /// A face-authored condition captured after successful casting. Spell copies were not cast
    /// and have no result; ordinary live conditions elsewhere are unaffected.
    CastSnapshot { index: u32 },
    /// The zone from which the current physical spell was actually cast. This is captured as a
    /// face cast condition and consumed through `CastSnapshot`; spell copies were not cast.
    CastOrigin { origin: SpellCastOrigin },
    /// Sunderflock's self-entry intervening condition: the trigger's controller cast the
    /// spell that became this permanent. Spell copies do not satisfy this condition.
    SelfWasCast,
    /// Self-entry intervening condition over one announced cast-cost option of the spell that
    /// became this permanent (CR 601.2b, 607.2i): "if it was bargained" (Troublemaker Ouphe),
    /// "if its offspring cost was paid" (CR 702.175a), "if it was kicked" and "if the gift was
    /// promised" (CR 702.174b). The option must belong to this face's own cast-cost groups. A
    /// copy of the spell inherits the choice (CR 707.10); a permanent copy effect and a token
    /// that was never a spell do not.
    SelfCastCostPaid(CastCostReceiptCondition),
    /// "If this is the third time this ability has resolved this turn" (Soulbright Seeker). Counts
    /// resolutions, the current one included, by this exact activated ability of this object.
    AbilityResolvedThisTurn { times: u32 },
    /// Kodama of the East Tree's CR 603.4 condition: the exact permanent observed on entry was
    /// not put onto the battlefield by this same triggered ability occurrence.
    TriggerObjectWasNotPutWithThisAbility,
    /// "If you cast it" about the permanent observed on entry: the spell that became it was cast
    /// by the trigger's controller (The Sibsig Ceremony, Light-Paws, Emperor's Voice). A spell copy,
    /// a token and a permanent put onto the battlefield were never cast.
    TriggerObjectWasCastByController,
    /// Compare the actual mana paid for the spell whose cast event created this triggered
    /// ability. The value is frozen at CR 601.2i and follows the trigger through resolution;
    /// printed mana value and aggregate Expend history are deliberately unrelated.
    TriggeringSpellManaSpent {
        comparison: SpellManaSpentComparison,
    },
    /// "If that spell is a Lesson" (Toph, Hardheaded Teacher): the spell whose cast triggered this
    /// ability, matched as it was cast. Valid where [`Self::TriggeringSpellManaSpent`] is. An
    /// ability that triggers only on matching casts filters its trigger instead.
    TriggeringSpellMatches { filter: super::SpellCastFilter },
    /// Whether the active player belongs to a player set relative to the condition's controller.
    /// `Controller` is "during your turn" (Daggersail Aeronaut); `Opponents` supports the inverse
    /// without assuming a two-player game.
    ActivePlayer { players: RelativePlayerSet },
    /// What kind of phase is current (CR 500.1), or, for combat, whether it is the turn's first
    /// combat phase (CR 506.1). Turn ownership composes through [`Self::ActivePlayer`] in an
    /// [`Self::AllOf`]: "if it's your main phase" (All-Out Assault, Moraug) and "if it's your
    /// combat phase" (Great Train Heist) pair it with `Controller`, while "if it's the first
    /// combat phase of the turn" (Genji Glove, Raph & Leo) and "if it's a main phase" (Sokenzan)
    /// stand alone.
    CurrentPhase { phase: CurrentPhaseCondition },
    /// Quantify a per-player fact over the selected players who are still in the game
    /// (CR 102.2-102.3, 800.4a). Each player is checked on their own and facts are never summed:
    /// raid ("if you attacked this turn"), Flamecache Gecko ("an opponent lost life") and Beza
    /// ("an opponent controls more lands than you") share this shape. An empty selection is false
    /// for both quantifiers. Counts that sum players' facts belong in [`Self::Quantity`].
    ForPlayers {
        players: ConditionPlayerSet,
        quantifier: PlayerQuantifier,
        predicate: PlayerPredicate,
    },
    /// Whether the referenced object generation was actually dealt positive damage this turn.
    ObjectWasDealtDamageThisTurn { object: ConditionObjectRef },
    /// Compare the current tapped status of a bound object. Source references use
    /// generation-scoped last-known information when an intervening-if clause resolves after
    /// the source left the battlefield.
    ObjectTapped {
        object: ConditionObjectRef,
        tapped: bool,
    },
    /// Whether a bound object is currently in combat in `role` (CR 506.4): attacking from its
    /// declaration (CR 508.1k) or from entering the battlefield attacking (CR 508.4), blocking
    /// from its declaration (CR 509.1g), until it is removed from combat or combat ends
    /// (CR 506.4, 511.3). Combat role is a status, not a characteristic (CR 109.3), so a layered
    /// static effect reads it without any CR 613.8 dependency: Kor Scythemaster has first strike
    /// and Grasping Scoundrel gets +1/+0 "as long as it's attacking". An object that left the
    /// battlefield, or a later incarnation of it (CR 400.7), is in no combat role.
    ObjectInCombat {
        object: ConditionObjectRef,
        role: CombatRole,
    },
    /// Whether a bound object was declared as an attacker or as a blocker in the current combat
    /// (CR 508.1, 509.1). Unlike [`Self::ObjectInCombat`] this is history: it stays true after the
    /// creature is removed from combat, and is false for one that was put onto the battlefield
    /// attacking or blocking (CR 508.4, 509.4). Clockwork Beast, Kjeldoran Home Guard and
    /// Daredevil Dragster read it at end of combat.
    ObjectAttackedOrBlockedThisCombat { object: ConditionObjectRef },
    /// Inspect the current derived characteristics of an exact object already bound by this
    /// stack item. Depressurize and Yip Yip! use this after an earlier instruction without
    /// adding the secondary predicate to cast-time target legality.
    ObjectMatches {
        object: ConditionObjectRef,
        filter: Box<ObjectFilter>,
    },
    /// Whether `object`'s controller belongs to `players`, relative to the resolving spell or
    /// ability's controller. A permanent still on the battlefield uses its current controller; one
    /// that left uses its last-known controller (CR 608.2h), so "if you controlled that permanent"
    /// holds after the same effect destroyed, bounced or failed to destroy it (Kellan, Inquisitive
    /// Prodigy and Boomerang Basics). [`Self::ObjectMatches`] instead requires a live permanent.
    /// It reads only a chosen target, and is false when that target was never chosen.
    ObjectControlledBy {
        object: ConditionObjectRef,
        players: RelativePlayerSet,
    },
    /// Thickest in the Thicket draws at resolution if its ability controller controls at least
    /// one creature tied for greatest current battlefield creature power. Signed power is
    /// compared before any amount conversion; no creature means false.
    ControlsCreatureTiedForGreatestPower,
    /// Guardian Project: the event-observed creature has no shared name with another creature
    /// controlled by the trigger controller or a creature card in that controller's graveyard.
    /// The trigger's exact object generation supplies the name at entry or its last-known name
    /// if it has left the battlefield before this intervening-if is checked again.
    ObservedObjectNameIsUnique,
    /// Compare one public [`CountExpression`] against signed inclusive bounds. Predicates and
    /// amounts share one quantity vocabulary and one evaluator: threshold and delirium bound
    /// `GraveyardCards` (Broodspinner's token amount reads the same query), so a condition and
    /// a count over the same game state cannot drift apart. Thaumaton Torpedo bounds
    /// `DeclaredAttackers` ("if you attacked with a Spacecraft this turn"), and Valakut, the
    /// Molten Pinnacle bounds a [`super::Cohort::BattlefieldExcept`] count of the other Mountains.
    Quantity {
        count: CountExpression,
        #[serde(default)]
        min: Option<i64>,
        #[serde(default)]
        max: Option<i64>,
    },
}

fn validate_condition_object_reference(object: &ConditionObjectRef) -> Result<(), String> {
    match object {
        ConditionObjectRef::TargetAlias(_) => {
            Err("target alias markers are valid only in a CardProgram source".into())
        }
        ConditionObjectRef::AttachedObject => {
            Err("an attached object is read only by a static cost reduction's amount".into())
        }
        ConditionObjectRef::TriggerObject => Err(TRIGGER_OBJECT_CONDITION_UNSUPPORTED.into()),
        ConditionObjectRef::CastCostObject => {
            Err("a cast-cost object supports only a type or subtype ObjectMatches condition".into())
        }
        _ => Ok(()),
    }
}

/// Outside the triggered ability that observed an object, nothing binds a trigger object. Its
/// characteristics are read by that ability's effect amounts and its intervening-if quantities.
const TRIGGER_OBJECT_CONDITION_UNSUPPORTED: &str =
    "a trigger object is read only by its triggered ability's effect amounts or intervening-if quantity";

impl GameCondition {
    pub(crate) fn requires_self_entry_spell_context(&self) -> bool {
        self.any_node_matches(|condition| {
            matches!(condition, Self::SelfWasCast | Self::SelfCastCostPaid(_))
        })
    }

    pub(crate) fn validate_without_self_entry_spell(&self) -> Result<(), String> {
        if self.requires_self_entry_spell_context() {
            return Err(
                "self-entry spell conditions require a self-entry intervening-if condition".into(),
            );
        }
        self.validate()
    }

    /// The mana-receipt count a plain `Quantity` condition compares. Only an [`Amount`] evaluator
    /// carries the object's own cast receipt, so only `Amount::Conditional` accepts one.
    pub fn own_cast_mana_quantity(&self) -> Option<&CountExpression> {
        match self {
            Self::Quantity { count, .. } if count.reads_own_cast_mana() => Some(count),
            _ => None,
        }
    }

    /// Validate the condition of an `Amount::Conditional`. Where the amount itself may read its
    /// own cast's mana is decided by the amount's context.
    pub(crate) fn validate_amount_condition(&self) -> Result<(), String> {
        match self {
            Self::Quantity { min, max, .. } if self.own_cast_mana_quantity().is_some() => {
                validate_optional_bounds(min.as_ref(), max.as_ref(), "Quantity")
            }
            _ => self.validate_without_self_entry_spell(),
        }
    }

    pub(crate) fn references_previous_effect_object(&self) -> bool {
        self.any_node_matches(|condition| {
            matches!(
                condition,
                Self::ObjectMatches {
                    object: ConditionObjectRef::PreviousEffectObject,
                    ..
                }
            ) || matches!(
                condition,
                Self::Quantity { count, .. } if count.references_previous_effect_object()
            )
        })
    }

    pub(crate) fn reads_attached_object_counters(&self) -> bool {
        self.any_node_matches(|condition| {
            matches!(condition, Self::Quantity { count, .. } if count.reads_attached_object_counters())
        })
    }

    pub fn requires_triggering_spell_context(&self) -> bool {
        match self {
            Self::TriggeringSpellManaSpent { .. } | Self::TriggeringSpellMatches { .. } => true,
            Self::AllOf(branches) | Self::AnyOf(branches) => {
                branches.iter().any(Self::requires_triggering_spell_context)
            }
            _ => false,
        }
    }

    /// Event-bound conditions need their trigger context before the first CR 603.4 check.
    pub fn requires_affected_player_context(&self) -> bool {
        self.any_node_matches(|condition| {
            matches!(condition, Self::Quantity { count, .. } if count.references_affected_player())
                || matches!(
                    condition,
                    Self::ForPlayers {
                        players: ConditionPlayerSet::AffectedPlayer,
                        ..
                    }
                )
        })
    }

    /// Whether this predicate needs the event-bound permanent reference supplied by its trigger.
    pub fn requires_observed_object_context(&self) -> bool {
        self.any_node_matches(|condition| {
            matches!(
                condition,
                Self::ObservedObjectNameIsUnique
                    | Self::TriggerObjectWasNotPutWithThisAbility
                    | Self::TriggerObjectWasCastByController
            ) || matches!(
                condition,
                Self::Quantity { count, .. }
                    if count.references_observed_object() || count.reads_trigger_object()
            )
        })
    }

    /// Validate a condition in a context without a completed spell cast (costs, abilities,
    /// continuous effects, and the snapshot declarations themselves).
    pub(crate) fn validate_live(&self) -> Result<(), String> {
        if self.references_previous_effect_object() {
            return Err(
                "PreviousEffectObject is available only to an inline Conditional effect".into(),
            );
        }
        if self.requires_triggering_spell_context() {
            return Err("triggering-spell mana spending requires a spell-cast trigger".into());
        }
        if self.requires_observed_object_context() {
            return Err("event-observed condition requires a supplying trigger".into());
        }
        if self.any_node_matches(|condition| matches!(condition, Self::CastOrigin { .. })) {
            return Err("CastOrigin is available only as a face cast condition".into());
        }
        self.validate_cast_snapshot_reference(0)?;
        self.validate_without_self_entry_spell()
    }

    pub(crate) fn validate_cast_condition(&self) -> Result<(), String> {
        if self.references_previous_effect_object() {
            return Err("PreviousEffectObject is unavailable to face cast conditions".into());
        }
        if self.requires_triggering_spell_context() {
            return Err("triggering-spell mana spending requires a spell-cast trigger".into());
        }
        if self.requires_observed_object_context() {
            return Err("event-observed condition requires a supplying trigger".into());
        }
        self.validate_cast_snapshot_reference(0)?;
        self.validate_without_self_entry_spell()
    }

    pub(crate) fn validate_trigger_condition(&self) -> Result<(), String> {
        if self.references_previous_effect_object() {
            return Err(
                "PreviousEffectObject is unavailable to trigger and intervening-if conditions"
                    .into(),
            );
        }
        if self.any_node_matches(|condition| matches!(condition, Self::ObjectControlledBy { .. })) {
            return Err(
                "ObjectControlledBy reads a target, which a trigger has not chosen when \
                 its condition is checked"
                    .into(),
            );
        }
        self.validate_cast_snapshot_reference(0)?;
        self.validate_nodes(true)
    }

    /// Validate a condition checked before anything is bound: an activated ability's restriction,
    /// read as activation begins (CR 602.5), and a CR 603.2 trigger-event "while" qualifier,
    /// checked as the event occurs. No target is chosen and no event player or object is bound, so
    /// the condition may read only its source and public game state.
    /// "Cast this spell only ...": a question about the turn alone, since there is no spell or source
    /// to ask about when a player begins to cast it (CR 601.3).
    pub(crate) fn validate_cast_window(&self) -> Result<(), String> {
        if self.any_node_matches(|condition| {
            !matches!(
                condition,
                Self::AllOf(_)
                    | Self::AnyOf(_)
                    | Self::ActivePlayer { .. }
                    | Self::CurrentPhase { .. }
            )
        }) {
            return Err("a casting window can read only whose turn and which phase it is".into());
        }
        self.validate_unbound()
    }

    pub(crate) fn validate_unbound(&self) -> Result<(), String> {
        if self.requires_affected_player_context() {
            return Err(
                "a condition checked before anything is bound cannot read the event's player"
                    .into(),
            );
        }
        if self.any_node_matches(|condition| match condition {
            Self::Quantity { count, .. } => {
                count.references_chosen_target_player() || count.references_targeted_player()
            }
            Self::ForPlayers { players, .. } => matches!(
                players,
                ConditionPlayerSet::ChosenTarget { .. }
                    | ConditionPlayerSet::Relative(RelativePlayerSet::TargetedPlayer { .. })
            ),
            Self::ActivePlayer { players } => {
                matches!(players, RelativePlayerSet::TargetedPlayer { .. })
            }
            _ => false,
        }) {
            return Err(
                "a condition checked before targets are chosen cannot read a target player".into(),
            );
        }
        if self.any_node_matches(|condition| match condition {
            Self::ObjectWasDealtDamageThisTurn { object }
            | Self::ObjectAttackedOrBlockedThisCombat { object }
            | Self::ObjectTapped { object, .. }
            | Self::ObjectInCombat { object, .. }
            | Self::ObjectMatches { object, .. }
            | Self::ObjectControlledBy { object, .. } => *object != ConditionObjectRef::Source,
            Self::Quantity { count, .. } => count
                .object_refs()
                .iter()
                .any(|object| **object != ConditionObjectRef::Source),
            _ => false,
        }) {
            return Err(
                "a condition checked before anything is bound can inspect only its source object"
                    .into(),
            );
        }
        self.validate_live()
    }

    /// Every linked cast-cost option this condition reads from the permanent's entering spell.
    /// The registry checks each against the same face's announced cast-cost groups.
    pub(crate) fn self_cast_cost_conditions(&self) -> Vec<&CastCostReceiptCondition> {
        match self {
            Self::SelfCastCostPaid(condition) => vec![condition],
            Self::AllOf(branches) | Self::AnyOf(branches) => branches
                .iter()
                .flat_map(Self::self_cast_cost_conditions)
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Return whether this condition or any nested disjunct satisfies a structural predicate.
    /// Registry consumers use this to keep context-specific authoring restrictions recursive.
    pub(crate) fn any_node_matches(
        &self,
        predicate: impl Copy + Fn(&GameCondition) -> bool,
    ) -> bool {
        predicate(self)
            || match self {
                Self::AllOf(branches) | Self::AnyOf(branches) => branches
                    .iter()
                    .any(|branch| branch.any_node_matches(predicate)),
                _ => false,
            }
    }

    /// The characteristic layers this condition reads ([`CountExpression::layered_reads`]). A
    /// battlefield aggregate reads its filter's layers, and layer 7 for total or greatest power;
    /// comparing powers reads layer 7.
    pub(crate) fn layered_reads(&self) -> super::LayeredReads {
        use super::{CharacteristicLayer, LayeredReads};
        match self {
            Self::AllOf(branches) | Self::AnyOf(branches) => branches
                .iter()
                .map(Self::layered_reads)
                .fold(LayeredReads::default(), LayeredReads::union),
            Self::ControlsCreatureTiedForGreatestPower => {
                LayeredReads::battlefield(Some(CharacteristicLayer::PowerToughness))
            }
            Self::Quantity { count, .. } => count.layered_reads(),
            Self::ForPlayers { predicate, .. } => predicate.layered_reads(),
            _ => LayeredReads::default(),
        }
    }

    /// A layered continuous effect's condition is evaluated as each layer it writes is applied,
    /// so its reads must not depend on any of those layers (CR 613.8;
    /// [`super::LayeredReads::validate_for`]). An effect that writes no layer constrains nothing.
    pub(crate) fn validate_layered_effect_reads(
        &self,
        writes: impl IntoIterator<Item = super::CharacteristicLayer>,
    ) -> Result<(), String> {
        self.validate_continuous_evaluation()?;
        let reads = self.layered_reads();
        writes.into_iter().try_for_each(|writes| {
            reads.validate_for(super::StaticReadConsumer::LayeredEffectCondition { writes })
        })
    }

    /// A continuous effect's condition is checked whenever its characteristics are derived,
    /// with only the effect's source to bind an object to (CR 611.3a). Reject the predicates that
    /// evaluator cannot define, so they cannot load as an effect that silently never applies:
    /// an object reference other than `Source`, an object's derived characteristics (whose
    /// dependency order CR 613.8 would require), and per-turn damage history. Layer-free source
    /// status reads through [`Self::ObjectTapped`] and [`Self::ObjectInCombat`].
    pub(crate) fn validate_continuous_evaluation(&self) -> Result<(), String> {
        let reason = match self {
            Self::AllOf(branches) | Self::AnyOf(branches) => {
                return branches
                    .iter()
                    .try_for_each(Self::validate_continuous_evaluation)
            }
            Self::ObjectTapped { object, .. } | Self::ObjectInCombat { object, .. }
                if *object != ConditionObjectRef::Source =>
            {
                "a continuous-effect condition can bind only its Source object"
            }
            Self::ObjectMatches { .. } => {
                "a continuous-effect condition cannot read an object's derived characteristics \
                 through ObjectMatches; use ObjectTapped or ObjectInCombat for source status"
            }
            Self::ObjectControlledBy { .. } => {
                "a continuous-effect condition cannot read a chosen target's controller"
            }
            Self::ObjectWasDealtDamageThisTurn { .. } => {
                "a continuous-effect condition cannot read per-turn damage history"
            }
            Self::ObjectAttackedOrBlockedThisCombat { .. } => {
                "a continuous-effect condition cannot read combat history"
            }
            Self::Quantity { count, .. } if count.reads_attached_object_counters() => {
                "a continuous-effect condition cannot count the attached object's counters"
            }
            _ => return Ok(()),
        };
        Err(reason.into())
    }

    pub(crate) fn validate_cast_snapshot_reference(&self, count: usize) -> Result<(), String> {
        match self {
            Self::CastSnapshot { index } if *index as usize >= count => {
                return Err(
                    "CastSnapshot requires an existing condition on the resolving spell face"
                        .into(),
                );
            }
            Self::AllOf(branches) | Self::AnyOf(branches) => {
                for branch in branches {
                    branch.validate_cast_snapshot_reference(count)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        self.validate_nodes(false)
    }

    /// `trigger_object_quantities` admits a [`GameCondition::Quantity`] that reads the event's
    /// object. Only an intervening-if can bind it before the ability's stack item exists.
    fn validate_nodes(&self, trigger_object_quantities: bool) -> Result<(), String> {
        match self {
            GameCondition::AllOf(branches) => {
                if branches.len() < 2 {
                    return Err("condition AllOf requires at least two branches".into());
                }
                for (index, branch) in branches.iter().enumerate() {
                    branch.validate_nodes(trigger_object_quantities)?;
                    if branches[..index].contains(branch) {
                        return Err("condition AllOf cannot contain duplicate branches".into());
                    }
                }
                Ok(())
            }
            GameCondition::AnyOf(branches) => {
                if branches.len() < 2 {
                    return Err("condition AnyOf requires at least two branches".into());
                }
                for (index, branch) in branches.iter().enumerate() {
                    branch.validate_nodes(trigger_object_quantities)?;
                    if branches[..index].contains(branch) {
                        return Err("condition AnyOf cannot contain duplicate branches".into());
                    }
                }
                Ok(())
            }
            GameCondition::ForPlayers { .. }
            | GameCondition::CaseSolved { .. }
            | GameCondition::ControllerLibraryEmpty
            | GameCondition::Void
            | GameCondition::Freerunning
            | GameCondition::ControllerHasNotActivatedPlaneswalkerLoyaltyThisTurn
            | GameCondition::CastSnapshot { .. }
            | GameCondition::CastOrigin { .. }
            | GameCondition::SelfWasCast
            | GameCondition::TriggerObjectWasNotPutWithThisAbility
            | GameCondition::TriggerObjectWasCastByController
            | GameCondition::TriggeringSpellManaSpent { .. } => Ok(()),
            GameCondition::TriggeringSpellMatches { filter } => {
                if *filter == super::SpellCastFilter::default() {
                    return Err("TriggeringSpellMatches requires a predicate".into());
                }
                filter.validate()
            }
            // Admitted only by `validate_direct_activated_legacy_effect`: resolutions are counted
            // for activated abilities whose own effect list asks.
            GameCondition::AbilityResolvedThisTurn { .. } => Err(
                "AbilityResolvedThisTurn requires a Conditional in an activated ability's effect list"
                    .into(),
            ),
            GameCondition::SelfCastCostPaid(condition) => {
                condition.group_id.validate()?;
                condition.option_id.validate()
            }
            GameCondition::ObjectTapped { object, .. }
            | GameCondition::ObjectInCombat { object, .. } => {
                validate_condition_object_reference(object)
            }
            GameCondition::ControlsCreatureTiedForGreatestPower => Ok(()),
            GameCondition::ObservedObjectNameIsUnique => Ok(()),
            GameCondition::ActivePlayer { .. } | GameCondition::CurrentPhase { .. } => Ok(()),
            GameCondition::ObjectWasDealtDamageThisTurn { object }
            | GameCondition::ObjectAttackedOrBlockedThisCombat { object } => {
                validate_condition_object_reference(object)
            }
            // Read from last-known information once the object has moved, which records types
            // and subtypes: "if the sacrificed permanent was a Vehicle" (Hellish Sideswipe).
            GameCondition::ObjectMatches {
                object: ConditionObjectRef::CastCostObject,
                filter,
            } => {
                if filter.required_subtypes.is_empty()
                    || **filter
                        != (ObjectFilter {
                            kind: super::TargetKind::AnyPermanent,
                            required_subtypes: filter.required_subtypes.clone(),
                            ..Default::default()
                        })
                {
                    return Err("a cast-cost object condition reads only permanent subtypes".into());
                }
                Ok(())
            }
            GameCondition::ObjectMatches { object, filter } => {
                validate_condition_object_reference(object)?;
                filter.validate_characteristic_constraints()
            }
            GameCondition::ObjectControlledBy { object, players } => {
                validate_condition_object_reference(object)?;
                if !matches!(object, ConditionObjectRef::ChosenTarget { .. }) {
                    return Err("ObjectControlledBy reads only a chosen target".into());
                }
                match players {
                    RelativePlayerSet::Controller | RelativePlayerSet::Opponents => Ok(()),
                    RelativePlayerSet::All | RelativePlayerSet::TargetedPlayer { .. } => {
                        Err("ObjectControlledBy supports only Controller or Opponents".into())
                    }
                }
            }
            GameCondition::Quantity { count, min, max } => {
                count.validate_condition_quantity()?;
                if count.reads_trigger_object() && !trigger_object_quantities {
                    return Err(TRIGGER_OBJECT_CONDITION_UNSUPPORTED.into());
                }
                // An empty cohort has no greatest value; only a positive lower bound reads
                // "a permanent with N or greater" without inventing a maximum of zero.
                if matches!(
                    count,
                    CountExpression::Cohort {
                        aggregate: super::CohortAggregate::Maximum(_),
                        ..
                    }
                ) && !min.is_some_and(|min| min > 0)
                {
                    return Err("a greatest-value condition requires a positive min".into());
                }
                validate_optional_bounds(min.as_ref(), max.as_ref(), "Quantity")
            }
        }
    }

    /// Whether a bounded [`GameCondition::Quantity`] holds for an evaluated count.
    pub fn matches_quantity(&self, value: i64) -> bool {
        match self {
            GameCondition::Quantity { min, max, .. } => matches_optional_bounds(value, *min, *max),
            _ => false,
        }
    }
}

fn validate_optional_bounds<T: PartialOrd>(
    min: Option<&T>,
    max: Option<&T>,
    label: &str,
) -> Result<(), String> {
    if min.is_none() && max.is_none() {
        return Err(format!("{label} requires at least one of min or max"));
    }
    if min
        .zip(max)
        .is_some_and(|(minimum, maximum)| minimum > maximum)
    {
        return Err(format!("{label} min cannot exceed max"));
    }
    Ok(())
}

fn matches_optional_bounds<T: PartialOrd>(value: T, min: Option<T>, max: Option<T>) -> bool {
    min.is_none_or(|minimum| value >= minimum) && max.is_none_or(|maximum| value <= maximum)
}

/// The phase test of [`GameCondition::CurrentPhase`]. Only printed shapes exist: no card asks
/// whether it is "the first main phase", which is always the precombat main phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurrentPhaseCondition {
    /// "If it's a main phase", precombat or postcombat (CR 505.1).
    MainPhase,
    /// "If it's [your] combat phase" (CR 506.1).
    CombatPhase,
    /// "If it's the first combat phase of the turn": a combat phase, and no earlier combat phase
    /// has occurred this turn. Combat phases added by CR 500.8 effects are later ones.
    FirstCombatPhaseOfTurn,
    /// "During [your] upkeep" (CR 503.1): a step a condition asks about by name.
    /// The Clockwork creatures and Balduvian Hydra say "activate only during your upkeep".
    UpkeepStep,
    /// "Only during the declare blockers step" (CR 509.1): Illusionist's Gambit, False Orders.
    DeclareBlockersStep,
}

/// Event-scoped comparisons shared by fixed-threshold Opus abilities and source-relative
/// Increment abilities. These are intentionally narrower than a general expression language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellManaSpentComparison {
    AtLeast(u64),
    GreaterThanSourcePowerOrToughness,
}

/// How selected players' public life totals collapse to one condition value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerLifeAggregate {
    Minimum,
    Maximum,
}

/// How selected players' per-player counts collapse to one condition value. There is deliberately
/// no `Default`: every author must choose between a combined total and the largest single player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerCountAggregate {
    /// Combined total across the selected players ("spells were cast" in total).
    Sum,
    /// Largest single selected player's count ("a player cast two or more spells").
    Maximum,
}

/// A fact about one player, quantified by [`GameCondition::ForPlayers`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerPredicate {
    /// CR 702.195: the player has the enduring-story designation (Bifur, Bombur, Thorin).
    HasEnduringStory,
    /// CR 702.179e: the player's speed is 4. "Max speed — [Ability]" (CR 702.178a) gates one
    /// ability on this fact for its controller: a static ability's condition, a triggered
    /// ability's `while_condition`, or an activated ability's `conditions` (Burnout Bashtronaut,
    /// Embalmed Ascendant, Goblin Surveyor). Outpace Oblivion reads it for every player.
    HasMaxSpeed,
    /// The player's speed is less than 4, or they have none (CR 702.179e-f). Specialized to
    /// Outpace Oblivion's "each player who doesn't have max speed".
    LacksMaxSpeed,
    /// The player committed a nonempty attacker declaration this turn. Raid cards and
    /// "if you attacked this turn" abilities share this fact.
    AttackedThisTurn,
    /// Disappear (Insectoid Exterminator, Putrid Pals, West Wind Avatar): the player controlled a
    /// permanent immediately before it left the battlefield this turn. Lands and tokens count;
    /// the controller is captured from the committed departure event.
    PermanentLeftBattlefieldThisTurn,
    /// Star Charter checks either change to its controller; Flamecache Gecko checks loss by an
    /// opponent. Gain and loss totals are separate, so offsetting changes still qualify (CR 119).
    LifeChangedThisTurn { change: LifeChangeKind },
    /// The player waterbent, earthbent, firebent and airbent this turn. Specialised to Avatar Aang
    /// ("if you've done all four this turn"); actions from before he entered count.
    BentAllElementsThisTurn,
    /// The player's current value is strictly greater than the condition controller's (Beza,
    /// Ticket Tortoise). Hand contents are not inspected when comparing hand size.
    HasMoreThanController { metric: PlayerComparisonMetric },
    /// The player's current value is strictly less than the condition controller's: "fewer
    /// creatures than you" (Voice of Many, Birth of the Imperium) and "less life than you"
    /// (Great Unclean One). Equal values satisfy neither comparison.
    HasFewerThanController { metric: PlayerComparisonMetric },
    /// No player still in the game has a greater value: "the player who controls the most
    /// creatures" (No Witnesses) or "the most lands" (Tectonic Hellion). Every tied player
    /// qualifies, so when all players are equal every player does (Tectonic Hellion ruling,
    /// 2019-08-23).
    HasMost { metric: PlayerComparisonMetric },
    /// No player still in the game has a smaller value ("the fewest creatures"); ties qualify.
    HasFewest { metric: PlayerComparisonMetric },
}

impl PlayerPredicate {
    /// Land and creature comparisons count each player's permanents by type and controller
    /// (layers 2 and 4); life totals, hand sizes and history read no characteristics.
    pub(crate) fn layered_reads(&self) -> super::LayeredReads {
        if self.reads_battlefield() {
            super::LayeredReads::battlefield(Some(super::CharacteristicLayer::Type))
        } else {
            super::LayeredReads::default()
        }
    }

    /// Whether this fact counts each player's battlefield permanents, so a characteristic
    /// condition must evaluate it against the early-layer view.
    pub fn reads_battlefield(&self) -> bool {
        matches!(
            self,
            Self::HasMoreThanController { metric }
                | Self::HasFewerThanController { metric }
                | Self::HasMost { metric }
                | Self::HasFewest { metric }
                if metric.reads_battlefield()
        )
    }
}

/// Current per-player values compared by Beza and the existing land-comparison cards.
/// The same strict greater-than rule applies to each metric, but each player's value is evaluated
/// separately so multiplayer totals can never combine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerComparisonMetric {
    LifeTotal,
    HandSize,
    LandCount,
    CreatureCount,
}

impl PlayerComparisonMetric {
    /// Land and creature counts read battlefield permanents by type and controller.
    pub fn reads_battlefield(self) -> bool {
        matches!(self, Self::LandCount | Self::CreatureCount)
    }
}

/// Gain/loss predicates for Star Charter and Flamecache Gecko; Either is a disjunction,
/// never a net-total comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeChangeKind {
    Gain,
    Loss,
    Either,
}

/// Relative conditions (Star Charter/Flamecache Gecko) or a stack-bound selected player
/// (Thought-Stalker Warlock). This selects an existing target; it does not create targeting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConditionPlayerSet {
    Relative(RelativePlayerSet),
    /// Event-time player, for cast counts (Magebane Lizard) and life-history conditions.
    /// Without trigger context this selects nobody, never the controller as a fallback.
    AffectedPlayer,
    ChosenTarget {
        group_index: u32,
        target_index: u32,
    },
}

impl ConditionPlayerSet {
    /// Whether this selector can identify exactly one player without choosing among a cohort.
    pub(crate) fn identifies_one_player(&self) -> bool {
        matches!(
            self,
            Self::Relative(RelativePlayerSet::Controller)
                | Self::AffectedPlayer
                | Self::ChosenTarget { .. }
        )
    }
}

/// Distinguishes existential and universal player conditions without summing players' facts.
/// Both require a nonempty set. Applies to controller and opponent life-history mechanics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerQuantifier {
    Any,
    All,
}

/// Public battlefield permanents selected for a [`GameCondition`] or count. Not a target
/// (CR 115): nothing is chosen and targeting legality never applies.
///
/// This wrapper owns only the relations to the consumer: `controllers` relative to the
/// condition's controller, `exclude_source` ("another") and the outer `any_of` disjunction. Every
/// descriptive predicate lives in the shared [`ObjectFilter`] vocabulary in `matching`, evaluated
/// by the same engine matcher as targets and creature scopes. `matching` must use kind
/// `AnyPermanent` or `Creature` and may not carry target-relative controller, owner or object
/// exclusions.
///
/// Example RON: `(controllers: Controller, exclude_source: true, matching: (kind: AnyPermanent,
/// permanent_types: [Land], required_subtypes: ["Mountain"]))`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattlefieldPermanentFilter {
    pub controllers: RelativePlayerSet,
    /// Optional recursive disjunction. This node's `controllers`, `exclude_source` and `matching`
    /// still apply to every branch; a permanent that matches more than one branch is returned
    /// only once.
    #[serde(default)]
    pub any_of: Option<Vec<Self>>,
    /// "Another" excludes only the source object generation that created the condition.
    #[serde(default)]
    pub exclude_source: bool,
    /// Shared descriptive predicate. Omitted means every permanent.
    #[serde(
        default = "battlefield_permanent_matching",
        skip_serializing_if = "is_battlefield_permanent_matching"
    )]
    pub matching: Box<ObjectFilter>,
}

fn battlefield_permanent_matching() -> Box<ObjectFilter> {
    Box::new(ObjectFilter {
        kind: TargetKind::AnyPermanent,
        ..ObjectFilter::default()
    })
}

fn is_battlefield_permanent_matching(filter: &ObjectFilter) -> bool {
    *filter == *battlefield_permanent_matching()
}

impl BattlefieldPermanentFilter {
    /// Every permanent the selected players control, with no other predicate.
    pub fn controlled_by(controllers: RelativePlayerSet) -> Self {
        Self {
            controllers,
            any_of: None,
            exclude_source: false,
            matching: battlefield_permanent_matching(),
        }
    }

    /// The selected players' permanents matching `matching`.
    pub fn matching(controllers: RelativePlayerSet, matching: ObjectFilter) -> Self {
        Self {
            matching: Box::new(matching),
            ..Self::controlled_by(controllers)
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        self.matching.validate_characteristic_constraints()?;
        if !self.matching.is_permanent_only() || !self.matching.leaves_relations_to_wrapper() {
            return Err(
                "battlefield permanent filter matching must use kind AnyPermanent or Creature and \
                 leave controller, owner and object exclusions to the filter"
                    .into(),
            );
        }
        if let Some(branches) = &self.any_of {
            if branches.len() < 2 {
                return Err(
                    "battlefield permanent filter any_of requires at least two branches".into(),
                );
            }
            for branch in branches {
                branch.validate()?;
            }
        }
        Ok(())
    }

    /// True when membership depends on current keywords (layer 6).
    pub fn reads_keywords(&self) -> bool {
        self.matching.reads_keywords()
            || self
                .any_of
                .as_ref()
                .is_some_and(|branches| branches.iter().any(Self::reads_keywords))
    }

    /// True when membership depends on current power or toughness (layer 7).
    pub fn reads_power_or_toughness(&self) -> bool {
        self.matching.reads_power_or_toughness()
            || self
                .any_of
                .as_ref()
                .is_some_and(|branches| branches.iter().any(Self::reads_power_or_toughness))
    }

    /// The deepest CR 613.1 layer membership reads: control (layer 2) at least, since every
    /// filter selects by controller, and whatever `matching` or any branch reads.
    pub(crate) fn read_layer(&self) -> Option<super::CharacteristicLayer> {
        let branches = self
            .any_of
            .iter()
            .flatten()
            .map(Self::read_layer)
            .max()
            .flatten();
        [
            Some(super::CharacteristicLayer::Control),
            self.matching.read_layer(),
            branches,
        ]
        .into_iter()
        .max()
        .flatten()
    }
}

/// Event-time permanent characteristics retained in turn history. An unknown field is an error, so
/// a misspelled predicate cannot load as a broader filter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PermanentEventFilter {
    #[serde(default)]
    pub permanent_type: Option<PermanentTypeFilter>,
    #[serde(default)]
    pub required_subtypes: Vec<String>,
    /// Every listed supertype: "another legendary Elf you control enters" (Thranduil, the
    /// Elvenking), "a legendary creature you control enters" (Kellan Joins Up).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_supertypes: Vec<String>,
    /// Exclude the exact source object generation ("another").
    #[serde(default)]
    pub exclude_source: bool,
    /// Carrot Cake's self-sacrifice and source branches such as Slagstone Refinery.
    #[serde(default)]
    pub source_only: bool,
    /// Celebration excludes lands even when they have another permanent type.
    #[serde(default)]
    pub excluded_types: Vec<PermanentTypeFilter>,
    /// Any one subtype suffices (Rakish Crew and Vial Smasher's outlaws).
    #[serde(default)]
    pub any_subtypes: Vec<String>,
    /// Knightfisher and Slagstone Refinery distinguish cards from tokens.
    #[serde(default)]
    pub token: Option<bool>,
    #[serde(default)]
    pub owner: Option<super::CastTriggerPlayer>,
    /// The permanent had at least one counter of this kind at the event: immediately before it left
    /// for a departure (CR 603.10a). Meltstrider Eulogist reads +1/+1, The Scorpion God -1/-1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_counter: Option<super::CounterKind>,
    /// The permanent had a counter of any kind at the event (Village Pillagers). Mutually exclusive
    /// with `required_counter`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub requires_any_counter: bool,
    /// The permanent had every one of these keywords at the event: "a creature you control with
    /// menace attacks" (J. Jonah Jameson).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_keywords: Vec<super::Keyword>,
    /// The permanent had every one of these designations at the event: "suspected creatures you
    /// control attack" (Clandestine Meddler).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_designations: Vec<super::PermanentDesignation>,
    /// The permanent was this color at the event: "saddled by a blue creature" (Rideable Mantis).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_color: Option<super::Color>,
    /// The permanent's power was greater than its base power at the event: a counter or effect in
    /// layer 7c raised it (Kutzil, Malamet Exemplar). Base power is the value after layer 7b, so an
    /// effect that sets power and a characteristic-defining ability are part of it (CR 613.4).
    #[serde(default, skip_serializing_if = "is_false")]
    pub power_above_base: bool,
    /// The permanent's power at the event: "one or more creatures with power 4 or greater" (Bitter
    /// Work; Jolene, Plundering Pugilist). A noncreature has no power and never matches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<super::PowerComparison>,
    /// CR 607.2d: the event permanent must have the creature type chosen by this source's linked
    /// [`super::StaticAbilityDef::AsEntersChoose`] ability (Molten Echoes). The engine narrows the
    /// filter to the choice recorded at event time; with none it matches nothing. Only a printed
    /// `WheneverPermanentEntersBattlefield` trigger accepts it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_chosen_quality: Option<AbilityLinkId>,
    /// CR 702.122b: the source, as this incarnation, was tapped this turn to pay the event
    /// permanent's crew cost: "a Vehicle crewed by Balthier and Fran this turn".
    #[serde(default, skip_serializing_if = "is_false")]
    pub crewed_by_source_this_turn: bool,
    /// AND with the outer constraints; OR across branches, matching an object only once.
    #[serde(default)]
    pub any_of: Option<Vec<PermanentEventFilter>>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl PermanentEventFilter {
    /// Whether matching reads the permanent's counters.
    pub(crate) fn reads_counters(&self) -> bool {
        self.required_counter.is_some()
            || self.requires_any_counter
            || self.any_of.iter().flatten().any(Self::reads_counters)
    }

    fn reads_power(&self) -> bool {
        self.power_above_base
            || self.power.is_some()
            || self.any_of.iter().flatten().any(Self::reads_power)
    }

    /// Whether matching reads a fact recorded only for a permanent: its counters, its designations
    /// or its power, alone or against its base power.
    pub(crate) fn reads_permanent_status(&self) -> bool {
        self.reads_counters()
            || self.reads_power()
            || !self.required_designations.is_empty()
            || self
                .any_of
                .iter()
                .flatten()
                .any(Self::reads_permanent_status)
    }

    /// As [`Self::validate`], for a permanent projected as it enters: it has no designation yet,
    /// and its characteristics are known only through layer 5.
    pub(crate) fn validate_entering(&self) -> Result<(), String> {
        self.reject_entering_designations()?;
        if self.reads_power() {
            return Err("an entering permanent's power is not yet known".into());
        }
        self.validate()
    }

    pub(crate) fn reject_entering_designations(&self) -> Result<(), String> {
        if !self.required_designations.is_empty() {
            return Err("an entering permanent has no designation yet".into());
        }
        self.any_of
            .iter()
            .flatten()
            .try_for_each(Self::reject_entering_designations)
    }

    /// Whether matching reads keyword abilities, which a graveyard card's event fact doesn't record.
    pub(crate) fn reads_keywords(&self) -> bool {
        !self.required_keywords.is_empty() || self.any_of.iter().flatten().any(Self::reads_keywords)
    }

    /// Whether matching an event fact needs the source object generation or its linked choice.
    pub(crate) fn reads_source(&self) -> bool {
        self.exclude_source
            || self.source_only
            || self.source_chosen_quality.is_some()
            || self.crewed_by_source_this_turn
            || self
                .any_of
                .as_ref()
                .is_some_and(|branches| branches.iter().any(Self::reads_source))
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.has_linked_choice() {
            return Err("source_chosen_quality is only read by a printed enters trigger".into());
        }
        self.validate_linked()
    }

    fn has_linked_choice(&self) -> bool {
        self.source_chosen_quality.is_some()
            || self.any_of.iter().flatten().any(Self::has_linked_choice)
    }

    /// As [`Self::validate`], for a trigger whose source's linked choice the engine binds.
    pub(crate) fn validate_linked(&self) -> Result<(), String> {
        if self
            .required_subtypes
            .iter()
            .chain(&self.any_subtypes)
            .any(|subtype| subtype.trim().is_empty())
        {
            return Err("permanent event subtype cannot be empty".into());
        }
        if self
            .required_supertypes
            .iter()
            .any(|supertype| supertype.trim().is_empty())
            || super::targeting::has_duplicates(&self.required_supertypes)
        {
            return Err("permanent event supertypes must be nonempty and unique".into());
        }
        if self.source_only && self.exclude_source {
            return Err("permanent event cannot both require and exclude its source".into());
        }
        if self
            .permanent_type
            .is_some_and(|kind| self.excluded_types.contains(&kind))
        {
            return Err("permanent event cannot both require and exclude a type".into());
        }
        if super::targeting::has_duplicates(&self.required_keywords)
            || super::targeting::has_duplicates(&self.required_designations)
        {
            return Err("permanent event cannot repeat a keyword or designation".into());
        }
        if let Some(counter) = self.required_counter {
            counter.validate()?;
            if self.requires_any_counter {
                return Err(
                    "permanent event cannot combine any-counter and specific-counter requirements"
                        .into(),
                );
            }
        }
        if let Some(branches) = &self.any_of {
            if branches.is_empty() {
                return Err("permanent event alternatives cannot be empty".into());
            }
            for branch in branches {
                branch.validate_linked()?;
            }
        }
        Ok(())
    }
}

/// Stable object reference available while evaluating a stack-bound condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConditionObjectRef {
    Source,
    ChosenTarget {
        group_index: u32,
        target_index: u32,
    },
    /// The exact generation-bound object published by the immediately preceding resolution
    /// instruction. This is available only to an inline `Conditional` effect.
    PreviousEffectObject,
    /// Source-only name resolved against the declaring CardProgram's target-alias table.
    /// The Program compiler consumes this marker before producing executable instructions.
    TargetAlias(String),
    /// The exact battlefield incarnation the resolving triggered ability's event observed, such
    /// as the creature whose death triggered Avatar Destiny (CR 603.10a, 608.2h). Admitted only
    /// in the effect amounts of a trigger that supplies one
    /// ([`super::TriggerCondition::supplies_battlefield_event_object`]).
    TriggerObject,
    /// The object chosen or revealed for this spell's own "choose a creature you control or ..."
    /// cast cost (Monstrous Emergence, Close Encounter), read as it last existed if it has moved.
    CastCostObject,
    /// The object this Equipment or Aura is attached to (Glamdring, Foe-hammer: "X is equipped
    /// creature's power"). Read live, so it is admitted only as the amount of a static cost
    /// reduction. Resolving abilities would need last known information.
    AttachedObject,
}

/// Which battlefield creatures contribute to a [`CountExpression`] or creature-count condition.
/// The wrapper owns `controllers` and `exclude_source`; every descriptive predicate lives in the
/// shared [`ObjectFilter`] vocabulary in `matching`, which must use `kind: Creature`.
///
/// Counts evaluated as an effect resolves or a condition is checked may read derived keywords
/// (Winged Words) and power. A continuous effect may not depend on a same- or later-layer value
/// the engine does not dependency-order: static count scaling and layered-effect conditions are
/// checked per written layer at registry load ([`super::LayeredReads::validate_for`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattlefieldCreatureCountFilter {
    /// Whose controlled creatures are counted, relative to the resolving spell or ability.
    pub controllers: RelativePlayerSet,
    /// Exclude the resolving spell or ability's physical source object.
    #[serde(default)]
    pub exclude_source: bool,
    /// Shared descriptive predicate. Omitted means every creature.
    #[serde(
        default = "battlefield_creature_matching",
        skip_serializing_if = "is_battlefield_creature_matching"
    )]
    pub matching: Box<ObjectFilter>,
}

fn battlefield_creature_matching() -> Box<ObjectFilter> {
    Box::new(ObjectFilter::default_creature())
}

fn is_battlefield_creature_matching(filter: &ObjectFilter) -> bool {
    *filter == ObjectFilter::default_creature()
}

impl Default for BattlefieldCreatureCountFilter {
    fn default() -> Self {
        Self {
            controllers: RelativePlayerSet::Controller,
            exclude_source: false,
            matching: battlefield_creature_matching(),
        }
    }
}

impl BattlefieldCreatureCountFilter {
    pub(crate) fn validate(&self) -> Result<(), String> {
        self.matching.validate_characteristic_constraints()?;
        if !self
            .matching
            .all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
            || !self.matching.leaves_relations_to_wrapper()
        {
            return Err(
                "battlefield creature count matching must use kind: Creature and leave \
                 controller, owner and object exclusions to the filter"
                    .into(),
            );
        }
        Ok(())
    }

    /// True when membership depends on current keywords (layer 6).
    pub fn reads_keywords(&self) -> bool {
        self.matching.reads_keywords()
    }

    /// True when membership depends on current power or toughness (layer 7).
    pub fn reads_power_or_toughness(&self) -> bool {
        self.matching.reads_power_or_toughness()
    }

    /// The deepest CR 613.1 layer membership reads: at least types (layer 4), since only
    /// creatures count, and whatever `matching` reads beyond that.
    pub(crate) fn read_layer(&self) -> Option<super::CharacteristicLayer> {
        self.matching
            .read_layer()
            .max(Some(super::CharacteristicLayer::Type))
    }
}

#[cfg(test)]
mod hand_size_selector_tests {
    use super::*;

    #[test]
    fn cards_in_hand_condition_rejects_a_multi_player_selector() {
        let condition = GameCondition::Quantity {
            count: CountExpression::CardsInHand {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
            },
            min: Some(5),
            max: None,
        };

        assert_eq!(
            condition.validate().unwrap_err(),
            "CardsInHand requires a single player selector"
        );
    }

    #[test]
    fn a_condition_checked_before_binding_reads_only_its_source_and_public_state() {
        let bounded = |count: &str| -> GameCondition {
            ron::from_str(&format!("Quantity(count: {count}, min: Some(3))")).expect(count)
        };
        let affine = |count: &str| {
            bounded(&format!(
                "Affine(terms: [(coefficient: 1, quantity: {count})])"
            ))
        };
        for (count, expected) in [
            ("CardsInHand(players: AffectedPlayer)", "event's player"),
            (
                "CardsInHand(players: ChosenTarget(group_index: 0, target_index: 0))",
                "target player",
            ),
            (
                "ChosenTargetPower(group_index: 0, target_index: 0)",
                "only its source object",
            ),
        ] {
            for condition in [bounded(count), affine(count)] {
                let error = condition.validate_unbound().expect_err(count);
                assert!(error.contains(expected), "{count}: {error}");
            }
        }
        // An activation restriction is one such condition: the ability itself rejects it.
        let ability = |count: &str| -> ActivatedAbilityDef {
            let mut ability: ActivatedAbilityDef = ron::from_str(
                "(ability_id: \"draw\", presentation: OracleLines([1]), costs: [Mana(\"{2}\")], \
                 effect: [Draw(count: 1)])",
            )
            .expect("ability");
            ability.conditions = vec![affine(count)];
            ability
        };
        assert_eq!(ability("SourcePower").validate_shape(), Ok(()));
        assert!(ability("CardsInHand(players: AffectedPlayer)")
            .validate_shape()
            .is_err());
        for count in ["SourcePower", "GraveyardCards(owners: Controller)"] {
            assert_eq!(affine(count).validate_unbound(), Ok(()), "{count}");
        }
    }

    #[test]
    fn cards_in_hand_condition_accepts_the_affected_player() {
        let condition = GameCondition::Quantity {
            count: CountExpression::CardsInHand {
                players: ConditionPlayerSet::AffectedPlayer,
            },
            min: Some(5),
            max: None,
        };

        assert!(condition.validate().is_ok());
    }
}

#[cfg(test)]
mod observed_object_aggregate_tests {
    use super::*;

    fn other_mountains(aggregate: CohortAggregate) -> CountExpression {
        CountExpression::Cohort {
            cohort: super::super::Cohort::BattlefieldExcept {
                filter: BattlefieldPermanentFilter {
                    any_of: None,
                    controllers: RelativePlayerSet::Controller,
                    exclude_source: false,
                    matching: Box::new(crate::primitives::ObjectFilter {
                        kind: crate::primitives::TargetKind::AnyPermanent,
                        permanent_types: vec![crate::primitives::PermanentTypeFilter::Land],
                        required_subtypes: vec!["Mountain".into()],
                        ..crate::primitives::ObjectFilter::default()
                    }),
                },
                except: super::super::CohortExcludedObject::ObservedObject,
            },
            aggregate,
        }
    }

    fn at_least_five(count: CountExpression) -> GameCondition {
        GameCondition::Quantity {
            count,
            min: Some(5),
            max: None,
        }
    }

    #[test]
    fn observed_object_exclusion_is_count_only_and_requires_trigger_context() {
        let condition = at_least_five(other_mountains(CohortAggregate::Count));
        assert!(condition.requires_observed_object_context());
        assert!(condition.validate_trigger_condition().is_ok());
        for error in [
            condition.validate_live(),
            condition.validate_cast_condition(),
        ] {
            assert!(error.unwrap_err().contains("supplying trigger"));
        }
        let nested = GameCondition::AnyOf(vec![
            condition.clone(),
            GameCondition::ControllerLibraryEmpty,
        ]);
        assert!(nested.requires_observed_object_context());

        assert!(
            at_least_five(other_mountains(CohortAggregate::DistinctNames))
                .validate()
                .unwrap_err()
                .contains("DistinctNames over a battlefield cohort except one object")
        );
    }

    #[test]
    fn observed_object_counts_are_not_amounts_or_static_counts() {
        let count = other_mountains(CohortAggregate::Count);
        assert!(Amount::Count(count.clone())
            .validate()
            .unwrap_err()
            .contains("intervening-if"));
        assert!(count
            .validate_static_count(super::super::StaticReadConsumer::LayeredEffectCondition {
                writes: super::super::CharacteristicLayer::Type,
            })
            .is_err());
    }

    #[test]
    fn observed_object_count_round_trips_through_the_canonical_cohort_spelling() {
        let condition = at_least_five(other_mountains(CohortAggregate::Count));
        let text = ron::to_string(&condition).expect("serialize");
        assert!(text.contains("Cohort(cohort:BattlefieldExcept("), "{text}");
        assert_eq!(
            ron::from_str::<GameCondition>(&text).expect("deserialize"),
            condition
        );
    }

    #[test]
    fn observed_name_condition_requires_event_context() {
        let condition = GameCondition::ObservedObjectNameIsUnique;
        assert!(condition.validate_trigger_condition().is_ok());
        assert!(condition
            .validate_live()
            .unwrap_err()
            .contains("supplying trigger"));
    }
}

#[cfg(test)]
mod for_players_tests {
    use super::*;

    #[test]
    fn for_players_parses_each_per_player_predicate() {
        for (authored, predicate) in [
            ("HasEnduringStory", PlayerPredicate::HasEnduringStory),
            ("HasMaxSpeed", PlayerPredicate::HasMaxSpeed),
            ("LacksMaxSpeed", PlayerPredicate::LacksMaxSpeed),
            ("AttackedThisTurn", PlayerPredicate::AttackedThisTurn),
            (
                "PermanentLeftBattlefieldThisTurn",
                PlayerPredicate::PermanentLeftBattlefieldThisTurn,
            ),
            (
                "LifeChangedThisTurn(change: Loss)",
                PlayerPredicate::LifeChangedThisTurn {
                    change: LifeChangeKind::Loss,
                },
            ),
            (
                "HasMoreThanController(metric: LandCount)",
                PlayerPredicate::HasMoreThanController {
                    metric: PlayerComparisonMetric::LandCount,
                },
            ),
            (
                "HasFewerThanController(metric: CreatureCount)",
                PlayerPredicate::HasFewerThanController {
                    metric: PlayerComparisonMetric::CreatureCount,
                },
            ),
            (
                "HasMost(metric: LandCount)",
                PlayerPredicate::HasMost {
                    metric: PlayerComparisonMetric::LandCount,
                },
            ),
            (
                "HasFewest(metric: LifeTotal)",
                PlayerPredicate::HasFewest {
                    metric: PlayerComparisonMetric::LifeTotal,
                },
            ),
        ] {
            let condition: GameCondition = ron::from_str(&format!(
                "ForPlayers(players: Relative(Opponents), quantifier: All, predicate: {authored})"
            ))
            .unwrap_or_else(|error| panic!("{authored}: {error}"));
            assert_eq!(
                condition,
                GameCondition::ForPlayers {
                    players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
                    quantifier: PlayerQuantifier::All,
                    predicate,
                }
            );
            assert!(condition.validate_live().is_ok());
        }
    }

    #[test]
    fn for_players_quantifier_is_required() {
        assert!(ron::from_str::<GameCondition>(
            "ForPlayers(players: Relative(Controller), predicate: AttackedThisTurn)"
        )
        .is_err());
    }

    #[test]
    fn for_players_affected_player_requires_trigger_context() {
        let condition = GameCondition::ForPlayers {
            players: ConditionPlayerSet::AffectedPlayer,
            quantifier: PlayerQuantifier::Any,
            predicate: PlayerPredicate::LifeChangedThisTurn {
                change: LifeChangeKind::Loss,
            },
        };
        assert!(condition.requires_affected_player_context());
    }
}
