//! Another player chosen as an instruction resolves, not a target (CR 608.2d): "return [the exiled
//! cards] to the battlefield under an opponent's control" (Zuko, Conflicted) and "choose another
//! player. That player gains control of target Treasure you control" (Discerning Financier).
use super::zones::{plain_return_entry, returnable_cohort};
use super::*;
use crate::engine::events::finish_with_events;
use crate::state::{ChosenPlayerAction, OperationResults, TriggerObjectRef};
use tricerules_card_model::primitives::CountResultKind;

/// The resolution to continue, with what the instruction did.
type PlayerActionCompletion = (ParkedStackResolution, OperationResults);

impl GameEngine {
    /// Do `action` for the player the controller chooses. With several to choose from the choice
    /// parks the resolution, and so may an entering card: both give `None`.
    pub(super) fn act_on_another_player(
        &mut self,
        stack: ParkedStackResolution,
        action: ChosenPlayerAction,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<PlayerActionCompletion>, EngineError> {
        let action = self.current_player_action(action);
        let players = self.players_for_action(stack.item.controller, &action);
        let (ChosenPlayerAction::ReturnCohort(objects) | ChosenPlayerAction::GainControl(objects)) =
            &action;
        match players.as_slice() {
            players if players.is_empty() || objects.is_empty() => {
                Ok(Some((stack, OperationResults::default())))
            }
            [player] => self.act_on_player(stack, &action, *player, events),
            _ => {
                self.park_player_choice(stack, action, players, events);
                Ok(None)
            }
        }
    }

    /// `action` with only the objects it can still act on.
    fn current_player_action(&self, action: ChosenPlayerAction) -> ChosenPlayerAction {
        match action {
            ChosenPlayerAction::ReturnCohort(cohort) => {
                ChosenPlayerAction::ReturnCohort(returnable_cohort(self, &cohort))
            }
            ChosenPlayerAction::GainControl(mut permanents) => {
                permanents.retain(|permanent| {
                    self.object_is_current_battlefield_generation(
                        permanent.object_id,
                        permanent.zone_change_generation,
                    )
                });
                ChosenPlayerAction::GainControl(permanents)
            }
        }
    }

    fn players_for_action(&self, chooser: PlayerId, action: &ChosenPlayerAction) -> Vec<PlayerId> {
        let may_choose = |player: PlayerId| match action {
            ChosenPlayerAction::ReturnCohort(_) => self.state.are_opponents(chooser, player),
            ChosenPlayerAction::GainControl(_) => player != chooser,
        };
        let players = self.state.players.iter();
        players
            .filter(|player| !player.has_lost && may_choose(player.id))
            .map(|player| player.id)
            .collect()
    }

    fn act_on_player(
        &mut self,
        stack: ParkedStackResolution,
        action: &ChosenPlayerAction,
        player: PlayerId,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<PlayerActionCompletion>, EngineError> {
        let mut results = OperationResults::default();
        let stack = match action {
            ChosenPlayerAction::ReturnCohort(cohort) => {
                self.return_cohort_to(stack, cohort, player, events)?
            }
            ChosenPlayerAction::GainControl(permanents) => {
                let permanents = permanents
                    .iter()
                    .map(|permanent| permanent.object_id)
                    .collect::<Vec<_>>();
                let gained = self.give_control(stack.item.id, &permanents, player, events)?;
                results.record_count(CountResultKind::PermanentsGained, gained);
                Some(stack)
            }
        };
        Ok(stack.map(|stack| (stack, results)))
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

    fn park_player_choice(
        &mut self,
        stack: ParkedStackResolution,
        action: ChosenPlayerAction,
        players: Vec<PlayerId>,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let chooser = stack.item.controller;
        let source_object_id = stack.item.id;
        let names = |objects: &[TriggerObjectRef]| {
            objects
                .iter()
                .map(|object| object_display_name(&self.state, self.registry, object.object_id))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let prompt = match &action {
            ChosenPlayerAction::ReturnCohort(cohort) => format!(
                "Choose the opponent who controls {} on the battlefield.",
                names(cohort)
            ),
            ChosenPlayerAction::GainControl(permanents) => format!(
                "Choose another player to gain control of {}.",
                names(permanents)
            ),
        };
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
                    resolution_branches: players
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
            ResolutionContinuation::PlayerChoice {
                stack,
                players,
                action,
            },
        ));
    }

    pub(in crate::engine) fn finish_player_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::PlayerChoice {
            stack,
            players,
            action,
        } = &pending.continuation
        else {
            return Err(EngineError::ProgramInvariant(
                "player-choice continuation missing",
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
        let player = players
            .get(answer.selected_branch_index as usize)
            .copied()
            .filter(|_| plain_answer);
        let Some(player) = player else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("choose one of the offered players"));
        };
        let stack = stack.clone();
        let action = self.current_player_action(action.clone());
        let mut events = vec![ev_log(format!(
            "P{} chooses P{player}.",
            pending.deciding_player
        ))];
        match self.act_on_player(stack, &action, player, &mut events)? {
            Some((stack, results)) => {
                self.resume_parked_stack_with_completion(stack, results, events)
            }
            None => Ok(finish_with_events(self, events)),
        }
    }

    /// Another player left while the choice waited: that player may have been on offer, or have
    /// owned one of the objects. Ask again with what is left, or finish.
    pub(in crate::engine) fn refresh_player_choice_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(ResolutionContinuation::PlayerChoice { stack, action, .. }) = self
            .state
            .pending_resolution
            .as_ref()
            .map(|pending| &pending.continuation)
        else {
            return Ok(());
        };
        let (stack, action) = (stack.clone(), action.clone());
        self.state.pending_resolution = None;
        if let Some((stack, results)) = self.act_on_another_player(stack, action, events)? {
            let completed =
                self.resume_parked_stack_with_completion(stack, results, std::mem::take(events))?;
            *events = completed.events;
        }
        Ok(())
    }
}
