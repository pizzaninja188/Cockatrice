//! CR 508.4: a card put onto the battlefield tapped and attacking by a resolving ability.
//! Ninjutsu inherits its defender from the returned attacker. A graveyard trigger returning its
//! own source (Persistent Marshstalker) and a card put in from a hand (Summoner's Grimoire) have
//! their controller choose the player, planeswalker or battle as the card enters.
use super::*;

/// The public defender prompt for a card about to enter. The shared `AttackingTokenDefender` choice
/// carries the engine's combat-defender options, so clients answer it the same way.
fn attacking_entry_choice_event(
    deciding_player: PlayerId,
    stack_object_id: ObjectId,
    prompt: &str,
    options: Vec<rv1::CombatDefenderOption>,
) -> rv1::RuledEvent {
    rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                deciding_player_id: deciding_player,
                source_object_id: stack_object_id,
                prompt_text: prompt.to_string(),
                choice_kind: rv1::ChoiceKind::AttackingTokenDefender as i32,
                min: 1,
                max: 1,
                combat_defender_options: options,
                ..Default::default()
            },
        )),
    }
}

impl GameEngine {
    /// The engine-side assignment for one legal combat-defender option. The attacker is a
    /// placeholder: `add_returned_attacker` rebinds it to the entered permanent.
    fn returned_attacker_assignment_for(
        &self,
        object_id: ObjectId,
        option: &rv1::CombatDefenderOption,
    ) -> Result<CombatAttackAssignment, EngineError> {
        let defender_ref = option
            .defender
            .as_ref()
            .ok_or(EngineError::Illegal("attacking defender missing"))?;
        let defender = match rv1::TargetRefKind::try_from(defender_ref.kind) {
            Ok(rv1::TargetRefKind::Player) => {
                CombatDefenderTarget::Player(defender_ref.object_id as PlayerId)
            }
            Ok(rv1::TargetRefKind::Permanent) => {
                CombatDefenderTarget::Permanent(TriggerObjectRef {
                    object_id: defender_ref.object_id,
                    zone_change_generation: option.defender_zone_change_generation,
                    controller_at_event: self
                        .controller_of(defender_ref.object_id)
                        .ok_or(EngineError::Illegal("attacking defender missing"))?,
                })
            }
            _ => return Err(EngineError::Illegal("invalid attacking defender kind")),
        };
        let attacker = TriggerObjectRef {
            object_id,
            zone_change_generation: self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            controller_at_event: self.state.objects.get(&object_id).map_or(0, |o| o.owner),
        };
        Ok(CombatAttackAssignment {
            attacker,
            defender,
            defending_player: option.defending_player_id,
        })
    }

    /// Put one card onto the battlefield tapped and attacking. Without a `paid` assignment
    /// (Ninjutsu's), the entrant's controller chooses the player, planeswalker or battle it
    /// attacks as it enters, whatever the attack that caused this is attacking (CR 508.4).
    /// `prompt_name` names the card in that public prompt; a card in a hidden zone isn't named.
    /// Returns the resolution to continue, or `None` while a choice is pending.
    pub(in crate::engine) fn begin_attacking_entry(
        &mut self,
        stack: ParkedStackResolution,
        entry: BattlefieldEntryEvent,
        spell_label: &str,
        prompt_name: &str,
        paid: Option<CombatAttackAssignment>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<ParkedStackResolution>, EngineError> {
        if paid.is_some() {
            return self.enter_attacking(stack, entry, spell_label, paid, events);
        }
        // CR 506.3b, 508.4a: outside a declared attack, or under a nonattacking player's control,
        // it enters but is never an attacking creature.
        let controller = entry.destination_controller;
        let can_attack = controller == self.state.active_player_id()
            && self
                .state
                .combat
                .as_ref()
                .is_some_and(|combat| combat.attackers_declared);
        let options = if can_attack {
            self.legal_combat_defender_options()
        } else {
            Vec::new()
        };
        match options.as_slice() {
            [] => self.enter_attacking(stack, entry, spell_label, None, events),
            [option] => {
                let assignment = self.returned_attacker_assignment_for(entry.object_id, option)?;
                self.enter_attacking(stack, entry, spell_label, Some(assignment), events)
            }
            _ => {
                let prompt = format!("Choose what {prompt_name} enters attacking ({spell_label}).");
                events.push(attacking_entry_choice_event(
                    controller,
                    stack.item.id,
                    &prompt,
                    options.clone(),
                ));
                self.state.pending_resolution = Some(PendingResolution::new_choice(
                    controller,
                    PendingResolutionPresentation {
                        source_object_id: stack.item.id,
                        candidates: Vec::new(),
                        min: 1,
                        max: 1,
                        ordered: false,
                        prompt,
                        choice_kind: rv1::ChoiceKind::AttackingTokenDefender,
                        unique_names: false,
                    },
                    ResolutionContinuation::AttackingEntryDefender {
                        stack,
                        generation: self.zone_generation(entry.object_id),
                        entry: Box::new(entry),
                        spell_label: spell_label.to_string(),
                        current_options: options,
                    },
                ));
                Ok(None)
            }
        }
    }

    fn zone_generation(&self, object_id: ObjectId) -> u64 {
        self.state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0)
    }

    /// Commit the entry tapped, attacking `assignment` when one is given. Returns `None` when an
    /// entry replacement choice parked it; the rest of the resolution then continues from there.
    fn enter_attacking(
        &mut self,
        mut stack: ParkedStackResolution,
        mut entry: BattlefieldEntryEvent,
        spell_label: &str,
        assignment: Option<CombatAttackAssignment>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<ParkedStackResolution>, EngineError> {
        entry.tapped = true;
        let object_id = entry.object_id;
        let object = self
            .state
            .objects
            .get(&object_id)
            .ok_or(EngineError::Illegal("attacking entrant missing"))?;
        let owner = object.owner;
        let from_zone = object.zone;
        let object_label = object_display_name(&self.state, self.registry, object_id);
        let completion = match assignment {
            Some(assignment) => BattlefieldEntryCompletion::Attacking {
                owner,
                spell_label: spell_label.to_string(),
                object_label: object_label.clone(),
                assignment,
            },
            None => BattlefieldEntryCompletion::ResolutionEffect {
                owner,
                spell_label: spell_label.to_string(),
                object_label: object_label.clone(),
                from_zone,
                triggered_return_generation: None,
            },
        };
        match self.begin_battlefield_entry(stack.item.clone(), entry, completion, events)? {
            super::super::replacement::BattlefieldEntryProgress::Parked => {
                self.transfer_entry_choice_resume(&stack);
                return Ok(None);
            }
            super::super::replacement::BattlefieldEntryProgress::Skipped(entry) => {
                self.restore_skipped_battlefield_entry(&entry)?;
            }
            super::super::replacement::BattlefieldEntryProgress::Ready(entry) => {
                self.commit_battlefield_entry(*entry, None, events)?;
                if let Some(assignment) = assignment {
                    self.finish_attacking_entry(
                        object_id,
                        owner,
                        spell_label,
                        &object_label,
                        assignment,
                        events,
                    );
                } else {
                    events.push(ev_log(format!(
                        "{spell_label} puts {object_label} onto the battlefield tapped."
                    )));
                    events.push(permanent_moved_event(
                        &self.state,
                        object_id,
                        owner,
                        rv1::permanent_moved::Destination::Battlefield,
                    ));
                }
            }
        }
        stack.record_operation_completion(OperationResults::default());
        Ok(Some(stack))
    }

    /// Announce an entrant that has just been committed and add it to combat.
    pub(in crate::engine) fn finish_attacking_entry(
        &mut self,
        object_id: ObjectId,
        owner: PlayerId,
        spell_label: &str,
        object_label: &str,
        assignment: CombatAttackAssignment,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        events.push(ev_log(format!(
            "{spell_label} puts {object_label} onto the battlefield tapped and attacking."
        )));
        events.push(permanent_moved_event(
            &self.state,
            object_id,
            owner,
            rv1::permanent_moved::Destination::Battlefield,
        ));
        if let Some(assignment) = self.add_returned_attacker(object_id, assignment) {
            events.push(rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::AttackersAdded(rv1::AttackersAdded {
                    assignments: vec![assignment],
                })),
            });
        }
    }

    /// CR 508.4: the entrant's controller chose what it attacks; enter it, then resume.
    pub(super) fn finish_attacking_entry_defender_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::AttackingEntryDefender {
            stack,
            entry,
            generation,
            spell_label,
            current_options,
        } = &pending.continuation
        else {
            unreachable!("attacking-entry defender choice routed by caller")
        };
        if decision != rv1::ResolutionChoiceDecision::Unspecified
            || !answer.chosen_object_ids.is_empty()
            || answer.cast_spell.is_some()
            || answer.spell_cast_announcement.is_some()
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "attacking defender requires one structured choice",
            ));
        }
        let Some(choice) = answer.chosen_combat_defender else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("attacking defender missing"));
        };
        if !current_options.contains(&choice)
            || !self.legal_combat_defender_options().contains(&choice)
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("illegal or stale attacking defender"));
        }
        let mut stack = stack.clone();
        let entry = (**entry).clone();
        let mut events = Vec::new();
        if self.zone_generation(entry.object_id) != *generation {
            // CR 400.7: it is no longer the object the instruction found.
            stack.record_operation_completion(OperationResults::default());
            return self.resume_parked_stack(stack, events);
        }
        let assignment = self.returned_attacker_assignment_for(entry.object_id, &choice)?;
        match self.enter_attacking(stack, entry, spell_label, Some(assignment), &mut events)? {
            Some(stack) => self.resume_parked_stack(stack, events),
            None => Ok(finish_with_events(self, events)),
        }
    }
}
