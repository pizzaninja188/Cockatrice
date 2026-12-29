//! "Each player [may] shuffle their hand and graveyard into their library" (Step Between Worlds,
//! Timetwister). Every choice is made in APNAP order before any card moves (CR 101.4), then all
//! chosen cards move as one owner-zone batch, which keeps the CR 903.9b commander choices.
use super::super::events::{ev_log, finish_with_events};
use super::battlefield_returns::{start_owner_zone_move, CohortMoveProgress, OwnerZoneMove};
use super::*;
use crate::state::{OwnerZoneDestination, PendingHandGraveyardShuffle, StackDeparture};

const BRANCH_LABELS: [&str; 2] = ["Shuffle", "Decline"];

pub(super) fn begin(
    cx: &mut EffectCx<'_>,
    who: PlayerRecipient,
    optional: bool,
) -> Result<EffectOutcome, EngineError> {
    let players = super::player_recipients(cx, who);
    if optional && !players.is_empty() {
        let shuffle = PendingHandGraveyardShuffle {
            stack: cx.parked_stack(),
            spell_label: cx.spell_label.to_owned(),
            players,
            next: 0,
            accepted: Vec::new(),
        };
        publish_choice(cx.engine, shuffle, cx.events)?;
        return Ok(EffectOutcome::Suspended);
    }
    move_now(cx, players, true)
}

/// "Shuffle your graveyard into your library": the hand stays.
pub(super) fn shuffle_graveyard(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    move_now(cx, vec![cx.controller], false)
}

/// "Each player who does": a player with no cards there may still shuffle, so everyone is able.
fn outcomes(asked: &[PlayerId], accepted: &[PlayerId]) -> crate::state::ProgramValue {
    crate::state::ProgramValue::PlayerOutcomes(
        asked
            .iter()
            .map(|&player| crate::state::PlayerOutcome {
                player,
                acted: accepted.contains(&player),
                able: true,
                discarded: Vec::new(),
            })
            .collect(),
    )
}

fn move_now(
    cx: &mut EffectCx<'_>,
    players: Vec<PlayerId>,
    with_hands: bool,
) -> Result<EffectOutcome, EngineError> {
    let outcomes = outcomes(&players, &players);
    cx.effect_result.set(outcomes.clone());
    match move_cards(
        cx.engine,
        cx.parked_stack(),
        cx.spell_label,
        players,
        outcomes,
        with_hands,
        cx.events,
    )? {
        CohortMoveProgress::Committed(_) => Ok(EffectOutcome::Continue),
        CohortMoveProgress::Parked => Ok(EffectOutcome::Suspended),
    }
}

/// Shuffle the graveyards, and `with_hands` the hands, of `players` into their libraries. A player
/// with no such cards still shuffles (CR 701.24d).
fn move_cards(
    engine: &mut GameEngine,
    stack: ParkedStackResolution,
    spell_label: &str,
    players: Vec<PlayerId>,
    outcomes: crate::state::ProgramValue,
    with_hands: bool,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<CohortMoveProgress, EngineError> {
    let mut object_ids = Vec::new();
    for player in &players {
        let index = engine
            .state
            .player_idx(*player)
            .ok_or(EngineError::UnknownPlayer(*player))?;
        let player = &engine.state.players[index];
        // A resolving spell is still on the stack (CR 608.2n), so it never moves with them.
        object_ids.extend(
            player
                .hand
                .iter()
                .filter(|_| with_hands)
                .chain(&player.graveyard)
                .copied()
                .filter(|object_id| {
                    *object_id != stack.item.id || stack.item.ability_text.is_some()
                }),
        );
    }
    start_owner_zone_move(
        engine,
        OwnerZoneMove {
            battlefield_candidates: Vec::new(),
            completion: OperationResults::from_value(outcomes),
            stack,
            spell_label: spell_label.to_owned(),
            object_ids,
            destination: OwnerZoneDestination::Library(
                tricerules_card_model::primitives::LibraryPlacement::Shuffle,
            ),
            library_owners: players,
            stack_departure: StackDeparture::Removed,
        },
        events,
    )
}

fn publish_choice(
    engine: &mut GameEngine,
    shuffle: PendingHandGraveyardShuffle,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<(), EngineError> {
    let player = *shuffle
        .players
        .get(shuffle.next)
        .ok_or(EngineError::ProgramInvariant(
            "hand and graveyard shuffle has no player to ask",
        ))?;
    let prompt = format!(
        "P{player}: shuffle your hand and graveyard into your library ({})?",
        shuffle.spell_label
    );
    let source_object_id = shuffle.stack.item.id;
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                deciding_player_id: player,
                source_object_id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::ResolutionBranch as i32,
                resolution_branches: BRANCH_LABELS
                    .into_iter()
                    .enumerate()
                    .map(|(branch_index, label)| rv1::ResolutionBranchOption {
                        branch_index: branch_index as u32,
                        label: label.into(),
                        selectable: true,
                        ..Default::default()
                    })
                    .collect(),
                min: 1,
                max: 1,
                ..Default::default()
            },
        )),
    });
    events.push(ev_log(prompt.clone()));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        player,
        PendingResolutionPresentation {
            source_object_id,
            candidates: Vec::new(),
            min: 1,
            max: 1,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: rv1::ChoiceKind::ResolutionBranch,
        },
        ResolutionContinuation::HandGraveyardShuffle {
            pending: Box::new(shuffle),
        },
    ));
    Ok(())
}

impl GameEngine {
    pub(in crate::engine) fn finish_hand_graveyard_shuffle_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::HandGraveyardShuffle { pending: shuffle } =
            &pending.continuation
        else {
            unreachable!("hand and graveyard shuffle continuation")
        };
        let mut shuffle = shuffle.as_ref().clone();
        let clean = answer.chosen_object_ids.is_empty()
            && answer.chosen_player_ids.is_empty()
            && answer.cast_spell.is_none()
            && answer.chosen_combat_defender.is_none()
            && answer.payment.is_none()
            && answer.restricted_mana.is_empty()
            && answer.spell_cast_announcement.is_none();
        if !clean
            || decision != rv1::ResolutionChoiceDecision::SelectBranch
            || answer.selected_branch_index as usize >= BRANCH_LABELS.len()
            || shuffle.players.get(shuffle.next) != Some(&pending.deciding_player)
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "hand and graveyard shuffle answer is stale or invalid",
            ));
        }
        let player = pending.deciding_player;
        let accepts = answer.selected_branch_index == 0;
        if accepts {
            shuffle.accepted.push(player);
        }
        shuffle.next += 1;
        let mut events = vec![ev_log(format!(
            "P{player} {} their hand and graveyard into their library.",
            if accepts {
                "will shuffle"
            } else {
                "declines to shuffle"
            }
        ))];
        let result = self.advance_hand_graveyard_shuffle(shuffle, &mut events);
        match result {
            Ok(None) => Ok(finish_with_events(self, events)),
            Ok(Some((stack, completion))) => {
                self.resume_parked_stack_with_completion(stack, completion, events)
            }
            Err(error) => {
                self.state.pending_resolution = Some(pending);
                Err(error)
            }
        }
    }

    /// Ask the next surviving player, or move every accepting survivor's cards. `Some` is the
    /// completed instruction and its result; `None` means another choice is parked.
    fn advance_hand_graveyard_shuffle(
        &mut self,
        mut shuffle: PendingHandGraveyardShuffle,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<(ParkedStackResolution, OperationResults)>, EngineError> {
        let live = |engine: &Self, player: PlayerId| {
            engine
                .state
                .player_idx(player)
                .is_some_and(|index| !engine.state.players[index].has_lost)
        };
        while let Some(&player) = shuffle.players.get(shuffle.next) {
            if live(self, player) {
                publish_choice(self, shuffle, events)?;
                return Ok(None);
            }
            shuffle.next += 1;
        }
        shuffle.accepted.retain(|player| live(self, *player));
        let outcomes = outcomes(&shuffle.players, &shuffle.accepted);
        let completion = OperationResults::from_value(outcomes.clone());
        match move_cards(
            self,
            shuffle.stack,
            &shuffle.spell_label,
            shuffle.accepted,
            outcomes,
            true,
            events,
        )? {
            CohortMoveProgress::Committed(stack) => Ok(Some((*stack, completion))),
            CohortMoveProgress::Parked => Ok(None),
        }
    }

    /// CR 800.4f, 608.2m: a departed player makes no choice and shuffles nothing, while the
    /// instruction that already began finishes for everyone else.
    pub(in crate::engine) fn refresh_hand_graveyard_shuffle_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return Ok(());
        };
        let ResolutionContinuation::HandGraveyardShuffle { pending: shuffle } =
            &pending.continuation
        else {
            return Ok(());
        };
        let decider_is_live = self
            .state
            .player_idx(pending.deciding_player)
            .is_some_and(|index| !self.state.players[index].has_lost);
        if decider_is_live {
            return Ok(());
        }
        let shuffle = shuffle.as_ref().clone();
        self.state.pending_resolution = None;
        if let Some((stack, completion)) = self.advance_hand_graveyard_shuffle(shuffle, events)? {
            let completed = self.resume_parked_stack_with_completion(
                stack,
                completion,
                std::mem::take(events),
            )?;
            *events = completed.events;
        }
        Ok(())
    }
}
