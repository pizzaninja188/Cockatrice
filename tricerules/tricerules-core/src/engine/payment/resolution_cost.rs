//! The shared resolution-time "pay this cost or decline" service (CR 118.12).
//!
//! Ward, unless-pays counters, authored resolution branches and Program `Choose` branches all
//! ask one player to pay one `ResolutionCost` while something resolves. This module owns every
//! cost-specific step of that exchange: affordability, candidates, the published prompt, submit
//! validation, the atomic commit through the cost transaction, and refresh after a parked
//! prompt is restored. Consumers own only who pays and what paying or declining means.

use super::super::events::{ev_log, object_display_name};
use super::super::*;
use super::components::ObjectPaymentComponent;
use super::transaction::{CostDebit, CostPurpose, CostTransactionPlan};
use super::PaidCardCost;
use crate::state::{PendingCostPayment, PendingCostPaymentStage};

/// What a consumer asks the service to offer.
pub(in crate::engine) struct CostOfferRequest {
    pub(in crate::engine) payer: PlayerId,
    /// The paying effect's source incarnation for source-relative object costs.
    pub(in crate::engine) source: (ObjectId, u64),
    pub(in crate::engine) cost: ResolutionCost,
    pub(in crate::engine) optional: bool,
    /// Stack object recorded on a mana payment for consumers that counter it on decline.
    pub(in crate::engine) mana_target: ObjectId,
    /// Object the published prompt is attributed to.
    pub(in crate::engine) prompt_source: ObjectId,
    pub(in crate::engine) prompt: String,
}

pub(in crate::engine) enum CostOffer {
    /// The payer cannot pay this cost now (CR 118.3, 119.4); no prompt is published.
    Unaffordable,
    Prompt {
        payment: Box<PendingCostPayment>,
        presentation: PendingResolutionPresentation,
    },
}

/// The committed result of an accepted submit. Errors leave game state unchanged and the
/// consumer restores its pending resolution.
pub(in crate::engine) enum CostSubmission {
    Paid {
        events: Vec<rv1::RuledEvent>,
        /// The amount a payer chose by paying a variable cost: the X of "you may pay {X}".
        chosen_x: Option<u32>,
        /// Blight payments record their -1/-1 counter placements for later receipt readers.
        blight_receipts: Vec<crate::state::BlightReceipt>,
    },
    Declined(Vec<rv1::RuledEvent>),
}

impl CostSubmission {
    fn paid(events: Vec<rv1::RuledEvent>) -> Self {
        Self::Paid {
            events,
            chosen_x: None,
            blight_receipts: Vec::new(),
        }
    }
}

pub(in crate::engine) enum CostRefresh {
    /// The offer still stands; the consumer re-publishes `cost_payment_choice_event`.
    Offered,
    /// The payer can no longer pay; the consumer applies its unpaid outcome.
    Unaffordable,
}

/// What the payer may choose for an object payment: the candidates and the bounds on how many.
struct ObjectOffer {
    candidates: Vec<ObjectId>,
    min: u32,
    max: u32,
}

fn object_choice_kind(cost: &ResolutionCost) -> rv1::ChoiceKind {
    match cost {
        ResolutionCost::DiscardCard { .. } | ResolutionCost::PutHandCardOnLibraryBottom => {
            rv1::ChoiceKind::HandCards
        }
        ResolutionCost::ExileGraveyardCards { .. } | ResolutionCost::CollectEvidence { .. } => {
            rv1::ChoiceKind::GraveyardCards
        }
        _ => rv1::ChoiceKind::CostObjects,
    }
}

/// A hand-bottom Commander may be redirected to the command zone by its owner (CR 903.9), so
/// that consumer finishes the commit after a second choice. The service validates its
/// selection only.
fn commit_is_consumer_owned(cost: &ResolutionCost) -> bool {
    matches!(cost, ResolutionCost::PutHandCardOnLibraryBottom)
}

/// "a creature card", "an instant card" or "a card" for a typed discard cost.
pub(in crate::engine) fn discard_cost_noun_phrase(
    filter: Option<tricerules_card_model::primitives::CardTypeFilter>,
) -> String {
    let noun = filter.map_or("card", |filter| filter.noun());
    let article = if noun.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {noun}")
}

/// The public cost kind and text shown on a branch option that carries this cost. Shared by
/// flat authored branches and Program `Choose` menus so every cost has one presentation.
pub(in crate::engine) fn resolution_branch_cost_option(
    cost: &ResolutionCost,
) -> (rv1::ResolutionBranchCostKind, String) {
    match cost {
        ResolutionCost::None => (rv1::ResolutionBranchCostKind::Unspecified, String::new()),
        ResolutionCost::Mana(cost) => (rv1::ResolutionBranchCostKind::Mana, cost.to_string()),
        ResolutionCost::Waterbend(cost) => (
            rv1::ResolutionBranchCostKind::Waterbend,
            format!("Waterbend {cost}"),
        ),
        ResolutionCost::Blight { count } => (
            rv1::ResolutionBranchCostKind::Blight,
            format!("Blight {count}"),
        ),
        ResolutionCost::PayLife { amount } => (
            rv1::ResolutionBranchCostKind::Unspecified,
            format!("{amount} life"),
        ),
        ResolutionCost::PutHandCardOnLibraryBottom => (
            rv1::ResolutionBranchCostKind::PutHandCardOnLibraryBottom,
            "Put a card on the bottom of your library".to_string(),
        ),
        ResolutionCost::TapPermanents { count, .. } => (
            rv1::ResolutionBranchCostKind::TapPermanents,
            format!("tap {count} matching permanents"),
        ),
        ResolutionCost::ExileGraveyardCards { count, .. } => (
            rv1::ResolutionBranchCostKind::ExileGraveyardCard,
            if *count == 1 {
                "exile a matching card from your graveyard".to_string()
            } else {
                format!("exile {count} matching cards from your graveyard")
            },
        ),
        ResolutionCost::CollectEvidence { minimum } => (
            rv1::ResolutionBranchCostKind::ExileGraveyardCard,
            format!("exile cards with total mana value {minimum} or greater from your graveyard"),
        ),
        ResolutionCost::DiscardCard { filter } => (
            rv1::ResolutionBranchCostKind::DiscardCard,
            format!("discard {}", discard_cost_noun_phrase(*filter)),
        ),
        ResolutionCost::SacrificePermanent { .. } => (
            rv1::ResolutionBranchCostKind::SacrificePermanent,
            "sacrifice a matching permanent".to_string(),
        ),
    }
}

impl GameEngine {
    fn cost_source_ref(source: (ObjectId, u64)) -> rv1::CostObjectRef {
        rv1::CostObjectRef {
            object_id: source.0,
            zone_change_generation: source.1,
        }
    }

    fn current_generation(&self, object_id: ObjectId) -> u64 {
        self.state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0)
    }

    pub(in crate::engine) fn plan_resolution_life_cost(
        &self,
        player: PlayerId,
        amount: u32,
    ) -> Result<CostTransactionPlan, EngineError> {
        let player_idx = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        Ok(CostTransactionPlan {
            purpose: CostPurpose::Resolution,
            player,
            player_idx,
            debits: vec![CostDebit::Life { amount }],
            cast_cost_receipts: vec![],
        })
    }

    /// CR 119.4: a player can pay life only if their life total is at least the amount.
    pub(in crate::engine) fn can_pay_resolution_life(&self, player: PlayerId, amount: u32) -> bool {
        self.plan_resolution_life_cost(player, amount)
            .and_then(|plan| self.prepare_cost_transaction_commit(plan))
            .is_ok()
    }

    /// Commit a resolution-time life payment through the cost transaction and publish it.
    pub(in crate::engine) fn commit_resolution_life_payment(
        &mut self,
        player: PlayerId,
        amount: u32,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let plan = self.plan_resolution_life_cost(player, amount)?;
        let receipt = self.commit_cost_transaction(plan)?;
        let index = self
            .state
            .player_idx(player)
            .ok_or(EngineError::UnknownPlayer(player))?;
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::LifeChanged(rv1::LifeChanged {
                player_id: player,
                new_total: self.state.players[index].life,
                delta: -(receipt.life_paid as i32),
            })),
        });
        events.push(ev_log(format!(
            "P{player} pays {} life.",
            receipt.life_paid
        )));
        Ok(())
    }

    fn live_cost_candidates(
        &self,
        payment_payer: PlayerId,
        source: (ObjectId, u64),
        cost: &ResolutionCost,
    ) -> Vec<ObjectId> {
        self.resolution_cost_candidates(payment_payer, source.0, source.1, cost)
    }

    /// The objects that can pay `cost` now, or `None` when they can't cover it. A total is
    /// reachable exactly when every candidate together reaches it, because the mana values that
    /// make up a total are never negative.
    fn live_object_offer(
        &self,
        payer: PlayerId,
        source: (ObjectId, u64),
        cost: &ResolutionCost,
        optional: bool,
    ) -> Option<ObjectOffer> {
        let component = ObjectPaymentComponent::resolution(Self::cost_source_ref(source), cost)?;
        let candidates = component.candidates(self, payer);
        let (required, max) = match component.demand().constraint {
            ObjectPaymentConstraint::ExactCount(count) => {
                if candidates.len() < count as usize {
                    return None;
                }
                (count, count)
            }
            ObjectPaymentConstraint::AggregateMinimum { .. } => {
                let all = candidates
                    .iter()
                    .map(|object_id| self.payment_object_ref(*object_id))
                    .collect::<Vec<_>>();
                if !self.object_payment_selection_satisfies(component.demand(), &all) {
                    return None;
                }
                (1, candidates.len() as u32)
            }
        };
        Some(ObjectOffer {
            candidates,
            min: if optional { 0 } else { required },
            max,
        })
    }

    /// Whether the payer's objects or life can cover `cost` now. A mana payment is always
    /// offered and reports its own legality.
    pub(in crate::engine) fn resolution_cost_is_coverable(
        &self,
        payer: PlayerId,
        source: (ObjectId, u64),
        cost: &ResolutionCost,
    ) -> bool {
        match cost {
            ResolutionCost::None | ResolutionCost::Mana(_) | ResolutionCost::Waterbend(_) => true,
            ResolutionCost::PayLife { amount } => self.can_pay_resolution_life(payer, *amount),
            _ => self.live_object_offer(payer, source, cost, true).is_some(),
        }
    }

    pub(in crate::engine) fn offer_resolution_cost(
        &self,
        request: CostOfferRequest,
    ) -> Result<CostOffer, EngineError> {
        let CostOfferRequest {
            payer,
            source,
            cost,
            optional,
            mana_target,
            prompt_source,
            prompt,
        } = request;
        let (stage, candidates, choice_kind, min, max) = match &cost {
            ResolutionCost::None => {
                return Err(EngineError::ProgramInvariant(
                    "a free resolution branch has no payment to offer",
                ));
            }
            ResolutionCost::Mana(mana) | ResolutionCost::Waterbend(mana) => {
                let mut payment = PendingManaPayment::from_cost(
                    mana_target,
                    mana.clone(),
                    self.state.undoable_mana_abilities.len(),
                );
                payment.waterbend = matches!(cost, ResolutionCost::Waterbend(_));
                // Mana abilities may still be activated during the payment, so a mana offer is
                // always published and reports its current legality instead.
                (
                    PendingCostPaymentStage::Mana(payment),
                    Vec::new(),
                    rv1::ChoiceKind::ManaPayment,
                    0,
                    0,
                )
            }
            ResolutionCost::PayLife { amount } => {
                if !self.can_pay_resolution_life(payer, *amount) {
                    return Ok(CostOffer::Unaffordable);
                }
                (
                    PendingCostPaymentStage::Life,
                    Vec::new(),
                    rv1::ChoiceKind::ResolutionBranch,
                    0,
                    1,
                )
            }
            object_cost => {
                let Some(ObjectOffer {
                    candidates,
                    min,
                    max,
                }) = self.live_object_offer(payer, source, object_cost, optional)
                else {
                    return Ok(CostOffer::Unaffordable);
                };
                let candidate_generations = candidates
                    .iter()
                    .map(|object_id| (*object_id, self.current_generation(*object_id)))
                    .collect();
                (
                    PendingCostPaymentStage::Objects {
                        candidate_generations,
                    },
                    candidates,
                    object_choice_kind(object_cost),
                    min,
                    max,
                )
            }
        };
        Ok(CostOffer::Prompt {
            payment: Box::new(PendingCostPayment {
                payer,
                source,
                cost,
                optional,
                stage,
            }),
            presentation: PendingResolutionPresentation {
                source_object_id: prompt_source,
                candidates,
                min,
                max,
                ordered: false,
                prompt,
                choice_kind,
                unique_names: false,
            },
        })
    }

    /// The public prompt for a parked cost payment. Mana prompts share the staged mana-payment
    /// contract; life uses the same single pay branch as a shock land's entry cost.
    pub(in crate::engine) fn cost_payment_choice_event(
        &self,
        deciding_player: PlayerId,
        resolution_prompt_id: u64,
        presentation: &PendingResolutionPresentation,
        payment: &PendingCostPayment,
    ) -> rv1::RuledEvent {
        let request = match (&payment.stage, &payment.cost) {
            (PendingCostPaymentStage::Mana(mana), _) => self.mana_payment_choice_required(
                deciding_player,
                resolution_prompt_id,
                presentation,
                mana,
            ),
            (PendingCostPaymentStage::Life, ResolutionCost::PayLife { amount }) => {
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id,
                    deciding_player_id: deciding_player,
                    source_object_id: presentation.source_object_id,
                    prompt_text: presentation.prompt.clone(),
                    choice_kind: rv1::ChoiceKind::ResolutionBranch as i32,
                    min: 0,
                    max: 1,
                    resolution_branches: vec![rv1::ResolutionBranchOption {
                        branch_index: 0,
                        label: format!("Pay {amount} life"),
                        cost_text: format!("{amount} life"),
                        selectable: self.can_pay_resolution_life(payment.payer, *amount),
                        ..Default::default()
                    }],
                    ..Default::default()
                }
            }
            (PendingCostPaymentStage::Life, _) => rv1::ResolutionChoiceRequired::default(),
            (PendingCostPaymentStage::Objects { .. }, cost) => {
                let candidates = &presentation.candidates;
                let demand =
                    ObjectPaymentComponent::resolution(Self::cost_source_ref(payment.source), cost)
                        .map(|component| component.demand());
                let total = demand.and_then(|demand| demand.constraint.aggregate_minimum());
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id,
                    deciding_player_id: deciding_player,
                    source_object_id: presentation.source_object_id,
                    prompt_text: presentation.prompt.clone(),
                    choice_kind: presentation.choice_kind as i32,
                    candidate_object_ids: candidates.clone(),
                    candidate_card_ids: candidates
                        .iter()
                        .map(|object_id| {
                            self.state
                                .objects
                                .get(object_id)
                                .map(|object| object.card_id.clone())
                                .unwrap_or_default()
                        })
                        .collect(),
                    candidate_names: candidates
                        .iter()
                        .map(|object_id| {
                            object_display_name(&self.state, self.registry, *object_id)
                        })
                        .collect(),
                    aggregate_minimum: demand.and_then(|demand| {
                        super::super::legal_actions::aggregate_constraint_proto(demand.constraint)
                    }),
                    candidate_contributions: total.map_or_else(Vec::new, |(_, kind)| {
                        candidates
                            .iter()
                            .map(|object_id| {
                                self.object_payment_contribution(*object_id, kind, None)
                                    .unwrap_or(0)
                            })
                            .collect()
                    }),
                    candidate_source_zones: if presentation.choice_kind
                        == rv1::ChoiceKind::GraveyardCards
                    {
                        vec![rv1::ChoiceCandidateSourceZone::Graveyard as i32; candidates.len()]
                    } else {
                        Vec::new()
                    },
                    min: presentation.min,
                    max: presentation.max,
                    ..Default::default()
                }
            }
        };
        rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(request)),
        }
    }

    pub(in crate::engine) fn mana_payment_choice_required(
        &self,
        deciding_player: PlayerId,
        resolution_prompt_id: u64,
        presentation: &PendingResolutionPresentation,
        payment: &PendingManaPayment,
    ) -> rv1::ResolutionChoiceRequired {
        rv1::ResolutionChoiceRequired {
            resolution_prompt_id,
            deciding_player_id: deciding_player,
            source_object_id: presentation.source_object_id,
            prompt_text: presentation.prompt.clone(),
            choice_kind: rv1::ChoiceKind::ManaPayment as i32,
            min: 0,
            max: 0,
            generic_mana_cost: payment.generic_mana_cost,
            payment_currently_legal: payment.variable_mana_contribution
                || if payment.mana_cost.pips.is_empty() {
                    self.can_pay_generic_mana(deciding_player, payment.generic_mana_cost)
                } else {
                    self.can_pay_resolution_mana(deciding_player, &payment.mana_cost)
                },
            mana_cost: payment.published_mana_cost(),
            waterbend: payment.waterbend,
            variable_mana_contribution: payment.variable_mana_contribution,
            variable_mana_may_decline: payment.variable_mana_may_be_declined(),
            ..Default::default()
        }
    }

    /// Validate and commit a staged mana payment, or rewind its payment-time mana abilities on
    /// decline. Shared by every resolution-time mana payment.
    pub(in crate::engine) fn submit_resolution_mana(
        &mut self,
        player: PlayerId,
        payment: &PendingManaPayment,
        source_object_id: ObjectId,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<CostSubmission, EngineError> {
        if !answer.chosen_object_ids.is_empty() {
            return Err(EngineError::Illegal(
                "mana payment choice cannot include object ids",
            ));
        }
        let mut events = Vec::new();
        match decision {
            rv1::ResolutionChoiceDecision::PayMana => {
                let mut costs = self.prepare_resolution_payment_costs(
                    player,
                    payment,
                    &answer.restricted_mana,
                    &answer.flex_payments,
                )?;
                let selection = answer
                    .payment
                    .as_ref()
                    .ok_or(EngineError::Illegal("resolution payment was not previewed"))?;
                if payment.variable_mana_contribution {
                    costs.mana = super::convoke::variable_mana_cost(
                        Some(selection),
                        &answer.restricted_mana,
                    )?;
                }
                let life = self.validate_explicit_payment(
                    player,
                    source_object_id,
                    false,
                    &costs,
                    selection,
                )?;
                let plan = costs.finish_explicit_with_permission(
                    &self.state,
                    selection,
                    life,
                    self.mana_spend_permission(player),
                )?;
                let chosen_x = payment
                    .variable_mana_contribution
                    .then(|| plan.mana_spent())
                    .flatten()
                    .map(u32::try_from)
                    .transpose()
                    .map_err(|_| EngineError::Illegal("variable mana payment overflow"))?;
                let receipt = self.commit_cost_transaction(plan)?;
                self.fire_resolution_cost_triggers(
                    receipt.trigger_events,
                    receipt.sacrificed,
                    &mut events,
                );
                events.extend(receipt.move_events);
                let cost_label = if let Some(x) = chosen_x {
                    format!("{{{x}}}")
                } else if payment.mana_cost.pips.is_empty() {
                    format!("{{{}}}", payment.generic_mana_cost)
                } else {
                    payment.mana_cost.to_string()
                };
                events.push(ev_log(format!(
                    "P{player} pays {cost_label} during resolution."
                )));
                self.state.undoable_mana_abilities.clear();
                Ok(CostSubmission::Paid {
                    events,
                    chosen_x,
                    blight_receipts: Vec::new(),
                })
            }
            rv1::ResolutionChoiceDecision::Decline => {
                if answer.payment.is_some() || !answer.restricted_mana.is_empty() {
                    return Err(EngineError::Illegal("decline cannot include a payment"));
                }
                while self.state.undoable_mana_abilities.len() > payment.undo_history_start {
                    events.push(
                        self.rewind_last_undoable_mana_ability(player, payment.undo_history_start)?,
                    );
                }
                // Resolution is consequential even though the payment-time entries were
                // rewound. Older float stays in the pool but is no longer eligible for Undo.
                self.state.undoable_mana_abilities.clear();
                Ok(CostSubmission::Declined(events))
            }
            rv1::ResolutionChoiceDecision::Unspecified => Err(EngineError::Illegal(
                "mana payment choice requires pay or decline",
            )),
            rv1::ResolutionChoiceDecision::SelectBranch => Err(EngineError::Illegal(
                "mana payment choice cannot select a branch",
            )),
            rv1::ResolutionChoiceDecision::CastSpell => Err(EngineError::Illegal(
                "mana payment choice cannot cast a transformed card",
            )),
        }
    }

    /// Validate one submitted answer against a parked cost payment and, when accepted, commit
    /// it atomically. Blight and hand-bottom selections are validated here and returned through
    /// `submit_resolution_cost_selection` instead, because their consumers finish the commit.
    pub(in crate::engine) fn submit_resolution_cost(
        &mut self,
        payment: &PendingCostPayment,
        presentation: &PendingResolutionPresentation,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<CostSubmission, EngineError> {
        match &payment.stage {
            PendingCostPaymentStage::Mana(mana) => self.submit_resolution_mana(
                payment.payer,
                mana,
                presentation.source_object_id,
                answer,
                decision,
            ),
            PendingCostPaymentStage::Life => self.submit_resolution_life(payment, answer, decision),
            PendingCostPaymentStage::Objects { .. } => {
                Self::check_object_answer_fields(answer, decision, payment.optional)?;
                if decision == rv1::ResolutionChoiceDecision::Decline {
                    return Ok(CostSubmission::Declined(Vec::new()));
                }
                self.pay_resolution_cost_objects(payment, presentation, &answer.chosen_object_ids)
            }
        }
    }

    /// Validate and commit an object payment. An empty choice is an accepted decline for an
    /// optional payment.
    pub(in crate::engine) fn pay_resolution_cost_objects(
        &mut self,
        payment: &PendingCostPayment,
        presentation: &PendingResolutionPresentation,
        chosen: &[ObjectId],
    ) -> Result<CostSubmission, EngineError> {
        if commit_is_consumer_owned(&payment.cost) {
            return Err(EngineError::ProgramInvariant(
                "this resolution cost is committed by its consumer",
            ));
        }
        let Some(selected) = self.validate_cost_object_selection(payment, presentation, chosen)?
        else {
            return Ok(CostSubmission::Declined(Vec::new()));
        };
        let plan = self.plan_resolution_object_costs(
            payment.payer,
            Self::cost_source_ref(payment.source),
            &payment.cost,
            &selected,
        )?;
        let receipt = self.commit_cost_transaction(plan)?;
        let mut events = receipt.move_events;
        self.fire_resolution_cost_triggers(receipt.trigger_events, receipt.sacrificed, &mut events);
        let payer = payment.payer;
        if let ResolutionCost::Blight { count } = payment.cost {
            // Blight does not move its creature; the public name remains available here.
            let name = object_display_name(&self.state, self.registry, selected[0].object_id);
            events.push(ev_log(format!("P{payer} blights {count} using {name}.")));
        } else {
            for cost in receipt.paid_card_costs {
                let (verb, name) = match cost {
                    PaidCardCost::Discard { card_name, .. } => ("discards", card_name),
                    PaidCardCost::Sacrifice { card_name, .. } => ("sacrifices", card_name),
                    PaidCardCost::Tap { card_name, .. } => ("taps", card_name),
                    PaidCardCost::Exile { card_name, .. } => ("exiles", card_name),
                    PaidCardCost::PutOnLibraryBottom { .. } => {
                        events.push(ev_log(format!(
                            "P{payer} puts a card on the bottom of their library."
                        )));
                        continue;
                    }
                };
                events.push(ev_log(format!("P{payer} {verb} {name}.")));
            }
        }
        Ok(CostSubmission::Paid {
            chosen_x: None,
            events,
            blight_receipts: receipt.blight_receipts,
        })
    }

    fn submit_resolution_life(
        &mut self,
        payment: &PendingCostPayment,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<CostSubmission, EngineError> {
        let ResolutionCost::PayLife { amount } = payment.cost else {
            return Err(EngineError::ProgramInvariant(
                "life payment stage lost its life cost",
            ));
        };
        if !answer.chosen_object_ids.is_empty()
            || !answer.chosen_player_ids.is_empty()
            || answer.selected_branch_index != 0
            || answer.payment.is_some()
            || !answer.restricted_mana.is_empty()
            || answer.cast_spell.is_some()
            || answer.spell_cast_announcement.is_some()
            || answer.chosen_combat_defender.is_some()
        {
            return Err(EngineError::Illegal(
                "life payment requires its payment branch or decline",
            ));
        }
        match decision {
            rv1::ResolutionChoiceDecision::SelectBranch => {
                if !self.can_pay_resolution_life(payment.payer, amount) {
                    return Err(EngineError::Illegal("not enough life to pay this cost"));
                }
                let mut events = Vec::new();
                self.commit_resolution_life_payment(payment.payer, amount, &mut events)?;
                Ok(CostSubmission::paid(events))
            }
            rv1::ResolutionChoiceDecision::Decline if payment.optional => {
                Ok(CostSubmission::Declined(Vec::new()))
            }
            rv1::ResolutionChoiceDecision::Decline => Err(EngineError::Illegal(
                "a required life payment cannot be declined",
            )),
            _ => Err(EngineError::Illegal(
                "life payment requires its payment branch or decline",
            )),
        }
    }

    fn check_object_answer_fields(
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
        optional: bool,
    ) -> Result<(), EngineError> {
        if !answer.chosen_player_ids.is_empty()
            || answer.selected_branch_index != 0
            || answer.cast_spell.is_some()
            || answer.chosen_combat_defender.is_some()
            || answer.payment.is_some()
            || !answer.restricted_mana.is_empty()
            || answer.spell_cast_announcement.is_some()
        {
            return Err(EngineError::Illegal(
                "cost payment choice contains unrelated fields",
            ));
        }
        match decision {
            rv1::ResolutionChoiceDecision::Decline if !optional => Err(EngineError::Illegal(
                "a required cost payment cannot be declined",
            )),
            rv1::ResolutionChoiceDecision::Decline if !answer.chosen_object_ids.is_empty() => Err(
                EngineError::Illegal("declining a cost payment cannot include an object"),
            ),
            rv1::ResolutionChoiceDecision::Decline | rv1::ResolutionChoiceDecision::Unspecified => {
                Ok(())
            }
            _ => Err(EngineError::Illegal(
                "cost payment requires an object choice or decline",
            )),
        }
    }

    /// Validate a submitted object answer for a consumer that finishes the commit itself
    /// (Program Choose Blight and hand-bottom payments). `Ok(None)` is an accepted decline.
    pub(in crate::engine) fn submit_resolution_cost_selection(
        &self,
        payment: &PendingCostPayment,
        presentation: &PendingResolutionPresentation,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<Option<Vec<rv1::CostObjectRef>>, EngineError> {
        Self::check_object_answer_fields(answer, decision, payment.optional)?;
        if decision == rv1::ResolutionChoiceDecision::Decline {
            return Ok(None);
        }
        self.validate_cost_object_selection(payment, presentation, &answer.chosen_object_ids)
    }

    /// Validate an object selection against the parked offer and live state. `Ok(None)` is an
    /// accepted decline; `Ok(Some(objects))` names the exact live incarnations to pay with.
    pub(in crate::engine) fn validate_cost_object_selection(
        &self,
        payment: &PendingCostPayment,
        presentation: &PendingResolutionPresentation,
        chosen: &[ObjectId],
    ) -> Result<Option<Vec<rv1::CostObjectRef>>, EngineError> {
        let PendingCostPaymentStage::Objects {
            candidate_generations,
        } = &payment.stage
        else {
            return Err(EngineError::ProgramInvariant(
                "object selection submitted for a non-object payment",
            ));
        };
        if chosen.is_empty() {
            if payment.optional {
                return Ok(None);
            }
            return Err(EngineError::Illegal(
                "a required cost payment needs a choice",
            ));
        }
        let live = self.live_cost_candidates(payment.payer, payment.source, &payment.cost);
        let mut selected = Vec::with_capacity(chosen.len());
        for &object_id in chosen {
            if selected
                .iter()
                .any(|object: &rv1::CostObjectRef| object.object_id == object_id)
            {
                return Err(EngineError::Illegal("cost payment chose an object twice"));
            }
            let Some(generation) =
                candidate_generations
                    .iter()
                    .find_map(|(candidate, generation)| {
                        (*candidate == object_id).then_some(*generation)
                    })
            else {
                return Err(EngineError::Illegal("cost payment choice is stale"));
            };
            if self.current_generation(object_id) != generation
                || !presentation.candidates.contains(&object_id)
                || !live.contains(&object_id)
            {
                return Err(EngineError::Illegal("cost payment choice became stale"));
            }
            selected.push(rv1::CostObjectRef {
                object_id,
                zone_change_generation: generation,
            });
        }
        let component = ObjectPaymentComponent::resolution(
            Self::cost_source_ref(payment.source),
            &payment.cost,
        )
        .ok_or(EngineError::ProgramInvariant(
            "object selection submitted for a cost without objects",
        ))?;
        if !self.object_payment_selection_satisfies(component.demand(), &selected) {
            return Err(EngineError::Illegal(match component.demand().constraint {
                ObjectPaymentConstraint::ExactCount(_) => {
                    "cost payment chose the wrong number of objects"
                }
                ObjectPaymentConstraint::AggregateMinimum { .. } => {
                    "cost payment chose objects below the required total"
                }
            }));
        }
        Ok(Some(selected))
    }

    /// Re-derive a parked offer from live state after its prompt is restored, so newly drawn
    /// or departed cards and changed life totals are reflected without a client inference.
    pub(in crate::engine) fn refresh_resolution_cost(
        &self,
        payment: &mut PendingCostPayment,
        presentation: &mut PendingResolutionPresentation,
    ) -> CostRefresh {
        match (&mut payment.stage, &payment.cost) {
            (PendingCostPaymentStage::Mana(_), _) => CostRefresh::Offered,
            (PendingCostPaymentStage::Life, ResolutionCost::PayLife { amount }) => {
                if self.can_pay_resolution_life(payment.payer, *amount) {
                    CostRefresh::Offered
                } else {
                    CostRefresh::Unaffordable
                }
            }
            (PendingCostPaymentStage::Life, _) => CostRefresh::Unaffordable,
            (
                PendingCostPaymentStage::Objects {
                    candidate_generations,
                },
                cost,
            ) => {
                let Some(ObjectOffer {
                    candidates,
                    min,
                    max,
                }) = self.live_object_offer(payment.payer, payment.source, cost, payment.optional)
                else {
                    return CostRefresh::Unaffordable;
                };
                *candidate_generations = candidates
                    .iter()
                    .map(|object_id| (*object_id, self.current_generation(*object_id)))
                    .collect();
                presentation.candidates = candidates;
                presentation.min = min;
                presentation.max = max;
                CostRefresh::Offered
            }
        }
    }
}
