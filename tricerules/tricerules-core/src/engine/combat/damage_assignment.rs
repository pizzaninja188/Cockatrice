//! Combat damage: who divides it, how it may be divided, and dealing it (CR 510, 702.19, 702.22j-k).
//!
//! Each combat damage step starts by asking for every division that is a real choice. The answers
//! belong to that step alone: a later step, or a change in who is fighting, starts afresh.
use super::super::damage::DamageSpec;
use super::*;

/// One creature's combat damage waiting to be divided in the current combat damage step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct CombatDamageOffer {
    pub source: ObjectId,
    /// The player who divides it.
    pub assigner: PlayerId,
    pub total: u32,
    /// Each creature it may be dealt to, with the damage still needed for that to be lethal.
    pub recipients: Vec<(ObjectId, u32)>,
    /// CR 702.19b: the rest may go to the player or permanent under attack.
    pub may_assign_to_defender: bool,
}

impl CombatDamageOffer {
    pub fn wire(&self) -> rv1::CombatDamageOffer {
        rv1::CombatDamageOffer {
            source_id: self.source,
            total_damage: self.total,
            recipients: self
                .recipients
                .iter()
                .map(|&(object_id, lethal_damage)| rv1::CombatDamageRecipient {
                    object_id,
                    lethal_damage,
                })
                .collect(),
            may_assign_to_defender: self.may_assign_to_defender,
        }
    }
}

/// A source with a choice of how to divide its damage.
struct Division {
    source: ObjectId,
    is_attacker: bool,
    assigner: PlayerId,
    recipients: Vec<ObjectId>,
    may_assign_to_defender: bool,
}

impl GameEngine {
    /// CR 510.1a: the damage `id` assigns this step, unless it assigns none.
    fn combat_damage_amount(
        &self,
        combat: &CombatState,
        pass: DamagePass,
        id: ObjectId,
        is_attacker: bool,
    ) -> Option<u32> {
        let on_battlefield = self
            .state
            .objects
            .get(&id)
            .is_some_and(|object| object.zone == Zone::Battlefield);
        (on_battlefield && object_participates_in_pass(self, combat, pass, id, is_attacker))
            .then(|| self.effective_power(id).unwrap_or(0))
            .filter(|&power| power > 0)
    }

    /// CR 702.22j-k: the player who divides a creature's damage. Fighting a creature with banding
    /// hands that choice to the other side.
    fn combat_damage_assigner(
        &self,
        recipients: &[ObjectId],
        usual: PlayerId,
        with_banding: PlayerId,
    ) -> PlayerId {
        let assigner = if recipients
            .iter()
            .any(|&id| self.effective_has_keyword(id, Keyword::Banding))
        {
            with_banding
        } else {
            usual
        };
        // Only a player still in the game can answer.
        if self
            .state
            .player_idx(assigner)
            .is_some_and(|index| !self.state.players[index].has_lost)
        {
            assigner
        } else {
            self.state.active_player_id()
        }
    }

    fn attacker_division(&self, combat: &CombatState, attacker: ObjectId) -> Option<Division> {
        let active = self.state.active_player_id();
        let recipients = combat.blockers.get(&attacker)?.clone();
        let has = |id, keyword| self.effective_has_keyword(id, keyword);
        // CR 702.22j lets the defending player divide it only among the blockers, trample or not.
        let may_assign_to_defender = !recipients.is_empty()
            && has(attacker, Keyword::Trample)
            && !recipients.iter().any(|&id| has(id, Keyword::Banding))
            && self.combat_defender_recipient(combat, attacker).is_some();
        (recipients.len() > 1 || may_assign_to_defender).then(|| Division {
            source: attacker,
            is_attacker: true,
            assigner: self.combat_damage_assigner(
                &recipients,
                self.controller_of(attacker).unwrap_or(active),
                combat
                    .attack_assignments
                    .get(&attacker)
                    .map_or(active, |assignment| assignment.defending_player),
            ),
            recipients,
            may_assign_to_defender,
        })
    }

    fn blocker_division(&self, combat: &CombatState, blocker: ObjectId) -> Option<Division> {
        let active = self.state.active_player_id();
        let recipients = combat.blocked_by(blocker);
        (recipients.len() > 1).then(|| Division {
            source: blocker,
            is_attacker: false,
            assigner: self.combat_damage_assigner(
                &recipients,
                self.controller_of(blocker).unwrap_or(active),
                active,
            ),
            recipients,
            may_assign_to_defender: false,
        })
    }

    /// The damage every creature assigns this step, as (source, recipient, amount): each
    /// attacker's blockers first, then the attacker. A division not yet answered adds nothing.
    fn combat_damage_edges(
        &self,
        combat: &CombatState,
        pass: DamagePass,
    ) -> Vec<(ObjectId, DamageRecipient, u32)> {
        let answered = |source: ObjectId, recipient: ObjectId| {
            combat
                .damage_assignments
                .get(&source)
                .into_iter()
                .flatten()
                .find(|(id, _)| *id == recipient)
                .map_or(0, |&(_, amount)| amount)
        };
        let mut edges = Vec::new();
        for &attacker in &combat.attacking {
            let blockers = combat
                .blockers
                .get(&attacker)
                .map_or(&[][..], Vec::as_slice);
            for &blocker in blockers {
                let Some(power) = self.combat_damage_amount(combat, pass, blocker, false) else {
                    continue;
                };
                let amount = match self.blocker_division(combat, blocker) {
                    Some(_) => answered(blocker, attacker),
                    None => power,
                };
                edges.push((blocker, DamageRecipient::Permanent(attacker), amount));
            }
            let Some(power) = self.combat_damage_amount(combat, pass, attacker, true) else {
                continue;
            };
            let divided = self.attacker_division(combat, attacker).is_some();
            for &blocker in blockers {
                let amount = if divided {
                    answered(attacker, blocker)
                } else {
                    power
                };
                edges.push((attacker, DamageRecipient::Permanent(blocker), amount));
            }
            let to_defender = if divided {
                combat
                    .trample_player_damage
                    .get(&attacker)
                    .copied()
                    .unwrap_or(0)
            } else if blockers.is_empty()
                && (!combat.is_blocked(attacker)
                    || self.effective_has_keyword(attacker, Keyword::Trample))
            {
                // CR 510.1b-c: a blocked creature with no creature left blocking it assigns no
                // damage, unless trample assigns it all to the defender (CR 702.19d).
                power
            } else {
                0
            };
            if let Some(recipient) = self.combat_defender_recipient(combat, attacker) {
                edges.push((attacker, recipient, to_defender));
            }
        }
        edges.retain(|&(_, _, amount)| amount > 0);
        edges
    }

    fn next_damage_pass(&self, combat: &CombatState) -> DamagePass {
        if !combat.first_strike_damage_done && combat_needs_first_strike_step(self, combat) {
            DamagePass::FirstStrike
        } else {
            DamagePass::Normal
        }
    }

    /// The divisions the current combat damage step still waits for. CR 510.1: attackers' damage
    /// is announced before blockers', each side's in APNAP order. Only the first waiting player's
    /// run is offered, and they may answer it in any order. Tramplers come last among attackers,
    /// because what the others assign can make a blocker's lethal damage smaller (CR 702.19b).
    ///
    /// Each division is checked as it is answered rather than all together (CR 510.1e), so two
    /// tramplers in one band cannot rely on damage the other has yet to assign.
    pub(in super::super) fn combat_damage_offers(&self) -> Vec<CombatDamageOffer> {
        let Some(combat) = self
            .state
            .combat
            .as_ref()
            .filter(|combat| combat.assign_combat_damage_phase)
        else {
            return Vec::new();
        };
        let pass = self.next_damage_pass(combat);
        let attackers = combat
            .attacking
            .iter()
            .filter_map(|&id| self.attacker_division(combat, id));
        let blockers = combat
            .blocking
            .iter()
            .filter_map(|&id| self.blocker_division(combat, id));
        let mut due: Vec<_> = attackers
            .chain(blockers)
            .filter(|division| !combat.damage_assignments.contains_key(&division.source))
            .filter_map(|division| {
                let total =
                    self.combat_damage_amount(combat, pass, division.source, division.is_attacker)?;
                Some((division, total))
            })
            .collect();
        due.sort_by_key(|(division, _)| {
            (
                !division.is_attacker,
                self.state.apnap_rank(division.assigner),
                division.may_assign_to_defender,
            )
        });
        let Some(assigner) = due.first().map(|(division, _)| division.assigner) else {
            return Vec::new();
        };
        let edges = self.combat_damage_edges(combat, pass);
        due.into_iter()
            .take_while(|(division, _)| division.assigner == assigner)
            .map(|(division, total)| CombatDamageOffer {
                source: division.source,
                assigner,
                total,
                recipients: division
                    .recipients
                    .iter()
                    .map(|&id| (id, self.lethal_combat_damage(&edges, division.source, id)))
                    .collect(),
                may_assign_to_defender: division.may_assign_to_defender,
            })
            .collect()
    }

    /// CR 702.19b, 702.2c: the damage `source` must assign to `recipient` for its assigned damage
    /// to be lethal, given what is marked on it and what the other `edges` assign to it.
    fn lethal_combat_damage(
        &self,
        edges: &[(ObjectId, DamageRecipient, u32)],
        source: ObjectId,
        recipient: ObjectId,
    ) -> u32 {
        let deathtouch = |id| self.effective_has_keyword(id, Keyword::Deathtouch);
        let marked = self
            .state
            .objects
            .get(&recipient)
            .map_or(0, |object| object.damage);
        let mut remaining = self
            .effective_toughness(recipient)
            .unwrap_or(0)
            .saturating_sub(marked);
        for &(other, to, amount) in edges {
            if other != source && to == DamageRecipient::Permanent(recipient) {
                if deathtouch(other) {
                    return 0;
                }
                remaining = remaining.saturating_sub(amount);
            }
        }
        if deathtouch(source) {
            remaining.min(1)
        } else {
            remaining
        }
    }

    /// CR 510.1: a combat damage step begins. Ask for its divisions, or deal its damage at once
    /// when nobody has any.
    pub(in super::super) fn begin_combat_damage_step(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let combat = self
            .state
            .combat
            .as_mut()
            .ok_or(EngineError::Illegal("combat?"))?;
        combat.clear_damage_assignments();
        combat.assign_combat_damage_phase = true;
        let Some(assigner) = self.combat_damage_offers().first().map(|o| o.assigner) else {
            return self.finish_combat_damage_assignment(events);
        };
        self.clear_step_mana_pools();
        self.state.passes_since_stack_change = 0;
        self.give_priority_to_assigner(assigner);
        events.push(ev_log("Proceeding to combat damage assignment.".into()));
        events.push(ev_phase(self, rv1::PhaseId::AssignCombatDamage));
        events.push(ev_priority_changed(self));
        Ok(())
    }

    fn give_priority_to_assigner(&mut self, assigner: PlayerId) {
        if let Some(index) = self.state.player_idx(assigner) {
            self.state.priority_idx = index;
        }
    }

    fn finish_combat_damage_assignment(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        if let Some(combat) = self.state.combat.as_mut() {
            combat.assign_combat_damage_phase = false;
        }
        self.resolve_combat_damage_step(events)
    }

    /// After an answer or a departure: hand the open window to whoever divides next, or deal the
    /// damage once nothing is left to divide.
    pub(in super::super) fn continue_combat_damage_assignment(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        if self.state.blocking_choice() != Some(BlockingChoice::CombatDamage) {
            return Ok(());
        }
        self.reconcile_combat_characteristics(events);
        let Some(assigner) = self.combat_damage_offers().first().map(|o| o.assigner) else {
            return self.finish_combat_damage_assignment(events);
        };
        if self.state.priority_player_id() != assigner {
            self.give_priority_to_assigner(assigner);
            events.push(ev_priority_changed(self));
        }
        Ok(())
    }

    /// CR 510.1c-d: record how `player` divides one creature's combat damage. The post-command
    /// boundary moves the step on.
    pub(in super::super) fn assign_combat_damage(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        assignments: &[(ObjectId, u32)],
        defender_damage: u32,
    ) -> Result<RuledEventBatch, EngineError> {
        let offers = self.combat_damage_offers();
        let Some(first) = offers.first() else {
            return Err(EngineError::Illegal("combat damage assignment not open"));
        };
        if first.assigner != player {
            return Err(EngineError::Illegal(
                "another player is assigning combat damage",
            ));
        }
        let offer =
            offers
                .iter()
                .find(|offer| offer.source == source)
                .ok_or(EngineError::Illegal(
                    "this creature's combat damage is not yours to assign now",
                ))?;
        let assigned: HashMap<ObjectId, u32> = assignments.iter().copied().collect();
        if assigned.len() != assignments.len()
            || assigned.len() != offer.recipients.len()
            || offer
                .recipients
                .iter()
                .any(|(id, _)| !assigned.contains_key(id))
        {
            return Err(EngineError::Illegal(
                "assignments must list each recipient exactly once",
            ));
        }
        if defender_damage > 0 {
            if !offer.may_assign_to_defender {
                return Err(EngineError::Illegal(
                    "this damage can't be assigned to what the creature is attacking",
                ));
            }
            // CR 702.19b: short of lethal damage to every blocker, none may trample over.
            if offer
                .recipients
                .iter()
                .any(|(id, lethal)| assigned[id] < *lethal)
            {
                return Err(EngineError::Illegal(
                    "trample: must assign lethal damage to each blocker before assigning to player",
                ));
            }
        }
        let sum = assignments
            .iter()
            .try_fold(defender_damage, |sum, (_, damage)| sum.checked_add(*damage));
        if sum != Some(offer.total) {
            return Err(EngineError::Illegal(
                "assigned damage must equal the creature's power",
            ));
        }

        let combat = self
            .state
            .combat
            .as_mut()
            .ok_or(EngineError::Illegal("not in combat"))?;
        combat
            .damage_assignments
            .insert(source, assignments.to_vec());
        if defender_damage > 0 {
            combat.trample_player_damage.insert(source, defender_damage);
        }
        let mut batch = RuledEventBatch::default();
        batch.events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::CombatDamageAssigned(
                rv1::CombatDamageAssigned {
                    source_id: source,
                    assignments: assignments
                        .iter()
                        .map(|&(recipient_id, damage)| rv1::DamagePair {
                            recipient_id,
                            damage,
                        })
                        .collect(),
                },
            )),
        });
        let name = object_display_name(&self.state, self.registry, source);
        batch
            .events
            .push(ev_log(format!("Combat damage assigned for {name}.")));
        Ok(batch)
    }

    /// CR 510.2: deal the damage assigned in this step as one simultaneous batch. It parks before
    /// committing anything if players must order replacement effects.
    pub(in super::super) fn resolve_combat_damage(
        &mut self,
        combat: &CombatState,
        pass: DamagePass,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        self.state.combat_damage_priority_pending = true;
        let damage = self
            .combat_damage_edges(combat, pass)
            .into_iter()
            .map(|(source, recipient, amount)| DamageSpec {
                event: DamageEvent::combat(
                    source,
                    self.controller_of(source)
                        .unwrap_or(self.state.active_player_id()),
                    object_display_name(&self.state, self.registry, source),
                    recipient,
                    amount,
                ),
                source_has_deathtouch: self.effective_has_keyword(source, Keyword::Deathtouch),
                source_has_lifelink: self.effective_has_keyword(source, Keyword::Lifelink),
            })
            .collect();
        if let Some(completed) = self.process_prepared_combat_damage_batch(damage, events)? {
            self.commit_completed_damage_batch(&completed, events)?;
        }
        Ok(())
    }
}
