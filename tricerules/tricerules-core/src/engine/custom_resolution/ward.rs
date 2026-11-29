use super::*;

impl GameEngine {
    /// Reconcile an already-offered Ward payment after its payer leaves. The concession path
    /// calls this only after removing that player's objects, so a captured target that left with
    /// them is not recreated by a payment-time rollback. There is no accepted Decline command and
    /// no chooser delegation for this CR 800.4f outcome.
    pub(in crate::engine) fn refresh_departed_ward_payment(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(false);
        };
        if !matches!(
            &pending.continuation,
            ResolutionContinuation::WardPayment { .. }
        ) {
            return Ok(false);
        }
        let payer = pending.deciding_player;
        if self
            .state
            .player_idx(payer)
            .is_some_and(|index| !self.state.players[index].has_lost)
        {
            return Ok(false);
        }

        let pending = self
            .state
            .pending_resolution
            .take()
            .expect("Ward payment was observed above");
        let completed = self.finish_ward_unpaid(
            pending,
            tricerules_card_model::primitives::CounterPaymentOutcome::ForcedUnpaid,
            std::mem::take(events),
        )?;
        *events = completed.events;
        Ok(true)
    }

    /// Restore a saved Ward offer after its independent observer return. Keep the original parked
    /// stack and mana checkpoint; the shared cost service refreshes only the live payment
    /// projection (card incarnations, life total) and its public prompt.
    pub(in crate::engine) fn refresh_suspended_ward_payment(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(false);
        };
        if !matches!(
            &pending.continuation,
            ResolutionContinuation::WardPayment { .. }
        ) {
            return Ok(false);
        }
        let payer = pending.deciding_player;
        if self
            .state
            .player_idx(payer)
            .is_none_or(|index| self.state.players[index].has_lost)
        {
            return self.refresh_departed_ward_payment(events);
        }

        let mut pending = self
            .state
            .pending_resolution
            .take()
            .expect("Ward payment was observed above");
        let ResolutionContinuation::WardPayment { ward, .. } = &mut pending.continuation else {
            unreachable!("Ward payment was observed above");
        };
        let refresh = self.refresh_resolution_cost(&mut ward.payment, &mut pending.presentation);
        match refresh {
            crate::engine::payment::resolution_cost::CostRefresh::Unaffordable => {
                let completed = self.finish_ward_unpaid(
                    pending,
                    tricerules_card_model::primitives::CounterPaymentOutcome::NotOffered,
                    std::mem::take(events),
                )?;
                *events = completed.events;
            }
            crate::engine::payment::resolution_cost::CostRefresh::Offered => {
                let ResolutionContinuation::WardPayment { ward, .. } = &pending.continuation else {
                    unreachable!("Ward payment was observed above");
                };
                events.push(self.cost_payment_choice_event(
                    pending.deciding_player,
                    pending.resolution_prompt_id.get(),
                    &pending.presentation,
                    &ward.payment,
                ));
                self.state.pending_resolution = Some(pending);
            }
        }
        Ok(true)
    }

    fn finish_ward_unpaid(
        &mut self,
        pending: PendingResolution,
        outcome: tricerules_card_model::primitives::CounterPaymentOutcome,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::WardPayment { stack, ward } = pending.continuation else {
            return Err(EngineError::ProgramInvariant(
                "forced Ward completion lost its payment continuation",
            ));
        };
        let label = stack
            .item
            .ability_text
            .as_deref()
            .unwrap_or("Ward")
            .to_string();
        counter_stack_object_ref(self, ward.target, &label, &mut events)?;
        if outcome == tricerules_card_model::primitives::CounterPaymentOutcome::Declined {
            events.push(ev_log(format!(
                "P{} declines to pay Ward.",
                ward.payment.payer
            )));
        }
        let mut previous_result = stack.previous_result().clone();
        previous_result.set(crate::state::ProgramValue::CounterPaymentOutcome(outcome));
        self.resume_parked_stack_with_completion(stack, previous_result, events)
    }

    /// Complete a Ward offer after the shared cost service accepted the payer's answer.
    pub(super) fn finish_ward_payment(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::WardPayment { ward, .. } = &pending.continuation else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("Ward payment continuation missing"));
        };
        let payment = ward.payment.clone();
        let submission =
            match self.submit_resolution_cost(&payment, &pending.presentation, answer, decision) {
                Ok(submission) => submission,
                Err(error) => {
                    self.state.pending_resolution = Some(pending);
                    return Err(error);
                }
            };
        match submission {
            crate::engine::payment::resolution_cost::CostSubmission::Paid { events, .. } => {
                self.finish_ward_paid(pending, events)
            }
            crate::engine::payment::resolution_cost::CostSubmission::Declined(events) => self
                .finish_ward_unpaid(
                    pending,
                    tricerules_card_model::primitives::CounterPaymentOutcome::Declined,
                    events,
                ),
        }
    }

    /// CR 702.21a: a paid ward cost leaves the triggering object on the stack.
    pub(super) fn finish_ward_paid(
        &mut self,
        pending: PendingResolution,
        events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::WardPayment { stack, .. } = pending.continuation else {
            return Err(EngineError::ProgramInvariant(
                "paid Ward completion lost its payment continuation",
            ));
        };
        let mut previous_result = stack.previous_result().clone();
        previous_result.set(crate::state::ProgramValue::CounterPaymentOutcome(
            tricerules_card_model::primitives::CounterPaymentOutcome::Paid,
        ));
        self.resume_parked_stack_with_completion(stack, previous_result, events)
    }

    pub(super) fn finish_ward_declined(
        &mut self,
        pending: PendingResolution,
        events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        self.finish_ward_unpaid(
            pending,
            tricerules_card_model::primitives::CounterPaymentOutcome::Declined,
            events,
        )
    }
}
