//! CR 508.4: an ability's own source card entering the battlefield tapped and attacking.
//! Ninjutsu inherits its defender from the returned attacker; a graveyard triggered ability
//! (Persistent Marshstalker) has its controller choose the player, planeswalker or battle as
//! the card enters. Both share one entry path.
use super::*;

/// The public defender prompt for a returning card. The shared `AttackingTokenDefender` choice
/// carries the engine's combat-defender options, so clients answer it the same way.
pub(in crate::engine) fn ability_source_defender_choice_event(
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
    pub(in crate::engine) fn returned_attacker_assignment_for(
        &self,
        source_id: ObjectId,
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
            object_id: source_id,
            zone_change_generation: self
                .state
                .zone_change_generation
                .get(&source_id)
                .copied()
                .unwrap_or(0),
            controller_at_event: self.state.objects.get(&source_id).map_or(0, |o| o.owner),
        };
        Ok(CombatAttackAssignment {
            attacker,
            defender,
            defending_player: option.defending_player_id,
        })
    }

    /// Put `item`'s exact source onto the battlefield tapped, attacking `assignment` when one
    /// is given (CR 508.4). Without one it still enters tapped but is never an attacking
    /// creature (cf. CR 508.4a, 508.4b). Returns true when an entry replacement choice parked the entry.
    pub(in crate::engine) fn enter_ability_source_tapped_and_attacking(
        &mut self,
        item: &StackItem,
        controller: PlayerId,
        spell_label: &str,
        assignment: Option<CombatAttackAssignment>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let source_id = item
            .source_permanent_id
            .ok_or(EngineError::Illegal("ability source missing"))?;
        let object = self
            .state
            .objects
            .get(&source_id)
            .ok_or(EngineError::Illegal("ability source missing"))?;
        let owner = object.owner;
        let from_zone = object.zone;
        let object_label = object_display_name(&self.state, self.registry, source_id);
        let completion = match assignment {
            Some(assignment) => BattlefieldEntryCompletion::Ninjutsu {
                owner,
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
        match self.begin_battlefield_entry(
            item.clone(),
            BattlefieldEntryEvent {
                face_index: item.face_index,
                tapped: true,
                ..BattlefieldEntryEvent::new(source_id, controller, self.player_life_snapshot())
            },
            completion,
            events,
        )? {
            super::super::replacement::BattlefieldEntryProgress::Parked => Ok(true),
            super::super::replacement::BattlefieldEntryProgress::Skipped(entry) => {
                self.restore_skipped_battlefield_entry(&entry)?;
                Ok(false)
            }
            super::super::replacement::BattlefieldEntryProgress::Ready(entry) => {
                self.commit_battlefield_entry(*entry, None, events)?;
                events.push(ev_log(if assignment.is_some() {
                    format!("{spell_label} puts {object_label} onto the battlefield tapped and attacking.")
                } else {
                    format!("{spell_label} puts {object_label} onto the battlefield tapped.")
                }));
                events.push(permanent_moved_event(
                    &self.state,
                    source_id,
                    owner,
                    rv1::permanent_moved::Destination::Battlefield,
                ));
                if let Some(assignment) = assignment
                    .and_then(|assignment| self.add_returned_attacker(source_id, assignment))
                {
                    events.push(rv1::RuledEvent {
                        ev: Some(rv1::ruled_event::Ev::AttackersAdded(rv1::AttackersAdded {
                            assignments: vec![assignment],
                        })),
                    });
                }
                Ok(false)
            }
        }
    }

    /// CR 508.4: the returning card's controller chose what it attacks; enter it, then resume
    /// the ability (an authored Program continues after this operation).
    pub(super) fn finish_ability_source_attack_defender_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::AbilitySourceAttackDefender {
            stack,
            current_options,
        } = &pending.continuation
        else {
            unreachable!("ability-source defender choice routed by caller")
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
        let source_id = stack
            .item
            .source_permanent_id
            .ok_or(EngineError::Illegal("ability source missing"))?;
        let assignment = self.returned_attacker_assignment_for(source_id, &choice)?;
        let controller = stack.item.controller;
        let spell_label = object_display_name(&self.state, self.registry, source_id);
        let mut events = Vec::new();
        if self.enter_ability_source_tapped_and_attacking(
            &stack.item,
            controller,
            &spell_label,
            Some(assignment),
            &mut events,
        )? {
            return Ok(finish_with_events(self, events));
        }
        stack.record_operation_completion(OperationResults::default());
        self.resume_parked_stack(stack, events)
    }
}
