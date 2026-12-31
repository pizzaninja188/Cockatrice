use super::*;
use crate::state::{PendingProgramChoose, PendingProgramChooseStage};

impl GameEngine {
    pub(in crate::engine) fn resolution_payment_choice_event(&self) -> Option<rv1::RuledEvent> {
        if self
            .state
            .pending_spell_cast
            .as_ref()
            .is_some_and(|pending| pending.resolution_time_offer)
        {
            return None;
        }
        if let Some(event) = self.resolution_cast_choice_event() {
            return Some(event);
        }
        if let Some(pending) = self.state.pending_resolution.as_ref() {
            if let ResolutionContinuation::SpecialCast {
                exiled, face_index, ..
            } = &pending.continuation
            {
                let permission_scope = match &pending.continuation {
                    ResolutionContinuation::SpecialCast {
                        permission_scope, ..
                    } => {
                        permission_scope.unwrap_or(ExilePlayPermissionScope::CastFace(*face_index))
                    }
                    _ => unreachable!(),
                };
                let cast_selectable = super::super::legal_actions::legal_zone_cast_actions(
                    self,
                    pending.deciding_player,
                )
                .iter()
                .any(|action| action.object_id == exiled.object_id);
                let land_selectable = permission_scope == ExilePlayPermissionScope::PlayCard
                    && super::super::legal_actions::legal_zone_land_actions(
                        self,
                        pending.deciding_player,
                    )
                    .iter()
                    .any(|action| action.object_id == exiled.object_id);
                let object = self.state.objects.get(&exiled.object_id)?;
                let face = self.registry.get(&object.card_id)?.face(*face_index)?;
                return Some(rv1::RuledEvent {
                    ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                        rv1::ResolutionChoiceRequired {
                            resolution_prompt_id: pending.resolution_prompt_id.get(),
                            candidate_player_ids: Vec::new(),
                            deciding_player_id: pending.deciding_player,
                            source_object_id: pending.presentation.source_object_id,
                            prompt_text: pending.presentation.prompt.clone(),
                            choice_kind: rv1::ChoiceKind::SpecialCast as i32,
                            candidate_object_ids: vec![exiled.object_id],
                            min: 0,
                            max: 1,
                            candidate_card_ids: vec![object.card_id.clone()],
                            candidate_names: vec![face.name.clone()],
                            candidate_selectable: vec![cast_selectable || land_selectable],
                            ..Default::default()
                        },
                    )),
                });
            }
        }

        let pending = self.state.pending_resolution.as_ref()?;
        let payment = pending.continuation.mana_payment()?;
        Some(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: pending.resolution_prompt_id.get(),
                    accepted_permanent_selections: Vec::new(),
                    candidate_token_identities: Vec::new(),
                    candidate_player_ids: Vec::new(),
                    deciding_player_id: pending.deciding_player,
                    source_object_id: pending.presentation.source_object_id,
                    prompt_text: pending.presentation.prompt.clone(),
                    choice_kind: rv1::ChoiceKind::ManaPayment as i32,
                    candidate_object_ids: Vec::new(),
                    candidate_card_ids: Vec::new(),
                    min: 0,
                    max: 0,
                    ordered: false,
                    candidate_names: Vec::new(),
                    candidate_server_card_ids: Vec::new(),
                    candidate_selectable: Vec::new(),
                    unique_names: false,
                    generic_mana_cost: payment.generic_mana_cost,
                    payment_currently_legal: payment.variable_mana_contribution
                        || if payment.mana_cost.pips.is_empty() {
                            self.can_pay_generic_mana(
                                pending.deciding_player,
                                payment.generic_mana_cost,
                            )
                        } else {
                            self.can_pay_resolution_mana(
                                pending.deciding_player,
                                &payment.mana_cost,
                            )
                        },
                    mana_cost: payment.published_mana_cost(),
                    public_reveal: None,
                    candidate_source_zones: Vec::new(),
                    waterbend: payment.waterbend,
                    variable_mana_contribution: payment.variable_mana_contribution,
                    variable_mana_may_decline: payment.variable_mana_may_be_declined(),
                    ..Default::default()
                },
            )),
        })
    }

    pub(super) fn finish_resolution_mana_payment(
        &mut self,
        pending: PendingResolution,
        payment: PendingManaPayment,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
        player: PlayerId,
    ) -> Result<RuledEventBatch, EngineError> {
        let submission = match self.submit_resolution_mana(
            player,
            &payment,
            pending.presentation.source_object_id,
            answer,
            decision,
        ) {
            Ok(submission) => submission,
            Err(error) => {
                self.state.pending_resolution = Some(pending);
                return Err(error);
            }
        };
        let program_choose_payment = matches!(
            &pending.continuation,
            ResolutionContinuation::ProgramChoose {
                choose: PendingProgramChoose {
                    stage: PendingProgramChooseStage::PayingCost { .. },
                    ..
                },
                ..
            }
        );
        let ward_payment = matches!(
            pending.continuation,
            ResolutionContinuation::WardPayment { .. }
        );
        let soft_counter = matches!(
            pending.continuation,
            ResolutionContinuation::ManaPayment { .. }
        );
        let mut events = match submission {
            super::super::payment::resolution_cost::CostSubmission::Paid {
                events,
                chosen_x,
                ..
            } => {
                if ward_payment {
                    return self.finish_ward_paid(pending, events);
                }
                if program_choose_payment {
                    return self.resume_program_choose_payment(pending, true, chosen_x, events);
                }
                let outcome = soft_counter
                    .then_some(tricerules_card_model::primitives::CounterPaymentOutcome::Paid);
                return self.resume_mana_payment_continuation(pending, outcome, events);
            }
            super::super::payment::resolution_cost::CostSubmission::Declined(events) => events,
        };
        if ward_payment {
            return self.finish_ward_declined(pending, events);
        }
        if matches!(
            pending.continuation,
            ResolutionContinuation::AuthoredBranch { .. }
        ) {
            let stack = pending
                .continuation
                .stack()
                .expect("authored branch has a stack continuation");
            let effect_index = stack
                .resume_effect_index()
                .and_then(|next| next.checked_sub(1))
                .ok_or(EngineError::Illegal(
                    "resolution branch continuation missing",
                ))?;
            let mut retry = stack.clone();
            if let ResolutionContinuation::AuthoredBranch { branch, .. } = &pending.continuation {
                if branch.optional {
                    retry
                        .item
                        .resolution_branch_choices
                        .insert(effect_index, None);
                } else {
                    // Cancelling a payment is not permission to omit a mandatory choice.
                    retry.item.resolution_branch_choices.remove(&effect_index);
                }
            }
            retry.set_resume_effect_index(Some(effect_index));
            return self.resume_parked_stack(retry, events);
        }
        if program_choose_payment {
            events.push(ev_log(format!(
                "P{player} declines the program Choose payment."
            )));
            return self.resume_program_choose_payment(pending, false, None, events);
        }
        let stack = pending
            .continuation
            .stack()
            .expect("mana payment has a stack continuation");
        let counter_label = self
            .registry
            .get(&stack.item.card_id)
            .map(|definition| definition.name.clone())
            .unwrap_or_else(|| stack.item.card_id.clone());
        counter_stack_object(self, payment.target_spell_id, &counter_label, &mut events)?;
        let outcome = soft_counter
            .then_some(tricerules_card_model::primitives::CounterPaymentOutcome::Declined);
        self.resume_mana_payment_continuation(pending, outcome, events)
    }

    fn resume_program_choose_payment(
        &mut self,
        pending: PendingResolution,
        paid: bool,
        chosen_x: Option<u32>,
        events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let (mut stack, choose) = match &pending.continuation {
            ResolutionContinuation::ProgramChoose { stack, choose } => {
                (stack.clone(), choose.clone())
            }
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "program Choose payment continuation missing",
                ));
            }
        };
        let branch_id = match choose.stage {
            PendingProgramChooseStage::PayingCost { branch_id, .. } if paid => Some(branch_id),
            PendingProgramChooseStage::PayingCost { .. } if !paid => None,
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("program Choose payment stage changed"));
            }
        };
        // CR 107.3: the amount paid for {X} is X for the rest of this ability.
        if let Some(x) = chosen_x {
            stack.item.chosen_x = x;
        }
        self.enter_program_choose_body(&mut stack, &choose.occurrence, branch_id.as_ref())?;
        self.resume_parked_stack(stack, events)
    }

    /// A departed payer cannot answer or delegate a standalone pay-or-decline choice. Once the
    /// departed player's objects are removed, complete the retained source at the exact parked
    /// cursor with an explicit ForcedUnpaid result. This intentionally does not call the ordinary
    /// decline path, which can rewind mana abilities and attempts to counter the payer's target.
    pub(in crate::engine) fn refresh_departed_standalone_mana_payment(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(());
        };
        let ResolutionContinuation::ManaPayment { stack, .. } = &pending.continuation else {
            return Ok(());
        };
        let payer_departed = self
            .state
            .player_idx(pending.deciding_player)
            .is_none_or(|index| self.state.players[index].has_lost);
        if !payer_departed {
            return Ok(());
        }

        // `detach_departed_outer_resolution` remains authoritative. It clears a pending choice
        // when the resolving object's controller or owner left. The checks here make that
        // retention boundary explicit before completing a still-live parent's parked operation.
        let source_controller_survives = self
            .state
            .player_idx(stack.item.controller)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let source_owner_survives = self.state.objects.get(&stack.item.id).is_none_or(|object| {
            self.state
                .player_idx(object.owner)
                .is_some_and(|index| !self.state.players[index].has_lost)
        });
        if !source_controller_survives || !source_owner_survives {
            return Ok(());
        }

        let pending = self
            .state
            .pending_resolution
            .take()
            .expect("standalone mana-payment continuation was observed");
        let completed = self.resume_mana_payment_continuation(
            pending,
            Some(tricerules_card_model::primitives::CounterPaymentOutcome::ForcedUnpaid),
            std::mem::take(events),
        )?;
        *events = completed.events;
        Ok(())
    }

    /// Shared final tail for accepted and forced mana-payment completion. The caller owns all
    /// decision-specific work; this resumes the exact parked program frame or effect-list cursor.
    fn resume_mana_payment_continuation(
        &mut self,
        pending: PendingResolution,
        counter_payment_outcome: Option<tricerules_card_model::primitives::CounterPaymentOutcome>,
        events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let mut stack = pending
            .continuation
            .stack()
            .expect("mana payment has a stack continuation")
            .clone();
        if stack.program().is_none()
            && matches!(
                pending.continuation,
                ResolutionContinuation::AuthoredBranch { .. }
            )
        {
            // A flat authored branch re-enters the effect that offered the payment.
            stack.set_resume_effect_index(
                stack
                    .resume_effect_index()
                    .and_then(|next| next.checked_sub(1)),
            );
        }
        if let Some(outcome) = counter_payment_outcome {
            let mut completion = stack.previous_result().clone();
            completion.set(crate::state::ProgramValue::CounterPaymentOutcome(outcome));
            stack.record_operation_completion(completion);
        }
        self.resume_parked_stack(stack, events)
    }

    pub(in crate::engine) fn resolution_cost_candidates(
        &self,
        player: PlayerId,
        source_object_id: ObjectId,
        source_zone_change: u64,
        cost: &ResolutionCost,
    ) -> Vec<ObjectId> {
        super::super::payment::components::ObjectPaymentComponent::resolution(
            rv1::CostObjectRef {
                object_id: source_object_id,
                zone_change_generation: source_zone_change,
            },
            cost,
        )
        .map_or_else(Vec::new, |component| component.candidates(self, player))
    }

    /// A costed Program `Choose` branch is selectable exactly when the shared payment service
    /// would offer its cost to the payer now.
    pub(in crate::engine) fn program_choose_cost_is_selectable(
        &self,
        stack: &StackItem,
        payer: PlayerId,
        cost: &ResolutionCost,
    ) -> bool {
        if *cost == ResolutionCost::None {
            return true;
        }
        matches!(
            self.offer_resolution_cost(super::super::payment::resolution_cost::CostOfferRequest {
                payer,
                source: (
                    stack.source_permanent_id.unwrap_or(stack.id),
                    stack.source_zone_change,
                ),
                cost: cost.clone(),
                optional: true,
                mana_target: 0,
                prompt_source: stack.id,
                prompt: String::new(),
            }),
            Ok(super::super::payment::resolution_cost::CostOffer::Prompt { .. })
        )
    }

    fn hand_bottom_commander_choice_event(&self, pending: &PendingResolution) -> rv1::RuledEvent {
        let prompt = format!(
            "P{}: put your commander into the command zone or on the bottom of your library?",
            pending.deciding_player
        );
        let resolution_branches = ["Command zone", "Bottom of library"]
            .into_iter()
            .enumerate()
            .map(|(index, label)| rv1::ResolutionBranchOption {
                branch_index: index as u32,
                label: label.into(),
                selectable: true,
                ..Default::default()
            })
            .collect();
        rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: pending.resolution_prompt_id.get(),
                    deciding_player_id: pending.deciding_player,
                    source_object_id: pending.presentation.source_object_id,
                    prompt_text: prompt,
                    choice_kind: rv1::ChoiceKind::ResolutionBranch as i32,
                    min: 1,
                    max: 1,
                    resolution_branches,
                    ..Default::default()
                },
            )),
        }
    }

    fn hand_bottom_commander_is_current(
        &self,
        owner: PlayerId,
        object_id: ObjectId,
        generation: u64,
    ) -> bool {
        self.state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Hand && object.owner == owner)
            && self.state.player_idx(owner).is_some_and(|index| {
                !self.state.players[index].has_lost
                    && self.state.players[index].hand.contains(&object_id)
                    && self.state.players[index]
                        .declared_commander_object_ids
                        .contains(&object_id)
            })
            && self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0)
                == generation
    }

    fn commit_hand_bottom_payment(
        &mut self,
        payer: PlayerId,
        selected: rv1::CostObjectRef,
        destination: Zone,
    ) -> Result<super::super::payment::transaction::CostPaymentReceipt, EngineError> {
        let plan = self.plan_resolution_hand_bottom_cost(payer, selected, destination)?;
        self.commit_cost_transaction(plan)
    }

    fn hand_bottom_payment_log(payer: PlayerId, destination: Zone) -> rv1::RuledEvent {
        let action = match destination {
            Zone::Library => "putting a card on the bottom of their library",
            Zone::Command => "putting their commander into the command zone",
            _ => unreachable!("hand-bottom payment destination was validated"),
        };
        ev_log(format!("P{payer} pays by {action}."))
    }

    fn finish_program_choose_hand_bottom_payment(
        &mut self,
        pending: PendingResolution,
        mut stack: ParkedStackResolution,
        choose: PendingProgramChoose,
        branch_id: tricerules_card_model::ChoiceId,
        selected: rv1::CostObjectRef,
        destination: Zone,
    ) -> Result<RuledEventBatch, EngineError> {
        let receipt =
            match self.commit_hand_bottom_payment(pending.deciding_player, selected, destination) {
                Ok(receipt) => receipt,
                Err(error) => {
                    self.state.pending_resolution = Some(pending);
                    return Err(error);
                }
            };
        let mut events = receipt.move_events;
        self.fire_resolution_cost_triggers(receipt.trigger_events, receipt.sacrificed, &mut events);
        events.push(Self::hand_bottom_payment_log(
            pending.deciding_player,
            destination,
        ));
        self.enter_program_choose_body(&mut stack, &choose.occurrence, Some(&branch_id))?;
        self.resume_parked_stack(stack, events)
    }

    /// Complete a Program `Choose` branch cost parked on the shared payment service. Mana costs
    /// finish through the staged mana payment instead.
    pub(super) fn finish_program_choose_cost(
        &mut self,
        mut pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let (stack, choose, selected_branch, branch_id, payment) = match &pending.continuation {
            ResolutionContinuation::ProgramChoose { stack, choose } => match &choose.stage {
                PendingProgramChooseStage::PayingCost {
                    selected_branch,
                    branch_id,
                    payment,
                } if payment.mana().is_none() => (
                    stack.clone(),
                    choose.clone(),
                    *selected_branch,
                    branch_id.clone(),
                    payment.clone(),
                ),
                _ => {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal(
                        "program Choose is not awaiting a cost payment",
                    ));
                }
            },
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "program Choose payment continuation missing",
                ));
            }
        };
        if pending.deciding_player != choose.original_chooser {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "program Choose cost payment cannot be delegated",
            ));
        }
        // An accepted decline takes Otherwise without re-deriving the branch: a cost that has
        // become unpayable (for example a returned source) must still be declinable.
        let declining = decision == rv1::ResolutionChoiceDecision::Decline
            || (decision == rv1::ResolutionChoiceDecision::Unspecified
                && answer.chosen_object_ids.is_empty()
                && matches!(
                    payment.stage,
                    crate::state::PendingCostPaymentStage::Objects { .. }
                ));
        if declining {
            let accepted = if matches!(
                payment.cost,
                ResolutionCost::PutHandCardOnLibraryBottom | ResolutionCost::Blight { .. }
            ) {
                self.submit_resolution_cost_selection(
                    &payment,
                    &pending.presentation,
                    answer,
                    decision,
                )
                .map(|selection| selection.is_none())
            } else {
                self.submit_resolution_cost(&payment, &pending.presentation, answer, decision)
                    .map(|submission| {
                        matches!(
                            submission,
                            super::super::payment::resolution_cost::CostSubmission::Declined(_)
                        )
                    })
            };
            match accepted {
                Ok(true) => {
                    let payer = pending.deciding_player;
                    let log = if payment.cost == ResolutionCost::PutHandCardOnLibraryBottom {
                        format!("P{payer} declines the optional hand-card payment.")
                    } else {
                        format!(
                            "P{payer} declines the program Choose {}; Otherwise resolves.",
                            program_choose_cost_noun(&payment.cost).replace('-', " ")
                        )
                    };
                    return self.complete_program_choose_otherwise_from_parts(stack, choose, log);
                }
                Ok(false) => {
                    return Err(EngineError::ProgramInvariant(
                        "a decline answer committed a payment",
                    ));
                }
                Err(error) => {
                    self.state.pending_resolution = Some(pending);
                    return Err(error);
                }
            }
        }
        match self.program_choose_selected_branch(
            &stack,
            &choose.occurrence,
            choose.original_chooser,
            &choose.frozen_game_condition_results,
            selected_branch,
        ) {
            Ok(branch) if branch.branch_id == branch_id && branch.cost == payment.cost => {}
            Ok(_) => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("program Choose branch became stale"));
            }
            Err(error) => {
                self.state.pending_resolution = Some(pending);
                return Err(error);
            }
        }

        if matches!(
            payment.cost,
            ResolutionCost::PutHandCardOnLibraryBottom | ResolutionCost::Blight { .. }
        ) {
            // These consumers finish the commit: a hand-bottom Commander may be redirected to
            // the command zone (CR 903.9), and Blight may park a counter-replacement order.
            let selection = match self.submit_resolution_cost_selection(
                &payment,
                &pending.presentation,
                answer,
                decision,
            ) {
                Ok(selection) => selection,
                Err(error) => {
                    self.state.pending_resolution = Some(pending);
                    return Err(error);
                }
            };
            let Some(selected) = selection.and_then(|selected| selected.first().copied()) else {
                let payer = pending.deciding_player;
                return self.complete_program_choose_otherwise(
                    pending,
                    format!("P{payer} declines the optional hand-card payment."),
                );
            };
            if let ResolutionCost::Blight { count } = payment.cost {
                return self.commit_program_choose_blight(pending, stack, choose, selected, count);
            }
            if self.hand_bottom_commander_is_current(
                pending.deciding_player,
                selected.object_id,
                selected.zone_change_generation,
            ) {
                pending.presentation.choice_kind = rv1::ChoiceKind::ResolutionBranch;
                pending.presentation.candidates = vec![selected.object_id];
                pending.presentation.min = 1;
                pending.presentation.max = 1;
                pending.presentation.prompt = format!(
                    "P{}: put this commander into the command zone or on the bottom of your library?",
                    pending.deciding_player
                );
                let ResolutionContinuation::ProgramChoose { choose, .. } =
                    &mut pending.continuation
                else {
                    unreachable!("validated ProgramChoose continuation")
                };
                choose.stage = PendingProgramChooseStage::ChoosingCommanderDestination {
                    selected_branch,
                    branch_id,
                    object_id: selected.object_id,
                    zone_change_generation: selected.zone_change_generation,
                };
                let event = self.hand_bottom_commander_choice_event(&pending);
                self.state.pending_resolution = Some(pending);
                return Ok(finish_with_events(self, vec![event]));
            }
            return self.finish_program_choose_hand_bottom_payment(
                pending,
                stack,
                choose,
                branch_id,
                selected,
                Zone::Library,
            );
        }

        let submission =
            match self.submit_resolution_cost(&payment, &pending.presentation, answer, decision) {
                Ok(submission) => submission,
                Err(error) => {
                    self.state.pending_resolution = Some(pending);
                    return Err(error);
                }
            };
        match submission {
            super::super::payment::resolution_cost::CostSubmission::Declined(_) => self
                .complete_program_choose_otherwise_from_parts(
                    stack,
                    choose,
                    format!(
                        "P{} declines the program Choose {}; Otherwise resolves.",
                        pending.deciding_player,
                        program_choose_cost_noun(&payment.cost).replace('-', " ")
                    ),
                ),
            super::super::payment::resolution_cost::CostSubmission::Paid {
                events,
                blight_receipts,
                ..
            } => {
                let mut stack = stack;
                stack.item.blight_receipts.extend(blight_receipts);
                self.enter_program_choose_body(&mut stack, &choose.occurrence, Some(&branch_id))?;
                self.resume_parked_stack(stack, events)
            }
        }
    }

    /// Commit a Program `Choose` Blight payment, parking its counter-placement replacement order
    /// when one applies (CR 616.1).
    fn commit_program_choose_blight(
        &mut self,
        pending: PendingResolution,
        stack: ParkedStackResolution,
        choose: PendingProgramChoose,
        selected: rv1::CostObjectRef,
        count: u32,
    ) -> Result<RuledEventBatch, EngineError> {
        let object_id = selected.object_id;
        let zone_change_generation = selected.zone_change_generation;
        let cost = ResolutionCost::Blight { count };
        let source = rv1::CostObjectRef {
            object_id: stack.item.source_permanent_id.unwrap_or(stack.item.id),
            zone_change_generation: stack.item.source_zone_change,
        };
        let result = (|| {
            let plan = self.plan_resolution_object_costs(
                choose.original_chooser,
                source,
                &cost,
                &[selected],
            )?;
            let plan = self.prepare_cost_transaction_commit(plan)?;
            let counter_costs = plan.counter_placement_costs();
            if counter_costs.len() != 1
                || counter_costs[0].object_id != object_id
                || counter_costs[0].generation != zone_change_generation
                || counter_costs[0].kind != tricerules_card_model::CounterKind::MinusOneMinusOne
                || counter_costs[0].count != count
            {
                return Err(EngineError::ProgramInvariant(
                    "Blight payment plan did not retain its exact selected counter debit",
                ));
            }
            let mut placements = Vec::with_capacity(counter_costs.len());
            for debit in counter_costs {
                let mut placement = self
                    .proposed_object_counter_placement(
                        choose.original_chooser,
                        debit.object_id,
                        [(debit.kind, debit.count)],
                        super::super::continuous::CounterPlacementOrigin::Cost,
                    )
                    .ok_or(EngineError::Illegal("Blight cost recipient became stale"))?;
                placement.cost_debit_index = Some(debit.debit_index);
                placements.push(placement);
            }
            let (batch, candidates) = self.prepare_counter_placement_batch(placements)?;
            if let Some(candidates) = candidates {
                let completion = crate::state::CounterPlacementCompletion::ProgramChooseBlight {
                    choose: choose.clone(),
                    object_id,
                    zone_change_generation,
                };
                let mut events = Vec::new();
                self.park_counter_placement_choice(
                    batch,
                    candidates,
                    Some(stack.clone()),
                    completion,
                    &mut events,
                );
                return Ok(finish_with_events(self, events));
            }
            self.finish_program_choose_blight_payment(
                stack.clone(),
                choose.clone(),
                object_id,
                zone_change_generation,
                batch.events,
            )
        })();
        if result.is_err() {
            self.state.pending_resolution = Some(pending);
        }
        result
    }

    pub(in crate::engine) fn finish_program_choose_blight_payment(
        &mut self,
        mut stack: ParkedStackResolution,
        choose: PendingProgramChoose,
        object_id: ObjectId,
        zone_change_generation: u64,
        placements: Vec<super::super::replacement::ProposedCounterPlacement>,
    ) -> Result<RuledEventBatch, EngineError> {
        let (selected_branch, branch_id, count) = match &choose.stage {
            PendingProgramChooseStage::PayingCost {
                selected_branch,
                branch_id,
                payment,
            } if matches!(payment.cost, ResolutionCost::Blight { .. }) => {
                let ResolutionCost::Blight { count } = payment.cost else {
                    unreachable!("guarded Blight payment")
                };
                (*selected_branch, branch_id.clone(), count)
            }
            _ => {
                return Err(EngineError::ProgramInvariant(
                    "counter replacement lost the pending Choose Blight occurrence",
                ));
            }
        };
        let cost = ResolutionCost::Blight { count };
        let branch = self.program_choose_selected_branch(
            &stack,
            &choose.occurrence,
            choose.original_chooser,
            &choose.frozen_game_condition_results,
            selected_branch,
        )?;
        if branch.branch_id != branch_id || branch.cost != cost {
            return Err(EngineError::Illegal("program Choose branch became stale"));
        }
        if self
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0)
            != zone_change_generation
            || !self.can_blight_creature(choose.original_chooser, object_id)
        {
            return Err(EngineError::Illegal("Blight payment choice became stale"));
        }
        let source = rv1::CostObjectRef {
            object_id: stack.item.source_permanent_id.unwrap_or(stack.item.id),
            zone_change_generation: stack.item.source_zone_change,
        };
        let selected = rv1::CostObjectRef {
            object_id,
            zone_change_generation,
        };
        // The serialized replacement continuation never stores the engine-local transaction
        // plan. Rebuild and validate it after replacement order has completed.
        let plan =
            self.plan_resolution_object_costs(choose.original_chooser, source, &cost, &[selected])?;
        let payment = self.commit_cost_transaction_with_counter_placements(plan, placements)?;
        let mut events = payment.move_events;
        self.fire_resolution_cost_triggers(payment.trigger_events, payment.sacrificed, &mut events);
        let name = self.replacement_object_display_name(object_id, None);
        events.push(ev_log(format!(
            "P{} blights {count} using {name}.",
            choose.original_chooser
        )));
        stack.item.blight_receipts.extend(payment.blight_receipts);
        self.enter_program_choose_body(&mut stack, &choose.occurrence, Some(&branch_id))?;
        self.resume_parked_stack(stack, events)
    }

    pub(super) fn finish_program_choose_hand_bottom_commander(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let (stack, choose, selected_branch, branch_id, object_id, generation) =
            match &pending.continuation {
                ResolutionContinuation::ProgramChoose { stack, choose } => match &choose.stage {
                    PendingProgramChooseStage::ChoosingCommanderDestination {
                        selected_branch,
                        branch_id,
                        object_id,
                        zone_change_generation,
                    } => (
                        stack.clone(),
                        choose.clone(),
                        *selected_branch,
                        branch_id.clone(),
                        *object_id,
                        *zone_change_generation,
                    ),
                    _ => {
                        self.state.pending_resolution = Some(pending);
                        return Err(EngineError::Illegal(
                            "program Choose is not awaiting a Commander destination",
                        ));
                    }
                },
                _ => {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal(
                        "program Choose Commander continuation missing",
                    ));
                }
            };
        let correct_shape = decision == rv1::ResolutionChoiceDecision::SelectBranch
            && answer.selected_branch_index <= 1
            && answer.chosen_object_ids.is_empty()
            && answer.chosen_player_ids.is_empty()
            && answer.payment.is_none()
            && answer.restricted_mana.is_empty()
            && answer.cast_spell.is_none()
            && answer.spell_cast_announcement.is_none()
            && answer.chosen_combat_defender.is_none();
        if !correct_shape
            || !self.hand_bottom_commander_is_current(
                pending.deciding_player,
                object_id,
                generation,
            )
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "invalid or stale hand-bottom Commander choice",
            ));
        }
        let branch = match self.program_choose_selected_branch(
            &stack,
            &choose.occurrence,
            choose.original_chooser,
            &choose.frozen_game_condition_results,
            selected_branch,
        ) {
            Ok(branch)
                if branch.branch_id == branch_id
                    && branch.cost == ResolutionCost::PutHandCardOnLibraryBottom =>
            {
                branch
            }
            Ok(_) => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("program Choose branch became stale"));
            }
            Err(error) => {
                self.state.pending_resolution = Some(pending);
                return Err(error);
            }
        };
        let _ = branch;
        self.finish_program_choose_hand_bottom_payment(
            pending,
            stack,
            choose,
            branch_id,
            rv1::CostObjectRef {
                object_id,
                zone_change_generation: generation,
            },
            if answer.selected_branch_index == 0 {
                Zone::Command
            } else {
                Zone::Library
            },
        )
    }

    pub(super) fn select_program_choose(
        &mut self,
        mut pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let invalid_shape = !answer.chosen_object_ids.is_empty()
            || !answer.chosen_player_ids.is_empty()
            || answer.cast_spell.is_some()
            || answer.chosen_combat_defender.is_some()
            || answer.payment.is_some()
            || !answer.restricted_mana.is_empty()
            || answer.spell_cast_announcement.is_some();
        if invalid_shape {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "program Choose selection contains unrelated fields",
            ));
        }
        if matches!(
            pending.continuation,
            ResolutionContinuation::ProgramChoose {
                choose: PendingProgramChoose {
                    stage: PendingProgramChooseStage::ChoosingDelegate { .. },
                    ..
                },
                ..
            }
        ) {
            return self.select_program_choose_delegate(pending, answer, decision);
        }
        if matches!(
            pending.continuation,
            ResolutionContinuation::ProgramChoose {
                choose: PendingProgramChoose {
                    stage: PendingProgramChooseStage::ChoosingCommanderDestination { .. },
                    ..
                },
                ..
            }
        ) {
            return self.finish_program_choose_hand_bottom_commander(pending, answer, decision);
        }
        let (stack, choose_state) = match &pending.continuation {
            ResolutionContinuation::ProgramChoose { stack, choose }
                if matches!(choose.stage, PendingProgramChooseStage::Selecting) =>
            {
                (stack.clone(), choose.clone())
            }
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("program Choose continuation missing"));
            }
        };
        if decision == rv1::ResolutionChoiceDecision::Decline {
            if !choose_state.optional {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("program Choose is not optional"));
            }
            let mut stack = stack;
            self.enter_program_choose_body(&mut stack, &choose_state.occurrence, None)?;
            return self.resume_parked_stack(
                stack.clone(),
                vec![ev_log(format!(
                    "P{} declines the optional resolution choice.",
                    pending.deciding_player
                ))],
            );
        }
        if decision != rv1::ResolutionChoiceDecision::SelectBranch {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "program Choose requires a branch selection or decline",
            ));
        }
        let branch_index = answer.selected_branch_index as usize;
        let branch = match self.program_choose_selected_branch(
            &stack,
            &choose_state.occurrence,
            choose_state.original_chooser,
            &choose_state.frozen_game_condition_results,
            branch_index,
        ) {
            Ok(branch) => branch,
            Err(error) => {
                self.state.pending_resolution = Some(pending);
                return Err(error);
            }
        };
        let label = branch.fallback_label();
        let mut events = vec![ev_log(format!(
            "P{} chooses: {label}.",
            pending.deciding_player
        ))];
        match branch.cost {
            ResolutionCost::None => {
                let mut stack = stack;
                self.enter_program_choose_body(
                    &mut stack,
                    &choose_state.occurrence,
                    Some(&branch.branch_id),
                )?;
                self.resume_parked_stack(stack.clone(), events)
            }
            cost => {
                // A mana payment stays with the current chooser; every object or life cost is
                // paid by the original chooser and cannot be delegated.
                let mana = matches!(cost, ResolutionCost::Mana(_) | ResolutionCost::Waterbend(_));
                let payer = if mana {
                    pending.deciding_player
                } else {
                    choose_state.original_chooser
                };
                // Blight has no decline once its branch is chosen.
                let optional =
                    !matches!(cost, ResolutionCost::Blight { .. }) && choose_state.optional;
                let prompt = match program_choose_cost_prompt(&cost, choose_state.optional) {
                    Some(prompt) => prompt,
                    None => {
                        self.state.pending_resolution = Some(pending);
                        return Err(EngineError::ProgramInvariant(
                            "compiled program Choose has an unsupported resolution cost",
                        ));
                    }
                };
                let offer = match self.offer_resolution_cost(
                    super::super::payment::resolution_cost::CostOfferRequest {
                        payer,
                        source: (
                            stack.item.source_permanent_id.unwrap_or(stack.item.id),
                            stack.item.source_zone_change,
                        ),
                        cost: cost.clone(),
                        optional,
                        mana_target: 0,
                        prompt_source: pending.presentation.source_object_id,
                        prompt,
                    },
                ) {
                    Ok(offer) => offer,
                    Err(error) => {
                        self.state.pending_resolution = Some(pending);
                        return Err(error);
                    }
                };
                let (payment, mut presentation) = match offer {
                    super::super::payment::resolution_cost::CostOffer::Prompt {
                        payment,
                        presentation,
                    } => (payment, presentation),
                    super::super::payment::resolution_cost::CostOffer::Unaffordable => {
                        if let Some(message) = program_choose_unpayable_selection_error(&cost) {
                            self.state.pending_resolution = Some(pending);
                            return Err(EngineError::Illegal(message));
                        }
                        let mut otherwise = self.complete_program_choose_otherwise_from_parts(
                            stack,
                            choose_state,
                            program_choose_unaffordable_log(&cost),
                        )?;
                        events.extend(otherwise.events);
                        otherwise.events = events;
                        return Ok(otherwise);
                    }
                };
                if cost == ResolutionCost::PutHandCardOnLibraryBottom {
                    presentation.min = 0;
                }
                pending.deciding_player = payer;
                pending.presentation = presentation;
                events.push(self.cost_payment_choice_event(
                    payer,
                    pending.resolution_prompt_id.get(),
                    &pending.presentation,
                    &payment,
                ));
                let ResolutionContinuation::ProgramChoose { choose, .. } =
                    &mut pending.continuation
                else {
                    unreachable!("validated program Choose continuation")
                };
                choose.stage = PendingProgramChooseStage::PayingCost {
                    selected_branch: branch_index,
                    branch_id: branch.branch_id,
                    payment,
                };
                self.state.pending_resolution = Some(pending);
                Ok(finish_with_events(self, events))
            }
        }
    }

    fn select_program_choose_delegate(
        &mut self,
        mut pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        if decision != rv1::ResolutionChoiceDecision::SelectBranch {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "a departed chooser's replacement must be selected",
            ));
        }
        let (controller, original_chooser, candidates) = match &pending.continuation {
            ResolutionContinuation::ProgramChoose {
                stack,
                choose:
                    PendingProgramChoose {
                        original_chooser,
                        stage: PendingProgramChooseStage::ChoosingDelegate { candidates },
                        ..
                    },
            } => (stack.item.controller, *original_chooser, candidates.clone()),
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "program Choose delegate continuation missing",
                ));
            }
        };
        let Some(delegate) = resolution::resolution_choice_delegate_at_index(
            &self.state,
            controller,
            original_chooser,
            &candidates,
            answer.selected_branch_index,
        ) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "that replacement chooser is no longer available",
            ));
        };
        let ResolutionContinuation::ProgramChoose { choose, .. } = &mut pending.continuation else {
            unreachable!("validated program Choose delegate continuation")
        };
        choose.stage = PendingProgramChooseStage::Selecting;
        choose.delegate_selected = true;
        pending.deciding_player = delegate;
        pending.presentation.choice_kind = rv1::ChoiceKind::ResolutionBranch;
        pending.presentation.min = u32::from(!choose.optional);
        pending.presentation.max = 1;
        pending.presentation.prompt = if choose.optional {
            "Choose a resolution option, or decline.".into()
        } else {
            "Choose a resolution option.".into()
        };
        let mut events = vec![ev_log(format!(
            "P{controller} chooses P{delegate} to make P{original_chooser}'s resolution choice."
        ))];
        if !self.program_choose_choice_has_selectable_option(&pending) {
            let stack = pending
                .continuation
                .stack()
                .cloned()
                .ok_or(EngineError::Illegal(
                    "program Choose stack continuation missing",
                ))?;
            let choose = match &pending.continuation {
                ResolutionContinuation::ProgramChoose { choose, .. } => choose.clone(),
                _ => unreachable!(),
            };
            let mut stack = stack;
            self.enter_program_choose_body(&mut stack, &choose.occurrence, None)?;
            return self.resume_parked_stack(stack.clone(), {
                events.push(ev_log(
                    "No cost-free resolution option remains for the departed chooser.".into(),
                ));
                events
            });
        }
        self.state.pending_resolution = Some(pending);
        events.push(
            self.program_choose_choice_event()
                .expect("delegated program Choose remains parked"),
        );
        Ok(finish_with_events(self, events))
    }

    fn program_choose_choice_has_selectable_option(&mut self, pending: &PendingResolution) -> bool {
        self.state.pending_resolution = Some(pending.clone());
        let has_selectable = self
            .program_choose_choice_event()
            .and_then(|event| match event.ev {
                Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice)) => Some(
                    choice
                        .resolution_branches
                        .iter()
                        .any(|branch| branch.selectable),
                ),
                _ => None,
            })
            .unwrap_or(false);
        self.state.pending_resolution = None;
        has_selectable
    }

    pub(super) fn select_resolution_branch(
        &mut self,
        mut pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        if !answer.chosen_object_ids.is_empty() || !answer.chosen_player_ids.is_empty() {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "resolution branch selection cannot include object or player ids",
            ));
        }
        if matches!(
            pending.continuation,
            ResolutionContinuation::AuthoredBranch {
                branch: PendingResolutionBranch {
                    stage: PendingResolutionBranchStage::ChoosingDelegate { .. },
                    ..
                },
                ..
            }
        ) {
            return self.select_resolution_branch_delegate(pending, answer, decision);
        }
        let (stack, branch_state) = match &pending.continuation {
            ResolutionContinuation::AuthoredBranch { stack, branch }
                if matches!(branch.stage, PendingResolutionBranchStage::Selecting) =>
            {
                (stack.clone(), branch.clone())
            }
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "resolution branch continuation missing",
                ));
            }
        };
        let effect_index = stack
            .resume_effect_index()
            .and_then(|next| next.checked_sub(1))
            .ok_or(EngineError::Illegal(
                "resolution branch effect index missing",
            ))?;

        if decision == rv1::ResolutionChoiceDecision::Decline {
            if !branch_state.optional {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("resolution branch is not optional"));
            }
            let mut stack = stack;
            stack
                .item
                .resolution_branch_choices
                .insert(effect_index, None);
            return {
                stack.set_resume_effect_index(Some(effect_index));
                self.resume_parked_stack(
                    stack,
                    vec![ev_log(format!(
                        "P{} declines the optional resolution choice.",
                        pending.deciding_player
                    ))],
                )
            };
        }
        if decision != rv1::ResolutionChoiceDecision::SelectBranch {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "resolution branch requires a branch selection or decline",
            ));
        }
        let branch_index = answer.selected_branch_index as usize;
        let Some(branch) = branch_state.branches.get(branch_index).cloned() else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("bad resolution branch index"));
        };
        if !resolution::resolution_branch_is_selectable(
            self,
            &stack.item,
            stack.previous_result(),
            pending.deciding_player,
            branch_state.original_chooser,
            &branch,
            true,
        ) {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "that resolution branch is no longer legal",
            ));
        }
        pending
            .continuation
            .stack_mut()
            .expect("authored branch has a stack continuation")
            .item
            .resolution_branch_choices
            .insert(effect_index, Some(branch_index));
        let mut ev = vec![ev_log(format!(
            "P{} chooses: {}.",
            pending.deciding_player,
            branch.fallback_label()
        ))];
        match branch.cost {
            ResolutionCost::None => {
                let stack = pending
                    .continuation
                    .stack()
                    .expect("authored branch has a stack continuation")
                    .clone();
                return {
                    let mut stack = stack;
                    {
                        stack.set_resume_effect_index(Some(effect_index));
                        self.resume_parked_stack(stack, ev)
                    }
                };
            }
            ResolutionCost::PutHandCardOnLibraryBottom => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::ProgramInvariant(
                    "hand-bottom costs require a typed Program Choose branch",
                ));
            }
            ResolutionCost::ExileGraveyardCards { .. } | ResolutionCost::CollectEvidence { .. } => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::ProgramInvariant(
                    "graveyard-exile costs require a typed Program Choose branch",
                ));
            }
            ResolutionCost::DiscardCard { .. } => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::ProgramInvariant(
                    "DiscardCard costs require an authored Program Choose branch",
                ));
            }
            ResolutionCost::PayLife { .. } => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::ProgramInvariant(
                    "flat authored branches do not offer life payments",
                ));
            }
            cost => {
                let optional = branch_state.optional;
                let decline = if optional { ", or decline" } else { "" };
                let prompt = match &cost {
                    ResolutionCost::Mana(mana_cost) | ResolutionCost::Waterbend(mana_cost) => {
                        format!("Pay {mana_cost}?")
                    }
                    ResolutionCost::Blight { count } => {
                        format!("Blight {count}: choose one creature you control{decline}.")
                    }
                    ResolutionCost::TapPermanents { count, .. } => {
                        let plural = if *count == 1 { "" } else { "s" };
                        format!("Choose {count} untapped permanent{plural} to tap{decline}.")
                    }
                    _ => "Choose a permanent to sacrifice, or decline.".into(),
                };
                let offer = match self.offer_resolution_cost(
                    super::super::payment::resolution_cost::CostOfferRequest {
                        payer: pending.deciding_player,
                        source: (
                            stack.item.source_permanent_id.unwrap_or(stack.item.id),
                            stack.item.source_zone_change,
                        ),
                        cost,
                        optional,
                        mana_target: 0,
                        prompt_source: pending.presentation.source_object_id,
                        prompt,
                    },
                ) {
                    Ok(offer) => offer,
                    Err(error) => {
                        self.state.pending_resolution = Some(pending);
                        return Err(error);
                    }
                };
                let super::super::payment::resolution_cost::CostOffer::Prompt {
                    payment,
                    presentation,
                } = offer
                else {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal(
                        "that resolution branch no longer has a legal payment",
                    ));
                };
                pending.presentation = presentation;
                ev.push(self.cost_payment_choice_event(
                    pending.deciding_player,
                    pending.resolution_prompt_id.get(),
                    &pending.presentation,
                    &payment,
                ));
                let ResolutionContinuation::AuthoredBranch { branch, .. } =
                    &mut pending.continuation
                else {
                    unreachable!("validated authored branch continuation")
                };
                branch.stage = PendingResolutionBranchStage::Paying {
                    selected_branch: branch_index,
                    payment,
                };
                self.state.pending_resolution = Some(pending);
            }
        }
        Ok(finish_with_events(self, ev))
    }

    fn select_resolution_branch_delegate(
        &mut self,
        mut pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        if decision != rv1::ResolutionChoiceDecision::SelectBranch {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "a departed chooser's replacement must be selected",
            ));
        }
        let (controller, original_chooser, candidates) = match &pending.continuation {
            ResolutionContinuation::AuthoredBranch {
                stack,
                branch:
                    PendingResolutionBranch {
                        original_chooser,
                        stage: PendingResolutionBranchStage::ChoosingDelegate { candidates },
                        ..
                    },
            } => (stack.item.controller, *original_chooser, candidates.clone()),
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "resolution branch delegate continuation missing",
                ));
            }
        };
        let delegate = candidates
            .get(answer.selected_branch_index as usize)
            .copied()
            .flatten();
        let eligible = resolution::resolution_choice_delegate_candidates(
            &self.state,
            controller,
            original_chooser,
        );
        let Some(delegate) = delegate.filter(|delegate| eligible.contains(delegate)) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "that replacement chooser is no longer available",
            ));
        };
        let Some(index) = self.state.player_idx(delegate) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "that replacement chooser is no longer available",
            ));
        };
        if self.state.players[index].has_lost {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "that replacement chooser is no longer available",
            ));
        }
        let ResolutionContinuation::AuthoredBranch { branch, .. } = &mut pending.continuation
        else {
            unreachable!("validated authored branch continuation")
        };
        branch.stage = PendingResolutionBranchStage::Selecting;
        pending.deciding_player = delegate;
        pending.presentation.min = u32::from(!branch.optional);
        pending.presentation.max = 1;
        pending.presentation.prompt = if branch.optional {
            "Choose a resolution option, or decline.".into()
        } else {
            "Choose a resolution option.".into()
        };
        self.state.pending_resolution = Some(pending);
        let assigned_log = ev_log(format!(
            "P{controller} chooses P{delegate} to make P{original_chooser}'s resolution choice."
        ));
        if !resolution::authored_resolution_branch_has_selectable_option(self) {
            let pending = self
                .state
                .pending_resolution
                .take()
                .expect("delegated branch choice remains parked");
            let mut completed = self.complete_authored_branch_without_selection(
                pending,
                "No cost-free resolution branch remains for the departed chooser.".into(),
            )?;
            completed.events.insert(0, assigned_log);
            return Ok(completed);
        }
        let event = resolution::authored_resolution_branch_choice_event(self)
            .expect("delegated branch choice remains parked");
        Ok(finish_with_events(self, vec![assigned_log, event]))
    }

    fn complete_authored_branch_without_selection(
        &mut self,
        pending: PendingResolution,
        log: String,
    ) -> Result<RuledEventBatch, EngineError> {
        let stack = pending
            .continuation
            .stack()
            .cloned()
            .ok_or(EngineError::Illegal(
                "resolution branch stack continuation missing",
            ))?;
        let effect_index = stack
            .resume_effect_index()
            .and_then(|next| next.checked_sub(1))
            .ok_or(EngineError::Illegal(
                "resolution branch effect index missing",
            ))?;
        let mut stack = stack;
        stack
            .item
            .resolution_branch_choices
            .insert(effect_index, None);
        {
            stack.set_resume_effect_index(Some(effect_index));
            self.resume_parked_stack(stack, vec![ev_log(log)])
        }
    }

    fn complete_program_choose_otherwise(
        &mut self,
        pending: PendingResolution,
        log: String,
    ) -> Result<RuledEventBatch, EngineError> {
        let (stack, choose) = match &pending.continuation {
            ResolutionContinuation::ProgramChoose { stack, choose } => {
                (stack.clone(), choose.clone())
            }
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "program Choose stack continuation missing",
                ));
            }
        };
        self.complete_program_choose_otherwise_from_parts(stack, choose, log)
    }

    pub(in crate::engine) fn complete_program_choose_otherwise_from_parts(
        &mut self,
        mut stack: ParkedStackResolution,
        choose: PendingProgramChoose,
        log: String,
    ) -> Result<RuledEventBatch, EngineError> {
        self.enter_program_choose_body(&mut stack, &choose.occurrence, None)?;
        self.resume_parked_stack(stack, vec![ev_log(log)])
    }

    /// Reconcile a program Choose occurrence when its chooser, selected delegate, or source
    /// controller leaves. The parked program frame remains authoritative: costed branches cannot
    /// be transferred, optional departed payers take Otherwise, and a noncost choice receives a
    /// fresh selector prompt before a live delegate sees the original menu.
    pub(in crate::engine) fn refresh_program_choose_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(mut pending) = self.state.pending_resolution.take() else {
            return Ok(());
        };
        if let ResolutionContinuation::CounterReplacement {
            stack: Some(stack),
            completion:
                crate::state::CounterPlacementCompletion::ProgramChooseBlight {
                    choose,
                    object_id,
                    zone_change_generation,
                },
        } = &pending.continuation
        {
            let stack = stack.clone();
            let choose = choose.clone();
            let payer_live = self
                .state
                .player_idx(choose.original_chooser)
                .is_some_and(|index| !self.state.players[index].has_lost);
            let replacement_chooser_live = self
                .state
                .player_idx(pending.deciding_player)
                .is_some_and(|index| !self.state.players[index].has_lost);
            let selected_creature_current = self
                .state
                .zone_change_generation
                .get(object_id)
                .copied()
                .unwrap_or(0)
                == *zone_change_generation
                && self.can_blight_creature(choose.original_chooser, *object_id);
            if payer_live && replacement_chooser_live && selected_creature_current {
                self.state.pending_resolution = Some(pending);
                return Ok(());
            }
            if matches!(
                self.state.pending_replacement_event,
                Some(super::super::replacement::PendingReplacementEvent::Counters(_))
            ) {
                self.state.pending_replacement_event = None;
            }
            let log = if !payer_live {
                "The departed payer cannot complete the program Choose Blight payment; Otherwise resolves."
            } else if !selected_creature_current {
                "The selected creature cannot receive the program Choose Blight payment; Otherwise resolves."
            } else {
                "The replacement chooser departed before the program Choose Blight payment; Otherwise resolves."
            };
            let completed =
                self.complete_program_choose_otherwise_from_parts(stack, choose, log.into())?;
            events.extend(completed.events);
            return Ok(());
        }
        let (stack, choose) = match &pending.continuation {
            ResolutionContinuation::ProgramChoose { stack, choose } => {
                (stack.clone(), choose.clone())
            }
            _ => {
                self.state.pending_resolution = Some(pending);
                return Ok(());
            }
        };
        let controller = stack.item.controller;
        let original_chooser_live = self
            .state
            .player_idx(choose.original_chooser)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let current_chooser_live = self
            .state
            .player_idx(pending.deciding_player)
            .is_some_and(|index| !self.state.players[index].has_lost);
        if choose.departure_policy
            == tricerules_card_model::primitives::ChooseDeparturePolicy::OptionalCostFallsThrough
            && !original_chooser_live
        {
            let completed = self.complete_program_choose_otherwise(
                pending,
                "The departed chooser's optional cost is unpaid; Otherwise resolves.".into(),
            )?;
            events.extend(completed.events);
            return Ok(());
        }
        let delegate_prompt = matches!(
            choose.stage,
            PendingProgramChooseStage::ChoosingDelegate { .. }
        );
        let payment_prompt = matches!(
            choose.stage,
            PendingProgramChooseStage::PayingCost { .. }
                | PendingProgramChooseStage::ChoosingCommanderDestination { .. }
        );

        if let PendingProgramChooseStage::PayingCost {
            selected_branch,
            branch_id,
            payment,
        } = &choose.stage
        {
            if payment.mana().is_none()
                && payment.cost != ResolutionCost::PutHandCardOnLibraryBottom
            {
                return self.refresh_program_choose_cost(
                    pending,
                    stack,
                    choose.clone(),
                    *selected_branch,
                    branch_id.clone(),
                    (**payment).clone(),
                    original_chooser_live,
                    current_chooser_live,
                    events,
                );
            }
        }

        if payment_prompt && original_chooser_live && current_chooser_live {
            self.state.pending_resolution = Some(pending);
            return Ok(());
        }
        if payment_prompt {
            let log = if payment_prompt {
                "The departed payer cannot complete the program Choose payment; Otherwise resolves."
            } else {
                "The departed chooser cannot complete the program Choose payment; Otherwise resolves."
            };
            let completed = self.complete_program_choose_otherwise(pending, log.into())?;
            events.extend(completed.events);
            return Ok(());
        }

        if !delegate_prompt && original_chooser_live && current_chooser_live {
            self.state.pending_resolution = Some(pending);
            return Ok(());
        }
        if !delegate_prompt && choose.delegate_selected && current_chooser_live {
            // The chosen live delegate is still entitled to answer the original menu once.
            self.state.pending_resolution = Some(pending);
            return Ok(());
        }

        let selector = resolution::resolution_choice_selector(&self.state, controller);
        let eligible = resolution::resolution_choice_delegate_candidates(
            &self.state,
            controller,
            choose.original_chooser,
        );
        if eligible.is_empty() {
            let completed = self.complete_program_choose_otherwise(
                pending,
                "No live player can make the departed chooser's resolution choice.".into(),
            )?;
            events.extend(completed.events);
            return Ok(());
        }

        // Regenerate the Selecting view without losing candidate indices. If no cost-free branch
        // remains after the chooser departed, the selected alternative is the only legal route.
        // Probe the original menu on a temporary pending value. The live continuation may be
        // an unchanged delegate prompt; mutating it to Selecting before the no-op check would
        // silently lose that stage and make the next answer validate as a branch selection.
        let mut probe = pending.clone();
        let ResolutionContinuation::ProgramChoose {
            choose: probe_choose,
            ..
        } = &mut probe.continuation
        else {
            unreachable!("validated program Choose continuation")
        };
        probe_choose.stage = PendingProgramChooseStage::Selecting;
        probe_choose.delegate_selected = false;
        if !self.program_choose_choice_has_selectable_option(&probe) {
            let completed = self.complete_program_choose_otherwise(
                pending,
                "No cost-free resolution option remains for the departed chooser.".into(),
            )?;
            events.extend(completed.events);
            return Ok(());
        }

        if !delegate_prompt && choose.delegate_selected && !current_chooser_live {
            if let [delegate] = eligible.as_slice() {
                let original_chooser = choose.original_chooser;
                let optional = choose.optional;
                pending.deciding_player = *delegate;
                pending.presentation.choice_kind = rv1::ChoiceKind::ResolutionBranch;
                pending.presentation.min = u32::from(!optional);
                pending.presentation.max = 1;
                pending.presentation.prompt = if optional {
                    "Choose a resolution option, or decline.".into()
                } else {
                    "Choose a resolution option.".into()
                };
                pending.resolution_prompt_semantics = None;
                let ResolutionContinuation::ProgramChoose { choose, .. } =
                    &mut pending.continuation
                else {
                    unreachable!("validated ProgramChoose continuation")
                };
                choose.stage = PendingProgramChooseStage::Selecting;
                choose.delegate_selected = true;
                self.state.pending_resolution = Some(pending);
                events.push(ev_log(format!(
                    "P{controller} assigns P{delegate} to make P{}'s resolution choice.",
                    original_chooser
                )));
                events.push(
                    self.program_choose_choice_event()
                        .expect("reassigned ProgramChoose remains parked"),
                );
                return Ok(());
            }
        }

        let Some(selector) = selector else {
            self.state.pending_resolution = Some(pending);
            return Ok(());
        };
        let previous_candidate_slots = match &choose.stage {
            PendingProgramChooseStage::ChoosingDelegate { candidates } => candidates.clone(),
            _ => Vec::new(),
        };
        let candidate_slots = resolution::reconcile_resolution_choice_delegate_slots(
            &previous_candidate_slots,
            &eligible,
        );

        let same_prompt = delegate_prompt
            && current_chooser_live
            && pending.deciding_player == selector
            && matches!(
                &choose.stage,
                PendingProgramChooseStage::ChoosingDelegate { candidates }
                    if *candidates == candidate_slots
            );
        if same_prompt {
            self.state.pending_resolution = Some(pending);
            return Ok(());
        }

        pending.deciding_player = selector;
        pending.presentation.choice_kind = rv1::ChoiceKind::ResolutionBranch;
        pending.presentation.min = 1;
        pending.presentation.max = 1;
        pending.presentation.prompt = format!(
            "P{selector}: choose a player to make P{}'s resolution choice.",
            choose.original_chooser
        );
        pending.resolution_prompt_semantics = None;
        let ResolutionContinuation::ProgramChoose { choose, .. } = &mut pending.continuation else {
            unreachable!("validated program Choose continuation")
        };
        choose.stage = PendingProgramChooseStage::ChoosingDelegate {
            candidates: candidate_slots,
        };
        self.state.pending_resolution = Some(pending);
        events.push(ev_log(format!(
            "P{selector} must choose a replacement for the departed resolution chooser."
        )));
        events.push(
            self.program_choose_choice_event()
                .expect("program Choose delegate prompt remains parked"),
        );
        Ok(())
    }

    /// Reconcile a parked Program `Choose` object cost after a departure or observer return.
    /// Departure policy stays with this consumer; candidates and the prompt come from the
    /// shared payment service.
    #[allow(clippy::too_many_arguments)]
    fn refresh_program_choose_cost(
        &mut self,
        mut pending: PendingResolution,
        stack: ParkedStackResolution,
        choose: PendingProgramChoose,
        selected_branch: usize,
        branch_id: tricerules_card_model::ChoiceId,
        mut payment: crate::state::PendingCostPayment,
        original_chooser_live: bool,
        current_chooser_live: bool,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let controller = stack.item.controller;
        let controller_only = matches!(
            payment.cost,
            ResolutionCost::ExileGraveyardCards { .. }
                | ResolutionCost::CollectEvidence { .. }
                | ResolutionCost::DiscardCard { .. }
                | ResolutionCost::TapPermanents { .. }
                | ResolutionCost::SacrificePermanent { .. }
        );
        if controller_only && choose.original_chooser == controller && !original_chooser_live {
            // This controller-only payment has no delegate. Once the controlling player leaves,
            // the parked resolution ends under CR 800.4a; it does not take Otherwise or the
            // parent program tail.
            return Ok(());
        }
        let noun = program_choose_cost_noun(&payment.cost);
        if !original_chooser_live || !current_chooser_live {
            let completed = self.complete_program_choose_otherwise(
                pending,
                format!(
                    "The departed payer cannot complete the program Choose {noun} payment; Otherwise resolves."
                ),
            )?;
            events.extend(completed.events);
            return Ok(());
        }
        if pending.deciding_player != choose.original_chooser {
            let completed = self.complete_program_choose_otherwise(
                pending,
                format!(
                    "The program Choose {noun} payment cannot be delegated; Otherwise resolves."
                ),
            )?;
            events.extend(completed.events);
            return Ok(());
        }
        match self.program_choose_branch_at_occurrence(&stack, &choose.occurrence, selected_branch)
        {
            Ok(branch) if branch.branch_id == branch_id && branch.cost == payment.cost => {}
            Ok(_) => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::ProgramInvariant(
                    "parked Program Choose cost branch changed identity",
                ));
            }
            Err(error) => {
                self.state.pending_resolution = Some(pending);
                return Err(error);
            }
        }
        let previous = payment.clone();
        let mut presentation = pending.presentation.clone();
        match self.refresh_resolution_cost(&mut payment, &mut presentation) {
            super::super::payment::resolution_cost::CostRefresh::Unaffordable => {
                let completed = self.complete_program_choose_otherwise_from_parts(
                    stack,
                    choose,
                    program_choose_unaffordable_log(&payment.cost),
                )?;
                events.extend(completed.events);
                Ok(())
            }
            super::super::payment::resolution_cost::CostRefresh::Offered => {
                let changed = format!("{:?}", previous.stage) != format!("{:?}", payment.stage);
                let prompt_was_reset = pending.resolution_prompt_id.get() == 0;
                if changed {
                    pending.presentation.candidates = presentation.candidates;
                    pending.presentation.min = presentation.min;
                    pending.presentation.max = presentation.max;
                    pending.resolution_prompt_semantics = None;
                    let ResolutionContinuation::ProgramChoose { choose, .. } =
                        &mut pending.continuation
                    else {
                        unreachable!("validated ProgramChoose continuation")
                    };
                    choose.stage = PendingProgramChooseStage::PayingCost {
                        selected_branch,
                        branch_id,
                        payment: Box::new(payment.clone()),
                    };
                }
                if changed || prompt_was_reset {
                    events.push(self.cost_payment_choice_event(
                        pending.deciding_player,
                        pending.resolution_prompt_id.get(),
                        &pending.presentation,
                        &payment,
                    ));
                }
                self.state.pending_resolution = Some(pending);
                Ok(())
            }
        }
    }

    /// Reassign an authored branch choice when its current decider leaves. CR 800.4g directs the
    /// object controller to select another player; the candidate vector preserves old indices so
    /// a stale answer cannot silently select a different delegate.
    pub(in crate::engine) fn refresh_authored_branch_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(mut pending) = self.state.pending_resolution.take() else {
            return Ok(());
        };
        let (stack, branch) = match &pending.continuation {
            ResolutionContinuation::AuthoredBranch { stack, branch } => {
                (stack.clone(), branch.clone())
            }
            _ => {
                self.state.pending_resolution = Some(pending);
                return Ok(());
            }
        };
        let controller = stack.item.controller;
        let controller_live = self
            .state
            .player_idx(controller)
            .is_some_and(|index| !self.state.players[index].has_lost);
        if !controller_live {
            // A departed object controller's outer resolution has already been detached by
            // `detach_departed_outer_resolution`; retain any state that was not detached.
            self.state.pending_resolution = Some(pending);
            return Ok(());
        }
        let chooser_live = self
            .state
            .player_idx(pending.deciding_player)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let original_chooser_live = self
            .state
            .player_idx(branch.original_chooser)
            .is_some_and(|index| !self.state.players[index].has_lost);
        let is_delegate_prompt = matches!(
            branch.stage,
            PendingResolutionBranchStage::ChoosingDelegate { .. }
        );
        let is_payment_prompt = matches!(branch.stage, PendingResolutionBranchStage::Paying { .. });
        if is_payment_prompt {
            if chooser_live && original_chooser_live {
                self.state.pending_resolution = Some(pending);
                return Ok(());
            }
            let completed = self.complete_authored_branch_without_selection(
                pending,
                "The departed chooser cannot complete the selected branch payment.".into(),
            )?;
            events.extend(completed.events);
            return Ok(());
        }
        if !is_delegate_prompt && chooser_live && original_chooser_live {
            self.state.pending_resolution = Some(pending);
            return Ok(());
        }

        let eligible = resolution::resolution_choice_delegate_candidates(
            &self.state,
            controller,
            branch.original_chooser,
        );
        if !original_chooser_live {
            let has_selectable_option = eligible.iter().any(|delegate| {
                branch.branches.iter().any(|option| {
                    resolution::resolution_branch_is_selectable(
                        self,
                        &stack.item,
                        stack.previous_result(),
                        *delegate,
                        branch.original_chooser,
                        option,
                        true,
                    )
                })
            });
            if !has_selectable_option {
                let completed = self.complete_authored_branch_without_selection(
                    pending,
                    "No cost-free resolution branch remains for the departed chooser.".into(),
                )?;
                events.extend(completed.events);
                return Ok(());
            }
        }
        let mut candidate_slots = match branch.stage {
            PendingResolutionBranchStage::ChoosingDelegate { candidates } => candidates,
            _ => Vec::new(),
        };
        for slot in &mut candidate_slots {
            if slot.is_some_and(|candidate| !eligible.contains(&candidate)) {
                *slot = None;
            }
        }
        for candidate in eligible.iter().copied() {
            if !candidate_slots.contains(&Some(candidate)) {
                candidate_slots.push(Some(candidate));
            }
        }

        match eligible.as_slice() {
            [] => {
                let completed = self.complete_authored_branch_without_selection(
                    pending,
                    "No other player can make the departed player's resolution choice.".into(),
                )?;
                events.extend(completed.events);
                Ok(())
            }
            [_] if is_delegate_prompt => {
                // Keep the controller's choice parked when a candidate disappears mid-prompt.
                // The surviving option stays at its original index; stale clients cannot turn a
                // removed index into a different player's selection.
                pending.deciding_player = controller;
                pending.presentation.min = 1;
                pending.presentation.max = 1;
                pending.presentation.prompt = format!(
                    "P{controller}: choose a player to make P{}'s resolution choice.",
                    branch.original_chooser
                );
                let ResolutionContinuation::AuthoredBranch { branch, .. } =
                    &mut pending.continuation
                else {
                    unreachable!("validated authored branch continuation")
                };
                branch.stage = PendingResolutionBranchStage::ChoosingDelegate {
                    candidates: candidate_slots,
                };
                self.state.pending_resolution = Some(pending);
                events.push(ev_log(format!(
                    "P{controller}'s replacement chooser options have changed."
                )));
                events.push(
                    resolution::authored_resolution_branch_choice_event(self)
                        .expect("replacement chooser selection remains parked"),
                );
                Ok(())
            }
            [delegate] => {
                pending.deciding_player = *delegate;
                pending.presentation.min = u32::from(!branch.optional);
                pending.presentation.max = 1;
                pending.presentation.prompt = if branch.optional {
                    "Choose a resolution option, or decline.".into()
                } else {
                    "Choose a resolution option.".into()
                };
                let ResolutionContinuation::AuthoredBranch { branch, .. } =
                    &mut pending.continuation
                else {
                    unreachable!("validated authored branch continuation")
                };
                branch.stage = PendingResolutionBranchStage::Selecting;
                self.state.pending_resolution = Some(pending);
                events.push(ev_log(format!(
                    "P{controller} assigns P{delegate} to make the departed player's resolution choice."
                )));
                events.push(
                    resolution::authored_resolution_branch_choice_event(self)
                        .expect("reassigned branch choice remains parked"),
                );
                Ok(())
            }
            _ => {
                pending.deciding_player = controller;
                pending.presentation.min = 1;
                pending.presentation.max = 1;
                pending.presentation.prompt = format!(
                    "P{controller}: choose a player to make P{}'s resolution choice.",
                    branch.original_chooser
                );
                let ResolutionContinuation::AuthoredBranch { branch, .. } =
                    &mut pending.continuation
                else {
                    unreachable!("validated authored branch continuation")
                };
                branch.stage = PendingResolutionBranchStage::ChoosingDelegate {
                    candidates: candidate_slots,
                };
                self.state.pending_resolution = Some(pending);
                events.push(ev_log(format!(
                    "P{controller} must choose a replacement for the departed resolution chooser."
                )));
                events.push(
                    resolution::authored_resolution_branch_choice_event(self)
                        .expect("replacement chooser selection remains parked"),
                );
                Ok(())
            }
        }
    }

    pub(super) fn finish_resolution_branch_object(
        &mut self,
        pending: PendingResolution,
        chosen: &[ObjectId],
    ) -> Result<RuledEventBatch, EngineError> {
        let (mut stack, payment) = match &pending.continuation {
            ResolutionContinuation::AuthoredBranch { stack, branch } => match &branch.stage {
                PendingResolutionBranchStage::Paying { payment, .. }
                    if payment.mana().is_none() =>
                {
                    (stack.clone(), payment.clone())
                }
                _ => {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal("resolution branch was not selected"));
                }
            },
            _ => {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "resolution branch continuation missing",
                ));
            }
        };
        let Some(effect_index) = stack
            .resume_effect_index()
            .and_then(|next| next.checked_sub(1))
        else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "resolution branch effect index missing",
            ));
        };
        let submission =
            match self.pay_resolution_cost_objects(&payment, &pending.presentation, chosen) {
                Ok(submission) => submission,
                Err(error) => {
                    self.state.pending_resolution = Some(pending);
                    return Err(error);
                }
            };
        let ev = match submission {
            super::super::payment::resolution_cost::CostSubmission::Declined(_) => {
                stack
                    .item
                    .resolution_branch_choices
                    .insert(effect_index, None);
                vec![ev_log(format!(
                    "P{} declines the optional resolution choice.",
                    pending.deciding_player
                ))]
            }
            super::super::payment::resolution_cost::CostSubmission::Paid {
                events,
                blight_receipts,
                ..
            } => {
                stack.item.blight_receipts.extend(blight_receipts);
                events
            }
        };
        stack.set_resume_effect_index(Some(effect_index));
        self.resume_parked_stack(stack, ev)
    }
}

/// Public noun for a Program `Choose` branch cost in departure and decline logs.
fn program_choose_cost_noun(cost: &ResolutionCost) -> &'static str {
    match cost {
        ResolutionCost::TapPermanents { .. } | ResolutionCost::SacrificePermanent { .. } => {
            "permanent-cost"
        }
        ResolutionCost::DiscardCard { .. } => "discard-cost",
        ResolutionCost::ExileGraveyardCards { .. } | ResolutionCost::CollectEvidence { .. } => {
            "graveyard-cost"
        }
        ResolutionCost::Blight { .. } => "Blight",
        ResolutionCost::PutHandCardOnLibraryBottom => "hand-card",
        ResolutionCost::PayLife { .. } => "life",
        ResolutionCost::None | ResolutionCost::Mana(_) | ResolutionCost::Waterbend(_) => "cost",
    }
}

/// The payer-facing prompt for a selected Program `Choose` branch cost.
fn program_choose_cost_prompt(cost: &ResolutionCost, optional: bool) -> Option<String> {
    let decline = if optional { ", or decline" } else { "" };
    Some(match cost {
        ResolutionCost::None => return None,
        ResolutionCost::Mana(cost) | ResolutionCost::Waterbend(cost) => format!("Pay {cost}?"),
        ResolutionCost::PutHandCardOnLibraryBottom => {
            "Choose a card to put on the bottom of your library, or decline.".into()
        }
        ResolutionCost::ExileGraveyardCards { count: 1, .. } => {
            "Choose a card from your graveyard to exile, or decline.".into()
        }
        ResolutionCost::ExileGraveyardCards { count, .. } => {
            format!("Choose {count} cards from your graveyard to exile, or decline.")
        }
        ResolutionCost::CollectEvidence { minimum } => format!(
            "Collect evidence {minimum}: choose cards with total mana value {minimum} or greater from your graveyard to exile, or decline."
        ),
        ResolutionCost::DiscardCard { filter } => format!(
            "Choose {} to discard, or decline.",
            crate::engine::payment::resolution_cost::discard_cost_noun_phrase(*filter)
        ),
        ResolutionCost::Blight { count } => {
            format!("Blight {count}: choose one creature you control.")
        }
        ResolutionCost::TapPermanents { .. } => format!("Choose a permanent to tap{decline}."),
        ResolutionCost::SacrificePermanent { .. } => {
            format!("Choose a permanent to sacrifice{decline}.")
        }
        ResolutionCost::PayLife { amount } => format!("Pay {amount} life?"),
    })
}

/// Selecting a branch whose cost cannot be paid is rejected for costs that compile only as
/// required payments; the others resolve Otherwise.
fn program_choose_unpayable_selection_error(cost: &ResolutionCost) -> Option<&'static str> {
    match cost {
        ResolutionCost::PutHandCardOnLibraryBottom => {
            Some("that program Choose branch no longer has a hand card to pay with")
        }
        ResolutionCost::Blight { .. } => {
            Some("that program Choose branch no longer has a creature to blight")
        }
        _ => None,
    }
}

fn program_choose_unaffordable_log(cost: &ResolutionCost) -> String {
    match cost {
        ResolutionCost::DiscardCard { filter } => {
            let noun = filter.map_or("card", |filter| filter.noun());
            return format!(
                "No {noun} remains in the payer's hand for the program Choose cost; Otherwise resolves."
            );
        }
        ResolutionCost::ExileGraveyardCards { .. } => {
            "Too few cards remain in the payer's graveyard for the program Choose cost; Otherwise resolves."
        }
        ResolutionCost::CollectEvidence { .. } => {
            "The payer's graveyard no longer has enough total mana value for the program Choose cost; Otherwise resolves."
        }
        ResolutionCost::Blight { .. } => {
            "No creature remains to pay the program Choose Blight cost; Otherwise resolves."
        }
        ResolutionCost::PayLife { .. } => {
            "The payer cannot pay the program Choose life cost; Otherwise resolves."
        }
        _ => "No permanent remains to pay the program Choose cost; Otherwise resolves.",
    }
    .into()
}
