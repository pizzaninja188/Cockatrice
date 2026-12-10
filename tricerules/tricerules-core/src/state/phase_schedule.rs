//! CR 500.8 turn structure: the phases of the current turn that effects have added.
//!
//! The ordinary sequence of phases (CR 500.1) is implied by [`TurnPhase::normal_successor`].
//! An effect that adds a phase "after this phase" inserts it directly after the phase that is
//! current as it resolves. When several are created after the same phase, the most recent
//! occurs first, and a phase added during an additional phase occurs directly after that
//! phase, ahead of any additional phases created earlier. A newest-last stack captures both
//! rules exactly. The schedule also records where the turn's ordinary sequence resumes, which
//! is the normal successor of the ordinary phase that the first additional phase followed.

use super::TurnStep;

/// CR 500.1: the five phases of a turn.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TurnPhase {
    Beginning,
    PrecombatMain,
    Combat,
    PostcombatMain,
    Ending,
}

impl TurnPhase {
    pub(crate) fn of_step(step: TurnStep) -> Self {
        match step {
            TurnStep::Untap | TurnStep::Upkeep | TurnStep::Draw => Self::Beginning,
            TurnStep::Main1 => Self::PrecombatMain,
            TurnStep::BeginCombat
            | TurnStep::DeclareAttackers
            | TurnStep::DeclareBlockers
            | TurnStep::FirstStrikeDamage
            | TurnStep::CombatDamage
            | TurnStep::EndCombat => Self::Combat,
            TurnStep::Main2 => Self::PostcombatMain,
            TurnStep::EndStep | TurnStep::Cleanup => Self::Ending,
        }
    }

    /// The phase that ordinarily follows this one (CR 500.1).
    fn normal_successor(self) -> PhaseSuccessor {
        match self {
            Self::Beginning => PhaseSuccessor::Phase(Self::PrecombatMain),
            Self::PrecombatMain => PhaseSuccessor::Phase(Self::Combat),
            Self::Combat => PhaseSuccessor::Phase(Self::PostcombatMain),
            Self::PostcombatMain => PhaseSuccessor::Phase(Self::Ending),
            Self::Ending => PhaseSuccessor::EndOfTurn,
        }
    }
}

/// A phase an effect adds to the current turn (CR 500.8).
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AdditionalPhase {
    Combat,
}

impl AdditionalPhase {
    fn phase(self) -> TurnPhase {
        match self {
            Self::Combat => TurnPhase::Combat,
        }
    }
}

/// What happens when the current phase ends.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PhaseSuccessor {
    Phase(TurnPhase),
    EndOfTurn,
}

#[derive(serde::Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct PhaseSchedule {
    /// Additional phases still to occur, in creation order; the last entry occurs next.
    pending: Vec<AdditionalPhase>,
    /// The ordinary sequence's next phase. `Some` exactly while an additional phase is current.
    resume: Option<PhaseSuccessor>,
}

impl PhaseSchedule {
    /// Add `phase` directly after the current phase (CR 500.8).
    pub(crate) fn add_after_current_phase(&mut self, phase: AdditionalPhase) {
        self.pending.push(phase);
    }

    /// Consume the successor of `ending`, the phase that is ending now.
    pub(crate) fn take_successor(&mut self, ending: TurnPhase) -> PhaseSuccessor {
        if let Some(additional) = self.pending.pop() {
            // Only the first additional phase after an ordinary phase records the resume point;
            // later ones nest inside the same interruption of the ordinary sequence.
            self.resume.get_or_insert(ending.normal_successor());
            return PhaseSuccessor::Phase(additional.phase());
        }
        self.resume
            .take()
            .unwrap_or_else(|| ending.normal_successor())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pending.is_empty() && self.resume.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_turn_follows_cr_500_1() {
        let mut schedule = PhaseSchedule::default();
        let mut phase = TurnPhase::Beginning;
        let mut seen = vec![phase];
        while let PhaseSuccessor::Phase(next) = schedule.take_successor(phase) {
            phase = next;
            seen.push(phase);
        }
        assert_eq!(
            seen,
            [
                TurnPhase::Beginning,
                TurnPhase::PrecombatMain,
                TurnPhase::Combat,
                TurnPhase::PostcombatMain,
                TurnPhase::Ending,
            ]
        );
        assert!(schedule.is_empty());
    }

    #[test]
    fn additional_combat_after_combat_precedes_the_postcombat_main_phase() {
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(AdditionalPhase::Combat);
        assert_eq!(
            schedule.take_successor(TurnPhase::Combat),
            PhaseSuccessor::Phase(TurnPhase::Combat)
        );
        assert!(!schedule.is_empty(), "an additional phase is current");
        assert_eq!(
            schedule.take_successor(TurnPhase::Combat),
            PhaseSuccessor::Phase(TurnPhase::PostcombatMain)
        );
        assert!(schedule.is_empty());
    }

    #[test]
    fn additional_combat_after_a_main_phase_precedes_the_ordinary_combat() {
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(AdditionalPhase::Combat);
        assert_eq!(
            schedule.take_successor(TurnPhase::PrecombatMain),
            PhaseSuccessor::Phase(TurnPhase::Combat)
        );
        assert_eq!(
            schedule.take_successor(TurnPhase::Combat),
            PhaseSuccessor::Phase(TurnPhase::Combat),
            "the ordinary combat phase still occurs"
        );
        assert_eq!(
            schedule.take_successor(TurnPhase::Combat),
            PhaseSuccessor::Phase(TurnPhase::PostcombatMain)
        );
    }

    #[test]
    fn phases_added_during_an_additional_phase_occur_directly_after_it() {
        // Two combats are added after the first combat; during the first of them a third is
        // added. All three occur before the postcombat main phase, which still occurs once.
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(AdditionalPhase::Combat);
        schedule.add_after_current_phase(AdditionalPhase::Combat);
        let mut phases = Vec::new();
        let mut next = schedule.take_successor(TurnPhase::Combat);
        schedule.add_after_current_phase(AdditionalPhase::Combat);
        while let PhaseSuccessor::Phase(phase) = next {
            phases.push(phase);
            if phase == TurnPhase::Ending {
                break;
            }
            next = schedule.take_successor(phase);
        }
        assert_eq!(
            phases,
            [
                TurnPhase::Combat,
                TurnPhase::Combat,
                TurnPhase::Combat,
                TurnPhase::PostcombatMain,
                TurnPhase::Ending,
            ]
        );
        assert!(schedule.is_empty());
    }

    #[test]
    fn a_phase_added_during_the_ending_phase_occurs_before_the_turn_ends() {
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(AdditionalPhase::Combat);
        assert_eq!(
            schedule.take_successor(TurnPhase::Ending),
            PhaseSuccessor::Phase(TurnPhase::Combat)
        );
        assert_eq!(
            schedule.take_successor(TurnPhase::Combat),
            PhaseSuccessor::EndOfTurn
        );
        assert!(schedule.is_empty());
    }
}
