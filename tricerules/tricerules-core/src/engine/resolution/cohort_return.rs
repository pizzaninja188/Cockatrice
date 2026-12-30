//! "Return [the exiled cards] to the battlefield under an opponent's control" (Zuko, Conflicted):
//! the ability's controller chooses the opponent as the cards return (CR 608.2d).
use super::zones::{plain_return_entry, returnable_cohort};
use super::*;
use crate::engine::events::finish_with_events;
use crate::state::{OperationResults, TriggerObjectRef};

impl GameEngine {
    /// Return the cards of `cohort` that still can. With several opponents their choice parks the
    /// resolution, and so may an entering card: both give `None`.
    pub(super) fn return_cohort_under_an_opponent(
        &mut self,
        stack: ParkedStackResolution,
        cohort: Vec<TriggerObjectRef>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<ParkedStackResolution>, EngineError> {
        let chooser = stack.item.controller;
        let cohort = returnable_cohort(self, &cohort);
        let opponents = self
            .state
            .players
            .iter()
            .filter(|player| !player.has_lost && self.state.are_opponents(chooser, player.id))
            .map(|player| player.id)
            .collect::<Vec<_>>();
        if cohort.is_empty() {
            return Ok(Some(stack));
        }
        match opponents.as_slice() {
            [] => Ok(Some(stack)),
            [opponent] => self.return_cohort_to(stack, &cohort, *opponent, events),
            _ => {
                self.park_cohort_return_controller(stack, cohort, opponents, events);
                Ok(None)
            }
        }
    }

    fn return_cohort_to(
        &mut self,
        stack: ParkedStackResolution,
        cohort: &[TriggerObjectRef],
        controller: PlayerId,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<ParkedStackResolution>, EngineError> {
        let entries = cohort
            .iter()
            .map(|reference| plain_return_entry(self, reference.object_id, controller))
            .collect();
        let label = self.build_resolution_effects(&stack.item).1;
        self.begin_zone_entry_batch(stack, entries, Zone::Exile, &label, None, events)
    }

    fn park_cohort_return_controller(
        &mut self,
        stack: ParkedStackResolution,
        cohort: Vec<TriggerObjectRef>,
        opponents: Vec<PlayerId>,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let chooser = stack.item.controller;
        let source_object_id = stack.item.id;
        let names = cohort
            .iter()
            .map(|reference| object_display_name(&self.state, self.registry, reference.object_id))
            .collect::<Vec<_>>()
            .join(", ");
        let prompt = format!("Choose the opponent who controls {names} on the battlefield.");
        let choice_kind = rv1::ChoiceKind::ResolutionBranch;
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    deciding_player_id: chooser,
                    source_object_id,
                    prompt_text: prompt.clone(),
                    choice_kind: choice_kind as i32,
                    min: 1,
                    max: 1,
                    resolution_branches: opponents
                        .iter()
                        .enumerate()
                        .map(|(index, player)| rv1::ResolutionBranchOption {
                            branch_index: index as u32,
                            label: format!("P{player}"),
                            selectable: true,
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                },
            )),
        });
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            chooser,
            PendingResolutionPresentation {
                source_object_id,
                candidates: Vec::new(),
                min: 1,
                max: 1,
                ordered: false,
                prompt,
                choice_kind,
                unique_names: false,
            },
            ResolutionContinuation::CohortReturnController {
                stack,
                cohort,
                opponents,
            },
        ));
    }

    pub(in crate::engine) fn finish_cohort_return_controller_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::CohortReturnController {
            stack,
            cohort,
            opponents,
        } = &pending.continuation
        else {
            return Err(EngineError::ProgramInvariant(
                "return-controller continuation missing",
            ));
        };
        let plain_answer = decision == rv1::ResolutionChoiceDecision::SelectBranch
            && answer.chosen_object_ids.is_empty()
            && answer.chosen_player_ids.is_empty()
            && answer.payment.is_none()
            && answer.restricted_mana.is_empty()
            && answer.cast_spell.is_none()
            && answer.spell_cast_announcement.is_none()
            && answer.chosen_combat_defender.is_none();
        let opponent = opponents
            .get(answer.selected_branch_index as usize)
            .copied()
            .filter(|_| plain_answer);
        let Some(opponent) = opponent else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("choose one of the offered opponents"));
        };
        let (stack, cohort) = (stack.clone(), returnable_cohort(self, cohort));
        let mut events = vec![ev_log(format!(
            "P{} chooses P{opponent}.",
            pending.deciding_player
        ))];
        match self.return_cohort_to(stack, &cohort, opponent, &mut events)? {
            Some(stack) => {
                self.resume_parked_stack_with_completion(stack, OperationResults::default(), events)
            }
            None => Ok(finish_with_events(self, events)),
        }
    }

    /// Another player left while the choice waited: that player may have been an opponent on
    /// offer, or have owned an exiled card. Ask again with what is left, or finish.
    pub(in crate::engine) fn refresh_cohort_return_controller_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(ResolutionContinuation::CohortReturnController { stack, cohort, .. }) = self
            .state
            .pending_resolution
            .as_ref()
            .map(|pending| &pending.continuation)
        else {
            return Ok(());
        };
        let (stack, cohort) = (stack.clone(), cohort.clone());
        self.state.pending_resolution = None;
        if let Some(stack) = self.return_cohort_under_an_opponent(stack, cohort, events)? {
            let completed = self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                std::mem::take(events),
            )?;
            *events = completed.events;
        }
        Ok(())
    }
}
