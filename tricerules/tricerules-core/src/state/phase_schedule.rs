//! CR 500.8 turn structure: the phases of the current turn that effects have added.
//!
//! The ordinary sequence of phases (CR 500.1) is implied by [`TurnPhase::normal_successor`].
//! An effect that adds a phase "after this phase" inserts it directly after the phase that is
//! current as it resolves. When several are created after the same phase, the most recent
//! occurs first, and a phase added during an additional phase occurs directly after that
//! phase, ahead of any additional phases created earlier. A newest-last stack captures both
//! rules exactly. The schedule also records where the turn's ordinary sequence resumes, which
//! is the normal successor of the ordinary phase that the first additional phase followed.
//!
//! The schedule also counts the main and combat phases that have ended this turn, which gives
//! each phase its ordinal: an additional main phase is a postcombat main phase (CR 505.1a), and
//! "the second main phase" is the one with exactly one main phase before it (CR 505.1b).

use super::{GameState, ObjectId, PlayerId, TriggerObjectRef, TurnStep};
use tricerules_card_model::primitives::{CurrentPhaseCondition, ObjectFilter};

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
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum AdditionalPhase {
    Combat {
        /// Which of this turn's added combat phases it is, for "at the beginning of that combat".
        id: AddedCombatId,
        /// CR 508.1c: only creatures matching this can be declared as attackers during this phase
        /// (Bumi, Unleashed). `None` when the effect doesn't restrict attacks.
        only_attackers: Option<Box<ObjectFilter>>,
        /// The creatures an effect makes attack during this phase (Illusionist's Gambit).
        compelled: Option<CompelledAttackers>,
    },
    Main,
}

/// One combat phase an effect added this turn. The schedule, and so the numbering, starts over
/// each turn.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddedCombatId(u32);

/// "Each of those creatures attacks that combat if able. They can't attack you or planeswalkers
/// you control that combat" (Illusionist's Gambit; CR 508.1c-d).
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompelledAttackers {
    pub(crate) creatures: Vec<TriggerObjectRef>,
    pub(crate) protected_player: PlayerId,
}

impl CompelledAttackers {
    pub(crate) fn contains(&self, object_id: ObjectId, zone_change_generation: u64) -> bool {
        self.creatures.iter().any(|creature| {
            (creature.object_id, creature.zone_change_generation)
                == (object_id, zone_change_generation)
        })
    }
}

impl AdditionalPhase {
    fn phase(&self) -> TurnPhase {
        match self {
            Self::Combat { .. } => TurnPhase::Combat,
            // CR 505.1a: only the turn's first main phase is precombat. Every additional main
            // phase is added after an existing phase of the turn, so it is never the first.
            Self::Main => TurnPhase::PostcombatMain,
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
    /// The additional phase that is current; `None` during a phase of the ordinary sequence.
    current: Option<AdditionalPhase>,
    /// The ordinary sequence's next phase. `Some` exactly while an additional phase is current.
    resume: Option<PhaseSuccessor>,
    /// Phases to occur directly after the turn's second main phase, which has not begun yet; in
    /// creation order, like `pending`.
    after_second_main: Vec<AdditionalPhase>,
    /// Combat phases added this turn.
    added_combats: u32,
    /// Main phases that have ended this turn (CR 505.1b).
    ended_main_phases: u32,
    /// Combat phases that have ended this turn.
    ended_combat_phases: u32,
}

impl PhaseSchedule {
    /// Add `phases`, in the order they occur, directly after the current phase (CR 500.8).
    /// They are pushed last-first, so the whole sequence occurs before any phases created
    /// earlier after the same phase, and in its printed order.
    pub(crate) fn add_after_current_phase(&mut self, phases: &[AdditionalPhase]) {
        self.pending.extend(phases.iter().rev().cloned());
    }

    /// Add `phases`, in the order they occur, directly after the turn's second main phase, which
    /// must not have begun yet. An older sequence there occurs after a newer one (CR 500.8).
    pub(crate) fn add_after_second_main_phase(&mut self, phases: &[AdditionalPhase]) {
        self.after_second_main.extend(phases.iter().rev().cloned());
    }

    pub(crate) fn next_added_combat_id(&mut self) -> AddedCombatId {
        self.added_combats += 1;
        AddedCombatId(self.added_combats)
    }

    /// Whether the turn's second main phase is over (CR 505.1b).
    pub(crate) fn second_main_phase_ended(&self) -> bool {
        self.ended_main_phases >= 2
    }

    /// The effect-added combat phase that is current.
    pub(crate) fn current_added_combat(&self) -> Option<AddedCombatId> {
        match &self.current {
            Some(AdditionalPhase::Combat { id, .. }) => Some(*id),
            _ => None,
        }
    }

    /// Consume the successor of `ending`, the phase that is ending now.
    pub(crate) fn take_successor(&mut self, ending: TurnPhase) -> PhaseSuccessor {
        match ending {
            TurnPhase::PrecombatMain | TurnPhase::PostcombatMain => self.ended_main_phases += 1,
            TurnPhase::Combat => self.ended_combat_phases += 1,
            TurnPhase::Beginning | TurnPhase::Ending => {}
        }
        self.current = self.pending.pop();
        let successor = match &self.current {
            Some(additional) => {
                // Only the first additional phase after an ordinary phase records the resume
                // point; later ones nest inside the same interruption of the ordinary sequence.
                self.resume.get_or_insert(ending.normal_successor());
                PhaseSuccessor::Phase(additional.phase())
            }
            None => self
                .resume
                .take()
                .unwrap_or_else(|| ending.normal_successor()),
        };
        // Phases waiting for the second main phase follow it directly, ahead of everything still
        // to occur and behind any phase created during it (CR 500.8).
        if self.ended_main_phases == 1
            && successor == PhaseSuccessor::Phase(TurnPhase::PostcombatMain)
        {
            self.pending.append(&mut self.after_second_main);
        }
        successor
    }

    /// CR 725.1d: the turn is ending, so no added phase still to occur happens and the
    /// ordinary sequence does not resume. The cleanup step that follows then ends the turn.
    pub(crate) fn skip_remaining_phases(&mut self) {
        self.pending.clear();
        self.after_second_main.clear();
        self.current = None;
        self.resume = None;
    }

    /// CR 508.1c: what a creature must match to attack during the current phase, if the effect that
    /// added this phase restricts it.
    pub(crate) fn attacker_restriction(&self) -> Option<&ObjectFilter> {
        match &self.current {
            Some(AdditionalPhase::Combat { only_attackers, .. }) => only_attackers.as_deref(),
            _ => None,
        }
    }

    /// CR 508.1c-d: the creatures that must attack during the current phase if able, and the
    /// player they can't attack.
    pub(crate) fn compelled_attackers(&self) -> Option<&CompelledAttackers> {
        match &self.current {
            Some(AdditionalPhase::Combat { compelled, .. }) => compelled.as_ref(),
            _ => None,
        }
    }

    /// Whether no additional phase is current or still to occur this turn.
    pub(crate) fn is_empty(&self) -> bool {
        self.pending.is_empty() && self.after_second_main.is_empty() && self.resume.is_none()
    }

    /// The 1-based ordinal among this turn's phases of its kind of `current`, the phase that is
    /// current now; `None` for the beginning and ending phases, of which a turn has one each.
    /// CR 505.1b counts the main phases that have occurred this turn, the current one included.
    pub(crate) fn ordinal_of_current(&self, current: TurnPhase) -> Option<u32> {
        match current {
            TurnPhase::PrecombatMain | TurnPhase::PostcombatMain => {
                Some(self.ended_main_phases + 1)
            }
            TurnPhase::Combat => Some(self.ended_combat_phases + 1),
            TurnPhase::Beginning | TurnPhase::Ending => None,
        }
    }
}

impl GameState {
    /// The phase that is current now (CR 500.1).
    pub(crate) fn current_phase(&self) -> TurnPhase {
        TurnPhase::of_step(self.turn_step)
    }

    /// Whether a [`CurrentPhaseCondition`] holds now.
    pub(crate) fn current_phase_matches(&self, condition: CurrentPhaseCondition) -> bool {
        let phase = self.current_phase();
        let ordinal = self.phase_schedule.ordinal_of_current(phase);
        match condition {
            CurrentPhaseCondition::MainPhase => {
                matches!(phase, TurnPhase::PrecombatMain | TurnPhase::PostcombatMain)
            }
            CurrentPhaseCondition::CombatPhase => phase == TurnPhase::Combat,
            CurrentPhaseCondition::FirstCombatPhaseOfTurn => {
                phase == TurnPhase::Combat && ordinal == Some(1)
            }
            CurrentPhaseCondition::UpkeepStep => self.turn_step == TurnStep::Upkeep,
            CurrentPhaseCondition::DeclareBlockersStep => {
                self.turn_step == TurnStep::DeclareBlockers
            }
        }
    }

    /// Whether the current main phase is the turn's second (CR 505.1b), for "at the beginning of
    /// the second main phase" triggers. An additional main phase can be the second one, and the
    /// ordinary postcombat main phase is then a later one.
    pub(crate) fn is_second_main_phase(&self) -> bool {
        self.current_phase_matches(CurrentPhaseCondition::MainPhase)
            && self.phase_schedule.ordinal_of_current(self.current_phase()) == Some(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain_combat() -> AdditionalPhase {
        AdditionalPhase::Combat {
            id: AddedCombatId(0),
            only_attackers: None,
            compelled: None,
        }
    }

    /// The phases from the end of `phase` on, each with its ordinal among phases of its kind.
    fn rest_of_turn(
        schedule: &mut PhaseSchedule,
        mut phase: TurnPhase,
    ) -> Vec<(TurnPhase, Option<u32>)> {
        let mut seen = Vec::new();
        while let PhaseSuccessor::Phase(next) = schedule.take_successor(phase) {
            phase = next;
            seen.push((phase, schedule.ordinal_of_current(phase)));
        }
        assert!(schedule.is_empty());
        seen
    }

    #[test]
    fn phases_after_the_second_main_phase_wait_for_it_and_the_newest_occur_first() {
        // World at War ruling: each later sequence goes directly after the second main phase,
        // ahead of the sequences created earlier.
        let named = |id| AdditionalPhase::Combat {
            id: AddedCombatId(id),
            only_attackers: None,
            compelled: None,
        };
        let mut schedule = PhaseSchedule::default();
        schedule.take_successor(TurnPhase::Beginning);
        schedule.add_after_second_main_phase(&[named(1), AdditionalPhase::Main]);
        schedule.add_after_second_main_phase(&[named(2), AdditionalPhase::Main]);
        schedule.take_successor(TurnPhase::PrecombatMain);
        assert_eq!(schedule.current_added_combat(), None, "the ordinary combat");
        schedule.take_successor(TurnPhase::Combat);
        // Relentless Assault during the second main phase is newer than both.
        schedule.add_after_current_phase(&[named(3), AdditionalPhase::Main]);
        let mut combats = Vec::new();
        let mut phase = TurnPhase::PostcombatMain;
        while let PhaseSuccessor::Phase(next) = schedule.take_successor(phase) {
            phase = next;
            combats.extend(schedule.current_added_combat().map(|id| id.0));
        }
        assert_eq!(combats, [3, 2, 1]);
        assert!(schedule.is_empty());
    }

    #[test]
    fn an_added_main_phase_can_be_the_second_main_phase_others_follow() {
        // Seize the Day, then World at War, in the precombat main phase: the main phase Seize the
        // Day adds is the turn's second, so World at War's phases precede the ordinary combat.
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(&[plain_combat(), AdditionalPhase::Main]);
        schedule.add_after_second_main_phase(&[plain_combat(), AdditionalPhase::Main]);
        assert_eq!(
            rest_of_turn(&mut schedule, TurnPhase::PrecombatMain),
            [
                (TurnPhase::Combat, Some(1)),
                (TurnPhase::PostcombatMain, Some(2)),
                (TurnPhase::Combat, Some(2)),
                (TurnPhase::PostcombatMain, Some(3)),
                (TurnPhase::Combat, Some(3)),
                (TurnPhase::PostcombatMain, Some(4)),
                (TurnPhase::Ending, None),
            ]
        );
    }

    #[test]
    fn an_attack_restriction_lasts_only_for_the_phase_it_was_added_with() {
        let lands = ObjectFilter {
            permanent_types: vec![tricerules_card_model::primitives::PermanentTypeFilter::Land],
            ..ObjectFilter::default_creature()
        };
        let restricted = || AdditionalPhase::Combat {
            id: AddedCombatId(0),
            only_attackers: Some(Box::new(lands.clone())),
            compelled: None,
        };
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(&[plain_combat()]);
        schedule.add_after_current_phase(&[restricted()]);
        assert_eq!(schedule.attacker_restriction(), None);
        // The most recent phase occurs first (CR 500.8).
        schedule.take_successor(TurnPhase::Combat);
        assert_eq!(schedule.attacker_restriction(), Some(&lands));
        schedule.take_successor(TurnPhase::Combat);
        assert_eq!(schedule.attacker_restriction(), None);
        schedule.add_after_current_phase(&[restricted()]);
        schedule.take_successor(TurnPhase::Combat);
        assert_eq!(schedule.attacker_restriction(), Some(&lands));
        // CR 725.1d: ending the turn ends that phase too.
        schedule.skip_remaining_phases();
        assert_eq!(schedule.attacker_restriction(), None);
        schedule.take_successor(TurnPhase::Ending);
        assert!(schedule.is_empty());
    }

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
        schedule.add_after_current_phase(&[plain_combat()]);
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
        schedule.add_after_current_phase(&[plain_combat()]);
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
        schedule.add_after_current_phase(&[plain_combat()]);
        schedule.add_after_current_phase(&[plain_combat()]);
        let mut phases = Vec::new();
        let mut next = schedule.take_successor(TurnPhase::Combat);
        schedule.add_after_current_phase(&[plain_combat()]);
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
        schedule.add_after_current_phase(&[plain_combat()]);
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

    #[test]
    fn a_combat_followed_by_a_main_phase_occurs_in_that_order_before_the_ordinary_combat() {
        // Seize the Day in the precombat main phase: main, added combat, added main, then the
        // ordinary combat and postcombat main. The added main is the turn's second main phase.
        let mut schedule = PhaseSchedule::default();
        assert_eq!(
            schedule.ordinal_of_current(TurnPhase::PrecombatMain),
            Some(1)
        );
        schedule.add_after_current_phase(&[plain_combat(), AdditionalPhase::Main]);
        let mut phase = TurnPhase::PrecombatMain;
        let mut seen = Vec::new();
        while let PhaseSuccessor::Phase(next) = schedule.take_successor(phase) {
            phase = next;
            seen.push((phase, schedule.ordinal_of_current(phase)));
        }
        assert_eq!(
            seen,
            [
                (TurnPhase::Combat, Some(1)),
                (TurnPhase::PostcombatMain, Some(2)),
                (TurnPhase::Combat, Some(2)),
                (TurnPhase::PostcombatMain, Some(3)),
                (TurnPhase::Ending, None),
            ]
        );
        assert!(schedule.is_empty());
    }

    #[test]
    fn two_combat_main_pairs_from_one_phase_occur_most_recent_pair_first() {
        // Each pair stays combat-then-main; the second pair, created last, occurs first.
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(&[plain_combat(), AdditionalPhase::Main]);
        schedule.add_after_current_phase(&[plain_combat(), AdditionalPhase::Main]);
        let mut phase = TurnPhase::PostcombatMain;
        let mut seen = Vec::new();
        while let PhaseSuccessor::Phase(next) = schedule.take_successor(phase) {
            phase = next;
            seen.push(phase);
        }
        assert_eq!(
            seen,
            [
                TurnPhase::Combat,
                TurnPhase::PostcombatMain,
                TurnPhase::Combat,
                TurnPhase::PostcombatMain,
                TurnPhase::Ending,
            ]
        );
    }

    #[test]
    fn a_combat_added_during_an_added_combat_precedes_the_added_main_phase() {
        // CR 500.8: "directly after the specified phase", so ahead of the main phase that the
        // earlier effect created to follow the combat that is now current.
        let mut schedule = PhaseSchedule::default();
        schedule.add_after_current_phase(&[plain_combat(), AdditionalPhase::Main]);
        assert_eq!(
            schedule.take_successor(TurnPhase::PrecombatMain),
            PhaseSuccessor::Phase(TurnPhase::Combat)
        );
        schedule.add_after_current_phase(&[plain_combat()]);
        let mut phase = TurnPhase::Combat;
        let mut seen = Vec::new();
        while let PhaseSuccessor::Phase(next) = schedule.take_successor(phase) {
            phase = next;
            seen.push((phase, schedule.ordinal_of_current(phase)));
        }
        assert_eq!(
            seen,
            [
                (TurnPhase::Combat, Some(2)),
                (TurnPhase::PostcombatMain, Some(2)),
                (TurnPhase::Combat, Some(3)),
                (TurnPhase::PostcombatMain, Some(3)),
                (TurnPhase::Ending, None),
            ]
        );
    }
}
