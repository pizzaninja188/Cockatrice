//! CR 701.50 connive as one typed, staged keyword action.
//!
//! To connive N, the conniving permanent's controller draws N cards, discards N cards, then puts
//! a +1/+1 counter on that permanent for each nonland card discarded (CR 701.50a, 701.50d).
//! Each step reuses the shared draw, player-set discard, and counter-placement transactions, so
//! draw replacements, discard destinations, and counter replacements behave exactly as they do
//! for those instructions alone. When a step parks for a player choice, the remaining connive
//! work rides on the parked stack as an [`InFlightLeafAction`]; every one of those shared
//! continuations finishes through `resume_parked_stack`, which returns control here before the
//! stack's next instruction runs. No player can act between the discard and the counter
//! (Raffine's Informant ruling, 2022-04-29), because nothing gives priority mid-resolution.
use super::events::{ev_log, finish_with_events};
use super::*;
use crate::state::CounterPlacementReceipt;
use tricerules_card_model::primitives::{CardTypeFilter, CounterKind};

/// A multistep resolving instruction whose own sub-operation parked its stack.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum InFlightLeafAction {
    Connive(ConniveTransaction),
}

/// One connive N instruction in progress.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct ConniveTransaction {
    /// The exact permanent generation and its controller as the instruction began. A departed
    /// permanent still connives through this last known information (CR 701.50b).
    pub(crate) conniver: TriggerObjectRef,
    pub(crate) count: u32,
    pub(crate) spell_label: String,
    /// The step to run when the shared sub-operation that parked the stack finishes.
    pub(crate) resume: ConniveResume,
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConniveResume {
    /// The draw finished; the controller now discards.
    Discard,
    /// The discard committed; its receipt says how many nonland cards were discarded.
    Counters,
    /// The counter placement committed; its receipt carries the placed counters.
    Finish,
}

pub(super) enum ConniveProgress {
    /// The whole action finished. `result` is the instruction's counter-placement receipt.
    Complete {
        stack: Box<ParkedStackResolution>,
        result: OperationResults,
    },
    Parked,
    GameEnded,
}

impl ConniveTransaction {
    pub(super) fn new(conniver: TriggerObjectRef, count: u32, spell_label: &str) -> Self {
        Self {
            conniver,
            count,
            spell_label: spell_label.to_owned(),
            resume: ConniveResume::Discard,
        }
    }

    fn parked_on(
        &self,
        stack: &ParkedStackResolution,
        resume: ConniveResume,
    ) -> ParkedStackResolution {
        stack
            .clone()
            .with_leaf_action(InFlightLeafAction::Connive(Self {
                resume,
                ..self.clone()
            }))
    }
}

impl GameEngine {
    /// Start one connive N instruction. `stack` is the resolving stack parked just after this
    /// instruction; it is returned untouched in `Complete` when nothing had to wait.
    pub(super) fn begin_connive(
        &mut self,
        stack: ParkedStackResolution,
        connive: ConniveTransaction,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<ConniveProgress, EngineError> {
        // CR 701.50e: connive 0 is no connive event at all.
        if connive.count == 0 {
            return Ok(ConniveProgress::Complete {
                stack: Box::new(stack),
                result: OperationResults::default().with_counter_placements([]),
            });
        }
        let controller = connive.conniver.controller_at_event;
        if !self.connive_player_present(controller) {
            // A controller who left the game takes no actions and none of its objects remain.
            return Ok(ConniveProgress::Complete {
                stack: Box::new(stack),
                result: OperationResults::default().with_counter_placements([]),
            });
        }
        let completion = draw::DrawCompletion::resume_effects(
            connive.parked_on(&stack, ConniveResume::Discard),
            OperationResults::default(),
        );
        match self.start_draw_transaction(
            vec![(controller, connive.count)],
            completion,
            &connive.spell_label,
            events,
        )? {
            draw::DrawProgress::Complete(_) => self.connive_discard(stack, connive, events),
            draw::DrawProgress::Parked => Ok(ConniveProgress::Parked),
            draw::DrawProgress::GameEnded => Ok(ConniveProgress::GameEnded),
        }
    }

    /// Continue the connive action that parked `stack`, after the shared sub-operation that
    /// parked it recorded `receipt`.
    pub(in crate::engine) fn resume_leaf_action(
        &mut self,
        stack: ParkedStackResolution,
        action: InFlightLeafAction,
        receipt: OperationResults,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let InFlightLeafAction::Connive(connive) = action;
        let progress = match connive.resume {
            ConniveResume::Discard => self.connive_discard(stack, connive, &mut events)?,
            ConniveResume::Counters => {
                let nonland = self.nonland_discards(&receipt, connive.conniver.controller_at_event);
                self.connive_counters(stack, connive, nonland, &mut events)?
            }
            ConniveResume::Finish => {
                let placed = receipt
                    .counter_placement_facts()
                    .map(<[_]>::to_vec)
                    .unwrap_or_default();
                self.finish_connive(stack, &connive, placed, &mut events)
            }
        };
        match progress {
            ConniveProgress::Complete { stack, result } => {
                self.resume_parked_stack_with_completion(*stack, result, events)
            }
            ConniveProgress::Parked | ConniveProgress::GameEnded => {
                Ok(finish_with_events(self, events))
            }
        }
    }

    fn connive_player_present(&self, player: PlayerId) -> bool {
        self.state
            .player_idx(player)
            .is_some_and(|index| !self.state.players[index].has_lost)
    }

    /// CR 701.50a: discard exactly `count` cards, or the whole hand when it holds fewer. The
    /// choice is the ordinary private hand-card discard prompt.
    fn connive_discard(
        &mut self,
        stack: ParkedStackResolution,
        connive: ConniveTransaction,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<ConniveProgress, EngineError> {
        let controller = connive.conniver.controller_at_event;
        let hand = self
            .state
            .player_idx(controller)
            .filter(|&index| !self.state.players[index].has_lost)
            .map(|index| self.state.players[index].hand.clone())
            .unwrap_or_default();
        let required = connive.count.min(hand.len() as u32);
        if required == 0 {
            events.push(ev_log(format!(
                "P{controller} has no cards to discard ({}).",
                connive.spell_label
            )));
            return self.connive_counters(stack, connive, 0, events);
        }
        let choice = PendingPlayerDiscardChoice {
            player: controller,
            candidate_generations: hand
                .into_iter()
                .map(|object_id| {
                    let generation = self
                        .state
                        .zone_change_generation
                        .get(&object_id)
                        .copied()
                        .unwrap_or(0);
                    (object_id, generation)
                })
                .collect(),
            required,
            variable: false,
            optional_exact: false,
            alternative_filter: None,
            alternative_candidates: Vec::new(),
        };
        resolution::zones::park_player_set_discard_choice(
            self,
            events,
            connive.parked_on(&stack, ConniveResume::Counters),
            PendingPlayerSetDiscard {
                choices: vec![choice],
                current: 0,
                selections: Vec::new(),
                completion: crate::state::DiscardCompletion::Ordinary,
            },
        );
        Ok(ConniveProgress::Parked)
    }

    /// The committed discard cohort, counted by the discarded cards' own card types. A card a
    /// replacement put into a hidden zone was still discarded (CR 701.9a), so its type counts.
    fn nonland_discards(&self, receipt: &OperationResults, player: PlayerId) -> u32 {
        receipt
            .card_entries()
            .iter()
            .filter(|entry| {
                entry.action == tricerules_card_model::primitives::CardResultAction::Discard
                    && entry.affected_player == player
                    && !resolution::card_matches_type_filter(
                        &self.state,
                        self.registry,
                        entry.object_id,
                        Some(&CardTypeFilter::Land),
                    )
            })
            .count() as u32
    }

    /// CR 701.50a/d: one +1/+1 counter per nonland card discarded, only on the exact conniving
    /// permanent generation; a departed or replaced permanent receives nothing (CR 701.50b).
    fn connive_counters(
        &mut self,
        stack: ParkedStackResolution,
        connive: ConniveTransaction,
        nonland: u32,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<ConniveProgress, EngineError> {
        let conniver = connive.conniver;
        let proposal = (nonland > 0
            && self.object_is_current_battlefield_generation(
                conniver.object_id,
                conniver.zone_change_generation,
            ))
        .then(|| {
            self.proposed_object_counter_placement(
                conniver.controller_at_event,
                conniver.object_id,
                [(CounterKind::PlusOnePlusOne, nonland)],
                continuous::CounterPlacementOrigin::Effect,
            )
        })
        .flatten();
        let Some(proposal) = proposal else {
            return Ok(self.finish_connive(stack, &connive, Vec::new(), events));
        };
        match self.begin_counter_placement_batch(
            vec![proposal],
            connive.parked_on(&stack, ConniveResume::Finish),
            crate::state::CounterPlacementCompletion::StackEffect {
                spell_label: connive.spell_label.clone(),
            },
            events,
        )? {
            Some(placed) => Ok(self.finish_connive(stack, &connive, placed, events)),
            None => Ok(ConniveProgress::Parked),
        }
    }

    /// CR 701.50f: the permanent has connived once every step is complete, even if some or all
    /// of them were impossible.
    fn finish_connive(
        &mut self,
        stack: ParkedStackResolution,
        connive: &ConniveTransaction,
        placed: Vec<CounterPlacementReceipt>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> ConniveProgress {
        let conniver = connive.conniver;
        let name = self.replacement_object_display_name(conniver.object_id, None);
        let count = connive.count;
        events.push(ev_log(if count == 1 {
            format!("{name} connives ({}).", connive.spell_label)
        } else {
            format!("{name} connives {count} ({}).", connive.spell_label)
        }));
        self.fire_triggers(&[GameEvent::Connived { object: conniver }], events);
        ConniveProgress::Complete {
            stack: Box::new(stack),
            result: OperationResults::default().with_counter_placements(placed),
        }
    }
}
