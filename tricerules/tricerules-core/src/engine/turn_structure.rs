//! Phase boundaries (CR 500.1, 500.5, 500.8).
//!
//! Every transition from one phase to the next goes through [`GameEngine::end_phase`], which
//! asks the turn's [`crate::state::PhaseSchedule`] what follows. Steps inside a phase still
//! advance in `adv_on_empty_stack`; only the entry into each phase lives here, so an ordinary
//! phase and an additional one begin identically ("at the beginning of combat" triggers, the
//! saga precombat-main action and priority all follow from the phase itself).

use super::events::{ev_phase, ev_priority_changed};
use super::*;
use crate::state::{AdditionalPhase, PhaseSuccessor, TurnPhase};
use tricerules_card_model::primitives::{AdditionalPhaseAnchor, CurrentPhaseCondition};

impl GameEngine {
    /// CR 500.8: "after this [main] phase, there is an additional combat phase [followed by an
    /// additional main phase]". "After this main phase" adds nothing outside a main phase; the
    /// rest of the stack item is unaffected (Seize the Day and Relentless Assault rulings).
    pub(super) fn add_additional_combat_phase(
        &mut self,
        after: AdditionalPhaseAnchor,
        followed_by_main_phase: bool,
    ) {
        let anchored = match after {
            AdditionalPhaseAnchor::ThisPhase => true,
            AdditionalPhaseAnchor::ThisMainPhase => self
                .state
                .current_phase_matches(CurrentPhaseCondition::MainPhase),
        };
        if !anchored {
            return;
        }
        let phases: &[AdditionalPhase] = if followed_by_main_phase {
            &[AdditionalPhase::Combat, AdditionalPhase::Main]
        } else {
            &[AdditionalPhase::Combat]
        };
        self.state.phase_schedule.add_after_current_phase(phases);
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
        self.clear_all_mana_pools();
        if ending == TurnPhase::Combat {
            // CR 511.3: creatures are removed from combat as the end of combat step ends. Keep
            // attacker membership available through both damage steps and that step (CR 613.5,
            // 702.4b-c).
            self.state.combat = None;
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

    #[test]
    fn a_combat_added_during_the_ending_phase_occurs_before_the_turn_ends() {
        let mut engine = engine();
        engine.state.turn_step = TurnStep::EndStep;
        let (turn_instance, active) = (engine.state.turn_instance, engine.state.active_player_id());
        engine.add_additional_combat_phase(AdditionalPhaseAnchor::ThisPhase, false);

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
            engine.add_additional_combat_phase(AdditionalPhaseAnchor::ThisMainPhase, true);
            engine.add_additional_combat_phase(AdditionalPhaseAnchor::ThisMainPhase, false);
            assert!(engine.state.phase_schedule.is_empty(), "{step:?}");
        }
        for step in [TurnStep::Main1, TurnStep::Main2] {
            engine.state.phase_schedule = Default::default();
            engine.state.turn_step = step;
            engine.add_additional_combat_phase(AdditionalPhaseAnchor::ThisMainPhase, true);
            assert!(!engine.state.phase_schedule.is_empty(), "{step:?}");
        }
    }

    #[test]
    fn current_phase_conditions_follow_the_phase_and_its_ordinal() {
        use CurrentPhaseCondition::*;
        let mut engine = engine();
        let holds = |engine: &GameEngine| {
            [MainPhase, CombatPhase, FirstCombatPhaseOfTurn]
                .map(|condition| engine.state.current_phase_matches(condition))
        };
        engine.state.turn_step = TurnStep::Upkeep;
        assert_eq!(holds(&engine), [false, false, false]);
        engine.state.turn_step = TurnStep::Main1;
        assert_eq!(holds(&engine), [true, false, false]);
        assert!(!engine.state.is_second_main_phase());

        // The first combat, from beginning of combat through end of combat.
        engine.add_additional_combat_phase(AdditionalPhaseAnchor::ThisMainPhase, true);
        engine.end_phase(&mut Vec::new()).expect("main 1 ends");
        assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
        assert_eq!(holds(&engine), [false, true, true]);
        engine.state.turn_step = TurnStep::EndCombat;
        assert_eq!(holds(&engine), [false, true, true]);

        // The added main phase is the second main phase.
        engine.end_phase(&mut Vec::new()).expect("combat ends");
        assert_eq!(engine.state.turn_step, TurnStep::Main2);
        assert_eq!(holds(&engine), [true, false, false]);
        assert!(engine.state.is_second_main_phase());

        // The ordinary combat is the second combat; the ordinary postcombat main the third main.
        engine.end_phase(&mut Vec::new()).expect("added main ends");
        assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
        assert_eq!(holds(&engine), [false, true, false]);
        engine.state.turn_step = TurnStep::EndCombat;
        engine
            .end_phase(&mut Vec::new())
            .expect("ordinary combat ends");
        assert_eq!(engine.state.turn_step, TurnStep::Main2);
        assert_eq!(holds(&engine), [true, false, false]);
        assert!(!engine.state.is_second_main_phase());
    }
}
