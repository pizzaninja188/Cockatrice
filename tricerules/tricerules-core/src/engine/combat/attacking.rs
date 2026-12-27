use super::*;
use std::collections::BTreeMap;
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

    /// Current legal edges form a complete eligible-attacker × defender relation. Each
    /// flagged creature contributes one unweighted requirement (CR 508.1d). Recipient-specific
    /// requirements must extend this solver and its edge producer together.
    pub fn maximum_requirements(
        &self,
        pool_size: usize,
        defenders: &[(CombatDefenderTarget, PlayerId)],
    ) -> usize {
        let mut capacity = 0usize;
        for (defender, _) in defenders {
            match defender {
                CombatDefenderTarget::Player(player) => {
                    let Some(maximum) = self.players.get(player) else {
                        capacity = pool_size;
                        break;
                    };
                    capacity = capacity.saturating_add(*maximum).min(pool_size);
                }
                CombatDefenderTarget::Permanent(_) => {
                    capacity = pool_size;
                    break;
                }
            }
        }
        capacity
            .min(pool_size)
            .min(self.global.unwrap_or(pool_size))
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

    pub(in super::super) fn minimum_attack_requirement_count(&self) -> usize {
        let limits = self.attack_limits();
        let untaxed_defenders = self
            .attack_defenders()
            .into_iter()
            .filter(|(defender, _)| {
                limits.allows_defender(*defender) && self.attack_tax_per_attacker(*defender) == 0
            })
            .collect::<Vec<_>>();
        self.attack_limits()
            .maximum_requirements(self.attack_requirement_ids().len(), &untaxed_defenders)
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
