//! CR 616.1 order choices for events the engine commits synchronously: life gains, mills and
//! cards going to a graveyard.
//!
//! Such an event is committed from the middle of a resolution, a combat damage step, a
//! state-based action pass or a cost payment. Rather than give each of those a saved
//! continuation, the engine suspends the whole command. An event whose order is undecided raises
//! [`EngineError::ReplacementOrderRequired`] before it commits anything, the command boundary
//! restores the state from before the command, and the player is asked. The answer runs the
//! command again with every answer so far. Commands are deterministic, so the run takes the same
//! path to the same event and continues past it. Nothing of a suspended command is ever visible,
//! repeated or lost, and all of its choices precede all of its effects.

use super::events::{ev_log, object_display_name};
use super::life_numeric::NumericCheckpoint;
use super::replacement::PendingReplacementEvent;
use super::*;
use crate::state::ReplacementSourcePresentation;
use rv1::ruled_command::Cmd;
use std::cell::RefCell;
use tricerules_card_model::AbilityId;

/// One event of a running command, named the same way in every run of that command.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ReplacedEvent {
    GraveyardEntry {
        object_id: ObjectId,
        zone_change_generation: u64,
    },
    /// The life gained by the replacement that exiled this object (The Darkness Crystal).
    GraveyardEntryLifeGain {
        object_id: ObjectId,
        zone_change_generation: u64,
    },
    /// The command's nth other life gain or mill.
    Ordinal(u32),
}

/// One replacement effect that can apply to an event.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReplacementApplication {
    Static {
        source_object_id: ObjectId,
        source_zone_change_generation: u64,
        ability_id: AbilityId,
        /// Distinguishes copies of one ability on the same source.
        occurrence: usize,
    },
    /// CR 122.1h.
    FinalityCounter,
    /// "If it would die this turn, exile it instead", by its place in the order created.
    DeathEffect(usize),
    /// "If that spell would be put into a graveyard, exile it instead."
    ExiledSpell,
}

#[derive(Debug, Clone)]
pub(crate) struct ReplacementOrderOption {
    pub(crate) application: ReplacementApplication,
    pub(crate) source: ReplacementSourcePresentation,
    pub(crate) summary: String,
}

/// The next choice one event needs.
#[derive(Debug, Clone)]
pub(crate) struct ReplacementOrderRequest {
    pub(crate) event: ReplacedEvent,
    /// How many choices for this event came before this one.
    pub(crate) step: usize,
    pub(crate) deciding_player: PlayerId,
    /// The public object the event happens to, or the first replacement's source.
    pub(crate) source_object_id: ObjectId,
    /// What would happen, as in "gaining 3 life".
    pub(crate) description: String,
    pub(crate) options: Vec<ReplacementOrderOption>,
}

pub(super) type ReplacementOrderAnswers = BTreeMap<ReplacedEvent, Vec<ReplacementApplication>>;

/// The answers a running command may use and the choices it still needs. Always inert between
/// commands.
#[derive(Debug, Default)]
pub(crate) struct ReplacementOrder {
    /// Whether an undecided order suspends the command. Otherwise the first option applies.
    asks: bool,
    answers: ReplacementOrderAnswers,
    /// Undecided orders found while preparing events, in the order found.
    requests: RefCell<Vec<ReplacementOrderRequest>>,
    next_ordinal: u32,
    raised: Option<ReplacementOrderRequest>,
}

impl Clone for ReplacementOrder {
    /// Copies of the state are payment probes, legality checks and saved snapshots. None of them
    /// can ask a player anything.
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl ReplacementOrder {
    /// The orders chosen so far that name an object, which a later command can use again.
    pub(super) fn graveyard_answers(&self) -> ReplacementOrderAnswers {
        self.answers
            .iter()
            .filter(|(event, _)| !matches!(event, ReplacedEvent::Ordinal(_)))
            .map(|(event, answers)| (*event, answers.clone()))
            .collect()
    }

    /// Use orders chosen in an earlier command. This command's own answers come first.
    pub(super) fn recall(&mut self, earlier: &ReplacementOrderAnswers) {
        for (event, answers) in earlier {
            self.answers
                .entry(*event)
                .or_insert_with(|| answers.clone());
        }
    }
}

impl GameState {
    /// The option `request` applies next, or `None` when its player still has to choose.
    pub(super) fn chosen_replacement(&self, request: ReplacementOrderRequest) -> Option<usize> {
        let order = &self.replacement_order;
        let can_choose = self
            .player_idx(request.deciding_player)
            .is_some_and(|index| !self.players[index].has_lost);
        let answered = order
            .answers
            .get(&request.event)
            .and_then(|answers| answers.get(request.step))
            .and_then(|answer| {
                request
                    .options
                    .iter()
                    .position(|option| option.application == *answer)
            });
        if answered.is_none() && (!order.asks || !can_choose) {
            return Some(0);
        }
        if answered.is_none() {
            order.requests.borrow_mut().push(request);
        }
        answered
    }

    /// Stop the command before it commits an event with an undecided order. When several
    /// simultaneous events are undecided, the first player in APNAP order chooses (CR 101.4).
    pub(super) fn require_replacement_order(&mut self) -> EngineError {
        let requests = self.replacement_order.requests.take();
        let first = requests
            .into_iter()
            .min_by_key(|request| self.apnap_rank(request.deciding_player));
        if self.replacement_order.raised.is_none() {
            self.replacement_order.raised = first;
        }
        EngineError::ReplacementOrderRequired
    }

    pub(super) fn next_replaced_event(&mut self) -> ReplacedEvent {
        let ordinal = self.replacement_order.next_ordinal;
        self.replacement_order.next_ordinal += 1;
        ReplacedEvent::Ordinal(ordinal)
    }

    /// Continue asking after a command restores one of its own snapshots.
    pub(super) fn keep_replacement_order(&mut self, running: ReplacementOrder) {
        self.replacement_order = running;
    }
}

/// The public identity of a battlefield replacement source.
pub(super) fn replacement_source(
    state: &GameState,
    registry: &'static CardRegistry,
    source: ObjectId,
) -> ReplacementSourcePresentation {
    if state
        .objects
        .get(&source)
        .is_none_or(|object| object.face_down)
    {
        return ReplacementSourcePresentation::default();
    }
    ReplacementSourcePresentation {
        card_name: object_display_name(state, registry, source),
        object_id: source,
        zone_change_generation: generation(state, source),
    }
}

fn generation(state: &GameState, object_id: ObjectId) -> u64 {
    state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

/// Every functioning battlefield static ability `select` accepts, with its source and that
/// source's controller, by ascending source id.
pub(super) fn active_static_replacements<T>(
    state: &GameState,
    registry: &'static CardRegistry,
    select: impl Fn(&StaticAbilityDef) -> Option<T>,
) -> Vec<(ReplacementApplication, ObjectId, PlayerId, T)> {
    let mut sources = state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .collect::<Vec<_>>();
    sources.sort_unstable();
    let mut active = Vec::new();
    for source in sources {
        let selected = super::continuous::active_static_abilities_from(state, registry, source)
            .into_iter()
            .enumerate()
            .filter_map(|(occurrence, ability)| {
                select(&ability.definition).map(|value| (occurrence, ability.ability_id, value))
            })
            .collect::<Vec<_>>();
        if selected.is_empty()
            || !super::characteristics::printed_static_source_is_available(state, registry, source)
        {
            continue;
        }
        let Some(controller) =
            super::characteristics::characteristics_from(state, registry, source)
                .map(|characteristics| characteristics.controller)
        else {
            continue;
        };
        for (occurrence, ability_id, value) in selected {
            let application = ReplacementApplication::Static {
                source_object_id: source,
                source_zone_change_generation: generation(state, source),
                ability_id,
                occurrence,
            };
            active.push((application, source, controller, value));
        }
    }
    active
}

/// How a replacement changes a number of life or cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AmountModification {
    Double,
    Plus(u32),
}

pub(super) struct AmountReplacement {
    pub(super) application: ReplacementApplication,
    pub(super) source: ObjectId,
    pub(super) modification: AmountModification,
}

/// The words that describe one kind of amount in a prompt.
#[derive(Clone, Copy)]
pub(super) struct AmountWording {
    /// "gaining".
    pub(super) event: &'static str,
    /// "Gain".
    pub(super) action: &'static str,
    /// "life".
    pub(super) unit: &'static str,
}

/// `amount` after each of `replacements` has applied once (CR 614.5), saturating. `None` when
/// `player` still has to choose which applies next.
///
/// Additions alone and doublings alone give one total in any order, so a choice exists only while
/// both kinds remain. That is checked again after each choice (CR 616.1f).
pub(super) fn replaced_amount(
    state: &GameState,
    registry: &'static CardRegistry,
    event: ReplacedEvent,
    player: PlayerId,
    amount: u32,
    mut replacements: Vec<AmountReplacement>,
    wording: AmountWording,
) -> Option<u64> {
    let AmountWording {
        event: gerund,
        action,
        unit,
    } = wording;
    let mut amount = u64::from(amount);
    let mut step = 0;
    while !replacements.is_empty() {
        let doublings = replacements
            .iter()
            .filter(|replacement| replacement.modification == AmountModification::Double)
            .count();
        let next = if doublings == 0 || doublings == replacements.len() {
            0
        } else {
            let options = replacements
                .iter()
                .map(|replacement| ReplacementOrderOption {
                    application: replacement.application.clone(),
                    source: replacement_source(state, registry, replacement.source),
                    summary: match replacement.modification {
                        AmountModification::Double => format!(
                            "{action} twice that much: {} {unit}.",
                            amount.saturating_mul(2)
                        ),
                        AmountModification::Plus(more) => format!(
                            "{action} that much plus {more}: {} {unit}.",
                            amount.saturating_add(u64::from(more))
                        ),
                    },
                })
                .collect();
            let chosen = state.chosen_replacement(ReplacementOrderRequest {
                event,
                step,
                deciding_player: player,
                source_object_id: replacements[0].source,
                description: format!("{gerund} {amount} {unit}"),
                options,
            })?;
            step += 1;
            chosen
        };
        amount = match replacements.remove(next).modification {
            AmountModification::Double => amount.saturating_mul(2),
            AmountModification::Plus(more) => amount.saturating_add(u64::from(more)),
        };
    }
    Some(amount)
}

/// A command to run, with the order choices already made for it.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct CommandExecution {
    player: PlayerId,
    #[serde(serialize_with = "serialize_command")]
    command: RuledCommand,
    /// Seeds the command's shuffles and timestamps, so every run must use the same one.
    command_index: u64,
    #[serde(serialize_with = "serialize_answers")]
    answers: ReplacementOrderAnswers,
    /// The command that was waiting for an order when this concession interrupted it.
    interrupted: Option<Box<CommandExecution>>,
}

impl CommandExecution {
    fn is_concession(&self) -> bool {
        matches!(self.command.cmd, Some(Cmd::Concede(_)))
    }
}

fn serialize_command<S: serde::Serializer>(
    command: &RuledCommand,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(&command.encode_to_vec())
}

/// JSON object keys must be strings, so write ordered pairs.
fn serialize_answers<S: serde::Serializer>(
    answers: &ReplacementOrderAnswers,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(answers)
}

/// A command waiting for one order choice. The rest of the state is exactly as it was before the
/// command, apart from the two slots the prompt borrows.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct SuspendedCommand {
    execution: CommandExecution,
    event: ReplacedEvent,
    step: usize,
    /// The offered applications by their prompt id.
    offered: Vec<(u32, ReplacementApplication)>,
    pending_resolution: Option<Box<PendingResolution>>,
    pending_replacement_event: Option<Box<PendingReplacementEvent>>,
}

/// The views published before a command, which automatic passes must compare against.
type PublishedViews = (
    HashMap<PlayerId, PrivateZoneSnapshot>,
    Option<BattlefieldViewSnapshot>,
    bool,
);

impl GameEngine {
    pub(super) fn command_is_suspended(&self) -> bool {
        matches!(
            self.state.pending_replacement_event,
            Some(PendingReplacementEvent::Command(_))
        )
    }

    /// Run a submitted command, or continue the suspended one it answers. `base` is the state
    /// before the submitted command.
    pub(super) fn run_submitted_command(
        &mut self,
        player: PlayerId,
        command: &RuledCommand,
        policies: Option<&[rv1::AutoPassPolicy]>,
        base: &NumericCheckpoint,
    ) -> Result<RuledEventBatch, EngineError> {
        if self.command_is_suspended() {
            match command.cmd.as_ref() {
                Some(Cmd::SubmitResolutionChoice(answer)) => {
                    return self.resume_suspended_command(answer, policies)
                }
                Some(Cmd::Concede(_)) => return self.concede_while_suspended(player, command),
                _ => {}
            }
        }
        // Suspend the action a continuation stands for: the continuation itself expires.
        let command = match command.cmd.as_ref() {
            Some(Cmd::ContinueAutomation(request)) => {
                self.authorized_automatic_command(player, request, policies.unwrap_or(&[]))?
            }
            _ => command.clone(),
        };
        let execution = CommandExecution {
            player,
            command,
            command_index: self.state.command_index,
            answers: BTreeMap::new(),
            interrupted: None,
        };
        self.run_execution(execution, policies, base)
    }

    fn run_execution(
        &mut self,
        mut execution: CommandExecution,
        policies: Option<&[rv1::AutoPassPolicy]>,
        base: &NumericCheckpoint,
    ) -> Result<RuledEventBatch, EngineError> {
        let mut passes = 0;
        let (result, raised) = self.attempt_execution(
            &execution,
            policies,
            MAX_AUTOMATIC_PRIORITY_PASSES,
            &mut passes,
        );
        let Some(request) = raised else {
            return result;
        };
        self.restore_numeric_checkpoint(base.clone());
        if passes == 0 {
            return Ok(self.suspend_command(execution, request, RuledEventBatch::default()));
        }

        // The choice arose in an automatic priority pass. Commit the command and the passes
        // before it, so its player decides from the combat or step that pass left, and suspend
        // that one pass.
        let (settled, raised) = self.attempt_execution(&execution, policies, passes, &mut 0);
        let settled = settled?;
        if raised.is_some() || self.state.is_terminal() {
            return Err(EngineError::ProgramInvariant(
                "a repeated command took a different path",
            ));
        }
        execution = CommandExecution {
            player: self.state.priority_player_id(),
            command: RuledCommand {
                cmd: Some(Cmd::PassPriority(rv1::PassPriority {})),
            },
            command_index: execution.command_index,
            answers: BTreeMap::new(),
            interrupted: None,
        };
        let before_pass = self.numeric_checkpoint();
        let (_, raised) = self.attempt_execution(&execution, None, 0, &mut 0);
        let request = raised.ok_or(EngineError::ProgramInvariant(
            "a repeated priority pass took a different path",
        ))?;
        self.restore_numeric_checkpoint(before_pass);
        Ok(self.suspend_command(execution, request, settled))
    }

    /// Run a command and its automatic passes once, reporting an undecided order. The caller
    /// must then restore the state from before the run.
    fn attempt_execution(
        &mut self,
        execution: &CommandExecution,
        policies: Option<&[rv1::AutoPassPolicy]>,
        pass_limit: usize,
        passes: &mut usize,
    ) -> (
        Result<RuledEventBatch, EngineError>,
        Option<ReplacementOrderRequest>,
    ) {
        let current_index = self.state.command_index;
        self.state.command_index = execution.command_index;
        self.state.replacement_order = ReplacementOrder {
            asks: true,
            answers: execution.answers.clone(),
            ..Default::default()
        };
        let result = self.dispatch_and_settle(execution, policies, pass_limit, passes);
        self.state.command_index = current_index;
        // A run that swallowed the error is as incomplete as one that reported it.
        let raised = std::mem::take(&mut self.state.replacement_order).raised;
        let result = match result {
            Err(EngineError::ReplacementOrderRequired) if raised.is_none() => Err(
                EngineError::ProgramInvariant("a replacement order was required without a choice"),
            ),
            result => result,
        };
        let result = result.map(|mut batch| {
            if current_index != execution.command_index {
                // Offers name the state revision this command leaves, not the one it began from.
                legal_actions::fill_legal(&mut batch, self);
            }
            batch
        });
        (result, raised)
    }

    fn dispatch_and_settle(
        &mut self,
        execution: &CommandExecution,
        policies: Option<&[rv1::AutoPassPolicy]>,
        pass_limit: usize,
        passes: &mut usize,
    ) -> Result<RuledEventBatch, EngineError> {
        if let Some(Cmd::UpdateAutomation(change)) = execution.command.cmd.as_ref() {
            // Updating preferences never passes priority in the same command.
            return self.update_automation(execution.player, change);
        }
        // Canonical settlement may discard every intermediate ZoneView and publish one final
        // replacement. Preserve the cache that describes what was actually published before this
        // command: generating those soon-to-be-discarded views advances the live cache, and using
        // that advanced value would incorrectly mark the final replacement as unchanged.
        let published: Option<PublishedViews> = policies.map(|_| {
            (
                self.private_zone_cache.clone(),
                self.battlefield_view_cache.clone(),
                self.first_strike_step_pending_cache,
            )
        });
        let mut batch = self.dispatch_command(execution.player, &execution.command)?;
        if let (Some(policies), Some(published)) = (policies, published) {
            self.settle_automatic_priority(policies, &mut batch, published, pass_limit, passes)?;
        }
        Ok(batch)
    }

    /// Ask for one order choice in front of an otherwise unchanged state.
    fn suspend_command(
        &mut self,
        execution: CommandExecution,
        request: ReplacementOrderRequest,
        mut batch: RuledEventBatch,
    ) -> RuledEventBatch {
        let ReplacementOrderRequest {
            event,
            step,
            deciding_player,
            source_object_id,
            description,
            options,
        } = request;
        let mut offered = Vec::new();
        let mut candidates = Vec::new();
        let mut candidate_names = Vec::new();
        let mut replacement_options = Vec::new();
        for option in options {
            let id = self.state.next_replacement_application_id;
            self.state.next_replacement_application_id = id.saturating_add(1);
            offered.push((id, option.application));
            candidates.push(id);
            candidate_names.push(option.summary.clone());
            replacement_options.push(option.source.option(id, option.summary));
        }
        let prompt = format!(
            "Choose which replacement effect applies next to {description}. Your choice applies \
             immediately; then remaining effects are reevaluated."
        );
        let choice_kind = rv1::ChoiceKind::ReplacementEffect;
        // The prompt supersedes the priority any earlier automatic pass announced.
        batch
            .events
            .retain(|event| !matches!(event.ev, Some(rv1::ruled_event::Ev::PriorityChanged(_))));
        batch.events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    deciding_player_id: deciding_player,
                    source_object_id,
                    prompt_text: prompt.clone(),
                    choice_kind: choice_kind as i32,
                    candidate_object_ids: candidates.clone(),
                    candidate_card_ids: vec![String::new(); candidates.len()],
                    candidate_names,
                    min: 1,
                    max: 1,
                    replacement_options,
                    ..Default::default()
                },
            )),
        });
        batch.events.push(ev_log(format!(
            "P{deciding_player} chooses which replacement effect applies next to {description}."
        )));
        let suspended = SuspendedCommand {
            execution,
            event,
            step,
            offered,
            pending_resolution: self.state.pending_resolution.take().map(Box::new),
            pending_replacement_event: self.state.pending_replacement_event.take().map(Box::new),
        };
        self.state.pending_replacement_event =
            Some(PendingReplacementEvent::Command(Box::new(suspended)));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            deciding_player,
            PendingResolutionPresentation {
                source_object_id,
                candidates,
                min: 1,
                max: 1,
                ordered: false,
                unique_names: false,
                prompt,
                choice_kind,
            },
            ResolutionContinuation::ReplacementOrder,
        ));
        self.publish_unchanged_views(&mut batch);
        batch
    }

    fn publish_unchanged_views(&mut self, batch: &mut RuledEventBatch) {
        batch.events.push(self.ev_zone_view_sync_tracked());
        for player_index in 0..self.state.players.len() {
            batch.events.push(self.ev_mana_pool_updated(player_index));
        }
        legal_actions::fill_legal(batch, self);
    }

    /// Put back the state from before the suspended command.
    fn withdraw_suspended_command(&mut self) -> Result<SuspendedCommand, EngineError> {
        match self.state.pending_replacement_event.take() {
            Some(PendingReplacementEvent::Command(mut suspended)) => {
                self.state.pending_resolution =
                    suspended.pending_resolution.take().map(|pending| *pending);
                self.state.pending_replacement_event = suspended
                    .pending_replacement_event
                    .take()
                    .map(|pending| *pending);
                Ok(*suspended)
            }
            _ => Err(EngineError::ProgramInvariant(
                "the suspended command is missing",
            )),
        }
    }

    /// Apply the chosen replacement and run the suspended command again. The caller has checked
    /// the prompt and its player, and restores the prompt after any error.
    fn resume_suspended_command(
        &mut self,
        answer: &rv1::SubmitResolutionChoice,
        policies: Option<&[rv1::AutoPassPolicy]>,
    ) -> Result<RuledEventBatch, EngineError> {
        let &[chosen] = answer.chosen_object_ids.as_slice() else {
            return Err(EngineError::Illegal(
                "choose exactly one replacement effect",
            ));
        };
        let suspended = self.withdraw_suspended_command()?;
        let application = suspended
            .offered
            .iter()
            .find_map(|(id, application)| (*id == chosen).then(|| application.clone()))
            .ok_or(EngineError::Illegal("replacement effect was not offered"))?;
        let mut execution = suspended.execution;
        let answers = execution.answers.entry(suspended.event).or_default();
        answers.truncate(suspended.step);
        answers.push(application);
        let base = self.numeric_checkpoint();
        let result = if execution.is_concession() {
            self.run_concession(execution, &base)
        } else {
            self.run_execution(execution, policies, &base)
        };
        match result {
            // The command was illegal for a reason past its last undecided event. Nothing of it
            // happened, so the game continues from before it.
            Err(EngineError::Illegal(reason)) => {
                self.restore_numeric_checkpoint(base);
                let mut batch = RuledEventBatch::default();
                batch
                    .events
                    .push(ev_log(format!("The action was withdrawn: {reason}.")));
                self.reissue_withdrawn_prompt(&mut batch)?;
                self.publish_unchanged_views(&mut batch);
                Ok(batch)
            }
            result => result,
        }
    }

    /// CR 104.3a: a player may concede while a choice is open. Nothing of the suspended command
    /// has happened, so that player leaves first and the command then runs without them.
    fn concede_while_suspended(
        &mut self,
        player: PlayerId,
        concession: &RuledCommand,
    ) -> Result<RuledEventBatch, EngineError> {
        // What this player had started leaves with them.
        let mut interrupted = Some(Box::new(self.withdraw_suspended_command()?.execution));
        while let Some(own) = interrupted.take_if(|execution| execution.player == player) {
            interrupted = own.interrupted;
        }
        let before = self.numeric_checkpoint();
        let leaving = CommandExecution {
            player,
            command: concession.clone(),
            command_index: self.state.command_index,
            answers: BTreeMap::new(),
            interrupted,
        };
        self.run_concession(leaving, &before)
    }

    /// Run a concession and then the command it interrupted. If the departure needs an order
    /// choice itself, the interrupted command waits for that one.
    fn run_concession(
        &mut self,
        leaving: CommandExecution,
        base: &NumericCheckpoint,
    ) -> Result<RuledEventBatch, EngineError> {
        let interrupted = leaving.interrupted.clone();
        let mut batch = self.run_execution(leaving, None, base)?;
        if self.state.is_terminal() || self.command_is_suspended() {
            return Ok(batch);
        }
        let Some(interrupted) = interrupted else {
            self.reissue_withdrawn_prompt(&mut batch)?;
            return Ok(batch);
        };
        // Its events can differ without the player who left, so every order is chosen again.
        let resumed = CommandExecution {
            answers: BTreeMap::new(),
            ..*interrupted
        };
        let after = self.numeric_checkpoint();
        match self.rerun_after_departure(resumed, &after) {
            Ok(next) => {
                // The departure offered any open prompt again; the command may have answered it.
                let is_prompt = |event: &rv1::RuledEvent| {
                    matches!(
                        event.ev,
                        Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(_))
                    )
                };
                if self.state.pending_resolution.is_none() || next.events.iter().any(is_prompt) {
                    batch.events.retain(|event| !is_prompt(event));
                }
                batch.events.extend(next.events);
                batch.legal_by_player = next.legal_by_player;
                batch.payment_preview = next.payment_preview;
                batch.replace_stack_presentation |= next.replace_stack_presentation;
            }
            Err(_) => {
                // Its player left, or it is no longer legal without the one who did.
                self.restore_numeric_checkpoint(after);
                self.reissue_withdrawn_prompt(&mut batch)?;
            }
        }
        Ok(batch)
    }

    fn rerun_after_departure(
        &mut self,
        execution: CommandExecution,
        base: &NumericCheckpoint,
    ) -> Result<RuledEventBatch, EngineError> {
        let player = execution.player;
        if self
            .state
            .player_idx(player)
            .is_none_or(|index| self.state.players[index].has_lost)
        {
            return Err(EngineError::Illegal("player has left the game"));
        }
        match execution.command.cmd.as_ref() {
            Some(Cmd::SubmitResolutionChoice(answer)) => {
                self.validate_resolution_prompt_id(player, answer.resolution_prompt_id)?;
            }
            Some(Cmd::PlayLand(command)) => self.validate_play_land_prompt_id(player, command)?,
            _ => {}
        }
        if execution.is_concession() {
            return self.run_concession(execution, base);
        }
        self.run_execution(execution, None, base)
    }

    /// Clients replaced the prompt the withdrawn command answered, so offer it again.
    fn reissue_withdrawn_prompt(&mut self, batch: &mut RuledEventBatch) -> Result<(), EngineError> {
        if let Some(pending) = self.state.pending_resolution.as_mut() {
            pending.resolution_prompt_id = crate::state::ResolutionPromptId::UNASSIGNED;
            self.republish_cached_resolution_choice(&mut batch.events)?;
        }
        Ok(())
    }

    /// The open order prompt, for a client that joins or reconnects.
    pub(super) fn replacement_order_choice_event(&self) -> Option<rv1::RuledEvent> {
        let pending = self.state.pending_resolution.as_ref()?;
        if !matches!(
            pending.continuation,
            ResolutionContinuation::ReplacementOrder
        ) {
            return None;
        }
        let published = pending.resolution_prompt_semantics.as_ref()?;
        Some(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                published.published_choice.clone(),
            )),
        })
    }
}
