//! Turning a face-down permanent face up (CR 708.8). The special action (CR 116.2b, via
//! `execute_turn_face_up`) and spell or ability effects (`SpellEffectKind::TurnFaceUp`: Break
//! Open, Ixidor, Skirk Alarmist) differ only in who may start the change and what they pay; the
//! change itself is this one transition, so prohibitions, CR 701.40g/701.58g and the new
//! timestamp apply to every route alike.

use super::*;

/// What happened when something tried to turn a permanent face up.
#[derive(Clone)]
pub(super) enum FaceUpOutcome {
    /// The permanent is now face up with its normal characteristics. The caller passes every
    /// object its instruction or action turned up to `finish_turning_face_up`.
    TurnedFaceUp(TriggerObjectRef),
    /// CR 701.40g / 701.58g: a manifested or cloaked instant or sorcery card is revealed and
    /// stays face down.
    RevealedAndLeftFaceDown,
    /// Nothing changed: the object is not a face-down permanent, or a static ability says it
    /// can't be turned face up (CR 101.2).
    Unchanged,
}

impl GameEngine {
    /// Turn `object_id` face up if the rules let anything do so. Route-specific legality, such
    /// as the special action's mana cost and creature-card requirement (CR 701.40b), is the
    /// caller's; this owns what every route shares. Emits `FaceChanged` (or the reveal of
    /// CR 701.40g) into `events` and refreshes combat for a permanent that stopped being a
    /// creature.
    pub(super) fn turn_permanent_face_up(
        &mut self,
        object_id: ObjectId,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> FaceUpOutcome {
        let Some(object) = self.state.objects.get(&object_id) else {
            return FaceUpOutcome::Unchanged;
        };
        if object.zone != Zone::Battlefield || !object.face_down {
            return FaceUpOutcome::Unchanged;
        }
        if self.permanent_change_prohibited(object_id, ProhibitedPermanentChange::TurnFaceUp) {
            return FaceUpOutcome::Unchanged;
        }
        let controller = object.controller;
        let represents_permanent_card = object.is_token()
            || self
                .registry
                .get(&object.card_id)
                .is_some_and(|definition| definition.primary_face().is_permanent());
        if !represents_permanent_card {
            events.extend(reveals::reveal_cards(
                &self.state,
                self.registry,
                &[object_id],
                object_id,
                "an instant or sorcery card can't be turned face up",
            ));
            return FaceUpOutcome::RevealedAndLeftFaceDown;
        }

        let object = self
            .state
            .objects
            .get_mut(&object_id)
            .expect("face-down permanent was just read");
        object.face_down = false;
        // CR 702.168b / 701.40a: the effect that defined its face-down characteristics ends.
        object.face_down_effect = None;
        // CR 613.7f: a permanent receives a new timestamp each time it turns face up.
        self.state.next_game_rule_timestamp = self.state.next_game_rule_timestamp.saturating_add(1);
        self.state
            .battlefield_entry_timestamps
            .insert(object_id, self.state.next_game_rule_timestamp);
        *self
            .state
            .face_change_generation
            .entry(object_id)
            .or_insert(0) += 1;
        // CR 708.8: its abilities now exist, though nothing relating to entering applies.
        self.emit_static_abilities_on_enter(object_id);
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::FaceChanged(rv1::FaceChanged {
                object_id,
                controller_player_id: controller,
                face_up_index: 0,
                face_down: false,
            })),
        });
        self.reconcile_combat_characteristics(events);
        FaceUpOutcome::TurnedFaceUp(TriggerObjectRef {
            object_id,
            zone_change_generation: self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            controller_at_event: controller,
        })
    }

    /// Finish turning `turned` face up: place the counters of every "as this is turned face up"
    /// ability (CR 614.1e, 708.11) as one batch, then fire `GameEvent::TurnedFaceUp` (CR 603.2).
    /// `stack` is the resolving instruction's parked frame, or `None` for the special action.
    /// Returns `true` when a CR 616.1 order choice suspended the change; the events then fire as
    /// the choice completes.
    pub(super) fn finish_turning_face_up(
        &mut self,
        turned: Vec<TriggerObjectRef>,
        chosen_x: u32,
        stack: Option<ParkedStackResolution>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        // Every amount is counted once all of them are face up and before any counter is placed.
        let placements = turned
            .iter()
            .filter_map(|object| {
                let controller = object.controller_at_event;
                let context = AmountContext::from_condition(
                    self.static_source_condition_context(object.object_id, controller),
                );
                let counters = self
                    .applying_layer_free_static_definitions(object.object_id)
                    .into_iter()
                    .filter_map(|ability| match ability {
                        StaticAbilityDef::TurnedFaceUpWithCounters { counter, amount } => {
                            Some((counter, self.resolve_amount(&amount, context)))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                self.proposed_object_counter_placement(
                    controller,
                    object.object_id,
                    counters,
                    super::continuous::CounterPlacementOrigin::Effect,
                )
            })
            .collect::<Vec<_>>();
        if placements.is_empty() {
            let fired = self.turned_face_up_events(&turned, chosen_x);
            self.fire_triggers(&fired, events);
            return Ok(false);
        }
        let completion =
            crate::state::CounterPlacementCompletion::TurnedFaceUp { turned, chosen_x };
        match stack {
            Some(stack) => Ok(self
                .begin_counter_placement_batch(placements, stack, completion, events)?
                .is_none()),
            None => self.begin_unstacked_counter_placement_batch(placements, completion, events),
        }
    }

    /// The events for permanents that were turned face up and are still the same objects.
    pub(super) fn turned_face_up_events(
        &self,
        turned: &[TriggerObjectRef],
        chosen_x: u32,
    ) -> Vec<GameEvent> {
        turned
            .iter()
            .filter(|object| {
                self.state
                    .objects
                    .get(&object.object_id)
                    .is_some_and(|current| current.zone == Zone::Battlefield)
                    && self
                        .state
                        .zone_change_generation
                        .get(&object.object_id)
                        .copied()
                        .unwrap_or(0)
                        == object.zone_change_generation
            })
            .map(|object| GameEvent::TurnedFaceUp {
                object: *object,
                chosen_x,
            })
            .collect()
    }
}
