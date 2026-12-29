//! Semantic discard operations (CR 701.9), shared by effects, costs, and cleanup.
use super::events::object_display_name;
use super::triggers::CollectedTrigger;
use super::*;
use crate::state::{DiscardBatch, DiscardCause, DiscardReceipt};
use tricerules_card_model::PresentationPathComponent;

/// Only the closed Memory Jar delayed child carries this private occurrence key. Its discard
/// replacement is already part of a begun resolution, even when its controller has departed.
pub(super) fn is_memory_jar_discard_replacement(stack: &ParkedStackResolution) -> bool {
    stack.program().is_none() && stack.item.trigger_context.memory_jar_cohort.is_some()
}

impl GameEngine {
    /// A begun choice from one player's hand cannot be reassigned after that player leaves, whoever
    /// is choosing. Retire only its uncommitted hand choice or Library of Leng transaction with an
    /// empty result, so the resolving spell or ability finishes without them (CR 800.4a); completed
    /// discard batches continue through their existing receipt path.
    pub(super) fn reconcile_departed_hand_choice(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(false);
        };
        let target = match &pending.continuation {
            ResolutionContinuation::HandChoice { hand_choice, .. }
                if !hand_choice.program_selection =>
            {
                hand_choice.affected_player
            }
            ResolutionContinuation::DiscardReplacement { stack }
                if self.is_target_hand_discard_program(stack) =>
            {
                let Some(PendingReplacementEvent::Discard(batch)) =
                    self.state.pending_replacement_event.as_ref()
                else {
                    return Err(EngineError::ProgramInvariant(
                        "targeted hand-discard replacement lost its pending batch",
                    ));
                };
                let Some(first) = batch.cards.first() else {
                    return Err(EngineError::ProgramInvariant(
                        "targeted hand-discard replacement has no selected card",
                    ));
                };
                if batch.cards.iter().any(|card| card.player != first.player) {
                    return Err(EngineError::ProgramInvariant(
                        "targeted hand-discard batch spans multiple target players",
                    ));
                }
                first.player
            }
            // The same discard from an ordinary effect list.
            ResolutionContinuation::DiscardReplacement { stack }
                if stack.program().is_none() && !is_memory_jar_discard_replacement(stack) =>
            {
                match self.state.pending_replacement_event.as_ref() {
                    Some(PendingReplacementEvent::Discard(batch))
                        if matches!(
                            batch.completion,
                            crate::state::DiscardCompletion::Ordinary
                        ) =>
                    {
                        match batch.cards.first() {
                            Some(first)
                                if batch.cards.iter().all(|card| card.player == first.player) =>
                            {
                                first.player
                            }
                            _ => return Ok(false),
                        }
                    }
                    _ => return Ok(false),
                }
            }
            _ => return Ok(false),
        };
        let target_has_left = self
            .state
            .player_idx(target)
            .is_none_or(|index| self.state.players[index].has_lost);
        if !target_has_left {
            return Ok(false);
        }

        let pending = self
            .state
            .pending_resolution
            .take()
            .expect("the pending hand choice was checked above");
        let stack = match pending.continuation {
            ResolutionContinuation::HandChoice { stack, .. }
            | ResolutionContinuation::DiscardReplacement { stack } => stack,
            _ => unreachable!("the hand-choice continuation was checked above"),
        };
        self.state.pending_replacement_event = None;
        let completed = self.resume_parked_stack_with_completion(
            stack,
            OperationResults::default(),
            Vec::new(),
        )?;
        events.extend(completed.events);
        Ok(true)
    }

    /// Whether every player of a multi-player discard has already chosen, or is choosing, inside an
    /// instruction that finishes for the others when a player leaves (CR 608.2m).
    pub(super) fn begun_player_set_discard_round(
        &self,
        pending: &PendingResolution,
        replacement: Option<&PendingReplacementEvent>,
    ) -> bool {
        self.begun_opponent_discard_round(pending, replacement)
            || (matches!(
                pending.continuation,
                ResolutionContinuation::DiscardReplacement { .. }
            ) && matches!(replacement, Some(PendingReplacementEvent::Discard(batch))
            if matches!(
                batch.completion,
                crate::state::DiscardCompletion::WithSacrifice(_)
                    | crate::state::DiscardCompletion::PlayerSet {
                        outlives_controller: true
                    }
            )))
    }

    /// Preserve committed destination choices while removing departed rows from the begun
    /// Memory Jar, player-set or opponent discard round. Retain the same parent cursor and completion.
    pub(super) fn reconcile_begun_discard_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(false);
        };
        let ResolutionContinuation::DiscardReplacement { stack } = &pending.continuation else {
            return Ok(false);
        };
        // A resolution its controller's departure cancels is already gone here, so any player-set
        // batch still parked loses only its departed players' cards.
        let player_set = matches!(
            self.state.pending_replacement_event.as_ref(),
            Some(PendingReplacementEvent::Discard(batch))
                if matches!(
                    batch.completion,
                    crate::state::DiscardCompletion::PlayerSet { .. }
                )
        );
        if !is_memory_jar_discard_replacement(stack)
            && !player_set
            && !self.begun_player_set_discard_round(
                pending,
                self.state.pending_replacement_event.as_ref(),
            )
        {
            return Ok(false);
        }
        let stack = stack.clone();
        let Some(PendingReplacementEvent::Discard(mut batch)) =
            self.state.pending_replacement_event.take()
        else {
            return Err(EngineError::ProgramInvariant(
                "begun discard replacement lost its batch",
            ));
        };
        let live_players: HashSet<_> = self
            .state
            .players
            .iter()
            .filter(|player| !player.has_lost)
            .map(|player| player.id)
            .collect();
        batch.current = batch
            .cards
            .iter()
            .take(batch.current)
            .filter(|card| live_players.contains(&card.player))
            .count();
        batch
            .cards
            .retain(|card| live_players.contains(&card.player));
        batch
            .library_orders
            .retain(|player, _| live_players.contains(player));
        if let crate::state::DiscardCompletion::OpponentRound(round) = &mut batch.completion {
            round
                .outcomes
                .retain(|(player, _)| live_players.contains(player));
            round
                .public_reveals
                .retain(|reveal| live_players.contains(&reveal.zone_owner_player_id));
        }
        if let crate::state::DiscardCompletion::WithSacrifice(sacrifice) = &mut batch.completion {
            self.retire_stale_sacrifice_choices(sacrifice);
        }
        self.state.pending_resolution = None;
        let resumed = self.continue_discard_batch(stack, *batch)?;
        events.extend(resumed.events);
        Ok(true)
    }

    /// What a later instruction may read about one committed discard. Its characteristics are
    /// undefined when it went to the library unrevealed (CR 701.9c).
    pub(super) fn discard_card_result_entry(
        &self,
        receipt: &DiscardReceipt,
        entry: &crate::state::CardResultEntry,
    ) -> crate::state::DiscardCardResultEntry {
        let hidden = receipt.destination == Zone::Library && receipt.known_card_id.is_none();
        let definition = self
            .state
            .objects
            .get(&receipt.object_id)
            .and_then(|object| self.registry.get(&object.card_id));
        crate::state::DiscardCardResultEntry {
            affected_player: receipt.player,
            knowledge: match definition {
                Some(definition) if !hidden => crate::state::DiscardCardKnowledge::Known {
                    types: entry.matched_card_types.clone(),
                    mana_value: definition.mana_value_outside_stack(),
                },
                _ => crate::state::DiscardCardKnowledge::UnknownHidden,
            },
        }
    }

    /// Commit one card of a semantic discard action without publishing trigger events. Callers
    /// performing a multi-card action collect receipts and publish one batch per player through
    /// [`Self::fire_discard_batches`], so a single instruction triggers "one or more cards" once.
    pub(super) fn commit_discard_to(
        &mut self,
        player: PlayerId,
        object_id: ObjectId,
        cause: DiscardCause,
        destination: Zone,
        revealed: bool,
    ) -> Result<(String, rv1::RuledEvent, DiscardReceipt), EngineError> {
        let object = self
            .state
            .objects
            .get(&object_id)
            .ok_or(EngineError::Illegal("discarded card object not found"))?;
        if object.owner != player || object.zone != Zone::Hand {
            return Err(EngineError::Illegal(
                "discarded card is not in its owner's hand",
            ));
        }
        let madness = self.madness_ability(object_id);
        let card_id = object.card_id.clone();
        let name = object_display_name(&self.state, self.registry, object_id);
        let before_generation = self
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        resolution::move_object_to_zone(
            &mut self.state,
            self.registry,
            object_id,
            destination,
            None,
        )?;
        // A replacement can still change where the card goes (CR 614.6): Leyline of the Void
        // exiles it instead. It was discarded all the same, and is found where it went.
        let committed = self
            .state
            .objects
            .get(&object_id)
            .map_or(destination, |object| object.zone);
        let receipt = DiscardReceipt {
            player,
            object_id,
            before_generation,
            after_generation: self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            destination: committed,
            cause,
            known_card_id: (revealed || matches!(committed, Zone::Graveyard | Zone::Exile))
                .then_some(card_id),
            known_colors: None,
        };
        self.state
            .turn_history
            .current
            .discarded_cards
            .push((object_id, receipt.after_generation));
        // CR 702.35a: madness's own replacement chose exile.
        if destination == Zone::Exile {
            if let Some(cost) = madness {
                self.stage_madness_trigger(player, object_id, before_generation, cost);
            }
        }
        let destination = match committed {
            Zone::Graveyard => rv1::permanent_moved::Destination::Graveyard,
            Zone::Exile => rv1::permanent_moved::Destination::Exile,
            Zone::Library => rv1::permanent_moved::Destination::Library,
            _ => unreachable!("discard destination is engine-authored"),
        };
        Ok((
            name,
            resolution::permanent_moved_event(&self.state, object_id, player, destination),
            receipt,
        ))
    }

    /// Commit one card of a semantic discard action, choosing the madness-aware destination
    /// without publishing trigger events. `revealed` marks an already-public selection.
    pub(super) fn commit_discard(
        &mut self,
        affected_player: PlayerId,
        object_id: ObjectId,
        cause: DiscardCause,
        revealed: bool,
    ) -> Result<(String, rv1::RuledEvent, DiscardReceipt), EngineError> {
        let destination = if self.madness_ability(object_id).is_some() {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        self.commit_discard_to(affected_player, object_id, cause, destination, revealed)
    }

    /// Publish the completed semantic discard actions of one instruction or turn-based action.
    /// Receipts are grouped per discarding player, in commit order, so each player's batch
    /// triggers "one or more cards" exactly once (CR 603.2c) while per-card observers see every
    /// card. Cards replaced to a hidden zone still count; the count is never re-derived from a
    /// destination zone's contents.
    pub(super) fn fire_discard_batches(
        &mut self,
        receipts: Vec<(PlayerId, Vec<DiscardReceipt>)>,
        out: &mut Vec<rv1::RuledEvent>,
    ) -> Vec<DiscardBatch> {
        let batches = self.discard_batches(receipts);
        if !batches.is_empty() {
            self.fire_triggers(
                &batches
                    .iter()
                    .cloned()
                    .map(GameEvent::Discarded)
                    .collect::<Vec<_>>(),
                out,
            );
        }
        batches
    }

    /// One batch per discarding player, with what observers may know about each card.
    pub(super) fn discard_batches(
        &self,
        mut receipts: Vec<(PlayerId, Vec<DiscardReceipt>)>,
    ) -> Vec<DiscardBatch> {
        // CR 603.10: capture the destination object's color after the whole discard event and
        // before dispatch. An unrevealed hidden destination has undefined characteristics
        // (CR 701.9c); a stale object must not supply a later incarnation's color.
        for (player, cards) in &mut receipts {
            for receipt in cards {
                let current = receipt.known_card_id.as_ref().is_some_and(|card_id| {
                    receipt.player == *player
                        && self
                            .state
                            .objects
                            .get(&receipt.object_id)
                            .is_some_and(|object| {
                                object.owner == receipt.player
                                    && object.zone == receipt.destination
                                    && &object.card_id == card_id
                            })
                        && self
                            .state
                            .zone_change_generation
                            .get(&receipt.object_id)
                            .copied()
                            .unwrap_or(0)
                            == receipt.after_generation
                });
                receipt.known_colors = current
                    .then(|| {
                        self.characteristics(receipt.object_id)
                            .map(|value| value.colors)
                    })
                    .flatten();
            }
        }
        receipts
            .into_iter()
            .filter_map(|(player, cards)| {
                (!cards.is_empty()).then_some(DiscardBatch { player, cards })
            })
            .collect()
    }
}

use super::events::{ev_log, finish_with_events};
use super::replacement::PendingReplacementEvent;
use crate::state::{PendingDiscardBatch, ProposedDiscard};

impl GameEngine {
    fn player_has_discard_static(
        &self,
        predicate: impl Fn(&StaticAbilityDef, PlayerId) -> bool,
    ) -> bool {
        self.state
            .players
            .iter()
            .flat_map(|p| p.battlefield.iter().copied())
            .any(|oid| {
                self.controller_of(oid).is_some_and(|controller| {
                    self.printed_static_source_available(oid)
                        && self
                            .active_static_ability_definitions(oid)
                            .iter()
                            .any(|ability| predicate(ability, controller))
                })
            })
    }

    pub(super) fn has_discard_library_replacement(&self, player: PlayerId) -> bool {
        self.player_has_discard_static(|a, controller| {
            controller == player && matches!(a, StaticAbilityDef::DiscardToLibrary)
        })
    }

    pub(super) fn maximum_hand_size(&self, player: PlayerId) -> usize {
        use tricerules_card_model::primitives::MaximumHandSizeRule;

        // CR 613.11 applies effects that modify game rules in timestamp order, and CR 613.7a
        // gives each static ability's effect its source's timestamp even when its condition
        // begins to apply later. Each rule sets the maximum, so the latest applicable one wins:
        // a later Reliquary Tower removes Winter's limit, while a later Winter replaces the
        // Tower's for as long as Delirium holds.
        let mut effects = Vec::new();
        if let Some(timestamp) = self
            .state
            .player_idx(player)
            .and_then(|index| self.state.players[index].no_maximum_hand_size_since)
        {
            effects.push((
                timestamp,
                0,
                MaximumHandSizeRule::Unlimited,
                self.static_source_condition_context(0, player),
            ));
        }
        for oid in self
            .state
            .players
            .iter()
            .flat_map(|participant| participant.battlefield.iter().copied())
        {
            let Some(controller) = self.controller_of(oid) else {
                continue;
            };
            for ability in self.applying_layer_free_static_definitions(oid) {
                let StaticAbilityDef::MaximumHandSize { players, maximum } = ability else {
                    continue;
                };
                if !super::history::relative_player_set_contains(
                    &self.state,
                    players,
                    controller,
                    player,
                ) {
                    continue;
                }
                let context = self.static_source_condition_context(oid, controller);
                let timestamp = self
                    .state
                    .battlefield_entry_timestamps
                    .get(&oid)
                    .copied()
                    .unwrap_or(0);
                effects.push((timestamp, oid, maximum, context));
            }
        }
        effects.sort_by_key(|(timestamp, oid, _, _)| (*timestamp, *oid));
        effects
            .into_iter()
            .fold(MAX_HAND_SIZE, |current, (_, _, maximum, context)| {
                match maximum {
                    MaximumHandSizeRule::Unlimited => usize::MAX,
                    MaximumHandSizeRule::Fixed(size) => size as usize,
                    // CR 107.1b: a negative computed maximum is zero. A quantity with no live
                    // selected player defines no maximum, so the rule leaves it unchanged.
                    MaximumHandSizeRule::Count(count) => self
                        .condition_quantity(&count, context, None)
                        .map_or(current, |value| {
                            usize::try_from(value.max(0)).unwrap_or(usize::MAX)
                        }),
                }
            })
    }

    pub(super) fn start_discard_replacements(
        &mut self,
        stack: ParkedStackResolution,
        selected: Vec<(PlayerId, ObjectId, DiscardCause)>,
        revealed: bool,
    ) -> Result<RuledEventBatch, EngineError> {
        self.start_discard_replacements_with_completion(
            stack,
            selected,
            revealed,
            crate::state::DiscardCompletion::Ordinary,
        )
    }

    pub(super) fn start_discard_replacements_with_completion(
        &mut self,
        stack: ParkedStackResolution,
        selected: Vec<(PlayerId, ObjectId, DiscardCause)>,
        revealed: bool,
        completion: crate::state::DiscardCompletion,
    ) -> Result<RuledEventBatch, EngineError> {
        let cards = selected
            .into_iter()
            .map(|(player, oid, cause)| ProposedDiscard {
                player,
                cause,
                object: TriggerObjectRef {
                    object_id: oid,
                    zone_change_generation: self
                        .state
                        .zone_change_generation
                        .get(&oid)
                        .copied()
                        .unwrap_or(0),
                    controller_at_event: player,
                },
                destination: None,
            })
            .collect();
        self.continue_discard_batch(
            stack,
            PendingDiscardBatch {
                cards,
                current: 0,
                revealed,
                library_orders: BTreeMap::new(),
                completion,
            },
        )
    }

    pub(super) fn discard_batch_current(&self, batch: &PendingDiscardBatch) -> bool {
        batch.cards.iter().all(|card| {
            let hand_membership = !matches!(
                &batch.completion,
                crate::state::DiscardCompletion::OpponentRound(_)
            ) || (self.state.is_card_object(card.object.object_id)
                && self.state.player_idx(card.player).is_some_and(|index| {
                    self.state.players[index]
                        .hand
                        .contains(&card.object.object_id)
                }));
            hand_membership
                && self
                    .state
                    .objects
                    .get(&card.object.object_id)
                    .is_some_and(|obj| obj.zone == Zone::Hand && obj.owner == card.player)
                && self
                    .state
                    .zone_change_generation
                    .get(&card.object.object_id)
                    .copied()
                    .unwrap_or(0)
                    == card.object.zone_change_generation
        })
    }

    fn discard_order_player(batch: &PendingDiscardBatch) -> Option<PlayerId> {
        batch.cards.iter().find_map(|card| {
            (card.destination == Some(Zone::Library)
                && !batch.library_orders.contains_key(&card.player)
                && batch
                    .cards
                    .iter()
                    .filter(|c| c.player == card.player && c.destination == Some(Zone::Library))
                    .count()
                    > 1)
            .then_some(card.player)
        })
    }

    fn park_discard_batch(
        &mut self,
        stack: ParkedStackResolution,
        batch: PendingDiscardBatch,
        player: PlayerId,
        candidates: Vec<u32>,
        names: Vec<String>,
        ordered: bool,
    ) -> RuledEventBatch {
        let count = if ordered { candidates.len() as u32 } else { 1 };
        let prompt = if ordered {
            "Order discarded cards, top of library first."
        } else {
            "Choose the discard destination."
        }
        .to_string();
        let event = rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 0,
                    candidate_player_ids: Vec::new(),
                    deciding_player_id: player,
                    source_object_id: stack.item.id,
                    prompt_text: prompt.clone(),
                    choice_kind: rv1::ChoiceKind::PrivateReplacement as i32,
                    candidate_object_ids: candidates.clone(),
                    candidate_names: names,
                    min: count,
                    max: count,
                    ordered,
                    ..Default::default()
                },
            )),
        };
        self.state.pending_replacement_event =
            Some(PendingReplacementEvent::Discard(Box::new(batch)));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            player,
            PendingResolutionPresentation {
                source_object_id: stack.item.id,
                candidates,
                min: count,
                max: count,
                ordered,
                unique_names: false,
                prompt,
                choice_kind: rv1::ChoiceKind::PrivateReplacement,
            },
            ResolutionContinuation::DiscardReplacement { stack },
        ));
        finish_with_events(self, vec![event])
    }

    fn continue_discard_batch(
        &mut self,
        stack: ParkedStackResolution,
        mut batch: PendingDiscardBatch,
    ) -> Result<RuledEventBatch, EngineError> {
        if matches!(
            &batch.completion,
            crate::state::DiscardCompletion::OpponentRound(_)
        ) && !self.discard_batch_current(&batch)
        {
            return Err(EngineError::ProgramInvariant(
                "opponent discard batch became stale before reoffer",
            ));
        }
        while batch.current < batch.cards.len() {
            let card = &batch.cards[batch.current];
            if card.cause == DiscardCause::Effect
                && self.has_discard_library_replacement(card.player)
            {
                let name = object_display_name(&self.state, self.registry, card.object.object_id);
                let player = card.player;
                let madness = self.madness_ability(card.object.object_id).is_some();
                return Ok(self.park_discard_batch(
                    stack,
                    batch,
                    player,
                    vec![if madness { 2 } else { 0 }, 1],
                    vec![
                        if madness {
                            format!("Exile {name} (madness)")
                        } else {
                            format!("Discard {name} to graveyard")
                        },
                        format!("Discard {name} to library (Library of Leng)"),
                    ],
                    false,
                ));
            }
            batch.cards[batch.current].destination =
                Some(if self.madness_ability(card.object.object_id).is_some() {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                });
            batch.current += 1;
        }
        if let Some(player) = Self::discard_order_player(&batch) {
            let ids: Vec<_> = batch
                .cards
                .iter()
                .filter(|c| c.player == player && c.destination == Some(Zone::Library))
                .map(|c| c.object.object_id)
                .collect();
            let names = ids
                .iter()
                .map(|oid| object_display_name(&self.state, self.registry, *oid))
                .collect();
            return Ok(self.park_discard_batch(stack, batch, player, ids, names, true));
        }
        if !self.discard_batch_current(&batch) {
            return Err(EngineError::Illegal("discard batch became stale"));
        }
        let mut events = Vec::new();
        // The sacrificed permanents leave in the same event, so read them and the observers first.
        let simultaneous_sacrifice = match &mut batch.completion {
            crate::state::DiscardCompletion::WithSacrifice(sacrifice) => {
                self.retire_stale_sacrifice_choices(sacrifice);
                let cohort = sacrifice
                    .accepted
                    .iter()
                    .map(|selection| selection.object_id)
                    .collect::<Vec<_>>();
                Some((self.prepare_sacrifice(&cohort)?, sacrifice.outcomes()))
            }
            _ => None,
        };
        let mut result = CardResultCohort::default();
        let mut discard_receipts: Vec<(PlayerId, Vec<DiscardReceipt>)> = Vec::new();
        let mut typed_cards = Vec::new();
        for card in &batch.cards {
            let destination = card.destination.expect("all discard destinations chosen");
            let (name, moved, discard_receipt) = self.commit_discard_to(
                card.player,
                card.object.object_id,
                card.cause,
                destination,
                batch.revealed,
            )?;
            events.push(moved);
            let mut receipt = super::payment::card_result_entry(
                &self.state,
                self.registry,
                tricerules_card_model::primitives::CardResultAction::Discard,
                card.player,
                card.object.object_id,
            );
            typed_cards.push(self.discard_card_result_entry(&discard_receipt, &receipt));
            match discard_receipts
                .iter_mut()
                .find(|(player, _)| *player == card.player)
            {
                Some((_, receipts)) => receipts.push(discard_receipt),
                None => discard_receipts.push((card.player, vec![discard_receipt])),
            }
            if destination == Zone::Library && !batch.revealed {
                receipt.matched_card_types.clear();
            }
            result.cards.push(receipt);
            events.push(ev_log(if destination == Zone::Library && !batch.revealed {
                format!(
                    "P{} discards a card to the top of their library.",
                    card.player
                )
            } else {
                format!("P{} discards {name}.", card.player)
            }));
        }
        // Moves use the normal zone funnel, then apply the owner's explicit top-first order.
        for card in &batch.cards {
            if card.destination == Some(Zone::Library) {
                batch
                    .library_orders
                    .entry(card.player)
                    .or_insert_with(|| vec![card.object.object_id]);
            }
        }
        for (player, order) in batch.library_orders {
            let index = self.state.player_idx(player).expect("discard owner exists");
            let library = &mut self.state.players[index].library;
            for oid in order.iter().rev() {
                library.retain(|other| other != oid);
                library.push_front(*oid);
            }
        }
        if let Some((prepared, outcomes)) = simultaneous_sacrifice {
            // The bound card cohort holds the sacrificed permanents; the outcomes cover both.
            let mut results =
                OperationResults::from_value(crate::state::ProgramValue::PlayerOutcomes(outcomes));
            if self.commit_prepared_sacrifice(
                stack.clone(),
                prepared,
                discard_receipts,
                &mut results,
                &mut events,
            )? {
                return Ok(finish_with_events(self, events));
            }
            return self.resume_parked_stack_with_completion(stack, results, events);
        }
        // Keep the per-player semantic discard batches in commit order, and publish them only
        // after every replacement destination and any chosen library order are committed.
        let discard_batches = self.fire_discard_batches(discard_receipts, &mut events);
        if let Some(early_result) = stack.previous_result().discard_result() {
            result.program_discard_result = Some(crate::state::ProgramDiscardResult {
                outcome: early_result.outcome,
                batches: discard_batches,
                cards: typed_cards,
            });
        }
        if let crate::state::DiscardCompletion::OpponentRound(round) = batch.completion {
            let label = self
                .registry
                .get(&stack.item.card_id)
                .map(|definition| definition.name.clone())
                .unwrap_or_else(|| stack.item.card_id.clone());
            self.settle_opponent_discard_round(&round, &label, &mut events)?;
            return self.resume_parked_stack_with_completion(
                stack,
                OperationResults::default(),
                events,
            );
        }
        self.resume_parked_stack_with_completion(stack, result.into(), events)
    }

    /// Continue only the still-uncommitted discard batch that was suspended by an observer
    /// return. Earlier destination decisions and top-order choices remain in the batch; cards do
    /// not move until every required replacement choice is complete.
    pub(super) fn refresh_suspended_program_discard_replacement(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(false);
        };
        let ResolutionContinuation::DiscardReplacement { stack } = &pending.continuation else {
            return Ok(false);
        };
        if stack.program().is_none() {
            return Ok(false);
        }
        let Some(PendingReplacementEvent::Discard(batch)) =
            self.state.pending_replacement_event.take()
        else {
            return Err(EngineError::ProgramInvariant(
                "restored program discard replacement lost its batch",
            ));
        };
        let stack = stack.clone();
        self.state.pending_resolution = None;
        let refreshed = self.continue_discard_batch(stack, *batch)?;
        events.extend(refreshed.events);
        Ok(true)
    }

    pub(super) fn finish_discard_replacement(
        &mut self,
        pending: PendingResolution,
        chosen: &[u32],
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::DiscardReplacement { stack } = &pending.continuation else {
            unreachable!()
        };
        let stack = stack.clone();
        let Some(PendingReplacementEvent::Discard(batch)) =
            self.state.pending_replacement_event.as_ref()
        else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("discard replacement missing"));
        };
        if !self.discard_batch_current(batch) {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("discard replacement became stale"));
        }
        let mut batch = (**batch).clone();
        if batch.current < batch.cards.len() {
            if !self.has_discard_library_replacement(batch.cards[batch.current].player) {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "discard replacement source became stale",
                ));
            }
            batch.cards[batch.current].destination = Some(match chosen[0] {
                1 => Zone::Library,
                2 => Zone::Exile,
                _ => Zone::Graveyard,
            });
            batch.current += 1;
        } else {
            batch
                .library_orders
                .insert(pending.deciding_player, chosen.to_vec());
        }
        self.state.pending_replacement_event = None;
        self.continue_discard_batch(stack, batch)
    }
}

impl GameEngine {
    pub(super) fn madness_ability(&self, oid: ObjectId) -> Option<ManaCost> {
        let object = self.state.objects.get(&oid)?;
        let face = self.registry.get(&object.card_id)?.face(0)?;
        face.static_abilities
            .iter()
            .find_map(|ability| match &ability.definition {
                StaticAbilityDef::Madness { cost } => Some(cost.clone()),
                _ => None,
            })
    }

    fn stage_madness_trigger(
        &mut self,
        player: PlayerId,
        oid: ObjectId,
        before_generation: u64,
        cost: ManaCost,
    ) {
        let object = &self.state.objects[&oid];
        let card_id = object.card_id.clone();
        let static_ability = self
            .registry
            .get(&card_id)
            .unwrap()
            .face(0)
            .unwrap()
            .static_abilities
            .iter()
            .find(|a| matches!(a.definition, StaticAbilityDef::Madness { .. }))
            .unwrap();
        let ability = TriggeredAbilityDef {
            ability_id: static_ability.ability_id.clone(),
            presentation: static_ability.presentation.clone(),
            trigger: TriggerCondition::WhenSelfDies,
            effect: vec![SpellEffectKind::CastMadness { cost }],
            program: None,
            modal: None,
            targeting: None,
            may: false,
            while_condition: None,
            intervening_if: None,
            max_triggers_per_turn: None,
            once_each_turn_action: false,
            triggers_only_once: false,
            source_zone: Default::default(),
        };
        let presentation = super::presentation::presentation_ref(
            self.registry,
            &card_id,
            &self
                .registry
                .get(&card_id)
                .unwrap()
                .face(0)
                .unwrap()
                .face_id,
            [PresentationPathComponent::Ability(
                static_ability.ability_id.clone(),
            )],
            &static_ability.presentation,
            "Madness".into(),
        );
        let trigger = CollectedTrigger {
            captured_spell: None,
            source_label: self.registry.get(&card_id).unwrap().name.clone(),
            source_id: oid,
            card_id,
            face_index: 0,
            source_zone_change: before_generation,
            source_face_change: 0,
            source_fact: None,
            additional_instances: 0,
            caused_by_entering: Vec::new(),
            exiled_group: Vec::new(),
            controller: player,
            ability_index: usize::MAX,
            ability_origin: None,
            presentation: Some(presentation),
            ability_text:
                "Madness - cast this card for its madness cost or put it into your graveyard."
                    .into(),
            ability,
            trigger_context: TriggerContext {
                source_after_zone_change: Some(TriggerObjectRef {
                    object_id: oid,
                    zone_change_generation: self.state.zone_change_generation[&oid],
                    controller_at_event: player,
                }),
                ..Default::default()
            },
        };
        self.stage_triggers(vec![trigger]);
    }

    /// A cast permission exists only while this exact resolution continuation is parked.
    pub(super) fn special_cast_permission(
        &self,
        player: PlayerId,
    ) -> Option<crate::state::ActiveExilePlayPermission> {
        let pending = self.state.pending_resolution.as_ref()?;
        if pending.deciding_player != player {
            return None;
        }
        let ResolutionContinuation::SpecialCast {
            stack,
            exiled,
            face_index,
            cost,
            permission_scope,
            max_face_mana_value,
            ..
        } = &pending.continuation
        else {
            return None;
        };
        Some(crate::state::ActiveExilePlayPermission {
            group_id: stack.item.id as u64,
            player_id: player,
            source_label: pending.presentation.prompt.clone(),
            object_id: exiled.object_id,
            zone_change_generation: exiled.zone_change_generation,
            scope: permission_scope.unwrap_or(ExilePlayPermissionScope::CastFace(*face_index)),
            max_face_mana_value: *max_face_mana_value,
            cast_cost: crate::state::ExilePermissionCastCost::AlternativeManaCost(cost.clone()),
            origin: crate::state::ExilePlayPermissionOrigin::Effect,
            available_after_turn_instance: None,
            expires: None,
            mana: Default::default(),
        })
    }

    pub(super) fn special_cast_method(&self, player: PlayerId) -> Option<SpellCastMethod> {
        let pending = self.state.pending_resolution.as_ref()?;
        if pending.deciding_player != player {
            return None;
        }
        match pending.continuation {
            ResolutionContinuation::SpecialCast { method, .. } => Some(method),
            ResolutionContinuation::FreeSpellCast { .. } => Some(SpellCastMethod::WithoutManaCost),
            _ => None,
        }
    }
}

impl GameEngine {
    pub(super) fn card_result_generation(&self, entry: &CardResultEntry) -> u64 {
        if entry.action == tricerules_card_model::primitives::CardResultAction::Discard {
            self.discarded_card_generation(entry.object_id, entry.zone_change_generation)
        } else {
            entry.zone_change_generation
        }
    }

    /// CR 400.7k: the incarnation a reference to a discarded card finds. Declining a madness cast
    /// moves the card on to a graveyard, where the reference still finds it.
    fn discarded_card_generation(&self, object_id: ObjectId, discarded: u64) -> u64 {
        self.state
            .discard_reference_successors
            .get(&(object_id, discarded))
            .copied()
            .unwrap_or(discarded)
    }

    /// CR 702.187b: "you discarded this card this turn". A card that has since changed zones is a
    /// new object with no memory of the discard (CR 400.7).
    pub(super) fn card_was_discarded_this_turn(&self, object_id: ObjectId) -> bool {
        let generation = self.payment_object_ref(object_id).zone_change_generation;
        self.state.turn_history.current.discarded_cards.iter().any(
            |&(discarded, discarded_generation)| {
                discarded == object_id
                    && self.discarded_card_generation(discarded, discarded_generation) == generation
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hand_size_effects_entering_in_one_command_follow_entry_order_not_object_id() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            61_371,
            &[0, 1],
            20,
            Some(vec![vec!["island".into(); 20], vec!["forest".into(); 20]]),
            true,
        )
        .unwrap();
        let mut ids = e.state.players[0]
            .hand
            .iter()
            .chain(e.state.players[0].library.iter())
            .copied()
            .collect::<Vec<_>>();
        ids.sort_unstable();
        let toad = ids[0];
        let folio = ids[1];
        e.state.objects.get_mut(&toad).unwrap().card_id = "twenty-toed_toad".into();
        e.state.objects.get_mut(&folio).unwrap().card_id = "folio_of_fancies".into();
        resolution::move_object_to_zone(
            &mut e.state,
            e.registry,
            folio,
            Zone::Battlefield,
            Some(0),
        )
        .unwrap();
        resolution::move_object_to_zone(&mut e.state, e.registry, toad, Zone::Battlefield, Some(0))
            .unwrap();
        assert_eq!(e.maximum_hand_size(0), 20);
        assert!(
            e.state.battlefield_entry_timestamps[&folio]
                < e.state.battlefield_entry_timestamps[&toad]
        );
    }
    #[test]
    fn issue_197_uncast_madness_preserves_only_the_discard_reference() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            19710,
            &[0, 1],
            20,
            Some(vec![
                vec!["fiery_temper".into(); 20],
                vec!["forest".into(); 20],
            ]),
            true,
        )
        .unwrap();
        e.state.turn_step = TurnStep::Main1;
        e.state.active_player_idx = 0;
        e.state.priority_idx = 0;
        let oid = e.state.players[0].hand[0];
        resolution::perform_discard(&mut e, 0, oid, DiscardCause::Cost, &mut Vec::new()).unwrap();
        let receipt = super::super::payment::card_result_entry(
            &e.state,
            e.registry,
            tricerules_card_model::primitives::CardResultAction::Discard,
            0,
            oid,
        );
        let exile_generation = receipt.zone_change_generation;
        e.flush_staged_triggers(&mut vec![]);
        let pass = rv1::RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {})),
        };
        e.apply_scenario_command(0, &pass).unwrap();
        e.apply_scenario_command(1, &pass).unwrap();
        e.submit_resolution_choice(
            0,
            &rv1::SubmitResolutionChoice {
                decision: rv1::ResolutionChoiceDecision::Decline as i32,
                ..Default::default()
            },
        )
        .unwrap();
        let grave_generation = e.state.zone_change_generation[&oid];
        assert_eq!(grave_generation, exile_generation + 1);
        assert_eq!(
            e.card_result_generation(&receipt),
            grave_generation,
            "CR 400.7k follows an uncast madness card to its public destination"
        );
        let mut ordinary = receipt.clone();
        ordinary.action = tricerules_card_model::primitives::CardResultAction::Exile;
        assert_eq!(
            e.card_result_generation(&ordinary),
            exile_generation,
            "ordinary references are not rebound"
        );
        resolution::move_object_to_zone(&mut e.state, e.registry, oid, Zone::Exile, None).unwrap();
        resolution::move_object_to_zone(&mut e.state, e.registry, oid, Zone::Graveyard, None)
            .unwrap();
        assert_ne!(
            e.card_result_generation(&receipt),
            e.state.zone_change_generation[&oid],
            "another zone change ends the exception"
        );
    }
    #[test]
    fn issue_197_madness_countering_and_new_incarnations_leave_the_card_exiled() {
        for countered in [true, false] {
            let mut e = GameEngine::new(
                tricerules_cards::registry::global(),
                19711,
                &[0, 1],
                20,
                Some(vec![
                    vec!["fiery_temper".into(); 20],
                    vec!["forest".into(); 20],
                ]),
                true,
            )
            .unwrap();
            e.state.turn_step = TurnStep::Main1;
            e.state.active_player_idx = 0;
            e.state.priority_idx = 0;
            let oid = e.state.players[0].hand[0];
            resolution::perform_discard(&mut e, 0, oid, DiscardCause::Effect, &mut Vec::new())
                .unwrap();
            e.flush_staged_triggers(&mut vec![]);
            assert_eq!(e.state.stack.len(), 1);
            let trigger = e.state.stack[0].id;
            if countered {
                resolution::counter_stack_object(&mut e, trigger, "counter madness", &mut vec![])
                    .unwrap();
            } else {
                resolution::move_object_to_zone(
                    &mut e.state,
                    e.registry,
                    oid,
                    Zone::Graveyard,
                    None,
                )
                .unwrap();
                resolution::move_object_to_zone(&mut e.state, e.registry, oid, Zone::Exile, None)
                    .unwrap();
                let pass = rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {})),
                };
                e.apply_scenario_command(0, &pass).unwrap();
                e.apply_scenario_command(1, &pass).unwrap();
            }
            assert!(e.state.pending_resolution.is_none());
            assert!(e.state.stack.is_empty());
            assert_eq!(e.state.objects[&oid].zone, Zone::Exile);
            assert!(e.state.active_exile_play_permissions.is_empty());
            assert!(e.state.discard_reference_successors.is_empty());
        }
    }

    #[test]
    fn issue_197_direct_hand_moves_are_not_discards() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            19712,
            &[0, 1],
            20,
            Some(vec![
                vec!["fiery_temper".into(); 20],
                vec!["forest".into(); 20],
            ]),
            true,
        )
        .unwrap();
        for destination in [Zone::Exile, Zone::Graveyard] {
            let oid = e.state.players[0].hand[0];
            resolution::move_object_to_zone(&mut e.state, e.registry, oid, destination, None)
                .unwrap();
            e.flush_staged_triggers(&mut vec![]);
            assert!(e.state.stack.is_empty());
            assert!(e.state.pending_resolution.is_none());
        }
    }
}
