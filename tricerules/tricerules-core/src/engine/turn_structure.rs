//! Phase boundaries (CR 500.1, 500.5, 500.8) and ending the turn (CR 725.1).
//!
//! Every transition from one phase to the next goes through [`GameEngine::end_phase`], which
//! asks the turn's [`crate::state::PhaseSchedule`] what follows. Steps inside a phase still
//! advance in `adv_on_empty_stack`; only the entry into each phase lives here, so an ordinary
//! phase and an additional one begin identically ("at the beginning of combat" triggers, the
//! saga precombat-main action and priority all follow from the phase itself).
//!
//! An effect that ends the turn interrupts that sequence instead: the game skips straight to
//! the cleanup step, which then ends the turn through the ordinary cleanup path.

use super::events::{ev_log, ev_phase, ev_priority_changed};
use super::*;
use crate::state::{
    AddedCombatId, AdditionalPhase, CompelledAttackers, PhaseSuccessor, StackObjectRef, TurnEnding,
    TurnPhase,
};
use tricerules_card_model::primitives::{AdditionalPhaseAnchor, CurrentPhaseCondition};

/// One "there is an additional combat phase" instruction (CR 500.8).
#[derive(Default)]
pub(super) struct AddedCombatPhases {
    pub(super) after: AdditionalPhaseAnchor,
    pub(super) count: u32,
    pub(super) followed_by_main_phase: bool,
    pub(super) only_attackers: Option<Box<tricerules_card_model::primitives::ObjectFilter>>,
    pub(super) compelled: Option<CompelledAttackers>,
}

impl GameEngine {
    /// CR 500.8: "after this [main] phase, there is an additional combat phase [followed by an
    /// additional main phase]". "After this main phase" adds nothing outside a main phase; the
    /// rest of the stack item is unaffected (Seize the Day and Relentless Assault rulings).
    /// "After the second main phase this turn" adds nothing once that phase has ended (World at War
    /// ruling). Returns the first combat phase added, if any.
    pub(super) fn add_additional_combat_phases(
        &mut self,
        added: AddedCombatPhases,
    ) -> Option<AddedCombatId> {
        let main_phase = self
            .state
            .current_phase_matches(CurrentPhaseCondition::MainPhase);
        let (applies, waits) = match added.after {
            AdditionalPhaseAnchor::ThisPhase => (true, false),
            AdditionalPhaseAnchor::ThisMainPhase => (main_phase, false),
            AdditionalPhaseAnchor::SecondMainPhase => {
                let current = main_phase && self.state.is_second_main_phase();
                let waits = !self.state.phase_schedule.second_main_phase_ended() && !current;
                (current || waits, waits)
            }
        };
        if !applies {
            return None;
        }
        let schedule = &mut self.state.phase_schedule;
        let mut first = None;
        let mut phases = Vec::new();
        for _ in 0..added.count {
            let id = schedule.next_added_combat_id();
            first.get_or_insert(id);
            phases.push(AdditionalPhase::Combat {
                id,
                only_attackers: added.only_attackers.clone(),
                compelled: added.compelled.clone(),
            });
        }
        if added.followed_by_main_phase {
            phases.push(AdditionalPhase::Main);
        }
        if waits {
            schedule.add_after_second_main_phase(&phases);
        } else {
            schedule.add_after_current_phase(&phases);
        }
        first
    }

    /// End the current beginning, main or combat phase, whose last step has just ended with an
    /// empty stack, and begin whatever follows it. The ending phase ends through cleanup instead
    /// ([`Self::end_ending_phase`]). Returns the finished batch when the turn ended instead.
    pub(super) fn end_phase(
        &mut self,
        ev: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<RuledEventBatch>, EngineError> {
        let ending = TurnPhase::of_step(self.state.turn_step);
        debug_assert_ne!(
            ending,
            TurnPhase::Ending,
            "the ending phase ends through cleanup"
        );
        // CR 500.5: unspent mana empties as each phase ends.
        self.clear_phase_mana_pools();
        if ending == TurnPhase::Combat {
            // CR 511.3: creatures are removed from combat as the end of combat step ends. Keep
            // attacker membership available through both damage steps and that step (CR 613.5,
            // 702.4b-c).
            self.state.combat = None;
            self.expire_until_end_of_combat_effects();
        }
        match self.state.phase_schedule.take_successor(ending) {
            PhaseSuccessor::Phase(phase) => {
                self.begin_phase(phase, ev)?;
                Ok(None)
            }
            PhaseSuccessor::EndOfTurn => Ok(Some(self.begin_next_turn(std::mem::take(ev))?)),
        }
    }

    /// The ending phase is over once cleanup finishes without granting priority (CR 514.3).
    /// Phases added during it occur before the turn ends (CR 500.8). Returns whether one began.
    pub(super) fn end_ending_phase(
        &mut self,
        ev: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        match self.state.phase_schedule.take_successor(TurnPhase::Ending) {
            PhaseSuccessor::Phase(phase) => {
                self.begin_phase(phase, ev)?;
                Ok(true)
            }
            PhaseSuccessor::EndOfTurn => Ok(false),
        }
    }

    /// CR 725.1a, as an "end the turn" instruction resolves: abilities that triggered before
    /// the process began and are still waiting to be put on the stack cease to exist. The rest
    /// of the process waits until `resolving` has finished its instructions, because it is
    /// exiled with everything else on the stack ([`Self::finish_ending_the_turn`]). A second
    /// "end the turn" in the same resolution adds nothing.
    pub(super) fn begin_ending_the_turn(&mut self, resolving: StackObjectRef, label: &str) {
        if self.state.turn_ending.is_some() {
            return;
        }
        self.state.staged_trigger_groups.clear();
        self.state.turn_ending = Some(TurnEnding {
            resolving,
            label: label.to_owned(),
        });
    }

    /// CR 725.1b-f, once the object that ended the turn has finished resolving and left the
    /// stack for exile. Runs at the command boundary, so no player receives priority between
    /// that resolution and the cleanup step it skips to.
    pub(super) fn finish_ending_the_turn(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(ending) = self.state.turn_ending.take() else {
            return Ok(());
        };
        events.push(ev_log(format!("{} ends the turn.", ending.label)));
        // CR 725.1b: exile every other object on the stack. Exiling is not countering, so
        // "can't be countered" does not keep anything there.
        let stack = self
            .state
            .stack
            .iter()
            .rev()
            .map(|item| item.id)
            .collect::<Vec<_>>();
        for id in stack {
            super::resolution::exile_stack_object(self, id, &ending.label, events)?;
        }
        // CR 725.1c: state-based actions, without priority and without putting the abilities
        // they trigger on the stack.
        self.commit_pending_library_losses();
        self.sweep_life();
        if self.state.is_terminal() {
            return Ok(());
        }
        self.reconcile_departed_players(events)?;
        self.apply_sbas(events)?;
        if self.state.is_terminal() {
            return Ok(());
        }
        // CR 725.1d-e: the current phase and step end, creatures leave combat, and the game
        // skips straight to the cleanup step past every phase and step in between, including
        // phases added this turn (CR 500.8) and the end step with its "at the beginning of the
        // end step" abilities. Ending the turn during cleanup begins a new cleanup step.
        self.clear_phase_mana_pools();
        self.state.combat = None;
        self.expire_until_end_of_combat_effects();
        self.state.combat_damage_priority_pending = false;
        self.state.phase_schedule.skip_remaining_phases();
        self.state.turn_step = TurnStep::Cleanup;
        self.state.cleanup_priority_active = false;
        self.state.cleanup_sba_performed = false;
        self.state.cleanup_discard_player = None;
        if let Some(index) = self.state.player_idx(self.state.active_player_id()) {
            self.state.priority_idx = index;
        }
        self.state.passes_since_stack_change = 0;
        // Unlike an end step that ends normally, the skip is announced: clients and the relay
        // leave combat and the stack display, and show the ending phase.
        events.push(ev_phase(self, rv1::PhaseId::Cleanup));
        // CR 725.1f, 514: the cleanup step happens in full. Abilities that triggered during the
        // process are put on the stack in it and the active player gets priority; another
        // cleanup step follows before the turn ends.
        let batch = self.start_cleanup_or_roll_turn(std::mem::take(events))?;
        *events = batch.events;
        Ok(())
    }

    /// CR 511.1-2: begin the end of combat step, however combat reached it. "At end of combat"
    /// abilities trigger as it begins, before the active player gets priority.
    pub(super) fn begin_end_of_combat_step(&mut self, ev: &mut Vec<rv1::RuledEvent>) {
        let ap = self.state.active_player_id();
        self.state.turn_step = TurnStep::EndCombat;
        if let Some(i) = self.state.player_idx(ap) {
            self.state.priority_idx = i;
        }
        self.state.passes_since_stack_change = 0;
        ev.push(ev_phase(self, rv1::PhaseId::EndCombat));
        self.fire_triggers(
            &[GameEvent::PhaseBegan {
                phase: rv1::PhaseId::EndCombat,
                active_player: ap,
            }],
            ev,
        );
        self.flush_staged_triggers(ev);
        if self.state.blocking_choice().is_none() {
            ev.push(ev_priority_changed(self));
        }
    }

    fn begin_phase(
        &mut self,
        phase: TurnPhase,
        ev: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let ap = self.state.active_player_id();
        if let Some(i) = self.state.player_idx(ap) {
            self.state.priority_idx = i;
        }
        self.state.passes_since_stack_change = 0;
        match phase {
            TurnPhase::Beginning => {
                return Err(EngineError::Illegal(
                    "the beginning phase only begins a turn",
                ));
            }
            TurnPhase::PrecombatMain => {
                self.state.turn_step = TurnStep::Main1;
                self.state.combat = None;
                ev.push(ev_phase(self, rv1::PhaseId::Main1));
                // CR 603.2b: these trigger as the phase begins, whatever the lore counters do.
                self.fire_triggers(
                    &[GameEvent::PhaseBegan {
                        phase: rv1::PhaseId::Main1,
                        active_player: ap,
                    }],
                    ev,
                );
                self.perform_precombat_saga_lore_action(ev)?;
                self.apply_sbas(ev)?;
            }
            TurnPhase::Combat => {
                self.state.turn_step = TurnStep::BeginCombat;
                ev.push(ev_phase(self, rv1::PhaseId::BeginCombat));
                self.fire_triggers(
                    &[GameEvent::PhaseBegan {
                        phase: rv1::PhaseId::BeginCombat,
                        active_player: ap,
                    }],
                    ev,
                );
            }
            TurnPhase::PostcombatMain => {
                // CR 505.1a: every main phase after the first is postcombat, ordinary or added.
                // "Second main phase" triggers read the ordinal (CR 505.1b), not this step.
                self.state.turn_step = TurnStep::Main2;
                ev.push(ev_phase(self, rv1::PhaseId::Main2));
                self.fire_triggers(
                    &[GameEvent::PhaseBegan {
                        phase: rv1::PhaseId::Main2,
                        active_player: ap,
                    }],
                    ev,
                );
            }
            TurnPhase::Ending => {
                self.state.turn_step = TurnStep::EndStep;
                ev.push(ev_phase(self, rv1::PhaseId::EndStep));
                self.fire_triggers(
                    &[GameEvent::PhaseBegan {
                        phase: rv1::PhaseId::EndStep,
                        active_player: ap,
                    }],
                    ev,
                );
            }
        }
        self.flush_staged_triggers(ev);
        if self.state.blocking_choice().is_none() {
            ev.push(ev_priority_changed(self));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> GameEngine {
        GameEngine::new(
            tricerules_cards::registry::global(),
            404_100,
            &[10, 20],
            20,
            None,
            true,
        )
        .expect("two-player engine")
    }

    fn add_combat(
        engine: &mut GameEngine,
        after: AdditionalPhaseAnchor,
        followed_by_main_phase: bool,
    ) -> Option<AddedCombatId> {
        engine.add_additional_combat_phases(AddedCombatPhases {
            after,
            count: 1,
            followed_by_main_phase,
            ..Default::default()
        })
    }

    #[test]
    fn phases_after_the_second_main_phase_are_added_until_it_ends() {
        // World at War ruling: it has its full effect until the first postcombat main phase ends,
        // and creates nothing in a later phase, such as the third main phase it creates itself.
        let mut engine = engine();
        engine.state.turn_step = TurnStep::Upkeep;
        let second = AdditionalPhaseAnchor::SecondMainPhase;
        assert!(add_combat(&mut engine, second, true).is_some());
        engine.state.phase_schedule = Default::default();

        engine.state.turn_step = TurnStep::Main1;
        engine.end_phase(&mut Vec::new()).expect("main 1 ends");
        engine.state.turn_step = TurnStep::EndCombat;
        engine.end_phase(&mut Vec::new()).expect("combat ends");
        assert_eq!(engine.state.turn_step, TurnStep::Main2);
        assert!(add_combat(&mut engine, second, true).is_some());
        engine.end_phase(&mut Vec::new()).expect("main 2 ends");
        assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
        assert_eq!(add_combat(&mut engine, second, true), None);
        engine.state.turn_step = TurnStep::EndCombat;
        engine
            .end_phase(&mut Vec::new())
            .expect("added combat ends");
        assert_eq!(engine.state.turn_step, TurnStep::Main2);
        assert_eq!(add_combat(&mut engine, second, true), None);
    }

    #[test]
    fn a_combat_added_during_the_ending_phase_occurs_before_the_turn_ends() {
        let mut engine = engine();
        engine.state.turn_step = TurnStep::EndStep;
        let (turn_instance, active) = (engine.state.turn_instance, engine.state.active_player_id());
        add_combat(&mut engine, AdditionalPhaseAnchor::ThisPhase, false);

        engine
            .adv_on_empty_stack(&mut Vec::new())
            .expect("end step ends");
        assert_eq!(
            engine.state.turn_step,
            TurnStep::BeginCombat,
            "cleanup, then the combat"
        );
        assert_eq!(engine.state.turn_instance, turn_instance);
        assert_eq!(engine.state.active_player_id(), active);

        engine
            .adv_on_empty_stack(&mut Vec::new())
            .expect("no attackers");
        assert_eq!(engine.state.turn_step, TurnStep::EndCombat);
        let batch = engine
            .adv_on_empty_stack(&mut Vec::new())
            .expect("combat ends");
        assert_eq!(
            engine.state.turn_instance,
            turn_instance + 1,
            "then the turn ends"
        );
        assert_ne!(engine.state.active_player_id(), active);
        assert!(engine.state.phase_schedule.is_empty());
        assert!(batch.events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::PhaseChanged(phase))
                if phase.phase_id == rv1::PhaseId::Untap as i32
        )));
    }

    #[test]
    fn after_this_main_phase_adds_nothing_outside_a_main_phase() {
        let mut engine = engine();
        for step in [
            TurnStep::Upkeep,
            TurnStep::BeginCombat,
            TurnStep::CombatDamage,
            TurnStep::EndStep,
        ] {
            engine.state.turn_step = step;
            add_combat(&mut engine, AdditionalPhaseAnchor::ThisMainPhase, true);
            add_combat(&mut engine, AdditionalPhaseAnchor::ThisMainPhase, false);
            assert!(engine.state.phase_schedule.is_empty(), "{step:?}");
        }
        for step in [TurnStep::Main1, TurnStep::Main2] {
            engine.state.phase_schedule = Default::default();
            engine.state.turn_step = step;
            add_combat(&mut engine, AdditionalPhaseAnchor::ThisMainPhase, true);
            assert!(!engine.state.phase_schedule.is_empty(), "{step:?}");
        }
    }

    #[test]
    fn current_phase_conditions_follow_the_phase_and_its_ordinal() {
        use CurrentPhaseCondition::*;
        let mut engine = engine();
        let holds = |engine: &GameEngine| {
            [MainPhase, CombatPhase, FirstCombatPhaseOfTurn, UpkeepStep]
                .map(|condition| engine.state.current_phase_matches(condition))
        };
        engine.state.turn_step = TurnStep::Upkeep;
        assert_eq!(holds(&engine), [false, false, false, true]);
        engine.state.turn_step = TurnStep::Main1;
        assert_eq!(holds(&engine), [true, false, false, false]);
        assert!(!engine.state.is_second_main_phase());

        // The first combat, from beginning of combat through end of combat.
        add_combat(&mut engine, AdditionalPhaseAnchor::ThisMainPhase, true);
        engine.end_phase(&mut Vec::new()).expect("main 1 ends");
        assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
        assert_eq!(holds(&engine), [false, true, true, false]);
        engine.state.turn_step = TurnStep::EndCombat;
        assert_eq!(holds(&engine), [false, true, true, false]);

        // The added main phase is the second main phase.
        engine.end_phase(&mut Vec::new()).expect("combat ends");
        assert_eq!(engine.state.turn_step, TurnStep::Main2);
        assert_eq!(holds(&engine), [true, false, false, false]);
        assert!(engine.state.is_second_main_phase());

        // The ordinary combat is the second combat; the ordinary postcombat main the third main.
        engine.end_phase(&mut Vec::new()).expect("added main ends");
        assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
        assert_eq!(holds(&engine), [false, true, false, false]);
        engine.state.turn_step = TurnStep::EndCombat;
        engine
            .end_phase(&mut Vec::new())
            .expect("ordinary combat ends");
        assert_eq!(engine.state.turn_step, TurnStep::Main2);
        assert_eq!(holds(&engine), [true, false, false, false]);
        assert!(!engine.state.is_second_main_phase());
    }
}
