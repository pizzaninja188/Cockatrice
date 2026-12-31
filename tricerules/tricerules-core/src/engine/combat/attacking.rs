use super::*;
use std::collections::{BTreeMap, BTreeSet};
use tricerules_card_model::primitives::AttackLimitAffected;

/// Declaration restrictions, recomputed from active battlefield abilities. These are not
/// occupancy limits: creatures put onto the battlefield attacking bypass declaration.
#[derive(Default)]
pub(in super::super) struct AttackLimits {
    pub global: Option<usize>,
    pub players: BTreeMap<PlayerId, usize>,
}

impl AttackLimits {
    pub fn allows_defender(&self, defender: CombatDefenderTarget) -> bool {
        self.global != Some(0)
            && match defender {
                CombatDefenderTarget::Player(player) => self.players.get(&player) != Some(&0),
                CombatDefenderTarget::Permanent(_) => true,
            }
    }

    pub fn declaration_allowed<'a>(
        &self,
        assignments: impl Iterator<Item = &'a CombatAttackAssignment>,
    ) -> bool {
        let mut players = BTreeMap::<PlayerId, usize>::new();
        for (index, assignment) in assignments.enumerate() {
            if self.global.is_some_and(|maximum| index + 1 > maximum) {
                return false;
            }
            if let CombatDefenderTarget::Player(player) = assignment.defender {
                let count = players.entry(player).or_default();
                *count += 1;
                if self
                    .players
                    .get(&player)
                    .is_some_and(|maximum| *count > *maximum)
                {
                    return false;
                }
            }
        }
        true
    }

    /// CR 508.1d: the most requirements one legal declaration can obey. Each entry is one required
    /// attacker's untaxed defenders. Only players can be capped, so an attacker that may attack
    /// anything else is always satisfied and the rest compete for the capped players.
    pub fn maximum_requirements(&self, required: &[Vec<CombatDefenderTarget>]) -> usize {
        let capped = |defender: &CombatDefenderTarget| match defender {
            CombatDefenderTarget::Player(player) => {
                self.players.contains_key(player).then_some(*player)
            }
            CombatDefenderTarget::Permanent(_) => None,
        };
        let mut assigned = BTreeMap::<PlayerId, Vec<usize>>::new();
        let choices = required
            .iter()
            .map(|defenders| defenders.iter().map(capped).collect::<Option<Vec<_>>>())
            .collect::<Vec<_>>();
        let satisfied = (0..choices.len())
            .filter(|&attacker| {
                choices[attacker].is_none()
                    || self.reassign(attacker, &choices, &mut assigned, &mut BTreeSet::new())
            })
            .count();
        satisfied.min(self.global.unwrap_or(satisfied))
    }

    /// One augmenting step: give `attacker` a capped player, moving earlier ones if that helps.
    fn reassign(
        &self,
        attacker: usize,
        choices: &[Option<Vec<PlayerId>>],
        assigned: &mut BTreeMap<PlayerId, Vec<usize>>,
        visited: &mut BTreeSet<PlayerId>,
    ) -> bool {
        for &player in choices[attacker].iter().flatten() {
            if !visited.insert(player) {
                continue;
            }
            let occupants = assigned.entry(player).or_default().clone();
            if occupants.len() < self.players[&player] {
                assigned.entry(player).or_default().push(attacker);
                return true;
            }
            for (slot, occupant) in occupants.into_iter().enumerate() {
                if self.reassign(occupant, choices, assigned, visited) {
                    assigned.entry(player).or_default()[slot] = attacker;
                    return true;
                }
            }
        }
        false
    }
}

impl GameEngine {
    pub(in super::super) fn attack_limits(&self) -> AttackLimits {
        let mut limits = AttackLimits::default();
        for object in self.state.objects.values() {
            for ability in self.active_static_ability_definitions(object.id) {
                let StaticAbilityDef::LimitAttackers { maximum, affected } = ability else {
                    continue;
                };
                let maximum = maximum as usize;
                match affected {
                    AttackLimitAffected::All => {
                        limits.global = Some(limits.global.unwrap_or(maximum).min(maximum));
                    }
                    AttackLimitAffected::AttackingController => {
                        if let Some(controller) = self.controller_of(object.id) {
                            let cap = limits.players.entry(controller).or_insert(maximum);
                            *cap = (*cap).min(maximum);
                        }
                    }
                }
            }
        }
        limits
    }

    /// Every eligible attacker with each defender it may be declared attacking (CR 508.1b-c), in
    /// battlefield order. The published assignments, the declaration check and the requirement
    /// solver all read this one relation, so extend it for a restriction on particular creatures or
    /// defenders. A creature put onto the battlefield attacking ignores it (CR 508.4c).
    pub(in super::super) fn attack_edges(
        &self,
        player: PlayerId,
    ) -> Vec<(ObjectId, Vec<(CombatDefenderTarget, PlayerId)>)> {
        let limits = self.attack_limits();
        let defenders: Vec<_> = self
            .attack_defenders()
            .into_iter()
            .filter(|(defender, _)| limits.allows_defender(*defender))
            .collect();
        let Some(player_idx) = self.state.player_idx(player) else {
            return Vec::new();
        };
        if defenders.is_empty() {
            return Vec::new();
        }
        self.state.players[player_idx]
            .battlefield
            .iter()
            .filter(|&&attacker| self.attacker_illegality(attacker, player).is_none())
            .filter_map(|&attacker| {
                let protected = self
                    .compelled_attack(attacker)
                    .map(|compelled| compelled.protected_player);
                let allowed: Vec<_> = defenders
                    .iter()
                    .copied()
                    .filter(|(defender, _)| {
                        protected
                            .is_none_or(|player| !self.is_player_or_planeswalker(*defender, player))
                    })
                    .collect();
                (!allowed.is_empty()).then_some((attacker, allowed))
            })
            .collect()
    }

    /// "They can't attack you or planeswalkers you control": not a battle that player protects.
    fn is_player_or_planeswalker(&self, defender: CombatDefenderTarget, player: PlayerId) -> bool {
        match defender {
            CombatDefenderTarget::Player(defender) => defender == player,
            CombatDefenderTarget::Permanent(permanent) => self
                .characteristics(permanent.object_id)
                .is_some_and(|c| c.controller == player && c.has_type("Planeswalker")),
        }
    }

    /// The current combat phase's own requirement on `attacker`, if it is one of the creatures the
    /// phase was added for (Illusionist's Gambit).
    fn compelled_attack(&self, attacker: ObjectId) -> Option<&crate::state::CompelledAttackers> {
        let generation = self
            .state
            .zone_change_generation
            .get(&attacker)
            .copied()
            .unwrap_or(0);
        self.state
            .phase_schedule
            .compelled_attackers()
            .filter(|compelled| compelled.contains(attacker, generation))
    }

    /// CR 508.1d: each creature that attacks if able, with the defenders it can attack for free. The
    /// active player need not pay a cost to obey a requirement, so a creature whose every defender
    /// is taxed isn't required to attack.
    fn attack_requirements(&self) -> Vec<(ObjectId, Vec<CombatDefenderTarget>)> {
        self.attack_edges(self.state.active_player_id())
            .into_iter()
            .filter(|(attacker, _)| {
                self.compelled_attack(*attacker).is_some()
                    || self.effective_combat_restriction(*attacker).must_attack
            })
            .filter_map(|(attacker, defenders)| {
                let untaxed: Vec<_> = defenders
                    .into_iter()
                    .map(|(defender, _)| defender)
                    .filter(|defender| self.attack_tax_per_attacker(*defender) == 0)
                    .collect();
                (!untaxed.is_empty()).then_some((attacker, untaxed))
            })
            .collect()
    }

    /// The creatures that attack this combat if able. Single source of truth shared by
    /// `set_attackers` enforcement and the client-facing `LegalActions` gate. Limits may keep the
    /// whole pool from attacking; [`Self::minimum_attack_requirement_count`] gives the achievable
    /// maximum.
    pub(in super::super) fn attack_requirement_ids(&self) -> Vec<ObjectId> {
        self.attack_requirements()
            .into_iter()
            .map(|(attacker, _)| attacker)
            .collect()
    }

    pub(in super::super) fn minimum_attack_requirement_count(&self) -> usize {
        let required: Vec<_> = self
            .attack_requirements()
            .into_iter()
            .map(|(_, defenders)| defenders)
            .collect();
        self.attack_limits().maximum_requirements(&required)
    }
}

/// The bands of an attack declaration: creatures sharing a nonzero band number, in order.
pub(super) fn declared_bands<'a>(
    assignments: impl Iterator<Item = &'a rv1::AttackAssignment>,
) -> Vec<Vec<ObjectId>> {
    let mut bands = BTreeMap::<u32, Vec<ObjectId>>::new();
    for assignment in assignments.filter(|assignment| assignment.band != 0) {
        bands
            .entry(assignment.band)
            .or_default()
            .push(assignment.attacker_object_id);
    }
    bands.into_values().filter(|band| band.len() > 1).collect()
}

impl GameEngine {
    /// CR 702.22c-d: a band has at most one creature without banding, and attacks one defender.
    pub(super) fn validate_attacking_bands(
        &self,
        assignments: &[rv1::AttackAssignment],
        parsed: &HashMap<ObjectId, CombatAttackAssignment>,
    ) -> Result<(), EngineError> {
        let bands = declared_bands(assignments.iter());
        let banded = assignments.iter().filter(|a| a.band != 0).count();
        if banded != bands.iter().map(Vec::len).sum::<usize>() {
            return Err(EngineError::Illegal("a band needs two or more creatures"));
        }
        for band in &bands {
            let without_banding = band
                .iter()
                .filter(|&&id| !self.effective_has_keyword(id, Keyword::Banding))
                .count();
            if without_banding > 1 {
                return Err(EngineError::Illegal(
                    "a band can have only one creature without banding",
                ));
            }
            let mut defenders = band.iter().map(|id| parsed[id].defender);
            let first = defenders.next();
            if defenders.any(|defender| Some(defender) != first) {
                return Err(EngineError::Illegal(
                    "a band must attack a single player or permanent",
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two creatures that may attack only one capped player share its cap with a creature that has
    /// another choice, whichever order they are listed in.
    #[test]
    fn requirements_are_matched_to_capped_defenders() {
        let player = CombatDefenderTarget::Player;
        let limits = |global, players: &[(PlayerId, usize)]| AttackLimits {
            global,
            players: players.iter().copied().collect(),
        };
        let required = [vec![player(1), player(2)], vec![player(1)], vec![player(1)]];
        assert_eq!(limits(None, &[]).maximum_requirements(&required), 3);
        assert_eq!(limits(Some(2), &[]).maximum_requirements(&required), 2);
        assert_eq!(limits(None, &[(1, 1)]).maximum_requirements(&required), 2);
        let capped = limits(None, &[(1, 1), (2, 1)]);
        assert_eq!(capped.maximum_requirements(&required), 2);
        let capped = limits(None, &[(1, 2), (2, 1)]);
        assert_eq!(capped.maximum_requirements(&required), 3);
        assert_eq!(capped.maximum_requirements(&[]), 0);
    }
}
