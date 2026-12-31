use super::damage::{DamageClassification, DamageEvent, DamageRecipient};
use super::events::{ev_log, ev_priority_changed, ev_trigger_order_required};
use super::presentation::{ability_presentation, child_presentation_ref};
use super::targeting::{
    ability_mode_program, ability_program, compute_ability_targets_with_context_and_program,
    legal_target_group_has_minimum, target_schema_with_program, TargetSourceIdentity,
};
use super::*;
use crate::engine::events::ev_log_ability;
use tricerules_card_model::PresentationPathComponent;

/// One triggered ability that matched an event and is about to go on the stack (or be parked for
/// target selection) — the unit a trigger scan yields and [`GameEngine::push_trigger`] consumes.
///
/// The complete ability definition is captured when it triggers. This is required for abilities
/// granted by continuous effects, which can disappear before the trigger reaches the stack.
#[derive(Clone)]
pub(super) struct CollectedTrigger {
    pub captured_spell: Option<Box<StackItem>>,
    pub source_id: ObjectId,
    pub card_id: String,
    pub source_label: String,
    pub face_index: usize,
    pub source_zone_change: u64,
    pub source_face_change: u64,
    /// Event-time/LKI characteristics of the permanent whose ability triggered. Synthetic
    /// delayed triggers are not abilities of their historical source and therefore omit this.
    pub source_fact: Option<TurnObjectFact>,
    /// Extra trigger instances fixed at the event boundary. Trigger placement can be delayed by
    /// cost payment and must not re-evaluate a modifier that appeared or disappeared meanwhile.
    pub additional_instances: u32,
    /// The permanent whose entering caused this ability to trigger, as it entered (CR 603.2d).
    /// The entrants that made it trigger: one, or every one a grouped entry trigger observed.
    pub caused_by_entering: Vec<TurnObjectFact>,
    /// The objects "whenever one or more ... are put into exile" observed, as they are in exile.
    pub exiled_group: Vec<TriggerObjectRef>,
    /// CR 603.3d: the ability's controller — the controller of its source permanent.
    pub controller: PlayerId,
    pub ability_index: usize,
    pub ability_origin: Option<TriggerAbilityOrigin>,
    pub presentation: Option<rv1::PresentationRef>,
    pub ability: TriggeredAbilityDef,
    pub ability_text: String,
    /// The event's affected player ("that player"), when distinct from the ability controller.
    pub trigger_context: TriggerContext,
}

fn trigger_ability_path(
    origin: &TriggerAbilityOrigin,
    ability: &TriggeredAbilityDef,
) -> Vec<tricerules_card_model::AbilityId> {
    match origin {
        TriggerAbilityOrigin::Printed(definition)
        | TriggerAbilityOrigin::StaticGrant { definition, .. } => definition.ability_path.clone(),
        TriggerAbilityOrigin::ResolvingGrant {
            definition: Some(definition),
            ..
        } => definition.ability_path.clone(),
        TriggerAbilityOrigin::SpellKeyword(_)
        | TriggerAbilityOrigin::ResolvingGrant {
            definition: None, ..
        } => {
            vec![ability.ability_id.clone()]
        }
    }
}

impl GameEngine {
    /// Build a captured emblem trigger without inventing a permanent source fact. Both zone and
    /// cast observers use the same immutable child definition and presentation provenance.
    pub(super) fn captured_emblem_trigger(
        &self,
        emblem: &StaticEmblemInstance,
        trigger_context: TriggerContext,
    ) -> Option<CollectedTrigger> {
        let captured = emblem.triggered_ability.as_ref()?;
        let face = self
            .registry
            .get(&captured.card_id)?
            .face(captured.face_index)?;
        let ability_text = captured.ability.fallback_text(&emblem.display_name);
        let presentation = super::presentation::presentation_ref(
            self.registry,
            &captured.card_id,
            &face.face_id,
            [
                PresentationPathComponent::Ability(captured.parent_ability_id.clone()),
                PresentationPathComponent::Ability(captured.ability.ability_id.clone()),
            ],
            &captured.ability.presentation,
            ability_text.clone(),
        );
        Some(CollectedTrigger {
            captured_spell: None,
            source_id: emblem.object_id,
            card_id: captured.card_id.clone(),
            source_label: emblem.display_name.clone(),
            face_index: captured.face_index,
            source_zone_change: 0,
            source_face_change: 0,
            source_fact: None,
            additional_instances: 0,
            caused_by_entering: Vec::new(),
            exiled_group: Vec::new(),
            controller: emblem.controller,
            ability_index: 0,
            ability_origin: None,
            presentation: Some(presentation),
            ability: captured.ability.clone(),
            ability_text,
            trigger_context,
        })
    }

    fn spell_cast_trigger_matches(
        &self,
        condition: &TriggerCondition,
        fact: &crate::state::SpellCastFact,
        controller: PlayerId,
    ) -> bool {
        if matches!(
            condition,
            TriggerCondition::WheneverPlayerCastsOrCopiesSpell { .. }
        ) {
            return self.cast_or_copy_trigger_matches(
                condition,
                fact.caster,
                &fact.matched_card_types,
                controller,
            );
        }
        let TriggerCondition::WheneverPlayerCastsSpell {
            caster,
            filter,
            ordinal,
            ordinal_scope,
        } = condition
        else {
            return false;
        };
        if !self.relative_player_matches(*caster, fact.caster, controller)
            || !super::history::spell_cast_matches(&self.state, filter, fact, controller)
        {
            return false;
        }
        ordinal.is_none_or(|expected| {
            let actual = match ordinal_scope {
                CastOrdinalScope::AllSpells => fact.ordinal,
                CastOrdinalScope::MatchingFilter => self
                    .state
                    .turn_history
                    .current
                    .spell_casts
                    .iter()
                    .filter(|prior| {
                        prior.caster == fact.caster
                            && prior.ordinal <= fact.ordinal
                            && super::history::spell_cast_matches(
                                &self.state,
                                filter,
                                prior,
                                controller,
                            )
                    })
                    .count() as u32,
            };
            expected == actual
        })
    }

    fn cast_or_copy_trigger_matches(
        &self,
        condition: &TriggerCondition,
        actor: PlayerId,
        matched_card_types: &[CardTypeFilter],
        controller: PlayerId,
    ) -> bool {
        matches!(condition, TriggerCondition::WheneverPlayerCastsOrCopiesSpell { player, card_type }
            if self.relative_player_matches(*player, actor, controller)
                && matched_card_types.contains(card_type))
    }

    /// Snapshot only after the virtual copy reaches the stack. These facts never enter cast
    /// history, so copies cannot advance cast ordinals, storm, or mana-spending predicates.
    pub(super) fn committed_spell_copy_event(
        &self,
        copy_id: ObjectId,
    ) -> Result<GameEvent, EngineError> {
        let item = self
            .state
            .stack
            .iter()
            .find(|item| item.id == copy_id)
            .filter(|item| {
                item.is_copy
                    && item.ability_text.is_none()
                    && item.activated_ability.is_none()
                    && item.triggered_ability.is_none()
            })
            .ok_or(EngineError::ProgramInvariant(
                "spell-copy occurrence requires a committed spell copy",
            ))?;
        let face = super::copying::stack_spell_face(self.registry, item).ok_or(
            EngineError::ProgramInvariant("committed spell copy has no selected face"),
        )?;
        Ok(GameEvent::SpellCopied {
            fact: SpellCopyFact {
                occurrence: StackObjectRef {
                    object_id: copy_id,
                    zone_change_generation: None,
                },
                controller: item.controller,
                matched_card_types: CardTypeFilter::ALL
                    .into_iter()
                    .filter(|filter| face.matches_card_type(*filter))
                    .collect(),
            },
        })
    }

    /// Freeze the latest copyable values before an observed activated ability leaves the stack.
    /// Each observing trigger owns a distinct receipt; a still-live original takes precedence.
    pub(super) fn refresh_captured_activated_ability(&mut self, item: &StackItem) {
        if item.is_copy || item.activated_ability.is_none() {
            return;
        }
        let presentation = self
            .state
            .stack_presentations
            .get(&item.id)
            .cloned()
            .unwrap_or_default();
        for receipt in self.state.captured_activated_abilities.values_mut() {
            if receipt.item.id == item.id {
                receipt.item = item.clone();
                receipt.presentation = presentation.clone();
            }
        }
    }

    /// CR 608.2h: a trigger that copies its spell uses that spell as it last existed on the stack.
    pub(super) fn refresh_captured_spell(&mut self, item: &StackItem) {
        for captured in self.state.captured_spell_copies.values_mut() {
            if captured.id == item.id && captured.cast_occurrence == item.cast_occurrence {
                *captured = item.clone();
            }
        }
    }

    fn trigger_public_presentation(
        &self,
        source_id: ObjectId,
        face_index: usize,
        origin: Option<&TriggerAbilityOrigin>,
        ability: &TriggeredAbilityDef,
        public_name: &str,
        concealed: bool,
    ) -> Option<rv1::PresentationRef> {
        if concealed {
            return None;
        }
        let path = origin
            .map(|origin| trigger_ability_path(origin, ability))
            .unwrap_or_else(|| vec![ability.ability_id.clone()]);
        let fallback = ability.fallback_text_with_path(public_name, &path);
        // A resolving grant publishes on the granting card, under the stack item that granted
        // it; the recipient's own face never owns that authored node.
        if let Some(TriggerAbilityOrigin::ResolvingGrant {
            presentation: Some(node),
            ..
        }) = origin
        {
            return Some(super::presentation::node_presentation_ref(
                self.registry,
                node,
                &ability.presentation,
                fallback,
            ));
        }
        let definition = origin
            .and_then(|origin| match origin {
                TriggerAbilityOrigin::Printed(definition)
                | TriggerAbilityOrigin::StaticGrant { definition, .. } => Some(definition.clone()),
                TriggerAbilityOrigin::ResolvingGrant {
                    definition: Some(definition),
                    ..
                } => Some(definition.clone()),
                TriggerAbilityOrigin::SpellKeyword(_)
                | TriggerAbilityOrigin::ResolvingGrant {
                    definition: None, ..
                } => None,
            })
            .unwrap_or_else(|| {
                self.ability_definition(source_id, face_index, vec![ability.ability_id.clone()])
            });
        Some(ability_presentation(
            self.registry,
            &definition,
            &ability.presentation,
            fallback,
        ))
    }

    fn trigger_source_public_label(
        &self,
        source_id: ObjectId,
        card_id: &str,
        face_index: usize,
    ) -> String {
        if self
            .state
            .objects
            .get(&source_id)
            .is_some_and(|object| object.face_down)
        {
            "Face-down permanent".to_owned()
        } else {
            self.registry
                .get(card_id)
                .and_then(|definition| definition.face_display_name(face_index))
                .unwrap_or(card_id)
                .to_owned()
        }
    }

    fn trigger_source_face_label(
        &self,
        source_id: ObjectId,
        card_id: &str,
        face_index: usize,
    ) -> String {
        if self
            .state
            .objects
            .get(&source_id)
            .is_some_and(|object| object.face_down)
        {
            "Face-down permanent".to_owned()
        } else {
            self.registry
                .get(card_id)
                .and_then(|definition| definition.face(face_index))
                .map(|face| face.name.as_str())
                .unwrap_or(card_id)
                .to_owned()
        }
    }

    pub(super) fn event_object_fact(&self, object_id: ObjectId) -> Option<TurnObjectFact> {
        let object = self.state.objects.get(&object_id)?;
        let c = self.characteristics(object_id)?;
        Some(TurnObjectFact {
            object_id,
            zone_change_generation: self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            owner: object.owner,
            controller: c.controller,
            is_token: object.is_token(),
            power_above_base: c.power_above_base(),
            types: c.types,
            supertypes: c.supertypes,
            all_creature_types: c.all_creature_types,
            colors: c.colors,
            keywords: c.keywords,
            power: c.power,
            counters: object.counters.clone(),
            designations: self.state.designations_of(object_id),
        })
    }

    /// Whether a declaration satisfies a `WheneverControllerAttacks` condition: over every attacker,
    /// or, for "whenever you attack a player" (CR 508.3e), over those attacking `attacked` alone.
    fn controller_attack_matches(
        &self,
        condition: &TriggerCondition,
        attacks: &[AttackEdgeSnapshot],
        attacked: Option<PlayerId>,
        source: &TriggerSourceSnapshot,
    ) -> bool {
        let TriggerCondition::WheneverControllerAttacks {
            min_attackers,
            max_attackers,
            attacker_filter,
            each_attacked_player,
        } = condition
        else {
            return false;
        };
        if *each_attacked_player != attacked.is_some() {
            return false;
        }
        let counted = || {
            attacks.iter().filter(|attack| {
                attacked
                    .is_none_or(|player| attack.defender == CombatDefenderTarget::Player(player))
            })
        };
        // "Attack with one or more Rats" counts only the matching attackers, read as they were
        // declared (CR 508.1m). The maximum counts every attacker: a Samurai that "attacks alone"
        // is the only declared attacker (CR 506.5), not the only Samurai.
        let matching = counted()
            .filter(|attack| {
                attacker_filter.as_ref().is_none_or(|filter| {
                    self.event_object_fact(attack.attacker.object_id)
                        .is_some_and(|fact| self.event_filter_matches(filter, &fact, source))
                })
            })
            .count();
        min_attackers.is_none_or(|minimum| matching >= minimum as usize)
            && max_attackers.is_none_or(|maximum| counted().count() <= maximum as usize)
    }

    pub(super) fn event_filter_matches(
        &self,
        filter: &PermanentEventFilter,
        fact: &TurnObjectFact,
        source: &TriggerSourceSnapshot,
    ) -> bool {
        super::history::permanent_event_fact_matches(
            &self.state,
            filter,
            fact,
            ConditionContext {
                controller: source.controller,
                source_object_id: source.object_id,
                source_zone_change: source.zone_change_generation,
                resolving_spell_id: None,
                stack_item: None,
                previous_effect_result: None,
            },
        )
    }

    pub(super) fn battlefield_leave_event(&self, object_id: ObjectId) -> Option<GameEvent> {
        self.state
            .objects
            .get(&object_id)
            .is_some_and(|object| object.zone == Zone::Battlefield && object.phase_status.is_none())
            .then(|| self.trigger_source_snapshot(object_id))
            .flatten()
            .map(|source| GameEvent::LeavesBattlefield { source })
    }

    fn source_trigger_active(
        &self,
        source_id: ObjectId,
        source_generation: u64,
        predicate: impl Fn(&TriggeredAbilityDef) -> bool,
    ) -> bool {
        self.state.stack.iter().any(|item| {
            item.source_permanent_id == Some(source_id)
                && item.source_zone_change == source_generation
                && item.triggered_ability.as_ref().is_some_and(&predicate)
        }) || self.state.pending_triggers.iter().any(|trigger| {
            trigger.source_permanent_id == source_id
                && trigger.source_zone_change == source_generation
                && predicate(&trigger.ability)
        }) || self.state.staged_trigger_groups.iter().any(|group| {
            group.triggers.iter().any(|trigger| {
                trigger.source_permanent_id == Some(source_id)
                    && trigger.source_zone_change == source_generation
                    && predicate(&trigger.ability)
            })
        }) || self
            .state
            .pending_trigger_order
            .as_ref()
            .is_some_and(|pending| {
                pending.candidates.iter().any(|trigger| {
                    trigger.source_permanent_id == Some(source_id)
                        && trigger.source_zone_change == source_generation
                        && predicate(&trigger.ability)
                })
            })
    }

    pub(super) fn siege_defeat_trigger_active(
        &self,
        source_id: ObjectId,
        source_generation: u64,
    ) -> bool {
        self.source_trigger_active(source_id, source_generation, |ability| {
            ability
                .effect
                .iter()
                .any(|effect| matches!(effect, SpellEffectKind::SiegeDefeat))
        })
    }

    pub(super) fn saga_chapter_trigger_active(
        &self,
        source_id: ObjectId,
        source_generation: u64,
    ) -> bool {
        self.source_trigger_active(source_id, source_generation, |ability| {
            matches!(ability.trigger, TriggerCondition::SagaChapter { .. })
        })
    }

    pub(super) fn stage_siege_defeat_trigger(&mut self, source_id: ObjectId) {
        let Some(object) = self.state.objects.get(&source_id) else {
            return;
        };
        if object.zone != Zone::Battlefield || object.phase_status.is_some() {
            return;
        }
        let source_generation = self
            .state
            .zone_change_generation
            .get(&source_id)
            .copied()
            .unwrap_or(0);
        if self.siege_defeat_trigger_active(source_id, source_generation) {
            return;
        }
        let ability = TriggeredAbilityDef {
            ability_id: tricerules_card_model::AbilityId::new("siege_defeat")
                .expect("intrinsic ability id"),
            presentation: tricerules_card_model::AbilityPresentation::Fallback,
            trigger: TriggerCondition::WhenSelfDies,
            effect: vec![SpellEffectKind::SiegeDefeat],
            program: None,
            modal: None,
            targeting: None,
            may: false,
            while_condition: None,
            intervening_if: None,
            max_triggers_per_turn: None,
            once_each_turn_action: false,
            triggers_only_once: false,
            source_zone: Default::default(),
        };
        let face_index = object.face_up_index;
        let card_id = object.card_id.clone();
        let controller = object.controller;
        let source_face_change = self
            .state
            .face_change_generation
            .get(&source_id)
            .copied()
            .unwrap_or(0);
        let mut trigger = CollectedTrigger {
            captured_spell: None,
            source_label: self.trigger_source_public_label(source_id, &card_id, face_index),
            source_id,
            card_id: card_id.clone(),
            face_index,
            source_zone_change: source_generation,
            source_face_change,
            source_fact: self.event_object_fact(source_id),
            additional_instances: 0,
            caused_by_entering: Vec::new(),
            exiled_group: Vec::new(),
            controller,
            ability_index: usize::MAX,
            ability_origin: None,
            presentation: self.trigger_public_presentation(
                source_id,
                face_index,
                None,
                &ability,
                &self.trigger_source_face_label(source_id, &card_id, face_index),
                object.face_down,
            ),
            ability: ability.clone(),
            ability_text: ability
                .fallback_text(&self.trigger_source_face_label(source_id, &card_id, face_index)),
            trigger_context: TriggerContext::default(),
        };
        trigger.additional_instances = self.additional_trigger_instances(&trigger);
        self.stage_triggers(vec![trigger]);
    }

    /// Collect one simultaneous event set and enqueue all matching triggered abilities as one
    /// CR 603.3b group.
    pub(super) fn fire_triggers(&mut self, events: &[GameEvent], out: &mut Vec<rv1::RuledEvent>) {
        self.fire_triggers_internal(events, out, false);
    }

    /// Fire one event set and return its event-time trigger matches before use-limit reservation.
    /// Receipt replay uses these snapshots so it never re-evaluates a later battlefield when
    /// reconstructing a previously accepted mana ability.
    pub(super) fn fire_triggers_collecting(
        &mut self,
        events: &[GameEvent],
        out: &mut Vec<rv1::RuledEvent>,
    ) -> Vec<CollectedTrigger> {
        self.fire_triggers_internal(events, out, true)
    }

    /// Life gained by the replacements this event set's zone changes applied, one gain for each
    /// replaced event, joining that set so its triggers are collected together.
    pub(super) fn gain_pending_replacement_life(
        &mut self,
        out: &mut Vec<rv1::RuledEvent>,
    ) -> Vec<GameEvent> {
        std::mem::take(&mut self.state.pending_replacement_life_gains)
            .into_iter()
            .filter_map(|(player, amount)| {
                super::resolution::life::commit_life_gain(
                    self,
                    out,
                    player,
                    amount,
                    "replacement effect",
                )
                // The only failure is a total past the numeric range, which nothing can gain.
                .ok()
                .flatten()
            })
            .collect()
    }

    /// The delayed "when you next attack this turn" abilities a declaration triggers.
    fn dispatch_attack_observers(
        &mut self,
        event: &GameEvent,
    ) -> Vec<(
        Option<TriggerObjectRef>,
        crate::state::DelayedTriggerPayload,
    )> {
        match event {
            GameEvent::AttackersDeclared {
                attacking_player,
                attacks,
            } if !attacks.is_empty() => {
                self.state
                    .dispatch_event_observers(ObservedGameEvent::AttackersDeclared {
                        attacking_player: *attacking_player,
                    })
            }
            _ => Vec::new(),
        }
    }

    /// Every trigger of an attack declaration committed after its costs were paid (CR 508.1i-m),
    /// from permanents and from delayed abilities. A declaration without a cost reaches the same
    /// two collectors through [`Self::fire_triggers`].
    pub(super) fn collect_attack_declaration_triggers(
        &mut self,
        event: &GameEvent,
    ) -> Vec<CollectedTrigger> {
        let delayed = self.dispatch_attack_observers(event);
        let mut collected = self.collect_event_triggers(std::slice::from_ref(event));
        for (watched, payload) in delayed {
            collected.push(self.collected_delayed_trigger(watched, payload));
        }
        collected
    }

    fn fire_triggers_internal(
        &mut self,
        events: &[GameEvent],
        out: &mut Vec<rv1::RuledEvent>,
        capture: bool,
    ) -> Vec<CollectedTrigger> {
        if events.is_empty() {
            return Vec::new();
        }
        let replacement_life = self.gain_pending_replacement_life(out);
        let with_life;
        let events = if replacement_life.is_empty() {
            events
        } else {
            with_life = [events, &replacement_life].concat();
            &with_life
        };

        // All permanents in a simultaneous ETB set exist before history or trigger checks.
        // Register every static ability first so event-time facts and trigger conditions see the
        // completed event's derived characteristics.
        for event in events {
            if let GameEvent::EntersBattlefield { object_id, .. } = event {
                if !self.state.room_states.contains_key(object_id) {
                    let static_start = self.state.continuous_effects.len();
                    self.emit_static_abilities_on_enter(*object_id);
                    self.order_new_entry_statics_before_modifiers(*object_id, static_start);
                }
            }
        }

        // CR 702.195c: designation-dependent continuous effects are reapplied before checking
        // whether the event set matched any trigger conditions.
        self.refresh_enduring_story_designations();

        self.reconcile_combat_characteristics(out);

        self.record_committed_events(events);

        let mut delayed = Vec::new();
        for event in events {
            match event {
                GameEvent::ZoneChanges(batch) => {
                    for source in &batch.sources {
                        if batch.moves.iter().any(|m| {
                            m.before.object_id == source.object_id
                                && m.origin == Zone::Battlefield
                                && m.destination != Zone::Battlefield
                        }) {
                            self.state.last_known_information.record_counters(
                                (source.object_id, source.zone_change_generation),
                                source.counters.clone(),
                            );
                        }
                    }
                    for movement in &batch.moves {
                        if movement.origin == Zone::Battlefield
                            && movement.destination != Zone::Battlefield
                        {
                            delayed.extend(self.state.dispatch_event_observers(
                                ObservedGameEvent::BattlefieldDeparture {
                                    object: TriggerObjectRef {
                                        object_id: movement.before.object_id,
                                        zone_change_generation:
                                            movement.before.zone_change_generation,
                                        controller_at_event: movement.before.controller,
                                    },
                                    destination: movement.destination,
                                    was_creature:
                                        movement.before.types.iter().any(|kind| kind == "Creature"),
                                },
                            ));
                        }
                    }
                }
                GameEvent::PhaseBegan {
                    phase: rv1::PhaseId::EndStep,
                    active_player,
                } => delayed.extend(self.state.dispatch_event_observers(
                    ObservedGameEvent::BeginningOfEndStep {
                        active_player: *active_player,
                        turn_instance: self.state.turn_instance,
                    },
                )),
                GameEvent::PhaseBegan {
                    phase: rv1::PhaseId::EndCombat,
                    ..
                } => delayed.extend(
                    self.state
                        .dispatch_event_observers(ObservedGameEvent::BeginningOfEndOfCombat),
                ),
                GameEvent::PhaseBegan {
                    phase: rv1::PhaseId::BeginCombat,
                    ..
                } => delayed.extend(self.state.dispatch_event_observers(
                    ObservedGameEvent::BeginningOfCombat {
                        added: self.state.phase_schedule.current_added_combat(),
                    },
                )),
                GameEvent::AttackersDeclared { .. } => {
                    delayed.extend(self.dispatch_attack_observers(event));
                }
                GameEvent::PhaseBegan {
                    phase: rv1::PhaseId::Upkeep,
                    active_player,
                } => {
                    delayed.extend(self.state.dispatch_event_observers(
                        ObservedGameEvent::BeginningOfUpkeep {
                            active_player: *active_player,
                            turn_instance: self.state.turn_instance,
                        },
                    ));
                    delayed.extend(self.collect_scheduled_rebound_triggers(*active_player));
                }
                GameEvent::Dies { source, .. } => {
                    delayed.extend(self.state.dispatch_event_observers(ObservedGameEvent::Dies(
                        TriggerObjectRef {
                            object_id: source.object_id,
                            zone_change_generation: source.zone_change_generation,
                            controller_at_event: source.controller,
                        },
                    )))
                }
                _ => {}
            }
        }
        delayed.extend(self.collect_repeating_observers(events));
        let mut collected = self.collect_event_triggers(events);
        for (watched, payload) in delayed {
            collected.push(self.collected_delayed_trigger(watched, payload));
        }
        if capture {
            self.stage_triggers(collected.clone());
            collected
        } else {
            self.stage_triggers(collected);
            Vec::new()
        }
    }

    fn collected_delayed_trigger(
        &mut self,
        watched: Option<TriggerObjectRef>,
        delayed: DelayedTriggerPayload,
    ) -> CollectedTrigger {
        let ability_text = delayed.ability_text();
        let ability_origin = delayed.program_definition.clone().map(|definition| {
            self.state
                .allocate_trigger_grant_origin_with_definition(Some(definition))
        });
        CollectedTrigger {
            captured_spell: None,
            source_label: delayed.card_name.clone(),
            source_id: delayed.source.object_id,
            card_id: delayed.card_id,
            face_index: delayed.source_face_index,
            source_zone_change: delayed.source.zone_change_generation,
            source_face_change: 0,
            source_fact: None,
            additional_instances: 0,
            caused_by_entering: Vec::new(),
            exiled_group: Vec::new(),
            controller: delayed.controller,
            ability_index: 0,
            ability_origin,
            presentation: delayed.presentation,
            ability_text,
            trigger_context: TriggerContext {
                observed_object: watched,
                affected_player: delayed.affected_player,
                memory_jar_cohort: delayed.memory_jar_cohort,
                damage_prevention_shield: delayed.damage_prevention_shield,
                delayed_phasing_cohort: delayed.delayed_phasing_cohort,
                ..TriggerContext::default()
            },
            ability: delayed.ability,
        }
    }

    /// The delayed triggers a committed cast sets off (CR 603.7b): "until end of your next turn,
    /// whenever you cast a spell" (Season of the Bold), or once, "when you next cast a spell this
    /// turn" (Doublecast). A one-shot watch that triggers is used up.
    pub(super) fn collect_spell_cast_watch_triggers(
        &mut self,
        fact: &crate::state::SpellCastFact,
    ) -> Vec<CollectedTrigger> {
        let mut fired = Vec::new();
        let mut observers = std::mem::take(&mut self.state.active_event_observers);
        observers.retain(|observer| {
            let EventObserverMatcher::PlayerCastsSpell { once, .. } = &observer.matcher else {
                return true;
            };
            let EventObserverPayload::StageDelayedTrigger(payload) = &observer.payload else {
                return true;
            };
            if !self.spell_cast_trigger_matches(&payload.ability.trigger, fact, payload.controller)
            {
                return true;
            }
            fired.push(payload.as_ref().clone());
            !once
        });
        self.state.active_event_observers = observers;
        fired
            .into_iter()
            .map(|payload| {
                let mut trigger = self.collected_delayed_trigger(None, payload);
                trigger.trigger_context.set_triggering_spell(fact);
                trigger.trigger_context.affected_player = Some(fact.caster);
                trigger.captured_spell = self.captured_triggering_spell(&trigger.ability, fact);
                trigger
            })
            .collect()
    }

    /// The spell an ability that copies "that spell" keeps, in case it leaves the stack first
    /// (CR 608.2h). `None` for every other ability.
    fn captured_triggering_spell(
        &self,
        ability: &TriggeredAbilityDef,
        fact: &crate::state::SpellCastFact,
    ) -> Option<Box<StackItem>> {
        use tricerules_card_model::primitives::CopiedObject;
        ability
            .effect
            .iter()
            .any(|effect| {
                matches!(
                    effect,
                    SpellEffectKind::CopyTriggeringSpell { .. }
                        | SpellEffectKind::BecomeCopy {
                            copied: CopiedObject::TriggeringSpell,
                            ..
                        }
                )
            })
            .then(|| {
                self.state
                    .stack
                    .iter()
                    .find(|spell| spell.id == fact.occurrence.object_id)
                    .cloned()
                    .map(Box::new)
            })
            .flatten()
    }

    /// CR 603.2c: all damage one simultaneous batch deals to a permanent is a single event for
    /// "is dealt damage" abilities, whether it, an attachment on it or another permanent has the
    /// ability. The permanent is matched as it is right after the damage, before state-based
    /// actions.
    fn damaged_permanent_triggers(
        &self,
        recipient: ObjectId,
        events: &[GameEvent],
        sources: &[TriggerSourceSnapshot],
    ) -> Vec<CollectedTrigger> {
        let dealt = events.iter().fold(0_u32, |total, event| match event {
            GameEvent::DamageDealt { event }
                if event.recipient == DamageRecipient::Permanent(recipient) =>
            {
                total.saturating_add(event.amount)
            }
            _ => total,
        });
        // CR 120.8: a source that would deal 0 damage doesn't deal damage at all.
        if dealt == 0 {
            return Vec::new();
        }
        let Some(recipient_ref) = self.trigger_object_ref(recipient) else {
            return Vec::new();
        };
        let Some(recipient_fact) = self.event_object_fact(recipient) else {
            return Vec::new();
        };
        let mut triggers = Vec::new();
        for source in sources {
            let attached = source.attached_to
                == Some(AttachmentSnapshot::Object(
                    recipient,
                    recipient_ref.zone_change_generation,
                ));
            let damaged = source.object_id == recipient
                && source.zone_change_generation == recipient_ref.zone_change_generation;
            let mut matching =
                self.matching_snapshot_abilities(source, |condition| match condition {
                    TriggerCondition::WheneverAttachedObjectIsDealtDamage => attached,
                    TriggerCondition::WheneverSelfIsDealtDamage { minimum } => {
                        damaged && dealt >= *minimum
                    }
                    TriggerCondition::WheneverPermanentIsDealtDamage { controller, filter } => {
                        self.relative_player_matches(
                            *controller,
                            recipient_fact.controller,
                            source.controller,
                        ) && self.event_filter_matches(filter, &recipient_fact, source)
                    }
                    _ => false,
                });
            for trigger in &mut matching {
                trigger.trigger_context.observed_object = Some(recipient_ref);
                trigger.trigger_context.event_count = Some(dealt);
            }
            triggers.extend(matching);
        }
        triggers
    }

    /// CR 603.2c, 122.6: all counters of one kind that one player puts on a permanent at the same
    /// time are a single event for "whenever you put one or more counters" abilities, including
    /// those of separate instructions as it enters. The permanent is matched as it is right after
    /// the counters are put on it, before state-based actions. Costs of one payment that put the
    /// same kind on one permanent also count together; no printed cost does that twice.
    fn counters_put_triggers(
        &self,
        actor: PlayerId,
        recipient: TriggerObjectRef,
        kind: CounterKind,
        events: &[GameEvent],
        sources: &[TriggerSourceSnapshot],
    ) -> Vec<CollectedTrigger> {
        let key = Some((
            actor,
            recipient.object_id,
            recipient.zone_change_generation,
            kind,
        ));
        let put = events.iter().fold(0_u32, |total, event| match event {
            GameEvent::CountersPlaced { before, after, .. } if counters_put_key(event) == key => {
                total.saturating_add(after.saturating_sub(*before))
            }
            _ => total,
        });
        if put == 0 {
            return Vec::new();
        }
        let is_current = self
            .state
            .zone_change_generation
            .get(&recipient.object_id)
            .copied()
            .unwrap_or(0)
            == recipient.zone_change_generation;
        let recipient_fact = if is_current {
            self.event_object_fact(recipient.object_id)
        } else {
            // It received the counters as part of a cost and left the battlefield for another part.
            events.iter().find_map(|event| match event {
                GameEvent::LeavesBattlefield { source }
                | GameEvent::Dies { source, .. }
                | GameEvent::Sacrificed { source, .. }
                    if source.object_id == recipient.object_id
                        && source.zone_change_generation == recipient.zone_change_generation =>
                {
                    Some(source.event_fact())
                }
                _ => None,
            })
        };
        let Some(recipient_fact) = recipient_fact else {
            return Vec::new();
        };
        let mut triggers = Vec::new();
        for source in sources {
            let mut matching = self.matching_snapshot_abilities(source, |condition| {
                let TriggerCondition::WheneverPlayerPutsCounters {
                    player,
                    counter,
                    controller,
                    filter,
                } = condition
                else {
                    return false;
                };
                *counter == kind
                    && self.relative_player_matches(*player, actor, source.controller)
                    && self.relative_player_matches(
                        *controller,
                        recipient_fact.controller,
                        source.controller,
                    )
                    && self.event_filter_matches(filter, &recipient_fact, source)
            });
            for trigger in &mut matching {
                trigger.trigger_context.observed_object = Some(recipient);
                trigger.trigger_context.event_count = Some(put);
            }
            triggers.extend(matching);
        }
        triggers
    }

    /// CR 603.2c: all damage one source deals to one player at the same time is a single event for
    /// "whenever a source deals damage" abilities. A redirected share joins the rest.
    fn source_damage_to_player_triggers(
        &self,
        first: &DamageEvent,
        damaged_player: PlayerId,
        events: &[GameEvent],
        sources: &[TriggerSourceSnapshot],
    ) -> Vec<CollectedTrigger> {
        let dealt = events.iter().fold(0_u32, |total, event| match event {
            GameEvent::DamageDealt { event } if same_source_and_recipient(event, first) => {
                total.saturating_add(event.amount)
            }
            _ => total,
        });
        // CR 120.8: a source that would deal 0 damage doesn't deal damage at all.
        if dealt == 0 {
            return Vec::new();
        }
        let is_combat = first.classification == DamageClassification::Combat;
        let mut triggers = Vec::new();
        for source in sources {
            let mut matching = self.matching_snapshot_abilities(source, |condition| {
                let TriggerCondition::WheneverSourceDealsDamageToPlayer {
                    source_controller,
                    damaged_player: damaged,
                    damage,
                } = condition
                else {
                    return false;
                };
                damage.includes(is_combat)
                    && self.relative_player_matches(
                        *source_controller,
                        first.source.controller,
                        source.controller,
                    )
                    && self.relative_player_matches(*damaged, damaged_player, source.controller)
            });
            for trigger in &mut matching {
                trigger.trigger_context.affected_player = Some(damaged_player);
                trigger.trigger_context.event_count = Some(dealt);
            }
            triggers.extend(matching);
        }
        triggers
    }

    /// Delayed triggers that fire on every matching event rather than once.
    fn collect_repeating_observers(
        &self,
        events: &[GameEvent],
    ) -> Vec<(Option<TriggerObjectRef>, DelayedTriggerPayload)> {
        let mut delayed = Vec::new();
        for observer in &self.state.active_event_observers {
            if let EventObserverMatcher::WatchedObjectCombatDamageUntilControllerNextTurn {
                controller,
                ..
            } = &observer.matcher
            {
                if self
                    .state
                    .player_idx(*controller)
                    .is_none_or(|index| self.state.players[index].has_lost)
                {
                    continue;
                }
                let (Some(watched), EventObserverPayload::StageDelayedTrigger(payload)) =
                    (observer.watched, &observer.payload)
                else {
                    continue;
                };
                if payload.controller == *controller && events.iter().any(|event| {
                    matches!(event,GameEvent::DamageDealt { event }
                        if event.classification == DamageClassification::Combat && event.amount > 0
                            && event.source.object_id == watched.object_id
                            && event.source.zone_change_generation == Some(watched.zone_change_generation))
                }) {
                    // One watched object dealing simultaneous combat damage is one occurrence,
                    // regardless of how many recipients split that source's damage.
                    delayed.push((Some(watched),payload.as_ref().clone()));
                }
                continue;
            }
            if observer.matcher == EventObserverMatcher::EachCombatBeginsThisTurn {
                if let EventObserverPayload::StageDelayedTrigger(payload) = &observer.payload {
                    let combats = events
                        .iter()
                        .filter(|event| {
                            matches!(
                                event,
                                GameEvent::PhaseBegan {
                                    phase: rv1::PhaseId::BeginCombat,
                                    ..
                                }
                            )
                        })
                        .count();
                    delayed.extend(
                        std::iter::repeat_with(|| (None, payload.as_ref().clone())).take(combats),
                    );
                }
                continue;
            }
            if let EventObserverMatcher::EachFirstMainPhase { controller } = &observer.matcher {
                if let EventObserverPayload::StageDelayedTrigger(payload) = &observer.payload {
                    delayed.extend(
                        events
                            .iter()
                            .filter(|event| {
                                matches!(event, GameEvent::PhaseBegan {
                            phase: rv1::PhaseId::Main1,
                            active_player,
                        } if active_player == controller)
                            })
                            .map(|_| (observer.watched, payload.as_ref().clone())),
                    );
                }
                continue;
            }
            let (EventObserverMatcher::CreatureCombatDamageToPlayerThisTurn {
                controller,
                created_turn_instance,
                ..
            }
            | EventObserverMatcher::CreatureDiesThisTurn {
                controller,
                created_turn_instance,
            }) = &observer.matcher
            else {
                continue;
            };
            if *created_turn_instance != self.state.turn_instance
                || self
                    .state
                    .player_idx(*controller)
                    .is_none_or(|index| self.state.players[index].has_lost)
            {
                continue;
            }
            let EventObserverPayload::StageDelayedTrigger(payload) = &observer.payload else {
                continue;
            };
            if payload.controller != *controller {
                continue;
            }

            if matches!(
                observer.matcher,
                EventObserverMatcher::CreatureDiesThisTurn { .. }
            ) {
                delayed.extend(events.iter().filter_map(|event| match event {
                    GameEvent::Dies {
                        source,
                        was_creature: true,
                    } => Some((
                        Some(TriggerObjectRef {
                            object_id: source.object_id,
                            zone_change_generation: source.zone_change_generation,
                            controller_at_event: source.controller,
                        }),
                        payload.as_ref().clone(),
                    )),
                    _ => None,
                }));
                continue;
            }

            let each_creature = matches!(
                observer.matcher,
                EventObserverMatcher::CreatureCombatDamageToPlayerThisTurn {
                    cardinality: CombatDamageTriggerCardinality::EachCreature,
                    ..
                }
            );
            let watched_player = match observer.matcher {
                EventObserverMatcher::CreatureCombatDamageToPlayerThisTurn {
                    damaged_player,
                    ..
                } => damaged_player,
                _ => None,
            };
            let mut damaging_creatures = 0usize;
            let mut damaged_players = std::collections::BTreeSet::new();
            for event in events {
                let GameEvent::DamageDealt { event } = event else {
                    continue;
                };
                if event.classification != DamageClassification::Combat
                    || event.amount == 0
                    || event.source.zone_change_generation.is_none()
                    || event.source.controller != *controller
                    || !event.source.types.iter().any(|kind| kind == "Creature")
                {
                    continue;
                }
                if let DamageRecipient::Player(damaged_player) = event.recipient {
                    if watched_player.is_some_and(|watched| watched != damaged_player) {
                        continue;
                    }
                    damaged_players.insert(damaged_player);
                    damaging_creatures += 1;
                }
            }
            let occurrences = if each_creature {
                damaging_creatures
            } else {
                damaged_players.len()
            };
            delayed.extend((0..occurrences).map(|_| (None, payload.as_ref().clone())));
        }
        delayed
    }

    /// Collect matching triggers without staging them. Casts and activations use this boundary to
    /// snapshot becomes-the-target triggers at target selection, then commit them only after every
    /// cost has been paid and the spell or ability has successfully reached the stack.
    pub(super) fn collect_event_triggers(&self, events: &[GameEvent]) -> Vec<CollectedTrigger> {
        let _memo = self.read_memo_scope();
        // A tap event is matched against its own action's observer snapshot. Only other events
        // read the current board, so a mana tap alone skips the O(board) snapshot.
        let tap_events_only = events
            .iter()
            .all(|event| matches!(event, GameEvent::BecameTapped { .. }));
        let post_event_sources = if tap_events_only {
            Vec::new()
        } else {
            self.battlefield_sources_apnap()
        };
        let mut sources = post_event_sources.clone();
        // Graveyard abilities observe only the event families admitted by
        // `TriggerCondition::observable_from_graveyard`, all matched against this list.
        if !tap_events_only {
            sources.extend(self.graveyard_trigger_sources_apnap());
        }
        let present_after_event = sources.len();
        // Zone-leaving sources are no longer in the battlefield index. Their event-local snapshot
        // supplies the identity/controller needed for LKI trigger matching (CR 603.6/603.10).
        for source in events.iter().filter_map(|event| match event {
            GameEvent::Dies { source, .. }
            | GameEvent::LeavesBattlefield { source }
            | GameEvent::Sacrificed { source, .. } => Some(source.clone()),
            _ => None,
        }) {
            if !sources.iter().any(|existing| {
                existing.object_id == source.object_id
                    && existing.zone_change_generation == source.zone_change_generation
            }) {
                sources.push(source);
            }
        }

        let mut collected = Vec::new();
        let mut grouped_taps = HashSet::new();
        let mut grouped_combat_damage = HashSet::new();
        let mut grouped_entries: HashMap<TriggerUseKey, usize> = HashMap::new();
        let mut damaged_permanents = HashSet::new();
        let mut counted_placements = HashSet::new();
        for (event_index, event) in events.iter().enumerate() {
            let trigger_player = Self::trigger_player_for(event);
            let event_sources = match event {
                // CR 603.6a: an entrant is observed by the battlefield after this event,
                // never by permanents that departed in the same simultaneous instruction.
                GameEvent::EntersBattlefield { .. } | GameEvent::AbilityActivated { .. } => {
                    &post_event_sources
                }
                // Discarding, putting counters and collecting evidence are not look-back events
                // (CR 603.10a), so a permanent sacrificed in the same event does not see them.
                GameEvent::Discarded(_)
                | GameEvent::CountersPlaced { .. }
                | GameEvent::EvidenceCollected { .. } => &sources[..present_after_event],
                GameEvent::BecameTapped { action, .. } => &action.sources,
                GameEvent::LeavesBattlefield { source }
                | GameEvent::Dies { source, .. }
                | GameEvent::Sacrificed { source, .. } => events
                    .iter()
                    .find_map(|event| match event {
                        GameEvent::ZoneChanges(batch)
                            if batch.moves.iter().any(|movement| {
                                movement.before.object_id == source.object_id
                                    && movement.before.zone_change_generation
                                        == source.zone_change_generation
                            }) =>
                        {
                            Some(&batch.sources)
                        }
                        _ => None,
                    })
                    .unwrap_or(&sources),
                _ => &sources,
            };
            let mut event_triggers = self.collect_triggers(event, event_sources);
            if let GameEvent::DamageDealt { event } = event {
                match event.recipient {
                    DamageRecipient::Permanent(recipient) => {
                        if damaged_permanents.insert(recipient) {
                            event_triggers.extend(self.damaged_permanent_triggers(
                                recipient,
                                events,
                                event_sources,
                            ));
                        }
                    }
                    DamageRecipient::Player(player) => {
                        let already_counted = events[..event_index].iter().any(|earlier| {
                            matches!(earlier, GameEvent::DamageDealt { event: earlier }
                                if same_source_and_recipient(earlier, event))
                        });
                        if !already_counted {
                            event_triggers.extend(self.source_damage_to_player_triggers(
                                event,
                                player,
                                events,
                                event_sources,
                            ));
                        }
                    }
                }
            }
            if let GameEvent::CountersPlaced {
                actor,
                object,
                kind,
                ..
            } = event
            {
                if counted_placements.insert(counters_put_key(event)) {
                    event_triggers.extend(self.counters_put_triggers(
                        *actor,
                        *object,
                        *kind,
                        events,
                        event_sources,
                    ));
                }
            }
            if let GameEvent::SpellCast { fact } = event {
                event_triggers.extend(self.state.static_emblems.iter().filter_map(|emblem| {
                    let captured = emblem.triggered_ability.as_ref()?;
                    self.spell_cast_trigger_matches(
                        &captured.ability.trigger,
                        fact,
                        emblem.controller,
                    )
                    .then(|| self.captured_emblem_trigger(emblem, TriggerContext::default()))
                    .flatten()
                }));
            }
            if let GameEvent::PhaseBegan {
                phase: rv1::PhaseId::Upkeep,
                active_player,
            } = event
            {
                event_triggers.extend(self.state.static_emblems.iter().filter_map(|emblem| {
                    let captured = emblem.triggered_ability.as_ref()?;
                    (emblem.controller == *active_player
                        && captured.ability.trigger
                            == TriggerCondition::AtBeginningOfUpkeep {
                                player: CastTriggerPlayer::Controller,
                            })
                    .then(|| self.captured_emblem_trigger(emblem, TriggerContext::default()))
                    .flatten()
                }));
            }
            if let GameEvent::PhaseBegan {
                phase: rv1::PhaseId::EndCombat,
                ..
            } = event
            {
                event_triggers.extend(self.state.static_emblems.iter().filter_map(|emblem| {
                    let ability = &emblem.triggered_ability.as_ref()?.ability;
                    (ability.trigger == TriggerCondition::AtEachEndOfCombat
                        && self.trigger_while_condition_holds(
                            emblem.object_id,
                            emblem.controller,
                            ability,
                        ))
                    .then(|| self.captured_emblem_trigger(emblem, TriggerContext::default()))
                    .flatten()
                }));
            }
            if let GameEvent::BecameTapped { action, .. } = event {
                event_triggers.retain(|trigger| {
                    !matches!(
                        trigger.ability.trigger,
                        TriggerCondition::WheneverPlayerTapsCreature {
                            cardinality: TapTriggerCardinality::OneOrMorePerAction,
                            ..
                        }
                    ) || grouped_taps.insert((
                        action.id,
                        TriggerUseKey {
                            object_id: trigger.source_id,
                            zone_change_generation: trigger.source_zone_change,
                            ability_origin: trigger
                                .ability_origin
                                .clone()
                                .expect("battlefield ability origin"),
                        },
                    ))
                });
            }
            let entrant = match event {
                GameEvent::EntersBattlefield { object_id, .. } if !event_triggers.is_empty() => {
                    self.event_object_fact(*object_id)
                }
                _ => None,
            };
            for trigger in &mut event_triggers {
                trigger.caused_by_entering = entrant.iter().cloned().collect();
                trigger.trigger_context.affected_player = match event {
                    GameEvent::BecameTapped { action, .. }
                        if matches!(
                            trigger.ability.trigger,
                            TriggerCondition::WheneverPlayerTapsCreature { .. }
                        ) =>
                    {
                        Some(action.actor)
                    }
                    // Damage handlers bind the specific damaged player. Their context
                    // must survive this generic event-player projection (damage has none).
                    GameEvent::DamageDealt { .. } => trigger.trigger_context.affected_player,
                    _ => trigger_player,
                };
                if let GameEvent::SpellCast { fact } = event {
                    trigger.trigger_context.set_triggering_spell(fact);
                }
                // Rampaging Ferocidon needs the entering creature's controller, and Aether
                // Flash needs the creature itself. Reuse the generation-bound reference so
                // either instruction follows current characteristics or the correct LKI.
                if let GameEvent::TurnedFaceUp { object, chosen_x } = event {
                    match trigger.ability.trigger {
                        TriggerCondition::WhenSelfTurnedFaceUp => {
                            trigger.trigger_context.source_chosen_x = Some(*chosen_x);
                        }
                        _ => trigger.trigger_context.observed_object = Some(*object),
                    }
                }
                if let GameEvent::EntersBattlefield {
                    object_id,
                    chosen_x,
                    entry_cause,
                } = event
                {
                    if trigger.source_id == *object_id
                        && matches!(
                            trigger.ability.trigger,
                            TriggerCondition::WhenSelfEntersBattlefield
                                | TriggerCondition::WhenSelfEntersOrIsPutIntoGraveyardFromBattlefield
                        )
                    {
                        trigger.trigger_context.source_chosen_x = Some(*chosen_x);
                        trigger.trigger_context.entering_spell =
                            self.state.spell_entry_facts.get(object_id).copied();
                    }
                    if matches!(
                        trigger.ability.trigger,
                        TriggerCondition::WheneverPermanentEntersBattlefield {
                            cardinality:
                                tricerules_card_model::primitives::ZoneEventCardinality::EachObject,
                            ..
                        }
                    ) {
                        trigger.trigger_context.observed_object =
                            self.trigger_object_ref(*object_id);
                        trigger.trigger_context.entering_spell =
                            self.state.spell_entry_facts.get(object_id).copied();
                        trigger.trigger_context.entry_cause_matches_trigger_ability =
                            Some(entry_cause.as_ref().is_some_and(|cause| {
                                trigger.ability_origin.as_ref().is_some_and(|origin| {
                                    cause
                                        == &TriggerUseKey {
                                            object_id: trigger.source_id,
                                            zone_change_generation: trigger.source_zone_change,
                                            ability_origin: origin.clone(),
                                        }
                                })
                            }));
                    }
                }
            }
            event_triggers.retain(|trigger| {
                let requires_event_context =
                    trigger
                        .ability
                        .intervening_if
                        .as_ref()
                        .is_some_and(|condition| {
                            condition.requires_affected_player_context()
                                || condition.requires_observed_object_context()
                                || condition.requires_triggering_spell_context()
                        });
                !requires_event_context
                    || self.intervening_if_holds_at_generation(
                        trigger.source_id,
                        trigger.controller,
                        trigger.ability.intervening_if.as_ref(),
                        Some(trigger.source_zone_change),
                        Some(&trigger.trigger_context),
                    )
            });
            event_triggers.retain(|trigger| {
                if !matches!(
                    trigger.ability.trigger,
                    TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                        cardinality: CombatDamageTriggerCardinality::OneOrMorePerDamagedPlayer,
                        ..
                    }
                ) {
                    return true;
                }
                let affected_player = trigger
                    .trigger_context
                    .affected_player
                    .expect("combat-damage trigger records its damaged player");
                let ability_origin = trigger
                    .ability_origin
                    .clone()
                    .expect("battlefield ability origin");
                grouped_combat_damage.insert((
                    TriggerUseKey {
                        object_id: trigger.source_id,
                        zone_change_generation: trigger.source_zone_change,
                        ability_origin,
                    },
                    affected_player,
                ))
            });
            // CR 603.2c: "whenever one or more ... enter" triggers once for everything entering at
            // the same time. Later entrants join the trigger the first one made.
            for mut trigger in event_triggers {
                if trigger.is_grouped_entry() {
                    let key = TriggerUseKey {
                        object_id: trigger.source_id,
                        zone_change_generation: trigger.source_zone_change,
                        ability_origin: trigger
                            .ability_origin
                            .clone()
                            .expect("battlefield ability origin"),
                    };
                    if let Some(&first) = grouped_entries.get(&key) {
                        let first: &mut CollectedTrigger = &mut collected[first];
                        first
                            .caused_by_entering
                            .append(&mut trigger.caused_by_entering);
                        continue;
                    }
                    grouped_entries.insert(key, collected.len());
                }
                collected.push(trigger);
            }
        }
        for trigger in &mut collected {
            trigger.additional_instances = self.additional_trigger_instances(trigger);
        }
        collected
    }

    /// Commit lifetime and per-turn trigger-use limits at the event boundary, returning the
    /// eligible event-time snapshots in deterministic APNAP order.
    ///
    /// The APNAP sort lives here rather than in each `collect_triggers` arm: the invariant the
    /// drain depends on — triggers are contiguous per controller, active player's block first — is
    /// then stated once, and a new event arm cannot forget it. `sort_by_key` is stable, so each
    /// player's own printed/battlefield order survives.
    ///
    /// Trigger placement and object-id reservation remain deferred to
    /// [`Self::stage_reserved_triggers`] so a pending payment can hold the accepted snapshots.
    pub(super) fn reserve_trigger_uses(
        &mut self,
        mut collected: Vec<CollectedTrigger>,
    ) -> Vec<CollectedTrigger> {
        collected = collected
            .into_iter()
            .flat_map(|trigger| {
                let count = trigger.additional_instances.saturating_add(1) as usize;
                std::iter::repeat_n(trigger, count)
            })
            .collect();
        if collected.is_empty() {
            return collected;
        }
        collected.sort_by_key(|trigger| self.state.apnap_rank(trigger.controller));
        collected.retain(|trigger| {
            let lifetime = trigger.ability.triggers_only_once;
            let cap = trigger.ability.max_triggers_per_turn;
            let once_each_turn = trigger.ability.once_each_turn_action;
            if !lifetime && cap.is_none() && !once_each_turn {
                return true;
            }
            let key = TriggerUseKey {
                object_id: trigger.source_id,
                zone_change_generation: trigger.source_zone_change,
                // Synthetic delayed triggers have already consumed their one-shot observer.
                // Give each such occurrence its own identity rather than a printed slot.
                ability_origin: trigger
                    .ability_origin
                    .clone()
                    .unwrap_or_else(|| self.state.allocate_trigger_grant_origin()),
            };
            // CR 603.2h: unlike the limits below, this one is only read here. It is spent when
            // the controller takes the action.
            if once_each_turn
                && self
                    .state
                    .once_each_turn_actions
                    .contains(&(trigger.controller, key.clone()))
            {
                return false;
            }
            let turn_key = (self.state.turn_instance, key.clone());
            if lifetime && self.state.triggered_once.contains(&key)
                || cap.is_some_and(|max| {
                    self.state
                        .trigger_uses_this_turn
                        .get(&turn_key)
                        .copied()
                        .unwrap_or(0)
                        >= max
                })
            {
                return false;
            }
            // Commit both restrictions together, before any ordering, targeting or optional
            // choice. A later decline, counter or failed resolution cannot refund a trigger.
            if lifetime {
                self.state.triggered_once.insert(key);
            }
            if cap.is_some() {
                *self
                    .state
                    .trigger_uses_this_turn
                    .entry(turn_key)
                    .or_default() += 1;
            }
            true
        });
        collected
    }

    /// CR 603.2h: record that the controller of this triggered ability has taken its "Do this only
    /// once each turn" action. Other abilities have no such limit.
    pub(super) fn record_once_each_turn_action(&mut self, item: &StackItem) {
        if !item
            .triggered_ability
            .as_ref()
            .is_some_and(|ability| ability.once_each_turn_action)
        {
            return;
        }
        if let Some(key) = &item.trigger_use_key {
            self.state
                .once_each_turn_actions
                .insert((item.controller, key.clone()));
        }
    }

    pub(super) fn once_each_turn_action_taken(&self, item: &StackItem) -> bool {
        item.trigger_use_key.as_ref().is_some_and(|key| {
            self.state
                .once_each_turn_actions
                .contains(&(item.controller, key.clone()))
        })
    }

    /// Record one completed bending action, then let abilities see it.
    pub(super) fn record_bend(
        &mut self,
        player: PlayerId,
        kind: crate::state::BendKind,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        self.state.turn_history.current.player_mut(player).bends[kind as usize] = true;
        self.fire_triggers(&[GameEvent::Bent { player }], events);
    }

    /// Stage triggers whose once-per-game and per-turn limits were already reserved when their
    /// event occurred. Attack declaration payment uses this to keep CR 603.2/603.3 use limits from
    /// being consumed by a later mana ability before the pending turn-based action commits.
    pub(super) fn stage_reserved_triggers(&mut self, mut collected: Vec<CollectedTrigger>) {
        if collected.is_empty() {
            return;
        }
        collected.sort_by_key(|trigger| self.state.apnap_rank(trigger.controller));
        let triggers = collected
            .into_iter()
            .map(|trigger| {
                let object_id = self.state.next_object_id;
                self.state.next_object_id += 1;
                let mut trigger_context = trigger.trigger_context;
                let group = if trigger.is_grouped_entry() {
                    trigger
                        .caused_by_entering
                        .iter()
                        .map(|entrant| TriggerObjectRef {
                            object_id: entrant.object_id,
                            zone_change_generation: entrant.zone_change_generation,
                            controller_at_event: entrant.controller,
                        })
                        .collect()
                } else {
                    trigger.exiled_group
                };
                if !group.is_empty() {
                    trigger_context.trigger_object_group =
                        u32::try_from(self.state.trigger_object_groups.len()).ok();
                    self.state.trigger_object_groups.push(group);
                }
                if let Some(snapshot) = trigger.captured_spell {
                    self.state
                        .captured_spell_copies
                        .insert(object_id, *snapshot);
                }
                if let Some(reference) = trigger.trigger_context.activated_stack_object {
                    if let Some(item) = self.state.stack.iter().find(|item| {
                        item.id == reference.object_id
                            && reference.zone_change_generation.is_none()
                            && !item.is_copy
                            && item.activated_ability.is_some()
                    }) {
                        self.state.captured_activated_abilities.insert(
                            object_id,
                            crate::state::CapturedActivatedAbility {
                                item: item.clone(),
                                presentation: self
                                    .state
                                    .stack_presentations
                                    .get(&item.id)
                                    .cloned()
                                    .unwrap_or_default(),
                            },
                        );
                    }
                }
                let card_name = trigger.source_label;
                let may = trigger.ability.may;
                let presentation = trigger.presentation;
                StagedTrigger {
                    object_id,
                    source_permanent_id: Some(trigger.source_id),
                    source_owner: self
                        .state
                        .objects
                        .get(&trigger.source_id)
                        .map(|object| object.owner)
                        .unwrap_or(trigger.controller),
                    source_face_index: trigger.face_index,
                    source_zone_change: trigger.source_zone_change,
                    source_face_change: trigger.source_face_change,
                    card_id: trigger.card_id,
                    card_name,
                    controller: trigger.controller,
                    ability_index: trigger.ability_index,
                    ability_origin: trigger.ability_origin,
                    ability: trigger.ability,
                    ability_text: trigger.ability_text,
                    presentation,
                    trigger_context,
                    may,
                }
            })
            .collect();
        self.state
            .staged_trigger_groups
            .push_back(StagedTriggerGroup { triggers });
    }

    pub(super) fn stage_triggers(&mut self, collected: Vec<CollectedTrigger>) {
        let reserved = self.reserve_trigger_uses(collected);
        self.stage_reserved_triggers(reserved);
    }

    /// CR 603.2c / 603.2d: determine how many extra instances a just-triggered ability creates.
    /// Each modifier sees the source permanent's event-time/LKI fact, while the modifier's own
    /// controller and condition remain live at the trigger-check boundary.
    fn additional_trigger_instances(&self, trigger: &CollectedTrigger) -> u32 {
        let Some(source_fact) = trigger.source_fact.as_ref() else {
            return 0;
        };
        self.state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .flat_map(|modifier_id| {
                let controller = self.controller_of(modifier_id);
                self.applying_layer_free_static_definitions(modifier_id)
                    .into_iter()
                    .filter_map(move |ability| {
                        controller.map(|controller| (modifier_id, controller, ability))
                    })
            })
            .filter_map(|(modifier_id, controller, ability)| {
                let StaticAbilityDef::AdditionalTriggeredAbilityInstances {
                    controllers,
                    source_filter,
                    caused_by_entering,
                    additional_count,
                } = ability
                else {
                    return None;
                };
                let context = self.static_source_condition_context(modifier_id, controller);
                (super::history::relative_player_set_contains(
                    &self.state,
                    controllers,
                    controller,
                    trigger.controller,
                ) && super::history::permanent_event_fact_matches(
                    &self.state,
                    &source_filter,
                    source_fact,
                    context,
                ) && caused_by_entering.as_ref().is_none_or(|cause| {
                    // CR 603.2d: only an ability of a permanent, not Bloodghast's in a graveyard.
                    self.state
                        .objects
                        .get(&trigger.source_id)
                        .is_some_and(|source| source.zone == Zone::Battlefield)
                        && trigger.caused_by_entering.iter().any(|entrant| {
                            super::history::relative_player_set_contains(
                                &self.state,
                                cause.controllers,
                                controller,
                                entrant.controller,
                            ) && super::history::permanent_event_fact_matches(
                                &self.state,
                                &cause.filter,
                                entrant,
                                context,
                            )
                        })
                }))
                .then_some(additional_count)
            })
            .fold(0, u32::saturating_add)
    }

    /// CR 603.2 / 603.6a: drop the triggers this entrant would cause when an
    /// [`StaticAbilityDef::EnteringDoesntCauseTriggers`] covers it. `triggers` are exactly the
    /// abilities this one entry event caused (the entrant's own and every observer's), so the
    /// suppression applies to no other event in the same batch. The entrant is matched with its
    /// post-entry characteristics (continuous effects included), and the statics are read from
    /// the post-entry battlefield, so a suppressor entering simultaneously applies as well.
    /// Each static's controller and condition are evaluated live at this trigger check.
    fn retain_triggers_caused_by_entry(
        &self,
        entering_id: ObjectId,
        triggers: &mut Vec<CollectedTrigger>,
    ) {
        if triggers.is_empty() {
            return;
        }
        let Some(entrant) = self.event_object_fact(entering_id) else {
            return;
        };
        let suppressed_scopes: Vec<(PlayerId, RelativePlayerSet)> = self
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .flat_map(|source_id| {
                let controller = self.controller_of(source_id);
                self.applying_layer_free_static_definitions(source_id)
                    .into_iter()
                    .filter_map(move |ability| {
                        controller.map(|controller| (source_id, controller, ability))
                    })
            })
            .filter_map(|(source_id, controller, ability)| {
                let StaticAbilityDef::EnteringDoesntCauseTriggers {
                    entering,
                    ability_controllers,
                } = ability
                else {
                    return None;
                };
                super::history::permanent_event_fact_matches(
                    &self.state,
                    &entering,
                    &entrant,
                    self.static_source_condition_context(source_id, controller),
                )
                .then_some((controller, ability_controllers))
            })
            .collect();
        if suppressed_scopes.is_empty() {
            return;
        }
        triggers.retain(|trigger| {
            !suppressed_scopes.iter().any(|&(controller, scope)| {
                super::history::relative_player_set_contains(
                    &self.state,
                    scope,
                    controller,
                    trigger.controller,
                )
            })
        });
    }

    /// Put staged triggers on the stack, stopping at the first player decision (CR 603.3b/603.3d).
    ///
    /// Idempotent and re-entrant-safe: it places what it can and returns, so every path that can
    /// *unblock* a decision calls it again rather than tracking where it left off.
    ///
    /// Cross-player order is never prompted — the active player's whole block is placed before any
    /// nonactive player's (CR 603.3b/101.4). Within a block, a player with two or more triggers
    /// chooses. Because [`Self::stage_triggers`] sorts by APNAP rank, one player's block is exactly
    /// the leading run of triggers sharing a controller, which is what makes the per-player prompts
    /// fall out as successive rounds with no extra bookkeeping.
    pub(super) fn flush_staged_triggers(&mut self, events: &mut Vec<rv1::RuledEvent>) {
        // CR 103.6 / 117.5: opening-hand actions finish before the first priority/SBA boundary.
        if self.state.opening.is_some() {
            return;
        }
        loop {
            // A parked resolution outranks: its spell is still resolving, and its triggers wait for
            // the next time a player would receive priority (CR 603.3). A parked *target* choice
            // (CR 603.3d) stops the drain because targets are chosen as each ability is put on the
            // stack — so the next trigger cannot be placed until this one is finished.
            match self.state.blocking_choice() {
                Some(BlockingChoice::Resolution)
                | Some(BlockingChoice::AbilityActivation)
                | Some(BlockingChoice::AttackDeclaration)
                | Some(BlockingChoice::TriggerTarget)
                | Some(BlockingChoice::CombatDamage) => return,
                // Not a stopping condition here: this is the block we are draining, and the
                // handling below is what either prompts for it or finishes it.
                Some(BlockingChoice::TriggerOrder) | None => {}
            }
            // An ordering block already in progress is drained before any new group is opened.
            if let Some(pending) = self.state.pending_trigger_order.as_mut() {
                match pending.candidates.len() {
                    // Still a real choice: ask (once per candidate set) and wait.
                    2.. => {
                        if !pending.prompt_emitted {
                            pending.prompt_emitted = true;
                            let controller = pending.deciding_player;
                            let candidates = pending.candidates.clone();
                            events.push(ev_trigger_order_required(controller, &candidates));
                            events.push(ev_log(format!(
                                "Simultaneous triggers: P{controller} chooses which of {} goes on the stack next",
                                candidates.len()
                            )));
                        }
                        return;
                    }
                    // Exactly one left, so there is nothing to choose — place it rather than
                    // making the player confirm a foregone conclusion.
                    1 => {
                        let staged = pending.candidates.remove(0);
                        self.state.pending_trigger_order = None;
                        self.push_trigger(staged, events);
                        continue;
                    }
                    _ => {
                        self.state.pending_trigger_order = None;
                        continue;
                    }
                }
            }
            // All abilities waiting at this priority boundary are ordered together (CR 603.3b),
            // including different discard occurrences and events during the same resolution.
            if self.state.staged_trigger_groups.len() > 1 {
                let mut triggers: Vec<_> = self
                    .state
                    .staged_trigger_groups
                    .drain(..)
                    .flat_map(|group| group.triggers)
                    .collect();
                triggers.sort_by_key(|trigger| self.state.apnap_rank(trigger.controller));
                self.state
                    .staged_trigger_groups
                    .push_back(StagedTriggerGroup { triggers });
            }
            let Some(group) = self.state.staged_trigger_groups.front_mut() else {
                return;
            };
            if group.triggers.is_empty() {
                self.state.staged_trigger_groups.pop_front();
                continue;
            }
            let controller = group.triggers[0].controller;
            let run = group
                .triggers
                .iter()
                .take_while(|trigger| trigger.controller == controller)
                .count();
            if run >= 2 {
                // The block leaves the group for good: it is now drained one pick at a time out of
                // `pending_trigger_order`, and what remains in the group is the other players'
                // blocks, each of which raises its own prompt when its turn comes.
                let candidates: Vec<StagedTrigger> = group.triggers.drain(..run).collect();
                self.state.pending_trigger_order = Some(PendingTriggerOrder {
                    deciding_player: controller,
                    candidates,
                    prompt_emitted: false,
                });
                continue;
            }
            let staged = group.triggers.remove(0);
            self.push_trigger(staged, events);
        }
    }

    /// Every permanent on every battlefield as a trigger-source snapshot, in APNAP order
    /// (CR 603.3b / 101.4): the active player's permanents first, then each nonactive player's.
    /// Triggers collected in this order go on the stack in the order the rules require.
    ///
    /// The single source of this ordering. Five event arms need it, and the one that rolled its
    /// own — the former upkeep-specific arm — scanned only the active player's battlefield, so a
    /// nonactive player's upkeep trigger never fired at all (CR 603.2: *every* permanent observes
    /// the event). `sort_by_key` is stable, so each player's battlefield keeps its own order.
    pub(super) fn battlefield_sources_apnap(&self) -> Vec<TriggerSourceSnapshot> {
        self.battlefield_snapshots_apnap(false)
    }

    /// [`Self::battlefield_sources_apnap`] without permanents that have no triggered abilities.
    /// Only for a list read solely by trigger matching, such as a tap action's observers: there a
    /// permanent without triggered abilities matches nothing. Zone snapshots keep every permanent,
    /// because they also supply last-known counters and leave/die event sources.
    pub(super) fn battlefield_trigger_observers_apnap(&self) -> Vec<TriggerSourceSnapshot> {
        self.battlefield_snapshots_apnap(true)
    }

    fn battlefield_snapshots_apnap(&self, observers_only: bool) -> Vec<TriggerSourceSnapshot> {
        // Each snapshot re-reads characteristics and the effective face; share them per object.
        let _memo = self.read_memo_scope();
        let mut ordered: Vec<usize> = (0..self.state.players.len()).collect();
        ordered.sort_by_key(|&i| self.state.apnap_rank(self.state.players[i].id));
        let mut sources = Vec::new();
        for pi in ordered {
            for &source_id in &self.state.players[pi].battlefield {
                if let Some(source) = self.trigger_source_snapshot_where(source_id, observers_only)
                {
                    sources.push(source);
                }
            }
        }
        sources
    }

    /// Cards in graveyards with a printed triggered ability that functions there (CR 113.6k /
    /// 113.6m), in APNAP order (CR 603.3b). Each snapshot holds only those graveyard abilities;
    /// cards without one are skipped before any snapshot is built.
    pub(super) fn graveyard_trigger_sources_apnap(&self) -> Vec<TriggerSourceSnapshot> {
        let mut ordered: Vec<usize> = (0..self.state.players.len()).collect();
        ordered.sort_by_key(|&i| self.state.apnap_rank(self.state.players[i].id));
        let mut sources = Vec::new();
        for pi in ordered {
            for &source_id in &self.state.players[pi].graveyard {
                let functions_here = self.effective_face(source_id).is_some_and(|face| {
                    face.triggered_abilities
                        .iter()
                        .any(|ability| ability.source_zone == AbilitySourceZone::Graveyard)
                });
                if !functions_here {
                    continue;
                }
                if let Some(source) = self.trigger_source_snapshot_functioning_in(
                    source_id,
                    true,
                    AbilitySourceZone::Graveyard,
                ) {
                    sources.push(source);
                }
            }
        }
        sources
    }

    /// Collect every triggered ability whose condition matches `event`, ordered APNAP (CR 603.3b).
    pub(super) fn collect_triggers(
        &self,
        event: &GameEvent,
        sources: &[TriggerSourceSnapshot],
    ) -> Vec<CollectedTrigger> {
        match event {
            GameEvent::ZoneChanges(batch) => self.collect_zone_triggers(batch),
            GameEvent::AbilityActivated {
                controller,
                stack_object,
            } => sources
                .iter()
                .filter(|source| source.controller == *controller)
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        matches!(
                            condition,
                            TriggerCondition::WheneverControllerActivatesNonManaAbility
                        )
                    })
                })
                .map(|mut trigger| {
                    trigger.trigger_context.activated_stack_object = Some(*stack_object);
                    trigger
                })
                .collect(),
            // The completed operation is available for Blight observers; this delivery adds
            // payment consumers, not a new authored observer condition.
            GameEvent::Proliferated { player } => sources
                .iter()
                .filter(|source| source.controller == *player)
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        matches!(condition, TriggerCondition::WheneverYouProliferate)
                    })
                })
                .collect(),
            GameEvent::EvidenceCollected { player } => sources
                .iter()
                .filter(|source| source.controller == *player)
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        matches!(condition, TriggerCondition::WheneverYouCollectEvidence)
                    })
                })
                .collect(),
            GameEvent::Blighted(_) => vec![],
            GameEvent::UntapStepCompleted {
                active_player,
                untapped_count,
            } => sources
                .iter()
                .filter(|source| source.controller == *active_player)
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        matches!(
                            condition,
                            TriggerCondition::WheneverControllerUntapsOneOrMorePermanents
                        )
                    })
                })
                .map(|mut trigger| {
                    trigger.trigger_context.event_count = Some(*untapped_count);
                    trigger
                })
                .collect(),
            GameEvent::ClassLevelChanged {
                source,
                from_level,
                to_level,
            } => {
                if from_level == to_level {
                    Vec::new()
                } else {
                    sources
                        .iter()
                        .filter(|candidate| {
                            candidate.object_id == source.object_id
                                && candidate.zone_change_generation == source.zone_change_generation
                        })
                        .flat_map(|candidate| {
                            self.matching_snapshot_abilities(candidate, |condition| {
                                matches!(
                                    condition,
                                    TriggerCondition::WhenThisClassBecomesLevel { level }
                                        if *level == *to_level
                                )
                            })
                        })
                        .collect()
                }
            }
            GameEvent::TappedForKeywordCost(fact) => sources
                .iter()
                .filter(|candidate| {
                    candidate.object_id == fact.tapped.object_id
                        && candidate.zone_change_generation == fact.tapped.zone_change_generation
                })
                .flat_map(|candidate| {
                    let mut matching = self.matching_snapshot_abilities(candidate, |condition| {
                        matches!(
                            condition,
                            TriggerCondition::WheneverSelfTappedForKeywordCost { keywords }
                                if keywords.contains(&fact.keyword)
                        )
                    });
                    for trigger in &mut matching {
                        trigger.trigger_context.observed_object = Some(fact.permanent);
                    }
                    matching
                })
                .collect(),
            GameEvent::BecameSaddled {
                object,
                first_this_turn,
            } => sources
                .iter()
                .filter(|candidate| {
                    candidate.object_id == object.object_id
                        && candidate.zone_change_generation == object.zone_change_generation
                })
                .flat_map(|candidate| {
                    self.matching_snapshot_abilities(candidate, |condition| {
                        matches!(
                            condition,
                            TriggerCondition::WheneverSelfBecomesSaddled {
                                first_time_each_turn,
                            } if *first_this_turn || !first_time_each_turn
                        )
                    })
                })
                .collect(),
            GameEvent::Transformed { object } => sources
                .iter()
                .filter(|candidate| {
                    candidate.object_id == object.object_id
                        && candidate.zone_change_generation == object.zone_change_generation
                })
                .flat_map(|candidate| {
                    self.matching_snapshot_abilities(candidate, |condition| {
                        *condition == TriggerCondition::WhenSelfTransformsIntoThisFace
                    })
                })
                .collect(),
            // CR 702.170: the plotted card is in exile, so only its abilities that function
            // from exile can see the event (CR 113.6). It is matched by exact incarnation.
            GameEvent::BecamePlotted { object } => self
                .trigger_source_snapshot_functioning_in(
                    object.object_id,
                    true,
                    AbilitySourceZone::Exile,
                )
                .filter(|source| source.zone_change_generation == object.zone_change_generation)
                .map(|source| {
                    self.matching_snapshot_abilities(&source, |condition| {
                        *condition == TriggerCondition::WhenSelfBecomesPlotted
                    })
                })
                .unwrap_or_default(),
            // CR 702.29c: matched wherever the card ended up, so not through the graveyard sources.
            GameEvent::Cycled { card, chosen_x } => {
                let mut matching = self
                    .trigger_source_snapshot_functioning_in(
                        card.object_id,
                        true,
                        AbilitySourceZone::Graveyard,
                    )
                    .filter(|source| source.zone_change_generation == card.zone_change_generation)
                    .map(|source| {
                        self.matching_snapshot_abilities(&source, |condition| {
                            *condition == TriggerCondition::WhenSelfCycled
                        })
                    })
                    .unwrap_or_default();
                for trigger in &mut matching {
                    trigger.trigger_context.source_chosen_x = Some(*chosen_x);
                }
                matching
            }
            GameEvent::TurnedFaceUp { object, .. } => {
                let Some(fact) = self.event_object_fact(object.object_id) else {
                    return vec![];
                };
                sources
                    .iter()
                    .flat_map(|source| {
                        let is_self = source.object_id == object.object_id
                            && source.zone_change_generation == object.zone_change_generation;
                        self.matching_snapshot_abilities(source, |condition| match condition {
                            TriggerCondition::WhenSelfTurnedFaceUp => is_self,
                            TriggerCondition::WheneverPermanentTurnedFaceUp {
                                controller,
                                filter,
                            } => {
                                self.relative_player_matches(
                                    *controller,
                                    object.controller_at_event,
                                    source.controller,
                                ) && self.event_filter_matches(filter, &fact, source)
                            }
                            _ => false,
                        })
                    })
                    .collect()
            }
            GameEvent::EntersBattlefield { object_id, .. } => {
                let Some(obj) = self.state.objects.get(object_id) else {
                    return vec![];
                };
                let entering_id = *object_id;
                let (entering_card_id, entering_face_index) = self
                    .effective_card_identity(entering_id)
                    .map(|(card_id, face_index)| (card_id.to_string(), face_index))
                    .unwrap_or_else(|| (obj.card_id.clone(), obj.face_up_index));
                let Some(entering_characteristics) = self.characteristics(entering_id) else {
                    return vec![];
                };
                let entering_controller = entering_characteristics.controller;

                let mut out = Vec::new();
                out.extend(self.matching_triggered_abilities(
                    &entering_card_id,
                    entering_id,
                    entering_controller,
                    entering_face_index,
                    |tc| {
                        matches!(
                            tc,
                            TriggerCondition::WhenSelfEntersBattlefield
                                | TriggerCondition::WhenSelfEntersOrIsPutIntoGraveyardFromBattlefield
                        )
                    },
                ));

                for source in sources {
                    let src_ctrl = source.controller;
                    out.extend(self.matching_snapshot_abilities(source, |tc| {
                        let TriggerCondition::WheneverPermanentEntersBattlefield {
                            controller,
                            filter,
                            creature_filter,
                            ..
                        } = tc
                        else {
                            return false;
                        };
                        let rel_ok = self.relative_player_matches(
                            *controller,
                            entering_controller,
                            src_ctrl,
                        );
                        if !rel_ok {
                            return false;
                        }
                        let fact = self.event_object_fact(entering_id).expect("entrant exists");
                        self.event_filter_matches(filter, &fact, source)
                            && creature_filter.as_ref().is_none_or(|filter| {
                                Self::creature_event_filter_matches_characteristics(
                                    &entering_characteristics,
                                    filter,
                                )
                            })
                    }));
                }
                self.retain_triggers_caused_by_entry(entering_id, &mut out);
                out
            }
            GameEvent::Discarded(batch) => {
                let mut out = Vec::new();
                for source in sources {
                    // CR 603.2c: a per-card observer triggers once for each occurrence in the
                    // event, so a multi-card discard still produces one trigger per matching card.
                    for trigger in self.matching_snapshot_abilities(source, |condition| {
                        matches!(
                            condition,
                            TriggerCondition::WheneverPlayerDiscardsCard { .. }
                        )
                    }) {
                        let TriggerCondition::WheneverPlayerDiscardsCard { player, filter } =
                            &trigger.ability.trigger
                        else {
                            unreachable!("filtered to discard-card triggers")
                        };
                        if !self.relative_player_matches(*player, batch.player, trigger.controller)
                        {
                            continue;
                        }
                        for receipt in batch.cards.iter().filter(|receipt| {
                            filter.as_ref().is_none_or(|filter| {
                                receipt
                                    .known_card_id
                                    .as_ref()
                                    .and_then(|id| self.registry.get(id))
                                    .is_some_and(|card| {
                                        super::card_predicates::matches_filter_with_current_color(
                                            card,
                                            filter,
                                            receipt.known_colors.as_deref(),
                                        )
                                    })
                            })
                        }) {
                            let mut occurrence = trigger.clone();
                            occurrence.trigger_context.observed_object = Some(TriggerObjectRef {
                                object_id: receipt.object_id,
                                zone_change_generation: receipt.after_generation,
                                controller_at_event: receipt.player,
                            });
                            out.push(occurrence);
                        }
                    }
                    // The batch observer triggers once per committed discard action and carries
                    // the exact event-time count captured at collection.
                    for mut trigger in self.matching_snapshot_abilities(source, |condition| {
                        matches!(
                            condition,
                            TriggerCondition::WheneverPlayerDiscardsOneOrMoreCards { .. }
                        )
                    }) {
                        let TriggerCondition::WheneverPlayerDiscardsOneOrMoreCards { player } =
                            &trigger.ability.trigger
                        else {
                            unreachable!("filtered to discard-batch triggers")
                        };
                        if !self.relative_player_matches(*player, batch.player, trigger.controller)
                        {
                            continue;
                        }
                        trigger.trigger_context.event_count = Some(batch.cards.len() as u32);
                        out.push(trigger);
                    }
                }
                out
            }
            GameEvent::LibrarySearched {
                searcher,
                library_owner,
            } => {
                if searcher != library_owner {
                    return vec![];
                }
                sources
                    .iter()
                    .flat_map(|source| {
                        self.matching_snapshot_abilities(source, |condition| {
                            let TriggerCondition::WheneverPlayerSearchesOwnLibrary { player } =
                                condition
                            else {
                                return false;
                            };
                            self.relative_player_matches(*player, *searcher, source.controller)
                        })
                    })
                    .collect()
            }
            GameEvent::CountersPlaced {
                object,
                kind: CounterKind::Lore,
                before,
                after,
                read_ahead_entry,
                ..
            } => {
                if self
                    .state
                    .zone_change_generation
                    .get(&object.object_id)
                    .copied()
                    .unwrap_or(0)
                    != object.zone_change_generation
                {
                    return vec![];
                }
                let Some(characteristics) = self.characteristics(object.object_id) else {
                    return vec![];
                };
                if !characteristics.has_type("Enchantment") || !characteristics.has_type("Saga") {
                    return vec![];
                }
                let Some((card_id, face_index)) = self.effective_card_identity(object.object_id)
                else {
                    return vec![];
                };
                let triggers = self.matching_triggered_abilities(
                    card_id,
                    object.object_id,
                    object.controller_at_event,
                    face_index,
                    |condition| matches!(condition, TriggerCondition::SagaChapter { .. }),
                );
                let mut out = Vec::new();
                for trigger in triggers {
                    let TriggerCondition::SagaChapter { chapters } = &trigger.ability.trigger
                    else {
                        continue;
                    };
                    let occurrences = chapters
                        .iter()
                        .filter(|chapter| {
                            if *read_ahead_entry {
                                **chapter == *after
                            } else {
                                *before < **chapter && **chapter <= *after
                            }
                        })
                        .count();
                    out.extend(std::iter::repeat_n(trigger, occurrences));
                }
                out
            }
            GameEvent::CountersPlaced { .. } => vec![],
            GameEvent::RoomDoorUnlocked {
                object_id,
                face_index,
                player,
                fully_unlocked,
            } => {
                let mut out = Vec::new();
                if let Some(source) = sources.iter().find(|source| source.object_id == *object_id) {
                    if let Some(face) = self
                        .room_faces(*object_id)
                        .and_then(|faces| faces.get(*face_index))
                    {
                        let prior_abilities = self
                            .room_faces(*object_id)
                            .into_iter()
                            .flatten()
                            .take(*face_index)
                            .map(|door| door.triggered_abilities.len())
                            .sum::<usize>();
                        out.extend(
                            face.triggered_abilities
                                .iter()
                                .enumerate()
                                .filter(|(_, ability)| {
                                    ability.trigger == TriggerCondition::WhenThisDoorUnlocked
                                })
                                .filter(|(_, ability)| {
                                    self.trigger_while_condition_holds(
                                        source.object_id,
                                        source.controller,
                                        ability,
                                    ) && self.intervening_if_holds(
                                        source.object_id,
                                        source.controller,
                                        ability.intervening_if.as_ref(),
                                    )
                                })
                                .map(|(ability_index, ability)| CollectedTrigger {
                                    captured_spell: None,
                                    source_label: if source.source_concealed {
                                        "Face-down permanent".to_owned()
                                    } else {
                                        self.registry
                                            .get(&source.card_id)
                                            .and_then(|definition| {
                                                definition.face_display_name(*face_index)
                                            })
                                            .unwrap_or(&source.card_id)
                                            .to_owned()
                                    },
                                    source_id: source.object_id,
                                    card_id: source.card_id.clone(),
                                    face_index: *face_index,
                                    source_zone_change: source.zone_change_generation,
                                    source_face_change: source.face_change_generation,
                                    source_fact: Some(source.event_fact()),
                                    additional_instances: 0,
                                    caused_by_entering: Vec::new(),
                                    exiled_group: Vec::new(),
                                    controller: source.controller,
                                    ability_index: prior_abilities + ability_index,
                                    ability_origin: Some(TriggerAbilityOrigin::Printed(
                                        self.ability_definition(
                                            source.object_id,
                                            *face_index,
                                            vec![ability.ability_id.clone()],
                                        ),
                                    )),
                                    presentation: self.trigger_public_presentation(
                                        source.object_id,
                                        *face_index,
                                        Some(&TriggerAbilityOrigin::Printed(
                                            self.ability_definition(
                                                source.object_id,
                                                *face_index,
                                                vec![ability.ability_id.clone()],
                                            ),
                                        )),
                                        ability,
                                        if source.source_concealed {
                                            "Face-down permanent"
                                        } else {
                                            &face.name
                                        },
                                        source.source_concealed,
                                    ),
                                    ability: ability.clone(),
                                    ability_text: ability.fallback_text(
                                        if source.source_concealed {
                                            "Face-down permanent"
                                        } else {
                                            &face.name
                                        },
                                    ),
                                    trigger_context: TriggerContext::default(),
                                }),
                        );
                    }
                }
                if *fully_unlocked {
                    for source in sources {
                        out.extend(self.matching_snapshot_abilities(source, |condition| {
                            let TriggerCondition::WheneverPlayerFullyUnlocksRoom { player: who } =
                                condition
                            else {
                                return false;
                            };
                            self.relative_player_matches(*who, *player, source.controller)
                        }));
                    }
                }
                out
            }
            GameEvent::BecameTapped {
                object,
                is_creature,
                action,
            } => {
                let mut out = Vec::new();
                for source in sources {
                    if *is_creature {
                        let mut matching = self.matching_snapshot_abilities(source, |condition| {
                            let TriggerCondition::WheneverPlayerTapsCreature {
                                player,
                                controllers,
                                ..
                            } = condition
                            else {
                                return false;
                            };
                            self.relative_player_matches(*player, action.actor, source.controller)
                                && super::history::relative_player_set_contains(
                                    &self.state,
                                    *controllers,
                                    source.controller,
                                    object.controller_at_event,
                                )
                        });
                        for trigger in &mut matching {
                            if matches!(
                                trigger.ability.trigger,
                                TriggerCondition::WheneverPlayerTapsCreature {
                                    cardinality: TapTriggerCardinality::EachObject,
                                    ..
                                }
                            ) {
                                trigger.trigger_context.observed_object = Some(*object);
                            }
                        }
                        out.extend(matching);
                    }
                    if source.object_id == object.object_id
                        && source.zone_change_generation == object.zone_change_generation
                    {
                        out.extend(self.matching_snapshot_abilities(source, |condition| {
                            *condition == TriggerCondition::WheneverSelfBecomesTapped
                                || matches!(
                                    condition,
                                    TriggerCondition::WheneverSelfTappedForCastCost { kind }
                                        if action.cast_cost_kind == Some(*kind)
                                )
                        }));
                    }
                    if source.attached_to
                        == Some(AttachmentSnapshot::Object(
                            object.object_id,
                            object.zone_change_generation,
                        ))
                    {
                        let mut matching = self.matching_snapshot_abilities(source, |condition| {
                            *condition == TriggerCondition::WheneverAttachedObjectBecomesTapped
                        });
                        for trigger in &mut matching {
                            trigger.trigger_context.observed_object = Some(*object);
                        }
                        out.extend(matching);
                    }
                }
                out
            }
            GameEvent::LeavesBattlefield { source } => {
                let source = source.at_event(sources);
                self.matching_snapshot_abilities(source, |condition| {
                    *condition == TriggerCondition::WhenSelfLeavesBattlefield
                })
            }
            GameEvent::Sacrificed {
                source: sacrificed,
                player,
            } => {
                let sacrificed = sacrificed.at_event(sources);
                let observed = TriggerObjectRef {
                    object_id: sacrificed.object_id,
                    zone_change_generation: sacrificed.zone_change_generation,
                    controller_at_event: sacrificed.controller,
                };
                let mut out = Vec::new();
                for source in sources {
                    let mut matching = self.matching_snapshot_abilities(source, |condition| {
                        let TriggerCondition::WheneverPlayerSacrificesPermanent {
                            player: who,
                            filter,
                        } = condition
                        else {
                            return false;
                        };
                        self.event_filter_matches(filter, &sacrificed.event_fact(), source)
                            && self.relative_player_matches(*who, *player, source.controller)
                    });
                    for trigger in &mut matching {
                        trigger.trigger_context.observed_object = Some(observed);
                    }
                    out.extend(matching);
                }
                out
            }
            GameEvent::Dies {
                source: dying,
                was_creature,
            } => {
                let dying = dying.at_event(sources);
                let mut out = self.matching_snapshot_abilities(dying, |tc| {
                    matches!(
                        tc,
                        TriggerCondition::WhenSelfDies
                            | TriggerCondition::WhenSelfEntersOrIsPutIntoGraveyardFromBattlefield
                    )
                });
                let dying_ref = TriggerObjectRef {
                    object_id: dying.object_id,
                    zone_change_generation: dying.zone_change_generation,
                    controller_at_event: dying.controller,
                };
                // The committed battlefield-to-graveyard move advances exactly one generation.
                // Derive from the event snapshot, never the possibly newer current object.
                for trigger in &mut out {
                    if matches!(&trigger.ability.trigger, TriggerCondition::WhenSelfDies) {
                        trigger.trigger_context.observed_object = Some(dying_ref);
                    }
                    trigger.trigger_context.source_after_zone_change = Some(TriggerObjectRef {
                        object_id: dying.object_id,
                        zone_change_generation: dying.zone_change_generation + 1,
                        controller_at_event: dying.controller,
                    });
                }
                if !was_creature {
                    return out;
                }
                for source in sources {
                    if source.attached_to
                        == Some(AttachmentSnapshot::Object(
                            dying_ref.object_id,
                            dying_ref.zone_change_generation,
                        ))
                    {
                        let mut matching = self.matching_snapshot_abilities(source, |condition| {
                            *condition == TriggerCondition::WheneverAttachedObjectDies
                        });
                        for trigger in &mut matching {
                            trigger.trigger_context.observed_object = Some(dying_ref);
                        }
                        out.extend(matching);
                    }
                    let mut matching = self.matching_snapshot_abilities(source, |tc| {
                        let TriggerCondition::WheneverCreatureDies { controller, filter } = tc
                        else {
                            return false;
                        };
                        if !self.event_filter_matches(filter, &dying.event_fact(), source) {
                            return false;
                        }
                        self.relative_player_matches(
                            *controller,
                            dying.controller,
                            source.controller,
                        )
                    });
                    for trigger in &mut matching {
                        trigger.trigger_context.observed_object = Some(dying_ref);
                    }
                    out.extend(matching);
                }
                out
            }
            GameEvent::AttackersDeclared {
                attacking_player,
                attacks,
            } => {
                let other_attacker_count =
                    u32::try_from(attacks.len().saturating_sub(1)).unwrap_or(u32::MAX);
                // CR 702.149a compares powers as attackers are declared; a negative power counts
                // as its actual value (CR 107.1b).
                let signed_power = |object_id: ObjectId| {
                    self.characteristics(object_id)
                        .and_then(|characteristics| characteristics.signed_power())
                };
                let mut out = Vec::new();
                for attack in attacks {
                    let attacker_id = attack.attacker.object_id;
                    let Some(obj) = self.state.objects.get(&attacker_id) else {
                        continue;
                    };
                    if obj.controller != *attacking_player {
                        continue;
                    }
                    let (card_id, face_index) = self
                        .effective_card_identity(attacker_id)
                        .map(|(card_id, face_index)| (card_id.to_string(), face_index))
                        .unwrap_or_else(|| (obj.card_id.clone(), obj.face_up_index));
                    // `record_committed_events` has already appended this declaration, so the
                    // incarnation's first attack this turn is exactly one recorded declaration.
                    // Counting declarations rather than resolved triggers keeps a first attack
                    // whose intervening-if failed from re-arming a later combat (CR 603.4).
                    let first_attack_this_turn = self
                        .state
                        .turn_history
                        .current
                        .declared_attackers
                        .iter()
                        .filter(|fact| {
                            (fact.object_id, fact.zone_change_generation)
                                == (attacker_id, attack.attacker.zone_change_generation)
                        })
                        .count()
                        == 1;
                    let stronger_attacker_count = || {
                        let own = signed_power(attacker_id);
                        let stronger = attacks
                            .iter()
                            .filter(|other| other.attacker.object_id != attacker_id)
                            .filter(|other| signed_power(other.attacker.object_id) > own)
                            .count();
                        u32::try_from(stronger).unwrap_or(u32::MAX)
                    };
                    let mut matching = self.matching_triggered_abilities(
                        &card_id,
                        attacker_id,
                        obj.controller,
                        face_index,
                        |tc| {
                            let TriggerCondition::WheneverSelfAttacks {
                                minimum_other_attackers,
                                first_time_each_turn,
                                others_have_greater_power,
                            } = tc
                            else {
                                return false;
                            };
                            let counted_attackers = if *others_have_greater_power {
                                stronger_attacker_count()
                            } else {
                                other_attacker_count
                            };
                            counted_attackers >= *minimum_other_attackers
                                && (!*first_time_each_turn || first_attack_this_turn)
                        },
                    );
                    for trigger in &mut matching {
                        trigger.trigger_context.attacking_player = Some(*attacking_player);
                        trigger.trigger_context.defending_player = Some(attack.defending_player);
                        match attack.defender {
                            CombatDefenderTarget::Player(player) => {
                                trigger.trigger_context.attacked_player = Some(player);
                            }
                            CombatDefenderTarget::Permanent(permanent)
                                if self.characteristics(permanent.object_id).is_some_and(
                                    |characteristics| characteristics.has_type("Planeswalker"),
                                ) =>
                            {
                                trigger.trigger_context.attacked_planeswalker = Some(permanent);
                            }
                            CombatDefenderTarget::Permanent(_) => {}
                        }
                    }
                    out.extend(matching);

                    let attacker_fact = self.event_object_fact(attacker_id);
                    for source in sources {
                        let mut matching = self.matching_snapshot_abilities(source, |condition| {
                            let TriggerCondition::WheneverCreatureAttacks { controller, filter } =
                                condition
                            else {
                                return false;
                            };
                            self.relative_player_matches(
                                *controller,
                                *attacking_player,
                                source.controller,
                            ) && attacker_fact
                                .as_ref()
                                .is_some_and(|fact| self.event_filter_matches(filter, fact, source))
                        });
                        for trigger in &mut matching {
                            trigger.trigger_context.observed_object = Some(attack.attacker);
                            trigger.trigger_context.attacking_player = Some(*attacking_player);
                            trigger.trigger_context.defending_player =
                                Some(attack.defending_player);
                        }
                        out.extend(matching);
                        if source.attached_to
                            != Some(AttachmentSnapshot::Object(
                                attack.attacker.object_id,
                                attack.attacker.zone_change_generation,
                            ))
                        {
                            continue;
                        }
                        let mut matching = self.matching_snapshot_abilities(source, |condition| {
                            *condition == TriggerCondition::WheneverAttachedObjectAttacks
                        });
                        for trigger in &mut matching {
                            trigger.trigger_context.observed_object = Some(attack.attacker);
                            trigger.trigger_context.attacking_player = Some(*attacking_player);
                            trigger.trigger_context.defending_player =
                                Some(attack.defending_player);
                        }
                        out.extend(matching);
                    }
                }

                // In declaration order, so the triggers' order is deterministic.
                let mut attacked_players = Vec::new();
                for attack in attacks {
                    if let CombatDefenderTarget::Player(player) = attack.defender {
                        if !attacked_players.contains(&player) {
                            attacked_players.push(player);
                        }
                    }
                }
                for source in sources {
                    if source.controller != *attacking_player {
                        continue;
                    }
                    let mut matching = self.matching_snapshot_abilities(source, |condition| {
                        self.controller_attack_matches(condition, attacks, None, source)
                    });
                    if let [attack] = attacks.as_slice() {
                        for trigger in &mut matching {
                            trigger.trigger_context.observed_object = Some(attack.attacker);
                        }
                    }
                    out.extend(matching);
                    for &player in &attacked_players {
                        let mut matching = self.matching_snapshot_abilities(source, |condition| {
                            self.controller_attack_matches(condition, attacks, Some(player), source)
                        });
                        for trigger in &mut matching {
                            trigger.trigger_context.attacking_player = Some(*attacking_player);
                            trigger.trigger_context.defending_player = Some(player);
                            trigger.trigger_context.attacked_player = Some(player);
                        }
                        out.extend(matching);
                    }
                }

                for source in sources {
                    if !self
                        .state
                        .are_opponents(*attacking_player, source.controller)
                    {
                        continue;
                    }
                    let mut matching = self.matching_snapshot_abilities(source, |condition| {
                        let TriggerCondition::WheneverOpponentAttackGroup {
                            timing: AttackGroupTriggerTiming::AttackersDeclared,
                            destination,
                        } = condition
                        else {
                            return false;
                        };
                        attacks.iter().any(|attack| {
                            attack.defending_player == source.controller
                                && match (destination, attack.defender) {
                                    (
                                        AttackGroupDestination::Controller,
                                        CombatDefenderTarget::Player(player),
                                    ) => player == source.controller,
                                    (
                                        AttackGroupDestination::ControllerOrPlaneswalker,
                                        CombatDefenderTarget::Player(player),
                                    ) => player == source.controller,
                                    (
                                        AttackGroupDestination::ControllerOrPlaneswalker,
                                        CombatDefenderTarget::Permanent(permanent),
                                    ) => self.characteristics(permanent.object_id).is_some_and(
                                        |characteristics| characteristics.has_type("Planeswalker"),
                                    ),
                                    _ => false,
                                }
                        })
                    });
                    for trigger in &mut matching {
                        trigger.trigger_context.attacking_player = Some(*attacking_player);
                        trigger.trigger_context.defending_player = Some(source.controller);
                    }
                    out.extend(matching);
                }

                for source in sources {
                    let Some(AttachmentSnapshot::Player(attached_player)) = source.attached_to
                    else {
                        continue;
                    };
                    let Some(attack) = attacks
                        .iter()
                        .find(|attack| attack.defending_player == attached_player)
                    else {
                        continue;
                    };
                    let mut matching = self.matching_snapshot_abilities(source, |condition| {
                        *condition == TriggerCondition::WheneverAttachedPlayerIsAttacked
                    });
                    for trigger in &mut matching {
                        trigger.trigger_context.attacking_player = Some(*attacking_player);
                        trigger.trigger_context.defending_player = Some(attack.defending_player);
                    }
                    out.extend(matching);
                }
                out
            }
            GameEvent::BlockersDeclared { edges } => {
                let mut out = Vec::new();
                for source in sources {
                    for edge in edges {
                        let (related, source_is_blocker) =
                            if source.object_id == edge.blocker.object_id {
                                (edge.attacker, true)
                            } else if source.object_id == edge.attacker.object_id {
                                (edge.blocker, false)
                            } else {
                                continue;
                            };
                        let mut matching =
                            self.matching_snapshot_abilities(source, |condition| match condition {
                                TriggerCondition::WheneverSelfBlocksCreature { attacker }
                                    if source_is_blocker =>
                                {
                                    self.creature_event_filter_matches(
                                        edge.attacker.object_id,
                                        attacker,
                                    )
                                }
                                TriggerCondition::WheneverSelfBecomesBlockedByCreature {
                                    blocker,
                                } if !source_is_blocker => self
                                    .creature_event_filter_matches(edge.blocker.object_id, blocker),
                                _ => false,
                            });
                        for trigger in &mut matching {
                            trigger.trigger_context.observed_object = Some(related);
                        }
                        out.extend(matching);
                    }
                }

                // CR 509.3a, 509.3c: "blocks" and "becomes blocked" are one occurrence for each
                // creature this declaration made blocking or blocked, however many edges name it.
                for source in sources {
                    let blocks = edges
                        .iter()
                        .any(|edge| edge.blocker.object_id == source.object_id);
                    let becomes_blocked = edges
                        .iter()
                        .any(|edge| edge.attacker.object_id == source.object_id);
                    if !blocks && !becomes_blocked {
                        continue;
                    }
                    out.extend(self.matching_snapshot_abilities(source, |condition| {
                        blocks && *condition == TriggerCondition::WheneverSelfBlocks
                            || becomes_blocked
                                && *condition == TriggerCondition::WheneverSelfBecomesBlocked
                    }));
                }

                if let Some(combat) = self.state.combat.as_ref() {
                    for source in sources {
                        let attacking_players: BTreeSet<PlayerId> = combat
                            .attacking
                            .iter()
                            .filter(|attacker_id| !combat.blockers.contains_key(attacker_id))
                            .filter_map(|attacker_id| {
                                let assignment = combat.attack_assignments.get(attacker_id)?;
                                (assignment.defending_player == source.controller
                                    && assignment.defender
                                        == CombatDefenderTarget::Player(source.controller)
                                    && self.state.are_opponents(
                                        assignment.attacker.controller_at_event,
                                        source.controller,
                                    ))
                                .then_some(assignment.attacker.controller_at_event)
                            })
                            .collect();
                        for attacking_player in attacking_players {
                            let mut matching =
                                self.matching_snapshot_abilities(source, |condition| {
                                    matches!(
                                        condition,
                                        TriggerCondition::WheneverOpponentAttackGroup {
                                            timing: AttackGroupTriggerTiming::AfterBlockersDeclared,
                                            destination: AttackGroupDestination::Controller,
                                        }
                                    )
                                });
                            for trigger in &mut matching {
                                trigger.trigger_context.attacking_player = Some(attacking_player);
                                trigger.trigger_context.defending_player = Some(source.controller);
                            }
                            out.extend(matching);
                        }
                    }
                }
                out
            }
            GameEvent::DamageDealt { event } => {
                let source_id = event.source.object_id;
                let source_generation = event.source.zone_change_generation.unwrap_or_else(|| {
                    self.state
                        .zone_change_generation
                        .get(&source_id)
                        .copied()
                        .unwrap_or(0)
                });
                let source_ref = TriggerObjectRef {
                    object_id: source_id,
                    zone_change_generation: source_generation,
                    controller_at_event: event.source.controller,
                };
                let mut out = Vec::new();

                if let DamageRecipient::Player(defender_id) = event.recipient {
                    if let Some(obj) = self.state.objects.get(&source_id).filter(|_| {
                        self.object_is_current_battlefield_generation(source_id, source_generation)
                    }) {
                        let (card_id, face_index) = self
                            .effective_card_identity(source_id)
                            .map(|(card_id, face_index)| (card_id.to_string(), face_index))
                            .unwrap_or_else(|| (obj.card_id.clone(), obj.face_up_index));
                        let controller = event.source.controller;
                        let mut matching = self.matching_triggered_abilities(
                            &card_id,
                            source_id,
                            controller,
                            face_index,
                            |tc| match tc {
                                TriggerCondition::WheneverSelfDealsCombatDamageToPlayer => {
                                    event.classification == DamageClassification::Combat
                                }
                                TriggerCondition::WheneverSelfDealsDamageToOpponent => {
                                    self.state.are_opponents(defender_id, controller)
                                }
                                _ => false,
                            },
                        );
                        for trigger in &mut matching {
                            trigger.trigger_context.affected_player = Some(defender_id);
                        }
                        out.extend(matching);
                    }

                    if event.classification == DamageClassification::Combat && event.amount > 0 {
                        let source_was_creature =
                            event.source.types.iter().any(|kind| kind == "Creature")
                                || sources.iter().any(|source| {
                                    source.object_id == source_id
                                        && source.controller == event.source.controller
                                        && source.types.iter().any(|kind| kind == "Creature")
                                });
                        // CR 603.10: the creature as it is right after dealing the damage.
                        let creature = self
                            .event_object_fact(source_id)
                            .filter(|fact| fact.zone_change_generation == source_generation);
                        if source_was_creature {
                            for source in sources {
                                let mut matching =
                                    self.matching_snapshot_abilities(source, |condition| {
                                        let TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                                            source_controller,
                                            damaged_player,
                                            filter,
                                            cardinality: _,
                                        } = condition
                                        else {
                                            return false;
                                        };
                                        self.relative_player_matches(
                                            *source_controller,
                                            event.source.controller,
                                            source.controller,
                                        ) && self.relative_player_matches(
                                            *damaged_player,
                                            defender_id,
                                            source.controller,
                                        ) && (*filter == PermanentEventFilter::default()
                                            || creature.as_ref().is_some_and(|creature| {
                                                self.event_filter_matches(filter, creature, source)
                                            }))
                                    });
                                for trigger in &mut matching {
                                    if matches!(
                                        trigger.ability.trigger,
                                        TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                                            cardinality: CombatDamageTriggerCardinality::EachCreature,
                                            ..
                                        }
                                    ) {
                                        trigger.trigger_context.observed_object = Some(source_ref);
                                    }
                                    trigger.trigger_context.affected_player = Some(defender_id);
                                }
                                out.extend(matching);
                            }
                        }
                        for source in sources {
                            if source.attached_to
                                != Some(AttachmentSnapshot::Object(source_id, source_generation))
                            {
                                continue;
                            }
                            let mut matching = self.matching_snapshot_abilities(source, |condition| {
                                *condition
                                    == TriggerCondition::WheneverAttachedObjectDealsCombatDamageToPlayer
                            });
                            for trigger in &mut matching {
                                trigger.trigger_context.observed_object = Some(source_ref);
                                trigger.trigger_context.affected_player = Some(defender_id);
                            }
                            out.extend(matching);
                        }
                    }
                }

                out
            }
            GameEvent::PhaseBegan {
                phase,
                active_player,
            } => sources
                .iter()
                .flat_map(|source| {
                    self.matching_snapshot_abilities_with_origin(source, |condition, origin| {
                        let player_filter = match (phase, condition) {
                            (
                                rv1::PhaseId::Upkeep,
                                TriggerCondition::AtBeginningOfChosenPlayerUpkeep { link_id },
                            ) => {
                                return source.linked_choice(link_id, origin)
                                    == Some(&LinkedChoiceValue::Opponent(*active_player))
                                    && self
                                        .state
                                        .player_idx(*active_player)
                                        .is_some_and(|index| !self.state.players[index].has_lost);
                            }
                            (
                                rv1::PhaseId::Upkeep,
                                TriggerCondition::AtBeginningOfUpkeep { player },
                            )
                            | (
                                rv1::PhaseId::Draw,
                                TriggerCondition::AtBeginningOfDrawStep { player },
                            )
                            | (
                                rv1::PhaseId::EndStep,
                                TriggerCondition::AtBeginningOfEndStep { player },
                            )
                            | (
                                rv1::PhaseId::BeginCombat,
                                TriggerCondition::AtBeginningOfCombat { player },
                            )
                            | (
                                rv1::PhaseId::Main1,
                                TriggerCondition::AtBeginningOfFirstMainPhase { player },
                            ) => player,
                            // CR 505.1b: every postcombat main phase begins as `Main2`; only the
                            // turn's second main phase matches.
                            (
                                rv1::PhaseId::Main2,
                                TriggerCondition::AtBeginningOfSecondMainPhase { player },
                            ) if self.state.is_second_main_phase() => player,
                            (rv1::PhaseId::EndCombat, TriggerCondition::AtEachEndOfCombat) => {
                                return true;
                            }
                            _ => return false,
                        };
                        self.relative_player_matches(
                            *player_filter,
                            *active_player,
                            source.controller,
                        )
                    })
                })
                .collect(),
            GameEvent::CardDrawn { drawer, ordinal } => sources
                .iter()
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        let drawer_filter = match condition {
                            TriggerCondition::WheneverPlayerDrawsCard { drawer } => drawer,
                            TriggerCondition::WheneverPlayerDrawsNthCard {
                                drawer,
                                ordinal: trigger_ordinal,
                            } if *trigger_ordinal == *ordinal => drawer,
                            _ => return false,
                        };
                        self.relative_player_matches(*drawer_filter, *drawer, source.controller)
                    })
                })
                .collect(),
            GameEvent::LifeGained {
                player: gaining,
                first_this_turn,
            } => {
                // Every player's permanents watch, in APNAP order (CR 603.3b) — the amount is
                // irrelevant, one gain event fires each matching ability once.
                sources
                    .iter()
                    .flat_map(|source| {
                        self.matching_snapshot_abilities(source, |tc| {
                            let TriggerCondition::WheneverPlayerGainsLife {
                                player: player_filter,
                                first_during_your_turn,
                            } = tc
                            else {
                                return false;
                            };
                            (!first_during_your_turn
                                || (*first_this_turn
                                    && *gaining == source.controller
                                    && *gaining == self.state.active_player_id()))
                                && self.relative_player_matches(
                                    *player_filter,
                                    *gaining,
                                    source.controller,
                                )
                        })
                    })
                    .collect()
            }
            GameEvent::Surveilled {
                player: surveilling,
            } => sources
                .iter()
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        let TriggerCondition::WheneverPlayerSurveils {
                            player: player_filter,
                        } = condition
                        else {
                            return false;
                        };
                        self.relative_player_matches(
                            *player_filter,
                            *surveilling,
                            source.controller,
                        )
                    })
                })
                .collect(),
            GameEvent::Bent { player: bending } => sources
                .iter()
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        let TriggerCondition::WheneverPlayerBends { player } = condition else {
                            return false;
                        };
                        self.relative_player_matches(*player, *bending, source.controller)
                    })
                })
                .collect(),
            GameEvent::Investigated { .. } => Vec::new(),
            GameEvent::Explored { .. } => Vec::new(),
            GameEvent::Connived { .. } => Vec::new(),
            GameEvent::TargetsChosen {
                controller: targeting_controller,
                source: targeting_source,
                stack_object,
                targets,
                earlier_targeting,
            } => {
                // CR 603.2/115.9: becoming a target is observed after the complete legal target
                // set is chosen. A single object named multiple times by that object produces one
                // trigger per matching ability, while distinct watched permanents or spells each
                // produce their own trigger and retain their generation-bound event identity.
                let mut seen = HashSet::new();
                let distinct_targets: Vec<StackTarget> = targets
                    .iter()
                    .copied()
                    .filter(|target| seen.insert((target.object_id, target.zone_change_generation)))
                    .collect();
                let mut out = Vec::new();
                for source in sources {
                    for target in &distinct_targets {
                        let target_kind = rv1::TargetRefKind::try_from(target.kind)
                            .unwrap_or(rv1::TargetRefKind::Unspecified);
                        if matches!(
                            target_kind,
                            rv1::TargetRefKind::Unspecified | rv1::TargetRefKind::Permanent
                        ) && targeting::stack_target_identity_is_current(self, target)
                            && self
                                .state
                                .objects
                                .get(&target.object_id)
                                .is_some_and(|object| object.zone == Zone::Battlefield)
                        {
                            let Some(target_characteristics) =
                                self.characteristics(target.object_id)
                            else {
                                continue;
                            };
                            let target_controller = target_characteristics.controller;
                            let earlier_targeting = earlier_targeting
                                .iter()
                                .copied()
                                .filter(|fact| fact.permanent.0 == target.object_id)
                                .collect::<Vec<_>>();
                            let mut matching =
                                self.matching_snapshot_abilities(source, |condition| {
                                    let Some(permanent_type) = self
                                        .target_trigger_permanent_filter(
                                            condition,
                                            *targeting_source,
                                            *targeting_controller,
                                            source.object_id,
                                            source.controller,
                                            target.object_id,
                                            target_controller,
                                            &earlier_targeting,
                                        )
                                    else {
                                        return false;
                                    };
                                    match permanent_type {
                                        Some(PermanentTypeFilter::Creature) => {
                                            target_characteristics.is_creature()
                                        }
                                        Some(PermanentTypeFilter::Artifact) => {
                                            target_characteristics.is_artifact()
                                        }
                                        Some(PermanentTypeFilter::Enchantment) => {
                                            target_characteristics.has_type("Enchantment")
                                        }
                                        Some(PermanentTypeFilter::Land) => {
                                            target_characteristics.has_type("Land")
                                        }
                                        Some(PermanentTypeFilter::Planeswalker) => {
                                            target_characteristics.has_type("Planeswalker")
                                        }
                                        Some(PermanentTypeFilter::Battle) => {
                                            target_characteristics.has_type("Battle")
                                        }
                                        None => true,
                                    }
                                });
                            for trigger in &mut matching {
                                trigger.trigger_context.observed_object =
                                    self.trigger_object_ref(target.object_id);
                                trigger.trigger_context.targeting_stack_object =
                                    Some(*stack_object);
                            }
                            out.extend(matching);
                        }

                        if !matches!(
                            target_kind,
                            rv1::TargetRefKind::Unspecified | rv1::TargetRefKind::Stack
                        ) || !targeting::stack_target_identity_is_current(self, target)
                        {
                            continue;
                        }
                        let Some(target_stack_item) = self.state.stack.iter().find(|item| {
                            item.id == target.object_id && item.ability_text.is_none()
                        }) else {
                            continue;
                        };
                        let target_controller = target_stack_item.controller;
                        let mut matching = self.matching_snapshot_abilities(source, |condition| {
                            let Some(spell_filter) = self.target_trigger_spell_filter(
                                condition,
                                *targeting_source,
                                *targeting_controller,
                                source.controller,
                                target_controller,
                            ) else {
                                return false;
                            };
                            targeting::stack_spell_target_legal(
                                &self.state,
                                self.registry,
                                target.object_id,
                                spell_filter,
                                source.controller,
                            )
                        });
                        for trigger in &mut matching {
                            trigger.trigger_context.observed_stack_object =
                                Some(TriggerStackObjectRef {
                                    stack_object: StackObjectRef {
                                        object_id: target.object_id,
                                        zone_change_generation: target.zone_change_generation,
                                    },
                                    controller_at_event: target_controller,
                                });
                            trigger.trigger_context.targeting_stack_object = Some(*stack_object);
                        }
                        out.extend(matching);
                    }
                }
                out
            }
            GameEvent::ManaSpentCastingSpell {
                player,
                before,
                after,
            } => sources
                .iter()
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                        let TriggerCondition::WheneverPlayerExpendsMana {
                            player: who,
                            amount,
                        } = condition
                        else {
                            return false;
                        };
                        self.relative_player_matches(*who, *player, source.controller)
                            && *before < u64::from(*amount)
                            && u64::from(*amount) <= *after
                    })
                })
                .collect(),
            GameEvent::CrimeCommitted { player } => sources
                .iter()
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |condition| {
                    matches!(condition, TriggerCondition::WheneverPlayerCommitsCrime { player: who }
                        if self.relative_player_matches(*who, *player, source.controller))
                })
                })
                .collect(),
            GameEvent::SpellCast { fact } => sources
                .iter()
                .flat_map(|source| {
                    self.matching_snapshot_abilities(source, |tc| {
                        let producer = (source.object_id, source.zone_change_generation);
                        let tc = super::mana_spending::bind_mana_producer(tc, fact, producer);
                        self.spell_cast_trigger_matches(&tc, fact, source.controller)
                    })
                })
                .map(|mut trigger| {
                    trigger.captured_spell = self.captured_triggering_spell(&trigger.ability, fact);
                    trigger
                })
                .collect(),
            GameEvent::SpellCopied { fact } => {
                debug_assert!(fact.occurrence.zone_change_generation.is_none());
                sources
                    .iter()
                    .flat_map(|source| {
                        self.matching_snapshot_abilities(source, |condition| {
                            self.cast_or_copy_trigger_matches(
                                condition,
                                fact.controller,
                                &fact.matched_card_types,
                                source.controller,
                            )
                        })
                    })
                    .collect()
            }
        }
    }

    /// The committed targets of one spell or ability, with this turn's earlier targeting of the
    /// same permanents. The caller records the event exactly once, when the object is committed.
    pub(super) fn targets_chosen_event(
        &self,
        controller: PlayerId,
        source: TargetingSourceKind,
        stack_object: StackObjectRef,
        targets: Vec<StackTarget>,
    ) -> GameEvent {
        let named = self.targeted_permanents(&targets);
        let earlier_targeting = self
            .state
            .turn_history
            .current
            .targeted_permanents
            .iter()
            .copied()
            .filter(|fact| named.contains(&fact.permanent))
            .collect();
        GameEvent::TargetsChosen {
            controller,
            source,
            stack_object,
            targets,
            earlier_targeting,
        }
    }

    /// The distinct battlefield incarnations these targets name.
    pub(super) fn targeted_permanents(&self, targets: &[StackTarget]) -> Vec<(ObjectId, u64)> {
        let mut permanents = Vec::new();
        for target in targets {
            let is_permanent = matches!(
                rv1::TargetRefKind::try_from(target.kind),
                Ok(rv1::TargetRefKind::Unspecified | rv1::TargetRefKind::Permanent)
            ) && self
                .state
                .objects
                .get(&target.object_id)
                .is_some_and(|object| object.zone == Zone::Battlefield)
                && targeting::stack_target_identity_is_current(self, target);
            let identity = (
                target.object_id,
                self.state
                    .zone_change_generation
                    .get(&target.object_id)
                    .copied()
                    .unwrap_or(0),
            );
            if is_permanent && !permanents.contains(&identity) {
                permanents.push(identity);
            }
        }
        permanents
    }

    fn targeting_source_matches(
        filter: TargetingSourceFilter,
        source: TargetingSourceKind,
    ) -> bool {
        match filter {
            TargetingSourceFilter::SpellCast => source == TargetingSourceKind::SpellCast,
            TargetingSourceFilter::Spell => matches!(
                source,
                TargetingSourceKind::SpellCast | TargetingSourceKind::SpellCopy
            ),
            TargetingSourceFilter::Ability => source == TargetingSourceKind::Ability,
            TargetingSourceFilter::SpellOrAbility => true,
        }
    }

    /// Return the watched permanent-type filter when a target-trigger condition matches all
    /// source/controller/identity predicates. `Some(None)` is a match with no type restriction;
    /// `None` means the condition does not match this targeting event. `earlier_targeting` holds
    /// this turn's earlier events for the same target incarnation.
    #[allow(clippy::too_many_arguments)]
    fn target_trigger_permanent_filter(
        &self,
        condition: &TriggerCondition,
        targeting_source: TargetingSourceKind,
        targeting_controller: PlayerId,
        source_id: ObjectId,
        source_controller: PlayerId,
        target_id: ObjectId,
        target_controller: PlayerId,
        earlier_targeting: &[crate::state::TargetedPermanentFact],
    ) -> Option<Option<PermanentTypeFilter>> {
        match condition {
            TriggerCondition::WheneverSelfBecomesTarget {
                source,
                source_controller: source_controller_filter,
                first_time_each_turn,
            } => (source_id == target_id
                && (!*first_time_each_turn
                    || !earlier_targeting.iter().any(|fact| {
                        Self::targeting_source_matches(*source, fact.source)
                            && self.relative_player_matches(
                                *source_controller_filter,
                                fact.controller,
                                source_controller,
                            )
                    }))
                && Self::targeting_source_matches(*source, targeting_source)
                && self.relative_player_matches(
                    *source_controller_filter,
                    targeting_controller,
                    source_controller,
                ))
            .then_some(None),
            TriggerCondition::WheneverPermanentBecomesTarget {
                source,
                source_controller: source_controller_filter,
                target_controller: target_controller_filter,
                permanent_type,
                exclude_self,
            } => ((!*exclude_self || source_id != target_id)
                && Self::targeting_source_matches(*source, targeting_source)
                && self.relative_player_matches(
                    *source_controller_filter,
                    targeting_controller,
                    source_controller,
                )
                && self.relative_player_matches(
                    *target_controller_filter,
                    target_controller,
                    source_controller,
                ))
            .then_some(*permanent_type),
            _ => None,
        }
    }

    fn target_trigger_spell_filter<'a>(
        &self,
        condition: &'a TriggerCondition,
        targeting_source: TargetingSourceKind,
        targeting_controller: PlayerId,
        source_controller: PlayerId,
        target_controller: PlayerId,
    ) -> Option<&'a StackSpellFilter> {
        let TriggerCondition::WheneverSpellBecomesTarget {
            source,
            source_controller: source_controller_filter,
            target_controller: target_controller_filter,
            spell_filter,
        } = condition
        else {
            return None;
        };
        (Self::targeting_source_matches(*source, targeting_source)
            && self.relative_player_matches(
                *source_controller_filter,
                targeting_controller,
                source_controller,
            )
            && self.relative_player_matches(
                *target_controller_filter,
                target_controller,
                source_controller,
            ))
        .then_some(spell_filter)
    }

    pub(super) fn relative_player_matches(
        &self,
        filter: CastTriggerPlayer,
        player: PlayerId,
        source_controller: PlayerId,
    ) -> bool {
        match filter {
            CastTriggerPlayer::Controller => player == source_controller,
            CastTriggerPlayer::Opponent => self.state.are_opponents(player, source_controller),
            CastTriggerPlayer::AnyPlayer => true,
        }
    }

    pub(super) fn matching_triggered_abilities(
        &self,
        card_id: &str,
        source_id: ObjectId,
        controller: PlayerId,
        face_index: usize,
        filter: impl Fn(&TriggerCondition) -> bool,
    ) -> Vec<CollectedTrigger> {
        let abilities = self.effective_triggered_abilities(source_id, card_id, face_index);
        abilities
            .into_iter()
            // Self zone-change triggers look back to, or ahead into, the battlefield.
            .filter(|(_, ta, _)| ta.source_zone.is_battlefield())
            .filter(|(_, ta, _)| filter(&ta.trigger))
            // CR 603.4, first of the two checks: an intervening-"if" clause that is false as the
            // ability would go on the stack means it never triggers at all.
            .filter(|(_, ta, _)| {
                let requires_event_context = ta
                    .intervening_if
                    .as_ref()
                    .is_some_and(GameCondition::requires_observed_object_context);
                self.trigger_while_condition_holds(source_id, controller, ta)
                    && (requires_event_context
                        || self.intervening_if_holds(
                            source_id,
                            controller,
                            ta.intervening_if.as_ref(),
                        ))
            })
            .map(|(idx, ta, origin)| {
                let trigger_context = TriggerContext {
                    linked_exile_occurrence: self.linked_exile_occurrence(source_id),
                    ..TriggerContext::default()
                };
                CollectedTrigger {
                    captured_spell: None,
                    source_label: self.trigger_source_public_label(source_id, card_id, face_index),
                    source_id,
                    card_id: card_id.to_string(),
                    face_index,
                    source_zone_change: {
                        let current = self
                            .state
                            .zone_change_generation
                            .get(&source_id)
                            .copied()
                            .unwrap_or(0);
                        if self
                            .state
                            .objects
                            .get(&source_id)
                            .is_some_and(|object| object.zone != Zone::Battlefield)
                        {
                            current.saturating_sub(1)
                        } else {
                            current
                        }
                    },
                    source_face_change: self
                        .state
                        .face_change_generation
                        .get(&source_id)
                        .copied()
                        .unwrap_or(0),
                    source_fact: self.event_object_fact(source_id),
                    additional_instances: 0,
                    caused_by_entering: Vec::new(),
                    exiled_group: Vec::new(),
                    controller,
                    ability_index: idx,
                    ability_origin: Some(origin.clone()),
                    presentation: self.trigger_public_presentation(
                        source_id,
                        face_index,
                        Some(&origin),
                        &ta,
                        &self.trigger_source_face_label(source_id, card_id, face_index),
                        self.state
                            .objects
                            .get(&source_id)
                            .is_some_and(|object| object.face_down),
                    ),
                    ability: ta.clone(),
                    ability_text: ta.fallback_text_with_path(
                        &self.trigger_source_face_label(source_id, card_id, face_index),
                        &trigger_ability_path(&origin, &ta),
                    ),
                    trigger_context,
                }
            })
            .collect()
    }

    pub(super) fn linked_exile_occurrence(
        &self,
        source_id: ObjectId,
    ) -> Option<LinkedExileOccurrence> {
        let object = self.state.objects.get(&source_id)?;
        Some(if object.copiable_values.is_some() {
            LinkedExileOccurrence::AcquiredCopy(
                object
                    .active_copy_occurrence
                    .unwrap_or(object.copy_revision),
            )
        } else {
            LinkedExileOccurrence::NativeOrTokenBase
        })
    }

    pub(super) fn trigger_source_snapshot(
        &self,
        source_id: ObjectId,
    ) -> Option<TriggerSourceSnapshot> {
        self.trigger_source_snapshot_where(source_id, false)
    }

    /// None for an object without triggered abilities when `observers_only` is set.
    fn trigger_source_snapshot_where(
        &self,
        source_id: ObjectId,
        observers_only: bool,
    ) -> Option<TriggerSourceSnapshot> {
        self.trigger_source_snapshot_functioning_in(
            source_id,
            observers_only,
            AbilitySourceZone::Battlefield,
        )
    }

    /// A trigger-source snapshot holding only the abilities that function from `zone`
    /// (CR 113.6). A permanent's snapshot never carries its graveyard abilities, and a graveyard
    /// card's snapshot carries only those, controlled by its owner (CR 108.4a / 603.3a).
    fn trigger_source_snapshot_functioning_in(
        &self,
        source_id: ObjectId,
        observers_only: bool,
        zone: AbilitySourceZone,
    ) -> Option<TriggerSourceSnapshot> {
        let object = self.state.objects.get(&source_id)?;
        let (card_id, face_index) = self
            .effective_card_identity(source_id)
            .map(|(card_id, face_index)| (card_id.to_string(), face_index))
            .unwrap_or_else(|| (object.card_id.clone(), object.face_up_index));
        let mut triggered_abilities =
            self.effective_triggered_abilities(source_id, &card_id, face_index);
        triggered_abilities.retain(|(_, ability, _)| ability.source_zone == zone);
        if observers_only && triggered_abilities.is_empty() {
            return None;
        }
        super::read_memo::count_probe(super::read_memo::Probe::TriggerSourceSnapshot);
        let characteristics = self.characteristics(source_id);
        let controller = if zone.is_battlefield() {
            characteristics
                .as_ref()
                .map(|characteristics| characteristics.controller)
                .unwrap_or(object.controller)
        } else {
            object.owner
        };
        let zone_change_generation = self
            .state
            .zone_change_generation
            .get(&source_id)
            .copied()
            .unwrap_or(0);
        let choice_occurrence = linked_choices::linked_choice_occurrence(object);
        let linked_choices = self
            .state
            .linked_choices
            .iter()
            .filter(|record| {
                record.key.source_object_id == source_id
                    && record.key.source_zone_change == zone_change_generation
                    && record.key.occurrence == choice_occurrence
            })
            .cloned()
            .collect();
        let attached_to = object.attached_to.map(|recipient| match recipient {
            AttachmentRecipient::Object(object_id) => {
                let current_generation = self
                    .state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0);
                let attached_generation = self
                    .state
                    .objects
                    .get(&object_id)
                    .filter(|target| target.zone == Zone::Battlefield)
                    .map(|_| current_generation)
                    .unwrap_or_else(|| current_generation.saturating_sub(1));
                AttachmentSnapshot::Object(object_id, attached_generation)
            }
            AttachmentRecipient::Player(player_id) => AttachmentSnapshot::Player(player_id),
        });
        Some(TriggerSourceSnapshot {
            copy_snapshot: copying::token_copy_snapshot_from(&self.state, self.registry, source_id)
                .map(Box::new),
            linked_exile_occurrence: self.linked_exile_occurrence(source_id),
            linked_choices,
            counters: object.counters.clone(),
            designations: self.state.designations_of(source_id),
            keywords: characteristics
                .as_ref()
                .map(|c| c.keywords.clone())
                .unwrap_or_default(),
            owner: object.owner,
            is_token: object.is_token(),
            all_creature_types: characteristics
                .as_ref()
                .is_some_and(|c| c.all_creature_types),
            colors: characteristics
                .as_ref()
                .map(|c| c.colors.clone())
                .unwrap_or_default(),
            types: characteristics
                .as_ref()
                .map(|c| c.types.clone())
                .unwrap_or_default(),
            supertypes: characteristics
                .as_ref()
                .map(|c| c.supertypes.clone())
                .unwrap_or_default(),
            power_toughness: characteristics
                .as_ref()
                .map(|c| (c.signed_power, c.signed_toughness))
                .unwrap_or_default(),
            power_above_base: characteristics
                .as_ref()
                .is_some_and(|c| c.power_above_base()),
            event_conditions_checked: false,
            object_id: source_id,
            triggered_abilities,
            face_name: if object.face_down {
                "Face-down permanent".to_owned()
            } else {
                self.effective_face(source_id)
                    .map(|face| face.name.clone())
                    .unwrap_or_else(|| object.card_id.clone())
            },
            card_id,
            source_concealed: object.face_down,
            controller,
            face_index,
            zone_change_generation,
            face_change_generation: self
                .state
                .face_change_generation
                .get(&source_id)
                .copied()
                .unwrap_or(0),
            attached_to,
        })
    }

    /// Definition provenance follows copiable values, not the physical card's registry ID.
    /// Room callers supply the original door slot rather than a flattened unlocked-face index.
    pub(super) fn ability_definition(
        &self,
        source_id: ObjectId,
        face_index: usize,
        ability_path: Vec<tricerules_card_model::AbilityId>,
    ) -> AbilityDefinitionId {
        ability_definition_from(
            &self.state,
            self.registry,
            source_id,
            face_index,
            ability_path,
        )
    }

    pub(super) fn effective_triggered_abilities(
        &self,
        source_id: ObjectId,
        _card_id: &str,
        face_index: usize,
    ) -> Vec<(usize, TriggeredAbilityDef, TriggerAbilityOrigin)> {
        let face_down = self
            .state
            .objects
            .get(&source_id)
            .is_some_and(|object| object.face_down);
        let removed_at = super::characteristics::latest_active_ability_removal(
            &self.state,
            self.registry,
            source_id,
        );
        let has_rules_text = !face_down
            && removed_at.is_none()
            && super::characteristics::printed_rules_text_is_present(
                &self.state,
                self.registry,
                source_id,
            );
        let mut printed = Vec::new();
        if has_rules_text {
            if let Some(faces) = self.room_faces(source_id) {
                for door in self
                    .state
                    .room_states
                    .get(&source_id)
                    .copied()
                    .unwrap_or_default()
                    .unlocked_indices()
                {
                    for ability in &faces[door].triggered_abilities {
                        printed.push((
                            ability.clone(),
                            self.ability_definition(
                                source_id,
                                door,
                                vec![ability.ability_id.clone()],
                            ),
                        ));
                    }
                }
            } else if let Some(face) = self.effective_face(source_id) {
                for ability in &face.triggered_abilities {
                    printed.push((
                        ability.clone(),
                        self.ability_definition(
                            source_id,
                            face_index,
                            vec![ability.ability_id.clone()],
                        ),
                    ));
                }
                let level = self.state.class_level(source_id);
                for ability in face
                    .class_level_bars
                    .iter()
                    .filter(|bar| level >= bar.level)
                    .flat_map(|bar| &bar.triggered_abilities)
                {
                    printed.push((
                        ability.clone(),
                        self.ability_definition(
                            source_id,
                            face_index,
                            vec![ability.ability_id.clone()],
                        ),
                    ));
                }
            }
        }
        if has_rules_text {
            // CR 707.9a / 305.7: what a copy effect added comes and goes with the copied text.
            printed.extend(self.effective_face(source_id).into_iter().flat_map(|face| {
                face.added_triggered_abilities
                    .iter()
                    .map(|added| (added.ability.clone(), added.definition.clone()))
                    .collect::<Vec<_>>()
            }));
        }
        if face_down && removed_at.is_none() {
            // CR 708.2 / 702.168a: the characteristics a face-down effect lists include ward {2}
            // for disguise. They are the object's only printed abilities while it is face down.
            printed.extend(self.face_down_listed_triggered_abilities(source_id));
        }
        let mut abilities: Vec<_> = printed
            .into_iter()
            .enumerate()
            .map(|(index, (ability, definition))| {
                (index, ability, TriggerAbilityOrigin::Printed(definition))
            })
            .collect();
        let mut next_index = abilities.len();
        let Some(characteristics) = self.characteristics(source_id) else {
            return abilities;
        };
        for (insertion_index, effect) in self.state.continuous_effects.iter().enumerate() {
            let ContinuousEffectKind::GrantTriggeredAbility(ability) = &effect.kind else {
                continue;
            };
            if removed_at.is_some_and(|position| (effect.timestamp, insertion_index) <= position) {
                continue;
            }
            if super::characteristics::effect_affects(
                &self.state,
                self.registry,
                effect,
                source_id,
                &characteristics,
            ) && self.continuous_effect_condition_holds(effect)
            {
                abilities.push((
                    next_index,
                    (**ability).clone(),
                    effect
                        .trigger_grant_origin
                        .clone()
                        .expect("trigger grant has provenance"),
                ));
                next_index += 1;
            }
        }
        abilities
    }

    pub(super) fn matching_snapshot_abilities(
        &self,
        source: &TriggerSourceSnapshot,
        filter: impl Fn(&TriggerCondition) -> bool,
    ) -> Vec<CollectedTrigger> {
        self.matching_snapshot_abilities_with_origin(source, |condition, _| filter(condition))
    }

    pub(super) fn matching_snapshot_abilities_with_origin(
        &self,
        source: &TriggerSourceSnapshot,
        filter: impl Fn(&TriggerCondition, &TriggerAbilityOrigin) -> bool,
    ) -> Vec<CollectedTrigger> {
        source
            .triggered_abilities
            .iter()
            .filter(|(_, ability, origin)| {
                filter(&source.bind_linked_choice(&ability.trigger, origin), origin)
            })
            .filter(|(_, ability, _)| {
                let requires_event_context =
                    ability.intervening_if.as_ref().is_some_and(|condition| {
                        condition.requires_affected_player_context()
                            || condition.requires_observed_object_context()
                            || condition.requires_triggering_spell_context()
                    });
                source.event_conditions_checked
                    || (self.trigger_while_condition_holds(
                        source.object_id,
                        source.controller,
                        ability,
                    ) && (requires_event_context
                        || self.intervening_if_holds(
                            source.object_id,
                            source.controller,
                            ability.intervening_if.as_ref(),
                        )))
            })
            .map(|(ability_index, ability, origin)| CollectedTrigger {
                captured_spell: None,
                source_label: if source.source_concealed {
                    "Face-down permanent".to_owned()
                } else {
                    self.registry
                        .get(&source.card_id)
                        .and_then(|definition| definition.face_display_name(source.face_index))
                        .unwrap_or(&source.card_id)
                        .to_owned()
                },
                source_id: source.object_id,
                card_id: source.card_id.clone(),
                face_index: source.face_index,
                source_zone_change: source.zone_change_generation,
                source_face_change: source.face_change_generation,
                source_fact: Some(source.event_fact()),
                additional_instances: 0,
                caused_by_entering: Vec::new(),
                exiled_group: Vec::new(),
                controller: source.controller,
                ability_index: *ability_index,
                ability_origin: Some(origin.clone()),
                presentation: self.trigger_public_presentation(
                    source.object_id,
                    source.face_index,
                    Some(origin),
                    ability,
                    &source.face_name,
                    source.source_concealed,
                ),
                ability: ability.clone(),
                ability_text: ability.fallback_text_with_path(
                    &source.face_name,
                    &trigger_ability_path(origin, ability),
                ),
                trigger_context: TriggerContext {
                    linked_exile_occurrence: source.linked_exile_occurrence,
                    ..TriggerContext::default()
                },
            })
            .collect()
    }

    /// Check the Millennium Calendar's CR 603.8 threshold from the current rules state. This is
    /// intentionally specialized: no other card or mechanic uses this state-trigger condition.
    pub(super) fn check_millennium_calendar_state_triggers(&mut self) {
        if self.state.is_terminal() {
            return;
        }
        let mut active = self.active_millennium_calendar_state_trigger_keys();
        let mut collected = Vec::new();
        // Only a source with this triggered ability matters, so skip the rest of the board.
        for source in self.battlefield_trigger_observers_apnap() {
            if !source.triggered_abilities.iter().any(|(_, ability, _)| {
                matches!(
                    ability.trigger,
                    TriggerCondition::WhenSourceHasAtLeast1000TimeCounters
                )
            }) {
                continue;
            }
            let Some(object) = self
                .state
                .objects
                .get(&source.object_id)
                .filter(|object| object.zone == Zone::Battlefield)
            else {
                continue;
            };
            if self
                .state
                .zone_change_generation
                .get(&source.object_id)
                .copied()
                .unwrap_or(0)
                != source.zone_change_generation
                || object.counter_count(CounterKind::Time) < 1_000
            {
                continue;
            }
            for trigger in self.matching_snapshot_abilities_with_origin(&source, |condition, _| {
                matches!(
                    condition,
                    TriggerCondition::WhenSourceHasAtLeast1000TimeCounters
                )
            }) {
                let Some(key) = millennium_calendar_state_trigger_key(
                    trigger.source_id,
                    trigger.source_zone_change,
                    &trigger.ability,
                    trigger.ability_origin.as_ref(),
                ) else {
                    continue;
                };
                if active.insert(key) {
                    collected.push(trigger);
                }
            }
        }
        if !collected.is_empty() {
            self.stage_triggers(collected);
        }
    }

    fn active_millennium_calendar_state_trigger_keys(&self) -> HashSet<TriggerUseKey> {
        let mut active = self
            .state
            .millennium_calendar_state_trigger_stack_keys
            .values()
            .cloned()
            .collect::<HashSet<_>>();
        for trigger in self
            .state
            .staged_trigger_groups
            .iter()
            .flat_map(|group| &group.triggers)
        {
            if let Some(key) = millennium_calendar_state_trigger_key(
                trigger.source_permanent_id,
                trigger.source_zone_change,
                &trigger.ability,
                trigger.ability_origin.as_ref(),
            ) {
                active.insert(key);
            }
        }
        if let Some(order) = self.state.pending_trigger_order.as_ref() {
            for trigger in &order.candidates {
                if let Some(key) = millennium_calendar_state_trigger_key(
                    trigger.source_permanent_id,
                    trigger.source_zone_change,
                    &trigger.ability,
                    trigger.ability_origin.as_ref(),
                ) {
                    active.insert(key);
                }
            }
        }
        for trigger in &self.state.pending_triggers {
            if let Some(key) = millennium_calendar_state_trigger_key(
                trigger.source_permanent_id,
                trigger.source_zone_change,
                &trigger.ability,
                trigger.ability_origin.as_ref(),
            ) {
                active.insert(key);
            }
        }
        active
    }

    pub(super) fn trigger_object_ref(&self, object_id: ObjectId) -> Option<TriggerObjectRef> {
        let characteristics = self.characteristics(object_id)?;
        Some(TriggerObjectRef {
            object_id,
            zone_change_generation: self
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0),
            controller_at_event: characteristics.controller,
        })
    }

    fn creature_event_filter_matches(
        &self,
        object_id: ObjectId,
        filter: &CreatureEventFilter,
    ) -> bool {
        self.characteristics(object_id)
            .is_some_and(|characteristics| {
                Self::creature_event_filter_matches_characteristics(&characteristics, filter)
            })
    }

    fn creature_event_filter_matches_characteristics(
        characteristics: &Characteristics,
        filter: &CreatureEventFilter,
    ) -> bool {
        characteristics.is_creature()
            && filter
                .required_subtypes
                .iter()
                .all(|subtype| characteristics.has_type(subtype))
            && filter
                .required_keywords
                .iter()
                .all(|keyword| characteristics.has_keyword(*keyword))
            && filter
                .excluded_keywords
                .iter()
                .all(|keyword| !characteristics.has_keyword(*keyword))
            && filter.power.is_none_or(|comparison| {
                characteristics
                    .signed_power
                    .is_some_and(|power| comparison.matches_signed(power))
            })
    }

    /// CR 603.4: evaluate a triggered ability's intervening-"if" clause against the current state.
    /// `None` (no clause) always holds. Called once when the trigger would go on the stack and
    /// again when it resolves — both checks read live state, which is the whole point of the rule.
    pub(super) fn intervening_if_holds(
        &self,
        source_id: ObjectId,
        controller: PlayerId,
        clause: Option<&GameCondition>,
    ) -> bool {
        self.intervening_if_holds_at_generation(source_id, controller, clause, None, None)
    }

    /// CR 603.2: whether a trigger event's "while" qualifier holds as the event occurs. It is
    /// checked only here, together with the first CR 603.4 check, and never at resolution.
    /// `None` always holds.
    pub(super) fn trigger_while_condition_holds(
        &self,
        source_id: ObjectId,
        controller: PlayerId,
        ability: &TriggeredAbilityDef,
    ) -> bool {
        self.intervening_if_holds(source_id, controller, ability.while_condition.as_ref())
    }

    pub(super) fn intervening_if_holds_at_generation(
        &self,
        source_id: ObjectId,
        controller: PlayerId,
        clause: Option<&GameCondition>,
        source_generation: Option<u64>,
        trigger_context: Option<&TriggerContext>,
    ) -> bool {
        clause.is_none_or(|condition| {
            self.condition_holds_with_trigger_context(
                condition,
                ConditionContext {
                    controller,
                    source_object_id: source_id,
                    source_zone_change: source_generation.unwrap_or_else(|| {
                        self.state
                            .zone_change_generation
                            .get(&source_id)
                            .copied()
                            .unwrap_or(0)
                    }),
                    resolving_spell_id: None,
                    stack_item: None,
                    previous_effect_result: None,
                },
                trigger_context,
            )
        })
    }

    /// The player a trigger's effects act on when the trigger names a player other than its
    /// controller ("**that player** draws an additional card"). `None` means "the ability's
    /// controller", which is every other trigger today. Stored on the stack item so the
    /// beneficiary survives the trip through the stack and any responses.
    fn trigger_player_for(event: &GameEvent) -> Option<PlayerId> {
        match event {
            GameEvent::PhaseBegan { active_player, .. } => Some(*active_player),
            GameEvent::UntapStepCompleted { active_player, .. } => Some(*active_player),
            GameEvent::Discarded(batch) => Some(batch.player),
            GameEvent::Sacrificed { player, .. } => Some(*player),
            GameEvent::Surveilled { player } => Some(*player),
            GameEvent::Investigated { player } => Some(*player),
            GameEvent::Explored { object } => Some(object.controller_at_event),
            GameEvent::Connived { object } => Some(object.controller_at_event),
            GameEvent::LibrarySearched { searcher, .. } => Some(*searcher),
            GameEvent::CrimeCommitted { player } => Some(*player),
            GameEvent::Blighted(receipt) => Some(receipt.player),
            GameEvent::Bent { player } => Some(*player),
            GameEvent::Proliferated { player } => Some(*player),
            GameEvent::EvidenceCollected { player } => Some(*player),
            GameEvent::ClassLevelChanged { source, .. } => Some(source.controller_at_event),
            GameEvent::ManaSpentCastingSpell { player, .. } => Some(*player),
            GameEvent::CardDrawn { drawer, .. } => Some(*drawer),
            GameEvent::SpellCast { fact } => Some(fact.caster),
            GameEvent::SpellCopied { fact } => Some(fact.controller),
            GameEvent::AbilityActivated { controller, .. } => Some(*controller),
            GameEvent::TargetsChosen { controller, .. } => Some(*controller),
            _ => None,
        }
    }

    /// Rebuild a waiting trigger's offer from captured rules identity and current legality.
    /// A departed physical source does not invalidate its already-created ability (CR 113.7a).
    pub(super) fn pending_trigger_target_offer(
        &self,
        trigger: &PendingTrigger,
    ) -> Option<rv1::TriggerNeedsTarget> {
        let source_id = trigger.source_permanent_id;
        let source_zone_change = trigger.source_zone_change;
        let controller = trigger.controller;
        if !self
            .state
            .players
            .iter()
            .any(|player| player.id == controller && !player.has_lost)
        {
            return None;
        }
        let ability = &trigger.ability;
        let ability_origin = &trigger.ability_origin;
        let ability_text = &trigger.ability_text;
        let presentation = &trigger.presentation;
        let trigger_context = trigger.trigger_context;
        let authored_definition = ability_origin.as_ref().and_then(|origin| match origin {
            TriggerAbilityOrigin::Printed(definition)
            | TriggerAbilityOrigin::StaticGrant { definition, .. } => Some(definition),
            TriggerAbilityOrigin::ResolvingGrant { definition, .. } => definition.as_ref(),
            TriggerAbilityOrigin::SpellKeyword(_) => None,
        });
        let ability_program =
            authored_definition.and_then(|definition| ability_program(self, definition));
        let needs_target = target_schema_with_program(
            &ability.effect,
            ability.targeting.as_ref(),
            ability_program,
        )
        .has_targets();
        // An ability without provenance can't tell what it remembers, so it offers no mode.
        let mode_memory = self.trigger_mode_memory(trigger);
        let modal_modes = ability.modal.as_ref().map(|modal| {
            modal
                .modes
                .iter()
                .enumerate()
                .map(|(mode_index, mode)| {
                    let program = authored_definition.and_then(|definition| {
                        ability_mode_program(self, definition, &mode.mode_id)
                    });
                    let mode_needs_target =
                        target_schema_with_program(&mode.effects, mode.targeting.as_ref(), program)
                            .has_targets();
                    let targets = compute_ability_targets_with_context_and_program(
                        self,
                        controller,
                        &TargetSourceIdentity::captured(source_id, source_zone_change),
                        &mode.effects,
                        mode.targeting.as_ref(),
                        trigger_context,
                        program,
                    );
                    let selectable = !mode_needs_target
                        || targets.groups.iter().all(legal_target_group_has_minimum);
                    let selectable = selectable
                        && mode_memory
                            .as_ref()
                            .is_ok_and(|key| !self.mode_was_chosen(key.as_ref(), &mode.mode_id));
                    rv1::LegalSpellMode {
                        mode_index: mode_index as u32,
                        label: mode_fallback(ability_text, &mode.mode_id),
                        selectable,
                        needs_target: mode_needs_target,
                        targets: Some(targets),
                        presentation: presentation.as_ref().map(|parent| {
                            child_presentation_ref(
                                self.registry,
                                parent,
                                PresentationPathComponent::Mode(mode.mode_id.clone()),
                                &mode.presentation,
                                mode_fallback(ability_text, &mode.mode_id),
                            )
                        }),
                        linked_cast_cost: None,
                        budget_cost: mode.budget_cost,
                    }
                })
                .collect::<Vec<_>>()
        });
        let legal_targets = if needs_target {
            Some(compute_ability_targets_with_context_and_program(
                self,
                controller,
                &TargetSourceIdentity::captured(source_id, source_zone_change),
                &ability.effect,
                ability.targeting.as_ref(),
                trigger_context,
                ability_program,
            ))
        } else {
            None
        };
        let has_legal_target = legal_targets
            .as_ref()
            .is_none_or(|targets| targets.groups.iter().all(legal_target_group_has_minimum));

        let needs_choice = needs_target || modal_modes.is_some();
        let allowance = ability.modal.as_ref().map(|modal| {
            self.mode_allowance(
                modal,
                controller,
                &TargetSourceIdentity::captured(source_id, source_zone_change),
                None,
            )
        });
        let (min_modes, max_modes) = allowance.map_or((0, 0), |modes| (modes.min, modes.max));
        // CR 603.3c: with no mode it could choose, an ability that lets its controller choose
        // none leaves the stack just as one that demands a mode does, so there is nothing to ask.
        let modal_has_enough_choices = allowance.is_none_or(|allowance| {
            modal_modes.as_ref().is_some_and(|modes| {
                allowance.max > 0
                    && modes.iter().any(|mode| mode.selectable)
                    && allowance.can_be_met_by(modes)
            })
        });
        if !needs_choice || !has_legal_target || !modal_has_enough_choices {
            return None;
        }
        Some(rv1::TriggerNeedsTarget {
            source_permanent_id: source_id,
            ability_index: trigger.ability_index as u32,
            ability_text: ability_text.clone(),
            controller_player_id: controller,
            may_decline: false,
            targets: legal_targets,
            min_modes,
            max_modes,
            modes: modal_modes.unwrap_or_default(),
            ability_presentation: presentation.clone(),
            source_zone_change_generation: Some(source_zone_change),
        })
    }

    /// Publish only the final waiting trigger after departures/SBAs and preserve APNAP placement.
    pub(super) fn refresh_or_retire_pending_trigger_offer(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        events
            .retain(|event| !matches!(event.ev, Some(rv1::ruled_event::Ev::TriggerNeedsTarget(_))));
        let mut retired = false;
        while self.state.blocking_choice() == Some(BlockingChoice::TriggerTarget) {
            let offer = self
                .state
                .pending_triggers
                .front()
                .and_then(|trigger| self.pending_trigger_target_offer(trigger));
            if let Some(offer) = offer {
                // A trigger still awaiting placement cannot grant priority.
                events.retain(|event| {
                    !matches!(
                        event.ev,
                        Some(
                            rv1::ruled_event::Ev::PriorityChanged(_)
                                | rv1::ruled_event::Ev::TriggerNeedsTarget(_)
                        )
                    )
                });
                events.push(rv1::RuledEvent {
                    ev: Some(rv1::ruled_event::Ev::TriggerNeedsTarget(offer)),
                });
                return;
            }
            self.state.pending_triggers.pop_front();
            retired = true;
            self.flush_staged_triggers(events);
        }
        if retired {
            events.retain(|event| {
                !matches!(event.ev, Some(rv1::ruled_event::Ev::PriorityChanged(_)))
            });
            if self.state.blocking_choice().is_none() {
                events.push(ev_priority_changed(self));
            }
        }
    }

    /// Put one staged trigger on the stack, or park it in `pending_triggers` when its effect needs
    /// a target (CR 603.3d).
    ///
    /// Only ever reached through [`Self::flush_staged_triggers`], which is what guarantees the
    /// caller has already fixed the order and that at most one target choice is outstanding.
    ///
    /// The effect is looked up from the registry here and again at resolution rather than being
    /// carried on the staged trigger, so an ability whose source has since left the battlefield
    /// still knows what it does.
    pub(super) fn push_trigger(
        &mut self,
        trigger: StagedTrigger,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let StagedTrigger {
            object_id: virtual_id,
            source_permanent_id,
            source_owner,
            source_face_index,
            source_zone_change,
            source_face_change,
            card_id,
            card_name,
            controller,
            ability_index,
            ability_origin,
            ability,
            ability_text,
            presentation,
            trigger_context,
            ..
        } = trigger;
        // An ability with no source is identified by its own stack object.
        let source_id = source_permanent_id.unwrap_or(virtual_id);
        let authored_definition = ability_origin.as_ref().and_then(|origin| match origin {
            TriggerAbilityOrigin::Printed(definition)
            | TriggerAbilityOrigin::StaticGrant { definition, .. } => Some(definition),
            TriggerAbilityOrigin::ResolvingGrant { definition, .. } => definition.as_ref(),
            TriggerAbilityOrigin::SpellKeyword(_) => None,
        });
        let ability_program =
            authored_definition.and_then(|definition| ability_program(self, definition));
        let mut schema = target_schema_with_program(
            &ability.effect,
            ability.targeting.as_ref(),
            ability_program,
        );
        schema.settle_trigger_x(
            ability.targeting.as_ref(),
            trigger_context.source_chosen_x.unwrap_or(0),
        );
        // "Up to X targets" with X = 0 has no target to choose.
        let needs_target = schema.groups.iter().any(|group| group.max > 0);
        let needs_choice = needs_target || ability.modal.is_some();
        if needs_choice {
            let was_empty = self.state.pending_triggers.is_empty();
            let may = ability.may;
            let pending = PendingTrigger {
                object_id: virtual_id,
                source_permanent_id: source_id,
                source_owner,
                source_face_index,
                source_zone_change,
                source_face_change,
                ability_index,
                ability,
                ability_text: ability_text.clone(),
                presentation: presentation.clone(),
                card_id,
                source_label: card_name.clone(),
                controller,
                ability_origin,
                trigger_context,
                // Preserve the ability's optionality; the target/mode prompt cannot decline it.
                // CR 603.5 places that choice on resolution.
                may,
            };
            let Some(offer) = self.pending_trigger_target_offer(&pending) else {
                // CR 603.3d: impossible mandatory targets or modes retire this trigger.
                return;
            };
            self.state.pending_triggers.push_back(pending);
            if was_empty {
                events.push(rv1::RuledEvent {
                    ev: Some(rv1::ruled_event::Ev::TriggerNeedsTarget(offer)),
                });
                events.push(ev_log_ability(
                    format!("Triggered: {card_name} — choose for: "),
                    &ability_text,
                    presentation.clone(),
                    String::new(),
                ));
            }
        } else {
            let state_trigger_key = millennium_calendar_state_trigger_key(
                source_id,
                source_zone_change,
                &ability,
                ability_origin.as_ref(),
            );
            self.state.stack_presentations.insert(
                virtual_id,
                StackPresentation {
                    source_label: Some(card_name.clone()),
                    primary: presentation.clone(),
                    ..Default::default()
                },
            );
            self.state.stack.push(StackItem {
                phyrexian_symbols_paid_with_life: 0,
                mana_spent_to_cast: Default::default(),
                id: virtual_id,
                controller,
                card_id,
                prototyped: false,
                targets: vec![],
                ability_text: Some(ability_text.clone()),
                source_permanent_id,
                source_owner: source_permanent_id.map(|_| source_owner),
                source_zone_change,
                trigger_use_key: ability_origin.clone().map(|ability_origin| TriggerUseKey {
                    object_id: source_id,
                    zone_change_generation: source_zone_change,
                    ability_origin,
                }),
                source_face_change,
                ability_index: Some(ability_index),
                activated_ability: None,
                activated_ability_occurrence: None,
                triggered_ability: Some(ability),
                is_triggered: true,
                is_copy: false,
                chosen_x: trigger_context.source_chosen_x.unwrap_or(0),
                face_index: source_face_index,
                chosen_modes: vec![],
                cast_condition_results: Vec::new(),
                cast_occurrence: None,
                cast_by: None,
                cast_cost_receipts: vec![],
                payment_result: CardResultCohort::default(),
                exiled_cohorts: Default::default(),
                copy_exceptions: Vec::new(),
                chaos_warp_owner_instructions: Default::default(),
                resolution_branch_choices: Default::default(),
                blight_receipts: Vec::new(),
                trigger_context,
                cast_method: SpellCastMethod::Normal,
                returned_attacker_assignment: None,
            });
            if let Some(key) = state_trigger_key {
                self.state
                    .millennium_calendar_state_trigger_stack_keys
                    .insert(virtual_id, key);
            }
            self.state.passes_since_stack_change = 0;
            events.push(rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::StackPushed(rv1::StackPushed {
                    object_id: virtual_id,
                    face_down: false,
                    description: card_name.clone(),
                    targets: vec![],
                    ability_annotation: ability_text.clone(),
                    card_id: String::new(),
                    card_display_name: String::new(),
                    is_prepare_spell: false,
                    is_copy: false,
                    is_triggered: true,
                    copy_source_object_id: 0,
                    chosen_mode_indices: vec![],
                    chosen_mode_labels: vec![],
                    chosen_cast_cost_labels: vec![],
                    source_token_identity: None,
                    primary_presentation: presentation.clone(),
                    chosen_mode_presentations: vec![],
                    chosen_cast_cost_presentations: vec![],
                    prototyped: false,
                    ability_controller_player_id: Some(controller),
                    ability_source: self.public_stack_ability_source(source_id, source_zone_change),
                })),
            });
            events.push(ev_log_ability(
                format!("Triggered: {card_name} — "),
                &ability_text,
                presentation,
                String::new(),
            ));
        }
    }
}

fn millennium_calendar_state_trigger_key(
    source_id: impl Into<Option<ObjectId>>,
    source_zone_change: u64,
    ability: &TriggeredAbilityDef,
    origin: Option<&TriggerAbilityOrigin>,
) -> Option<TriggerUseKey> {
    matches!(
        ability.trigger,
        TriggerCondition::WhenSourceHasAtLeast1000TimeCounters
    )
    .then(|| {
        Some(TriggerUseKey {
            object_id: source_id.into()?,
            zone_change_generation: source_zone_change,
            ability_origin: origin?.clone(),
        })
    })
    .flatten()
}

impl CollectedTrigger {
    /// A "whenever one or more ... enter" trigger, which observes a group of entrants.
    fn is_grouped_entry(&self) -> bool {
        matches!(
            self.ability.trigger,
            TriggerCondition::WheneverPermanentEntersBattlefield {
                cardinality: tricerules_card_model::primitives::ZoneEventCardinality::OneOrMore,
                ..
            }
        )
    }
}

impl TriggerSourceSnapshot {
    /// Prefer the instruction's pre-event source set to an older cost-preflight snapshot.
    fn at_event<'a>(&'a self, sources: &'a [Self]) -> &'a Self {
        sources
            .iter()
            .find(|source| {
                source.object_id == self.object_id
                    && source.zone_change_generation == self.zone_change_generation
            })
            .unwrap_or(self)
    }

    fn event_fact(&self) -> TurnObjectFact {
        TurnObjectFact {
            object_id: self.object_id,
            zone_change_generation: self.zone_change_generation,
            owner: self.owner,
            controller: self.controller,
            is_token: self.is_token,
            types: self.types.clone(),
            supertypes: self.supertypes.clone(),
            all_creature_types: self.all_creature_types,
            colors: self.colors.clone(),
            keywords: self.keywords.clone(),
            power: self.power_toughness.0.map(|p| p.max(0) as u32),
            power_above_base: self.power_above_base,
            counters: self.counters.clone(),
            designations: self.designations.clone(),
        }
    }
}

/// Shared physical/copiable provenance for abilities materialized outside GameEngine methods.
pub(super) fn ability_definition_from(
    state: &GameState,
    registry: &'static CardRegistry,
    source_id: ObjectId,
    face_index: usize,
    ability_path: Vec<tricerules_card_model::AbilityId>,
) -> AbilityDefinitionId {
    let object = &state.objects[&source_id];
    let values = object
        .copiable_values
        .as_ref()
        .or(object.token_origin.as_ref());
    let card_id = values
        .filter(|v| !v.source_card_id.is_empty())
        .map(|v| v.source_card_id.clone())
        .unwrap_or_else(|| object.card_id.clone());
    let face_id = values
        .and_then(|values| {
            values
                .room_faces
                .as_ref()
                .and_then(|faces| faces.get(face_index))
                .or_else(|| values.room_faces.is_none().then_some(&values.face))
        })
        .map(|face| face.face_id.clone())
        .or_else(|| {
            registry
                .get(&card_id)
                .and_then(|card| card.faces.get(face_index))
                .map(|face| face.face_id.clone())
        })
        .expect("validated ability provenance has a stable face id");
    AbilityDefinitionId {
        card_id,
        face_id,
        ability_path,
    }
}

/// The player, permanent and kind that make counter placements in one event set a single event.
fn counters_put_key(event: &GameEvent) -> Option<(PlayerId, ObjectId, u64, CounterKind)> {
    match event {
        GameEvent::CountersPlaced {
            actor,
            object,
            kind,
            ..
        } => Some((
            *actor,
            object.object_id,
            object.zone_change_generation,
            *kind,
        )),
        _ => None,
    }
}

/// Whether two damage events of one simultaneous batch are the same source damaging the same
/// recipient in the same way.
fn same_source_and_recipient(a: &DamageEvent, b: &DamageEvent) -> bool {
    a.recipient == b.recipient
        && a.classification == b.classification
        && a.source.object_id == b.source.object_id
        && a.source.zone_change_generation == b.source.zone_change_generation
        && a.source.controller == b.source.controller
}

#[cfg(test)]
mod tests {
    use super::super::damage::DamageEvent;
    use super::*;

    #[test]
    fn phased_out_permanent_has_no_battlefield_leave_trigger_event() {
        let (mut engine, source) = trigger_limit_source();
        assert!(engine.battlefield_leave_event(source).is_some());

        engine.state.objects.get_mut(&source).unwrap().phase_status =
            Some(crate::state::PhasedOutStatus {
                phase_out_under: 0,
                phase_in_due_after_departed_turn: false,
                phase_in_with: None,
                direct_attachment_snapshot: None,
            });
        engine
            .reindex_battlefield_control(&mut Vec::new())
            .expect("reindex phased source");

        assert!(
            engine.battlefield_leave_event(source).is_none(),
            "an out-of-play permanent cannot observe its eventual battlefield departure"
        );
    }

    #[test]
    fn millennium_calendar_threshold_guard_survives_while_original_resolves() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            514_001,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let calendar =
            issue_168_fixture_object(&mut engine, 0, "the_millennium_calendar", Zone::Battlefield);
        engine
            .state
            .objects
            .get_mut(&calendar)
            .unwrap()
            .set_counter(CounterKind::Time, 1_000);
        engine.state.players[1].life = 2_000;
        engine.check_millennium_calendar_state_triggers();
        let mut events = Vec::new();
        engine.flush_staged_triggers(&mut events);
        assert_eq!(engine.state.stack.len(), 1);

        // Keep the source above threshold through one completed instruction, as a resolving
        // ability may do before its source-bound sacrifice instruction.
        engine
            .state
            .stack
            .last_mut()
            .unwrap()
            .triggered_ability
            .as_mut()
            .unwrap()
            .effect
            .insert(
                0,
                SpellEffectKind::GainLife {
                    amount: Amount::Fixed(1),

                    who: tricerules_card_model::primitives::PlayerRecipient::Controller,
                },
            );
        engine
            .resolve_top_of_stack(&mut events)
            .expect("resolve the threshold ability");

        assert_eq!(engine.state.players[0].life, 21);
        assert_eq!(engine.state.players[1].life, 1_000);
        assert_eq!(engine.state.objects[&calendar].zone, Zone::Graveyard);
        assert!(engine.state.stack.is_empty());
        assert!(engine.state.staged_trigger_groups.is_empty());
        assert!(engine.state.pending_triggers.is_empty());
    }

    #[test]
    fn class_level_transition_collects_the_newly_active_matching_bar_trigger() {
        let class = r#"(
            id: "class_trigger_fixture", name: "Class Trigger Fixture",
            face_id: "class_trigger_fixture", mana_cost: "{U}",
            types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 2,
                level_ability: (ability_id: "level_two", presentation: Fallback,
                    costs: [Mana("{2}{U}")], effect: [SetClassLevel(level: 2)],
                    timing: SorcerySpeed),
                triggered_abilities: [(ability_id: "level_two_trigger",
                    presentation: Fallback,
                    trigger: WhenThisClassBecomesLevel(level: 2), effect: [Draw(count: 2)])],
            ), (
                level: 3,
                level_ability: (ability_id: "level_three", presentation: Fallback,
                    costs: [Mana("{4}{U}")], effect: [SetClassLevel(level: 3)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let registry =
            tricerules_card_model::CardRegistry::from_chunks_and_tokens(&[class], &[]).unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            716_202,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "class_trigger_fixture".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);

        let event = engine
            .change_class_level(source, generation, 2)
            .expect("the level designation changed");
        let triggers = engine.collect_event_triggers(&[event]);
        assert_eq!(triggers.len(), 1);
        assert_eq!(triggers[0].ability.ability_id.as_str(), "level_two_trigger");
        assert_eq!(triggers[0].controller, 0);

        assert!(
            engine.change_class_level(source, generation, 2).is_none(),
            "a level designation that does not change creates no transition event"
        );
        assert!(engine.change_class_level(source, generation, 3).is_some());
        let downshift = engine
            .change_class_level(source, generation, 2)
            .expect("a real 3-to-2 transition is allowed");
        let GameEvent::ClassLevelChanged {
            from_level,
            to_level,
            ..
        } = &downshift
        else {
            panic!("expected a Class level transition event");
        };
        assert_eq!((*from_level, *to_level), (3, 2));
        assert_eq!(engine.collect_event_triggers(&[downshift]).len(), 1);

        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        assert_eq!(engine.state.class_level(source), 1);
        assert!(
            engine.change_class_level(source, generation, 2).is_none(),
            "the previous generation cannot level up a new incarnation"
        );
    }

    #[test]
    fn issue_296_every_draw_matches_each_drawer_in_a_multiplayer_event_batch() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            296_201,
            &[0, 1],
            20,
        )
        .unwrap();
        engine
            .state
            .players
            .push(crate::state::PlayerState::new(2, 20));
        let mut sources = Vec::new();
        for player in [0, 1, 2] {
            let source = if player == 2 {
                let source = engine.state.players[1].hand.remove(0);
                engine.state.players[2].hand.push(source);
                source
            } else {
                engine.state.players[player].hand[0]
            };
            let object = engine.state.objects.get_mut(&source).unwrap();
            object.card_id = "ravenhill_flock".into();
            object.owner = player as i32;
            object.base_controller = player as i32;
            object.controller = player as i32;
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                source,
                Zone::Battlefield,
                None,
            )
            .unwrap();
            sources.push(source);
        }
        let events = [
            GameEvent::CardDrawn {
                drawer: 2,
                ordinal: 1,
            },
            GameEvent::CardDrawn {
                drawer: 0,
                ordinal: 2,
            },
            GameEvent::CardDrawn {
                drawer: 2,
                ordinal: 3,
            },
        ];
        let triggers = engine.collect_event_triggers(&events);
        assert_eq!(triggers.len(), 3);
        assert_eq!(
            triggers
                .iter()
                .map(|trigger| trigger.source_id)
                .collect::<Vec<_>>(),
            [sources[2], sources[0], sources[2]]
        );
        engine.stage_triggers(triggers);
        let staged = &engine.state.staged_trigger_groups.front().unwrap().triggers;
        assert_eq!(
            staged
                .iter()
                .map(|trigger| trigger.controller)
                .collect::<Vec<_>>(),
            [0, 2, 2],
            "a simultaneous group is staged in APNAP order"
        );
    }
    use crate::state::DiscardBatch;
    use tricerules_card_model::{AbilityId, AbilityPresentation, CardFaceId};

    #[test]
    fn issue_208_own_library_search_keeps_searcher_and_owner_distinct() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverPlayerSearchesOwnLibrary {
                player: CastTriggerPlayer::Opponent,
            },
        );
        assert_eq!(
            engine
                .collect_event_triggers(&[GameEvent::LibrarySearched {
                    searcher: 1,
                    library_owner: 1,
                }])
                .len(),
            1
        );
        assert!(engine
            .collect_event_triggers(&[GameEvent::LibrarySearched {
                searcher: 0,
                library_owner: 0,
            }])
            .is_empty());
        assert!(engine
            .collect_event_triggers(&[GameEvent::LibrarySearched {
                searcher: 1,
                library_owner: 0,
            }])
            .is_empty());
    }

    #[test]
    fn issue_208_only_the_entrants_own_etb_trigger_inherits_chosen_x() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverPermanentEntersBattlefield {
                controller: CastTriggerPlayer::AnyPlayer,
                filter: Default::default(),
                creature_filter: None,
                cardinality: tricerules_card_model::primitives::ZoneEventCardinality::EachObject,
            },
        );
        let triggers = engine.collect_event_triggers(&[GameEvent::EntersBattlefield {
            object_id: source,
            chosen_x: 7,
            entry_cause: None,
        }]);
        assert_eq!(triggers.len(), 1);
        assert_eq!(triggers[0].trigger_context.source_chosen_x, None);
    }

    #[test]
    fn issue_185_multiple_lore_counters_create_one_occurrence_per_crossed_numeral() {
        let (mut engine, source) = trigger_limit_source();
        let face = engine
            .registry
            .get("burn,_burn,_tree_and_fern")
            .expect("Burn")
            .primary_face()
            .clone();
        let object = engine.state.objects.get_mut(&source).expect("source");
        object.card_id = "burn,_burn,_tree_and_fern".into();
        object.copiable_values = Some(CopiableValues {
            prototyped: false,
            source_card_id: "burn,_burn,_tree_and_fern".into(),
            source_face_index: 0,
            display_name: "Burn, Burn, Tree and Fern".into(),
            room_faces: None,
            face,
        });

        let event = engine
            .place_counters_with_event(
                source,
                CounterKind::Lore,
                4,
                false,
                super::continuous::CounterPlacementOrigin::Effect,
            )
            .expect("place lore");
        let triggers = engine.collect_event_triggers(&[event]);
        assert_eq!(triggers.len(), 4);
        assert_eq!(
            triggers
                .iter()
                .filter(|trigger| trigger.ability.ability_id.as_str() == "chapter_iii_iv")
                .count(),
            2,
            "the combined III, IV ability triggers once for each crossed numeral"
        );
    }

    fn discard_receipt(player: PlayerId, object_id: ObjectId) -> crate::state::DiscardReceipt {
        crate::state::DiscardReceipt {
            player,
            object_id,
            before_generation: 0,
            after_generation: 1,
            destination: Zone::Graveyard,
            cause: crate::state::DiscardCause::Effect,
            known_card_id: None,
            known_colors: None,
        }
    }

    // Actual Lattice and Waste Not, with synthetic grants only for the admitted color filters.
    fn lattice_discard_fixture(
        with_lattice: bool,
    ) -> (GameEngine, ObjectId, ObjectId, ObjectId, Option<ObjectId>) {
        let (mut engine, watcher) = trigger_limit_source();
        let waste_not = issue_168_fixture_object(&mut engine, 0, "waste_not", Zone::Battlefield);
        let filters = [
            (
                "colorless_fixture",
                ZoneCardFilter {
                    is_colorless: Some(true),
                    ..Default::default()
                },
            ),
            (
                "colored_fixture",
                ZoneCardFilter {
                    is_colorless: Some(false),
                    ..Default::default()
                },
            ),
            (
                "mixed_or_fixture",
                ZoneCardFilter {
                    any_of: Some(vec![
                        ZoneCardFilter {
                            exact_name: Some("Forest".into()),
                            ..Default::default()
                        },
                        ZoneCardFilter {
                            card_type: Some(CardTypeFilter::Creature),
                            is_colorless: Some(true),
                            ..Default::default()
                        },
                    ]),
                    ..Default::default()
                },
            ),
        ];
        for (id, filter) in filters {
            let mut ability = engine
                .registry
                .get("waste_not")
                .unwrap()
                .primary_face()
                .triggered_abilities[0]
                .clone();
            ability.ability_id = AbilityId::new(id).unwrap();
            ability.presentation = AbilityPresentation::Fallback;
            ability.trigger = TriggerCondition::WheneverPlayerDiscardsCard {
                player: CastTriggerPlayer::Opponent,
                filter: Some(filter),
            };
            engine.state.add_triggered_ability_grant(ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(watcher),
                kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
                condition: None,
                duration: EffectDuration::Indefinite,
                timestamp: engine.state.command_index,
            });
        }
        let lattice = with_lattice.then(|| {
            let source =
                issue_168_fixture_object(&mut engine, 0, "mycosynth_lattice", Zone::Battlefield);
            engine.emit_static_abilities_on_enter(source);
            source
        });
        let card = engine.state.players[1].hand[0];
        engine.state.objects.get_mut(&card).unwrap().card_id = "hill_giant".into();
        assert_eq!(
            engine.characteristics(card).unwrap().colors.is_empty(),
            with_lattice
        );
        (engine, watcher, waste_not, card, lattice)
    }

    fn discard_to_fixture_destination(
        engine: &mut GameEngine,
        card: ObjectId,
        destination: Zone,
        revealed: bool,
    ) -> DiscardBatch {
        let (_, _, receipt) = engine
            .commit_discard_to(
                1,
                card,
                crate::state::DiscardCause::Effect,
                destination,
                revealed,
            )
            .expect("commit the selected fixture discard destination");
        assert_eq!(
            receipt.known_card_id.is_some(),
            destination != Zone::Library || revealed
        );
        let batches = engine.fire_discard_batches(vec![(1, vec![receipt])], &mut Vec::new());
        assert_eq!(batches.len(), 1);
        batches.into_iter().next().unwrap()
    }

    fn discard_fixture_trigger_ids(
        engine: &GameEngine,
        batch: &DiscardBatch,
        watcher: ObjectId,
        waste_not: ObjectId,
    ) -> (Vec<String>, Vec<String>) {
        let collected = engine.collect_event_triggers(&[GameEvent::Discarded(batch.clone())]);
        let mut granted = Vec::new();
        let mut printed = Vec::new();
        for trigger in collected {
            if trigger.source_id == watcher {
                granted.push(trigger.ability.ability_id.as_str().to_owned());
            } else if trigger.source_id == waste_not {
                printed.push(trigger.ability.ability_id.as_str().to_owned());
            }
        }
        granted.sort();
        printed.sort();
        (granted, printed)
    }

    #[test]
    fn lattice_discard_color_filters_and_waste_not_use_destination_event_colors() {
        for with_lattice in [false, true] {
            let (mut engine, watcher, waste_not, card, _) = lattice_discard_fixture(with_lattice);
            let batch = discard_to_fixture_destination(&mut engine, card, Zone::Graveyard, false);
            let (granted, printed) =
                discard_fixture_trigger_ids(&engine, &batch, watcher, waste_not);
            let expected = if with_lattice {
                vec!["colorless_fixture", "mixed_or_fixture"]
            } else {
                vec!["colored_fixture"]
            };
            assert_eq!(granted, expected, "Lattice active: {with_lattice}");
            assert_eq!(
                printed,
                ["triggered_01"],
                "Waste Not still sees a creature card"
            );
        }
    }

    #[test]
    fn lattice_discard_color_receipt_does_not_change_after_the_source_changes() {
        for active_at_discard in [false, true] {
            let (mut engine, watcher, waste_not, card, lattice) =
                lattice_discard_fixture(active_at_discard);
            let batch = discard_to_fixture_destination(&mut engine, card, Zone::Graveyard, false);
            if let Some(source) = lattice {
                move_object_to_zone(
                    &mut engine.state,
                    engine.registry,
                    source,
                    Zone::Graveyard,
                    None,
                )
                .unwrap();
            } else {
                let source = issue_168_fixture_object(
                    &mut engine,
                    0,
                    "mycosynth_lattice",
                    Zone::Battlefield,
                );
                engine.emit_static_abilities_on_enter(source);
            }
            assert_eq!(
                engine.characteristics(card).unwrap().colors.is_empty(),
                !active_at_discard
            );
            let (granted, printed) =
                discard_fixture_trigger_ids(&engine, &batch, watcher, waste_not);
            let expected = if active_at_discard {
                vec!["colorless_fixture", "mixed_or_fixture"]
            } else {
                vec!["colored_fixture"]
            };
            assert_eq!(granted, expected, "color is fixed at the discard event");
            assert_eq!(printed, ["triggered_01"]);
        }
    }

    #[test]
    fn lattice_discard_color_filters_preserve_hidden_and_revealed_library_destinations() {
        for revealed in [false, true] {
            let (mut engine, watcher, waste_not, card, _) = lattice_discard_fixture(true);
            // Direct destination fixture for the Library of Leng replacement's two knowledge cases.
            let batch = discard_to_fixture_destination(&mut engine, card, Zone::Library, revealed);
            let (granted, printed) =
                discard_fixture_trigger_ids(&engine, &batch, watcher, waste_not);
            if revealed {
                assert_eq!(granted, ["colorless_fixture", "mixed_or_fixture"]);
                assert_eq!(printed, ["triggered_01"]);
            } else {
                assert!(
                    granted.is_empty(),
                    "CR 701.9c leaves hidden discard characteristics undefined"
                );
                assert!(
                    printed.is_empty(),
                    "Waste Not cannot inspect the hidden discard"
                );
            }
        }
    }

    #[test]
    fn issue_289_per_card_observer_fires_for_each_occurrence_in_one_batch() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverPlayerDiscardsCard {
                player: CastTriggerPlayer::Controller,
                filter: None,
            },
        );
        let triggers = engine.collect_event_triggers(&[GameEvent::Discarded(DiscardBatch {
            player: 0,
            cards: vec![discard_receipt(0, 1), discard_receipt(0, 2)],
        })]);
        assert_eq!(triggers.len(), 2, "one occurrence per discarded card");
        assert!(triggers
            .iter()
            .all(|trigger| trigger.trigger_context.event_count.is_none()));
    }

    #[test]
    fn issue_289_batch_observer_groups_each_players_action_with_its_committed_count() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverPlayerDiscardsOneOrMoreCards {
                player: CastTriggerPlayer::AnyPlayer,
            },
        );
        let triggers = engine.collect_event_triggers(&[
            GameEvent::Discarded(DiscardBatch {
                player: 0,
                cards: vec![discard_receipt(0, 1), discard_receipt(0, 2)],
            }),
            GameEvent::Discarded(DiscardBatch {
                player: 1,
                cards: vec![discard_receipt(1, 3)],
            }),
        ]);
        let counts = triggers
            .iter()
            .map(|trigger| trigger.trigger_context.event_count)
            .collect::<Vec<_>>();
        assert_eq!(
            counts,
            [Some(2), Some(1)],
            "each player's simultaneous discard is one event with its own count"
        );
    }

    #[test]
    fn issue_168_entry_observer_uses_shared_subtype_filter() {
        let data = r#"(id: "entry_probe", name: "Entry Probe", face_id: "entry_probe", types: ["Creature"],
            power: 1, toughness: 1, triggered_abilities: [(
            ability_id: "triggered_01",
            presentation: Fallback,
            trigger: WheneverPermanentEntersBattlefield(controller: Controller,
                filter: (any_subtypes: ["Bird", "Fish"])),
            effect: [GainLife(amount: 1)], )])"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[data], &[]).unwrap();
        let trigger = registry
            .get("entry_probe")
            .unwrap()
            .primary_face()
            .triggered_abilities[0]
            .trigger
            .clone();
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(&mut engine, source, trigger);
        assert!(
            engine
                .collect_event_triggers(&[GameEvent::EntersBattlefield {
                    object_id: source,
                    chosen_x: 0,
                    entry_cause: None,
                }])
                .is_empty(),
            "a Bear is neither a Bird nor a Fish"
        );
    }

    #[test]
    fn issue_168_departure_vocabulary_loads() {
        let data = r#"(id: "departure_probe", name: "Departure Probe", face_id: "departure_probe", types: ["Creature"],
            power: 1, toughness: 1, triggered_abilities: [(
            ability_id: "triggered_01",
            presentation: Fallback,
            trigger: WheneverPermanentLeavesBattlefield(controller: Controller,
                filter: (permanent_type: Some(Creature)), destination: Except([Graveyard])),
            effect: [GainLife(amount: 1)], ), (
            ability_id: "triggered_02",
            presentation: Fallback,
            trigger: WheneverCardsLeaveGraveyard(owner: Controller,
                filter: (permanent_type: Some(Creature)), cardinality: OneOrMore),
            effect: [GainLife(amount: 1)], )])"#;
        CardRegistry::from_chunks_and_tokens(&[data], &[])
            .expect("shared zone observer vocabulary");
    }

    fn test_ability_origin(index: usize) -> TriggerAbilityOrigin {
        TriggerAbilityOrigin::Printed(AbilityDefinitionId {
            card_id: "test_trigger_source".into(),
            face_id: CardFaceId::new("front").unwrap(),
            ability_path: vec![AbilityId::new(format!("triggered_{:02}", index + 1)).unwrap()],
        })
    }

    fn trigger_limit_source() -> (GameEngine, ObjectId) {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            164_001,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        (engine, source)
    }

    #[test]
    fn intervening_if_for_observed_entry_excludes_that_mountain_from_the_other_count() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            164_002,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let mut mountains = Vec::new();
        for _ in 0..5 {
            let object_id = engine.state.players[0].hand[0];
            engine.state.objects.get_mut(&object_id).unwrap().card_id = "mountain".into();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                object_id,
                Zone::Battlefield,
                None,
            )
            .unwrap();
            mountains.push(object_id);
        }
        let observed = *mountains.last().unwrap();
        let generation = engine.state.zone_change_generation[&observed];
        let condition = GameCondition::Quantity {
            count: CountExpression::Cohort {
                cohort: tricerules_card_model::Cohort::BattlefieldExcept {
                    filter: BattlefieldPermanentFilter {
                        any_of: None,
                        controllers: RelativePlayerSet::Controller,
                        exclude_source: false,
                        matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                            kind: tricerules_card_model::primitives::TargetKind::AnyPermanent,
                            permanent_types: vec![
                                tricerules_card_model::primitives::PermanentTypeFilter::Land,
                            ],
                            required_subtypes: vec!["Mountain".into()],
                            ..tricerules_card_model::primitives::ObjectFilter::default()
                        }),
                    },
                    except: tricerules_card_model::CohortExcludedObject::ObservedObject,
                },
                aggregate: CohortAggregate::Count,
            },
            min: Some(5),
            max: None,
        };
        let observing = |object_id: ObjectId, zone_change_generation: u64| TriggerContext {
            observed_object: Some(TriggerObjectRef {
                object_id,
                zone_change_generation,
                controller_at_event: 0,
            }),
            ..Default::default()
        };
        let holds = |engine: &GameEngine, trigger_context: Option<&TriggerContext>| {
            engine.intervening_if_holds_at_generation(
                observed,
                0,
                Some(&condition),
                None,
                trigger_context,
            )
        };

        assert!(
            !holds(&engine, Some(&observing(observed, generation))),
            "four Mountains other than the observed entrant do not meet the five-Mountain threshold"
        );

        let sixth = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&sixth).unwrap().card_id = "mountain".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            sixth,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let sixth_generation = engine.state.zone_change_generation[&sixth];
        assert!(
            holds(&engine, Some(&observing(sixth, sixth_generation))),
            "five other Mountains meet the threshold"
        );
        assert!(
            holds(&engine, Some(&observing(sixth, sixth_generation + 1))),
            "a stale observed generation excludes nothing, so six Mountains still count"
        );
        assert!(
            !holds(&engine, None),
            "a count of other Mountains is undefined without the observed entrant"
        );
    }

    fn add_limited_grant(engine: &mut GameEngine, source: ObjectId, trigger: TriggerCondition) {
        let mut ability = engine
            .registry
            .get("gravedigger")
            .unwrap()
            .primary_face()
            .triggered_abilities[0]
            .clone();
        ability.trigger = trigger;
        ability.triggers_only_once = true;
        engine.state.add_triggered_ability_grant(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
    }

    fn stage_limited_dies_grants(engine: &mut GameEngine, source: ObjectId) {
        let triggers =
            engine.matching_triggered_abilities("grizzly_bears", source, 0, 0, |trigger| {
                *trigger == TriggerCondition::WhenSelfDies
            });
        engine.stage_triggers(triggers);
    }

    #[test]
    fn issue_164_removing_an_earlier_grant_does_not_refresh_a_spent_ability() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WhenSelfEntersBattlefield,
        );
        add_limited_grant(&mut engine, source, TriggerCondition::WhenSelfDies);
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(
            engine
                .state
                .staged_trigger_groups
                .pop_front()
                .unwrap()
                .triggers
                .len(),
            1
        );
        engine.state.continuous_effects.remove(0);
        stage_limited_dies_grants(&mut engine, source);
        assert!(
            engine.state.staged_trigger_groups.is_empty(),
            "the remaining grant already triggered"
        );
    }

    #[test]
    fn issue_164_a_new_identical_grant_does_not_inherit_a_removed_grants_usage() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(&mut engine, source, TriggerCondition::WhenSelfDies);
        stage_limited_dies_grants(&mut engine, source);
        engine.state.staged_trigger_groups.clear();
        engine.state.continuous_effects.clear();
        add_limited_grant(&mut engine, source, TriggerCondition::WhenSelfDies);
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(
            engine.state.staged_trigger_groups.len(),
            1,
            "a new grant has its own allowance"
        );
    }

    fn take_staged_count(engine: &mut GameEngine) -> usize {
        engine
            .state
            .staged_trigger_groups
            .drain(..)
            .map(|group| group.triggers.len())
            .sum()
    }

    #[test]
    fn issue_164_caps_bound_a_batch_and_reset_on_a_new_turn_instance() {
        for cap in [None, Some(1), Some(2)] {
            let (mut engine, source) = trigger_limit_source();
            add_limited_grant(&mut engine, source, TriggerCondition::WhenSelfDies);
            let ContinuousEffectKind::GrantTriggeredAbility(ability) =
                &mut engine.state.continuous_effects[0].kind
            else {
                unreachable!()
            };
            ability.triggers_only_once = false;
            ability.max_triggers_per_turn = cap;
            let mut batch = Vec::new();
            for _ in 0..3 {
                batch.extend(engine.matching_triggered_abilities(
                    "grizzly_bears",
                    source,
                    0,
                    0,
                    |trigger| *trigger == TriggerCondition::WhenSelfDies,
                ));
            }
            engine.stage_triggers(batch);
            assert_eq!(take_staged_count(&mut engine), cap.unwrap_or(3) as usize);
            stage_limited_dies_grants(&mut engine, source);
            assert_eq!(take_staged_count(&mut engine), usize::from(cap.is_none()));

            // Model another turn for the same seat: this tests extra-turn-safe bookkeeping,
            // not extra-turn scheduling (which the engine does not implement yet).
            engine.state.turn_instance += 1;
            stage_limited_dies_grants(&mut engine, source);
            assert_eq!(take_staged_count(&mut engine), 1);
        }
    }

    fn limited_dies_ability(engine: &GameEngine) -> TriggeredAbilityDef {
        let mut ability = engine
            .registry
            .get("gravedigger")
            .unwrap()
            .primary_face()
            .triggered_abilities[0]
            .clone();
        ability.trigger = TriggerCondition::WhenSelfDies;
        ability.max_triggers_per_turn = Some(1);
        ability
    }

    fn install_trigger_face(
        engine: &mut GameEngine,
        source: ObjectId,
        abilities: Vec<TriggeredAbilityDef>,
    ) {
        let mut values = engine.copiable_values_for(source).unwrap();
        values.face.triggered_abilities = abilities;
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = Some(values);
    }

    #[test]
    fn issue_164_both_limits_are_checked_before_either_is_spent() {
        for first_lifetime in [false, true] {
            let (mut engine, source) = trigger_limit_source();
            let mut ability = limited_dies_ability(&engine);
            ability.triggers_only_once = first_lifetime;
            ability.max_triggers_per_turn = (!first_lifetime).then_some(1);
            install_trigger_face(&mut engine, source, vec![ability.clone()]);
            stage_limited_dies_grants(&mut engine, source);
            assert_eq!(take_staged_count(&mut engine), 1);
            ability.triggers_only_once = true;
            ability.max_triggers_per_turn = Some(1);
            install_trigger_face(&mut engine, source, vec![ability]);
            let before = (
                engine.state.triggered_once.clone(),
                engine.state.trigger_uses_this_turn.clone(),
            );
            stage_limited_dies_grants(&mut engine, source);
            assert_eq!(take_staged_count(&mut engine), 0);
            assert_eq!(
                before,
                (
                    engine.state.triggered_once.clone(),
                    engine.state.trigger_uses_this_turn.clone()
                )
            );
            engine.state.turn_instance += 1;
            stage_limited_dies_grants(&mut engine, source);
            assert_eq!(take_staged_count(&mut engine), usize::from(!first_lifetime));
        }
    }

    #[test]
    fn issue_164_printed_slots_control_suppression_and_blink_keep_the_right_identity() {
        let (mut engine, source) = trigger_limit_source();
        let ability = limited_dies_ability(&engine);
        let mut second_ability = ability.clone();
        second_ability.ability_id = AbilityId::new("triggered_02").unwrap();
        install_trigger_face(&mut engine, source, vec![ability, second_ability]);
        let values = engine.state.objects[&source]
            .copiable_values
            .clone()
            .unwrap();
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(
            take_staged_count(&mut engine),
            2,
            "mechanically identical abilities with distinct stable IDs are independent"
        );
        engine.state.objects.get_mut(&source).unwrap().controller = 1;
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index + 1,
        });
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(take_staged_count(&mut engine), 0);
        engine.state.continuous_effects.clear();
        engine.state.face_change_generation.insert(source, 7);
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(
            take_staged_count(&mut engine),
            0,
            "restoration and control/status changes do not refund usage"
        );
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Exile,
            None,
        )
        .unwrap();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = Some(values);
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(
            take_staged_count(&mut engine),
            2,
            "the returned source is a fresh incarnation"
        );
    }

    #[test]
    fn issue_164_static_grants_survive_refresh_and_conditional_suppression() {
        let (mut engine, source) = trigger_limit_source();
        let ability = limited_dies_ability(&engine);
        let mut second_ability = ability.clone();
        second_ability.ability_id = AbilityId::new("triggered_02").unwrap();
        let mut values = engine.copiable_values_for(source).unwrap();
        values.face.static_abilities =
            vec![tricerules_card_model::IdentifiedStaticAbility::fallback(
                "static_01",
                StaticAbilityDef::ConditionalSelfModifier {
                    condition: GameCondition::ActivePlayer {
                        players: RelativePlayerSet::Controller,
                    },
                    remove_creature: false,
                    set_types: None,
                    add_types: tricerules_card_model::primitives::TypeLineAddition::default(),
                    base_power: None,
                    base_toughness: None,
                    delta_power: 0,
                    delta_toughness: 0,
                    keywords: vec![],
                    activated_abilities: vec![],
                    triggered_abilities: vec![ability, second_ability],
                    can_attack_as_though_without_defender: false,
                },
            )
            .unwrap()];
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = Some(values);
        engine.emit_static_abilities_on_enter(source);
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(take_staged_count(&mut engine), 2);
        engine.state.active_player_idx = 1;
        assert!(engine
            .effective_triggered_abilities(source, "grizzly_bears", 0)
            .is_empty());
        engine.state.active_player_idx = 0;
        engine.refresh_source_static_abilities(source);
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(
            take_staged_count(&mut engine),
            0,
            "refresh and the same conditional grant retain provenance"
        );
    }

    #[test]
    fn stack_trigger_program_owner_uses_the_frozen_static_grant_path() {
        let (mut engine, source) = trigger_limit_source();
        let mut ability = limited_dies_ability(&engine);
        ability.effect = vec![SpellEffectKind::GainLife {
            amount: Amount::Fixed(1),

            who: tricerules_card_model::primitives::PlayerRecipient::Controller,
        }];
        ability.targeting = None;
        ability.may = false;
        let mut values = engine.copiable_values_for(source).unwrap();
        values.face.static_abilities =
            vec![tricerules_card_model::IdentifiedStaticAbility::fallback(
                "static_01",
                StaticAbilityDef::ConditionalSelfModifier {
                    condition: GameCondition::ActivePlayer {
                        players: RelativePlayerSet::Controller,
                    },
                    remove_creature: false,
                    set_types: None,
                    add_types: tricerules_card_model::primitives::TypeLineAddition::default(),
                    base_power: None,
                    base_toughness: None,
                    delta_power: 0,
                    delta_toughness: 0,
                    keywords: vec![],
                    activated_abilities: vec![],
                    triggered_abilities: vec![ability],
                    can_attack_as_though_without_defender: false,
                },
            )
            .unwrap()];
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = Some(values);
        engine.emit_static_abilities_on_enter(source);
        stage_limited_dies_grants(&mut engine, source);

        let mut events = Vec::new();
        engine.flush_staged_triggers(&mut events);
        let item = engine.state.stack.last().expect("trigger is on the stack");
        let owner = item
            .ability_program_owner()
            .expect("static-granted trigger has an authored program owner");
        assert_eq!(
            owner,
            tricerules_card_model::ProgramOwnerId::ability(engine.ability_definition(
                source,
                0,
                vec![
                    AbilityId::new("static_01").unwrap(),
                    AbilityId::new("triggered_01").unwrap(),
                ],
            )),
            "the parent static and nested trigger IDs bind the source identity",
        );
        assert!(matches!(
            item.trigger_use_key.as_ref().map(|key| &key.ability_origin),
            Some(TriggerAbilityOrigin::StaticGrant { source_id, .. }) if *source_id == source
        ));
    }

    #[test]
    fn issue_164_room_door_slots_survive_unlocking_an_earlier_door() {
        let (mut engine, source) = trigger_limit_source();
        let ability = limited_dies_ability(&engine);
        let mut values = engine.copiable_values_for(source).unwrap();
        let mut doors = engine
            .registry
            .get("glassworks_shattered_yard")
            .unwrap()
            .faces
            .clone();
        for door in &mut doors {
            door.triggered_abilities = vec![ability.clone()];
            door.static_abilities.clear();
        }
        values.room_faces = Some(doors);
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = Some(values);
        engine.state.room_states.insert(
            source,
            RoomState {
                unlocked: [false, true],
            },
        );
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(take_staged_count(&mut engine), 1);
        engine.state.room_states.get_mut(&source).unwrap().unlocked[0] = true;
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(
            take_staged_count(&mut engine),
            1,
            "only the newly unlocked door has an allowance"
        );
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(take_staged_count(&mut engine), 0);
    }

    #[test]
    fn issue_164_departed_grant_lki_keeps_the_consumed_identity() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(&mut engine, source, TriggerCondition::WhenSelfDies);
        let snapshot = engine.trigger_source_snapshot(source).unwrap();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        assert!(engine.state.continuous_effects.is_empty());
        let event = GameEvent::Dies {
            source: snapshot,
            was_creature: true,
        };
        engine.fire_triggers(std::slice::from_ref(&event), &mut Vec::new());
        assert_eq!(take_staged_count(&mut engine), 1);
        engine.fire_triggers(&[event], &mut Vec::new());
        assert_eq!(
            take_staged_count(&mut engine),
            0,
            "lookback cannot reconstruct a fresh grant"
        );
    }

    #[test]
    fn issue_164_countering_and_repeated_cleanup_do_not_reset_usage() {
        let (mut engine, source) = trigger_limit_source();
        let mut ability = limited_dies_ability(&engine);
        ability.effect = vec![SpellEffectKind::GainLife {
            amount: Amount::Fixed(1),

            who: tricerules_card_model::primitives::PlayerRecipient::Controller,
        }];
        ability.targeting = None;
        ability.may = false;
        install_trigger_face(&mut engine, source, vec![ability]);
        stage_limited_dies_grants(&mut engine, source);
        let mut events = Vec::new();
        engine.flush_staged_triggers(&mut events);
        let trigger = engine.state.stack[0].id;
        let turn = engine.state.turn_instance;
        engine.state.turn_step = TurnStep::Cleanup;
        engine.finish_cleanup_roll_new_turn(Vec::new()).unwrap();
        assert!(engine.state.cleanup_priority_active);
        assert_eq!(engine.state.turn_instance, turn);
        let usage = engine.state.trigger_uses_this_turn.clone();
        super::super::resolution::counter_stack_object_ref(
            &mut engine,
            StackObjectRef {
                object_id: trigger,
                zone_change_generation: None,
            },
            "test counter",
            &mut events,
        )
        .unwrap();
        assert!(engine.state.stack.is_empty());
        assert!(events.iter().any(|e| matches!(&e.ev, Some(rv1::ruled_event::Ev::StackObjectCountered(c)) if c.object_id == trigger)));
        stage_limited_dies_grants(&mut engine, source);
        assert_eq!(take_staged_count(&mut engine), 0);
        assert_eq!(engine.state.trigger_uses_this_turn, usage);
        engine.finish_cleanup_roll_new_turn(Vec::new()).unwrap();
        assert_eq!(engine.state.turn_instance, turn + 1);
        assert!(engine.state.trigger_uses_this_turn.is_empty());
    }

    #[test]
    fn issue_172_thresholds_overshoot_and_relative_players_share_snapshot_matching() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            172012,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.state.players.push(PlayerState::new(2, 20));
        let ability = engine
            .registry
            .get("wandertale_mentor")
            .unwrap()
            .primary_face()
            .triggered_abilities[0]
            .clone();
        let source = TriggerSourceSnapshot {
            source_concealed: false,
            copy_snapshot: None,
            linked_exile_occurrence: None,
            linked_choices: Vec::new(),
            counters: BTreeMap::new(),
            designations: Vec::new(),
            keywords: Vec::new(),
            owner: 0,
            is_token: false,
            supertypes: Vec::new(),
            all_creature_types: false,
            colors: Vec::new(),
            types: vec!["Creature".into()],
            power_toughness: (None, None),
            power_above_base: false,
            event_conditions_checked: false,
            object_id: 100,
            card_id: "wandertale_mentor".into(),
            face_name: "Wandertale Mentor".into(),
            controller: 1,
            face_index: 0,
            zone_change_generation: 3,
            face_change_generation: 0,
            attached_to: None,
            triggered_abilities: [4, 8]
                .into_iter()
                .enumerate()
                .map(|(index, amount)| {
                    let mut ability = ability.clone();
                    ability.trigger = TriggerCondition::WheneverPlayerExpendsMana {
                        player: CastTriggerPlayer::AnyPlayer,
                        amount,
                    };
                    (index, ability, test_ability_origin(index))
                })
                .collect(),
        };
        for (before, after, count) in [
            (0, 3, 0),
            (3, 4, 1),
            (0, 9, 2),
            (4, 8, 1),
            (8, 16, 0),
            (3, 3, 0),
        ] {
            let event = GameEvent::ManaSpentCastingSpell {
                player: 2,
                before,
                after,
            };
            let matches = engine.collect_triggers(&event, std::slice::from_ref(&source));
            assert_eq!(matches.len(), count);
            assert!(matches
                .iter()
                .all(|t| t.source_zone_change == 3 && t.controller == 1));
        }
        for who in [
            CastTriggerPlayer::Controller,
            CastTriggerPlayer::Opponent,
            CastTriggerPlayer::AnyPlayer,
        ] {
            let mut source = source.clone();
            source.triggered_abilities.truncate(1);
            source.triggered_abilities[0].1.trigger = TriggerCondition::WheneverPlayerExpendsMana {
                player: who,
                amount: 4,
            };
            for player in [0, 1, 2] {
                let event = GameEvent::ManaSpentCastingSpell {
                    player,
                    before: 0,
                    after: 4,
                };
                let expected = match who {
                    CastTriggerPlayer::Controller => player == 1,
                    CastTriggerPlayer::Opponent => player != 1,
                    CastTriggerPlayer::AnyPlayer => true,
                };
                assert_eq!(
                    !engine
                        .collect_triggers(&event, std::slice::from_ref(&source))
                        .is_empty(),
                    expected
                );
            }
        }
    }

    #[test]
    fn issue_200_combat_damage_observer_uses_event_time_types_and_relative_players() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            200_010,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.state.players.push(PlayerState::new(2, 20));
        let ability = engine
            .registry
            .get("enduring_curiosity")
            .unwrap()
            .primary_face()
            .triggered_abilities[0]
            .clone();
        let watcher = TriggerSourceSnapshot {
            source_concealed: false,
            copy_snapshot: None,
            linked_exile_occurrence: None,
            linked_choices: Vec::new(),
            counters: BTreeMap::new(),
            designations: Vec::new(),
            keywords: Vec::new(),
            owner: 1,
            is_token: false,
            supertypes: Vec::new(),
            all_creature_types: false,
            colors: Vec::new(),
            types: vec!["Enchantment".into(), "Creature".into()],
            power_toughness: (Some(4), Some(3)),
            power_above_base: false,
            event_conditions_checked: false,
            object_id: 100,
            card_id: "enduring_curiosity".into(),
            face_name: "Enduring Curiosity".into(),
            controller: 1,
            face_index: 0,
            zone_change_generation: 3,
            face_change_generation: 0,
            attached_to: None,
            triggered_abilities: vec![(0, ability.clone(), test_ability_origin(0))],
        };
        let event = |classification, source_controller, damaged_player, types: &[&str]| {
            let mut event = DamageEvent::combat(
                200,
                source_controller,
                "test creature",
                DamageRecipient::Player(damaged_player),
                1,
            );
            event.classification = classification;
            event.source.types = types.iter().map(|value| (*value).into()).collect();
            GameEvent::DamageDealt { event }
        };

        let matching = engine.collect_triggers(
            &event(DamageClassification::Combat, 1, 2, &["Creature"]),
            std::slice::from_ref(&watcher),
        );
        assert_eq!(matching.len(), 1);
        assert_eq!(matching[0].trigger_context.affected_player, Some(2));
        assert_eq!(
            matching[0]
                .trigger_context
                .observed_object
                .expect("damaging creature"),
            TriggerObjectRef {
                object_id: 200,
                zone_change_generation: 0,
                controller_at_event: 1,
            }
        );
        let captured_generation_event = event(DamageClassification::Combat, 1, 2, &["Creature"]);
        let mut captured_generation_event = captured_generation_event;
        let GameEvent::DamageDealt {
            event: damage_event,
        } = &mut captured_generation_event
        else {
            unreachable!("the fixture creates a damage event")
        };
        damage_event.source.zone_change_generation = Some(7);
        engine.state.zone_change_generation.insert(200, 8);
        let captured_generation =
            engine.collect_triggers(&captured_generation_event, std::slice::from_ref(&watcher));
        assert_eq!(
            captured_generation[0]
                .trigger_context
                .observed_object
                .expect("captured damage source"),
            TriggerObjectRef {
                object_id: 200,
                zone_change_generation: 7,
                controller_at_event: 1,
            },
            "trigger context retains the event's source incarnation after a zone change"
        );
        assert!(engine
            .collect_triggers(
                &event(DamageClassification::Combat, 0, 2, &["Creature"]),
                std::slice::from_ref(&watcher),
            )
            .is_empty());
        assert!(engine
            .collect_triggers(
                &event(DamageClassification::Noncombat, 1, 2, &["Creature"]),
                std::slice::from_ref(&watcher),
            )
            .is_empty());
        assert!(engine
            .collect_triggers(
                &event(DamageClassification::Combat, 1, 2, &["Artifact"]),
                std::slice::from_ref(&watcher),
            )
            .is_empty());
        let mut zero_damage =
            DamageEvent::combat(200, 1, "test creature", DamageRecipient::Player(2), 0);
        zero_damage.source.types = vec!["Creature".into()];
        assert!(engine
            .collect_triggers(
                &GameEvent::DamageDealt { event: zero_damage },
                std::slice::from_ref(&watcher),
            )
            .is_empty());

        let mut opponents_only = watcher.clone();
        opponents_only.triggered_abilities[0].1.trigger =
            TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                source_controller: CastTriggerPlayer::AnyPlayer,
                damaged_player: CastTriggerPlayer::Opponent,
                filter: Default::default(),
                cardinality: CombatDamageTriggerCardinality::EachCreature,
            };
        for damaged_player in [0, 1, 2] {
            assert_eq!(
                !engine
                    .collect_triggers(
                        &event(
                            DamageClassification::Combat,
                            0,
                            damaged_player,
                            &["Creature"],
                        ),
                        std::slice::from_ref(&opponents_only),
                    )
                    .is_empty(),
                damaged_player != 1
            );
        }
    }

    /// "Each with power greater than its base power" is asked of each damaging creature before the
    /// grouping by damaged player, about the exact incarnation that dealt the damage.
    #[test]
    fn issue_420_combat_damage_filter_reads_each_creature_before_grouping_by_player() {
        let (mut engine, boosted) = trigger_limit_source();
        let plain = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&plain).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            plain,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        engine
            .state
            .objects
            .get_mut(&boosted)
            .unwrap()
            .set_counter(CounterKind::PlusOnePlusOne, 1);
        add_limited_grant(
            &mut engine,
            plain,
            TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
                source_controller: CastTriggerPlayer::Controller,
                damaged_player: CastTriggerPlayer::AnyPlayer,
                filter: PermanentEventFilter {
                    power_above_base: true,
                    ..Default::default()
                },
                cardinality: CombatDamageTriggerCardinality::OneOrMorePerDamagedPlayer,
            },
        );
        let hit = |object, player| {
            let recipient = DamageRecipient::Player(player);
            let mut event = DamageEvent::combat(object, 0, "source", recipient, 2);
            event.source.types = vec!["Creature".into()];
            event
        };
        let damaged_players = |events: Vec<DamageEvent>| {
            let events: Vec<_> = events
                .into_iter()
                .map(|event| GameEvent::DamageDealt { event })
                .collect();
            engine
                .collect_event_triggers(&events)
                .iter()
                .map(|trigger| trigger.trigger_context.affected_player)
                .collect::<Vec<_>>()
        };
        let both = vec![hit(boosted, 1), hit(plain, 1), hit(plain, 0)];
        assert_eq!(damaged_players(both), [Some(1)]);
        let split = vec![hit(boosted, 1), hit(boosted, 0), hit(boosted, 1)];
        assert_eq!(damaged_players(split), [Some(1), Some(0)]);
        let mut stale = hit(boosted, 1);
        stale.source.zone_change_generation = Some(999);
        assert!(damaged_players(vec![stale]).is_empty());
    }

    /// CR 603.2c: each damaged permanent is its own event, with all the damage dealt to it at once.
    #[test]
    fn issue_420_each_damaged_permanent_is_one_occurrence_with_its_total() {
        let (mut engine, source) = trigger_limit_source();
        let other = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&other).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            other,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverPermanentIsDealtDamage {
                controller: CastTriggerPlayer::Controller,
                filter: PermanentEventFilter {
                    permanent_type: Some(PermanentTypeFilter::Creature),
                    ..Default::default()
                },
            },
        );
        let damage = |object, recipient, amount| GameEvent::DamageDealt {
            event: DamageEvent::combat(object, 1, "source", recipient, amount),
        };
        let triggers = engine.collect_event_triggers(&[
            damage(200, DamageRecipient::Permanent(other), 2),
            damage(200, DamageRecipient::Permanent(source), 1),
            damage(201, DamageRecipient::Permanent(other), 3),
            damage(201, DamageRecipient::Player(0), 4),
            damage(202, DamageRecipient::Permanent(source), 0),
        ]);
        let contexts: Vec<_> = triggers
            .iter()
            .map(|trigger| {
                let context = trigger.trigger_context;
                (
                    context.observed_object.map(|object| object.object_id),
                    context.event_count,
                )
            })
            .collect();
        assert_eq!(contexts, [(Some(other), Some(5)), (Some(source), Some(1))]);
    }

    /// CR 603.2c: one source's simultaneous damage to one player is one event, so a redirected
    /// share adds to the amount. Another source, another player and combat damage stay separate.
    #[test]
    fn issue_403_damage_from_one_source_to_one_player_is_one_occurrence() {
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverSourceDealsDamageToPlayer {
                source_controller: CastTriggerPlayer::Controller,
                damaged_player: CastTriggerPlayer::Opponent,
                damage: tricerules_card_model::primitives::DamageClass::Noncombat,
            },
        );
        let damage = |object, controller, recipient, amount, classification| {
            let mut event = DamageEvent::combat(object, controller, "source", recipient, amount);
            event.classification = classification;
            GameEvent::DamageDealt { event }
        };
        use DamageClassification::{Combat, Noncombat};
        let opponent = DamageRecipient::Player(1);
        let triggers = engine.collect_event_triggers(&[
            damage(200, 0, opponent, 3, Noncombat),
            damage(200, 0, DamageRecipient::Permanent(source), 3, Noncombat),
            damage(200, 0, opponent, 2, Noncombat),
            damage(201, 0, opponent, 1, Noncombat),
            damage(202, 0, opponent, 7, Combat),
            damage(203, 1, opponent, 7, Noncombat),
            damage(204, 0, DamageRecipient::Player(0), 7, Noncombat),
            damage(205, 0, opponent, 0, Noncombat),
        ]);
        let contexts = triggers
            .iter()
            .map(|trigger| {
                let context = trigger.trigger_context;
                (context.affected_player, context.event_count)
            })
            .collect::<Vec<_>>();
        assert_eq!(contexts, [(Some(1), Some(5)), (Some(1), Some(1))]);
    }

    #[test]
    fn old_damage_event_does_not_borrow_a_returned_sources_self_trigger() {
        let (mut engine, source) = trigger_limit_source();
        engine.state.objects.get_mut(&source).unwrap().card_id = "thieving_otter".into();
        let old_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("source leaves");
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(0),
        )
        .expect("same object returns");
        let current_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        assert_ne!(current_generation, old_generation);

        let damage_event = |generation| {
            let mut event =
                DamageEvent::noncombat(source, 0, "Thieving Otter", DamageRecipient::Player(1), 1);
            event.source.zone_change_generation = Some(generation);
            event.source.types = vec!["Creature".into()];
            GameEvent::DamageDealt { event }
        };

        assert!(engine
            .collect_triggers(&damage_event(old_generation), &[])
            .is_empty());
        assert_eq!(
            engine
                .collect_triggers(&damage_event(current_generation), &[])
                .len(),
            1,
            "the returned object's own current damage trigger remains active"
        );
    }

    fn target_condition_match(
        condition: &TriggerCondition,
        targeting_source: TargetingSourceKind,
        targeting_controller: PlayerId,
        source_id: ObjectId,
        source_controller: PlayerId,
        target_id: ObjectId,
        target_controller: PlayerId,
    ) -> Option<Option<PermanentTypeFilter>> {
        let engine = GameEngine::new(
            tricerules_cards::registry::global(),
            96907,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new");
        engine.target_trigger_permanent_filter(
            condition,
            targeting_source,
            targeting_controller,
            source_id,
            source_controller,
            target_id,
            target_controller,
            &[],
        )
    }

    #[test]
    fn target_source_filters_distinguish_casts_copies_and_abilities() {
        let heroic = TriggerCondition::WheneverSelfBecomesTarget {
            source: TargetingSourceFilter::SpellCast,
            source_controller: CastTriggerPlayer::Controller,
            first_time_each_turn: false,
        };
        assert_eq!(
            target_condition_match(&heroic, TargetingSourceKind::SpellCast, 0, 10, 0, 10, 0),
            Some(None)
        );
        assert_eq!(
            target_condition_match(&heroic, TargetingSourceKind::SpellCopy, 0, 10, 0, 10, 0),
            None,
            "a copied spell was not cast"
        );

        let bonecrusher = TriggerCondition::WheneverSelfBecomesTarget {
            source: TargetingSourceFilter::Spell,
            source_controller: CastTriggerPlayer::AnyPlayer,
            first_time_each_turn: false,
        };
        assert_eq!(
            target_condition_match(
                &bonecrusher,
                TargetingSourceKind::SpellCopy,
                1,
                10,
                0,
                10,
                0,
            ),
            Some(None),
            "a copy is still a spell"
        );
        assert_eq!(
            target_condition_match(&bonecrusher, TargetingSourceKind::Ability, 1, 10, 0, 10, 0,),
            None
        );

        let altanak = TriggerCondition::WheneverSelfBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
            first_time_each_turn: false,
        };
        assert_eq!(
            target_condition_match(&altanak, TargetingSourceKind::Ability, 1, 10, 0, 10, 0),
            Some(None)
        );
        assert_eq!(
            target_condition_match(&altanak, TargetingSourceKind::SpellCast, 0, 10, 0, 10, 0),
            None,
            "an effect controlled by Altanak's controller does not qualify"
        );
    }

    #[test]
    fn observer_target_filter_supports_another_creature_you_control() {
        let monk = TriggerCondition::WheneverPermanentBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::AnyPlayer,
            target_controller: CastTriggerPlayer::Controller,
            permanent_type: Some(PermanentTypeFilter::Creature),
            exclude_self: true,
        };
        assert_eq!(
            target_condition_match(&monk, TargetingSourceKind::Ability, 1, 10, 0, 11, 0),
            Some(Some(PermanentTypeFilter::Creature))
        );
        assert_eq!(
            target_condition_match(&monk, TargetingSourceKind::SpellCast, 1, 10, 0, 10, 0),
            None,
            "another excludes the source"
        );
        assert_eq!(
            target_condition_match(&monk, TargetingSourceKind::SpellCast, 1, 10, 0, 12, 1),
            None,
            "an opponent-controlled permanent does not qualify"
        );
    }

    #[test]
    fn spell_target_filter_accepts_opponent_abilities_only_for_controlled_spells() {
        let engine = GameEngine::new(
            tricerules_cards::registry::global(),
            219_007,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new");
        let condition = TriggerCondition::WheneverSpellBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
            target_controller: CastTriggerPlayer::Controller,
            spell_filter: StackSpellFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..Default::default()
            },
        };
        assert!(engine
            .target_trigger_spell_filter(&condition, TargetingSourceKind::Ability, 1, 0, 0)
            .is_some());
        assert!(engine
            .target_trigger_spell_filter(&condition, TargetingSourceKind::SpellCast, 1, 0, 0)
            .is_some());
        assert!(engine
            .target_trigger_spell_filter(&condition, TargetingSourceKind::Ability, 0, 0, 0)
            .is_none());
        assert!(engine
            .target_trigger_spell_filter(&condition, TargetingSourceKind::Ability, 1, 0, 1)
            .is_none());
    }

    fn issue_219_creature_spell_item(
        id: ObjectId,
        controller: PlayerId,
        is_copy: bool,
    ) -> StackItem {
        StackItem {
            phyrexian_symbols_paid_with_life: 0,
            prototyped: false,
            mana_spent_to_cast: Default::default(),
            id,
            controller,
            card_id: "grizzly_bears".into(),
            targets: Vec::new(),
            ability_text: None,
            source_permanent_id: None,
            source_owner: None,
            source_zone_change: 0,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: None,
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: false,
            is_copy,
            face_index: 0,
            cast_method: SpellCastMethod::Normal,
            returned_attacker_assignment: None,
            chosen_x: 0,
            chosen_modes: Vec::new(),
            cast_condition_results: Vec::new(),
            cast_occurrence: None,
            cast_by: None,
            cast_cost_receipts: Vec::new(),
            payment_result: CardResultCohort::default(),
            exiled_cohorts: Default::default(),
            copy_exceptions: Vec::new(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: TriggerContext::default(),
        }
    }

    #[test]
    fn issue_219_spell_target_collection_deduplicates_and_preserves_stack_identity() {
        let decks = Some(vec![
            vec![
                "surrak,_elusive_hunter".into(),
                "grizzly_bears".into(),
                "grizzly_bears".into(),
                "forest".into(),
                "forest".into(),
                "forest".into(),
                "forest".into(),
            ],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            219_009,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("new");
        let surrak = engine
            .state
            .objects
            .values()
            .find(|object| object.card_id == "surrak,_elusive_hunter")
            .expect("Surrak")
            .id;
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            surrak,
            Zone::Battlefield,
            Some(0),
        )
        .expect("put Surrak onto battlefield");
        let mut bears: Vec<_> = engine
            .state
            .objects
            .values()
            .filter(|object| object.card_id == "grizzly_bears")
            .map(|object| object.id)
            .collect();
        bears.sort_unstable();
        for bear in &bears {
            move_object_to_zone(&mut engine.state, engine.registry, *bear, Zone::Stack, None)
                .expect("put Bear spell onto stack");
            engine
                .state
                .stack
                .push(issue_219_creature_spell_item(*bear, 0, false));
        }
        let copy_id = u32::MAX - 1;
        engine
            .state
            .stack
            .push(issue_219_creature_spell_item(copy_id, 0, true));
        let physical_target = |object_id| StackTarget {
            counter_amount: 0,
            object_id,
            required_controller: None,
            group_index: 0,
            damage_amount: 0,
            kind: rv1::TargetRefKind::Stack as i32,
            zone_change_generation: engine.state.zone_change_generation.get(&object_id).copied(),
        };
        let bear_one = physical_target(bears[0]);
        let bear_two = physical_target(bears[1]);
        let copy = StackTarget {
            object_id: copy_id,
            required_controller: None,
            zone_change_generation: None,
            ..bear_one
        };
        let triggers = engine.collect_event_triggers(&[GameEvent::TargetsChosen {
            controller: 1,
            source: TargetingSourceKind::Ability,
            stack_object: StackObjectRef {
                object_id: 999_219,
                zone_change_generation: None,
            },
            targets: vec![bear_one, bear_one, bear_two, copy],
            earlier_targeting: Vec::new(),
        }]);
        assert_eq!(triggers.len(), 3);
        assert_eq!(
            triggers
                .iter()
                .filter_map(|trigger| trigger.trigger_context.observed_stack_object)
                .map(|observed| {
                    (
                        observed.stack_object.object_id,
                        observed.stack_object.zone_change_generation,
                    )
                })
                .collect::<BTreeSet<_>>(),
            [
                (bears[0], bear_one.zone_change_generation),
                (bears[1], bear_two.zone_change_generation),
                (copy_id, None),
            ]
            .into_iter()
            .collect()
        );
        assert!(triggers.iter().all(|trigger| {
            trigger.trigger_context.targeting_stack_object
                == Some(StackObjectRef {
                    object_id: 999_219,
                    zone_change_generation: None,
                })
        }));

        *engine
            .state
            .zone_change_generation
            .entry(bears[0])
            .or_default() += 1;
        assert!(engine
            .collect_event_triggers(&[GameEvent::TargetsChosen {
                controller: 1,
                source: TargetingSourceKind::Ability,
                stack_object: StackObjectRef {
                    object_id: 999_220,
                    zone_change_generation: None,
                },
                targets: vec![bear_one],
                earlier_targeting: Vec::new(),
            }])
            .is_empty());
    }

    #[test]
    fn target_collection_deduplicates_permanent_and_keeps_each_event_identity() {
        let decks = Some(vec![
            vec![
                "bonecrusher_giant_stomp".into(),
                "bonecrusher_giant_stomp".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
                "mountain".into(),
            ],
            vec!["forest".into(); 8],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            94702,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("new engine");
        let mut giants: Vec<ObjectId> = engine
            .state
            .objects
            .values()
            .filter(|object| object.card_id == "bonecrusher_giant_stomp")
            .map(|object| object.id)
            .collect();
        giants.sort_unstable();
        assert_eq!(giants.len(), 2);
        for giant in &giants {
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                *giant,
                Zone::Battlefield,
                Some(0),
            )
            .expect("put Bonecrusher Giant onto battlefield");
        }

        engine.fire_triggers(
            &[GameEvent::TargetsChosen {
                controller: 1,
                source: TargetingSourceKind::SpellCast,
                stack_object: StackObjectRef {
                    object_id: 999_001,
                    zone_change_generation: None,
                },
                targets: vec![giants[0], giants[0], giants[1]]
                    .into_iter()
                    .map(|object_id| StackTarget {
                        counter_amount: 0,
                        object_id,
                        required_controller: None,
                        group_index: 0,
                        damage_amount: 0,
                        kind: rv1::TargetRefKind::Permanent as i32,
                        zone_change_generation: engine
                            .state
                            .zone_change_generation
                            .get(&object_id)
                            .copied(),
                    })
                    .collect(),
                earlier_targeting: Vec::new(),
            }],
            &mut Vec::new(),
        );

        let group = engine
            .state
            .staged_trigger_groups
            .front()
            .expect("one target-trigger group");
        assert_eq!(group.triggers.len(), 2);
        assert!(group
            .triggers
            .iter()
            .all(|trigger| trigger.trigger_context.affected_player == Some(1)));
        assert_eq!(
            group
                .triggers
                .iter()
                .filter_map(|trigger| trigger.trigger_context.observed_object)
                .map(|object| object.object_id)
                .collect::<BTreeSet<_>>(),
            giants.into_iter().collect()
        );
    }

    #[test]
    fn attached_player_attack_trigger_fires_once_for_the_declaration_group() {
        let engine = GameEngine::new(
            tricerules_cards::registry::global(),
            6303,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("engine");
        let source = TriggerSourceSnapshot {
            source_concealed: false,
            copy_snapshot: None,
            linked_exile_occurrence: None,
            linked_choices: Vec::new(),
            counters: BTreeMap::new(),
            designations: Vec::new(),
            keywords: Vec::new(),
            owner: 0,
            is_token: false,
            supertypes: Vec::new(),
            all_creature_types: false,
            colors: Vec::new(),
            types: vec!["Enchantment".into()],
            power_toughness: (None, None),
            power_above_base: false,
            event_conditions_checked: false,
            object_id: 100,
            card_id: "curse_of_disturbance".into(),
            face_name: "Curse of Disturbance".into(),
            controller: 0,
            face_index: 0,
            zone_change_generation: 0,
            face_change_generation: 0,
            attached_to: Some(AttachmentSnapshot::Player(1)),
            triggered_abilities: vec![(
                0,
                TriggeredAbilityDef {
                    ability_id: AbilityId::new("triggered_01").unwrap(),
                    presentation: AbilityPresentation::Fallback,
                    trigger: TriggerCondition::WheneverAttachedPlayerIsAttacked,
                    effect: vec![SpellEffectKind::Draw {
                        who: PlayerRecipient::Controller,
                        count: Amount::Fixed(1),
                    }],
                    program: None,
                    modal: None,
                    targeting: None,
                    may: false,
                    while_condition: None,
                    intervening_if: None,
                    max_triggers_per_turn: None,
                    once_each_turn_action: false,
                    triggers_only_once: false,
                    source_zone: Default::default(),
                },
                test_ability_origin(0),
            )],
        };
        let attacker = |object_id| TriggerObjectRef {
            object_id,
            zone_change_generation: 0,
            controller_at_event: 0,
        };
        let event = GameEvent::AttackersDeclared {
            attacking_player: 0,
            attacks: vec![
                AttackEdgeSnapshot {
                    attacker: attacker(200),
                    defender: CombatDefenderTarget::Player(1),
                    defending_player: 1,
                },
                AttackEdgeSnapshot {
                    attacker: attacker(201),
                    defender: CombatDefenderTarget::Player(1),
                    defending_player: 1,
                },
            ],
        };

        let triggers = engine.collect_triggers(&event, std::slice::from_ref(&source));
        assert_eq!(
            triggers.len(),
            1,
            "the Curse triggers once, not once per attacker"
        );
        assert_eq!(triggers[0].trigger_context.attacking_player, Some(0));
        assert_eq!(triggers[0].trigger_context.defending_player, Some(1));

        let other_defender = GameEvent::AttackersDeclared {
            attacking_player: 0,
            attacks: vec![AttackEdgeSnapshot {
                attacker: attacker(202),
                defender: CombatDefenderTarget::Player(2),
                defending_player: 2,
            }],
        };
        assert!(
            engine
                .collect_triggers(&other_defender, std::slice::from_ref(&source))
                .is_empty(),
            "attacking another participant does not trigger the attached player's Curse"
        );
    }

    #[test]
    fn opponent_attack_group_trigger_fires_once_for_the_complete_declaration() {
        let decks = Some(vec![
            vec!["jace_beleren".into(); 8],
            vec!["forest".into(); 8],
            vec!["island".into(); 8],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            6304,
            &[0, 1, 2],
            20,
            decks,
            true,
        )
        .expect("engine");
        let planeswalker = engine
            .state
            .objects
            .values()
            .find(|object| object.owner == 0 && object.card_id == "jace_beleren")
            .expect("planeswalker card")
            .id;
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            planeswalker,
            Zone::Battlefield,
            Some(0),
        )
        .expect("move the planeswalker onto the battlefield");
        let source = TriggerSourceSnapshot {
            source_concealed: false,
            copy_snapshot: None,
            linked_exile_occurrence: None,
            linked_choices: Vec::new(),
            counters: BTreeMap::new(),
            designations: Vec::new(),
            keywords: Vec::new(),
            owner: 0,
            is_token: false,
            supertypes: Vec::new(),
            all_creature_types: false,
            colors: Vec::new(),
            types: vec!["Artifact".into()],
            power_toughness: (None, None),
            power_above_base: false,
            event_conditions_checked: false,
            object_id: 100,
            card_id: "coveted_jewel".into(),
            face_name: "Coveted Jewel".into(),
            controller: 0,
            face_index: 0,
            zone_change_generation: 0,
            face_change_generation: 0,
            attached_to: None,
            triggered_abilities: vec![(
                0,
                TriggeredAbilityDef {
                    ability_id: AbilityId::new("triggered_01").unwrap(),
                    presentation: AbilityPresentation::Fallback,
                    trigger: TriggerCondition::WheneverOpponentAttackGroup {
                        timing: AttackGroupTriggerTiming::AttackersDeclared,
                        destination: AttackGroupDestination::ControllerOrPlaneswalker,
                    },
                    effect: vec![SpellEffectKind::Draw {
                        who: PlayerRecipient::Controller,
                        count: Amount::Fixed(1),
                    }],
                    program: None,
                    modal: None,
                    targeting: None,
                    may: false,
                    while_condition: None,
                    intervening_if: None,
                    max_triggers_per_turn: None,
                    once_each_turn_action: false,
                    triggers_only_once: false,
                    source_zone: Default::default(),
                },
                test_ability_origin(0),
            )],
        };
        let attacker = |object_id| TriggerObjectRef {
            object_id,
            zone_change_generation: 0,
            controller_at_event: 1,
        };
        let event = GameEvent::AttackersDeclared {
            attacking_player: 1,
            attacks: vec![
                AttackEdgeSnapshot {
                    attacker: attacker(200),
                    defender: CombatDefenderTarget::Permanent(TriggerObjectRef {
                        object_id: planeswalker,
                        zone_change_generation: 0,
                        controller_at_event: 0,
                    }),
                    defending_player: 0,
                },
                AttackEdgeSnapshot {
                    attacker: attacker(202),
                    defender: CombatDefenderTarget::Player(2),
                    defending_player: 2,
                },
            ],
        };

        let triggers = engine.collect_triggers(&event, std::slice::from_ref(&source));
        assert_eq!(triggers.len(), 1, "one attack group creates one trigger");
        assert_eq!(triggers[0].trigger_context.attacking_player, Some(1));
        assert_eq!(triggers[0].trigger_context.defending_player, Some(0));

        let player_event = GameEvent::AttackersDeclared {
            attacking_player: 1,
            attacks: vec![AttackEdgeSnapshot {
                attacker: attacker(203),
                defender: CombatDefenderTarget::Player(0),
                defending_player: 0,
            }],
        };
        assert_eq!(
            engine
                .collect_triggers(&player_event, std::slice::from_ref(&source))
                .len(),
            1,
            "attacking the source controller as a player also qualifies"
        );
    }

    #[test]
    fn opponent_unblocked_attack_group_ignores_blocked_members_and_requires_one_unblocked() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            6305,
            &[0, 1, 2],
            20,
            None,
            true,
        )
        .expect("engine");
        let source = TriggerSourceSnapshot {
            source_concealed: false,
            copy_snapshot: None,
            linked_exile_occurrence: None,
            linked_choices: Vec::new(),
            counters: BTreeMap::new(),
            designations: Vec::new(),
            keywords: Vec::new(),
            owner: 0,
            is_token: false,
            supertypes: Vec::new(),
            all_creature_types: false,
            colors: Vec::new(),
            types: vec!["Artifact".into()],
            power_toughness: (None, None),
            power_above_base: false,
            event_conditions_checked: false,
            object_id: 100,
            card_id: "coveted_jewel".into(),
            face_name: "Coveted Jewel".into(),
            controller: 0,
            face_index: 0,
            zone_change_generation: 0,
            face_change_generation: 0,
            attached_to: None,
            triggered_abilities: vec![(
                0,
                TriggeredAbilityDef {
                    ability_id: AbilityId::new("triggered_01").unwrap(),
                    presentation: AbilityPresentation::Fallback,
                    trigger: TriggerCondition::WheneverOpponentAttackGroup {
                        timing: AttackGroupTriggerTiming::AfterBlockersDeclared,
                        destination: AttackGroupDestination::Controller,
                    },
                    effect: vec![SpellEffectKind::Draw {
                        who: PlayerRecipient::Controller,
                        count: Amount::Fixed(1),
                    }],
                    program: None,
                    modal: None,
                    targeting: None,
                    may: false,
                    while_condition: None,
                    intervening_if: None,
                    max_triggers_per_turn: None,
                    once_each_turn_action: false,
                    triggers_only_once: false,
                    source_zone: Default::default(),
                },
                test_ability_origin(0),
            )],
        };
        let assignment = |object_id| CombatAttackAssignment {
            attacker: TriggerObjectRef {
                object_id,
                zone_change_generation: 0,
                controller_at_event: 1,
            },
            defender: CombatDefenderTarget::Player(0),
            defending_player: 0,
        };
        let mut planeswalker_attack = assignment(203);
        planeswalker_attack.defender = CombatDefenderTarget::Permanent(TriggerObjectRef {
            object_id: 400,
            zone_change_generation: 0,
            controller_at_event: 0,
        });
        engine.state.combat = Some(CombatState {
            attacking: vec![200, 201, 202, 203],
            attack_assignments: [
                (200, assignment(200)),
                (201, assignment(201)),
                (202, assignment(202)),
                (203, planeswalker_attack),
            ]
            .into_iter()
            .collect(),
            blockers: [(201, vec![300])].into_iter().collect(),
            blocking: vec![300],
            attackers_declared: true,
            blockers_declared_by: vec![0],
            blockers_declared: true,
            ..Default::default()
        });
        let event = GameEvent::BlockersDeclared { edges: Vec::new() };

        let triggers = engine.collect_triggers(&event, std::slice::from_ref(&source));
        assert_eq!(
            triggers.len(),
            1,
            "the unblocked attackers form one trigger group"
        );
        assert_eq!(triggers[0].trigger_context.attacking_player, Some(1));
        assert_eq!(triggers[0].trigger_context.defending_player, Some(0));

        let combat = engine.state.combat.as_mut().unwrap();
        combat.record_block(200, 301);
        combat.record_block(202, 302);
        assert!(
            engine
                .collect_triggers(&event, std::slice::from_ref(&source))
                .is_empty(),
            "all player-targeting attackers are blocked, and an unblocked planeswalker attack is ineligible"
        );
    }

    #[test]
    fn simultaneous_etb_sources_observe_each_other() {
        let decks = Some(vec![
            vec![
                "soul_warden".into(),
                "soul_warden".into(),
                "plains".into(),
                "plains".into(),
                "plains".into(),
                "plains".into(),
                "plains".into(),
                "plains".into(),
            ],
            vec!["forest".into(); 8],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            6036,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("new engine");
        let wardens: Vec<ObjectId> = engine
            .state
            .objects
            .values()
            .filter(|object| object.owner == 0 && object.card_id == "soul_warden")
            .map(|object| object.id)
            .collect();
        assert_eq!(wardens.len(), 2);
        for &warden in &wardens {
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                warden,
                Zone::Battlefield,
                Some(0),
            )
            .expect("put Soul Warden onto battlefield");
        }

        engine.fire_triggers(
            &[
                GameEvent::EntersBattlefield {
                    object_id: wardens[0],
                    chosen_x: 0,
                    entry_cause: None,
                },
                GameEvent::EntersBattlefield {
                    object_id: wardens[1],
                    chosen_x: 0,
                    entry_cause: None,
                },
            ],
            &mut Vec::new(),
        );

        let group = engine
            .state
            .staged_trigger_groups
            .front()
            .expect("one simultaneous trigger group");
        assert_eq!(group.triggers.len(), 2);
        assert_eq!(
            group
                .triggers
                .iter()
                .filter_map(|trigger| trigger.source_permanent_id)
                .collect::<BTreeSet<_>>(),
            wardens.into_iter().collect(),
            "each entering Soul Warden observes the other"
        );
    }
    #[test]
    fn mixed_zone_event_uses_post_entry_and_pre_departure_trigger_sources() {
        let (mut engine, departing) = trigger_limit_source();
        engine.state.objects.get_mut(&departing).unwrap().card_id = "soul_warden".into();
        let surviving = issue_168_fixture_object(&mut engine, 0, "soul_warden", Zone::Battlefield);
        let incoming = issue_168_fixture_object(&mut engine, 0, "myr_retriever", Zone::Graveyard);
        add_limited_grant(
            &mut engine,
            departing,
            TriggerCondition::WhenSelfLeavesBattlefield,
        );
        let snapshot = engine.snapshot_zone_event();
        let old_source = engine.trigger_source_snapshot(departing).unwrap();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            departing,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            incoming,
            Zone::Battlefield,
            Some(0),
        )
        .unwrap();
        // An incoming departure observer must not look back and see this same event.
        add_limited_grant(
            &mut engine,
            incoming,
            TriggerCondition::WheneverPermanentLeavesBattlefield {
                controller: CastTriggerPlayer::AnyPlayer,
                filter: Default::default(),
                destination: Default::default(),
                cardinality: Default::default(),
            },
        );
        let triggers = engine.collect_event_triggers(&[
            GameEvent::LeavesBattlefield { source: old_source },
            GameEvent::EntersBattlefield {
                object_id: incoming,
                chosen_x: 0,
                entry_cause: None,
            },
            engine.finish_zone_event(snapshot),
        ]);
        assert_eq!(
            triggers.len(),
            2,
            "only pre-event LTB and post-event ETB observers trigger"
        );
        assert!(triggers.iter().any(|trigger| trigger.source_id == departing
            && trigger.ability.trigger == TriggerCondition::WhenSelfLeavesBattlefield));
        assert!(triggers.iter().any(|trigger| trigger.source_id == surviving
            && matches!(
                trigger.ability.trigger,
                TriggerCondition::WheneverPermanentEntersBattlefield { .. }
            )));
        assert!(!triggers.iter().any(|trigger| trigger.source_id == incoming));
        assert!(
            !triggers.iter().any(|trigger| trigger.source_id == departing
                && matches!(
                    trigger.ability.trigger,
                    TriggerCondition::WheneverPermanentEntersBattlefield { .. }
                ))
        );
    }

    #[test]
    fn issue_168_group_observer_has_no_arbitrary_trigger_object() {
        use tricerules_card_model::primitives::ZoneEventCardinality;
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverCardsLeaveGraveyard {
                owner: CastTriggerPlayer::Controller,
                filter: Default::default(),
                cardinality: ZoneEventCardinality::OneOrMore,
            },
        );
        let cards = engine.state.players[0].hand[..2].to_vec();
        for &card in &cards {
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                card,
                Zone::Graveyard,
                None,
            )
            .unwrap();
        }
        let snapshot = engine.snapshot_zone_event();
        for &card in &cards {
            move_object_to_zone(&mut engine.state, engine.registry, card, Zone::Exile, None)
                .unwrap();
        }
        let GameEvent::ZoneChanges(batch) = engine.finish_zone_event(snapshot) else {
            panic!("zone event")
        };
        let triggers = engine.collect_zone_triggers(&batch);
        assert_eq!(triggers.len(), 1);
        assert!(
            triggers[0].trigger_context.observed_object.is_none(),
            "a one-or-more group does not name one arbitrary member"
        );
    }

    #[test]
    fn issue_168_departure_intervening_condition_uses_pre_event_state() {
        for condition in [
            TriggerCondition::WhenSelfDies,
            TriggerCondition::WhenSelfLeavesBattlefield,
            TriggerCondition::WheneverPermanentLeavesBattlefield {
                controller: CastTriggerPlayer::Controller,
                filter: PermanentEventFilter {
                    source_only: true,
                    ..Default::default()
                },
                destination: Default::default(),
                cardinality: Default::default(),
            },
        ] {
            let (mut engine, source) = trigger_limit_source();
            let mut ability = engine
                .registry
                .get("ajanis_pridemate")
                .unwrap()
                .primary_face()
                .triggered_abilities[0]
                .clone();
            ability.trigger = condition.clone();
            ability.intervening_if = Some(GameCondition::Quantity {
                count: CountExpression::SourceCounterCount {
                    counter: CounterKind::PlusOnePlusOne,
                },
                min: Some(1),
                max: None,
            });
            engine.state.add_triggered_ability_grant(ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(source),
                kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 0,
            });
            engine.state.objects.get_mut(&source).unwrap().add_counters(
                CounterKind::PlusOnePlusOne,
                1,
                0,
            );
            let snapshot = engine.snapshot_zone_event();
            let old_source = engine.trigger_source_snapshot(source).unwrap();
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                source,
                Zone::Graveyard,
                None,
            )
            .unwrap();
            let events = [
                GameEvent::LeavesBattlefield {
                    source: old_source.clone(),
                },
                GameEvent::Dies {
                    source: old_source,
                    was_creature: true,
                },
                engine.finish_zone_event(snapshot),
            ];
            assert_eq!(
                engine.collect_event_triggers(&events).len(),
                1,
                "{condition:?} looks back before counters disappear"
            );
        }
    }

    fn issue_168_fixture_object(
        engine: &mut GameEngine,
        player: usize,
        card: &str,
        zone: Zone,
    ) -> ObjectId {
        let oid = engine.state.players[player].hand[0];
        engine.state.objects.get_mut(&oid).unwrap().card_id = card.into();
        move_object_to_zone(&mut engine.state, engine.registry, oid, zone, None).unwrap();
        oid
    }

    #[test]
    fn issue_168_slagstone_filter_keeps_self_token_exception_and_old_generation() {
        use tricerules_card_model::primitives::{EventZone, EventZoneSet};
        let (mut engine, source) = trigger_limit_source();
        engine.state.objects.get_mut(&source).unwrap().card_id = "bonesplitter".into();
        let copy = engine.copiable_values_for(source).unwrap();
        engine.state.objects.get_mut(&source).unwrap().token_origin = Some(copy.clone());
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverPermanentLeavesBattlefield {
                controller: CastTriggerPlayer::Controller,
                filter: PermanentEventFilter {
                    any_of: Some(vec![
                        PermanentEventFilter {
                            source_only: true,
                            ..Default::default()
                        },
                        PermanentEventFilter {
                            permanent_type: Some(PermanentTypeFilter::Artifact),
                            token: Some(false),
                            exclude_source: true,
                            ..Default::default()
                        },
                    ]),
                    ..Default::default()
                },
                destination: EventZoneSet::OneOf(vec![EventZone::Graveyard, EventZone::Exile]),
                cardinality: Default::default(),
            },
        );
        let artifact = issue_168_fixture_object(&mut engine, 0, "bonesplitter", Zone::Battlefield);
        let token = issue_168_fixture_object(&mut engine, 0, "bonesplitter", Zone::Battlefield);
        engine.state.objects.get_mut(&token).unwrap().token_origin = Some(copy);
        let other = issue_168_fixture_object(&mut engine, 0, "grizzly_bears", Zone::Battlefield);
        let snapshot = engine.snapshot_zone_event();
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        for oid in [source, artifact, token, other] {
            move_object_to_zone(&mut engine.state, engine.registry, oid, Zone::Exile, None)
                .unwrap();
        }
        let GameEvent::ZoneChanges(batch) = engine.finish_zone_event(snapshot) else {
            panic!("zone event")
        };
        // The physical id can change zones again before collection without changing the receipt.
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            artifact,
            Zone::Hand,
            None,
        )
        .unwrap();
        let triggers = engine.collect_zone_triggers(&batch);
        assert_eq!(
            triggers.len(),
            2,
            "Slagstone's token copy sees itself plus the other nontoken artifact"
        );
        assert!(triggers
            .iter()
            .all(|trigger| trigger.source_zone_change == generation));
        assert_eq!(
            triggers
                .iter()
                .map(|trigger| trigger.trigger_context.observed_object.unwrap().object_id)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([source, artifact])
        );
        assert!(batch
            .moves
            .iter()
            .all(|movement| movement.destination == Zone::Exile));
    }

    #[test]
    fn issue_168_mortipede_groups_printed_graveyard_creatures_per_instruction() {
        use tricerules_card_model::primitives::ZoneEventCardinality;
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverCardsLeaveGraveyard {
                owner: CastTriggerPlayer::Controller,
                filter: PermanentEventFilter {
                    permanent_type: Some(PermanentTypeFilter::Creature),
                    ..Default::default()
                },
                cardinality: ZoneEventCardinality::OneOrMore,
            },
        );
        let first = issue_168_fixture_object(&mut engine, 0, "grizzly_bears", Zone::Graveyard);
        let second = issue_168_fixture_object(&mut engine, 0, "hill_giant", Zone::Graveyard);
        let noncreature = issue_168_fixture_object(&mut engine, 0, "bonesplitter", Zone::Graveyard);
        // Copied/animated battlefield characteristics must not turn this artifact card into a
        // creature card in the graveyard (Mortipede and Desecrated Tomb).
        engine
            .state
            .objects
            .get_mut(&noncreature)
            .unwrap()
            .copiable_values = engine.copiable_values_for(source);
        let enemy = issue_168_fixture_object(&mut engine, 1, "grizzly_bears", Zone::Graveyard);
        let mut events = vec![];
        for cohort in [vec![first, noncreature, enemy], vec![second]] {
            let snapshot = engine.snapshot_zone_event();
            for oid in cohort {
                move_object_to_zone(&mut engine.state, engine.registry, oid, Zone::Hand, None)
                    .unwrap();
            }
            events.push(engine.finish_zone_event(snapshot));
        }
        assert_eq!(
            engine.collect_event_triggers(&events).len(),
            2,
            "two sequential instructions remain two groups in one trigger flush"
        );
        let empty = engine.finish_zone_event(engine.snapshot_zone_event());
        assert!(engine.collect_event_triggers(&[empty]).is_empty());
        // Returning only a noncreature or only an opponent's creature must not trigger.
        for oid in [noncreature, enemy] {
            move_object_to_zone(
                &mut engine.state,
                engine.registry,
                oid,
                Zone::Graveyard,
                None,
            )
            .unwrap();
            let snapshot = engine.snapshot_zone_event();
            move_object_to_zone(&mut engine.state, engine.registry, oid, Zone::Library, None)
                .unwrap();
            assert!(engine
                .collect_event_triggers(&[engine.finish_zone_event(snapshot)])
                .is_empty());
        }
    }

    #[test]
    fn issue_168_departure_controller_and_owner_are_distinct_snapshots() {
        use tricerules_card_model::primitives::{EventZone, EventZoneSet};
        let (mut engine, source) = trigger_limit_source();
        add_limited_grant(
            &mut engine,
            source,
            TriggerCondition::WheneverPermanentLeavesBattlefield {
                controller: CastTriggerPlayer::Controller,
                filter: PermanentEventFilter {
                    owner: Some(CastTriggerPlayer::Opponent),
                    ..Default::default()
                },
                destination: EventZoneSet::Except(vec![EventZone::Graveyard]),
                cardinality: Default::default(),
            },
        );
        let stolen = issue_168_fixture_object(&mut engine, 1, "grizzly_bears", Zone::Battlefield);
        engine.state.players[1]
            .battlefield
            .retain(|oid| *oid != stolen);
        engine.state.players[0].battlefield.push(stolen);
        engine
            .state
            .objects
            .get_mut(&stolen)
            .unwrap()
            .base_controller = 0;
        engine.state.objects.get_mut(&stolen).unwrap().controller = 0;
        let snapshot = engine.snapshot_zone_event();
        move_object_to_zone(&mut engine.state, engine.registry, stolen, Zone::Hand, None).unwrap();
        let triggers = engine.collect_event_triggers(&[engine.finish_zone_event(snapshot)]);
        assert_eq!(triggers.len(), 1);
        assert_eq!(
            triggers[0]
                .trigger_context
                .observed_object
                .unwrap()
                .controller_at_event,
            0
        );
        assert_eq!(
            engine.state.objects[&stolen].controller, 1,
            "post-move ownership does not replace event-time control"
        );
    }

    #[test]
    fn issue_168_knightfisher_rejects_token_birds_and_noncontroller_birds() {
        let (mut engine, source) = trigger_limit_source();
        engine.state.objects.get_mut(&source).unwrap().card_id = "knightfisher".into();
        let bird = issue_168_fixture_object(&mut engine, 0, "storm_crow", Zone::Battlefield);
        let enemy = issue_168_fixture_object(&mut engine, 1, "storm_crow", Zone::Battlefield);
        let entry = |object_id| GameEvent::EntersBattlefield {
            object_id,
            chosen_x: 0,
            entry_cause: None,
        };
        assert_eq!(engine.collect_event_triggers(&[entry(bird)]).len(), 1);
        assert!(engine.collect_event_triggers(&[entry(enemy)]).is_empty());
        assert!(engine.collect_event_triggers(&[entry(source)]).is_empty());
        let copy = engine.copiable_values_for(bird).unwrap();
        engine.state.objects.get_mut(&bird).unwrap().token_origin = Some(copy);
        assert!(engine.collect_event_triggers(&[entry(bird)]).is_empty());
    }

    #[test]
    fn issue_168_zone_vocabulary_rejects_empty_conflicting_and_group_object_filters() {
        for trigger in [
            "WheneverPermanentLeavesBattlefield(filter: (source_only: true, exclude_source: true))",
            "WheneverPermanentLeavesBattlefield(filter: (permanent_type: Some(Land), excluded_types: [Land]))",
            "WheneverPermanentLeavesBattlefield(filter: (any_of: Some([])))",
            "WheneverPermanentLeavesBattlefield(filter: (any_subtypes: [\"\"]))",
            "WheneverPermanentLeavesBattlefield(destination: OneOf([]))",
            "WheneverPermanentLeavesBattlefield(destination: Except([]))",
            "WheneverCardsLeaveGraveyard(cardinality: OneOrMore)",
        ] {
            let data = format!(r#"(id: "probe", name: "Probe", face_id: "probe", types: ["Creature"], power: 1, toughness: 1,
                triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: {trigger}, effect: [PumpTarget(power: 1, toughness: 0, subject: TriggerObject)], )])"#);
            assert!(CardRegistry::from_chunks_and_tokens(&[&data], &[]).is_err(), "{trigger}");
        }
    }

    #[test]
    fn chosen_creature_type_is_scoped_to_the_active_linked_copy_occurrence() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            607_205,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&source).unwrap().card_id = "molten_echoes".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let face = engine.effective_face(source).unwrap().into_owned();
        let link_id = face
            .static_abilities
            .iter()
            .find_map(|ability| match &ability.definition {
                StaticAbilityDef::AsEntersChoose { link_id, .. } => Some(link_id.clone()),
                _ => None,
            })
            .expect("Molten Echoes has its linked entry choice");
        let mut key = engine
            .linked_choice_key(source, 0, &face, &link_id)
            .expect("the printed producer has an occurrence key");
        key.source_zone_change = engine.state.zone_change_generation[&source];
        engine.state.linked_choices.push(LinkedChoiceRecord {
            key,
            value: LinkedChoiceValue::CreatureType("Bear".into()),
        });
        // As trigger matching does: bind the printed filter from the event-time snapshot.
        let matches = |engine: &GameEngine,
                       filter: &PermanentEventFilter,
                       fact: &TurnObjectFact,
                       source: &TriggerSourceSnapshot| {
            let printed = TriggerCondition::WheneverPermanentEntersBattlefield {
                controller: CastTriggerPlayer::Controller,
                filter: filter.clone(),
                creature_filter: None,
                cardinality: tricerules_card_model::primitives::ZoneEventCardinality::EachObject,
            };
            let bound = source.bind_linked_choice(&printed, &source.triggered_abilities[0].2);
            let TriggerCondition::WheneverPermanentEntersBattlefield { filter, .. } =
                bound.as_ref()
            else {
                unreachable!()
            };
            engine.event_filter_matches(filter, fact, source)
        };

        let bear = engine.state.players[0].hand[0];
        engine.state.objects.get_mut(&bear).unwrap().card_id = "grizzly_bears".into();
        move_object_to_zone(
            &mut engine.state,
            engine.registry,
            bear,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let fact = engine.event_object_fact(bear).unwrap();
        let matching_filter = match &face.triggered_abilities[0].trigger {
            TriggerCondition::WheneverPermanentEntersBattlefield { filter, .. } => filter,
            _ => panic!("Molten Echoes observes battlefield entry"),
        };

        let native_snapshot = engine.trigger_source_snapshot(source).unwrap();
        assert!(matches(&engine, matching_filter, &fact, &native_snapshot));
        let mut nonmatching = fact.clone();
        nonmatching.types = vec!["Creature".into(), "Elf".into()];
        assert!(!matches(
            &engine,
            matching_filter,
            &nonmatching,
            &native_snapshot
        ));
        let mut token = fact.clone();
        token.is_token = true;
        assert!(!matches(&engine, matching_filter, &token, &native_snapshot));
        let mut changeling = fact.clone();
        changeling.types = vec!["Creature".into()];
        changeling.all_creature_types = true;
        assert!(matches(
            &engine,
            matching_filter,
            &changeling,
            &native_snapshot
        ));

        assert_eq!(
            engine
                .collect_event_triggers(&[GameEvent::EntersBattlefield {
                    object_id: bear,
                    chosen_x: 0,
                    entry_cause: None,
                }])
                .len(),
            1,
            "the controller's Bear entry creates the linked trigger"
        );
        let opponent_bear =
            issue_168_fixture_object(&mut engine, 1, "grizzly_bears", Zone::Battlefield);
        assert!(
            engine
                .collect_event_triggers(&[GameEvent::EntersBattlefield {
                    object_id: opponent_bear,
                    chosen_x: 0,
                    entry_cause: None,
                }])
                .is_empty(),
            "controller: Controller excludes the opponent's Bear"
        );

        let copy_values = engine.copiable_values_for(source).unwrap();
        let object = engine.state.objects.get_mut(&source).unwrap();
        object.copiable_values = Some(copy_values);
        object.copy_revision = object.copy_revision.saturating_add(1);
        object.active_copy_occurrence = Some(object.copy_revision);
        let acquired_snapshot = engine.trigger_source_snapshot(source).unwrap();
        assert!(acquired_snapshot.linked_choices.is_empty());
        assert!(!matches(
            &engine,
            matching_filter,
            &fact,
            &acquired_snapshot
        ));

        let mut elf_alternative = PermanentEventFilter::default();
        elf_alternative.required_subtypes.push("Elf".into());
        let mut nested_or = PermanentEventFilter {
            any_of: Some(vec![matching_filter.clone(), elf_alternative]),
            ..matching_filter.clone()
        };
        nested_or.source_chosen_quality = None;
        let mut elf = fact.clone();
        elf.types = vec!["Creature".into(), "Elf".into()];
        assert!(matches(&engine, &nested_or, &elf, &acquired_snapshot));

        let object = engine.state.objects.get_mut(&source).unwrap();
        object.copiable_values = None;
        object.active_copy_occurrence = None;
        let restored_snapshot = engine.trigger_source_snapshot(source).unwrap();
        assert!(matches(&engine, matching_filter, &fact, &restored_snapshot));
    }

    const JACE_OBSERVER_RUNTIME_FIXTURE: &str = r#"(
        id: "jace_observer_runtime_fixture",
        name: "Jace Observer Runtime Fixture",
        face_id: "jace_observer_runtime_fixture",
        supertypes: ["Legendary"],
        types: ["Planeswalker"],
        loyalty: 3,
        activated_abilities: [(
            ability_id: "activated_01",
            presentation: Fallback,
            costs: [Loyalty(1)],
            effect: [CreateRepeatingDelayedTrigger(
                ability: (
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    trigger: WheneverCreatureDealsCombatDamageToPlayer(
                        source_controller: Controller,
                        damaged_player: AnyPlayer,
                        cardinality: OneOrMorePerDamagedPlayer,
                    ),
                    effect: [
                        Draw(count: 1),
                        Discard(who: Controller, quantity: Exact(1)),
                    ],
                ),
            )],
        )],
    )"#;

    const JACE_OBSERVER_NO_COST_RUNTIME_FIXTURE: &str = r#"(
        id: "jace_observer_runtime_fixture_no_cost",
        name: "Jace Observer Runtime Fixture No Cost",
        face_id: "jace_observer_runtime_fixture_no_cost",
        supertypes: ["Legendary"],
        types: ["Planeswalker"],
        loyalty: 3,
        activated_abilities: [(
            ability_id: "activated_01",
            presentation: Fallback,
            costs: [],
            effect: [CreateRepeatingDelayedTrigger(
                ability: (
                    ability_id: "triggered_01",
                    presentation: Fallback,
                    trigger: WheneverCreatureDealsCombatDamageToPlayer(
                        source_controller: Controller,
                        damaged_player: AnyPlayer,
                        cardinality: OneOrMorePerDamagedPlayer,
                    ),
                    effect: [
                        Draw(count: 1),
                        Discard(who: Controller, quantity: Exact(1)),
                    ],
                ),
            )],
        )],
    )"#;

    const OBSERVER_TEST_CREATURE: &str = r#"(
        id: "observer_test_creature",
        name: "Observer Test Creature",
        face_id: "observer_test_creature",
        types: ["Creature"],
        power: Some(1),
        toughness: Some(1),
    )"#;

    #[test]
    fn jace_combat_observer_activation_reaches_runtime() {
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                JACE_OBSERVER_RUNTIME_FIXTURE,
                include_str!("../../../tricerules-cards/data/mountain.ron"),
            ],
            &[],
        )
        .unwrap();
        let decks = (0..3)
            .map(|_| EngineDeck {
                mainboard: vec!["mountain".into(); 40],
                commanders: Vec::new(),
            })
            .collect();
        let mut engine = GameEngine::new_with_registry(
            200_908,
            &[17, 29, 43],
            20,
            Some(decks),
            true,
            Box::leak(Box::new(registry)),
        )
        .unwrap();
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        engine
            .apply_dev_command(
                17,
                &rv1::DevCommand {
                    target_player_id: 17,
                    dev: Some(rv1::dev_command::Dev::PutCardInZone(
                        rv1::DevPutCardInZone {
                            card_name: "Jace Observer Runtime Fixture".into(),
                            zone: rv1::DevZone::Battlefield as i32,
                            ready: true,
                        },
                    )),
                },
            )
            .unwrap();
        let jace = engine.state.next_object_id - 1;
        engine.reconcile_activated_ability_slots();
        let source_ref = engine.payment_object_ref(jace);
        let command = RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::ActivateAbility(
                rv1::ActivateAbility {
                    source_object_id: jace,
                    ability_index: 0,
                    expected_zone_change_generation: source_ref.zone_change_generation,
                    ..Default::default()
                },
            )),
        };
        engine.apply_scenario_command(17, &command).unwrap();
        let mut events = Vec::new();
        engine.resolve_top_of_stack(&mut events).unwrap();

        assert_eq!(engine.state.active_event_observers.len(), 1);
        let observer = &engine.state.active_event_observers[0];
        assert_eq!(observer.watched, None);
        assert_eq!(
            observer.matcher,
            EventObserverMatcher::CreatureCombatDamageToPlayerThisTurn {
                controller: 17,
                created_turn_instance: engine.state.turn_instance,
                damaged_player: None,
                cardinality: CombatDamageTriggerCardinality::OneOrMorePerDamagedPlayer,
            }
        );
        let EventObserverPayload::StageDelayedTrigger(payload) = &observer.payload else {
            panic!("Jace's +1 installs a delayed trigger observer");
        };
        assert_eq!(payload.controller, 17);
        assert_eq!(payload.source.object_id, jace);
        assert_eq!(
            payload.source.zone_change_generation,
            engine.state.zone_change_generation[&jace]
        );
        assert_eq!(payload.source.controller_at_event, 17);
        assert_eq!(payload.affected_player, None);
        assert_eq!(payload.memory_jar_cohort, None);
        assert_eq!(payload.program_definition, None);
        assert!(payload.presentation.is_some());
    }

    fn place_observer_test_card(
        engine: &mut GameEngine,
        player: PlayerId,
        card_name: &str,
    ) -> ObjectId {
        engine
            .apply_dev_command(
                player,
                &rv1::DevCommand {
                    target_player_id: player,
                    dev: Some(rv1::dev_command::Dev::PutCardInZone(
                        rv1::DevPutCardInZone {
                            card_name: card_name.into(),
                            zone: rv1::DevZone::Battlefield as i32,
                            ready: true,
                        },
                    )),
                },
            )
            .unwrap();
        engine.state.next_object_id - 1
    }

    fn move_prepared_object_from_battlefield(
        engine: &mut GameEngine,
        object_id: ObjectId,
        new_controller: PlayerId,
    ) {
        let generation = engine.state.zone_change_generation[&object_id];
        if let Some(object) = engine.state.objects.get_mut(&object_id) {
            object.controller = new_controller;
            object.zone = Zone::Graveyard;
        }
        for player in &mut engine.state.players {
            player.battlefield.retain(|id| *id != object_id);
        }
        engine
            .state
            .zone_change_generation
            .insert(object_id, generation + 1);
    }

    fn observer_fixture_with_creatures_and_host(
        host_definition: &str,
        host_card_name: &str,
        game_id: u64,
    ) -> (GameEngine, ObjectId, [ObjectId; 2]) {
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                host_definition,
                OBSERVER_TEST_CREATURE,
                include_str!("../../../tricerules-cards/data/abundance.ron"),
                include_str!("../../../tricerules-cards/data/mountain.ron"),
            ],
            &[],
        )
        .unwrap();
        let decks = (0..3)
            .map(|_| EngineDeck {
                mainboard: vec!["mountain".into(); 40],
                commanders: Vec::new(),
            })
            .collect();
        let mut engine = GameEngine::new_with_registry(
            game_id,
            &[17, 29, 43],
            20,
            Some(decks),
            true,
            Box::leak(Box::new(registry)),
        )
        .unwrap();
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        let jace = place_observer_test_card(&mut engine, 17, host_card_name);
        let creatures = [
            place_observer_test_card(&mut engine, 17, "Observer Test Creature"),
            place_observer_test_card(&mut engine, 17, "Observer Test Creature"),
        ];
        engine.reconcile_activated_ability_slots();
        let source_ref = engine.payment_object_ref(jace);
        let command = RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::ActivateAbility(
                rv1::ActivateAbility {
                    source_object_id: jace,
                    ability_index: 0,
                    expected_zone_change_generation: source_ref.zone_change_generation,
                    ..Default::default()
                },
            )),
        };
        engine.apply_scenario_command(17, &command).unwrap();
        let mut events = Vec::new();
        engine.resolve_top_of_stack(&mut events).unwrap();
        (engine, jace, creatures)
    }

    fn jace_observer_fixture_with_creatures() -> (GameEngine, ObjectId, [ObjectId; 2]) {
        observer_fixture_with_creatures_and_host(
            JACE_OBSERVER_RUNTIME_FIXTURE,
            "Jace Observer Runtime Fixture",
            200_909,
        )
    }

    fn activate_observer_fixture_ability(
        engine: &mut GameEngine,
        controller: PlayerId,
        source: ObjectId,
    ) {
        let source_ref = engine.payment_object_ref(source);
        let command = RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::ActivateAbility(
                rv1::ActivateAbility {
                    source_object_id: source,
                    ability_index: 0,
                    expected_zone_change_generation: source_ref.zone_change_generation,
                    ..Default::default()
                },
            )),
        };
        engine.apply_scenario_command(controller, &command).unwrap();
        let mut events = Vec::new();
        engine.resolve_top_of_stack(&mut events).unwrap();
    }

    fn jace_observer_fixture_with_foreign_owned_source() -> (GameEngine, ObjectId, ObjectId) {
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                JACE_OBSERVER_RUNTIME_FIXTURE,
                OBSERVER_TEST_CREATURE,
                include_str!("../../../tricerules-cards/data/mountain.ron"),
            ],
            &[],
        )
        .unwrap();
        let decks = (0..3)
            .map(|_| EngineDeck {
                mainboard: vec!["mountain".into(); 40],
                commanders: Vec::new(),
            })
            .collect();
        let mut engine = GameEngine::new_with_registry(
            200_911,
            &[17, 29, 43],
            20,
            Some(decks),
            true,
            Box::leak(Box::new(registry)),
        )
        .unwrap();
        engine.state.turn_step = TurnStep::Main1;
        engine.state.priority_idx = 0;
        let jace = place_observer_test_card(&mut engine, 43, "Jace Observer Runtime Fixture");
        engine.state.players[2]
            .battlefield
            .retain(|object_id| *object_id != jace);
        engine.state.players[0].battlefield.push(jace);
        let source = engine.state.objects.get_mut(&jace).unwrap();
        source.base_controller = 17;
        source.controller = 17;
        let creature = place_observer_test_card(&mut engine, 17, "Observer Test Creature");
        engine.reconcile_activated_ability_slots();

        let source_ref = engine.payment_object_ref(jace);
        let command = RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::ActivateAbility(
                rv1::ActivateAbility {
                    source_object_id: jace,
                    ability_index: 0,
                    expected_zone_change_generation: source_ref.zone_change_generation,
                    ..Default::default()
                },
            )),
        };
        engine.apply_scenario_command(17, &command).unwrap();
        let mut events = Vec::new();
        engine.resolve_top_of_stack(&mut events).unwrap();
        assert_eq!(engine.state.objects[&jace].owner, 43);
        assert_eq!(engine.state.objects[&jace].controller, 17);
        (engine, jace, creature)
    }

    fn prepared_combat_damage_event(
        engine: &GameEngine,
        source: ObjectId,
        damaged_player: PlayerId,
    ) -> GameEvent {
        let generation = engine.state.zone_change_generation[&source];
        let mut event = DamageEvent::combat(
            source,
            17,
            "Observer Test Creature",
            DamageRecipient::Player(damaged_player),
            1,
        );
        engine.capture_combat_damage_source(&mut event);
        assert_eq!(event.source.zone_change_generation, Some(generation));
        GameEvent::DamageDealt { event }
    }

    fn place_observer_test_card_in_hand(
        engine: &mut GameEngine,
        player: PlayerId,
        card_name: &str,
    ) -> ObjectId {
        engine
            .apply_dev_command(
                player,
                &rv1::DevCommand {
                    target_player_id: player,
                    dev: Some(rv1::dev_command::Dev::PutCardInZone(
                        rv1::DevPutCardInZone {
                            card_name: card_name.into(),
                            zone: rv1::DevZone::Hand as i32,
                            ready: false,
                        },
                    )),
                },
            )
            .unwrap();
        engine.state.next_object_id - 1
    }

    fn resolve_test_combat_damage_to_players(
        engine: &mut GameEngine,
        attacks: &[(ObjectId, PlayerId)],
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        use crate::state::{CombatAttackAssignment, CombatDefenderTarget, CombatState};

        let attacking = attacks.iter().map(|(attacker, _)| *attacker).collect();
        let attack_assignments = attacks
            .iter()
            .map(|&(attacker, defending_player)| {
                let zone_change_generation = engine
                    .state
                    .zone_change_generation
                    .get(&attacker)
                    .copied()
                    .unwrap_or(0);
                (
                    attacker,
                    CombatAttackAssignment {
                        attacker: TriggerObjectRef {
                            object_id: attacker,
                            zone_change_generation,
                            controller_at_event: engine.controller_of(attacker).unwrap(),
                        },
                        defender: CombatDefenderTarget::Player(defending_player),
                        defending_player,
                    },
                )
            })
            .collect();
        let combat = CombatState {
            attacking,
            attack_assignments,
            attackers_declared: true,
            blockers_declared_by: attacks.iter().map(|(_, defender)| *defender).collect(),
            blockers_declared: true,
            ..Default::default()
        };
        engine.state.turn_step = TurnStep::CombatDamage;
        engine.state.combat = Some(combat.clone());
        engine
            .resolve_combat_damage(&combat, super::super::combat::DamagePass::Normal, events)
            .unwrap();
    }

    #[test]
    fn repeating_jace_observer_groups_players_and_survives_source_loss_until_cleanup() {
        let (mut engine, jace, creatures) = jace_observer_fixture_with_creatures();
        let first_slice = vec![
            prepared_combat_damage_event(&engine, creatures[0], 29),
            prepared_combat_damage_event(&engine, creatures[1], 29),
        ];
        for creature in creatures {
            move_prepared_object_from_battlefield(&mut engine, creature, 29);
        }
        let mut events = Vec::new();
        let first = engine.fire_triggers_collecting(&first_slice, &mut events);
        assert_eq!(first.len(), 1, "two creatures hit one player in one slice");
        assert_eq!(engine.state.active_event_observers.len(), 1);

        let jace_generation = engine.state.zone_change_generation[&jace];
        let owner_index = engine.state.player_idx(17).unwrap();
        engine.state.players[owner_index]
            .battlefield
            .retain(|object_id| *object_id != jace);
        engine.state.objects.remove(&jace);
        engine
            .state
            .zone_change_generation
            .insert(jace, jace_generation + 1);

        let later_creatures = [
            place_observer_test_card(&mut engine, 17, "Observer Test Creature"),
            place_observer_test_card(&mut engine, 17, "Observer Test Creature"),
        ];
        let later_slice = vec![
            prepared_combat_damage_event(&engine, later_creatures[0], 29),
            prepared_combat_damage_event(&engine, later_creatures[1], 43),
        ];
        for creature in later_creatures {
            move_prepared_object_from_battlefield(&mut engine, creature, 29);
        }
        let later = engine.fire_triggers_collecting(&later_slice, &mut events);
        assert_eq!(
            later.len(),
            2,
            "a later slice repeats for each damaged player"
        );
        assert_eq!(engine.state.active_event_observers.len(), 1);

        engine.state.turn_step = TurnStep::Cleanup;
        engine.finish_cleanup_roll_new_turn(Vec::new()).unwrap();
        assert!(engine.state.active_event_observers.is_empty());
    }

    #[test]
    fn identical_observers_from_the_same_source_and_child_id_remain_independent() {
        let (mut engine, jace, creatures) = observer_fixture_with_creatures_and_host(
            JACE_OBSERVER_NO_COST_RUNTIME_FIXTURE,
            "Jace Observer Runtime Fixture No Cost",
            200_912,
        );
        activate_observer_fixture_ability(&mut engine, 17, jace);
        assert_eq!(engine.state.active_event_observers.len(), 2);
        let damage_slice = vec![
            prepared_combat_damage_event(&engine, creatures[0], 29),
            prepared_combat_damage_event(&engine, creatures[1], 29),
        ];
        let mut events = Vec::new();
        let triggers = engine.fire_triggers_collecting(&damage_slice, &mut events);

        assert_eq!(triggers.len(), 2);
        assert!(triggers.iter().all(|trigger| trigger.source_id == jace));
        assert_eq!(
            triggers[0].ability.ability_id,
            triggers[1].ability.ability_id
        );
    }

    #[test]
    fn repeating_combat_observer_rejects_nonqualifying_damage_snapshots() {
        let (mut engine, _, creatures) = jace_observer_fixture_with_creatures();
        let qualifying = prepared_combat_damage_event(&engine, creatures[0], 29);

        let mut noncreature = qualifying.clone();
        if let GameEvent::DamageDealt { event } = &mut noncreature {
            event.source.types = vec!["Artifact".into()];
        }
        let mut wrong_controller = qualifying.clone();
        if let GameEvent::DamageDealt { event } = &mut wrong_controller {
            event.source.controller = 29;
        }
        let mut noncombat = qualifying.clone();
        if let GameEvent::DamageDealt { event } = &mut noncombat {
            event.classification = DamageClassification::Noncombat;
        }
        let mut zero_damage = qualifying.clone();
        if let GameEvent::DamageDealt { event } = &mut zero_damage {
            event.amount = 0;
        }
        let mut damage_to_permanent = qualifying.clone();
        if let GameEvent::DamageDealt { event } = &mut damage_to_permanent {
            event.recipient = DamageRecipient::Permanent(creatures[1]);
        }
        let invalid_slices = [
            ("noncreature source", noncreature),
            ("wrong event-time controller", wrong_controller),
            ("noncombat damage", noncombat),
            ("zero or fully prevented damage", zero_damage),
            ("damage to a permanent", damage_to_permanent),
        ];

        let mut ruled_events = Vec::new();
        for (description, slice) in invalid_slices {
            let triggers = engine.fire_triggers_collecting(&[slice], &mut ruled_events);
            assert!(
                triggers.is_empty(),
                "{description} cannot trigger the observer"
            );
            assert_eq!(
                engine.state.active_event_observers.len(),
                1,
                "{description} leaves the turn-limited observer waiting"
            );
        }

        let qualifying_triggers = engine.fire_triggers_collecting(&[qualifying], &mut ruled_events);
        assert_eq!(qualifying_triggers.len(), 1);
        assert_eq!(engine.state.active_event_observers.len(), 1);
    }

    #[test]
    fn owner_concede_removes_source_but_keeps_controller_observer_alive() {
        let (mut engine, jace, attacker) = jace_observer_fixture_with_foreign_owned_source();
        assert_eq!(engine.state.active_event_observers.len(), 1);

        engine
            .apply_scenario_command(
                43,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();

        assert!(engine.state.players[engine.state.player_idx(43).unwrap()].has_lost);
        assert!(
            !engine.state.objects.contains_key(&jace),
            "a departed owner loses the physical planeswalker even while another player controls it"
        );
        assert_eq!(engine.state.active_event_observers.len(), 1);
        let EventObserverPayload::StageDelayedTrigger(payload) =
            &engine.state.active_event_observers[0].payload
        else {
            panic!("Jace's observer remains a delayed trigger");
        };
        assert_eq!(payload.controller, 17);

        let damage = prepared_combat_damage_event(&engine, attacker, 29);
        let mut ruled_events = Vec::new();
        let triggers = engine.fire_triggers_collecting(&[damage], &mut ruled_events);
        assert_eq!(triggers.len(), 1);
        assert_eq!(triggers[0].controller, 17);
    }

    #[test]
    fn controller_concede_before_event_matching_does_not_stage_delayed_trigger() {
        let (mut engine, _, creatures) = jace_observer_fixture_with_creatures();
        let damage = prepared_combat_damage_event(&engine, creatures[0], 29);

        engine
            .apply_scenario_command(
                17,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .expect("the delayed-trigger controller can concede through the command path");

        assert!(engine.state.players[engine.state.player_idx(17).unwrap()].has_lost);
        assert!(engine
            .state
            .active_event_observers
            .iter()
            .all(|observer| !matches!(
                observer.payload,
                EventObserverPayload::StageDelayedTrigger(ref payload) if payload.controller == 17
            )));
        let mut ruled_events = Vec::new();
        let triggers = engine.fire_triggers_collecting(&[damage], &mut ruled_events);
        assert!(
            triggers.is_empty(),
            "an eliminated controller cannot receive a delayed trigger"
        );
        assert!(engine.state.staged_trigger_groups.is_empty());
        assert!(engine.state.pending_triggers.is_empty());
    }

    #[test]
    fn source_gone_delayed_draw_then_discard_resolves_through_private_choice() {
        let (mut engine, jace, creatures) = jace_observer_fixture_with_creatures();
        let original_jace_generation = engine.state.zone_change_generation[&jace];
        engine
            .apply_dev_command(
                17,
                &rv1::DevCommand {
                    target_player_id: 17,
                    dev: Some(rv1::dev_command::Dev::MoveCard(rv1::DevMoveCard {
                        card_name: "Jace Observer Runtime Fixture".into(),
                        zone: rv1::DevZone::Graveyard as i32,
                        ..Default::default()
                    })),
                },
            )
            .unwrap();
        assert_eq!(engine.state.objects[&jace].zone, Zone::Graveyard);
        assert_eq!(
            engine.state.zone_change_generation[&jace],
            original_jace_generation + 1
        );
        let starting_hand_card = place_observer_test_card_in_hand(&mut engine, 17, "Mountain");
        let hand_before = engine.state.players[0].hand.len();
        let drawn_card = engine.state.players[0].library[0];
        let library_before = engine.state.players[0].library.len();
        let cards_drawn_before = engine.state.turn_history.current.player(17).cards_drawn;

        let mut events = Vec::new();
        resolve_test_combat_damage_to_players(&mut engine, &[(creatures[0], 29)], &mut events);
        engine.flush_staged_triggers(&mut events);
        assert_eq!(engine.state.stack.len(), 1);
        assert!(engine.state.stack[0].is_triggered);
        assert_eq!(engine.state.stack[0].source_permanent_id, Some(jace));
        engine.resolve_top_of_stack(&mut events).unwrap();
        engine.publish_resolution_prompt_ids(&mut events).unwrap();

        let pending = engine
            .state
            .pending_resolution
            .as_ref()
            .unwrap_or_else(|| {
                panic!(
                    "the delayed trigger should park privately: priority={}, stack={:?}, trigger-order={}, staged={}, hand={}, cards-drawn={}",
                    engine.state.priority_player_id(),
                    engine.state.stack.iter().map(|item| (item.id, item.is_triggered, item.source_permanent_id, item.controller)).collect::<Vec<_>>(),
                    engine.state.pending_trigger_order.is_some(),
                    engine.state.staged_trigger_groups.len(),
                    engine.state.players[0].hand.len(),
                    engine.state.turn_history.current.player(17).cards_drawn,
                )
            });
        assert_eq!(pending.deciding_player, 17);
        assert_eq!(pending.presentation.choice_kind, rv1::ChoiceKind::HandCards);
        assert_eq!(engine.state.players[0].library.len(), library_before - 1);
        assert_eq!(
            engine.state.turn_history.current.player(17).cards_drawn,
            cards_drawn_before + 1
        );
        assert!(engine.state.players[0].hand.contains(&drawn_card));
        assert_eq!(engine.state.players[0].hand.len(), hand_before + 1);
        let prompt = events
            .iter()
            .find_map(|event| match event.ev.as_ref() {
                Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice))
                    if choice.deciding_player_id == 17 =>
                {
                    Some(choice)
                }
                _ => None,
            })
            .expect("publish the discard prompt to the delayed ability's controller");
        assert_eq!(prompt.choice_kind, rv1::ChoiceKind::HandCards as i32);
        assert!(prompt.candidate_object_ids.len() > 1);
        assert!(prompt.candidate_object_ids.contains(&starting_hand_card));
        assert!(prompt.candidate_object_ids.contains(&drawn_card));

        engine
            .apply_scenario_command(
                17,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            chosen_object_ids: vec![starting_hand_card],
                            ..Default::default()
                        },
                    )),
                },
            )
            .expect("finish the normal delayed trigger discard");
        assert_eq!(engine.state.players[0].library.len(), library_before - 1);
        assert_eq!(
            engine.state.objects[&starting_hand_card].zone,
            Zone::Graveyard
        );
        assert!(engine.state.players[0].hand.contains(&drawn_card));
        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.stack.is_empty());
    }

    #[test]
    fn controller_concede_clears_grouped_trigger_order_without_delegating() {
        let (mut engine, _, creatures) = jace_observer_fixture_with_creatures();
        let unrelated_watched = place_observer_test_card(&mut engine, 29, "Observer Test Creature");
        engine
            .apply_dev_command(
                29,
                &rv1::DevCommand {
                    target_player_id: 29,
                    dev: Some(rv1::dev_command::Dev::MoveCard(rv1::DevMoveCard {
                        card_name: "Mountain".into(),
                        zone: rv1::DevZone::Exile as i32,
                        ..Default::default()
                    })),
                },
            )
            .unwrap();
        let unrelated_exiled = *engine.state.players[1]
            .exile
            .last()
            .expect("the foreign player's existing Mountain moves to exile");
        let unrelated_watched_ref = TriggerObjectRef {
            object_id: unrelated_watched,
            zone_change_generation: engine.state.zone_change_generation[&unrelated_watched],
            controller_at_event: 29,
        };
        let unrelated_exiled_ref = TriggerObjectRef {
            object_id: unrelated_exiled,
            zone_change_generation: engine.state.zone_change_generation[&unrelated_exiled],
            controller_at_event: 29,
        };
        engine
            .state
            .active_event_observers
            .push(ActiveEventObserver {
                watched: Some(unrelated_watched_ref),
                matcher: EventObserverMatcher::WhenWatchedObjectLeavesBattlefield,
                payload: EventObserverPayload::ReturnExiledObject {
                    exiled: unrelated_exiled_ref,
                },
            });
        let mut events = Vec::new();
        resolve_test_combat_damage_to_players(
            &mut engine,
            &[(creatures[0], 29), (creatures[1], 43)],
            &mut events,
        );
        engine.flush_staged_triggers(&mut events);
        let pending_order = engine.state.pending_trigger_order.as_ref().expect(
            "one observer matching two damaged players creates a controller ordering choice",
        );
        assert_eq!(pending_order.deciding_player, 17);
        assert_eq!(pending_order.candidates.len(), 2);

        let batch = engine
            .apply_scenario_command(
                17,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();

        assert!(engine.state.players[engine.state.player_idx(17).unwrap()].has_lost);
        assert!(engine.state.pending_trigger_order.is_none());
        assert!(engine.state.staged_trigger_groups.is_empty());
        assert!(engine.state.pending_triggers.is_empty());
        assert!(engine.state.stack.is_empty());
        assert!(engine.state.pending_resolution.is_none());
        assert!(
            batch.events.iter().all(|event| !matches!(
                event.ev,
                Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(_))
            )),
            "no surviving player inherits the departed controller's trigger order"
        );
        assert!(engine.state.active_event_observers.iter().any(|observer| {
            observer.watched == Some(unrelated_watched_ref)
                && matches!(
                    observer.payload,
                    EventObserverPayload::ReturnExiledObject { .. }
                )
        }));
    }

    #[test]
    fn controller_concede_during_draw_replacement_does_not_delegate_or_resume_draw() {
        let (mut engine, _, creatures) = jace_observer_fixture_with_creatures();
        place_observer_test_card(&mut engine, 17, "Abundance");
        let mut events = Vec::new();
        resolve_test_combat_damage_to_players(&mut engine, &[(creatures[0], 29)], &mut events);
        engine.flush_staged_triggers(&mut events);
        engine.resolve_top_of_stack(&mut events).unwrap();
        engine.publish_resolution_prompt_ids(&mut events).unwrap();

        let pending = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("Abundance parks the delayed trigger during its draw instruction");
        assert_eq!(pending.deciding_player, 17);
        assert_eq!(
            pending.presentation.choice_kind,
            rv1::ChoiceKind::ResolutionBranch
        );
        assert!(events.iter().any(|event| matches!(
            event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(ref choice))
                if choice.deciding_player_id == 17
                    && choice.choice_kind == rv1::ChoiceKind::ResolutionBranch as i32
        )));

        let batch = engine
            .apply_scenario_command(
                17,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();

        assert!(engine.state.players[engine.state.player_idx(17).unwrap()].has_lost);
        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.pending_replacement_event.is_none());
        assert!(engine.state.stack.is_empty());
        assert!(batch.events.iter().all(|event| !matches!(
            event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(_))
        )));
        assert_eq!(engine.state.turn_history.current.player(17).cards_drawn, 0);
    }

    #[test]
    fn controller_concede_during_private_discard_does_not_delegate_or_resume_discard() {
        let (mut engine, _, creatures) = jace_observer_fixture_with_creatures();
        place_observer_test_card_in_hand(&mut engine, 17, "Mountain");
        let mut events = Vec::new();
        resolve_test_combat_damage_to_players(&mut engine, &[(creatures[0], 29)], &mut events);
        engine.flush_staged_triggers(&mut events);
        engine.resolve_top_of_stack(&mut events).unwrap();
        engine.publish_resolution_prompt_ids(&mut events).unwrap();

        let pending = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("the delayed ability parks on its controller's hand choice");
        assert_eq!(pending.deciding_player, 17);
        assert_eq!(pending.presentation.choice_kind, rv1::ChoiceKind::HandCards);
        assert!(events.iter().any(|event| matches!(
            event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(ref choice))
                if choice.deciding_player_id == 17
                    && choice.choice_kind == rv1::ChoiceKind::HandCards as i32
        )));

        let batch = engine
            .apply_scenario_command(
                17,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();

        assert!(engine.state.players[engine.state.player_idx(17).unwrap()].has_lost);
        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.pending_replacement_event.is_none());
        assert!(engine.state.stack.is_empty());
        assert!(batch.events.iter().all(|event| !matches!(
            event.ev,
            Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(_))
        )));
    }

    #[test]
    fn direct_combat_fast_path_preserves_creature_snapshot_for_delayed_observer() {
        use crate::state::{CombatAttackAssignment, CombatDefenderTarget, CombatState};

        let (mut engine, _, creatures) = jace_observer_fixture_with_creatures();
        let attacker = creatures[0];
        let generation = engine.state.zone_change_generation[&attacker];
        let attacker_ref = TriggerObjectRef {
            object_id: attacker,
            zone_change_generation: generation,
            controller_at_event: 17,
        };
        let combat = CombatState {
            attacking: vec![attacker],
            attack_assignments: std::collections::HashMap::from([(
                attacker,
                CombatAttackAssignment {
                    attacker: attacker_ref,
                    defender: CombatDefenderTarget::Player(29),
                    defending_player: 29,
                },
            )]),
            attackers_declared: true,
            blockers_declared_by: vec![29],
            blockers_declared: true,
            ..Default::default()
        };
        engine.state.turn_step = TurnStep::CombatDamage;
        engine.state.combat = Some(combat.clone());
        let mut events = Vec::new();
        engine
            .resolve_combat_damage(
                &combat,
                super::super::combat::DamagePass::Normal,
                &mut events,
            )
            .unwrap();

        assert_eq!(
            engine.state.turn_history.current.dealt_damage_objects,
            vec![(attacker, generation)]
        );
        assert_eq!(
            engine.state.staged_trigger_groups.len(),
            1,
            "the direct fast path must retain Creature, controller, and incarnation facts"
        );
    }
}
