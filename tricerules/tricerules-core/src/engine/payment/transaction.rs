//! Atomic non-mana and mana debit plans shared by casting, activation, and resolution.

use super::super::events::object_display_name;
use super::super::resolution::{permanent_moved_event, sacrifice_permanents};
use super::super::*;
use super::components::{
    AbilityCosts, ObjectPaymentComponent, ObjectPaymentDemand, PermanentPaymentFilter,
    PlannedObjectPayment,
};
#[cfg(test)]
use super::mana::plan_mana_payment_with_restricted_reduction;
use super::mana::{
    commit_mana_payment, mana_payment_still_valid, plan_mana_payment_with_permission,
    ManaPaymentPlan,
};
use super::ActivatedManaReduction;
#[derive(Debug, Clone)]
pub(in crate::engine) struct SacrificeSnapshot {
    pub(in crate::engine) source: TriggerSourceSnapshot,
    pub(in crate::engine) was_creature: bool,
    pub(in crate::engine) died: bool,
}

fn reject_cost_objects(selection: &rv1::CastCostGroupSelection) -> Result<(), EngineError> {
    if selection.selected_object.is_some()
        || selection.battlefield_objects.is_some()
        || selection.graveyard_objects.is_some()
        || selection.exile_object.is_some()
    {
        return Err(EngineError::Illegal(
            "this cast cost option cannot select an object",
        ));
    }
    Ok(())
}

fn payment_sacrifice_events(snapshots: Vec<SacrificeSnapshot>) -> impl Iterator<Item = GameEvent> {
    snapshots.into_iter().flat_map(|snapshot| {
        let player = snapshot.source.controller;
        sacrifice_events(
            snapshot.source,
            snapshot.was_creature,
            player,
            snapshot.died,
        )
    })
}

#[derive(Clone)]
pub(super) enum CostDebit {
    Objects(PlannedObjectPayment),
    Waterbend,
    RemoveCounters {
        object: rv1::CostObjectRef,
        kind: CounterKind,
        count: u32,
        payment_source: CounterDebitSource,
    },
    Blight {
        object: rv1::CostObjectRef,
        count: u32,
    },
    Loyalty {
        object_id: ObjectId,
        generation: u64,
        delta: i32,
    },
    Tap {
        object_id: ObjectId,
        generation: u64,
    },
    /// One authored multi-permanent tap component, distinct from a separate source {T} cost.
    TapGroup {
        objects: Vec<(ObjectId, u64)>,
        demand: Option<ObjectPaymentDemand>,
        cast_cost_kind: Option<ObjectCastCostKind>,
    },
    /// CR 107.6 `{Q}` (the source alone) or one announced untap cohort. Members untap
    /// simultaneously through the shared CR 122.1d / 614.1a untap-replacement boundary, so a
    /// stun counter replaces the untap while the cost is still paid.
    UntapGroup {
        objects: Vec<(ObjectId, u64)>,
    },
    Mana(ManaPaymentPlan),
    Life {
        amount: u32,
    },
    Discard {
        object_id: ObjectId,
        generation: u64,
        owner: PlayerId,
    },
    PutHandCardOnLibraryBottom {
        object_id: ObjectId,
        generation: u64,
        owner: PlayerId,
        destination: Zone,
    },
    Exile {
        object_id: ObjectId,
        generation: u64,
        owner: PlayerId,
        source_zone: AbilitySourceZone,
    },
    /// All objects selected for one exile instruction leave simultaneously. `component` is the
    /// requirement they were selected for, checked again before the commit.
    ExileGroup {
        objects: Vec<(rv1::CostObjectRef, PlayerId)>,
        component: Box<ObjectPaymentComponent>,
    },
    /// One authored sacrifice instruction, including singleton costs.
    SacrificeGroup {
        objects: Vec<(SacrificeSnapshot, PlayerId)>,
    },
    ReturnUnblockedAttacker {
        object: rv1::CostObjectRef,
        owner: PlayerId,
        assignment: CombatAttackAssignment,
    },
    ReturnTappedCreature {
        object: rv1::CostObjectRef,
        owner: PlayerId,
    },
    /// One permanent returned to its owner's hand or exiled as an announced cast cost.
    MovePermanent {
        object: rv1::CostObjectRef,
        owner: PlayerId,
        destination: Zone,
    },
    /// A beheld hand card exiled as part of the same cost.
    ExileHandCard {
        object_id: ObjectId,
        generation: u64,
        owner: PlayerId,
    },
    ObserveExile {
        object_id: ObjectId,
        generation: u64,
        owner: PlayerId,
    },
    ObserveHand {
        object_id: ObjectId,
        generation: u64,
        owner: PlayerId,
    },
    ObservePermanent {
        object_id: ObjectId,
        generation: u64,
        controller: PlayerId,
    },
}

#[derive(Clone)]
pub(super) enum CounterDebitSource {
    Source,
    SelectedPermanent {
        ability_source: rv1::CostObjectRef,
        filter: Box<ObjectFilter>,
    },
    AggregatePermanent {
        ability_source: rv1::CostObjectRef,
        filter: Box<ObjectFilter>,
    },
}

#[derive(Clone, Copy)]
pub(in crate::engine) struct TrustedAggregateCounterCosts {
    player: PlayerId,
    source: rv1::CostObjectRef,
}

impl TrustedAggregateCounterCosts {
    /// Constructed only after Begin validates the supported aggregate activation shape and its
    /// captured source receipt. This value is private to the engine path; client selections alone
    /// cannot authorize aggregate counter debits.
    pub(in crate::engine) fn accepted_begin(player: PlayerId, source: rv1::CostObjectRef) -> Self {
        Self { player, source }
    }

    #[cfg(test)]
    fn test_accepted_announcement(player: PlayerId, source: rv1::CostObjectRef) -> Self {
        Self::accepted_begin(player, source)
    }
}

#[derive(Clone)]
pub(in crate::engine) struct CostPaymentReceipt {
    pub(in crate::engine) blight_receipts: Vec<crate::state::BlightReceipt>,
    pub(in crate::engine) move_events: Vec<rv1::RuledEvent>,
    pub(in crate::engine) trigger_events: Vec<GameEvent>,
    pub(in crate::engine) sacrificed: Vec<SacrificeSnapshot>,
    pub(in crate::engine) paid_card_costs: Vec<PaidCardCost>,
    pub(in crate::engine) life_paid: u32,
    /// Count of symbols paid with life, not life points.
    pub(in crate::engine) phyrexian_symbols_paid_with_life: u32,
    pub(in crate::engine) mana_spent: u64,
    pub(in crate::engine) mana_colors_spent: crate::state::ManaColorsSpent,
    pub(in crate::engine) expend_triggers: Vec<crate::engine::triggers::CollectedTrigger>,
    pub(in crate::engine) restricted_mana_spent: Vec<(u32, ManaAmount)>,
    /// CR 107.4h: mana from snow sources spent on this payment ("{S} spent to pay a cost").
    pub(in crate::engine) snow_mana_spent: u64,
    pub(in crate::engine) cast_cost_receipts: Vec<CastCostReceipt>,
    pub(in crate::engine) returned_attacker_assignment: Option<CombatAttackAssignment>,
    pub(in crate::engine) sneak_returned_name: Option<String>,
    pub(in crate::engine) counter_replacement_logs: Vec<String>,
    /// Each multi-permanent tap component, in debit order, as the objects it actually tapped.
    /// A keyword ability's single tap cost names the creatures that saddled or crewed its
    /// source (CR 702.171c, 702.122b).
    pub(in crate::engine) tapped_groups: Vec<Vec<(ObjectId, u64)>>,
}

#[derive(Clone)]
pub(in crate::engine) enum PaidCardCost {
    Discard {
        object_id: ObjectId,
        card_name: String,
        result: CardResultEntry,
    },
    Exile {
        object_id: ObjectId,
        card_name: String,
        result: CardResultEntry,
    },
    PutOnLibraryBottom {
        object_id: ObjectId,
        destination: Zone,
        result: CardResultEntry,
    },
    Sacrifice {
        object_id: ObjectId,
        card_name: String,
        result: CardResultEntry,
    },
    Tap {
        object_id: ObjectId,
        card_name: String,
        result: CardResultEntry,
    },
}

impl PaidCardCost {
    fn object_id(&self) -> ObjectId {
        match self {
            Self::Discard { object_id, .. }
            | Self::Exile { object_id, .. }
            | Self::PutOnLibraryBottom { object_id, .. }
            | Self::Sacrifice { object_id, .. }
            | Self::Tap { object_id, .. } => *object_id,
        }
    }

    pub(in crate::engine) fn log_phrase(&self) -> String {
        match self {
            Self::Discard { card_name, .. } => format!("discarding {card_name}"),
            Self::Exile { card_name, .. } => format!("exiling {card_name}"),
            Self::PutOnLibraryBottom {
                destination: Zone::Library,
                ..
            } => "putting a card on the bottom of their library".into(),
            Self::PutOnLibraryBottom {
                destination: Zone::Command,
                ..
            } => "putting their commander into the command zone".into(),
            Self::PutOnLibraryBottom { .. } => "putting a hand card in another zone".into(),
            Self::Sacrifice { card_name, .. } => format!("sacrificing {card_name}"),
            Self::Tap { card_name, .. } => format!("tapping {card_name}"),
        }
    }

    pub(in crate::engine) fn result(&self) -> &CardResultEntry {
        match self {
            Self::Discard { result, .. }
            | Self::Exile { result, .. }
            | Self::PutOnLibraryBottom { result, .. }
            | Self::Sacrifice { result, .. }
            | Self::Tap { result, .. } => result,
        }
    }
}

pub(in crate::engine) fn card_result_entry(
    state: &GameState,
    registry: &'static CardRegistry,
    action: CardResultAction,
    affected_player: PlayerId,
    object_id: ObjectId,
) -> CardResultEntry {
    let matched_card_types = state
        .objects
        .get(&object_id)
        .and_then(|object| registry.get(&object.card_id))
        .map(|definition| {
            CardTypeFilter::ALL
                .into_iter()
                .filter(|filter| definition.matches_card_type_outside_stack(*filter))
                .collect()
        })
        .unwrap_or_default();
    CardResultEntry {
        action,
        affected_player,
        object_id,
        zone_change_generation: state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
        matched_card_types,
        designations: state.designations_of(object_id),
        provenance: crate::state::CardResultProvenance::ActionFacts,
    }
}

/// Record one canonical committed movement with both its exact input incarnation and the
/// actual post-commit zone/generation/visibility. The requested destination is never evidence.
pub(in crate::engine) fn committed_card_result_entry(
    state: &GameState,
    registry: &'static CardRegistry,
    action: CardResultAction,
    affected_player: PlayerId,
    object_id: ObjectId,
    input_zone: crate::state::Zone,
    input_generation: u64,
) -> Result<CardResultEntry, EngineError> {
    let object = state
        .objects
        .get(&object_id)
        .ok_or(EngineError::ProgramInvariant(
            "committed card movement has no live output object",
        ))?;
    let mut entry = card_result_entry(state, registry, action, affected_player, object_id);
    let output_visibility = if object.face_down
        || matches!(
            object.zone,
            crate::state::Zone::Hand | crate::state::Zone::Library
        ) {
        crate::state::CardResultOutputVisibility::UnknownHidden
    } else {
        crate::state::CardResultOutputVisibility::FaceUpPublic
    };
    let outside_stack_mana_value = (output_visibility
        == crate::state::CardResultOutputVisibility::FaceUpPublic)
        .then(|| {
            registry
                .get(&object.card_id)
                .map(|definition| definition.mana_value_outside_stack())
        })
        .flatten();
    entry.provenance = crate::state::CardResultProvenance::CommittedMovement {
        input_zone,
        input_generation,
        owner: object.owner,
        actual_output_zone: object.zone,
        output_visibility,
        outside_stack_mana_value,
    };
    Ok(entry)
}

/// Casting, activation, resolution, and turn-based attack costs share debits; only casting
/// expends mana through a stack-object cost receipt.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CostPurpose {
    Spell,
    Ability,
    Resolution,
    Attack,
}

#[derive(Clone)]
pub(in crate::engine) struct CostTransactionPlan {
    pub(super) purpose: CostPurpose,
    pub(super) player: PlayerId,
    pub(super) player_idx: usize,
    pub(super) debits: Vec<CostDebit>,
    pub(super) cast_cost_receipts: Vec<CastCostReceipt>,
}

/// Result of validating all other debits before considering a live mana permission.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::engine) enum CostPermissionStatus {
    Available,
    MissingManaPermission,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::engine) struct CounterPlacementCost {
    pub(in crate::engine) debit_index: usize,
    pub(in crate::engine) object_id: ObjectId,
    pub(in crate::engine) generation: u64,
    pub(in crate::engine) kind: CounterKind,
    pub(in crate::engine) count: u32,
}

impl CostTransactionPlan {
    pub(in crate::engine) fn player(&self) -> PlayerId {
        self.player
    }

    pub(in crate::engine) fn counter_placement_costs(&self) -> Vec<CounterPlacementCost> {
        self.debits
            .iter()
            .enumerate()
            .filter_map(|(debit_index, debit)| match debit {
                CostDebit::Loyalty {
                    object_id,
                    generation,
                    delta,
                } if *delta > 0 => Some(CounterPlacementCost {
                    debit_index,
                    object_id: *object_id,
                    generation: *generation,
                    kind: CounterKind::Loyalty,
                    count: *delta as u32,
                }),
                CostDebit::Blight { object, count } => Some(CounterPlacementCost {
                    debit_index,
                    object_id: object.object_id,
                    generation: object.zone_change_generation,
                    kind: CounterKind::MinusOneMinusOne,
                    count: *count,
                }),
                _ => None,
            })
            .collect()
    }

    /// Exact mana inputs consumed by an activation cost, separated by unrestricted color and
    /// restricted group so attack-payment receipts can retain CR 733.1 source lineage.
    pub(in crate::engine) fn mana_source_spend(
        &self,
    ) -> (
        tricerules_card_model::ManaAmount,
        Vec<(u32, tricerules_card_model::ManaAmount)>,
    ) {
        self.debits
            .iter()
            .find_map(|debit| match debit {
                CostDebit::Mana(payment) => {
                    Some((payment.unrestricted_spent(), payment.restricted_spent()))
                }
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Read the exact validated mana debit before commit. Join Forces must check its aggregate
    /// draw count before changing any mana pools.
    pub(in crate::engine) fn mana_spent(&self) -> Option<u64> {
        self.debits.iter().find_map(|debit| match debit {
            CostDebit::Mana(payment) => Some(payment.mana_spent()),
            _ => None,
        })
    }

    /// Rebind exact mana debits for a retained mana-ability receipt after an earlier activation
    /// is removed from the attack transaction. Object, counter, and life selections remain bound
    /// to their original identities and are revalidated by `commit_cost_transaction`.
    pub(in crate::engine) fn rebase_for_attack_receipt(
        &self,
        state: &GameState,
    ) -> Result<Self, EngineError> {
        let mut rebased = self.clone();
        for debit in &mut rebased.debits {
            if let CostDebit::Mana(payment) = debit {
                *payment = payment.rebase_for_attack_receipt(state, rebased.player_idx)?;
            }
        }
        Ok(rebased)
    }

    pub(in crate::engine) fn remap_restricted_groups(&mut self, remap: &HashMap<u32, u32>) {
        for debit in &mut self.debits {
            if let CostDebit::Mana(payment) = debit {
                payment.remap_restricted_groups(remap);
            }
        }
    }
}

#[derive(Clone)]
pub(in crate::engine) struct PreparedPaymentCosts {
    pub waterbend_limit: Option<u32>,
    pub transaction: CostTransactionPlan,
    pub mana: ManaCost,
    pub x_value: u32,
    /// Fixed-type mana outside the indexed pips: generic cost increases and folded repeated
    /// fees such as Multikicker's.
    pub extra_mana: FixedMana,
    /// CR 601.2f / 118.7: taken off `mana` and `extra_mana` together.
    pub reduction: FixedMana,
    pub flex_payments: Vec<rv1::FlexPipPayment>,
    pub restricted_mana: Vec<rv1::ManaSpendSelection>,
    pub eligible_restricted_mana: Vec<u32>,
    /// CR 118.14: how this one cost lets its mana be spent, granted by the permission the spell is
    /// cast with and locked with the cost. A live permission for every payment adds to it.
    pub mana_permission: ManaSpendPermission,
    /// CR 609.4b: what static abilities about this exact spell allow (Vizier of the Menagerie).
    /// Unlike `mana_permission` it isn't locked: preview and payment read it again.
    pub spell_permission: ManaSpendPermission,
}

impl PreparedPaymentCosts {
    /// Every as-though permission for this payment: the live one and the cost's own.
    pub(in crate::engine) fn combined_permission(
        &self,
        live: ManaSpendPermission,
    ) -> ManaSpendPermission {
        live.max(self.own_permission())
    }

    fn own_permission(&self) -> ManaSpendPermission {
        self.mana_permission.max(self.spell_permission)
    }

    /// Determine whether the exact proposed debit (including selected nonmana contributions)
    /// could satisfy the locked cost without a live as-though permission. This records dependency,
    /// not a grant or a source, so a different live Lattice may still support a parked payment.
    fn record_permission_dependency(
        &self,
        plan: &mut ManaPaymentPlan,
        selection: Option<&rv1::PaymentSelection>,
    ) -> Result<(), EngineError> {
        let actual = plan.unrestricted_spent();
        let mut mana = [actual.w, actual.u, actual.b, actual.r, actual.g, actual.c];
        let snow = plan.snow_spent_by_type();
        for (_, amount) in plan.restricted_spent() {
            for (slot, count) in [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
                .into_iter()
                .enumerate()
            {
                mana[slot] = mana[slot]
                    .checked_add(count)
                    .ok_or(EngineError::Illegal("payment overflow"))?;
            }
        }
        let mut creatures = Vec::new();
        if let Some(selection) = selection {
            for contribution in &selection.convoke {
                let slot = match contribution.kind {
                    1..=5 => contribution.kind as usize - 1,
                    6 => 6,
                    _ => return Err(EngineError::Illegal("invalid Convoke contribution")),
                };
                creatures.push(slot);
            }
            creatures.extend(std::iter::repeat_n(6, selection.waterbend.len()));
        }
        let demands = super::demand::normalize(
            &self.mana,
            self.x_value,
            self.extra_mana,
            self.reduction,
            &self.flex_payments,
        )?;
        let payable = |permission| {
            demands.iter().any(|demand| {
                demand.life == plan.life_cost
                    && demand
                        .pay_with_permission(&creatures, mana, snow, permission)
                        .is_some_and(|remaining| remaining.complete())
            })
        };
        plan.required_permission = [self.own_permission(), ManaSpendPermission::AnyColor]
            .into_iter()
            .find(|permission| payable(*permission))
            .unwrap_or(ManaSpendPermission::AnyType);
        if plan.required_permission <= self.own_permission() {
            plan.required_permission = ManaSpendPermission::None;
        }
        Ok(())
    }

    pub(in crate::engine) fn total_cost_label(&self) -> Result<String, EngineError> {
        Ok(super::demand::normalize(
            &self.mana,
            self.x_value,
            self.extra_mana,
            self.reduction,
            &self.flex_payments,
        )?
        .iter()
        .map(super::demand::Demand::label)
        .collect::<Vec<_>>()
        .join(" or "))
    }

    /// Attach a separately announced nonmana cost while retaining the mana cost locked earlier.
    /// Staged activations use this for a choice that becomes payable only after mana abilities
    /// have resolved.
    pub(in crate::engine) fn append_non_mana_costs(
        &mut self,
        mut additional: PreparedPaymentCosts,
    ) -> Result<(), EngineError> {
        if self.transaction.purpose != additional.transaction.purpose
            || self.transaction.player != additional.transaction.player
            || self.transaction.player_idx != additional.transaction.player_idx
            || !additional.mana.pips.is_empty()
            || !additional.extra_mana.is_empty()
            || !additional.reduction.is_empty()
        {
            return Err(EngineError::Illegal(
                "cannot merge an unrelated staged cost transaction",
            ));
        }
        self.transaction
            .debits
            .append(&mut additional.transaction.debits);
        self.transaction
            .cast_cost_receipts
            .append(&mut additional.transaction.cast_cost_receipts);
        Ok(())
    }

    pub fn can_convoke(&self, oid: ObjectId) -> bool {
        !self.transaction.debits.iter().any(|d| match d {
            CostDebit::Tap { object_id, .. } => *object_id == oid,
            CostDebit::TapGroup { objects, .. } => objects.iter().any(|(id, _)| *id == oid),
            CostDebit::Objects(payment) => {
                matches!(payment.component, ObjectPaymentComponent::Tap { .. })
                    && payment.objects.iter().any(|object| object.object_id == oid)
            }
            _ => false,
        })
    }

    #[cfg(test)]
    pub fn finish_explicit(
        self,
        state: &GameState,
        selection: &rv1::PaymentSelection,
        life: u32,
    ) -> Result<CostTransactionPlan, EngineError> {
        self.finish_explicit_with_permission(state, selection, life, ManaSpendPermission::None)
    }

    pub fn finish_explicit_with_permission(
        mut self,
        state: &GameState,
        selection: &rv1::PaymentSelection,
        life: u32,
        live: ManaSpendPermission,
    ) -> Result<CostTransactionPlan, EngineError> {
        let phyrexian_symbols_paid_with_life =
            super::demand::validated_phyrexian_choices(&self.mana, &self.flex_payments)?
                .into_iter()
                .flatten()
                .filter(|choice| *choice == super::demand::PhyrexianPayment::Life)
                .count() as u32;
        let mut mana = super::mana::plan_exact_mana_payment(
            state,
            self.transaction.player_idx,
            super::convoke::mana_counts(selection.mana.as_ref()),
            &self.restricted_mana,
            &self.eligible_restricted_mana,
            life,
            super::convoke::explicit_snow_assignment(
                &state.players[self.transaction.player_idx].mana_pool,
                &self,
                selection,
                live,
            )?,
        )?;
        mana.phyrexian_symbols_paid_with_life = phyrexian_symbols_paid_with_life;
        if !self.combined_permission(live).is_none() {
            self.record_permission_dependency(&mut mana, Some(selection))?;
        }
        let taps = selection
            .convoke
            .iter()
            .filter_map(|c| c.object.as_ref())
            .chain(selection.waterbend.iter())
            .map(|c| (c.object_id, c.zone_change_generation))
            .collect::<Vec<_>>();
        // CR 601.2h permits tapping for Convoke before sacrificing the same creature as another
        // cost. A second tap is forbidden by can_convoke; sacrifice is deliberately not excluded.
        if !taps.is_empty() {
            self.transaction.debits.insert(
                0,
                CostDebit::TapGroup {
                    objects: taps,
                    demand: None,
                    cast_cost_kind: None,
                },
            );
        }
        self.transaction.debits.insert(0, CostDebit::Mana(mana));
        Ok(self.transaction)
    }

    #[cfg(test)]
    pub fn finish(self, state: &GameState) -> Result<CostTransactionPlan, EngineError> {
        self.finish_with_permission(state, ManaSpendPermission::None)
    }

    pub fn finish_with_permission(
        mut self,
        state: &GameState,
        live: ManaSpendPermission,
    ) -> Result<CostTransactionPlan, EngineError> {
        let permission = self.combined_permission(live);
        let mut mana = plan_mana_payment_with_permission(
            state,
            self.transaction.player_idx,
            &self.mana,
            self.x_value,
            self.extra_mana,
            self.reduction,
            &self.flex_payments,
            &self.restricted_mana,
            &self.eligible_restricted_mana,
            permission,
        )?;
        if !permission.is_none() {
            self.record_permission_dependency(&mut mana, None)?;
        }
        self.transaction.debits.insert(0, CostDebit::Mana(mana));
        Ok(self.transaction)
    }
}

impl GameEngine {
    /// Read-only counterpart of the accepted aggregate announcement. No plan escapes the
    /// availability query; normal Begin still captures its own authorization and receipts.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::engine) fn prepare_availability_ability_costs(
        &self,
        player: PlayerId,
        idx: usize,
        source: ObjectId,
        effective: &EffectiveActivatedAbility,
        flex: &[rv1::FlexPipPayment],
        selections: &[rv1::CostSelection],
        x: u32,
        extra: u32,
        reduction: ActivatedManaReduction,
    ) -> Result<PreparedPaymentCosts, EngineError> {
        let ability = &effective.definition;
        let aggregate = ability
            .costs
            .iter()
            .any(|cost| matches!(cost, AbilityCost::RemoveCountersFromPermanents { .. }));
        let context = if aggregate {
            if self.controller_of(source) != Some(player)
                || !self.ability_activatable(source, effective.slot as usize, ability)
                || !self.supports_accepted_aggregate_counter_shape(
                    source,
                    effective.slot as usize,
                    ability,
                )
            {
                return Err(EngineError::Illegal("aggregate activation is unavailable"));
            }
            Some(TrustedAggregateCounterCosts {
                player,
                source: self.payment_object_ref(source),
            })
        } else {
            None
        };
        self.prepare_ability_costs_internal(
            player,
            idx,
            source,
            ability.into(),
            flex,
            selections,
            &[],
            x,
            extra,
            reduction,
            context,
        )
    }

    /// CR 603.6a: a permanent sacrificed to pay an activation cost still dies, so leaves-the-
    /// battlefield abilities (Blood Artist, Bottle Gnomes' own controller triggers) see it. The
    /// triggers go on the stack *above* the ability whose cost they paid, so this runs after the
    /// ability has been pushed.
    pub(in crate::engine) fn collect_committed_cost_triggers(
        &mut self,
        mut events: Vec<GameEvent>,
        snapshots: Vec<SacrificeSnapshot>,
        out: &mut Vec<rv1::RuledEvent>,
    ) -> Vec<super::triggers::CollectedTrigger> {
        events.extend(payment_sacrifice_events(snapshots));
        events.extend(self.gain_pending_replacement_life(out));
        self.record_committed_events(&events);
        self.collect_event_triggers(&events)
    }

    /// Record cost events while reapplying a retained attack mana receipt. Its trigger matches are
    /// already captured at the original event boundary and must not be rediscovered on the new
    /// board state.
    pub(in crate::engine) fn record_committed_cost_events(
        &mut self,
        mut events: Vec<GameEvent>,
        snapshots: Vec<SacrificeSnapshot>,
        out: &mut Vec<rv1::RuledEvent>,
    ) {
        events.extend(payment_sacrifice_events(snapshots));
        events.extend(self.gain_pending_replacement_life(out));
        self.record_committed_events(&events);
    }

    /// Resolution already owns its stack item. Preserve its semantic-before-zone event order
    /// and full observer dispatch, including delayed death/departure triggers and LKI caches.
    pub(in crate::engine) fn fire_resolution_cost_triggers(
        &mut self,
        events: Vec<GameEvent>,
        snapshots: Vec<SacrificeSnapshot>,
        out: &mut Vec<rv1::RuledEvent>,
    ) {
        let events = payment_sacrifice_events(snapshots)
            .chain(events)
            .collect::<Vec<_>>();
        self.fire_triggers(&events, out);
    }

    pub(in crate::engine) fn plan_resolution_object_costs(
        &self,
        player: PlayerId,
        source: rv1::CostObjectRef,
        cost: &ResolutionCost,
        selected: &[rv1::CostObjectRef],
    ) -> Result<CostTransactionPlan, EngineError> {
        let player_idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        let component = ObjectPaymentComponent::resolution(source, cost).ok_or(
            EngineError::Illegal("resolution cost has no object payment"),
        )?;
        Ok(CostTransactionPlan {
            purpose: CostPurpose::Resolution,
            player,
            player_idx,
            debits: vec![self.plan_object_payment(player, component, selected)?],
            cast_cost_receipts: vec![],
        })
    }

    /// Plan the shared hand-card bottom cost with the exact Commander replacement destination
    /// already chosen by its owner. The pending resolution stores only object/generation and
    /// branch context; this transaction plan and its receipt are created after the final choice.
    pub(in crate::engine) fn plan_resolution_hand_bottom_cost(
        &self,
        player: PlayerId,
        selected: rv1::CostObjectRef,
        destination: Zone,
    ) -> Result<CostTransactionPlan, EngineError> {
        if !matches!(destination, Zone::Library | Zone::Command) {
            return Err(EngineError::Illegal(
                "hand-bottom payment has an unsupported destination",
            ));
        }
        let player_idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        if destination == Zone::Command
            && !self.state.players[player_idx]
                .declared_commander_object_ids
                .contains(&selected.object_id)
        {
            return Err(EngineError::Illegal(
                "only a declared Commander can be put into the command zone",
            ));
        }
        let component = ObjectPaymentComponent::PutHandCardOnLibraryBottom { destination };
        Ok(CostTransactionPlan {
            purpose: CostPurpose::Resolution,
            player,
            player_idx,
            debits: vec![self.plan_object_payment(player, component, &[selected])?],
            cast_cost_receipts: vec![],
        })
    }

    pub(super) fn object_payment_selection_satisfies(
        &self,
        demand: impl Into<ObjectPaymentDemand>,
        objects: &[rv1::CostObjectRef],
    ) -> bool {
        let ObjectPaymentDemand {
            constraint,
            keyword,
        } = demand.into();
        match constraint {
            ObjectPaymentConstraint::ExactCount(count) => objects.len() == count as usize,
            ObjectPaymentConstraint::AggregateMinimum {
                minimum,
                contribution,
            } => objects
                .iter()
                .map(|object| {
                    self.object_payment_contribution(object.object_id, contribution, keyword)
                        .unwrap_or(i64::MIN)
                })
                .try_fold(0_i64, |total, value| total.checked_add(value))
                .is_some_and(|total| total >= i64::from(minimum)),
        }
    }

    pub(in crate::engine) fn prepare_resolution_payment_costs(
        &self,
        player: PlayerId,
        payment: &PendingManaPayment,
        restricted_mana: &[rv1::ManaSpendSelection],
        flex_payments: &[rv1::FlexPipPayment],
    ) -> Result<PreparedPaymentCosts, EngineError> {
        let idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        let cost = if payment.mana_cost.pips.is_empty() {
            ManaCost {
                pips: vec![ManaSymbol::Generic(payment.generic_mana_cost)],
            }
        } else {
            payment.mana_cost.clone()
        };
        super::demand::validated_phyrexian_choices(&cost, flex_payments)?;
        Ok(PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            waterbend_limit: payment
                .waterbend
                .then(|| super::waterbend::generic_component(&cost))
                .transpose()?,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Resolution,
                player,
                player_idx: idx,
                debits: if payment.waterbend {
                    vec![CostDebit::Waterbend]
                } else {
                    vec![]
                },
                cast_cost_receipts: vec![],
            },
            mana: cost,
            x_value: 0,
            extra_mana: FixedMana::default(),
            reduction: FixedMana::default(),
            flex_payments: flex_payments.to_vec(),
            restricted_mana: restricted_mana.to_vec(),
            eligible_restricted_mana: self.eligible_restricted_mana_for_resolution_payment(idx),
        })
    }

    pub(in crate::engine) fn prepare_attack_payment_costs(
        &self,
        player: PlayerId,
        generic_mana_cost: u32,
        restricted_mana: &[rv1::ManaSpendSelection],
    ) -> Result<PreparedPaymentCosts, EngineError> {
        let idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        Ok(PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            waterbend_limit: None,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Attack,
                player,
                player_idx: idx,
                debits: vec![],
                cast_cost_receipts: vec![],
            },
            mana: ManaCost {
                pips: vec![ManaSymbol::Generic(generic_mana_cost)],
            },
            x_value: 0,
            extra_mana: FixedMana::default(),
            reduction: FixedMana::default(),
            flex_payments: vec![],
            restricted_mana: restricted_mana.to_vec(),
            eligible_restricted_mana: self.eligible_restricted_mana_for_attack_cost(idx),
        })
    }

    fn plan_blight_selection(
        &self,
        player: PlayerId,
        count: u32,
        selection: &rv1::CostSelection,
    ) -> Result<CostDebit, EngineError> {
        let Some(rv1::cost_selection::Selection::BattlefieldObjects(objects)) =
            &selection.selection
        else {
            return Err(EngineError::Illegal(
                "Blight requires a generation-bound creature",
            ));
        };
        let [object] = objects.objects.as_slice() else {
            return Err(EngineError::Illegal("Blight requires exactly one creature"));
        };
        self.plan_object_payment(player, ObjectPaymentComponent::Blight { count }, &[*object])
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(in crate::engine) fn plan_spell_costs(
        &self,
        player: PlayerId,
        player_idx: usize,
        source_oid: ObjectId,
        mana_cost: &ManaCost,
        x_value: u32,
        extra_generic: u32,
        generic_reduction: u32,
        flex_payments: &[rv1::FlexPipPayment],
        costs: &[AdditionalCost],
        selections: &[rv1::CostSelection],
        cast_cost_groups: &[CastCostGroupDef],
        cast_cost_group_selections: &[rv1::CastCostGroupSelection],
        restricted_mana: &[rv1::ManaSpendSelection],
        eligible_restricted_mana: &[u32],
        cast_method: SpellCastMethod,
    ) -> Result<CostTransactionPlan, EngineError> {
        self.prepare_spell_costs(
            player,
            player_idx,
            source_oid,
            mana_cost,
            x_value,
            extra_generic,
            generic_reduction,
            flex_payments,
            costs,
            selections,
            cast_cost_groups,
            cast_cost_group_selections,
            restricted_mana,
            eligible_restricted_mana,
            cast_method,
            None,
        )?
        .finish_with_permission(&self.state, self.mana_spend_permission(player))
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::engine) fn prepare_spell_costs(
        &self,
        player: PlayerId,
        player_idx: usize,
        source_oid: ObjectId,
        mana_cost: &ManaCost,
        x_value: u32,
        cost_increase: impl Into<FixedMana>,
        reduction: impl Into<FixedMana>,
        flex_payments: &[rv1::FlexPipPayment],
        costs: &[AdditionalCost],
        selections: &[rv1::CostSelection],
        cast_cost_groups: &[CastCostGroupDef],
        cast_cost_group_selections: &[rv1::CastCostGroupSelection],
        restricted_mana: &[rv1::ManaSpendSelection],
        eligible_restricted_mana: &[u32],
        cast_method: SpellCastMethod,
        cast_cost_origin: Option<&crate::state::CastCostAbilityOrigin>,
    ) -> Result<PreparedPaymentCosts, EngineError> {
        use rv1::cost_selection::Selection;

        let mut by_index = HashMap::new();
        for selection in selections {
            let cost_index = selection.cost_index as usize;
            let selection_count = costs.len() + usize::from(cast_method == SpellCastMethod::Sneak);
            if cost_index >= selection_count || by_index.insert(cost_index, selection).is_some() {
                return Err(EngineError::Illegal("invalid or duplicate cost selection"));
            }
        }

        let mut debits = Vec::with_capacity(costs.len() + cast_cost_groups.len() + 1);
        let mut combined_mana = mana_cost.clone();
        // Repeated fees fold into counts here so an announced count never allocates per repetition.
        let mut extra_mana = cost_increase.into();
        let mut waterbend_limit = None;
        let mut cast_cost_receipts = Vec::new();
        let mut group_selections: HashMap<usize, Vec<&rv1::CastCostGroupSelection>> =
            HashMap::new();
        let harmonize_group_index = cast_cost_groups.len();
        for selection in cast_cost_group_selections {
            let group_index = selection.group_index as usize;
            let is_harmonize_group =
                cast_method == SpellCastMethod::Harmonize && group_index == harmonize_group_index;
            if group_index >= cast_cost_groups.len() && !is_harmonize_group {
                return Err(EngineError::Illegal("invalid cast cost group selection"));
            }
            group_selections
                .entry(group_index)
                .or_default()
                .push(selection);
        }
        for (group_index, group) in cast_cost_groups.iter().enumerate() {
            let Some(selections) = group_selections.get(&group_index) else {
                if group.min == 0 {
                    continue;
                }
                return Err(EngineError::Illegal(
                    "missing required cast cost group selection",
                ));
            };
            if selections.len() < group.min as usize || selections.len() > group.max as usize {
                return Err(EngineError::Illegal(
                    "cast cost group selection count is outside its bounds",
                ));
            }
            let mut selections = selections.clone();
            selections.sort_by_key(|selection| selection.option_index);
            if selections
                .windows(2)
                .any(|pair| pair[0].option_index == pair[1].option_index)
            {
                return Err(EngineError::Illegal("duplicate cast cost option selection"));
            }
            for selection in selections {
                let option = group
                    .options
                    .get(selection.option_index as usize)
                    .ok_or(EngineError::Illegal("invalid cast cost option"))?;
                let repetitions = selection.repetitions.unwrap_or(1);
                let repeated_unit = option.multikicker_unit();
                if repetitions == 0 || (repeated_unit.is_none() && repetitions != 1) {
                    return Err(EngineError::Illegal("invalid cast cost repetitions"));
                }
                let mut multikicker = None;
                let mut gift_recipient = None;
                let objects = match option {
                    CastCostOptionDef::Blight { count, .. } => {
                        let Some(rv1::cast_cost_group_selection::SelectedObject::PermanentId(
                            object_id,
                        )) = selection.selected_object
                        else {
                            return Err(EngineError::Illegal(
                                "Blight requires one battlefield creature",
                            ));
                        };
                        let reference = rv1::CostObjectRef {
                            object_id,
                            zone_change_generation: selection.expected_zone_change_generation,
                        };
                        debits.push(self.plan_object_payment(
                            player,
                            ObjectPaymentComponent::Blight { count: *count },
                            &[reference],
                        )?);
                        vec![CastCostObjectReceipt::ChosenPermanent {
                            object_id,
                            zone_change_generation: selection.expected_zone_change_generation,
                            card_id: self.state.objects[&object_id].card_id.clone(),
                            card_name: object_display_name(&self.state, self.registry, object_id),
                        }]
                    }
                    CastCostOptionDef::Mana { cost, .. } => {
                        if selection.selected_object.is_some()
                            || selection.battlefield_objects.is_some()
                            || selection.expected_zone_change_generation != 0
                        {
                            return Err(EngineError::Illegal(
                                "mana cast cost option cannot select an object",
                            ));
                        }
                        if let Some(unit) = repeated_unit {
                            // CR 702.33: every repetition pays the whole fee, colored symbols
                            // included; CR 601.2f adds it before any generic reduction.
                            let fee = unit
                                .checked_mul(repetitions)
                                .filter(|fee| fee.total() <= i32::MAX as u64)
                                .ok_or(EngineError::Illegal(
                                    "Multikicker cost exceeds numeric limit",
                                ))?;
                            let origin = cast_cost_origin.ok_or(EngineError::Illegal(
                                "Multikicker requires its casting ability origin",
                            ))?;
                            multikicker = Some(crate::state::MultikickerPaymentReceipt {
                                repetitions,
                                origin: origin.clone(),
                            });
                            extra_mana = extra_mana.checked_add(fee).ok_or(
                                EngineError::Illegal("Multikicker cost exceeds numeric limit"),
                            )?;
                        } else {
                            combined_mana.pips.extend(cost.pips.iter().cloned());
                        }
                        vec![]
                    }
                    CastCostOptionDef::Behold {
                        criterion, exile, ..
                    } => {
                        let hand_filter = criterion.hand_filter();
                        let permanent_filter = criterion.permanent_filter();
                        use rv1::cast_cost_group_selection::SelectedObject;
                        match selection.selected_object {
                            Some(SelectedObject::HandIndex(hand_index)) => {
                                let object_id = self.state.players[player_idx]
                                    .hand
                                    .get(hand_index as usize)
                                    .copied()
                                    .ok_or(EngineError::Illegal("invalid behold hand slot"))?;
                                if object_id == source_oid
                                    || !super::super::card_predicates::zone_card_matches_filter(
                                        &self.state,
                                        self.registry,
                                        object_id,
                                        Some(&hand_filter),
                                    )
                                {
                                    return Err(EngineError::Illegal(
                                        "illegal behold hand selection",
                                    ));
                                }
                                let object = &self.state.objects[&object_id];
                                let generation = self
                                    .state
                                    .zone_change_generation
                                    .get(&object_id)
                                    .copied()
                                    .unwrap_or(0);
                                if *exile {
                                    debits.push(CostDebit::ExileHandCard {
                                        object_id,
                                        generation,
                                        owner: object.owner,
                                    });
                                    vec![self.exiled_cost_object_receipt(object_id)]
                                } else {
                                    debits.push(CostDebit::ObserveHand {
                                        object_id,
                                        generation,
                                        owner: object.owner,
                                    });
                                    vec![CastCostObjectReceipt::RevealedHand {
                                        object_id,
                                        zone_change_generation: generation,
                                        card_id: object.card_id.clone(),
                                        card_name: object_display_name(
                                            &self.state,
                                            self.registry,
                                            object_id,
                                        ),
                                        values: self.chosen_card_values(object_id),
                                    }]
                                }
                            }
                            Some(SelectedObject::PermanentId(object_id)) => {
                                if !self.ability_cost_permanent_matches(
                                    player,
                                    None,
                                    object_id,
                                    &permanent_filter,
                                ) {
                                    return Err(EngineError::Illegal(
                                        "illegal behold permanent selection",
                                    ));
                                }
                                let object = &self.state.objects[&object_id];
                                let generation = self
                                    .state
                                    .zone_change_generation
                                    .get(&object_id)
                                    .copied()
                                    .unwrap_or(0);
                                if selection.expected_zone_change_generation != generation {
                                    return Err(EngineError::Illegal(
                                        "stale behold permanent selection",
                                    ));
                                }
                                if *exile {
                                    debits.push(self.plan_object_payment(
                                        player,
                                        ObjectPaymentComponent::announced_move(
                                            &permanent_filter,
                                            Zone::Exile,
                                        ),
                                        &[self.payment_object_ref(object_id)],
                                    )?);
                                    vec![self.exiled_cost_object_receipt(object_id)]
                                } else {
                                    debits.push(CostDebit::ObservePermanent {
                                        object_id,
                                        generation,
                                        controller: player,
                                    });
                                    vec![CastCostObjectReceipt::ChosenPermanent {
                                        object_id,
                                        zone_change_generation: generation,
                                        card_id: object.card_id.clone(),
                                        card_name: object_display_name(
                                            &self.state,
                                            self.registry,
                                            object_id,
                                        ),
                                    }]
                                }
                            }
                            None | Some(SelectedObject::PlayerId(_)) => {
                                return Err(EngineError::Illegal(
                                    "behold requires a selected object",
                                ))
                            }
                        }
                    }
                    CastCostOptionDef::ChooseObject {
                        permanent, card, ..
                    } => {
                        let (debit, receipt) = self.plan_chosen_cost_object(
                            player, player_idx, source_oid, permanent, card, selection,
                        )?;
                        debits.push(debit);
                        vec![receipt]
                    }
                    CastCostOptionDef::ExileGraveyardCards { .. }
                    | CastCostOptionDef::CollectEvidence { .. } => {
                        let component = ObjectPaymentComponent::cast_graveyard_exile(
                            option,
                            self.payment_object_ref(source_oid),
                        )
                        .expect("a graveyard-exile option");
                        if selection.selected_object.is_some()
                            || selection.battlefield_objects.is_some()
                        {
                            return Err(EngineError::Illegal(
                                "graveyard-exile cast cost selects only graveyard cards",
                            ));
                        }
                        let selected = selection.graveyard_objects.clone().unwrap_or_default();
                        // Evidence 0 (CR 107.3) may exile nothing and still collects evidence;
                        // every other demand needs a card.
                        debits.push(self.plan_object_payment(
                            player,
                            component,
                            &selected.objects,
                        )?);
                        vec![]
                    }
                    CastCostOptionDef::ReturnPermanent { filter, .. }
                    | CastCostOptionDef::ExilePermanent { filter, .. } => {
                        let Some([selected]) = selection
                            .battlefield_objects
                            .as_ref()
                            .filter(|_| selection.selected_object.is_none())
                            .map(|selected| selected.objects.as_slice())
                        else {
                            return Err(EngineError::Illegal(
                                "this cast cost requires exactly one permanent",
                            ));
                        };
                        let exile = matches!(option, CastCostOptionDef::ExilePermanent { .. });
                        debits.push(self.plan_object_payment(
                            player,
                            ObjectPaymentComponent::announced_move(
                                filter,
                                if exile { Zone::Exile } else { Zone::Hand },
                            ),
                            &[*selected],
                        )?);
                        if exile {
                            vec![self.exiled_cost_object_receipt(selected.object_id)]
                        } else {
                            vec![CastCostObjectReceipt::ChosenPermanent {
                                object_id: selected.object_id,
                                zone_change_generation: selected.zone_change_generation,
                                card_id: self.state.objects[&selected.object_id].card_id.clone(),
                                card_name: object_display_name(
                                    &self.state,
                                    self.registry,
                                    selected.object_id,
                                ),
                            }]
                        }
                    }
                    CastCostOptionDef::Waterbend { cost, .. } => {
                        reject_cost_objects(selection)?;
                        if waterbend_limit.is_some() {
                            return Err(EngineError::Illegal("multiple Waterbend components"));
                        }
                        // "Waterbend {X}": every generic mana of the announced X may be tapped for.
                        let cost = cost.with_x(x_value);
                        waterbend_limit = Some(super::waterbend::generic_component(&cost)?);
                        combined_mana.pips.extend(cost.pips);
                        debits.push(CostDebit::Waterbend);
                        vec![]
                    }
                    CastCostOptionDef::PayXLife { .. } => {
                        reject_cost_objects(selection)?;
                        if x_value > 0 {
                            debits.push(CostDebit::Life { amount: x_value });
                        }
                        vec![]
                    }
                    CastCostOptionDef::BlightX { .. } => {
                        if x_value > self.greatest_controlled_toughness(player) {
                            return Err(EngineError::Illegal(
                                "X can't be greater than the greatest toughness you control",
                            ));
                        }
                        use rv1::cast_cost_group_selection::SelectedObject;
                        match selection.selected_object {
                            None if x_value == 0 => vec![],
                            Some(SelectedObject::PermanentId(object_id)) if x_value > 0 => {
                                let reference = rv1::CostObjectRef {
                                    object_id,
                                    zone_change_generation: selection
                                        .expected_zone_change_generation,
                                };
                                debits.push(self.plan_object_payment(
                                    player,
                                    ObjectPaymentComponent::Blight { count: x_value },
                                    &[reference],
                                )?);
                                vec![CastCostObjectReceipt::ChosenPermanent {
                                    object_id,
                                    zone_change_generation: selection
                                        .expected_zone_change_generation,
                                    card_id: self.state.objects[&object_id].card_id.clone(),
                                    card_name: object_display_name(
                                        &self.state,
                                        self.registry,
                                        object_id,
                                    ),
                                }]
                            }
                            _ => {
                                return Err(EngineError::Illegal(
                                    "Blight X requires one creature unless X is 0",
                                ))
                            }
                        }
                    }
                    CastCostOptionDef::DiscardCard { .. } => {
                        use rv1::cast_cost_group_selection::SelectedObject;
                        let Some(SelectedObject::HandIndex(hand_index)) = selection.selected_object
                        else {
                            return Err(EngineError::Illegal(
                                "discard cast cost requires a selected hand card",
                            ));
                        };
                        if selection.battlefield_objects.is_some() {
                            return Err(EngineError::Illegal(
                                "discard cast cost cannot select battlefield objects",
                            ));
                        }
                        let object_id = self.state.players[player_idx]
                            .hand
                            .get(hand_index as usize)
                            .copied()
                            .ok_or(EngineError::Illegal("invalid discard hand slot"))?;
                        if object_id == source_oid {
                            return Err(EngineError::Illegal(
                                "spell cannot discard itself as its additional cost",
                            ));
                        }
                        debits.push(self.plan_object_payment(
                            player,
                            ObjectPaymentComponent::discard(Some(source_oid)),
                            &[self.payment_object_ref(object_id)],
                        )?);
                        vec![]
                    }
                    CastCostOptionDef::PayLife { amount, .. } => {
                        if selection.selected_object.is_some()
                            || selection.battlefield_objects.is_some()
                        {
                            return Err(EngineError::Illegal(
                                "life cast cost option cannot select an object",
                            ));
                        }
                        debits.push(CostDebit::Life { amount: *amount });
                        vec![]
                    }
                    CastCostOptionDef::TapPermanents {
                        kind,
                        constraint,
                        filter,
                        ..
                    } => {
                        if selection.selected_object.is_some() {
                            return Err(EngineError::Illegal(
                                "multi-object cast cost cannot use a singular object",
                            ));
                        }
                        let selected =
                            selection
                                .battlefield_objects
                                .as_ref()
                                .ok_or(EngineError::Illegal(
                                    "tap cast cost requires battlefield object references",
                                ))?;
                        debits.push(self.plan_object_payment(
                            player,
                            ObjectPaymentComponent::announced_tap(
                                None,
                                filter,
                                *constraint,
                                None,
                                Some(*kind),
                            ),
                            &selected.objects,
                        )?);
                        selected
                            .objects
                            .iter()
                            .map(|selected| {
                                let oid = selected.object_id;
                                CastCostObjectReceipt::ChosenPermanent {
                                    object_id: oid,
                                    zone_change_generation: selected.zone_change_generation,
                                    card_id: self.state.objects[&oid].card_id.clone(),
                                    card_name: object_display_name(&self.state, self.registry, oid),
                                }
                            })
                            .collect()
                    }
                    CastCostOptionDef::SacrificePermanent { filter, .. } => {
                        if selection.selected_object.is_some() {
                            return Err(EngineError::Illegal(
                                "sacrifice cast cost cannot use a singular object",
                            ));
                        }
                        let selected =
                            selection
                                .battlefield_objects
                                .as_ref()
                                .ok_or(EngineError::Illegal(
                                    "sacrifice cast cost requires a battlefield object reference",
                                ))?;
                        let [selected] = selected.objects.as_slice() else {
                            return Err(EngineError::Illegal(
                                "sacrifice cast cost requires exactly one permanent",
                            ));
                        };
                        let oid = selected.object_id;
                        debits.push(self.plan_object_payment(
                            player,
                            ObjectPaymentComponent::announced_sacrifice(None, filter, 1),
                            &[*selected],
                        )?);
                        vec![CastCostObjectReceipt::ChosenPermanent {
                            object_id: oid,
                            zone_change_generation: selected.zone_change_generation,
                            card_id: self.state.objects[&oid].card_id.clone(),
                            card_name: object_display_name(&self.state, self.registry, oid),
                        }]
                    }
                    CastCostOptionDef::SacrificeAnyNumber { filter, .. } => {
                        let Some(selected) = selection
                            .battlefield_objects
                            .as_ref()
                            .filter(|_| selection.selected_object.is_none())
                            .filter(|selected| !selected.objects.is_empty())
                        else {
                            return Err(EngineError::Illegal(
                                "sacrifice cast cost requires battlefield object references",
                            ));
                        };
                        debits.push(self.plan_object_payment(
                            player,
                            ObjectPaymentComponent::announced_sacrifice(
                                None,
                                filter,
                                selected.objects.len() as u32,
                            ),
                            &selected.objects,
                        )?);
                        selected
                            .objects
                            .iter()
                            .map(|object| CastCostObjectReceipt::ChosenPermanent {
                                object_id: object.object_id,
                                zone_change_generation: object.zone_change_generation,
                                card_id: self.state.objects[&object.object_id].card_id.clone(),
                                card_name: object_display_name(
                                    &self.state,
                                    self.registry,
                                    object.object_id,
                                ),
                            })
                            .collect()
                    }
                    CastCostOptionDef::Gift { .. } => {
                        // CR 702.174a: choosing the opponent is the whole gift cost.
                        use rv1::cast_cost_group_selection::SelectedObject;
                        let Some(SelectedObject::PlayerId(recipient)) = selection.selected_object
                        else {
                            return Err(EngineError::Illegal("a gift requires a chosen opponent"));
                        };
                        if selection.battlefield_objects.is_some()
                            || selection.expected_zone_change_generation != 0
                        {
                            return Err(EngineError::Illegal(
                                "a gift cost cannot select an object",
                            ));
                        }
                        let recipient = PlayerId::try_from(recipient)
                            .map_err(|_| EngineError::Illegal("invalid gift recipient"))?;
                        if !self.gift_recipient_candidates(player).contains(&recipient) {
                            return Err(EngineError::Illegal(
                                "a gift is promised only to a current opponent",
                            ));
                        }
                        gift_recipient = Some(recipient);
                        vec![]
                    }
                };
                let label = if multikicker.is_some() {
                    format!("{} × {repetitions}", option.fallback_label())
                } else {
                    option.fallback_label()
                };
                cast_cost_receipts.push(CastCostReceipt {
                    group_index: group_index as u32,
                    option_index: selection.option_index,
                    group_id: Some(group.group_id.clone()),
                    option_id: Some(option.option_id().clone()),
                    object_cost_kind: option.object_cost_kind(),
                    multikicker,
                    label,
                    objects,
                    gift_recipient,
                });
            }
        }
        let mut harmonize_reduction = 0;
        if cast_method == SpellCastMethod::Harmonize {
            if let Some(selections) = group_selections.get(&harmonize_group_index) {
                if selections.len() != 1 {
                    return Err(EngineError::Illegal(
                        "Harmonize accepts at most one cast cost selection",
                    ));
                }
                let selection = selections[0];
                if selection.repetitions.is_some_and(|count| count != 1) {
                    return Err(EngineError::Illegal("invalid cast cost repetitions"));
                }
                use rv1::cast_cost_group_selection::SelectedObject;
                if selection.option_index != 0 {
                    return Err(EngineError::Illegal("invalid harmonize cost option"));
                }
                let Some(SelectedObject::PermanentId(object_id)) = selection.selected_object else {
                    return Err(EngineError::Illegal(
                        "harmonize requires a selected permanent",
                    ));
                };
                let object = self
                    .state
                    .objects
                    .get(&object_id)
                    .ok_or(EngineError::Illegal("unknown harmonize permanent"))?;
                let generation = self
                    .state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0);
                let characteristics = self
                    .characteristics(object_id)
                    .ok_or(EngineError::Illegal("invalid harmonize permanent"))?;
                if object.zone != Zone::Battlefield
                    || object.tapped
                    || characteristics.controller != player
                    || !characteristics.is_creature()
                {
                    return Err(EngineError::Illegal(
                        "harmonize requires an untapped creature you control",
                    ));
                }
                if selection.expected_zone_change_generation != generation {
                    return Err(EngineError::Illegal("stale harmonize permanent selection"));
                }
                harmonize_reduction = characteristics.power.unwrap_or(0);
                debits.push(CostDebit::Tap {
                    object_id,
                    generation,
                });
                cast_cost_receipts.push(CastCostReceipt {
                    group_index: harmonize_group_index as u32,
                    option_index: 0,
                    group_id: None,
                    option_id: None,
                    object_cost_kind: None,
                    multikicker: None,
                    gift_recipient: None,
                    label: format!(
                        "Harmonize — tap {} (reduce {{{harmonize_reduction}}})",
                        object_display_name(&self.state, self.registry, object_id)
                    ),
                    objects: vec![CastCostObjectReceipt::ChosenPermanent {
                        object_id,
                        zone_change_generation: generation,
                        card_id: object.card_id.clone(),
                        card_name: object_display_name(&self.state, self.registry, object_id),
                    }],
                });
            }
        }
        if group_selections.values().map(Vec::len).sum::<usize>()
            != cast_cost_group_selections.len()
        {
            return Err(EngineError::Illegal("unexpected cast cost group selection"));
        }
        let mut consumed = HashSet::new();
        for (cost_index, cost) in costs.iter().enumerate() {
            let Some(selection) = by_index.get(&cost_index) else {
                return Err(EngineError::Illegal("missing additional cost selection"));
            };
            match cost {
                AdditionalCost::Blight { count } => {
                    debits.push(self.plan_blight_selection(player, *count, selection)?);
                }
                AdditionalCost::DiscardCard
                | AdditionalCost::DiscardMatchingCard { .. }
                | AdditionalCost::ExileHandCard { .. } => {
                    let Some(Selection::HandIndex(hand_index)) = selection.selection else {
                        return Err(EngineError::Illegal("cost requires a hand card"));
                    };
                    let oid = self.state.players[player_idx]
                        .hand
                        .get(hand_index as usize)
                        .copied()
                        .ok_or(EngineError::Illegal("invalid cost hand slot"))?;
                    if oid == source_oid {
                        return Err(EngineError::Illegal(
                            "a spell cannot pay for itself as a cost",
                        ));
                    }
                    if !consumed.insert(oid) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    debits.push(
                        self.plan_object_payment(
                            player,
                            ObjectPaymentComponent::announced_hand_card(cost, source_oid)
                                .expect("a hand-card cost"),
                            &[self.payment_object_ref(oid)],
                        )?,
                    );
                }
                AdditionalCost::SacrificePermanent { filter } => {
                    let Some(Selection::PermanentId(oid)) = selection.selection else {
                        return Err(EngineError::Illegal(
                            "sacrifice cost requires a battlefield permanent",
                        ));
                    };
                    if !consumed.insert(oid) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::announced_sacrifice(None, filter, 1),
                        &[self.payment_object_ref(oid)],
                    )?);
                }
                AdditionalCost::TapPermanents {
                    constraint,
                    filter,
                    exclude_source,
                } => {
                    let Some(Selection::BattlefieldObjects(selected)) =
                        selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "tap cost requires battlefield object references",
                        ));
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::announced_tap(
                            None,
                            filter,
                            *constraint,
                            (*exclude_source).then(|| self.payment_object_ref(source_oid)),
                            None,
                        ),
                        &selected.objects,
                    )?);
                    for selected in &selected.objects {
                        if !consumed.insert(selected.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
                AdditionalCost::ExileGraveyardCards {
                    constraint,
                    filter,
                    exclude_source,
                } => {
                    let Some(Selection::GraveyardObjects(selected)) = selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "graveyard-card cost requires generation-bound object references",
                        ));
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::announced_graveyard_exile(
                            self.payment_object_ref(source_oid),
                            *constraint,
                            filter,
                            *exclude_source,
                        ),
                        &selected.objects,
                    )?);
                    for selected in &selected.objects {
                        if !consumed.insert(selected.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
            }
        }
        if cast_method == SpellCastMethod::Sneak {
            let selection = by_index
                .get(&costs.len())
                .ok_or(EngineError::Illegal("missing Sneak return selection"))?;
            let Some(Selection::BattlefieldObjects(selected)) = selection.selection.as_ref() else {
                return Err(EngineError::Illegal(
                    "Sneak requires a generation-bound battlefield object",
                ));
            };
            let [object] = selected.objects.as_slice() else {
                return Err(EngineError::Illegal(
                    "Sneak requires exactly one unblocked attacker",
                ));
            };
            let assignment =
                self.sneak_return_assignment(player, object)
                    .ok_or(EngineError::Illegal(
                        "illegal or stale Sneak return selection",
                    ))?;
            if !consumed.insert(object.object_id) {
                return Err(EngineError::Illegal("one object cannot pay two costs"));
            }
            let owner = self.state.objects[&object.object_id].owner;
            debits.push(CostDebit::ReturnUnblockedAttacker {
                object: *object,
                owner,
                assignment,
            });
        }
        let expected_selections = costs.len() + usize::from(cast_method == SpellCastMethod::Sneak);
        if selections.len() != expected_selections {
            return Err(EngineError::Illegal("unexpected cost selection"));
        }

        let reduction = reduction
            .into()
            .saturating_add(FixedMana::generic(harmonize_reduction));
        // Validate every staged demand before a cast reserves its source. Qt currently uses
        // signed-int cost totals; reduction cannot hide an unrepresentable announced cost.
        if cast_cost_groups
            .iter()
            .flat_map(|group| &group.options)
            .any(|option| option.multikicker_unit().is_some())
        {
            for reduction in [FixedMana::default(), reduction] {
                let demands = super::demand::normalize(
                    &combined_mana,
                    x_value,
                    extra_mana,
                    reduction,
                    flex_payments,
                )?;
                if demands.iter().any(|demand| {
                    demand
                        .amounts
                        .iter()
                        .try_fold(0u32, |total, amount| total.checked_add(*amount))
                        .is_none_or(|total| total > i32::MAX as u32)
                        || demand.life > i32::MAX as u32
                }) {
                    return Err(EngineError::Illegal(
                        "Multikicker total exceeds numeric limit",
                    ));
                }
            }
        }

        Ok(PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            waterbend_limit,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Spell,
                player,
                player_idx,
                debits,
                cast_cost_receipts,
            },
            mana: combined_mana,
            x_value,
            extra_mana,
            reduction,
            flex_payments: flex_payments.to_vec(),
            restricted_mana: restricted_mana.to_vec(),
            eligible_restricted_mana: eligible_restricted_mana.to_vec(),
        })
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(in crate::engine) fn plan_ability_costs(
        &self,
        player: PlayerId,
        idx: usize,
        permanent_id: ObjectId,
        costs: &[AbilityCost],
        flex_payments: &[rv1::FlexPipPayment],
        selections: &[rv1::CostSelection],
        restricted_mana: &[rv1::ManaSpendSelection],
        extra_generic: u32,
        generic_reduction: u32,
    ) -> Result<CostTransactionPlan, EngineError> {
        self.prepare_ability_costs(
            player,
            idx,
            permanent_id,
            costs,
            flex_payments,
            selections,
            restricted_mana,
            0,
            extra_generic,
            ActivatedManaReduction {
                generic: generic_reduction,
                ..Default::default()
            },
        )?
        .finish_with_permission(&self.state, self.mana_spend_permission(player))
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::engine) fn prepare_ability_costs<'a>(
        &self,
        player: PlayerId,
        idx: usize,
        permanent_id: ObjectId,
        costs: impl Into<AbilityCosts<'a>>,
        flex_payments: &[rv1::FlexPipPayment],
        selections: &[rv1::CostSelection],
        restricted_mana: &[rv1::ManaSpendSelection],
        x_value: u32,
        extra_generic: u32,
        mana_reduction: ActivatedManaReduction,
    ) -> Result<PreparedPaymentCosts, EngineError> {
        self.prepare_ability_costs_internal(
            player,
            idx,
            permanent_id,
            costs.into(),
            flex_payments,
            selections,
            restricted_mana,
            x_value,
            extra_generic,
            mana_reduction,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::engine) fn prepare_ability_costs_with_trusted_aggregate<'a>(
        &self,
        player: PlayerId,
        idx: usize,
        permanent_id: ObjectId,
        costs: impl Into<AbilityCosts<'a>>,
        flex_payments: &[rv1::FlexPipPayment],
        selections: &[rv1::CostSelection],
        restricted_mana: &[rv1::ManaSpendSelection],
        x_value: u32,
        extra_generic: u32,
        mana_reduction: ActivatedManaReduction,
        context: TrustedAggregateCounterCosts,
    ) -> Result<PreparedPaymentCosts, EngineError> {
        self.prepare_ability_costs_internal(
            player,
            idx,
            permanent_id,
            costs.into(),
            flex_payments,
            selections,
            restricted_mana,
            x_value,
            extra_generic,
            mana_reduction,
            Some(context),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_ability_costs_internal(
        &self,
        player: PlayerId,
        idx: usize,
        permanent_id: ObjectId,
        costs: AbilityCosts<'_>,
        flex_payments: &[rv1::FlexPipPayment],
        selections: &[rv1::CostSelection],
        restricted_mana: &[rv1::ManaSpendSelection],
        x_value: u32,
        extra_generic: u32,
        mana_reduction: ActivatedManaReduction,
        trusted_aggregate: Option<TrustedAggregateCounterCosts>,
    ) -> Result<PreparedPaymentCosts, EngineError> {
        if trusted_aggregate.as_ref().is_some_and(|context| {
            context.player != player || context.source.object_id != permanent_id
        }) {
            return Err(EngineError::Illegal(
                "trusted aggregate counter context does not match its announcement",
            ));
        }
        let AbilityCosts { costs, keyword } = costs;
        use rv1::cost_selection::Selection;

        let source_card_id = self
            .state
            .objects
            .get(&permanent_id)
            .map(|object| object.card_id.as_str())
            .ok_or(EngineError::Illegal("permanent missing"))?;
        let mut by_index = HashMap::new();
        for selection in selections {
            let cost_index = selection.cost_index as usize;
            if cost_index >= costs.len() || by_index.insert(cost_index, selection).is_some() {
                return Err(EngineError::Illegal("invalid or duplicate cost selection"));
            }
        }

        let mut debits = Vec::with_capacity(costs.len());
        let mut consumed = HashSet::new();
        let mut expected_selections = 0usize;
        let mut saw_mana = false;
        let mut mana_cost = ManaCost::default();
        let mut waterbend_limit = None;
        let mut saw_tap = false;
        let mut saw_untap = false;
        self.check_source_tap_state_costs(permanent_id, costs)?;
        let eligible_restricted_mana = self.eligible_restricted_mana_for_ability(idx, permanent_id);
        let aggregate_inventory = trusted_aggregate
            .as_ref()
            .map(|_| self.live_counter_inventory());
        for (cost_index, cost) in costs.iter().enumerate() {
            match cost {
                AbilityCost::RemoveCountersFromPermanents {
                    count,
                    counter,
                    filter,
                } => {
                    let Some(context) = trusted_aggregate.as_ref() else {
                        return Err(EngineError::Illegal(
                            "aggregate counter removal cost is not supported",
                        ));
                    };
                    expected_selections += 1;
                    let Some(selection) = by_index.get(&cost_index) else {
                        return Err(EngineError::Illegal(
                            "missing aggregate counter-removal group selection",
                        ));
                    };
                    let Some(Selection::CounterRemovalGroup(group)) = selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "aggregate counter-removal cost requires grouped contributions",
                        ));
                    };
                    let inventory = aggregate_inventory
                        .as_ref()
                        .expect("trusted aggregate preparation captures one live inventory");
                    let rows = self.validate_aggregate_counter_group_selection(
                        player,
                        context.source,
                        *count,
                        *counter,
                        filter,
                        group,
                        inventory,
                    )?;
                    for (slot, contribution) in rows {
                        debits.push(CostDebit::RemoveCounters {
                            object: rv1::CostObjectRef {
                                object_id: slot.object_id,
                                zone_change_generation: slot.zone_change_generation,
                            },
                            kind: slot.kind,
                            count: contribution,
                            payment_source: CounterDebitSource::AggregatePermanent {
                                ability_source: context.source,
                                filter: Box::new(filter.clone()),
                            },
                        });
                    }
                }
                AbilityCost::RemoveCounters {
                    counter,
                    count,
                    payment_source,
                } => {
                    expected_selections += 1;
                    let Some(Selection::CounterRemoval(selected)) =
                        by_index.get(&cost_index).and_then(|s| s.selection.as_ref())
                    else {
                        return Err(EngineError::Illegal("missing counter removal selection"));
                    };
                    let reference = selected
                        .source
                        .as_ref()
                        .ok_or(EngineError::Illegal("missing counter source"))?;
                    let ability_source = rv1::CostObjectRef {
                        object_id: permanent_id,
                        zone_change_generation: self
                            .state
                            .zone_change_generation
                            .get(&permanent_id)
                            .copied()
                            .unwrap_or(0),
                    };
                    let (kind, debit_source) = match payment_source {
                        CounterRemovalPaymentSource::Source => {
                            if reference.object_id != permanent_id {
                                return Err(EngineError::Illegal(
                                    "counter cost must use its source",
                                ));
                            }
                            let kind = self.state.objects[&permanent_id]
                                .counters
                                .keys()
                                .copied()
                                .find(|kind| {
                                    crate::engine::counters::counter_option_id(*kind)
                                        == selected.option_id
                                })
                                .filter(|kind| counter.is_none_or(|expected| expected == *kind))
                                .ok_or(EngineError::Illegal("invalid counter kind"))?;
                            (kind, CounterDebitSource::Source)
                        }
                        CounterRemovalPaymentSource::SelectedPermanent(filter) => {
                            let kind = counter.ok_or(EngineError::Illegal(
                                "selected counter cost requires a fixed counter kind",
                            ))?;
                            if selected.option_id
                                != crate::engine::counters::counter_option_id(kind)
                                || !self.counter_payment_permanent_matches(
                                    player,
                                    permanent_id,
                                    reference.object_id,
                                    filter,
                                )
                            {
                                return Err(EngineError::Illegal(
                                    "illegal selected counter source",
                                ));
                            }
                            (
                                kind,
                                CounterDebitSource::SelectedPermanent {
                                    ability_source,
                                    filter: filter.clone(),
                                },
                            )
                        }
                    };
                    debits.push(CostDebit::RemoveCounters {
                        object: *reference,
                        kind,
                        count: *count,
                        payment_source: debit_source,
                    });
                }
                AbilityCost::RemoveXStorageCountersFromSource => {
                    let source = self
                        .state
                        .objects
                        .get(&permanent_id)
                        .filter(|object| object.zone == Zone::Battlefield)
                        .ok_or(EngineError::Illegal("storage counter cost source missing"))?;
                    if source.counter_count(CounterKind::Storage) < x_value {
                        return Err(EngineError::Illegal("not enough storage counters"));
                    }
                    debits.push(CostDebit::RemoveCounters {
                        object: rv1::CostObjectRef {
                            object_id: permanent_id,
                            zone_change_generation: self
                                .state
                                .zone_change_generation
                                .get(&permanent_id)
                                .copied()
                                .unwrap_or(0),
                        },
                        kind: CounterKind::Storage,
                        count: x_value,
                        payment_source: CounterDebitSource::Source,
                    });
                }
                AbilityCost::Blight { count } => {
                    expected_selections += 1;
                    let selection = by_index
                        .get(&cost_index)
                        .ok_or(EngineError::Illegal("missing Blight selection"))?;
                    debits.push(self.plan_blight_selection(player, *count, selection)?);
                }
                AbilityCost::PayLife { amount } => {
                    debits.push(CostDebit::Life { amount: *amount });
                }
                // CR 107.3 / 119.4: X = 0 pays no life; the combined life check covers the rest.
                AbilityCost::PayXLife => {
                    if x_value > 0 {
                        debits.push(CostDebit::Life { amount: x_value });
                    }
                }
                AbilityCost::PayCommanderColorIdentityLife => {
                    let amount = self
                        .activated_life_cost(player, std::slice::from_ref(cost))
                        .ok_or(EngineError::Illegal("commander life cost is undefined"))?;
                    if amount > 0 {
                        debits.push(CostDebit::Life { amount });
                    }
                }
                AbilityCost::ReturnUnblockedAttacker => {
                    expected_selections += 1;
                    let selection = by_index
                        .get(&cost_index)
                        .ok_or(EngineError::Illegal("missing Ninjutsu return selection"))?;
                    let Some(Selection::BattlefieldObjects(selected)) =
                        selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "Ninjutsu requires a generation-bound battlefield object",
                        ));
                    };
                    let [object] = selected.objects.as_slice() else {
                        return Err(EngineError::Illegal(
                            "Ninjutsu requires exactly one unblocked attacker",
                        ));
                    };
                    let assignment = self.ninjutsu_return_assignment(player, object).ok_or(
                        EngineError::Illegal("illegal or stale Ninjutsu return selection"),
                    )?;
                    if !consumed.insert(object.object_id) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    let owner = self.state.objects[&object.object_id].owner;
                    debits.push(CostDebit::ReturnUnblockedAttacker {
                        object: *object,
                        owner,
                        assignment,
                    });
                }
                AbilityCost::ReturnTappedCreature => {
                    expected_selections += 1;
                    let selection = by_index.get(&cost_index).ok_or(EngineError::Illegal(
                        "missing tapped-creature return selection",
                    ))?;
                    let Some(Selection::BattlefieldObjects(selected)) =
                        selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "tapped-creature return requires a generation-bound battlefield object",
                        ));
                    };
                    let [object] = selected.objects.as_slice() else {
                        return Err(EngineError::Illegal(
                            "tapped-creature return requires exactly one creature",
                        ));
                    };
                    if !self
                        .tapped_creature_return_candidates(player)
                        .contains(&object.object_id)
                        || self.payment_object_ref(object.object_id) != *object
                    {
                        return Err(EngineError::Illegal(
                            "illegal or stale tapped-creature return selection",
                        ));
                    }
                    if !consumed.insert(object.object_id) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    let owner = self.state.objects[&object.object_id].owner;
                    debits.push(CostDebit::ReturnTappedCreature {
                        object: *object,
                        owner,
                    });
                }
                AbilityCost::Loyalty(printed) => {
                    let object = self
                        .state
                        .objects
                        .get(&permanent_id)
                        .ok_or(EngineError::Illegal("planeswalker missing"))?;
                    if object.zone != Zone::Battlefield || object.controller != player {
                        return Err(EngineError::Illegal(
                            "loyalty cost requires its battlefield source under your control",
                        ));
                    }
                    let delta = self
                        .effective_loyalty_cost(player, permanent_id, *printed)
                        .ok_or(EngineError::Illegal("loyalty cost exceeds numeric limit"))?;
                    if (delta > 0 && !self.can_receive_counters(permanent_id))
                        || (delta < 0
                            && object.counter_count(CounterKind::Loyalty) < delta.unsigned_abs())
                    {
                        return Err(EngineError::Illegal("not enough loyalty counters"));
                    }
                    debits.push(CostDebit::Loyalty {
                        object_id: permanent_id,
                        generation: self
                            .state
                            .zone_change_generation
                            .get(&permanent_id)
                            .copied()
                            .unwrap_or(0),
                        delta,
                    });
                }
                AbilityCost::LoyaltyX => {
                    let object = self
                        .state
                        .objects
                        .get(&permanent_id)
                        .ok_or(EngineError::Illegal("planeswalker missing"))?;
                    if object.zone != Zone::Battlefield || object.controller != player {
                        return Err(EngineError::Illegal(
                            "LoyaltyX requires its battlefield source under your control",
                        ));
                    }
                    let range = self
                        .loyalty_x_range(player, permanent_id)
                        .ok_or(EngineError::Illegal("LoyaltyX has no legal range"))?;
                    let delta = range
                        .delta_for(x_value)
                        .ok_or(EngineError::Illegal("loyalty X is outside the legal range"))?;
                    debits.push(CostDebit::Loyalty {
                        object_id: permanent_id,
                        generation: self
                            .state
                            .zone_change_generation
                            .get(&permanent_id)
                            .copied()
                            .unwrap_or(0),
                        delta,
                    });
                }
                AbilityCost::Tap => {
                    if saw_tap {
                        return Err(EngineError::Illegal("duplicate tap cost"));
                    }
                    self.check_tappable(permanent_id, source_card_id)?;
                    saw_tap = true;
                    debits.push(CostDebit::Tap {
                        object_id: permanent_id,
                        generation: self
                            .state
                            .zone_change_generation
                            .get(&permanent_id)
                            .copied()
                            .unwrap_or(0),
                    });
                }
                AbilityCost::Untap => {
                    if saw_untap {
                        return Err(EngineError::Illegal("duplicate untap cost"));
                    }
                    self.check_untappable_source(permanent_id)?;
                    saw_untap = true;
                    debits.push(CostDebit::UntapGroup {
                        objects: vec![(
                            permanent_id,
                            self.payment_object_ref(permanent_id).zone_change_generation,
                        )],
                    });
                }
                AbilityCost::UntapPermanents { count, filter } => {
                    expected_selections += 1;
                    let Some(selection) = by_index.get(&cost_index) else {
                        return Err(EngineError::Illegal("missing untap cost selection"));
                    };
                    let Some(Selection::BattlefieldObjects(selected)) =
                        selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "untap cost requires battlefield object references",
                        ));
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::announced_untap(
                            self,
                            permanent_id,
                            filter,
                            *count,
                            costs.contains(&AbilityCost::Untap),
                        ),
                        &selected.objects,
                    )?);
                    for selected in &selected.objects {
                        if !consumed.insert(selected.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
                AbilityCost::TapPermanents {
                    constraint,
                    filter,
                    exclude_source,
                } => {
                    expected_selections += 1;
                    let Some(selection) = by_index.get(&cost_index) else {
                        return Err(EngineError::Illegal("missing tap cost selection"));
                    };
                    let Some(Selection::BattlefieldObjects(selected)) =
                        selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "tap cost requires battlefield object references",
                        ));
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::announced_tap(
                            Some(permanent_id),
                            filter,
                            ObjectPaymentDemand {
                                constraint: *constraint,
                                keyword,
                            },
                            (*exclude_source).then(|| self.payment_object_ref(permanent_id)),
                            None,
                        ),
                        &selected.objects,
                    )?);
                    for selected in &selected.objects {
                        if !consumed.insert(selected.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
                AbilityCost::Mana(cost) | AbilityCost::Waterbend(cost) => {
                    if matches!(costs[cost_index], AbilityCost::Waterbend(_)) {
                        if waterbend_limit.is_some() {
                            return Err(EngineError::Illegal("multiple Waterbend components"));
                        }
                        waterbend_limit = Some(super::waterbend::generic_component(cost)?);
                        debits.push(CostDebit::Waterbend);
                    } else {
                        if saw_mana {
                            return Err(EngineError::Illegal("multiple mana cost components"));
                        }
                        saw_mana = true;
                    }
                    mana_cost.pips.extend(cost.pips.iter().cloned());
                }
                AbilityCost::Discard | AbilityCost::DiscardCard { .. } => {
                    expected_selections += 1;
                    let Some(selection) = by_index.get(&cost_index) else {
                        return Err(EngineError::Illegal("missing discard cost selection"));
                    };
                    let Some(Selection::HandIndex(hand_index)) = selection.selection else {
                        return Err(EngineError::Illegal("discard cost requires a hand card"));
                    };
                    let oid = self.state.players[idx]
                        .hand
                        .get(hand_index as usize)
                        .copied()
                        .ok_or(EngineError::Illegal("invalid discard hand slot"))?;
                    if !consumed.insert(oid) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    let component = match costs[cost_index] {
                        AbilityCost::DiscardCard { filter } => {
                            ObjectPaymentComponent::discard_filtered(filter)
                        }
                        _ => ObjectPaymentComponent::discard(None),
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        component,
                        &[self.payment_object_ref(oid)],
                    )?);
                }
                AbilityCost::DiscardSelf => {
                    if !consumed.insert(permanent_id) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::discard(None),
                        &[self.payment_object_ref(permanent_id)],
                    )?);
                }
                AbilityCost::ExileSelf => {
                    if !consumed.insert(permanent_id) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    let object = &self.state.objects[&permanent_id];
                    let source_zone = match object.zone {
                        Zone::Battlefield
                            if object.controller == player
                                && self.state.players[idx].battlefield.contains(&permanent_id) =>
                        {
                            AbilitySourceZone::Battlefield
                        }
                        Zone::Graveyard
                            if object.owner == player
                                && self.state.players[idx].graveyard.contains(&permanent_id) =>
                        {
                            AbilitySourceZone::Graveyard
                        }
                        _ => {
                            return Err(EngineError::Illegal(
                                "self-exile cost source is not in its payable zone",
                            ));
                        }
                    };
                    debits.push(CostDebit::Exile {
                        object_id: permanent_id,
                        generation: self
                            .state
                            .zone_change_generation
                            .get(&permanent_id)
                            .copied()
                            .unwrap_or(0),
                        owner: object.owner,
                        source_zone,
                    });
                }
                AbilityCost::SacrificeSelf => {
                    if !consumed.insert(permanent_id) {
                        return Err(EngineError::Illegal("one object cannot pay two costs"));
                    }
                    let reference = self.payment_object_ref(permanent_id);
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::Sacrifice {
                            count: 1,
                            filter: PermanentPaymentFilter::Controlled,
                            only_source: Some(reference),
                        },
                        &[reference],
                    )?);
                }
                AbilityCost::SacrificePermanent { filter, count } => {
                    expected_selections += 1;
                    let Some(selection) = by_index.get(&cost_index) else {
                        return Err(EngineError::Illegal("missing sacrifice cost selection"));
                    };
                    let objects = match selection.selection.as_ref() {
                        Some(Selection::PermanentId(oid)) if *count == 1 => {
                            vec![self.payment_object_ref(*oid)]
                        }
                        Some(Selection::BattlefieldObjects(selected)) if *count > 1 => {
                            selected.objects.clone()
                        }
                        _ => {
                            return Err(EngineError::Illegal(
                                "sacrifice cost requires its exact battlefield cohort",
                            ))
                        }
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::announced_sacrifice(
                            Some(permanent_id),
                            filter,
                            *count,
                        ),
                        &objects,
                    )?);
                    for object in objects {
                        if !consumed.insert(object.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
                AbilityCost::ExileGraveyardCards {
                    constraint,
                    filter,
                    exclude_source,
                } => {
                    expected_selections += 1;
                    let Some(selection) = by_index.get(&cost_index) else {
                        return Err(EngineError::Illegal(
                            "missing graveyard-card cost selection",
                        ));
                    };
                    let Some(Selection::GraveyardObjects(selected)) = selection.selection.as_ref()
                    else {
                        return Err(EngineError::Illegal(
                            "graveyard-card cost requires generation-bound object references",
                        ));
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::announced_graveyard_exile(
                            self.payment_object_ref(permanent_id),
                            *constraint,
                            filter,
                            *exclude_source,
                        ),
                        &selected.objects,
                    )?);
                    for selected in &selected.objects {
                        if !consumed.insert(selected.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
                AbilityCost::CollectEvidence { minimum } => {
                    expected_selections += 1;
                    let Some(Selection::GraveyardObjects(selected)) = by_index
                        .get(&cost_index)
                        .and_then(|selection| selection.selection.as_ref())
                    else {
                        return Err(EngineError::Illegal(
                            "collect evidence requires generation-bound graveyard cards",
                        ));
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::CollectEvidence {
                            minimum: *minimum,
                            excluded: None,
                        },
                        &selected.objects,
                    )?);
                    for selected in &selected.objects {
                        if !consumed.insert(selected.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
                AbilityCost::CraftMaterials(materials) => {
                    expected_selections += 1;
                    let Some(Selection::PublicObjects(selected)) = by_index
                        .get(&cost_index)
                        .and_then(|selection| selection.selection.as_ref())
                    else {
                        return Err(EngineError::Illegal(
                            "craft materials require generation-bound object references",
                        ));
                    };
                    debits.push(self.plan_object_payment(
                        player,
                        ObjectPaymentComponent::ExileCraftMaterials {
                            materials: materials.clone(),
                            source: self.payment_object_ref(permanent_id),
                        },
                        &selected.objects,
                    )?);
                    for selected in &selected.objects {
                        if !consumed.insert(selected.object_id) {
                            return Err(EngineError::Illegal("one object cannot pay two costs"));
                        }
                    }
                }
            }
        }
        if selections.len() != expected_selections {
            return Err(EngineError::Illegal("unexpected cost selection"));
        }
        if !restricted_mana.is_empty()
            && !saw_mana
            && waterbend_limit.is_none()
            && extra_generic == 0
        {
            return Err(EngineError::Illegal(
                "restricted mana supplied for an ability with no mana cost",
            ));
        }

        let (mana_cost, extra_generic, generic_reduction) = super::apply_activated_mana_reduction(
            &mana_cost,
            extra_generic,
            x_value,
            flex_payments,
            mana_reduction,
        )?;
        if waterbend_limit.is_some() {
            waterbend_limit = Some(super::waterbend::generic_component(&mana_cost)?);
        }

        Ok(PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Ability,
                player,
                player_idx: idx,
                debits,
                cast_cost_receipts: vec![],
            },
            waterbend_limit,
            mana: mana_cost,
            x_value,
            extra_mana: FixedMana::generic(extra_generic),
            reduction: FixedMana::generic(generic_reduction),
            flex_payments: flex_payments.to_vec(),
            restricted_mana: restricted_mana.to_vec(),
            eligible_restricted_mana,
        })
    }

    pub(in crate::engine) fn commit_cost_transaction(
        &mut self,
        plan: CostTransactionPlan,
    ) -> Result<CostPaymentReceipt, EngineError> {
        let plan = self.prepare_cost_transaction_commit(plan)?;
        self.commit_prevalidated_cost_transaction(plan, None)
    }

    pub(in crate::engine) fn commit_cost_transaction_with_counter_placements(
        &mut self,
        plan: CostTransactionPlan,
        placements: Vec<super::super::replacement::ProposedCounterPlacement>,
    ) -> Result<CostPaymentReceipt, EngineError> {
        let plan = self.prepare_cost_transaction_commit(plan)?;
        self.validate_resolved_cost_counter_placements(&plan, &placements)?;
        self.commit_prevalidated_cost_transaction(plan, Some(placements))
    }

    fn prepare_cost_counter_placements(
        &mut self,
        plan: &CostTransactionPlan,
    ) -> Result<Vec<super::super::replacement::ProposedCounterPlacement>, EngineError> {
        let mut proposals = Vec::new();
        for cost in plan.counter_placement_costs() {
            let mut proposal = self
                .proposed_object_counter_placement(
                    plan.player,
                    cost.object_id,
                    [(cost.kind, cost.count)],
                    super::super::continuous::CounterPlacementOrigin::Cost,
                )
                .ok_or(EngineError::Illegal("counter cost recipient became stale"))?;
            proposal.cost_debit_index = Some(cost.debit_index);
            proposals.push(proposal);
        }
        let (batch, candidates) = self.prepare_counter_placement_batch(proposals)?;
        if candidates.is_some() {
            return Err(EngineError::Illegal(
                "counter cost replacement order needs a payment continuation",
            ));
        }
        Ok(batch.events)
    }

    pub(in crate::engine) fn prepare_cost_transaction_commit(
        &self,
        plan: CostTransactionPlan,
    ) -> Result<CostTransactionPlan, EngineError> {
        let (plan, permission) = self.prepare_cost_transaction_commit_with_permission(plan)?;
        if permission == CostPermissionStatus::MissingManaPermission {
            return Err(EngineError::Illegal("cost transaction became stale"));
        }
        Ok(plan)
    }

    pub(in crate::engine) fn validate_aggregate_preview_resources(
        &self,
        prepared: &PreparedPaymentCosts,
        mana: ManaPaymentPlan,
    ) -> Result<(), EngineError> {
        let mut transaction = prepared.transaction.clone();
        transaction.debits.push(CostDebit::Mana(mana));
        self.prepare_cost_transaction_commit(transaction)?;
        Ok(())
    }

    pub(in crate::engine) fn prepare_cost_transaction_commit_with_permission(
        &self,
        mut plan: CostTransactionPlan,
    ) -> Result<(CostTransactionPlan, CostPermissionStatus), EngineError> {
        let mut debits = Vec::new();
        for debit in plan.debits {
            match debit {
                CostDebit::Objects(payment) => {
                    payment
                        .component
                        .validate(self, plan.player, &payment.objects)
                        .map_err(|_| EngineError::Illegal("cost transaction became stale"))?;
                    debits.push(self.object_payment_debit(payment)?);
                }
                debit => debits.push(debit),
            }
        }
        plan.debits = debits;
        Self::order_cost_debits_for_commit(&mut plan);
        let permission = self.revalidate_cost_transaction(&plan)?;
        Ok((plan, permission))
    }

    fn order_cost_debits_for_commit(plan: &mut CostTransactionPlan) {
        if plan.debits.iter().any(|debit| {
            matches!(
                debit,
                CostDebit::Blight { .. } | CostDebit::RemoveCounters { .. }
            )
        }) {
            plan.debits.sort_by_key(|debit| {
                matches!(
                    debit,
                    CostDebit::SacrificeGroup { .. }
                        | CostDebit::Exile { .. }
                        | CostDebit::ExileGroup { .. }
                        | CostDebit::MovePermanent { .. }
                        | CostDebit::ExileHandCard { .. }
                        | CostDebit::Discard { .. }
                        | CostDebit::PutHandCardOnLibraryBottom { .. }
                )
            });
        }
    }

    pub(in crate::engine) fn commit_prevalidated_cost_transaction(
        &mut self,
        mut plan: CostTransactionPlan,
        resolved_counter_placements: Option<
            Vec<super::super::replacement::ProposedCounterPlacement>,
        >,
    ) -> Result<CostPaymentReceipt, EngineError> {
        Self::order_cost_debits_for_commit(&mut plan);
        let resolved_counter_placements = match resolved_counter_placements {
            Some(placements) => Some(placements),
            None if !plan.counter_placement_costs().is_empty() => {
                Some(self.prepare_cost_counter_placements(&plan)?)
            }
            None => None,
        };
        if resolved_counter_placements.is_none() && !plan.counter_placement_costs().is_empty() {
            return Err(EngineError::Illegal(
                "counter placement cost requires a resolved counter-placement batch",
            ));
        }
        if let Some(placements) = resolved_counter_placements.as_ref() {
            self.validate_resolved_cost_counter_placements(&plan, placements)?;
        }
        let mut placement_by_debit = resolved_counter_placements
            .unwrap_or_default()
            .into_iter()
            .map(|placement| (placement.cost_debit_index.unwrap_or(usize::MAX), placement))
            .collect::<BTreeMap<_, _>>();

        let mut payment = CostPaymentReceipt {
            blight_receipts: vec![],
            move_events: vec![],
            trigger_events: vec![],
            sacrificed: vec![],
            paid_card_costs: vec![],
            life_paid: 0,
            phyrexian_symbols_paid_with_life: 0,
            mana_spent: 0,
            mana_colors_spent: Default::default(),
            expend_triggers: vec![],
            restricted_mana_spent: vec![],
            snow_mana_spent: 0,
            cast_cost_receipts: plan.cast_cost_receipts,
            returned_attacker_assignment: None,
            sneak_returned_name: None,
            counter_replacement_logs: Vec::new(),
            tapped_groups: Vec::new(),
        };
        for (debit_index, debit) in plan.debits.into_iter().enumerate() {
            let collects_evidence = matches!(
                &debit,
                CostDebit::ExileGroup { component, .. }
                    if matches!(**component, ObjectPaymentComponent::CollectEvidence { .. })
            );
            let zones = matches!(
                &debit,
                CostDebit::Exile { .. }
                    | CostDebit::ExileGroup { .. }
                    | CostDebit::SacrificeGroup { .. }
                    | CostDebit::ReturnUnblockedAttacker { .. }
                    | CostDebit::ReturnTappedCreature { .. }
                    | CostDebit::MovePermanent { .. }
                    | CostDebit::ExileHandCard { .. }
            )
            .then(|| self.snapshot_zone_event());
            match debit {
                CostDebit::Objects(_) => {
                    unreachable!("object requirements were lowered before commit")
                }
                CostDebit::Waterbend => {
                    self.state
                        .turn_history
                        .current
                        .player_mut(plan.player)
                        .bends[crate::state::BendKind::Water as usize] = true;
                    payment.trigger_events.push(GameEvent::Bent {
                        player: plan.player,
                    });
                }
                CostDebit::RemoveCounters {
                    object,
                    kind,
                    count,
                    ..
                } => {
                    self.remove_counters(object.object_id, kind, count);
                }
                CostDebit::Blight { object, count } => {
                    let placement =
                        placement_by_debit
                            .remove(&debit_index)
                            .ok_or(EngineError::Illegal(
                                "Blight cost has no resolved counter placement",
                            ))?;
                    self.commit_resolved_cost_counter_placement(&placement, &mut payment);
                    let receipt = crate::state::BlightReceipt {
                        player: plan.player,
                        count,
                        creature: Some(TriggerObjectRef {
                            object_id: object.object_id,
                            zone_change_generation: object.zone_change_generation,
                            controller_at_event: plan.player,
                        }),
                    };
                    payment.trigger_events.push(GameEvent::Blighted(receipt));
                    payment.blight_receipts.push(receipt);
                }
                CostDebit::Loyalty {
                    object_id,
                    generation: _,
                    delta,
                } => {
                    if delta > 0 {
                        let placement = placement_by_debit
                            .remove(&debit_index)
                            .expect("validated counter placement cost");
                        self.commit_resolved_cost_counter_placement(&placement, &mut payment);
                        self.reconcile_combat_characteristics(&mut payment.move_events);
                        continue;
                    }
                    let object = self
                        .state
                        .objects
                        .get_mut(&object_id)
                        .expect("prevalidated loyalty source must commit");
                    if delta < 0 {
                        let current = object.counter_count(CounterKind::Loyalty);
                        object.set_counter(
                            CounterKind::Loyalty,
                            current.saturating_sub(delta.unsigned_abs()),
                        );
                    }
                }
                CostDebit::Tap { object_id, .. } => {
                    payment
                        .trigger_events
                        .extend(self.tap_permanents(plan.player, &[object_id]));
                }
                CostDebit::TapGroup {
                    objects,
                    demand,
                    cast_cost_kind,
                    ..
                } => {
                    let ids = objects.iter().map(|(oid, _)| *oid).collect::<Vec<_>>();
                    if demand.is_some() {
                        for &oid in &ids {
                            payment.paid_card_costs.push(PaidCardCost::Tap {
                                object_id: oid,
                                card_name: object_display_name(&self.state, self.registry, oid),
                                result: card_result_entry(
                                    &self.state,
                                    self.registry,
                                    CardResultAction::Tap,
                                    plan.player,
                                    oid,
                                ),
                            });
                        }
                    }
                    let tapped_events =
                        self.tap_permanents_for_cast_cost(plan.player, &ids, cast_cost_kind);
                    payment.tapped_groups.push(
                        objects
                            .into_iter()
                            .filter(|(oid, _)| {
                                tapped_events.iter().any(|event| {
                                    matches!(event, GameEvent::BecameTapped { object, .. }
                                        if object.object_id == *oid)
                                })
                            })
                            .collect(),
                    );
                    payment.trigger_events.extend(tapped_events);
                }
                CostDebit::UntapGroup { objects } => {
                    let ids = objects.iter().map(|(oid, _)| *oid).collect::<Vec<_>>();
                    super::super::prepare_and_commit_untaps(self, &ids);
                }
                CostDebit::Mana(mana) => {
                    let spent = mana.mana_spent();
                    payment.mana_spent += spent;
                    payment.mana_colors_spent.union(mana.colors_spent());
                    payment.life_paid += mana.life_cost;
                    payment.phyrexian_symbols_paid_with_life +=
                        mana.phyrexian_symbols_paid_with_life;
                    payment.snow_mana_spent += mana.snow_spent();
                    payment
                        .restricted_mana_spent
                        .extend(mana.restricted_spent());
                    commit_mana_payment(&mut self.state, plan.player_idx, mana);
                    if plan.purpose == CostPurpose::Spell {
                        let event = self.record_spell_mana_spent(plan.player, spent);
                        // Mana is the first spell debit, so capture before later sacrifices.
                        // Stage only after casting completes, with every other waiting trigger.
                        payment
                            .expend_triggers
                            .extend(self.collect_event_triggers(&[event]));
                    }
                }
                CostDebit::Life { amount } => {
                    crate::engine::history::commit_life_change(
                        &mut self.state,
                        plan.player_idx,
                        -(amount as i32),
                    );
                    payment.life_paid += amount;
                }
                CostDebit::Discard {
                    object_id: oid,
                    owner,
                    ..
                } => {
                    let (card_name, moved) = crate::engine::resolution::perform_discard(
                        self,
                        owner,
                        oid,
                        crate::state::DiscardCause::Cost,
                        &mut payment.move_events,
                    )
                    .expect("prevalidated discard cost must commit");
                    payment.move_events.push(moved);
                    let paid_cost = PaidCardCost::Discard {
                        object_id: oid,
                        card_name,
                        result: card_result_entry(
                            &self.state,
                            self.registry,
                            CardResultAction::Discard,
                            owner,
                            oid,
                        ),
                    };
                    debug_assert_eq!(paid_cost.object_id(), oid);
                    payment.paid_card_costs.push(paid_cost);
                }
                CostDebit::PutHandCardOnLibraryBottom {
                    object_id: oid,
                    owner,
                    destination,
                    ..
                } => {
                    crate::engine::resolution::move_object_to_zone(
                        &mut self.state,
                        self.registry,
                        oid,
                        destination,
                        None,
                    )
                    .expect("prevalidated hand-card bottom cost must commit");
                    payment.move_events.push(permanent_moved_event(
                        &self.state,
                        oid,
                        owner,
                        match destination {
                            Zone::Library => rv1::permanent_moved::Destination::Library,
                            Zone::Command => rv1::permanent_moved::Destination::Command,
                            _ => unreachable!("validated hand-bottom destination"),
                        },
                    ));
                    payment
                        .paid_card_costs
                        .push(PaidCardCost::PutOnLibraryBottom {
                            object_id: oid,
                            destination,
                            result: card_result_entry(
                                &self.state,
                                self.registry,
                                CardResultAction::PutOnLibraryBottom,
                                owner,
                                oid,
                            ),
                        });
                }
                CostDebit::Exile {
                    object_id, owner, ..
                } => self.commit_exile_costs(&mut payment, zones.as_ref(), &[(object_id, owner)]),
                CostDebit::ExileGroup { objects, .. } => {
                    let objects = objects
                        .into_iter()
                        .map(|(object, owner)| (object.object_id, owner))
                        .collect::<Vec<_>>();
                    self.commit_exile_costs(&mut payment, zones.as_ref(), &objects);
                }
                CostDebit::SacrificeGroup { objects } => {
                    // Capture all members after preceding nondeparture debits, before any group
                    // member moves. Static-source departure cannot alter another member's LKI.
                    let captured: Vec<_> = objects
                        .into_iter()
                        .map(|(planned, owner)| {
                            let oid = planned.source.object_id;
                            let snapshot = self
                                .sacrifice_snapshot(oid)
                                .expect("prevalidated sacrifice source");
                            let name = object_display_name(&self.state, self.registry, oid);
                            let result = card_result_entry(
                                &self.state,
                                self.registry,
                                CardResultAction::Sacrifice,
                                owner,
                                oid,
                            );
                            (snapshot, owner, name, result)
                        })
                        .collect();
                    let ids: Vec<_> = captured
                        .iter()
                        .map(|(snapshot, _, _, _)| snapshot.source.object_id)
                        .collect();
                    let died = sacrifice_permanents(&mut self.state, self.registry, &ids)?;
                    for ((mut snapshot, owner, card_name, result), died) in
                        captured.into_iter().zip(died)
                    {
                        let oid = snapshot.source.object_id;
                        snapshot.died = died;
                        payment.sacrificed.push(snapshot);
                        payment.move_events.push(permanent_moved_event(
                            &self.state,
                            oid,
                            owner,
                            rv1::permanent_moved::Destination::Graveyard,
                        ));
                        payment.paid_card_costs.push(PaidCardCost::Sacrifice {
                            object_id: oid,
                            card_name,
                            result,
                        });
                    }
                }
                CostDebit::ReturnUnblockedAttacker {
                    object,
                    owner,
                    assignment,
                } => {
                    let oid = object.object_id;
                    let returned_name = object_display_name(&self.state, self.registry, oid);
                    if let Some(source) = zones.as_ref().and_then(|snapshot| snapshot.source(oid)) {
                        payment
                            .trigger_events
                            .push(GameEvent::LeavesBattlefield { source });
                    }
                    move_object_to_zone(&mut self.state, self.registry, oid, Zone::Hand, None)
                        .expect("prevalidated returned-attacker cost must commit");
                    payment.move_events.push(permanent_moved_event(
                        &self.state,
                        oid,
                        owner,
                        rv1::permanent_moved::Destination::Hand,
                    ));
                    self.remove_combat_participants(&[oid], &mut payment.move_events);
                    payment.returned_attacker_assignment = Some(assignment);
                    payment.sneak_returned_name = Some(returned_name);
                }
                CostDebit::ReturnTappedCreature { object, owner } => {
                    let oid = object.object_id;
                    if let Some(source) = zones.as_ref().and_then(|snapshot| snapshot.source(oid)) {
                        payment
                            .trigger_events
                            .push(GameEvent::LeavesBattlefield { source });
                    }
                    move_object_to_zone(&mut self.state, self.registry, oid, Zone::Hand, None)
                        .expect("prevalidated tapped-creature cost must commit");
                    payment.move_events.push(permanent_moved_event(
                        &self.state,
                        oid,
                        owner,
                        rv1::permanent_moved::Destination::Hand,
                    ));
                }
                CostDebit::MovePermanent {
                    object,
                    owner,
                    destination,
                } => {
                    let oid = object.object_id;
                    if destination == Zone::Exile {
                        self.commit_exile_costs(&mut payment, zones.as_ref(), &[(oid, owner)]);
                    } else {
                        if let Some(source) =
                            zones.as_ref().and_then(|snapshot| snapshot.source(oid))
                        {
                            payment
                                .trigger_events
                                .push(GameEvent::LeavesBattlefield { source });
                        }
                        move_object_to_zone(&mut self.state, self.registry, oid, destination, None)
                            .expect("prevalidated returned-permanent cost must commit");
                        payment.move_events.push(permanent_moved_event(
                            &self.state,
                            oid,
                            owner,
                            rv1::permanent_moved::Destination::Hand,
                        ));
                        self.remove_combat_participants(&[oid], &mut payment.move_events);
                    }
                }
                CostDebit::ExileHandCard {
                    object_id, owner, ..
                } => self.commit_exile_costs(&mut payment, zones.as_ref(), &[(object_id, owner)]),
                CostDebit::ObserveHand { .. }
                | CostDebit::ObservePermanent { .. }
                | CostDebit::ObserveExile { .. } => {}
            }
            if let Some(zones) = zones {
                payment.trigger_events.push(self.finish_zone_event(zones));
            }
            if collects_evidence {
                payment.trigger_events.push(GameEvent::EvidenceCollected {
                    player: plan.player,
                });
            }
            self.reconcile_combat_characteristics(&mut payment.move_events);
        }
        // The linked record names the card's incarnation in exile, not the one that paid.
        for object in payment
            .cast_cost_receipts
            .iter_mut()
            .flat_map(|receipt| &mut receipt.objects)
        {
            if let CastCostObjectReceipt::Exiled {
                object_id,
                zone_change_generation,
                ..
            } = object
            {
                *zone_change_generation = self
                    .state
                    .objects
                    .get(object_id)
                    .filter(|object| object.zone == Zone::Exile)
                    .map(|_| self.payment_object_ref(*object_id).zone_change_generation);
            }
        }
        Ok(payment)
    }

    fn exiled_cost_object_receipt(&self, object_id: ObjectId) -> CastCostObjectReceipt {
        CastCostObjectReceipt::Exiled {
            object_id,
            zone_change_generation: None,
            card_id: self.state.objects[&object_id].card_id.clone(),
            card_name: object_display_name(&self.state, self.registry, object_id),
        }
    }

    fn commit_resolved_cost_counter_placement(
        &mut self,
        placement: &super::super::replacement::ProposedCounterPlacement,
        payment: &mut CostPaymentReceipt,
    ) {
        let (object_id, zone_change_generation) = match &placement.recipient {
            super::super::replacement::CounterPlacementRecipient::Object {
                object_id,
                zone_change_generation,
            } => (*object_id, *zone_change_generation),
            super::super::replacement::CounterPlacementRecipient::EnteringObject { .. } => {
                unreachable!("validated counter cost targets an existing permanent")
            }
            super::super::replacement::CounterPlacementRecipient::Player { .. } => {
                unreachable!("validated counter cost targets a permanent")
            }
        };
        for replacement in &placement.applied_replacements {
            let name = self.replacement_object_display_name(replacement.source_object_id, None);
            payment
                .counter_replacement_logs
                .push(format!("{name}'s counter replacement effect is applied."));
        }
        let Some(kind) = placement.original_counters.keys().next().copied() else {
            unreachable!("validated cost placement contains one counter kind");
        };
        let count = placement.counters.get(&kind).copied().unwrap_or(0);
        if count == 0 {
            return;
        }
        let before = self.state.objects[&object_id].counter_count(kind);
        self.state
            .objects
            .get_mut(&object_id)
            .expect("validated counter-cost recipient")
            .add_counters(kind, count, self.state.command_index);
        let after = self.state.objects[&object_id].counter_count(kind);
        let placed = after.saturating_sub(before);
        if placed == 0 {
            return;
        }
        let controller = self.controller_of(object_id).unwrap_or(placement.actor);
        payment.trigger_events.push(GameEvent::CountersPlaced {
            actor: placement.actor,
            object: TriggerObjectRef {
                object_id,
                zone_change_generation,
                controller_at_event: controller,
            },
            kind,
            before,
            after,
            read_ahead_entry: false,
        });
    }

    /// Exile everything one cost instruction exiles. Every permanent among them leaves the
    /// battlefield at the same time, so all are observed as they last existed there (CR 603.10a).
    fn commit_exile_costs(
        &mut self,
        payment: &mut CostPaymentReceipt,
        zones: Option<&super::super::zone_events::ZoneEventSnapshot>,
        objects: &[(ObjectId, PlayerId)],
    ) {
        payment.trigger_events.extend(
            objects
                .iter()
                .filter_map(|(oid, _)| zones?.source(*oid))
                .map(|source| GameEvent::LeavesBattlefield { source }),
        );
        for &(oid, owner) in objects {
            self.commit_exile_cost(payment, oid, owner);
        }
        let ids = objects.iter().map(|(oid, _)| *oid).collect::<Vec<_>>();
        self.remove_combat_participants(&ids, &mut payment.move_events);
    }

    fn commit_exile_cost(
        &mut self,
        payment: &mut CostPaymentReceipt,
        oid: ObjectId,
        owner: PlayerId,
    ) {
        let card_name = object_display_name(&self.state, self.registry, oid);
        let input_zone = self.state.objects[&oid].zone;
        let input_generation = self.payment_object_ref(oid).zone_change_generation;
        crate::engine::resolution::move_object_to_zone(
            &mut self.state,
            self.registry,
            oid,
            Zone::Exile,
            None,
        )
        .expect("prevalidated exile cost must commit");
        payment.move_events.push(permanent_moved_event(
            &self.state,
            oid,
            owner,
            rv1::permanent_moved::Destination::Exile,
        ));
        payment.paid_card_costs.push(PaidCardCost::Exile {
            object_id: oid,
            card_name,
            result: committed_card_result_entry(
                &self.state,
                self.registry,
                CardResultAction::Exile,
                owner,
                oid,
                input_zone,
                input_generation,
            )
            .expect("a committed exile cost keeps its object"),
        });
    }

    fn self_exile_current(
        &self,
        plan: &CostTransactionPlan,
        oid: ObjectId,
        generation: u64,
        owner: PlayerId,
        source_zone: AbilitySourceZone,
    ) -> bool {
        let in_expected_zone = self.state.objects.get(&oid).is_some_and(|object| {
            object.owner == owner
                && match source_zone {
                    AbilitySourceZone::Battlefield => {
                        object.zone == Zone::Battlefield
                            && object.controller == plan.player
                            && self.state.players[plan.player_idx]
                                .battlefield
                                .contains(&oid)
                    }
                    AbilitySourceZone::Graveyard => {
                        object.zone == Zone::Graveyard
                            && owner == plan.player
                            && self.state.players[plan.player_idx].graveyard.contains(&oid)
                    }
                    AbilitySourceZone::Hand | AbilitySourceZone::Exile => false,
                }
        });
        in_expected_zone
            && self
                .state
                .zone_change_generation
                .get(&oid)
                .copied()
                .unwrap_or(0)
                == generation
    }

    fn revalidate_cost_transaction(
        &self,
        plan: &CostTransactionPlan,
    ) -> Result<CostPermissionStatus, EngineError> {
        if self.state.player_idx(plan.player) != Some(plan.player_idx) {
            return Err(EngineError::Illegal("cost transaction player changed"));
        }
        let mut consumed = HashSet::new();
        let mut tapped = HashSet::new();
        let mut counter_demands = Vec::new();
        let total_life_payment = plan.debits.iter().try_fold(0u64, |total, debit| {
            let amount = match debit {
                CostDebit::Mana(mana) => u64::from(mana.life_cost),
                CostDebit::Life { amount } => u64::from(*amount),
                _ => 0,
            };
            total.checked_add(amount).ok_or(EngineError::Illegal(
                "combined life payment exceeds supported range",
            ))
        })?;
        if total_life_payment > 0
            && u64::try_from(self.state.players[plan.player_idx].life)
                .map_or(true, |life| total_life_payment > life)
        {
            return Err(EngineError::Illegal("not enough life to pay all costs"));
        }
        for debit in &plan.debits {
            // A tap followed by a sacrifice is legal; two taps or two departures are not.
            let unique = match debit {
                CostDebit::Discard { object_id, .. }
                | CostDebit::PutHandCardOnLibraryBottom { object_id, .. }
                | CostDebit::Exile { object_id, .. } => consumed.insert(*object_id),
                CostDebit::SacrificeGroup { objects } => objects
                    .iter()
                    .all(|(snapshot, _)| consumed.insert(snapshot.source.object_id)),
                CostDebit::ReturnUnblockedAttacker { object, .. } => {
                    consumed.insert(object.object_id)
                }
                CostDebit::ReturnTappedCreature { object, .. }
                | CostDebit::MovePermanent { object, .. } => consumed.insert(object.object_id),
                CostDebit::ExileHandCard { object_id, .. } => consumed.insert(*object_id),
                CostDebit::ExileGroup { objects, .. } => objects
                    .iter()
                    .all(|(object, _)| consumed.insert(object.object_id)),
                CostDebit::Tap { object_id, .. } => tapped.insert(*object_id),
                CostDebit::TapGroup { objects, .. } | CostDebit::UntapGroup { objects } => {
                    objects.iter().all(|(oid, _)| tapped.insert(*oid))
                }
                _ => true,
            };
            if !unique {
                return Err(EngineError::Illegal(
                    "one object cannot pay two consuming or tap-state costs",
                ));
            }
            let valid = match debit {
                CostDebit::Objects(_) => {
                    unreachable!("object requirements were lowered before validation")
                }
                CostDebit::Waterbend => true,
                CostDebit::RemoveCounters {
                    object,
                    kind,
                    count,
                    payment_source,
                } => {
                    let source_valid = match payment_source {
                        CounterDebitSource::Source => {
                            self.state.objects.get(&object.object_id).is_some_and(|o| {
                                o.zone == Zone::Battlefield && o.controller == plan.player
                            })
                        }
                        CounterDebitSource::SelectedPermanent {
                            ability_source,
                            filter,
                        } => {
                            self.state
                                .zone_change_generation
                                .get(&ability_source.object_id)
                                .copied()
                                .unwrap_or(0)
                                == ability_source.zone_change_generation
                                && self.counter_payment_permanent_matches(
                                    plan.player,
                                    ability_source.object_id,
                                    object.object_id,
                                    filter,
                                )
                        }
                        CounterDebitSource::AggregatePermanent {
                            ability_source,
                            filter,
                        } => self.aggregate_counter_permanent_matches(
                            plan.player,
                            *ability_source,
                            object.object_id,
                            filter,
                        ),
                    };
                    let generation_matches = self
                        .state
                        .zone_change_generation
                        .get(&object.object_id)
                        .copied()
                        .unwrap_or(0)
                        == object.zone_change_generation;
                    if source_valid && generation_matches {
                        let key = super::super::counters::CounterInventoryKey {
                            object_id: object.object_id,
                            zone_change_generation: object.zone_change_generation,
                            kind: *kind,
                        };
                        if matches!(
                            payment_source,
                            CounterDebitSource::AggregatePermanent { .. }
                        ) {
                            counter_demands.push(super::super::counters::CounterDemand::Split {
                                count: *count,
                                candidates: vec![key],
                            });
                        } else {
                            counter_demands.push(super::super::counters::CounterDemand::Whole {
                                count: *count,
                                candidates: vec![key],
                            });
                        }
                    }
                    source_valid && generation_matches
                }
                CostDebit::Blight { object, count } => {
                    self.validate_blight(plan.player, *count, object).is_ok()
                }
                CostDebit::Loyalty {
                    object_id,
                    generation,
                    delta,
                } => {
                    if *delta < 0 {
                        counter_demands.push(super::super::counters::CounterDemand::Whole {
                            count: delta.unsigned_abs(),
                            candidates: vec![super::super::counters::CounterInventoryKey {
                                object_id: *object_id,
                                zone_change_generation: *generation,
                                kind: CounterKind::Loyalty,
                            }],
                        });
                    }
                    (*delta <= 0 || self.can_receive_counters(*object_id))
                        && self.state.objects.get(object_id).is_some_and(|object| {
                            object.zone == Zone::Battlefield
                                && object.controller == plan.player
                                && (*delta >= 0
                                    || object.counter_count(CounterKind::Loyalty)
                                        >= delta.unsigned_abs())
                        })
                        && self
                            .state
                            .zone_change_generation
                            .get(object_id)
                            .copied()
                            .unwrap_or(0)
                            == *generation
                }
                CostDebit::Mana(mana) => {
                    mana_payment_still_valid(&self.state, plan.player_idx, mana)
                }
                CostDebit::Life { amount } => *amount > 0 && *amount <= i32::MAX as u32,
                CostDebit::Tap {
                    object_id,
                    generation,
                } => {
                    self.state
                        .objects
                        .get(object_id)
                        .is_some_and(|object| object.zone == Zone::Battlefield && !object.tapped)
                        && self
                            .state
                            .zone_change_generation
                            .get(object_id)
                            .copied()
                            .unwrap_or(0)
                            == *generation
                }
                CostDebit::TapGroup {
                    objects, demand, ..
                } => {
                    let refs = objects
                        .iter()
                        .map(|(object_id, zone_change_generation)| rv1::CostObjectRef {
                            object_id: *object_id,
                            zone_change_generation: *zone_change_generation,
                        })
                        .collect::<Vec<_>>();
                    demand
                        .is_none_or(|demand| self.object_payment_selection_satisfies(demand, &refs))
                        && objects.iter().all(|(oid, generation)| {
                            self.state.objects.get(oid).is_some_and(|object| {
                                object.zone == Zone::Battlefield
                                    && !object.tapped
                                    && object.controller == plan.player
                            }) && self.payment_object_ref(*oid).zone_change_generation
                                == *generation
                        })
                }
                CostDebit::UntapGroup { objects } => objects.iter().all(|(oid, generation)| {
                    self.state
                        .objects
                        .get(oid)
                        .is_some_and(|object| object.zone == Zone::Battlefield && object.tapped)
                        && self.payment_object_ref(*oid).zone_change_generation == *generation
                        && super::super::prepare_untap(self, *oid).is_some()
                }),
                CostDebit::Discard {
                    object_id,
                    generation,
                    owner,
                } => {
                    self.state.objects.get(object_id).is_some_and(|object| {
                        object.zone == Zone::Hand
                            && object.owner == *owner
                            && self.state.player_idx(*owner).is_some()
                            && self.state.players[plan.player_idx].hand.contains(object_id)
                    }) && self
                        .state
                        .zone_change_generation
                        .get(object_id)
                        .copied()
                        .unwrap_or(0)
                        == *generation
                }
                CostDebit::PutHandCardOnLibraryBottom {
                    object_id,
                    generation,
                    owner,
                    destination,
                } => {
                    matches!(*destination, Zone::Library | Zone::Command)
                        && *owner == plan.player
                        && (*destination != Zone::Command
                            || self.state.players[plan.player_idx]
                                .declared_commander_object_ids
                                .contains(object_id))
                        && self.state.objects.get(object_id).is_some_and(|object| {
                            object.zone == Zone::Hand && object.owner == *owner
                        })
                        && self.state.players[plan.player_idx].hand.contains(object_id)
                        && self.payment_object_ref(*object_id).zone_change_generation == *generation
                }
                CostDebit::Exile {
                    object_id,
                    generation,
                    owner,
                    source_zone,
                } => self.self_exile_current(plan, *object_id, *generation, *owner, *source_zone),
                CostDebit::ExileGroup { objects, component } => {
                    let refs = objects
                        .iter()
                        .map(|(object, _)| *object)
                        .collect::<Vec<_>>();
                    component.validate(self, plan.player, &refs).is_ok()
                }
                CostDebit::SacrificeGroup { objects } => {
                    !objects.is_empty()
                        && objects.iter().all(|(snapshot, owner)| {
                            let object_id = snapshot.source.object_id;
                            self.state.objects.get(&object_id).is_some_and(|object| {
                                object.zone == Zone::Battlefield
                                    && object.owner == *owner
                                    && self.state.player_idx(*owner).is_some()
                            }) && self
                                .state
                                .zone_change_generation
                                .get(&object_id)
                                .copied()
                                .unwrap_or(0)
                                == snapshot.source.zone_change_generation
                        })
                }
                CostDebit::ReturnUnblockedAttacker {
                    object,
                    owner,
                    assignment,
                } => {
                    let assignment_is_current = match plan.purpose {
                        CostPurpose::Spell => self.sneak_return_assignment(plan.player, object),
                        CostPurpose::Ability => {
                            self.ninjutsu_return_assignment(plan.player, object)
                        }
                        CostPurpose::Resolution | CostPurpose::Attack => None,
                    } == Some(*assignment);
                    self.state
                        .objects
                        .get(&object.object_id)
                        .is_some_and(|permanent| {
                            permanent.owner == *owner
                                && self.state.player_idx(*owner).is_some()
                                && assignment_is_current
                        })
                }
                CostDebit::ReturnTappedCreature { object, owner } => {
                    self.tapped_creature_return_candidates(plan.player)
                        .contains(&object.object_id)
                        && self.payment_object_ref(object.object_id) == *object
                        && self
                            .state
                            .objects
                            .get(&object.object_id)
                            .is_some_and(|permanent| {
                                permanent.owner == *owner && self.state.player_idx(*owner).is_some()
                            })
                }
                CostDebit::MovePermanent { object, owner, .. } => {
                    self.payment_object_ref(object.object_id) == *object
                        && self
                            .state
                            .objects
                            .get(&object.object_id)
                            .is_some_and(|permanent| {
                                permanent.zone == Zone::Battlefield
                                    && permanent.owner == *owner
                                    && self.state.player_idx(*owner).is_some()
                            })
                }
                CostDebit::ObserveExile {
                    object_id,
                    generation,
                    owner,
                } => self.warped_exile_card(*owner, *object_id) == Some(*generation),
                CostDebit::ObserveHand {
                    object_id,
                    generation,
                    owner,
                }
                | CostDebit::ExileHandCard {
                    object_id,
                    generation,
                    owner,
                } => {
                    self.state.objects.get(object_id).is_some_and(|object| {
                        object.zone == Zone::Hand
                            && object.owner == *owner
                            && *owner == plan.player
                            && self.state.players[plan.player_idx].hand.contains(object_id)
                    }) && self
                        .state
                        .zone_change_generation
                        .get(object_id)
                        .copied()
                        .unwrap_or(0)
                        == *generation
                }
                CostDebit::ObservePermanent {
                    object_id,
                    generation,
                    controller,
                } => {
                    self.state.objects.get(object_id).is_some_and(|object| {
                        object.zone == Zone::Battlefield && object.controller == *controller
                    }) && self
                        .state
                        .zone_change_generation
                        .get(object_id)
                        .copied()
                        .unwrap_or(0)
                        == *generation
                }
            };
            if !valid {
                return Err(EngineError::Illegal("cost transaction became stale"));
            }
        }
        if !counter_demands.is_empty()
            && !super::super::counters::counter_demands_payable(
                &self.live_counter_inventory(),
                &counter_demands,
            )
        {
            return Err(EngineError::Illegal("not enough counters to pay all costs"));
        }
        let required = plan
            .debits
            .iter()
            .filter_map(|debit| match debit {
                CostDebit::Mana(mana) => Some(mana.required_permission),
                _ => None,
            })
            .max()
            .unwrap_or_default();
        Ok(
            if !required.is_none() && required > self.mana_spend_permission(plan.player) {
                CostPermissionStatus::MissingManaPermission
            } else {
                CostPermissionStatus::Available
            },
        )
    }

    pub(in crate::engine) fn ability_cost_permanent_matches(
        &self,
        player: PlayerId,
        source: Option<ObjectId>,
        oid: ObjectId,
        filter: &ObjectFilter,
    ) -> bool {
        if let Some(branches) = &filter.any_of {
            return branches
                .iter()
                .any(|branch| self.ability_cost_permanent_matches(player, source, oid, branch));
        }
        if source.is_some_and(|source| {
            super::super::targeting::object_fails_source_relations(
                &self.state,
                filter,
                oid,
                &super::super::targeting::TargetSourceIdentity::current(self, source),
                TriggerContext::default(),
            )
        }) {
            return false;
        }
        let Some(object) = self.state.objects.get(&oid) else {
            return false;
        };
        if object.zone != Zone::Battlefield || object.controller != player {
            return false;
        }
        let Some(characteristics) = self.characteristics(oid) else {
            return false;
        };
        let kind_matches = match filter.kind {
            TargetKind::Creature => characteristics.is_creature(),
            TargetKind::AnyPermanent => true,
            _ => false,
        };
        kind_matches
            && crate::engine::targeting::target_owner_matches(
                &self.state,
                filter.owner,
                player,
                oid,
            )
            && crate::engine::targeting::filter_characteristics_match(self, filter, oid)
    }

    pub(in crate::engine) fn counter_payment_permanent_matches(
        &self,
        player: PlayerId,
        source: ObjectId,
        oid: ObjectId,
        filter: &ObjectFilter,
    ) -> bool {
        if let Some(branches) = &filter.any_of {
            return branches
                .iter()
                .any(|branch| self.counter_payment_permanent_matches(player, source, oid, branch));
        }
        if super::super::targeting::object_fails_source_relations(
            &self.state,
            filter,
            oid,
            &super::super::targeting::TargetSourceIdentity::current(self, source),
            TriggerContext::default(),
        ) {
            return false;
        }
        let Some(object) = self.state.objects.get(&oid) else {
            return false;
        };
        if object.zone != Zone::Battlefield {
            return false;
        }
        let controller_matches = match filter.controller {
            TargetController::Any => true,
            TargetController::You => object.controller == player,
            TargetController::Opponent => self.state.are_opponents(object.controller, player),
            TargetController::NotYou => object.controller != player,
            TargetController::DefendingPlayer | TargetController::AffectedPlayer => false,
        };
        let Some(characteristics) = self.characteristics(oid) else {
            return false;
        };
        let kind_matches = match filter.kind {
            TargetKind::Creature => characteristics.is_creature(),
            TargetKind::AnyPermanent => true,
            _ => false,
        };
        controller_matches
            && crate::engine::targeting::target_owner_matches(
                &self.state,
                filter.owner,
                player,
                oid,
            )
            && kind_matches
            && crate::engine::targeting::filter_characteristics_match(self, filter, oid)
    }

    pub(in crate::engine) fn aggregate_counter_permanent_matches(
        &self,
        player: PlayerId,
        source: rv1::CostObjectRef,
        oid: ObjectId,
        filter: &ObjectFilter,
    ) -> bool {
        if let Some(branches) = &filter.any_of {
            return branches.iter().any(|branch| {
                self.aggregate_counter_permanent_matches(player, source, oid, branch)
            });
        }
        if super::super::targeting::object_fails_source_relations(
            &self.state,
            filter,
            oid,
            &super::super::targeting::TargetSourceIdentity::captured(
                source.object_id,
                source.zone_change_generation,
            ),
            TriggerContext::default(),
        ) {
            return false;
        }
        let Some(object) = self.state.objects.get(&oid) else {
            return false;
        };
        if object.zone != Zone::Battlefield || object.phase_status.is_some() {
            return false;
        }
        let Some(controller) = self.controller_of(oid) else {
            return false;
        };
        let controller_matches = match filter.controller {
            TargetController::Any => true,
            TargetController::You => controller == player,
            TargetController::Opponent => self.state.are_opponents(controller, player),
            TargetController::NotYou => controller != player,
            TargetController::DefendingPlayer | TargetController::AffectedPlayer => false,
        };
        if !controller_matches {
            return false;
        }
        let Some(characteristics) = self.characteristics(oid) else {
            return false;
        };
        let kind_matches = match filter.kind {
            TargetKind::Creature => characteristics.is_creature(),
            TargetKind::AnyPermanent => true,
            _ => false,
        };
        kind_matches
            && crate::engine::targeting::target_owner_matches(
                &self.state,
                filter.owner,
                player,
                oid,
            )
            && crate::engine::targeting::filter_characteristics_match(self, filter, oid)
    }

    #[allow(clippy::too_many_arguments)]
    fn validate_aggregate_counter_group_selection(
        &self,
        player: PlayerId,
        source: rv1::CostObjectRef,
        required_count: u32,
        fixed_kind: Option<CounterKind>,
        filter: &ObjectFilter,
        selection: &rv1::CounterRemovalGroupSelection,
        inventory: &super::super::counters::CounterInventory,
    ) -> Result<Vec<(super::super::counters::CounterInventoryKey, u32)>, EngineError> {
        use super::super::counters::counter_option_id;

        if selection.contributions.is_empty() {
            return Err(EngineError::Illegal(
                "aggregate counter-removal group cannot be empty",
            ));
        }
        let eligible = self
            .filtered_counter_inventory_keys(inventory, player, source, filter, fixed_kind)
            .into_iter()
            .collect::<HashSet<_>>();
        let mut rows = Vec::with_capacity(selection.contributions.len());
        let mut unique_rows = HashSet::new();
        let mut total = 0u64;
        for contribution in &selection.contributions {
            let Some(object) = contribution.object.as_ref() else {
                return Err(EngineError::Illegal(
                    "aggregate counter contribution requires an object receipt",
                ));
            };
            if contribution.count == 0
                || !unique_rows.insert((
                    object.object_id,
                    object.zone_change_generation,
                    contribution.option_id,
                ))
            {
                return Err(EngineError::Illegal(
                    "aggregate counter contribution is empty or duplicated",
                ));
            }
            let Some(key) = inventory.keys().find(|key| {
                key.object_id == object.object_id
                    && key.zone_change_generation == object.zone_change_generation
                    && counter_option_id(key.kind) == contribution.option_id
                    && eligible.contains(key)
            }) else {
                return Err(EngineError::Illegal(
                    "aggregate counter contribution is stale or ineligible",
                ));
            };
            if contribution.count > inventory.capacity(key) {
                return Err(EngineError::Illegal(
                    "aggregate counter contribution exceeds its live inventory",
                ));
            }
            total =
                total
                    .checked_add(u64::from(contribution.count))
                    .ok_or(EngineError::Illegal(
                        "aggregate counter contribution total overflowed",
                    ))?;
            rows.push((key, contribution.count));
        }
        if total != u64::from(required_count) {
            return Err(EngineError::Illegal(
                "aggregate counter contributions do not equal the required total",
            ));
        }
        Ok(rows)
    }

    /// Snapshot a permanent about to be sacrificed as an activation cost. Taken *before* the cost
    /// is paid, because CR 603.6 reads the dying object's last-known information and the object is
    /// already in the graveyard (controller reset, characteristics gone) by the time it fires.
    pub(super) fn sacrifice_snapshot(&self, permanent_id: ObjectId) -> Option<SacrificeSnapshot> {
        let source = self.trigger_source_snapshot(permanent_id)?;
        Some(SacrificeSnapshot {
            source,
            was_creature: self
                .characteristics(permanent_id)
                .is_some_and(|value| value.is_creature()),
            died: false,
        })
    }

    pub(in crate::engine) fn prepare_special_action_payment_costs(
        &self,
        player: PlayerId,
        cost: &ManaCost,
        flex_payments: &[rv1::FlexPipPayment],
        restricted_mana: &[rv1::ManaSpendSelection],
        purpose: SpecialActionManaPurpose,
    ) -> Result<PreparedPaymentCosts, EngineError> {
        let player_idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        Ok(PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            waterbend_limit: None,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Ability,
                player,
                player_idx,
                debits: Vec::new(),
                cast_cost_receipts: Vec::new(),
            },
            mana: cost.clone(),
            x_value: 0,
            extra_mana: FixedMana::default(),
            reduction: FixedMana::default(),
            flex_payments: flex_payments.to_vec(),
            restricted_mana: restricted_mana.to_vec(),
            eligible_restricted_mana: self
                .eligible_restricted_mana_for_special_action(player_idx, purpose),
        })
    }
}

#[cfg(test)]
mod convoke_transaction_tests {
    use super::*;

    #[test]
    fn war_room_zero_life_transaction_is_valid_at_zero_or_negative_life() {
        // Bounded transaction fixtures: no claim that a nonpositive-life player has priority.
        for life in [0, -2] {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                510_020,
                &[7, 19],
                20,
                None,
                true,
            )
            .unwrap();
            engine.state.players[0].life = life;
            engine.state.players[0].has_declared_commander = true;
            assert_eq!(
                engine.activated_life_cost(7, &[AbilityCost::PayCommanderColorIdentityLife]),
                Some(0)
            );
            let source = engine.state.players[0].hand[0];
            let plan = engine
                .plan_ability_costs(
                    7,
                    0,
                    source,
                    &[AbilityCost::PayCommanderColorIdentityLife],
                    &[],
                    &[],
                    &[],
                    0,
                    0,
                )
                .unwrap();
            assert!(!plan
                .debits
                .iter()
                .any(|debit| matches!(debit, CostDebit::Life { .. })));
            let receipt = engine.commit_cost_transaction(plan).unwrap();
            assert_eq!(receipt.life_paid, 0);
            assert_eq!(engine.state.players[0].life, life);
            assert_eq!(engine.state.turn_history.current.player(7).life_lost, 0);
            let before = format!("{:?}", engine.state);
            let positive = CostTransactionPlan {
                purpose: CostPurpose::Ability,
                player: 7,
                player_idx: 0,
                debits: vec![CostDebit::Life { amount: 1 }],
                cast_cost_receipts: vec![],
            };
            assert!(engine.commit_cost_transaction(positive).is_err());
            assert_eq!(format!("{:?}", engine.state), before);
            engine.state.players[0].has_declared_commander = false;
            assert_eq!(
                engine.activated_life_cost(7, &[AbilityCost::PayCommanderColorIdentityLife]),
                None
            );
            assert!(engine
                .plan_ability_costs(
                    7,
                    0,
                    source,
                    &[AbilityCost::PayCommanderColorIdentityLife],
                    &[],
                    &[],
                    &[],
                    0,
                    0
                )
                .is_err());
        }
    }

    #[test]
    fn pentad_prism_combined_additional_payment_colors_life_exclusion_and_stale_atomicity() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            202_610_241,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.state.players[0].mana_pool.ordinary_mut().white = 1;
        engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
        let prepared = PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            waterbend_limit: None,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Spell,
                player: 0,
                player_idx: 0,
                debits: vec![],
                cast_cost_receipts: vec![],
            },
            mana: ManaCost::parse("{1}").unwrap(),
            x_value: 0,
            extra_mana: FixedMana::generic(1),
            reduction: FixedMana::default(),
            flex_payments: vec![],
            restricted_mana: vec![],
            eligible_restricted_mana: vec![],
        };
        let plan = prepared.finish(&engine.state).unwrap();
        assert_eq!(
            plan.debits.len(),
            1,
            "base and additional mana use the one combined plan"
        );
        engine.state.players[0].mana_pool.ordinary_mut().white = 0;
        let before = format!("{:?}", engine.state);
        assert!(engine.commit_cost_transaction(plan.clone()).is_err());
        assert_eq!(format!("{:?}", engine.state), before);
        engine.state.players[0].mana_pool.ordinary_mut().white = 1;
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert_eq!(receipt.mana_spent, 2);
        assert_eq!(receipt.mana_colors_spent.count(), 2);
        assert_eq!(
            (
                engine.state.players[0].mana_pool.unrestricted().white,
                engine.state.players[0].mana_pool.unrestricted().blue
            ),
            (0, 0)
        );
        engine.state.players[0].mana_pool.ordinary_mut().green = 1;
        let mana = super::super::mana::plan_mana_payment(
            &engine.state,
            0,
            &ManaCost::parse("{G/P}").unwrap(),
            0,
            0,
            &[rv1::FlexPipPayment {
                pip_index: 0,
                pay_life: true,
                mana_color: 0,
            }],
        )
        .unwrap();
        let receipt = engine
            .commit_cost_transaction(CostTransactionPlan {
                purpose: CostPurpose::Spell,
                player: 0,
                player_idx: 0,
                debits: vec![CostDebit::Mana(mana)],
                cast_cost_receipts: vec![],
            })
            .unwrap();
        assert_eq!(receipt.life_paid, 2);
        assert_eq!(receipt.mana_colors_spent.count(), 0);
        assert_eq!(
            engine.state.players[0].mana_pool.unrestricted().green,
            1,
            "unspent colored mana is excluded"
        );
        let mut union = receipt.mana_colors_spent;
        union.union(crate::state::ManaColorsSpent::from_presence([
            true, false, true, false, false,
        ]));
        union.union(crate::state::ManaColorsSpent::from_presence([
            true, true, false, false, false,
        ]));
        assert_eq!(
            union.count(),
            3,
            "pure color union, not fabricated multiple mana plans"
        );
    }

    #[test]
    fn counted_sacrifice_preserves_pre_group_lki_and_replacement_receipts() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            50201,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let ids = [
            engine.state.players[0].hand[0],
            engine.state.players[1].hand[0],
            engine.state.players[0].hand[1],
        ];
        for &oid in &ids {
            engine.state.objects.get_mut(&oid).unwrap().card_id = "grizzly_bears".into();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                oid,
                Zone::Battlefield,
                Some(0),
            )
            .unwrap();
        }
        // The first member supplies static effects that must still describe every other
        // member at this single departure boundary, even when it leaves first.
        for &oid in &ids[1..] {
            for kind in [
                ContinuousEffectKind::PtModify {
                    delta_power: 3,
                    delta_toughness: 3,
                },
                ContinuousEffectKind::Layer4AddTypes(tricerules_card_model::TypeLineAddition {
                    card_types: vec![PermanentTypeFilter::Enchantment],
                    ..Default::default()
                }),
                ContinuousEffectKind::Layer5SetColors(vec![tricerules_card_model::Color::Red]),
                ContinuousEffectKind::Layer6AddKeyword(Keyword::Flying),
            ] {
                engine.state.continuous_effects.push(ContinuousEffect {
                    trigger_grant_origin: None,
                    source_id: Some(ids[0]),
                    affected: AffectedScope::Single(oid),
                    kind,
                    condition: None,
                    duration: EffectDuration::WhileSourceOnBattlefield,
                    timestamp: 1,
                });
            }
            let object = engine.state.objects.get_mut(&oid).unwrap();
            object.add_counters(CounterKind::PlusOnePlusOne, 1, 0);
            object.tapped = true;
            object.attached_to = Some(AttachmentRecipient::Object(ids[0]));
        }
        engine
            .state
            .objects
            .get_mut(&ids[1])
            .unwrap()
            .add_counters(CounterKind::Finality, 1, 0);
        let generations: Vec<_> = ids
            .iter()
            .map(|oid| engine.state.zone_change_generation[oid])
            .collect();
        let cost = [AbilityCost::SacrificePermanent {
            filter: ObjectFilter {
                kind: TargetKind::AnyPermanent,
                controller: TargetController::You,
                ..Default::default()
            },
            count: 3,
        }];
        let selection = [rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::BattlefieldObjects(
                rv1::CostObjectRefs {
                    objects: ids
                        .iter()
                        .map(|oid| engine.payment_object_ref(*oid))
                        .collect(),
                },
            )),
        }];
        let plan = engine
            .plan_ability_costs(0, 0, ids[0], &cost, &[], &selection, &[], 0, 0)
            .unwrap();
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert_eq!(receipt.sacrificed.len(), 3);
        assert_eq!(receipt.paid_card_costs.len(), 3);
        assert_eq!(receipt.move_events.len(), 3);
        assert_eq!(receipt.sacrificed.iter().filter(|s| s.died).count(), 2);
        assert_eq!(engine.state.objects[&ids[1]].zone, Zone::Exile);
        assert!(engine.state.players[1].exile.contains(&ids[1]));
        assert_eq!(engine.state.objects[&ids[1]].controller, 1);
        for (i, &oid) in ids.iter().enumerate() {
            let snapshot = &receipt.sacrificed[i];
            assert_eq!(snapshot.source.controller, 0);
            assert_eq!(snapshot.source.zone_change_generation, generations[i]);
            assert_eq!(
                receipt.paid_card_costs[i].result().zone_change_generation,
                generations[i]
            );
            assert_eq!(
                engine.state.zone_change_generation[&oid],
                generations[i] + 1
            );
            assert!(engine
                .state
                .last_known_information
                .copy_snapshot(&(oid, generations[i]))
                .is_some());
        }
        for (i, &oid) in ids.iter().enumerate().skip(1) {
            let key = (oid, generations[i]);
            assert_eq!(
                *engine
                    .state
                    .last_known_information
                    .power_toughness(&key)
                    .unwrap(),
                (Some(6), Some(6))
            );
            assert_eq!(
                *engine.state.last_known_information.colors(&key).unwrap(),
                [tricerules_card_model::Color::Red]
            );
            assert!(engine
                .state
                .last_known_information
                .types(&key)
                .unwrap()
                .iter()
                .any(|t| t == "Enchantment"));
            assert!(engine
                .state
                .last_known_information
                .keywords(&key)
                .unwrap()
                .contains(&Keyword::Flying));
            assert_eq!(
                *engine
                    .state
                    .last_known_information
                    .controller(&key)
                    .unwrap(),
                0
            );
            assert!(*engine.state.last_known_information.tapped(&key).unwrap());
            assert_eq!(
                engine.state.last_known_information.counters(&key).unwrap()
                    [&CounterKind::PlusOnePlusOne],
                1
            );
            let attachment = *engine
                .state
                .last_known_information
                .attached_object(&key)
                .unwrap();
            assert_eq!(attachment.object_id, ids[0]);
            assert_eq!(attachment.zone_change_generation, generations[0]);
            assert_eq!(attachment.owner, engine.state.objects[&ids[0]].owner);
        }
        let batches: Vec<_> = receipt
            .trigger_events
            .iter()
            .filter_map(|event| {
                if let GameEvent::ZoneChanges(batch) = event {
                    Some(batch)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].moves.len(), 3);
        assert_eq!(
            batches[0]
                .moves
                .iter()
                .filter(|m| m.destination == Zone::Graveyard)
                .count(),
            2
        );
        let replaced = batches[0]
            .moves
            .iter()
            .find(|movement| movement.before.object_id == ids[1])
            .unwrap();
        assert_eq!(replaced.before.owner, 1);
        assert_eq!(replaced.before.controller, 0);
        let events: Vec<_> = payment_sacrifice_events(receipt.sacrificed).collect();
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, GameEvent::Sacrificed { .. }))
                .count(),
            3
        );
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, GameEvent::Dies { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn separate_authored_singleton_sacrifices_keep_distinct_zone_boundaries() {
        let (mut engine, source, _) = battlefield_self_exile_fixture();
        let second = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&second).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            second,
            Zone::Battlefield,
            Some(0),
        )
        .unwrap();
        let cost = AbilityCost::SacrificePermanent {
            count: 1,
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..Default::default()
            },
        };
        let selections: Vec<_> = [source, second]
            .iter()
            .enumerate()
            .map(|(i, oid)| rv1::CostSelection {
                cost_index: i as u32,
                selection: Some(rv1::cost_selection::Selection::PermanentId(*oid)),
            })
            .collect();
        let plan = engine
            .plan_ability_costs(
                0,
                0,
                source,
                &[cost.clone(), cost],
                &[],
                &selections,
                &[],
                0,
                0,
            )
            .unwrap();
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        let batches: Vec<_> = receipt
            .trigger_events
            .iter()
            .filter_map(|event| {
                if let GameEvent::ZoneChanges(batch) = event {
                    Some(batch)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(batches.len(), 2);
        assert!(batches.iter().all(|batch| batch.moves.len() == 1));
        assert!(batches[0]
            .sources
            .iter()
            .any(|snapshot| snapshot.object_id == source));
        assert!(!batches[1]
            .sources
            .iter()
            .any(|snapshot| snapshot.object_id == source));
    }

    #[test]
    fn issue_195_resolution_sacrifice_uses_atomic_payment_receipts() {
        let (mut engine, source, _) = battlefield_self_exile_fixture();
        let reference = object_ref(&engine, source);
        let cost = ResolutionCost::SacrificePermanent {
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                ..Default::default()
            },
            source_only: true,
        };
        let plan = engine
            .plan_resolution_object_costs(0, reference, &cost, &[reference])
            .expect("resolution sacrifice must use the shared transaction");
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert_eq!(receipt.sacrificed.len(), 1);
        assert_eq!(receipt.paid_card_costs.len(), 1);
        assert_eq!(receipt.move_events.len(), 1);
        assert_eq!(
            receipt.sacrificed[0].source.zone_change_generation,
            reference.zone_change_generation
        );
        assert_eq!(engine.state.objects[&source].zone, Zone::Graveyard);
        assert!(receipt.expend_triggers.is_empty());
    }

    #[test]
    fn issue_195_duplicate_components_reject_before_any_debit() {
        let (mut engine, source, _) = battlefield_self_exile_fixture();
        let reference = object_ref(&engine, source);
        let cost = ResolutionCost::SacrificePermanent {
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                ..Default::default()
            },
            source_only: false,
        };
        let mut plan = engine
            .plan_resolution_object_costs(0, reference, &cost, &[reference])
            .unwrap();
        let duplicate = engine
            .plan_resolution_object_costs(0, reference, &cost, &[reference])
            .unwrap();
        plan.debits.extend(duplicate.debits);
        let before = format!("{:?}", engine.state);
        assert!(engine.commit_cost_transaction(plan).is_err());
        assert_eq!(format!("{:?}", engine.state), before);
    }

    #[test]
    fn issue_195_resolution_revalidates_live_objects_before_spending_mana() {
        for failure in ["generation", "controller", "type"] {
            let (mut engine, source, _) = battlefield_self_exile_fixture();
            let reference = object_ref(&engine, source);
            let cost = ResolutionCost::SacrificePermanent {
                filter: ObjectFilter {
                    kind: TargetKind::Creature,
                    ..Default::default()
                },
                source_only: true,
            };
            let object_plan = engine
                .plan_resolution_object_costs(0, reference, &cost, &[reference])
                .unwrap();
            let pending = PendingManaPayment::from_cost(0, ManaCost::parse("{1}").unwrap(), 0);
            let costs = engine
                .prepare_resolution_payment_costs(0, &pending, &[], &[])
                .unwrap();
            let mut plan = costs.finish(&engine.state).unwrap();
            plan.debits.extend(object_plan.debits);
            match failure {
                "generation" => {
                    *engine
                        .state
                        .zone_change_generation
                        .get_mut(&source)
                        .unwrap() += 1
                }
                "controller" => engine.state.objects.get_mut(&source).unwrap().controller = 1,
                _ => engine.state.objects.get_mut(&source).unwrap().card_id = "forest".into(),
            }
            let before = format!("{:?}", engine.state);
            assert!(engine.commit_cost_transaction(plan).is_err(), "{failure}");
            assert_eq!(format!("{:?}", engine.state), before, "{failure}");
        }
    }

    #[test]
    fn issue_195_resolution_payment_keeps_payer_distinct_from_owner() {
        let (mut engine, source, _) = battlefield_self_exile_fixture();
        engine.state.players.push(PlayerState::new(19, 20));
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(19),
        )
        .unwrap();
        let reference = object_ref(&engine, source);
        let cost = ResolutionCost::SacrificePermanent {
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                ..Default::default()
            },
            source_only: true,
        };
        assert!(engine
            .plan_resolution_object_costs(0, reference, &cost, &[reference])
            .is_err());
        let plan = engine
            .plan_resolution_object_costs(19, reference, &cost, &[reference])
            .unwrap();
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert!(engine.state.players[0].graveyard.contains(&source));
        assert!(engine.state.players[2].graveyard.is_empty());
        assert_eq!(receipt.sacrificed[0].source.controller, 19);
        assert!(matches!(&receipt.move_events[0].ev,
            Some(rv1::ruled_event::Ev::PermanentMoved(moved)) if moved.owner_player_id == 0));
        engine.fire_resolution_cost_triggers(
            receipt.trigger_events,
            receipt.sacrificed,
            &mut Vec::new(),
        );
        assert_eq!(
            engine.state.turn_history.current.permanents_sacrificed[0].player,
            19
        );
    }

    #[test]
    fn issue_195_resolution_mana_receipt_does_not_count_as_spell_expenditure() {
        let (mut engine, _, _) = battlefield_self_exile_fixture();
        let pending = PendingManaPayment::from_cost(0, ManaCost::parse("{1}{G}").unwrap(), 0);
        let costs = engine
            .prepare_resolution_payment_costs(0, &pending, &[], &[])
            .unwrap();
        let plan = costs.finish(&engine.state).unwrap();
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert_eq!(receipt.mana_spent, 2);
        assert!(receipt.expend_triggers.is_empty());
        assert_eq!(
            engine
                .state
                .turn_history
                .current
                .player(0)
                .mana_spent_casting_spells,
            0
        );
        assert_eq!(
            engine.state.players[0].mana_pool,
            crate::state::ManaPool::default()
        );
    }

    #[test]
    fn issue_195_resolution_and_activation_debits_have_matching_receipts() {
        for kind in ["discard", "sacrifice", "tap", "blight"] {
            let mut outcomes = Vec::new();
            for resolution in [false, true] {
                let (mut engine, source, _) = battlefield_self_exile_fixture();
                let source_ref = object_ref(&engine, source);
                let filter = ObjectFilter {
                    kind: TargetKind::Creature,
                    ..Default::default()
                };
                let (cost, ability_cost, chosen, selection) = match kind {
                    "discard" => (
                        ResolutionCost::DiscardCard { filter: None },
                        AbilityCost::Discard,
                        engine.payment_object_ref(engine.state.players[0].hand[0]),
                        rv1::cost_selection::Selection::HandIndex(0),
                    ),
                    "sacrifice" => (
                        ResolutionCost::SacrificePermanent {
                            filter: filter.clone(),
                            source_only: false,
                        },
                        AbilityCost::SacrificePermanent { filter, count: 1 },
                        source_ref,
                        rv1::cost_selection::Selection::PermanentId(source),
                    ),
                    "tap" => (
                        ResolutionCost::TapPermanents {
                            count: 1,
                            filter: filter.clone(),
                            exclude_source: false,
                        },
                        AbilityCost::TapPermanents {
                            constraint: ObjectPaymentConstraint::ExactCount(1),
                            filter,
                            exclude_source: false,
                        },
                        source_ref,
                        rv1::cost_selection::Selection::BattlefieldObjects(rv1::CostObjectRefs {
                            objects: vec![source_ref],
                        }),
                    ),
                    _ => (
                        ResolutionCost::Blight { count: 1 },
                        AbilityCost::Blight { count: 1 },
                        source_ref,
                        rv1::cost_selection::Selection::BattlefieldObjects(rv1::CostObjectRefs {
                            objects: vec![source_ref],
                        }),
                    ),
                };
                let plan = if resolution {
                    engine
                        .plan_resolution_object_costs(0, source_ref, &cost, &[chosen])
                        .unwrap()
                } else {
                    engine
                        .plan_ability_costs(
                            0,
                            0,
                            source,
                            &[ability_cost],
                            &[],
                            &[rv1::CostSelection {
                                cost_index: 0,
                                selection: Some(selection),
                            }],
                            &[],
                            0,
                            0,
                        )
                        .unwrap()
                };
                let receipt = engine.commit_cost_transaction(plan).unwrap();
                outcomes.push((
                    (
                        format!("{:?}", engine.state.players),
                        engine
                            .state
                            .objects
                            .iter()
                            .map(|(oid, object)| (*oid, format!("{object:?}")))
                            .collect::<BTreeMap<_, _>>(),
                        engine.state.zone_change_generation.clone(),
                        engine.state.turn_history.clone(),
                    ),
                    receipt.move_events,
                    receipt
                        .trigger_events
                        .iter()
                        .map(std::mem::discriminant)
                        .collect::<Vec<_>>(),
                    format!("{:?}", receipt.sacrificed),
                    receipt.blight_receipts,
                    receipt
                        .paid_card_costs
                        .iter()
                        .map(|cost| (cost.log_phrase(), format!("{:?}", cost.result())))
                        .collect::<Vec<_>>(),
                ));
            }
            assert_eq!(
                outcomes[0], outcomes[1],
                "{kind} must have the same debit and receipt in both contexts"
            );
        }
    }

    fn object_ref(engine: &GameEngine, object_id: ObjectId) -> rv1::CostObjectRef {
        rv1::CostObjectRef {
            object_id,
            zone_change_generation: engine.state.zone_change_generation[&object_id],
        }
    }

    #[test]
    fn resolution_tap_source_exclusion_tracks_exact_source_incarnation() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            218_002,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(0),
        )
        .unwrap();
        engine.state.objects.get_mut(&source).unwrap().tapped = false;

        let captured_source = engine.payment_object_ref(source);
        let cost = tricerules_card_model::primitives::ResolutionCost::TapPermanents {
            count: 1,
            filter: tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                controller: tricerules_card_model::primitives::TargetController::You,
                ..Default::default()
            },
            exclude_source: true,
        };
        let component = ObjectPaymentComponent::resolution(captured_source, &cost)
            .expect("TapPermanents has an object-payment component");
        assert!(
            component.candidates(&engine, 0).is_empty(),
            "the exact captured source incarnation is excluded from its own tap payment"
        );

        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            Some(0),
        )
        .unwrap();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(0),
        )
        .unwrap();
        engine.state.objects.get_mut(&source).unwrap().tapped = false;

        let returned_source = engine.payment_object_ref(source);
        assert_eq!(returned_source.object_id, captured_source.object_id);
        assert_ne!(
            returned_source.zone_change_generation, captured_source.zone_change_generation,
            "leaving and returning creates a new source incarnation"
        );
        assert_eq!(
            component.candidates(&engine, 0),
            vec![source],
            "the returned incarnation is eligible because only the captured source generation is excluded"
        );
    }

    fn battlefield_self_exile_fixture() -> (GameEngine, ObjectId, Vec<AbilityCost>) {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            218_001,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(0),
        )
        .unwrap();
        engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
        engine.state.players[0].mana_pool.ordinary_mut().green = 1;
        (
            engine,
            source,
            vec![
                AbilityCost::Mana(ManaCost::parse("{1}{G}").unwrap()),
                AbilityCost::ExileSelf,
            ],
        )
    }

    #[test]
    fn issue_218_battlefield_self_exile_commits_mana_and_exact_object() {
        let (mut engine, source, costs) = battlefield_self_exile_fixture();
        let generation = engine.state.zone_change_generation[&source];
        let plan = engine
            .plan_ability_costs(0, 0, source, &costs, &[], &[], &[], 0, 0)
            .expect("a controlled battlefield source can exile itself");

        let receipt = engine.commit_cost_transaction(plan).unwrap();

        assert_eq!(engine.state.objects[&source].zone, Zone::Exile);
        assert!(!engine.state.players[0].battlefield.contains(&source));
        assert!(engine.state.players[0].exile.contains(&source));
        assert_eq!(engine.state.zone_change_generation[&source], generation + 1);
        assert_eq!(
            engine.state.players[0].mana_pool.unrestricted().colorless,
            0
        );
        assert_eq!(engine.state.players[0].mana_pool.unrestricted().green, 0);
        assert!(receipt.paid_card_costs.iter().any(|cost| {
            matches!(cost, PaidCardCost::Exile { object_id, .. } if *object_id == source)
        }));
        assert!(receipt.move_events.iter().any(|event| {
            matches!(
                &event.ev,
                Some(rv1::ruled_event::Ev::PermanentMoved(moved))
                    if moved.object_id == source
                        && moved.destination
                            == rv1::permanent_moved::Destination::Exile as i32
            )
        }));
    }

    #[test]
    fn issue_218_battlefield_self_exile_revalidates_before_any_debit() {
        let (mut stale_engine, stale_source, costs) = battlefield_self_exile_fixture();
        let stale_plan = stale_engine
            .plan_ability_costs(0, 0, stale_source, &costs, &[], &[], &[], 0, 0)
            .unwrap();
        *stale_engine
            .state
            .zone_change_generation
            .get_mut(&stale_source)
            .unwrap() += 1;
        let stale_before = format!("{:?}", stale_engine.state);
        assert!(stale_engine.commit_cost_transaction(stale_plan).is_err());
        assert_eq!(format!("{:?}", stale_engine.state), stale_before);

        let (mut controlled_engine, controlled_source, costs) = battlefield_self_exile_fixture();
        let controlled_plan = controlled_engine
            .plan_ability_costs(0, 0, controlled_source, &costs, &[], &[], &[], 0, 0)
            .unwrap();
        controlled_engine
            .state
            .objects
            .get_mut(&controlled_source)
            .unwrap()
            .controller = 1;
        let controlled_before = format!("{:?}", controlled_engine.state);
        assert!(controlled_engine
            .commit_cost_transaction(controlled_plan)
            .is_err());
        assert_eq!(format!("{:?}", controlled_engine.state), controlled_before);
    }

    #[test]
    fn resolution_hand_bottom_receipt_keeps_actual_destination() {
        use crate::engine::resolution::move_object_to_zone;

        for (index, destination) in [Zone::Library, Zone::Command].into_iter().enumerate() {
            let p0_deck = EngineDeck {
                mainboard: vec!["mountain".into(); 12],
                commanders: vec!["captain_storm,_cosmium_raider".into()],
            };
            let p1_deck = EngineDeck {
                mainboard: vec!["forest".into(); 12],
                commanders: Vec::new(),
            };
            let mut engine = GameEngine::new_with_commander_decks(
                tricerules_cards::registry::global(),
                240_240 + index as u64,
                &[0, 1],
                20,
                Some(vec![p0_deck, p1_deck]),
                true,
            )
            .unwrap();
            let commander = engine.state.players[0].command_zone[0];
            let ordinary_card = engine.state.players[0].hand[0];
            let ordinary_ref = rv1::CostObjectRef {
                object_id: ordinary_card,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&ordinary_card)
                    .copied()
                    .unwrap_or(0),
            };
            let before_invalid = format!("{:?}", engine.state);
            assert!(engine
                .plan_resolution_hand_bottom_cost(0, ordinary_ref, Zone::Command)
                .is_err());
            assert_eq!(format!("{:?}", engine.state), before_invalid);
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                commander,
                Zone::Hand,
                None,
            )
            .expect("return the declared commander to its owner's hand");
            let card = commander;
            let reference = rv1::CostObjectRef {
                object_id: card,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&card)
                    .copied()
                    .unwrap_or(0),
            };
            let plan = engine
                .plan_resolution_hand_bottom_cost(0, reference, destination)
                .expect("the chosen hand card can pay the fixed resolution cost");

            let receipt = engine
                .commit_cost_transaction(plan)
                .expect("the planned hand-card payment remains current");
            let [PaidCardCost::PutOnLibraryBottom {
                object_id,
                destination: paid_destination,
                result,
            }] = receipt.paid_card_costs.as_slice()
            else {
                panic!("the payment receipt records exactly one hand-card cost");
            };
            assert_eq!(*object_id, card);
            assert_eq!(*paid_destination, destination);
            assert_eq!(result.action, CardResultAction::PutOnLibraryBottom);
            assert_eq!(engine.state.objects[&card].zone, destination);
            assert!(receipt.move_events.iter().any(|event| matches!(
                &event.ev,
                Some(rv1::ruled_event::Ev::PermanentMoved(moved))
                    if moved.object_id == card
                        && moved.destination == match destination {
                            Zone::Library => rv1::permanent_moved::Destination::Library as i32,
                            Zone::Command => rv1::permanent_moved::Destination::Command as i32,
                            _ => unreachable!(),
                        }
            )));
        }
    }

    #[test]
    fn issue_182_teamwork_taps_a_generation_bound_power_cohort_and_records_every_object() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            182_001,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = engine.state.players[0].hand[0];
        let creatures = engine.state.players[0].hand[1..3].to_vec();
        for oid in &creatures {
            engine.state.objects.get_mut(oid).unwrap().card_id = "grizzly_bears".into();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                *oid,
                Zone::Battlefield,
                Some(0),
            )
            .unwrap();
        }
        let group = CastCostGroupDef {
            group_id: tricerules_card_model::ChoiceId::new("teamwork").unwrap(),
            presentation: tricerules_card_model::AbilityPresentation::Fallback,
            min: 0,
            max: 1,
            options: vec![CastCostOptionDef::TapPermanents {
                option_id: tricerules_card_model::ChoiceId::new("teamwork_4").unwrap(),
                presentation: tricerules_card_model::ChoicePresentation::Generated,
                kind: tricerules_card_model::ObjectCastCostKind::Teamwork,
                constraint: ObjectPaymentConstraint::AggregateMinimum {
                    minimum: 4,
                    contribution: ObjectContributionKind::CurrentPower,
                },
                filter: Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: TargetController::You,
                    ..Default::default()
                }),
            }],
        };
        let selection = rv1::CastCostGroupSelection {
            group_index: 0,
            option_index: 0,
            battlefield_objects: Some(rv1::CostObjectRefs {
                objects: creatures
                    .iter()
                    .map(|oid| object_ref(&engine, *oid))
                    .collect(),
            }),
            ..Default::default()
        };
        let plan = engine
            .plan_spell_costs(
                0,
                0,
                source,
                &ManaCost::default(),
                0,
                0,
                0,
                &[],
                &[],
                &[],
                &[group],
                &[selection],
                &[],
                &[],
                SpellCastMethod::Normal,
            )
            .unwrap();
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert!(creatures.iter().all(|oid| engine.state.objects[oid].tapped));
        assert_eq!(receipt.cast_cost_receipts[0].objects.len(), 2);
    }

    #[test]
    fn aggregate_power_and_mana_value_payments_revalidate_atomically() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            178_001,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let objects = engine.state.players[0].hand[..5].to_vec();
        for (oid, card_id, zone) in [
            (objects[0], "ornithopter", Zone::Battlefield),
            (objects[1], "grizzly_bears", Zone::Battlefield),
            (objects[2], "grizzly_bears", Zone::Battlefield),
            (objects[3], "lightning_bolt", Zone::Graveyard),
            (objects[4], "grizzly_bears", Zone::Graveyard),
        ] {
            engine.state.objects.get_mut(&oid).unwrap().card_id = card_id.into();
            move_object_to_zone(&mut engine.state, engine.registry, oid, zone, Some(0)).unwrap();
        }
        let source = objects[0];
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .summoning_sick = false;
        engine
            .state
            .objects
            .get_mut(&objects[2])
            .unwrap()
            .set_counter(CounterKind::PlusOnePlusOne, 1);
        assert_eq!(
            engine.object_payment_contribution(
                objects[1],
                ObjectContributionKind::CurrentPower,
                None
            ),
            Some(2)
        );
        assert_eq!(
            engine.object_payment_contribution(
                objects[2],
                ObjectContributionKind::CurrentPower,
                None
            ),
            Some(3)
        );
        let tap_cost = [AbilityCost::TapPermanents {
            constraint: ObjectPaymentConstraint::AggregateMinimum {
                minimum: 5,
                contribution: ObjectContributionKind::CurrentPower,
            },
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..Default::default()
            },
            exclude_source: true,
        }];
        let insufficient = [rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::BattlefieldObjects(
                rv1::CostObjectRefs {
                    objects: vec![object_ref(&engine, objects[1])],
                },
            )),
        }];
        assert!(engine
            .plan_ability_costs(0, 0, source, &tap_cost, &[], &insufficient, &[], 0, 0)
            .is_err());

        let tap_selection = [rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::BattlefieldObjects(
                rv1::CostObjectRefs {
                    objects: vec![
                        object_ref(&engine, objects[1]),
                        object_ref(&engine, objects[2]),
                    ],
                },
            )),
        }];
        let stale_plan = engine
            .plan_ability_costs(0, 0, source, &tap_cost, &[], &tap_selection, &[], 0, 0)
            .unwrap();
        engine
            .state
            .objects
            .get_mut(&objects[2])
            .unwrap()
            .set_counter(CounterKind::PlusOnePlusOne, 0);
        let before = format!("{:?}", engine.state);
        assert!(engine.commit_cost_transaction(stale_plan).is_err());
        assert_eq!(format!("{:?}", engine.state), before);
        engine
            .state
            .objects
            .get_mut(&objects[2])
            .unwrap()
            .set_counter(CounterKind::PlusOnePlusOne, 1);

        let plan = engine
            .plan_ability_costs(0, 0, source, &tap_cost, &[], &tap_selection, &[], 0, 0)
            .unwrap();
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert!(engine.state.objects[&objects[1]].tapped);
        assert!(engine.state.objects[&objects[2]].tapped);
        assert_eq!(
            receipt
                .paid_card_costs
                .iter()
                .filter(|cost| matches!(cost, PaidCardCost::Tap { .. }))
                .count(),
            2
        );

        let exile_cost = [AbilityCost::CollectEvidence { minimum: 3 }];
        let exile_selection = [rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::GraveyardObjects(
                rv1::CostObjectRefs {
                    objects: vec![
                        object_ref(&engine, objects[3]),
                        object_ref(&engine, objects[4]),
                    ],
                },
            )),
        }];
        let plan = engine
            .plan_ability_costs(0, 0, source, &exile_cost, &[], &exile_selection, &[], 0, 0)
            .unwrap();
        engine.commit_cost_transaction(plan).unwrap();
        assert_eq!(engine.state.objects[&objects[3]].zone, Zone::Exile);
        assert_eq!(engine.state.objects[&objects[4]].zone, Zone::Exile);
    }

    #[test]
    fn waterbend_cap_modifiers_double_taps_and_completion_use_one_transaction() {
        for (cost, increase, reduction, taps, mana) in [
            (2, 2, 0, 2, 2),
            (2, 0, 1, 1, 0),
            (2, 0, 0, 0, 2),
            (0, 0, 0, 0, 0),
        ] {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                146020,
                &[0, 1],
                20,
                None,
                true,
            )
            .unwrap();
            let objects = engine.state.players[0].hand[..3].to_vec();
            for &oid in &objects {
                engine.state.objects.get_mut(&oid).unwrap().card_id = "ornithopter".into();
                move_object_to_zone(
                    &mut engine.state,
                    engine.registry,
                    oid,
                    Zone::Battlefield,
                    Some(0),
                )
                .unwrap();
                engine.state.objects.get_mut(&oid).unwrap().summoning_sick = true;
            }
            let source = objects[0];
            engine.state.players[0].mana_pool.ordinary_mut().colorless = 4;
            let costs = [AbilityCost::Waterbend(
                ManaCost::parse(&format!("{{{cost}}}")).unwrap(),
            )];
            let prepare = |engine: &GameEngine| {
                engine
                    .prepare_ability_costs(
                        0,
                        0,
                        source,
                        &costs,
                        &[],
                        &[],
                        &[],
                        0,
                        increase,
                        ActivatedManaReduction {
                            generic: reduction,
                            ..Default::default()
                        },
                    )
                    .unwrap()
            };
            let prepared = prepare(&engine);
            let selection = rv1::PaymentSelection {
                expected_state_revision: engine.state.command_index,
                source: Some(engine.payment_object_ref(source)),
                waterbend: objects[..taps]
                    .iter()
                    .map(|oid| engine.payment_object_ref(*oid))
                    .collect(),
                mana: Some(rv1::PaymentMana {
                    c: mana,
                    ..Default::default()
                }),
                ..Default::default()
            };
            if cost == 2 && increase == 2 {
                let mut excessive = selection.clone();
                excessive
                    .waterbend
                    .push(engine.payment_object_ref(objects[2]));
                excessive.mana.as_mut().unwrap().c = 1;
                assert!(
                    engine
                        .validate_explicit_payment(0, source, false, &prepared, &excessive)
                        .is_err(),
                    "cost increases do not enlarge the Waterbend component"
                );
                let tapping = [AbilityCost::Tap, costs[0].clone()];
                engine
                    .state
                    .objects
                    .get_mut(&source)
                    .unwrap()
                    .summoning_sick = false;
                let tap_costs = engine
                    .prepare_ability_costs(
                        0,
                        0,
                        source,
                        &tapping,
                        &[],
                        &[],
                        &[],
                        0,
                        increase,
                        ActivatedManaReduction {
                            generic: reduction,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                assert!(
                    !engine.waterbend_candidate(0, &tap_costs, &engine.payment_object_ref(source)),
                    "a source cannot pay two tap costs"
                );
            }
            let life = engine
                .validate_explicit_payment(0, source, false, &prepared, &selection)
                .unwrap();
            let plan = prepared
                .finish_explicit(&engine.state, &selection, life)
                .unwrap();
            let receipt = engine.commit_cost_transaction(plan).unwrap();
            assert_eq!(
                receipt
                    .trigger_events
                    .iter()
                    .filter(|event| matches!(event, GameEvent::Bent { player: 0 }))
                    .count(),
                1,
                "including all-mana and zero-cost payments"
            );
            assert_eq!(
                receipt
                    .trigger_events
                    .iter()
                    .filter(|event| matches!(event, GameEvent::BecameTapped { .. }))
                    .count(),
                taps
            );
            assert_eq!(
                engine.state.players[0].mana_pool.unrestricted().colorless,
                4 - mana
            );
        }
    }

    #[test]
    fn issue_157_counter_debits_aggregate_before_any_payment_and_precede_sacrifice() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            15707,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let oid = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&oid).unwrap().card_id = "dockworker_drone".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            oid,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&oid)
            .unwrap()
            .add_counters(CounterKind::PlusOnePlusOne, 1, 0);
        let generation = engine.state.zone_change_generation[&oid];
        let debit = || CostDebit::RemoveCounters {
            object: rv1::CostObjectRef {
                object_id: oid,
                zone_change_generation: generation,
            },
            kind: CounterKind::PlusOnePlusOne,
            count: 1,
            payment_source: CounterDebitSource::Source,
        };
        let plan = |debits| CostTransactionPlan {
            purpose: CostPurpose::Ability,
            player: 0,
            player_idx: 0,
            cast_cost_receipts: vec![],
            debits,
        };
        assert!(engine
            .commit_cost_transaction(plan(vec![debit(), debit()]))
            .is_err());
        assert_eq!(
            engine.state.objects[&oid].counter_count(CounterKind::PlusOnePlusOne),
            1
        );
        assert!(!engine.counter_costs_payable(
            oid,
            &[
                AbilityCost::RemoveCounters {
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: 1,
                    payment_source: Default::default(),
                },
                AbilityCost::RemoveCounters {
                    counter: None,
                    count: 1,
                    payment_source: Default::default(),
                },
            ]
        ));
        let snapshot = engine.sacrifice_snapshot(oid).unwrap();
        let receipt = engine
            .commit_cost_transaction(plan(vec![
                CostDebit::SacrificeGroup {
                    objects: vec![(snapshot, 0)],
                },
                debit(),
            ]))
            .unwrap();
        assert!(receipt.sacrificed[0].source.counters.is_empty());
        assert!(engine
            .state
            .last_known_information
            .counters(&(oid, generation))
            .unwrap()
            .is_empty());
        assert_eq!(engine.state.objects[&oid].zone, Zone::Graveyard);
    }

    #[test]
    fn issue_193_selected_counter_payment_revalidates_control_before_any_debit() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            19307,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "brambleback_brute".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let bearer = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&bearer).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            bearer,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine.state.objects.get_mut(&bearer).unwrap().add_counters(
            CounterKind::PlusOnePlusOne,
            1,
            0,
        );
        let generation = engine.state.zone_change_generation[&bearer];
        let costs = [
            AbilityCost::RemoveCounters {
                counter: Some(CounterKind::PlusOnePlusOne),
                count: 1,
                payment_source: CounterRemovalPaymentSource::SelectedPermanent(Box::new(
                    ObjectFilter {
                        kind: TargetKind::Creature,
                        controller: TargetController::You,
                        ..Default::default()
                    },
                )),
            },
            AbilityCost::SacrificeSelf,
        ];
        let selections = [rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::CounterRemoval(
                rv1::CounterRemovalSelection {
                    source: Some(rv1::CostObjectRef {
                        object_id: bearer,
                        zone_change_generation: generation,
                    }),
                    option_id: crate::engine::counters::counter_option_id(
                        CounterKind::PlusOnePlusOne,
                    ),
                },
            )),
        }];

        let plan = engine
            .plan_ability_costs(0, 0, source, &costs, &[], &selections, &[], 0, 0)
            .expect("current controlled bearer validates");
        engine.state.objects.get_mut(&bearer).unwrap().controller = 1;
        assert!(
            engine.commit_cost_transaction(plan).is_err(),
            "control change must reject the whole transaction"
        );
        assert_eq!(engine.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(
            engine.state.objects[&bearer].counter_count(CounterKind::PlusOnePlusOne),
            1
        );

        engine.state.objects.get_mut(&bearer).unwrap().controller = 0;
        let plan = engine
            .plan_ability_costs(0, 0, source, &costs, &[], &selections, &[], 0, 0)
            .expect("restored controller validates");
        engine
            .commit_cost_transaction(plan)
            .expect("counter removal and sacrifice commit atomically");
        assert_eq!(engine.state.objects[&source].zone, Zone::Graveyard);
        assert_eq!(
            engine.state.objects[&bearer].counter_count(CounterKind::PlusOnePlusOne),
            0
        );
    }

    #[test]
    fn aggregate_counter_prepare_is_unconditionally_unsupported_without_debits() {
        let aggregate_cost_ron = "RemoveCountersFromPermanents(count: 3, counter: None, filter: (kind: AnyPermanent, controller: You, permanent_types: [Artifact, Creature, Planeswalker], excluded_objects: [Source]))";
        let validation_card = format!(
            r#"(
                id: "b2_aggregate_counter_validation",
                name: "B2 Aggregate Counter Validation",
                face_id: "b2_aggregate_counter_validation",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "aggregate_01", presentation: Fallback,
                    costs: [{aggregate_cost_ron}],
                    effect: [Draw(who: Controller, count: 1)])]
            )"#
        );
        let validation_registry =
            CardRegistry::from_chunks_and_tokens(&[validation_card.as_str()], &[])
                .expect("the reviewed aggregate counter cost passes local registry validation");
        let aggregate_cost = validation_registry
            .get("b2_aggregate_counter_validation")
            .expect("validated local aggregate cost definition")
            .primary_face()
            .activated_abilities[0]
            .costs[0]
            .clone();
        let filter = match &aggregate_cost {
            AbilityCost::RemoveCountersFromPermanents { filter, .. } => filter.clone(),
            other => panic!("validated raw cost has expected B1 shape: {other:?}"),
        };

        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            602_421,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("two-player planner fixture");
        engine.state.players[0].mana_pool.ordinary_mut().colorless = 10;
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "brambleback_brute".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        assert!(!engine
            .registry
            .get("brambleback_brute")
            .unwrap()
            .primary_face()
            .activated_abilities
            .is_empty());

        let artifact = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&artifact).unwrap().card_id = "ornithopter".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            artifact,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&artifact)
            .unwrap()
            .add_counters(CounterKind::Charge, 2, 0);

        let creature = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&creature).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            creature,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&creature)
            .unwrap()
            .add_counters(CounterKind::Night, 1, 0);

        assert!(engine.state.players[0].battlefield.contains(&artifact));
        assert!(engine.state.players[0].battlefield.contains(&creature));
        assert_eq!(engine.state.objects[&artifact].controller, 0);
        assert_eq!(engine.state.objects[&creature].controller, 0);
        assert_eq!(
            engine.state.objects[&artifact].counter_count(CounterKind::Charge)
                + engine.state.objects[&creature].counter_count(CounterKind::Night),
            3,
            "two eligible permanents carry enough counters of distinct kinds"
        );
        assert!(engine.counter_payment_permanent_matches(0, source, artifact, &filter));
        assert!(engine.counter_payment_permanent_matches(0, source, creature, &filter));
        assert!(!engine.counter_payment_permanent_matches(0, source, source, &filter));

        let artifact_ref = engine.payment_object_ref(artifact);
        let legacy_selection = rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::CounterRemoval(
                rv1::CounterRemovalSelection {
                    source: Some(artifact_ref),
                    option_id: crate::engine::counters::counter_option_id(CounterKind::Charge),
                },
            )),
        };
        let aggregate_costs = [aggregate_cost];
        for selections in [Vec::new(), vec![legacy_selection.clone()]] {
            let before = serde_json::to_value(&engine.state)
                .expect("serialize state before unsupported prepare");
            let result = engine.prepare_ability_costs(
                0,
                0,
                source,
                &aggregate_costs,
                &[],
                &selections,
                &[],
                0,
                0,
                ActivatedManaReduction::default(),
            );
            match result {
                Err(EngineError::Illegal(reason)) => {
                    assert_eq!(reason, "aggregate counter removal cost is not supported");
                }
                Err(error) => {
                    panic!("aggregate prepare returns the unsupported Illegal: {error:?}")
                }
                Ok(_) => panic!("aggregate counter cost cannot produce a payable plan"),
            }
            assert_eq!(
                serde_json::to_value(&engine.state)
                    .expect("serialize state after unsupported prepare"),
                before,
                "unsupported prepare creates no debit and mutates no game state"
            );
            assert!(engine.state.pending_ability_activation.is_none());
            assert!(engine.pending_ability_activation_internal.is_none());
        }

        let singleton_control = [AbilityCost::RemoveCounters {
            counter: Some(CounterKind::Charge),
            count: 1,
            payment_source: CounterRemovalPaymentSource::SelectedPermanent(Box::new(filter)),
        }];
        let before_control = serde_json::to_value(&engine.state)
            .expect("serialize state before supported singleton prepare");
        let prepared = engine
            .prepare_ability_costs(
                0,
                0,
                source,
                &singleton_control,
                &[],
                &[legacy_selection],
                &[],
                0,
                0,
                ActivatedManaReduction::default(),
            )
            .expect("supported selected-permanent singleton plans successfully");
        assert!(matches!(
            prepared.transaction.debits.as_slice(),
            [CostDebit::RemoveCounters {
                object,
                kind: CounterKind::Charge,
                count: 1,
                ..
            }] if object.object_id == artifact
                && object.zone_change_generation == artifact_ref.zone_change_generation
        ));
        assert_eq!(
            serde_json::to_value(&engine.state).expect("serialize state after supported prepare"),
            before_control,
            "prepare plans the singleton debit without committing it"
        );
    }

    #[test]
    fn aggregate_counter_group_rows_validate_exact_total_and_reject_atomically() {
        let aggregate_cost_ron = "RemoveCountersFromPermanents(count: 3, counter: None, filter: (kind: AnyPermanent, controller: You, permanent_types: [Artifact, Creature, Planeswalker], excluded_objects: [Source]))";
        let validation_card = format!(
            r#"(
                id: "c1_aggregate_counter_validation",
                name: "C1 Aggregate Counter Validation",
                face_id: "c1_aggregate_counter_validation",
                types: ["Artifact"],
                activated_abilities: [(
                    ability_id: "aggregate_01", presentation: Fallback,
                    costs: [{aggregate_cost_ron}],
                    effect: [Draw(who: Controller, count: 1)])]
            )"#
        );
        let validation_registry =
            CardRegistry::from_chunks_and_tokens(&[validation_card.as_str()], &[])
                .expect("the local aggregate counter cost passes registry validation");
        let cost = validation_registry
            .get("c1_aggregate_counter_validation")
            .expect("validated local aggregate cost definition")
            .primary_face()
            .activated_abilities[0]
            .costs[0]
            .clone();

        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            602_422,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("two-player mixed-group fixture");
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "brambleback_brute".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();

        let artifact = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&artifact).unwrap().card_id = "ornithopter".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            artifact,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&artifact)
            .unwrap()
            .add_counters(CounterKind::Charge, 2, 0);

        let creature = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&creature).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            creature,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&creature)
            .unwrap()
            .add_counters(CounterKind::Night, 1, 0);

        let selection = rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                rv1::CounterRemovalGroupSelection {
                    contributions: vec![
                        rv1::CounterRemovalContribution {
                            object: Some(engine.payment_object_ref(artifact)),
                            option_id: crate::engine::counters::counter_option_id(
                                CounterKind::Charge,
                            ),
                            count: 2,
                        },
                        rv1::CounterRemovalContribution {
                            object: Some(engine.payment_object_ref(creature)),
                            option_id: crate::engine::counters::counter_option_id(
                                CounterKind::Night,
                            ),
                            count: 1,
                        },
                    ],
                },
            )),
        };
        let costs = [cost];
        let context = TrustedAggregateCounterCosts::test_accepted_announcement(
            0,
            engine.payment_object_ref(source),
        );
        let prepared = engine
            .prepare_ability_costs_with_trusted_aggregate(
                0,
                0,
                source,
                &costs,
                &[],
                std::slice::from_ref(&selection),
                &[],
                0,
                0,
                ActivatedManaReduction::default(),
                context,
            )
            .expect("a valid split selection pays the exact aggregate counter count");
        assert!(matches!(
            prepared.transaction.debits.as_slice(),
            [
                CostDebit::RemoveCounters {
                    object: artifact_debit,
                    kind: CounterKind::Charge,
                    count: 2,
                    ..
                },
                CostDebit::RemoveCounters {
                    object: creature_debit,
                    kind: CounterKind::Night,
                    count: 1,
                    ..
                }
            ] if artifact_debit.object_id == artifact && creature_debit.object_id == creature
        ));
        engine
            .revalidate_cost_transaction(&prepared.transaction)
            .expect("the mixed rows pass shared generation-bound debit validation");

        let rows = match selection.selection.as_ref().unwrap() {
            rv1::cost_selection::Selection::CounterRemovalGroup(group) => {
                group.contributions.clone()
            }
            other => panic!("the valid regression carries a group selection: {other:?}"),
        };
        let mut missing_reference = rows.clone();
        missing_reference[0].object = None;
        let mut zero_row = rows.clone();
        zero_row[0].count = 0;
        let mut duplicate_row = rows.clone();
        duplicate_row.push(rows[0]);
        let mut wrong_option = rows.clone();
        wrong_option[0].option_id = u32::MAX;
        let mut stale_generation = rows.clone();
        stale_generation[0]
            .object
            .as_mut()
            .unwrap()
            .zone_change_generation += 1;
        let mut short_total = rows.clone();
        short_total[0].count = 1;
        let mut long_total = rows.clone();
        long_total[0].count = 3;
        let mut wrong_filter_object = rows.clone();
        wrong_filter_object[0].object = Some(engine.payment_object_ref(source));
        let malformed = [
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection::default(),
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemoval(
                    rv1::CounterRemovalSelection {
                        source: Some(engine.payment_object_ref(artifact)),
                        option_id: crate::engine::counters::counter_option_id(CounterKind::Charge),
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 1,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: rows.clone(),
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: missing_reference,
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: zero_row,
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: duplicate_row,
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: wrong_option,
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: stale_generation,
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: short_total,
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: long_total,
                    },
                )),
            },
            rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                    rv1::CounterRemovalGroupSelection {
                        contributions: wrong_filter_object,
                    },
                )),
            },
        ];
        for invalid in malformed {
            let before = serde_json::to_value(&engine.state)
                .expect("serialize state before malformed group preparation");
            assert!(engine
                .prepare_ability_costs_with_trusted_aggregate(
                    0,
                    0,
                    source,
                    &costs,
                    &[],
                    &[invalid],
                    &[],
                    0,
                    0,
                    ActivatedManaReduction::default(),
                    context,
                )
                .is_err());
            assert_eq!(
                serde_json::to_value(&engine.state)
                    .expect("serialize state after malformed group preparation"),
                before,
                "malformed grouped rows never debit or mutate state"
            );
        }

        engine
            .state
            .objects
            .get_mut(&artifact)
            .unwrap()
            .add_counters(CounterKind::Night, 1, 0);
        let same_object_selection = rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                rv1::CounterRemovalGroupSelection {
                    contributions: vec![
                        rv1::CounterRemovalContribution {
                            object: Some(engine.payment_object_ref(artifact)),
                            option_id: crate::engine::counters::counter_option_id(
                                CounterKind::Charge,
                            ),
                            count: 2,
                        },
                        rv1::CounterRemovalContribution {
                            object: Some(engine.payment_object_ref(artifact)),
                            option_id: crate::engine::counters::counter_option_id(
                                CounterKind::Night,
                            ),
                            count: 1,
                        },
                    ],
                },
            )),
        };
        let same_object = engine
            .prepare_ability_costs_with_trusted_aggregate(
                0,
                0,
                source,
                &costs,
                &[],
                &[same_object_selection],
                &[],
                0,
                0,
                ActivatedManaReduction::default(),
                context,
            )
            .expect("two distinct counter kinds on one object are legal group rows");
        engine
            .revalidate_cost_transaction(&same_object.transaction)
            .expect("same-object distinct-kind rows remain independently available");
    }

    fn aggregate_transaction_fixture(
        seed: u64,
        life: i32,
    ) -> (GameEngine, ObjectId, ObjectId, ObjectId) {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            seed,
            &[0, 1],
            life,
            None,
            true,
        )
        .expect("aggregate transaction fixture");
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "brambleback_brute".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let artifact = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&artifact).unwrap().card_id = "ornithopter".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            artifact,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&artifact)
            .unwrap()
            .add_counters(CounterKind::Charge, 2, 0);
        let creature = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&creature).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            creature,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&creature)
            .unwrap()
            .add_counters(CounterKind::Night, 1, 0);
        (engine, source, artifact, creature)
    }

    fn aggregate_test_filter() -> Box<ObjectFilter> {
        Box::new(ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            owner: TargetOwner::You,
            excluded_objects: vec![tricerules_card_model::TargetObjectExclusion::Source],
            permanent_types: vec![
                PermanentTypeFilter::Artifact,
                PermanentTypeFilter::Creature,
                PermanentTypeFilter::Planeswalker,
            ],
            ..ObjectFilter::default()
        })
    }

    fn aggregate_counter_debit(
        source: rv1::CostObjectRef,
        object: rv1::CostObjectRef,
        kind: CounterKind,
        count: u32,
        filter: &ObjectFilter,
    ) -> CostDebit {
        CostDebit::RemoveCounters {
            object,
            kind,
            count,
            payment_source: CounterDebitSource::AggregatePermanent {
                ability_source: source,
                filter: Box::new(filter.clone()),
            },
        }
    }

    fn ability_transaction(debits: Vec<CostDebit>) -> CostTransactionPlan {
        CostTransactionPlan {
            purpose: CostPurpose::Ability,
            player: 0,
            player_idx: 0,
            debits,
            cast_cost_receipts: vec![],
        }
    }

    fn prepared_aggregate_counter_transaction(
        engine: &GameEngine,
        source: ObjectId,
        artifact: ObjectId,
        creature: ObjectId,
    ) -> CostTransactionPlan {
        let source_ref = engine.payment_object_ref(source);
        let artifact_ref = engine.payment_object_ref(artifact);
        let creature_ref = engine.payment_object_ref(creature);
        let costs = [
            AbilityCost::PayLife { amount: 2 },
            AbilityCost::Mana(ManaCost::parse("{G}").unwrap()),
            AbilityCost::RemoveCountersFromPermanents {
                count: 3,
                counter: None,
                filter: *aggregate_test_filter(),
            },
        ];
        let selection = rv1::CostSelection {
            cost_index: 2,
            selection: Some(rv1::cost_selection::Selection::CounterRemovalGroup(
                rv1::CounterRemovalGroupSelection {
                    contributions: vec![
                        rv1::CounterRemovalContribution {
                            object: Some(artifact_ref),
                            option_id: crate::engine::counters::counter_option_id(
                                CounterKind::Charge,
                            ),
                            count: 2,
                        },
                        rv1::CounterRemovalContribution {
                            object: Some(creature_ref),
                            option_id: crate::engine::counters::counter_option_id(
                                CounterKind::Night,
                            ),
                            count: 1,
                        },
                    ],
                },
            )),
        };
        let context = TrustedAggregateCounterCosts::test_accepted_announcement(0, source_ref);
        engine
            .prepare_ability_costs_with_trusted_aggregate(
                0,
                0,
                source,
                &costs,
                &[],
                &[selection],
                &[],
                0,
                0,
                ActivatedManaReduction::default(),
                context,
            )
            .expect("valid accepted group rows and resource costs prepare together")
            .finish_with_permission(&engine.state, engine.mana_spend_permission(0))
            .expect("the complete prepared cost, including green mana, can be paid")
    }

    #[test]
    fn aggregate_counter_captured_source_return_differs_from_selected_live_source() {
        let (mut aggregate, source, artifact, creature) =
            aggregate_transaction_fixture(602_432, 20);
        aggregate.state.players[0].mana_pool.ordinary_mut().green = 1;
        let original_source = aggregate.payment_object_ref(source);
        let plan = prepared_aggregate_counter_transaction(&aggregate, source, artifact, creature);
        crate::engine::resolution::move_object_to_zone(
            &mut aggregate.state,
            aggregate.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("the original aggregate source leaves after preparation");
        crate::engine::resolution::move_object_to_zone(
            &mut aggregate.state,
            aggregate.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .expect("the same ObjectId returns as a new source incarnation");
        assert_ne!(
            aggregate.payment_object_ref(source).zone_change_generation,
            original_source.zone_change_generation
        );

        let receipt = aggregate
            .commit_cost_transaction(plan)
            .expect("captured aggregate authorization does not require the old source incarnation");
        assert_eq!(receipt.life_paid, 2);
        assert_eq!(aggregate.state.players[0].life, 18);
        assert_eq!(aggregate.state.players[0].mana_pool.unrestricted().green, 0);
        assert_eq!(
            aggregate.state.objects[&artifact].counter_count(CounterKind::Charge),
            0
        );
        assert_eq!(
            aggregate.state.objects[&creature].counter_count(CounterKind::Night),
            0
        );

        let (mut selected, selected_source, _, selected_creature) =
            aggregate_transaction_fixture(602_433, 20);
        selected.state.players[0].mana_pool.ordinary_mut().green = 1;
        let selected_creature_ref = selected.payment_object_ref(selected_creature);
        let selected_filter = Box::new(ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            owner: TargetOwner::You,
            permanent_types: vec![PermanentTypeFilter::Creature],
            ..ObjectFilter::default()
        });
        let selected_costs = [
            AbilityCost::PayLife { amount: 2 },
            AbilityCost::Mana(ManaCost::parse("{G}").unwrap()),
            AbilityCost::RemoveCounters {
                counter: Some(CounterKind::Night),
                count: 1,
                payment_source: CounterRemovalPaymentSource::SelectedPermanent(selected_filter),
            },
        ];
        let selected_rows = [rv1::CostSelection {
            cost_index: 2,
            selection: Some(rv1::cost_selection::Selection::CounterRemoval(
                rv1::CounterRemovalSelection {
                    source: Some(selected_creature_ref),
                    option_id: crate::engine::counters::counter_option_id(CounterKind::Night),
                },
            )),
        }];
        let selected_plan = selected
            .prepare_ability_costs(
                0,
                0,
                selected_source,
                &selected_costs,
                &[],
                &selected_rows,
                &[],
                0,
                0,
                ActivatedManaReduction::default(),
            )
            .expect("the selected-permanent plan captures the live source incarnation")
            .finish_with_permission(&selected.state, selected.mana_spend_permission(0))
            .expect("the complete selected-permanent cost, including green mana, can be paid");
        crate::engine::resolution::move_object_to_zone(
            &mut selected.state,
            selected.registry,
            selected_source,
            Zone::Graveyard,
            None,
        )
        .expect("the selected-cost source leaves after preparation");
        crate::engine::resolution::move_object_to_zone(
            &mut selected.state,
            selected.registry,
            selected_source,
            Zone::Battlefield,
            None,
        )
        .expect("the selected-cost source returns with a new generation");
        let before_rejected_commit = format!("{:?}", selected.state);
        assert!(selected.commit_cost_transaction(selected_plan).is_err());
        assert_eq!(format!("{:?}", selected.state), before_rejected_commit);
        assert_eq!(selected.state.players[0].life, 20);
        assert_eq!(selected.state.players[0].mana_pool.unrestricted().green, 1);
        assert_eq!(
            selected.state.objects[&selected_creature].counter_count(CounterKind::Night),
            1
        );
        assert!(selected.state.pending_ability_activation.is_none());
        assert!(selected.pending_ability_activation_internal.is_none());
    }

    #[test]
    fn aggregate_counter_prepared_contributor_changes_reject_before_other_debits() {
        #[derive(Clone, Copy)]
        enum ContributorChange {
            DerivedControl,
            DerivedType,
            Phasing,
            ZoneChange,
            CounterAmount,
        }

        for (offset, change) in [
            ContributorChange::DerivedControl,
            ContributorChange::DerivedType,
            ContributorChange::Phasing,
            ContributorChange::ZoneChange,
            ContributorChange::CounterAmount,
        ]
        .into_iter()
        .enumerate()
        {
            let seed = 602_440 + offset as u64;
            let (mut engine, source, artifact, creature) = aggregate_transaction_fixture(seed, 20);
            engine.state.players[0].mana_pool.ordinary_mut().green = 1;
            let old_artifact_ref = engine.payment_object_ref(artifact);
            let plan = prepared_aggregate_counter_transaction(&engine, source, artifact, creature);
            match change {
                ContributorChange::DerivedControl => {
                    engine
                        .state
                        .continuous_effects
                        .push(crate::state::ContinuousEffect {
                            trigger_grant_origin: None,
                            source_id: None,
                            affected: crate::state::AffectedScope::Single(artifact),
                            kind: tricerules_card_model::ContinuousEffectKind::Layer2Control {
                                controller: tricerules_card_model::ControllerReference::Fixed(1),
                            },
                            condition: None,
                            duration: tricerules_card_model::EffectDuration::UntilEndOfTurn,
                            timestamp: 100,
                        });
                    assert_eq!(engine.controller_of(artifact), Some(1));
                }
                ContributorChange::DerivedType => {
                    engine
                        .state
                        .continuous_effects
                        .push(crate::state::ContinuousEffect {
                            trigger_grant_origin: None,
                            source_id: None,
                            affected: crate::state::AffectedScope::Single(creature),
                            kind: tricerules_card_model::ContinuousEffectKind::Layer4RemoveCreature,
                            condition: None,
                            duration: tricerules_card_model::EffectDuration::UntilEndOfTurn,
                            timestamp: 100,
                        });
                    assert!(!engine.characteristics(creature).unwrap().is_creature());
                }
                ContributorChange::Phasing => {
                    engine
                        .state
                        .objects
                        .get_mut(&artifact)
                        .unwrap()
                        .phase_status = Some(crate::state::PhasedOutStatus {
                        phase_out_under: 0,
                        phase_in_due_after_departed_turn: false,
                        phase_in_with: None,
                        direct_attachment_snapshot: None,
                    });
                }
                ContributorChange::ZoneChange => {
                    crate::engine::resolution::move_object_to_zone(
                        &mut engine.state,
                        engine.registry,
                        artifact,
                        Zone::Graveyard,
                        None,
                    )
                    .expect("contributor leaves after payment preparation");
                    crate::engine::resolution::move_object_to_zone(
                        &mut engine.state,
                        engine.registry,
                        artifact,
                        Zone::Battlefield,
                        None,
                    )
                    .expect("contributor returns under a new generation");
                    engine
                        .state
                        .objects
                        .get_mut(&artifact)
                        .unwrap()
                        .add_counters(CounterKind::Charge, 2, 0);
                    assert_ne!(
                        engine.payment_object_ref(artifact).zone_change_generation,
                        old_artifact_ref.zone_change_generation
                    );
                }
                ContributorChange::CounterAmount => {
                    engine
                        .state
                        .objects
                        .get_mut(&artifact)
                        .unwrap()
                        .counters
                        .insert(CounterKind::Charge, 1);
                    assert_eq!(
                        engine.state.objects[&artifact].counter_count(CounterKind::Charge),
                        1
                    );
                }
            }

            let before_rejected_commit = format!("{:?}", engine.state);
            assert!(
                engine.commit_cost_transaction(plan).is_err(),
                "prepared aggregate debit must reject contributor change {offset}"
            );
            assert_eq!(
                format!("{:?}", engine.state),
                before_rejected_commit,
                "stale group must reject before fixed life, mana, or other counters are debited"
            );
            assert_eq!(engine.state.players[0].life, 20);
            assert_eq!(engine.state.players[0].mana_pool.unrestricted().green, 1);
            assert_eq!(
                engine.state.objects[&creature].counter_count(CounterKind::Night),
                1
            );
            assert!(engine.state.pending_ability_activation.is_none());
            assert!(engine.pending_ability_activation_internal.is_none());
        }
    }

    #[test]
    fn aggregate_counter_debits_share_overdraw_and_combined_life_validation() {
        let filter = aggregate_test_filter();
        let (mut overdraw, source, artifact, _) = aggregate_transaction_fixture(602_424, 20);
        let source_ref = overdraw.payment_object_ref(source);
        let artifact_ref = overdraw.payment_object_ref(artifact);
        let overdraw_plan = ability_transaction(vec![
            aggregate_counter_debit(source_ref, artifact_ref, CounterKind::Charge, 2, &filter),
            CostDebit::RemoveCounters {
                object: artifact_ref,
                kind: CounterKind::Charge,
                count: 1,
                payment_source: CounterDebitSource::SelectedPermanent {
                    ability_source: source_ref,
                    filter: filter.clone(),
                },
            },
        ]);
        let before = serde_json::to_value(&overdraw.state)
            .expect("serialize state before shared aggregate/singleton overdraw");
        assert!(overdraw.commit_cost_transaction(overdraw_plan).is_err());
        assert_eq!(
            serde_json::to_value(&overdraw.state)
                .expect("serialize state after shared aggregate/singleton overdraw"),
            before,
            "aggregate and singleton debits cannot consume the same counter twice"
        );

        let (mut loyalty_conflict, walker, _, _) = aggregate_transaction_fixture(602_425, 20);
        loyalty_conflict
            .state
            .objects
            .get_mut(&walker)
            .unwrap()
            .card_id = "jace_beleren".into();
        loyalty_conflict
            .state
            .objects
            .get_mut(&walker)
            .unwrap()
            .counters
            .insert(CounterKind::Loyalty, 1);
        let walker_ref = loyalty_conflict.payment_object_ref(walker);
        let loyalty_filter = ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            owner: TargetOwner::You,
            permanent_types: vec![PermanentTypeFilter::Planeswalker],
            ..ObjectFilter::default()
        };
        let loyalty_plan = ability_transaction(vec![
            aggregate_counter_debit(
                walker_ref,
                walker_ref,
                CounterKind::Loyalty,
                1,
                &loyalty_filter,
            ),
            CostDebit::Loyalty {
                object_id: walker,
                generation: walker_ref.zone_change_generation,
                delta: -1,
            },
        ]);
        let before = serde_json::to_value(&loyalty_conflict.state)
            .expect("serialize state before aggregate and negative loyalty share a slot");
        assert!(loyalty_conflict
            .commit_cost_transaction(loyalty_plan)
            .is_err());
        assert_eq!(
            serde_json::to_value(&loyalty_conflict.state)
                .expect("serialize state after aggregate and negative loyalty share a slot"),
            before,
            "negative loyalty and aggregate rows compete for the same current counter units"
        );

        let (mut independent_kinds, walker, artifact, _) =
            aggregate_transaction_fixture(602_426, 20);
        independent_kinds
            .state
            .objects
            .get_mut(&walker)
            .unwrap()
            .card_id = "jace_beleren".into();
        independent_kinds
            .state
            .objects
            .get_mut(&walker)
            .unwrap()
            .counters
            .insert(CounterKind::Loyalty, 1);
        let walker_ref = independent_kinds.payment_object_ref(walker);
        let artifact_ref = independent_kinds.payment_object_ref(artifact);
        let artifact_filter = ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            owner: TargetOwner::You,
            permanent_types: vec![PermanentTypeFilter::Artifact],
            ..ObjectFilter::default()
        };
        independent_kinds
            .commit_cost_transaction(ability_transaction(vec![
                aggregate_counter_debit(
                    walker_ref,
                    artifact_ref,
                    CounterKind::Charge,
                    1,
                    &artifact_filter,
                ),
                CostDebit::Loyalty {
                    object_id: walker,
                    generation: walker_ref.zone_change_generation,
                    delta: -1,
                },
            ]))
            .expect("independent counter kinds pay from their own slots");
        assert_eq!(
            independent_kinds.state.objects[&artifact].counter_count(CounterKind::Charge),
            1
        );
        assert_eq!(
            independent_kinds.state.objects[&walker].counter_count(CounterKind::Loyalty),
            0
        );

        let (mut positive_does_not_finance, walker, _, _) =
            aggregate_transaction_fixture(602_427, 20);
        positive_does_not_finance
            .state
            .objects
            .get_mut(&walker)
            .unwrap()
            .card_id = "jace_beleren".into();
        positive_does_not_finance
            .state
            .objects
            .get_mut(&walker)
            .unwrap()
            .counters
            .remove(&CounterKind::Loyalty);
        let walker_ref = positive_does_not_finance.payment_object_ref(walker);
        let source_allowed_filter = ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            owner: TargetOwner::You,
            permanent_types: vec![PermanentTypeFilter::Planeswalker],
            ..ObjectFilter::default()
        };
        let positive_plan = ability_transaction(vec![
            aggregate_counter_debit(
                walker_ref,
                walker_ref,
                CounterKind::Loyalty,
                1,
                &source_allowed_filter,
            ),
            CostDebit::Loyalty {
                object_id: walker,
                generation: walker_ref.zone_change_generation,
                delta: 1,
            },
        ]);
        let before = serde_json::to_value(&positive_does_not_finance.state)
            .expect("serialize state before checking positive counter additions");
        assert!(positive_does_not_finance
            .commit_cost_transaction(positive_plan)
            .is_err());
        assert_eq!(
            serde_json::to_value(&positive_does_not_finance.state)
                .expect("serialize state after checking positive counter additions"),
            before,
            "a positive loyalty cost cannot create counters used by a removal cost"
        );

        let plan_with_phyrexian = |engine: &GameEngine,
                                   source: ObjectId,
                                   artifact: ObjectId,
                                   creature: ObjectId| {
            let mana = super::super::mana::plan_mana_payment_with_reduction(
                &engine.state,
                0,
                &ManaCost::parse("{G/P}{G/P}").unwrap(),
                0,
                0,
                0,
                &[
                    rv1::FlexPipPayment {
                        pip_index: 0,
                        pay_life: true,
                        mana_color: 0,
                    },
                    rv1::FlexPipPayment {
                        pip_index: 1,
                        pay_life: true,
                        mana_color: 0,
                    },
                ],
            )
            .unwrap();
            let source_ref = engine.payment_object_ref(source);
            let artifact_ref = engine.payment_object_ref(artifact);
            let creature_ref = engine.payment_object_ref(creature);
            ability_transaction(vec![
                aggregate_counter_debit(source_ref, artifact_ref, CounterKind::Charge, 2, &filter),
                aggregate_counter_debit(source_ref, creature_ref, CounterKind::Night, 1, &filter),
                CostDebit::Mana(mana),
                CostDebit::Life { amount: 2 },
            ])
        };
        let (mut short_life, source, artifact, creature) =
            aggregate_transaction_fixture(602_428, 5);
        let short_life_plan = plan_with_phyrexian(&short_life, source, artifact, creature);
        let before = serde_json::to_value(&short_life.state)
            .expect("serialize state before insufficient combined life payment");
        assert!(short_life.commit_cost_transaction(short_life_plan).is_err());
        assert_eq!(
            serde_json::to_value(&short_life.state)
                .expect("serialize state after insufficient combined life payment"),
            before,
            "fixed and Phyrexian life are checked together before counter removal"
        );

        let (mut exact_life, source, artifact, creature) =
            aggregate_transaction_fixture(602_429, 6);
        let exact_life_receipt = exact_life
            .commit_cost_transaction(plan_with_phyrexian(&exact_life, source, artifact, creature))
            .expect("the exact combined life total is payable");
        assert_eq!(exact_life_receipt.life_paid, 6);
        assert_eq!(exact_life.state.players[0].life, 0);
        assert_eq!(
            exact_life.state.objects[&artifact].counter_count(CounterKind::Charge),
            0
        );
        assert_eq!(
            exact_life.state.objects[&creature].counter_count(CounterKind::Night),
            0
        );

        let (mut stale_mana, source, artifact, _) = aggregate_transaction_fixture(602_430, 20);
        stale_mana.state.players[0].mana_pool.ordinary_mut().green = 1;
        let mana = super::super::mana::plan_mana_payment_with_reduction(
            &stale_mana.state,
            0,
            &ManaCost::parse("{G}").unwrap(),
            0,
            0,
            0,
            &[],
        )
        .unwrap();
        stale_mana.state.players[0].mana_pool.ordinary_mut().green = 0;
        let source_ref = stale_mana.payment_object_ref(source);
        let artifact_ref = stale_mana.payment_object_ref(artifact);
        let stale_mana_plan = ability_transaction(vec![
            aggregate_counter_debit(source_ref, artifact_ref, CounterKind::Charge, 1, &filter),
            CostDebit::Mana(mana),
        ]);
        let before = serde_json::to_value(&stale_mana.state)
            .expect("serialize state before stale mana with aggregate rows");
        assert!(stale_mana.commit_cost_transaction(stale_mana_plan).is_err());
        assert_eq!(
            serde_json::to_value(&stale_mana.state)
                .expect("serialize state after stale mana with aggregate rows"),
            before,
            "stale mana cannot partially debit aggregate counters"
        );

        let (mut stale_restricted, source, artifact, _) =
            aggregate_transaction_fixture(602_431, 20);
        stale_restricted.state.players[0]
            .mana_pool
            .ordinary_mut()
            .green = 1;
        stale_restricted.state.players[0].mana_pool.add(
            crate::state::ManaProvenance::new(
                false,
                tricerules_card_model::primitives::ManaRetention::EndOfStep,
                Some(17),
            ),
            crate::state::ManaCounts::from_amount(ManaAmount {
                g: 1,
                ..Default::default()
            }),
        );
        let selections = [rv1::ManaSpendSelection {
            restriction_group_id: 17,
            g: 1,
            ..Default::default()
        }];
        let mana = plan_mana_payment_with_restricted_reduction(
            &stale_restricted.state,
            0,
            &ManaCost::parse("{G}{G}").unwrap(),
            0,
            0,
            0,
            &[],
            &selections,
            &[17],
        )
        .unwrap();
        stale_restricted.state.players[0].mana_pool.clear();
        stale_restricted.state.players[0]
            .mana_pool
            .ordinary_mut()
            .green = 1;
        let source_ref = stale_restricted.payment_object_ref(source);
        let artifact_ref = stale_restricted.payment_object_ref(artifact);
        let stale_restricted_plan = ability_transaction(vec![
            aggregate_counter_debit(source_ref, artifact_ref, CounterKind::Charge, 1, &filter),
            CostDebit::Mana(mana),
        ]);
        let before = serde_json::to_value(&stale_restricted.state)
            .expect("serialize state before stale restricted mana with aggregate rows");
        assert!(stale_restricted
            .commit_cost_transaction(stale_restricted_plan)
            .is_err());
        assert_eq!(
            serde_json::to_value(&stale_restricted.state)
                .expect("serialize state after stale restricted mana with aggregate rows"),
            before,
            "missing restricted groups cannot partially debit aggregate counters"
        );
    }

    #[test]
    fn issue_153_blight_then_sacrifice_preserves_post_counter_lki_and_one_event() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            153020,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let oid = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&oid).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            oid,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let generation = engine.state.zone_change_generation[&oid];
        let snapshot = engine.sacrifice_snapshot(oid).unwrap();
        // Authored order is deliberately reversed: all counters must be placed before departure.
        let plan = CostTransactionPlan {
            purpose: CostPurpose::Ability,
            player: 0,
            player_idx: 0,
            cast_cost_receipts: vec![],
            debits: vec![
                CostDebit::SacrificeGroup {
                    objects: vec![(snapshot, 0)],
                },
                CostDebit::Blight {
                    object: rv1::CostObjectRef {
                        object_id: oid,
                        zone_change_generation: generation,
                    },
                    count: 2,
                },
                CostDebit::Tap {
                    object_id: oid,
                    generation,
                },
            ],
        };
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        assert_eq!(receipt.blight_receipts.len(), 1);
        assert_eq!(
            receipt
                .trigger_events
                .iter()
                .filter(|event| matches!(event, GameEvent::Blighted(_)))
                .count(),
            1
        );
        assert_eq!(
            receipt.sacrificed[0].source.power_toughness,
            (Some(0), Some(0))
        );
        assert_eq!(
            receipt.blight_receipts[0]
                .creature
                .unwrap()
                .zone_change_generation,
            generation
        );
        assert_eq!(engine.state.objects[&oid].zone, Zone::Graveyard);
        assert!(engine.state.zone_change_generation[&oid] > generation);
    }

    #[test]
    fn non_ability_blight_costs_record_counter_placement_events_under_laezel() {
        for (index, purpose) in [CostPurpose::Spell, CostPurpose::Resolution]
            .into_iter()
            .enumerate()
        {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                153_120 + index as u64,
                &[0, 1],
                20,
                None,
                true,
            )
            .unwrap();
            let hand = engine.state.players[0].hand.clone();
            let creature = hand[0];
            let laezel = hand[1];
            for (object_id, card_id) in [
                (creature, "ancient_brontodon"),
                (laezel, "laezel,_vlaakiths_champion"),
            ] {
                engine.state.objects.get_mut(&object_id).unwrap().card_id = card_id.into();
                move_object_to_zone(
                    &mut engine.state,
                    engine.registry,
                    object_id,
                    Zone::Battlefield,
                    None,
                )
                .unwrap();
            }
            {
                let object = engine.state.objects.get_mut(&creature).unwrap();
                object.power = Some(9);
                object.toughness = Some(9);
            }
            engine.emit_static_abilities_on_enter(laezel);
            let generation = engine.state.zone_change_generation[&creature];
            let plan = CostTransactionPlan {
                purpose,
                player: 0,
                player_idx: 0,
                cast_cost_receipts: vec![],
                debits: vec![CostDebit::Blight {
                    object: rv1::CostObjectRef {
                        object_id: creature,
                        zone_change_generation: generation,
                    },
                    count: 2,
                }],
            };

            let receipt = engine
                .commit_cost_transaction(plan)
                .expect("Blight cost commits with Lae'zel's replacement");

            assert_eq!(
                engine.state.objects[&creature].counter_count(CounterKind::MinusOneMinusOne),
                3
            );
            assert_eq!(
                receipt
                    .trigger_events
                    .iter()
                    .filter(|event| matches!(
                        event,
                        GameEvent::CountersPlaced {
                            object,
                            kind: CounterKind::MinusOneMinusOne,
                            ..
                        } if object.object_id == creature
                    ))
                    .count(),
                1,
                "counter-placement triggers observe the replaced cost event"
            );
            assert_eq!(receipt.blight_receipts.len(), 1);
        }
    }

    #[test]
    fn issue_168_one_exile_cost_keeps_its_simultaneous_group() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            168020,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let ids = engine.state.players[0].hand[..3].to_vec();
        for (i, oid) in ids.iter().enumerate() {
            engine.state.objects.get_mut(oid).unwrap().card_id = "grizzly_bears".into();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                *oid,
                if i == 0 {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                },
                None,
            )
            .unwrap();
        }
        let costs = [AbilityCost::ExileGraveyardCards {
            constraint: ObjectPaymentConstraint::ExactCount(2),
            filter: Default::default(),
            exclude_source: true,
        }];
        let selections = [rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::GraveyardObjects(
                rv1::CostObjectRefs {
                    objects: ids[1..]
                        .iter()
                        .map(|object_id| rv1::CostObjectRef {
                            object_id: *object_id,
                            zone_change_generation: engine.state.zone_change_generation[object_id],
                        })
                        .collect(),
                },
            )),
        }];
        let plan = engine
            .plan_ability_costs(0, 0, ids[0], &costs, &[], &selections, &[], 0, 0)
            .unwrap();
        let receipt = engine.commit_cost_transaction(plan).unwrap();
        let batches: Vec<_> = receipt
            .trigger_events
            .iter()
            .filter_map(|event| match event {
                GameEvent::ZoneChanges(batch) if !batch.moves.is_empty() => Some(batch),
                _ => None,
            })
            .collect();
        assert_eq!(
            batches.len(),
            1,
            "one instruction must not become per-card events"
        );
        assert_eq!(batches[0].moves.len(), 2);
    }

    #[test]
    fn issue_169_tap_components_keep_action_boundaries_and_stale_groups_are_atomic() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            169030,
            &[7, 19],
            20,
            None,
            true,
        )
        .unwrap();
        let objects = engine.state.players[1].hand[..3].to_vec();
        for oid in &objects {
            engine.state.objects.get_mut(oid).unwrap().card_id = "grizzly_bears".into();
            super::super::super::resolution::move_object_to_zone(
                &mut engine.state,
                engine.registry,
                *oid,
                Zone::Battlefield,
                None,
            )
            .unwrap();
        }
        let references = objects
            .iter()
            .map(|oid| (*oid, engine.state.zone_change_generation[oid]))
            .collect::<Vec<_>>();
        let plan = |stale| CostTransactionPlan {
            purpose: CostPurpose::Ability,
            player: 19,
            player_idx: 1,
            cast_cost_receipts: vec![],
            debits: vec![
                CostDebit::Tap {
                    object_id: objects[0],
                    generation: references[0].1,
                },
                CostDebit::TapGroup {
                    objects: vec![
                        references[1],
                        (objects[2], references[2].1 + u64::from(stale)),
                    ],
                    demand: None,
                    cast_cost_kind: None,
                },
            ],
        };
        let before = format!("{:?}", engine.state);
        assert!(engine.commit_cost_transaction(plan(true)).is_err());
        assert_eq!(format!("{:?}", engine.state), before);
        let receipt = engine.commit_cost_transaction(plan(false)).unwrap();
        let actions = receipt
            .trigger_events
            .iter()
            .map(|event| {
                let GameEvent::BecameTapped { action, .. } = event else {
                    panic!("tap receipt")
                };
                assert_eq!(action.actor, 19);
                action.id
            })
            .collect::<Vec<_>>();
        assert_eq!(actions.len(), 3);
        assert_ne!(
            actions[0], actions[1],
            "source tap is a separate cost component"
        );
        assert_eq!(
            actions[1], actions[2],
            "one selected tap cost is simultaneous"
        );
        assert_eq!(engine.state.next_tap_action_id, 2);
    }

    #[test]
    fn issue_172_receipts_count_actual_mana_not_cost_or_life() {
        // Costs, X, taxes and reductions exercise the shared planner, not a printed-MV proxy.
        for (cost, x, extra, reduction, phyrexian, expected) in [
            ("{2}{G}", 0, 0, 2, false, 1),
            ("{X}{G}", 3, 2, 1, false, 5),
            ("{2}{G}", 0, 0, 0, false, 3),
            ("{0}", 0, 0, 0, false, 0),
            ("{G/P}", 0, 0, 0, true, 0),
            ("{G/P}", 0, 0, 0, false, 1),
        ] {
            for purpose in [CostPurpose::Spell, CostPurpose::Ability] {
                let mut engine = GameEngine::new(
                    tricerules_cards::registry::global(),
                    172010,
                    &[0, 1],
                    20,
                    None,
                    true,
                )
                .unwrap();
                engine.state.players[0].mana_pool.ordinary_mut().green = 1;
                engine.state.players[0].mana_pool.add(
                    crate::state::ManaProvenance::new(
                        false,
                        tricerules_card_model::primitives::ManaRetention::EndOfCombat,
                        None,
                    ),
                    crate::state::ManaCounts {
                        colorless: 10,
                        ..Default::default()
                    },
                );
                let flex = if phyrexian {
                    vec![rv1::FlexPipPayment {
                        pip_index: 0,
                        pay_life: true,
                        mana_color: 0,
                    }]
                } else {
                    vec![]
                };
                let mana = super::super::mana::plan_mana_payment_with_reduction(
                    &engine.state,
                    0,
                    &ManaCost::parse(cost).unwrap(),
                    x,
                    extra,
                    reduction,
                    &flex,
                )
                .unwrap();
                let payment = engine
                    .commit_cost_transaction(CostTransactionPlan {
                        purpose,
                        player: 0,
                        player_idx: 0,
                        debits: vec![CostDebit::Mana(mana)],
                        cast_cost_receipts: vec![],
                    })
                    .unwrap();
                assert_eq!(payment.mana_spent, expected, "{cost}");
                assert_eq!(payment.life_paid, if phyrexian { 2 } else { 0 });
                assert_eq!(
                    engine
                        .state
                        .turn_history
                        .current
                        .player(0)
                        .mana_spent_casting_spells,
                    if purpose == CostPurpose::Spell {
                        expected
                    } else {
                        0
                    }
                );
            }
        }
    }

    #[test]
    fn issue_170_life_payment_history_is_committed_atomically() {
        for purpose in [CostPurpose::Spell, CostPurpose::Ability] {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                170002,
                &[0, 1],
                20,
                None,
                true,
            )
            .unwrap();
            let mana = super::super::mana::plan_mana_payment_with_reduction(
                &engine.state,
                0,
                &ManaCost::parse("{G/P}").unwrap(),
                0,
                0,
                0,
                &[rv1::FlexPipPayment {
                    pip_index: 0,
                    pay_life: true,
                    mana_color: 0,
                }],
            )
            .unwrap();
            let plan = CostTransactionPlan {
                purpose,
                player: 0,
                player_idx: 0,
                debits: vec![
                    CostDebit::Mana(mana.clone()),
                    CostDebit::Tap {
                        object_id: u32::MAX,
                        generation: 0,
                    },
                ],
                cast_cost_receipts: vec![],
            };
            let before = format!("{:?}", engine.state);
            assert!(engine.commit_cost_transaction(plan).is_err());
            assert_eq!(format!("{:?}", engine.state), before);
            let receipt = engine
                .commit_cost_transaction(CostTransactionPlan {
                    purpose,
                    player: 0,
                    player_idx: 0,
                    debits: vec![CostDebit::Mana(mana)],
                    cast_cost_receipts: vec![],
                })
                .unwrap();
            assert_eq!(receipt.life_paid, 2);
            assert_eq!(engine.state.players[0].life, 18);
            assert_eq!(engine.state.turn_history.current.player(0).life_lost, 2);
            assert_eq!(engine.state.turn_history.current.player(0).life_gained, 0);
        }
    }

    #[test]
    fn issue_199_fixed_and_phyrexian_life_payments_are_validated_as_one_total() {
        let plan = |engine: &GameEngine| {
            let mana = super::super::mana::plan_mana_payment_with_reduction(
                &engine.state,
                0,
                &ManaCost::parse("{G/P}").unwrap(),
                0,
                0,
                0,
                &[rv1::FlexPipPayment {
                    pip_index: 0,
                    pay_life: true,
                    mana_color: 0,
                }],
            )
            .unwrap();
            CostTransactionPlan {
                purpose: CostPurpose::Spell,
                player: 0,
                player_idx: 0,
                debits: vec![CostDebit::Mana(mana), CostDebit::Life { amount: 3 }],
                cast_cost_receipts: vec![],
            }
        };

        let mut insufficient = GameEngine::new(
            tricerules_cards::registry::global(),
            199_010,
            &[0, 1],
            4,
            None,
            true,
        )
        .unwrap();
        let before = format!("{:?}", insufficient.state);
        assert!(insufficient
            .commit_cost_transaction(plan(&insufficient))
            .is_err());
        assert_eq!(format!("{:?}", insufficient.state), before);

        let mut exact = GameEngine::new(
            tricerules_cards::registry::global(),
            199_011,
            &[0, 1],
            5,
            None,
            true,
        )
        .unwrap();
        let receipt = exact.commit_cost_transaction(plan(&exact)).unwrap();
        assert_eq!(receipt.life_paid, 5);
        assert_eq!(exact.state.players[0].life, 0);
        assert_eq!(exact.state.turn_history.current.player(0).life_lost, 5);
    }

    #[test]
    fn issue_172_restricted_and_retained_mana_are_counted_once_and_stale_debits_are_atomic() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            172011,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.state.players[0].mana_pool.add(
            crate::state::ManaProvenance::new(
                false,
                tricerules_card_model::primitives::ManaRetention::EndOfCombat,
                None,
            ),
            crate::state::ManaCounts {
                colorless: 2,
                ..Default::default()
            },
        );
        engine.state.players[0].mana_pool.add(
            crate::state::ManaProvenance::new(
                false,
                tricerules_card_model::primitives::ManaRetention::EndOfStep,
                Some(7),
            ),
            crate::state::ManaCounts::from_amount(ManaAmount {
                g: 1,
                ..Default::default()
            }),
        );
        let selections = [rv1::ManaSpendSelection {
            restriction_group_id: 7,
            g: 1,
            ..Default::default()
        }];
        let mana = plan_mana_payment_with_restricted_reduction(
            &engine.state,
            0,
            &ManaCost::parse("{2}{G}").unwrap(),
            0,
            0,
            0,
            &[],
            &selections,
            &[7],
        )
        .unwrap();
        assert_eq!(mana.mana_spent(), 3);
        let stale = CostTransactionPlan {
            purpose: CostPurpose::Spell,
            player: 0,
            player_idx: 0,
            debits: vec![
                CostDebit::Mana(mana.clone()),
                CostDebit::Tap {
                    object_id: u32::MAX,
                    generation: 0,
                },
            ],
            cast_cost_receipts: vec![],
        };
        let before = format!("{:?}", engine.state);
        assert!(engine.commit_cost_transaction(stale).is_err());
        assert_eq!(format!("{:?}", engine.state), before);
        let payment = engine
            .commit_cost_transaction(CostTransactionPlan {
                purpose: CostPurpose::Spell,
                player: 0,
                player_idx: 0,
                debits: vec![CostDebit::Mana(mana)],
                cast_cost_receipts: vec![],
            })
            .unwrap();
        assert_eq!(payment.mana_spent, 3);
        assert_eq!(
            engine
                .state
                .turn_history
                .current
                .player(0)
                .mana_spent_casting_spells,
            3
        );
        assert!(engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .is_empty());
        assert_eq!(engine.state.players[0].mana_pool.retained().colorless, 0);
    }

    #[test]
    fn convoke_can_tap_then_sacrifice_but_not_pay_a_second_tap_cost() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            145,
            &[0, 1],
            20,
            Some(vec![
                vec!["grizzly_bears".into(); 12],
                vec!["island".into(); 12],
            ]),
            true,
        )
        .unwrap();
        let source = engine.state.players[0].hand[0];
        let bear = engine.state.players[0].hand[1];
        crate::engine::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            bear,
            Zone::Battlefield,
            Some(0),
        )
        .unwrap();
        let reference = rv1::CostObjectRef {
            object_id: bear,
            zone_change_generation: engine.state.zone_change_generation[&bear],
        };
        let costs = [AdditionalCost::SacrificePermanent {
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                ..Default::default()
            },
        }];
        let selections = [rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::PermanentId(bear)),
        }];
        let prepared = engine
            .prepare_spell_costs(
                0,
                0,
                source,
                &ManaCost::parse("{1}").unwrap(),
                0,
                0,
                0,
                &[],
                &costs,
                &selections,
                &[],
                &[],
                &[],
                &[],
                SpellCastMethod::Normal,
                None,
            )
            .unwrap();
        assert!(prepared.can_convoke(bear));
        let payment = rv1::PaymentSelection {
            waterbend: vec![],
            expected_state_revision: engine.state.command_index,
            source: Some(rv1::CostObjectRef {
                object_id: source,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&source)
                    .copied()
                    .unwrap_or(0),
            }),
            convoke: vec![rv1::ObjectPaymentContribution {
                object: Some(reference),
                kind: rv1::ObjectPaymentKind::Generic as i32,
            }],
            mana: None,
        };
        let life = engine
            .validate_explicit_payment(0, source, true, &prepared, &payment)
            .unwrap();
        let plan = prepared
            .finish_explicit(&engine.state, &payment, life)
            .unwrap();
        // The debit order carries the rule, and revalidation happens before either mutation.
        assert!(
            matches!(&plan.debits[1], CostDebit::TapGroup { objects, .. } if objects.len() == 1 && objects[0].0 == bear)
        );
        assert!(matches!(&plan.debits[2], CostDebit::Objects(payment)
            if matches!(payment.component, ObjectPaymentComponent::Sacrifice { .. })));
        let probe = PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            waterbend_limit: None,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Spell,
                player: 0,
                player_idx: 0,
                debits: vec![CostDebit::Tap {
                    object_id: bear,
                    generation: reference.zone_change_generation,
                }],
                cast_cost_receipts: vec![],
            },
            mana: ManaCost::default(),
            x_value: 0,
            extra_mana: FixedMana::default(),
            reduction: FixedMana::default(),
            flex_payments: vec![],
            restricted_mana: vec![],
            eligible_restricted_mana: vec![],
        };
        assert!(!probe.can_convoke(bear));
        let committed = engine.commit_cost_transaction(plan).unwrap();
        assert_eq!(
            committed
                .trigger_events
                .iter()
                .filter(|e| matches!(e, GameEvent::BecameTapped { .. }))
                .count(),
            1
        );
        assert_eq!(committed.sacrificed.len(), 1);
        assert_eq!(engine.state.objects[&bear].zone, Zone::Graveyard);
    }
}

#[cfg(test)]
mod compleated_history_tests {
    use super::*;

    // These bounded prepared-payment fixtures use the stated Vraska and Nissa mana costs.
    // They exercise payment plumbing only; they do not admit or cast those cards.
    fn payment_engine(seed: u64, life: i32) -> GameEngine {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            seed,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("payment fixture engine");
        engine.state.players[0].life = life;
        engine.state.players[0].mana_pool.ordinary_mut().black = 6;
        engine.state.players[0].mana_pool.ordinary_mut().green = 7;
        engine
    }

    fn current_source(engine: &GameEngine) -> (ObjectId, rv1::CostObjectRef) {
        let object_id = *engine.state.players[0]
            .hand
            .first()
            .expect("the fixture has a real card object in hand");
        let source = engine.payment_object_ref(object_id);
        assert_eq!(source.object_id, object_id);
        assert_eq!(
            source.zone_change_generation,
            engine
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or_default()
        );
        (object_id, source)
    }

    fn prepared_spell_cost(
        mana_cost: &str,
        flex_payments: &[rv1::FlexPipPayment],
        non_mana_life: u32,
    ) -> PreparedPaymentCosts {
        let mut debits = Vec::new();
        if non_mana_life > 0 {
            debits.push(CostDebit::Life {
                amount: non_mana_life,
            });
        }
        PreparedPaymentCosts {
            mana_permission: ManaSpendPermission::None,
            spell_permission: ManaSpendPermission::None,
            waterbend_limit: None,
            transaction: CostTransactionPlan {
                purpose: CostPurpose::Spell,
                player: 0,
                player_idx: 0,
                debits,
                cast_cost_receipts: vec![],
            },
            mana: ManaCost::parse(mana_cost).expect("source-backed mana cost fixture"),
            x_value: 0,
            extra_mana: FixedMana::default(),
            reduction: FixedMana::default(),
            flex_payments: flex_payments.to_vec(),
            restricted_mana: vec![],
            eligible_restricted_mana: vec![],
        }
    }

    fn assert_ordinary_payment(
        seed: u64,
        life: i32,
        mana_cost: &str,
        flex_payments: &[rv1::FlexPipPayment],
        non_mana_life: u32,
        expected_life_paid: u32,
        expected_phyrexian_symbols_paid_with_life: u32,
    ) {
        let mut engine = payment_engine(seed, life);
        let (source_id, source) = current_source(&engine);
        assert_eq!(source.object_id, source_id);
        let prepared = prepared_spell_cost(mana_cost, flex_payments, non_mana_life);
        let before_preparation = engine
            .diagnostic_snapshot()
            .expect("diagnostic snapshot before ordinary preparation");
        let plan = prepared
            .finish_with_permission(&engine.state, ManaSpendPermission::None)
            .expect("ordinary prepared payment plan");
        assert_eq!(
            engine
                .diagnostic_snapshot()
                .expect("diagnostic snapshot after ordinary preparation"),
            before_preparation,
            "preparing payment does not change life or committed history"
        );

        let receipt = engine
            .commit_cost_transaction(plan)
            .expect("commit ordinary prepared payment");
        assert_eq!(receipt.life_paid, expected_life_paid);
        assert_eq!(
            receipt.phyrexian_symbols_paid_with_life,
            expected_phyrexian_symbols_paid_with_life
        );
        assert_eq!(
            engine.state.players[0].life,
            life - expected_life_paid as i32
        );
    }

    fn assert_explicit_payment(
        seed: u64,
        mana_cost: &str,
        flex_payments: &[rv1::FlexPipPayment],
        exact_mana: rv1::PaymentMana,
        non_mana_life: u32,
        expected_life_paid: u32,
        expected_phyrexian_symbols_paid_with_life: u32,
    ) {
        let mut engine = payment_engine(seed, 20);
        let (source_id, source) = current_source(&engine);
        let prepared = prepared_spell_cost(mana_cost, flex_payments, non_mana_life);
        let before_preparation = engine
            .diagnostic_snapshot()
            .expect("diagnostic snapshot before explicit preparation");
        let selection = rv1::PaymentSelection {
            expected_state_revision: engine.state.command_index,
            source: Some(source),
            mana: Some(exact_mana),
            ..Default::default()
        };
        assert_eq!(
            selection.expected_state_revision,
            engine.state.command_index
        );
        let phyrexian_life = engine
            .validate_explicit_payment(0, source_id, false, &prepared, &selection)
            .expect("current explicit payment selection");
        assert_eq!(phyrexian_life, expected_life_paid - non_mana_life);
        let plan = prepared
            .finish_explicit_with_permission(
                &engine.state,
                &selection,
                phyrexian_life,
                ManaSpendPermission::None,
            )
            .expect("finish explicit payment with validated life amount");
        assert_eq!(
            engine
                .diagnostic_snapshot()
                .expect("diagnostic snapshot after explicit preparation"),
            before_preparation,
            "validating and preparing payment does not change life or committed history"
        );

        let receipt = engine
            .commit_cost_transaction(plan)
            .expect("commit explicit prepared payment");
        assert_eq!(receipt.life_paid, expected_life_paid);
        assert_eq!(
            receipt.phyrexian_symbols_paid_with_life,
            expected_phyrexian_symbols_paid_with_life
        );
        assert_eq!(engine.state.players[0].life, 20 - expected_life_paid as i32);
    }

    #[test]
    fn compleated_receipt_ordinary_payment_counts_symbols_not_total_life() {
        // Vraska: one {B/P} symbol paid with 2 life plus a separate 2-life cost is 4 life,
        // while only one symbol was paid with life.
        assert_ordinary_payment(
            2_026_110_201,
            20,
            "{4}{B}{B/P}",
            &[rv1::FlexPipPayment {
                pip_index: 2,
                pay_life: true,
                mana_color: 0,
            }],
            2,
            4,
            1,
        );

        // An explicit false selector pays the Phyrexian symbol with mana.
        assert_ordinary_payment(
            2_026_110_202,
            20,
            "{4}{B}{B/P}",
            &[rv1::FlexPipPayment {
                pip_index: 2,
                pay_life: false,
                mana_color: 0,
            }],
            0,
            0,
            0,
        );

        // A non-Phyrexian life debit changes total life paid but contributes no symbols.
        assert_ordinary_payment(2_026_110_203, 20, "{0}", &[], 2, 2, 0);

        // Nissa: exact false selectors pay both Phyrexian symbols with mana.
        assert_ordinary_payment(
            2_026_110_209,
            20,
            "{3}{G}{G}{G/P}{G/P}",
            &[
                rv1::FlexPipPayment {
                    pip_index: 3,
                    pay_life: false,
                    mana_color: 0,
                },
                rv1::FlexPipPayment {
                    pip_index: 4,
                    pay_life: false,
                    mana_color: 0,
                },
            ],
            0,
            0,
            0,
        );
        assert_ordinary_payment(
            2_026_110_210,
            20,
            "{3}{G}{G}{G/P}{G/P}",
            &[
                rv1::FlexPipPayment {
                    pip_index: 3,
                    pay_life: true,
                    mana_color: 0,
                },
                rv1::FlexPipPayment {
                    pip_index: 4,
                    pay_life: false,
                    mana_color: 0,
                },
            ],
            0,
            2,
            1,
        );
        assert_ordinary_payment(
            2_026_110_211,
            20,
            "{3}{G}{G}{G/P}{G/P}",
            &[
                rv1::FlexPipPayment {
                    pip_index: 3,
                    pay_life: true,
                    mana_color: 0,
                },
                rv1::FlexPipPayment {
                    pip_index: 4,
                    pay_life: true,
                    mana_color: 0,
                },
            ],
            0,
            4,
            2,
        );
    }

    #[test]
    fn compleated_receipt_explicit_payment_counts_locked_symbols_not_total_life() {
        // Vraska: the validated Phyrexian life amount is separate from its nonmana life cost.
        assert_explicit_payment(
            2_026_110_204,
            "{4}{B}{B/P}",
            &[rv1::FlexPipPayment {
                pip_index: 2,
                pay_life: true,
                mana_color: 0,
            }],
            rv1::PaymentMana {
                b: 5,
                ..Default::default()
            },
            2,
            4,
            1,
        );
        assert_explicit_payment(
            2_026_110_205,
            "{4}{B}{B/P}",
            &[rv1::FlexPipPayment {
                pip_index: 2,
                pay_life: false,
                mana_color: 0,
            }],
            rv1::PaymentMana {
                b: 6,
                ..Default::default()
            },
            0,
            0,
            0,
        );
        assert_explicit_payment(
            2_026_110_206,
            "{0}",
            &[],
            rv1::PaymentMana::default(),
            2,
            2,
            0,
        );

        // Nissa: explicit false selectors ensure count-by-list-length cannot pass.
        assert_explicit_payment(
            2_026_110_212,
            "{3}{G}{G}{G/P}{G/P}",
            &[
                rv1::FlexPipPayment {
                    pip_index: 3,
                    pay_life: false,
                    mana_color: 0,
                },
                rv1::FlexPipPayment {
                    pip_index: 4,
                    pay_life: false,
                    mana_color: 0,
                },
            ],
            rv1::PaymentMana {
                g: 7,
                ..Default::default()
            },
            0,
            0,
            0,
        );
        assert_explicit_payment(
            2_026_110_213,
            "{3}{G}{G}{G/P}{G/P}",
            &[
                rv1::FlexPipPayment {
                    pip_index: 3,
                    pay_life: true,
                    mana_color: 0,
                },
                rv1::FlexPipPayment {
                    pip_index: 4,
                    pay_life: false,
                    mana_color: 0,
                },
            ],
            rv1::PaymentMana {
                g: 6,
                ..Default::default()
            },
            0,
            2,
            1,
        );
        assert_explicit_payment(
            2_026_110_214,
            "{3}{G}{G}{G/P}{G/P}",
            &[
                rv1::FlexPipPayment {
                    pip_index: 3,
                    pay_life: true,
                    mana_color: 0,
                },
                rv1::FlexPipPayment {
                    pip_index: 4,
                    pay_life: true,
                    mana_color: 0,
                },
            ],
            rv1::PaymentMana {
                g: 5,
                ..Default::default()
            },
            0,
            4,
            2,
        );
    }

    #[test]
    fn compleated_receipt_rejected_commit_is_atomic_and_retry_uses_final_choices() {
        let mut insufficient = payment_engine(2_026_110_207, 20);
        let (source_id, source) = current_source(&insufficient);
        assert_eq!(source.object_id, source_id);
        let prepared = prepared_spell_cost(
            "{4}{B}{B/P}",
            &[rv1::FlexPipPayment {
                pip_index: 2,
                pay_life: true,
                mana_color: 0,
            }],
            2,
        );
        let before_preparation = insufficient
            .diagnostic_snapshot()
            .expect("diagnostic snapshot before atomicity preparation");
        let plan = prepared
            .finish_with_permission(&insufficient.state, ManaSpendPermission::None)
            .expect("prepared four-life payment");
        assert_eq!(
            insufficient
                .diagnostic_snapshot()
                .expect("diagnostic snapshot after atomicity preparation"),
            before_preparation,
            "preparation changes neither life nor committed history"
        );

        // Deliberately stale the captured life debit after preparation, then snapshot that state.
        insufficient.state.players[0].life = 3;
        let before_rejected_commit = insufficient
            .diagnostic_snapshot()
            .expect("diagnostic snapshot after making the plan insufficient");
        assert!(insufficient.commit_cost_transaction(plan).is_err());
        assert_eq!(
            insufficient
                .diagnostic_snapshot()
                .expect("diagnostic snapshot after rejected commit"),
            before_rejected_commit,
            "a rejected transaction leaves the full prepared-fixture state unchanged"
        );

        // A fresh ordinary retry pays the Phyrexian pip with mana; only the separate life cost
        // is recorded, so the symbol count remains zero.
        let (retry_source_id, retry_source) = current_source(&insufficient);
        assert_eq!(retry_source.object_id, retry_source_id);
        let mana_retry = prepared_spell_cost(
            "{4}{B}{B/P}",
            &[rv1::FlexPipPayment {
                pip_index: 2,
                pay_life: false,
                mana_color: 0,
            }],
            2,
        )
        .finish_with_permission(&insufficient.state, ManaSpendPermission::None)
        .expect("fresh mana-paid retry plan");
        let mana_retry_receipt = insufficient
            .commit_cost_transaction(mana_retry)
            .expect("commit fresh mana-paid retry");
        assert_eq!(mana_retry_receipt.life_paid, 2);
        assert_eq!(mana_retry_receipt.phyrexian_symbols_paid_with_life, 0);

        // A separate fresh fixture retries with the final life choice and records one symbol once.
        assert_ordinary_payment(
            2_026_110_208,
            20,
            "{4}{B}{B/P}",
            &[rv1::FlexPipPayment {
                pip_index: 2,
                pay_life: true,
                mana_color: 0,
            }],
            2,
            4,
            1,
        );
    }
}
