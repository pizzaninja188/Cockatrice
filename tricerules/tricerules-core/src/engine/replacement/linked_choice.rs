//! CR 614.12 / 607.2d: making an "as this permanent enters, choose a [quality]" choice.
//!
//! Every quality shares one prompt, answer, stale-answer check and departure path. A quality adds
//! only its options and labels here, its value in [`LinkedChoiceValue`], and the way a shared
//! filter reads that value in `engine::linked_choices`.
use super::*;
use crate::state::{LinkedChoiceKey, LinkedChoiceOptions, LinkedChoiceValue};
use tricerules_card_model::{
    primitives::{LinkedChoiceQuality, Parity},
    Color, CREATURE_TYPES,
};

/// The object of "choose ...", for prompts and replacement labels.
pub(super) fn quality_noun(quality: LinkedChoiceQuality) -> &'static str {
    match quality {
        LinkedChoiceQuality::Opponent => "an opponent",
        LinkedChoiceQuality::CreatureType => "a creature type",
        LinkedChoiceQuality::Color => "a color",
        LinkedChoiceQuality::ManaValueParity => "odd or even",
    }
}

impl LinkedChoiceOptions {
    fn quality(&self) -> LinkedChoiceQuality {
        match self {
            Self::Opponent(_) => LinkedChoiceQuality::Opponent,
            Self::CreatureType => LinkedChoiceQuality::CreatureType,
            Self::Color => LinkedChoiceQuality::Color,
            Self::ManaValueParity => LinkedChoiceQuality::ManaValueParity,
        }
    }

    fn prompt(&self) -> String {
        format!(
            "Choose {} as this permanent enters.",
            quality_noun(self.quality())
        )
    }

    /// Every option in branch-index order.
    fn values(&self) -> Vec<LinkedChoiceValue> {
        match self {
            Self::Opponent(players) => players
                .iter()
                .copied()
                .map(LinkedChoiceValue::Opponent)
                .collect(),
            Self::CreatureType => CREATURE_TYPES
                .iter()
                .map(|name| LinkedChoiceValue::CreatureType((*name).to_owned()))
                .collect(),
            Self::Color => Color::ALL
                .into_iter()
                .map(LinkedChoiceValue::Color)
                .collect(),
            Self::ManaValueParity => Parity::ALL
                .into_iter()
                .map(LinkedChoiceValue::ManaValueParity)
                .collect(),
        }
    }
}

fn branch_label(value: &LinkedChoiceValue) -> String {
    match value {
        LinkedChoiceValue::Color(color) => format!("{color:?}"),
        LinkedChoiceValue::ManaValueParity(parity) => format!("{parity:?}"),
        other => other.label(),
    }
}

impl GameEngine {
    /// The linked choice `effect_id` makes for the entering permanent, made already or not.
    pub(super) fn entry_linked_choice_key(
        &self,
        event: &BattlefieldEntryEvent,
        effect_id: &EntryReplacementEffectId,
    ) -> Option<(LinkedChoiceQuality, LinkedChoiceKey)> {
        let EntryReplacementEffectId::Intrinsic {
            object_id,
            copy_revision,
            ability_index,
        } = effect_id
        else {
            return None;
        };
        let object = self.state.objects.get(object_id)?;
        if *object_id != event.object_id || object.copy_revision != *copy_revision {
            return None;
        }
        let face = self.battlefield_entry_face(event)?;
        let StaticAbilityDef::AsEntersChoose { quality, link_id } =
            &face.static_abilities.get(*ability_index)?.definition
        else {
            return None;
        };
        let key = self.linked_choice_key(*object_id, event.face_index, &face, link_id)?;
        Some((*quality, key))
    }

    /// The choice this effect still has to ask for. `None` once it is made, and when no option
    /// is legal: CR 609.3 then lets the permanent enter with no choice.
    pub(super) fn entry_needed_linked_choice(
        &self,
        event: &BattlefieldEntryEvent,
        effect_id: &EntryReplacementEffectId,
    ) -> Option<(LinkedChoiceKey, LinkedChoiceOptions)> {
        let (quality, key) = self.entry_linked_choice_key(event, effect_id)?;
        if event.linked_choices.iter().any(|record| record.key == key) {
            return None;
        }
        let options = match quality {
            LinkedChoiceQuality::Opponent => LinkedChoiceOptions::Opponent(
                self.state
                    .players
                    .iter()
                    .map(|player| player.id)
                    .filter(|player| self.entry_opponent_is_live(event, *player))
                    .collect(),
            ),
            LinkedChoiceQuality::CreatureType => LinkedChoiceOptions::CreatureType,
            LinkedChoiceQuality::Color => LinkedChoiceOptions::Color,
            LinkedChoiceQuality::ManaValueParity => LinkedChoiceOptions::ManaValueParity,
        };
        (!options.values().is_empty()).then_some((key, options))
    }

    fn entry_opponent_is_live(&self, event: &BattlefieldEntryEvent, player: PlayerId) -> bool {
        self.state
            .player_idx(player)
            .is_some_and(|index| !self.state.players[index].has_lost)
            && self
                .state
                .are_opponents(event.destination_controller, player)
    }

    fn linked_choice_is_selectable(
        &self,
        event: &BattlefieldEntryEvent,
        value: &LinkedChoiceValue,
    ) -> bool {
        match value {
            LinkedChoiceValue::Opponent(player) => self.entry_opponent_is_live(event, *player),
            LinkedChoiceValue::CreatureType(_)
            | LinkedChoiceValue::Color(_)
            | LinkedChoiceValue::ManaValueParity(_) => true,
        }
    }

    /// The parked prompt still belongs to this exact entrant, zone, incarnation and ability.
    fn entry_linked_choice_is_current(
        &self,
        event: &BattlefieldEntryEvent,
        effect_id: &EntryReplacementEffectId,
        key: &LinkedChoiceKey,
        entering_zone: Zone,
        entering_generation: u64,
    ) -> bool {
        self.state
            .objects
            .get(&event.object_id)
            .is_some_and(|object| object.zone == entering_zone)
            && self
                .state
                .zone_change_generation
                .get(&event.object_id)
                .copied()
                .unwrap_or(0)
                == entering_generation
            && self
                .entry_linked_choice_key(event, effect_id)
                .is_some_and(|(_, current)| current == *key)
    }

    fn entry_linked_choice_event(
        &self,
        event: &BattlefieldEntryEvent,
        options: &LinkedChoiceOptions,
    ) -> rv1::RuledEvent {
        rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 0,
                    deciding_player_id: event.destination_controller,
                    source_object_id: event.object_id,
                    prompt_text: options.prompt(),
                    choice_kind: rv1::ChoiceKind::ResolutionBranch as i32,
                    min: 1,
                    max: 1,
                    resolution_branches: options
                        .values()
                        .iter()
                        .enumerate()
                        .map(|(index, value)| rv1::ResolutionBranchOption {
                            branch_index: index as u32,
                            label: branch_label(value),
                            selectable: self.linked_choice_is_selectable(event, value),
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                },
            )),
        }
    }

    pub(super) fn park_entry_linked_choice(
        &mut self,
        item: StackItem,
        event: BattlefieldEntryEvent,
        completion: BattlefieldEntryCompletion,
        effect_id: EntryReplacementEffectId,
        (key, options): (LinkedChoiceKey, LinkedChoiceOptions),
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        events.push(self.entry_linked_choice_event(&event, &options));
        let continuation = ResolutionContinuation::EntryLinkedChoice {
            stack: ParkedStackResolution::dedicated(item),
            effect_id,
            entering_zone: self.state.objects[&event.object_id].zone,
            entering_generation: key.source_zone_change,
            key,
            options: options.clone(),
        };
        self.park_entry_branch(event, completion, options.prompt(), 1, continuation);
    }

    pub(in crate::engine) fn finish_entry_linked_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::EntryLinkedChoice {
            stack,
            effect_id,
            key,
            entering_zone,
            entering_generation,
            options,
        } = pending.continuation.clone()
        else {
            return Err(EngineError::Illegal(
                "as-enters choice continuation missing",
            ));
        };
        let entry = match &self.state.pending_replacement_event {
            Some(PendingReplacementEvent::BattlefieldEntry(entry)) => Some((**entry).clone()),
            _ => None,
        };
        let value = options
            .values()
            .into_iter()
            .nth(answer.selected_branch_index as usize);
        let well_formed = decision == rv1::ResolutionChoiceDecision::SelectBranch
            && answer.chosen_object_ids.is_empty()
            && answer.chosen_player_ids.is_empty()
            && answer.payment.is_none()
            && answer.restricted_mana.is_empty()
            && answer.cast_spell.is_none()
            && answer.spell_cast_announcement.is_none()
            && answer.chosen_combat_defender.is_none();
        let (Some(mut entry), Some(value), true) = (entry, value, well_formed) else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "as-enters choice is malformed or stale",
            ));
        };
        if !self.entry_linked_choice_is_current(
            &entry.event,
            &effect_id,
            &key,
            entering_zone,
            entering_generation,
        ) || entry
            .event
            .linked_choices
            .iter()
            .any(|record| record.key == key)
            || !self.linked_choice_is_selectable(&entry.event, &value)
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "as-enters choice is malformed or stale",
            ));
        }
        self.state.pending_replacement_event = None;
        let events = vec![ev_log(format!(
            "P{} chooses {} for this permanent.",
            entry.event.destination_controller,
            value.label()
        ))];
        entry
            .event
            .linked_choices
            .push(LinkedChoiceRecord { key, value });
        self.apply_entry_replacement(&mut entry.event, effect_id);
        self.resume_battlefield_entry_after_choice(pending, stack, entry, events)
    }

    pub(in crate::engine) fn refresh_entry_linked_choice_departure(
        &mut self,
        departed_objects: &HashSet<ObjectId>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(pending) = self.state.pending_resolution.clone() else {
            return Ok(());
        };
        let ResolutionContinuation::EntryLinkedChoice {
            stack,
            effect_id,
            key,
            entering_zone,
            entering_generation,
            options,
        } = pending.continuation.clone()
        else {
            return Ok(());
        };
        let Some(PendingReplacementEvent::BattlefieldEntry(entry)) =
            self.state.pending_replacement_event.as_ref()
        else {
            return Ok(());
        };
        let mut entry = (**entry).clone();
        if let BattlefieldEntryCompletion::ZoneEntryBatch(batch) = &mut entry.completion {
            self.reconcile_departed_zone_entry_members(batch, departed_objects);
        }
        self.state.pending_replacement_event = Some(PendingReplacementEvent::BattlefieldEntry(
            Box::new(entry.clone()),
        ));
        let decider_is_live = self
            .state
            .player_idx(pending.deciding_player)
            .is_some_and(|index| !self.state.players[index].has_lost);
        if !decider_is_live
            || !self.entry_linked_choice_is_current(
                &entry.event,
                &effect_id,
                &key,
                entering_zone,
                entering_generation,
            )
        {
            // CR 800.4a/609.3: owner departure can remove an entrant while its surviving
            // controller's outer spell is resolving. Skip that entry, preserving its tail.
            self.state.pending_resolution = None;
            self.state.pending_replacement_event = None;
            let batch =
                self.finish_abandoned_entry_after_departure(stack, entry, departed_objects)?;
            events.extend(batch.events);
            return Ok(());
        }
        if options
            .values()
            .iter()
            .any(|value| self.linked_choice_is_selectable(&entry.event, value))
        {
            // Player departure clears the relay's cached prompt. Reproject the still-current
            // mandatory choice so a reconnecting decider receives the original entry decision.
            events.push(self.entry_linked_choice_event(&entry.event, &options));
            return Ok(());
        }
        // CR 609.3: impossible mandatory designation does not strand an entry transaction.
        let pending = self.state.pending_resolution.take().unwrap();
        self.state.pending_replacement_event = None;
        self.apply_entry_replacement(&mut entry.event, effect_id);
        match self.advance_or_park_battlefield_entry(
            stack.item.clone(),
            entry.event,
            entry.completion.clone(),
            events,
        ) {
            BattlefieldEntryProgress::Parked => self.transfer_entry_choice_resume(&stack),
            BattlefieldEntryProgress::Skipped(event) => {
                events.extend(
                    self.finish_skipped_battlefield_entry(
                        stack,
                        *event,
                        entry.completion,
                        Vec::new(),
                    )?
                    .events,
                );
            }
            BattlefieldEntryProgress::Ready(event) => {
                let batch = self.complete_pending_battlefield_entry(
                    pending,
                    *event,
                    entry.completion,
                    Vec::new(),
                )?;
                events.extend(batch.events);
            }
        }
        Ok(())
    }
}
