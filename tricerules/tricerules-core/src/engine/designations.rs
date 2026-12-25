//! Noncopiable permanent designations (CR 701.60b, 702.171b, 719.3a) live in one generation-bound
//! store.
//!
//! A designation belongs to one battlefield incarnation. The zone-change funnel drops every
//! designation of a departing permanent (CR 400.7), copy effects never see the store
//! (CR 707.2), and control changes leave it untouched. Each record keeps the command-index
//! timestamp at which it began, so the abilities a designation grants order against layer-6
//! ability removal exactly like keyword counters (CR 613.7).
use super::*;
use crate::state::DesignationRecord;
use tricerules_card_model::PermanentDesignation;

impl GameState {
    /// The record for `designation` on the current battlefield incarnation of `object_id`.
    /// A record left behind by an earlier incarnation never matches.
    pub(crate) fn designation_record(
        &self,
        object_id: ObjectId,
        designation: PermanentDesignation,
    ) -> Option<DesignationRecord> {
        let generation = self
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        self.objects
            .get(&object_id)
            .filter(|object| object.zone == Zone::Battlefield)?;
        self.permanent_designations
            .get(&object_id)?
            .get(&designation)
            .copied()
            .filter(|record| record.zone_change_generation == generation)
    }

    pub fn has_designation(&self, object_id: ObjectId, designation: PermanentDesignation) -> bool {
        self.designation_record(object_id, designation).is_some()
    }

    /// Every designation the current battlefield incarnation has, in declaration order.
    pub(crate) fn designations_of(&self, object_id: ObjectId) -> Vec<PermanentDesignation> {
        self.permanent_designations
            .get(&object_id)
            .into_iter()
            .flat_map(|designations| designations.keys().copied())
            .filter(|designation| self.has_designation(object_id, *designation))
            .collect()
    }

    /// Give the current battlefield incarnation `designation`, timestamped now. Returns false,
    /// changing nothing, when the object is not on the battlefield or already has it. Effects go
    /// through the resolvers; this is public so fixtures can establish designated permanents the
    /// way they establish counters.
    pub fn grant_designation(
        &mut self,
        object_id: ObjectId,
        designation: PermanentDesignation,
    ) -> bool {
        if self.has_designation(object_id, designation)
            || !self
                .objects
                .get(&object_id)
                .is_some_and(|object| object.zone == Zone::Battlefield)
        {
            return false;
        }
        let record = DesignationRecord {
            zone_change_generation: self
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            timestamp: self.command_index,
        };
        self.permanent_designations
            .entry(object_id)
            .or_default()
            .insert(designation, record);
        true
    }

    /// End `designation` on `object_id`. Returns whether the current incarnation had it.
    pub(crate) fn end_designation(
        &mut self,
        object_id: ObjectId,
        designation: PermanentDesignation,
    ) -> bool {
        let had = self.has_designation(object_id, designation);
        if let Some(designations) = self.permanent_designations.get_mut(&object_id) {
            designations.remove(&designation);
            if designations.is_empty() {
                self.permanent_designations.remove(&object_id);
            }
        }
        had
    }

    /// CR 400.7: a permanent that leaves the battlefield loses every designation.
    pub(crate) fn end_all_designations(&mut self, object_id: ObjectId) {
        self.permanent_designations.remove(&object_id);
    }

    /// CR 514.2: end every designation that lasts only until end of turn (CR 702.171b).
    pub(crate) fn end_turn_scoped_designations(&mut self) {
        self.permanent_designations.retain(|_, designations| {
            designations.retain(|designation, _| !designation.ends_at_cleanup());
            !designations.is_empty()
        });
    }
}

impl GameEngine {
    /// CR 701.60a/d: suspect one permanent. Only a creature can be suspected, and a permanent
    /// that is already suspected stays suspected without becoming suspected again. A "can't
    /// become suspected" effect (Airtight Alibi) stops every way to suspect it.
    pub(super) fn suspect_permanent(&mut self, object_id: ObjectId) -> bool {
        if !self.can_become_suspected(object_id) {
            return false;
        }
        self.state
            .grant_designation(object_id, PermanentDesignation::Suspected)
    }

    /// Whether suspecting this permanent now would change anything.
    pub(super) fn can_become_suspected(&self, object_id: ObjectId) -> bool {
        self.state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Battlefield)
            && !self
                .state
                .has_designation(object_id, PermanentDesignation::Suspected)
            && self
                .characteristics(object_id)
                .is_some_and(|characteristics| characteristics.is_creature())
            && !self.permanent_change_prohibited(
                object_id,
                tricerules_card_model::primitives::ProhibitedPermanentChange::BecomeSuspected,
            )
    }

    /// CR 702.171b: only a permanent can become saddled, and it stays saddled until the end of
    /// the turn or until it leaves the battlefield. Returns whether it was not saddled before.
    pub(super) fn saddle_permanent(&mut self, object_id: ObjectId) -> bool {
        self.state
            .grant_designation(object_id, PermanentDesignation::Saddled)
    }

    /// CR 702.171b: record that the current battlefield incarnation of `object_id` became saddled
    /// and build the event, noting whether it is the first time this turn. `None` when the
    /// object is not a saddled permanent on the battlefield.
    pub(super) fn record_became_saddled(&mut self, object_id: ObjectId) -> Option<GameEvent> {
        let record = self
            .state
            .designation_record(object_id, PermanentDesignation::Saddled)?;
        let controller = self.characteristics(object_id)?.controller;
        let identity = (object_id, record.zone_change_generation);
        let history = &mut self.state.turn_history.current.became_saddled;
        let first_this_turn = !history.contains(&identity);
        history.push(identity);
        Some(GameEvent::BecameSaddled {
            object: crate::state::TriggerObjectRef {
                object_id,
                zone_change_generation: record.zone_change_generation,
                controller_at_event: controller,
            },
            first_this_turn,
        })
    }

    /// CR 701.60a: the permanent is no longer suspected.
    pub(super) fn end_suspicion(&mut self, object_id: ObjectId) -> bool {
        self.state
            .end_designation(object_id, PermanentDesignation::Suspected)
    }
}
