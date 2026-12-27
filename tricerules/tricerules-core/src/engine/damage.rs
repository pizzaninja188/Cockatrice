//! Shared CR 120/615 damage-event preprocessing.
//!
//! Damage producers construct events here before mutating life, marked damage, deathtouch
//! history, lifelink totals, or damage-trigger state. This keeps replacements, prevention, and
//! prohibitions out of incidental spell/combat iteration order and gives CR 616 one event shape.

use super::events::{ev_log, finish_with_events, object_display_name};
use super::targeting::TargetSourceIdentity;
use super::*;

type PreparedPreventionCounterPlacement = (
    super::replacement::PendingCounterPlacementBatch,
    Vec<(super::replacement::CounterPlacementReplacement, String)>,
);

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DamageSourceSnapshot {
    pub wither: bool,
    pub object_id: ObjectId,
    /// Captured incarnation of the object that dealt this damage. `None` is reserved for
    /// sources without a physical object, such as a copy that has no backing card.
    #[serde(default)]
    pub zone_change_generation: Option<u64>,
    pub controller: PlayerId,
    pub label: String,
    pub colors: Vec<Color>,
    pub types: Vec<String>,
    /// CR 702.73a: the source is every creature type, for subtype protection qualities.
    #[serde(default)]
    pub all_creature_types: bool,
}

impl DamageSourceSnapshot {
    /// The values a protection quality compares against this source (CR 702.16a, 702.16e).
    pub(crate) fn protection_subject(&self) -> ProtectionSubject<'_> {
        ProtectionSubject {
            colors: &self.colors,
            types: &self.types,
            all_creature_types: self.all_creature_types,
        }
    }

    fn set_qualities(&mut self, qualities: super::targeting::SourceQualities) {
        self.colors = qualities.colors;
        self.types = qualities.types;
        self.all_creature_types = qualities.all_creature_types;
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DamageRecipient {
    Player(PlayerId),
    Permanent(ObjectId),
}

impl DamageRecipient {
    fn prevention_key(self) -> ObjectId {
        match self {
            Self::Player(player) => player as ObjectId,
            Self::Permanent(object) => object,
        }
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DamageClassification {
    Combat,
    Noncombat,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DamageEvent {
    pub source: DamageSourceSnapshot,
    pub recipient: DamageRecipient,
    pub amount: u32,
    pub classification: DamageClassification,
}

impl DamageEvent {
    pub(crate) fn combat(
        source_id: ObjectId,
        controller: PlayerId,
        label: impl Into<String>,
        recipient: DamageRecipient,
        amount: u32,
    ) -> Self {
        Self::new(
            source_id,
            controller,
            label,
            recipient,
            amount,
            DamageClassification::Combat,
        )
    }

    pub(crate) fn noncombat(
        source_id: ObjectId,
        controller: PlayerId,
        label: impl Into<String>,
        recipient: DamageRecipient,
        amount: u32,
    ) -> Self {
        Self::new(
            source_id,
            controller,
            label,
            recipient,
            amount,
            DamageClassification::Noncombat,
        )
    }

    fn new(
        source_id: ObjectId,
        controller: PlayerId,
        label: impl Into<String>,
        recipient: DamageRecipient,
        amount: u32,
        classification: DamageClassification,
    ) -> Self {
        Self {
            source: DamageSourceSnapshot {
                wither: false,
                object_id: source_id,
                zone_change_generation: None,
                controller,
                label: label.into(),
                colors: Vec::new(),
                types: Vec::new(),
                all_creature_types: false,
            },
            recipient,
            amount,
            classification,
        }
    }
}

#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DamageResult {
    pub attempted: u32,
    pub dealt: u32,
    /// Total damage removed by prevention applications. This can exceed `attempted` when
    /// prevention and modifying effects are ordered more than once during one event.
    pub prevented: u64,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct DamageSpec {
    pub event: DamageEvent,
    pub source_has_deathtouch: bool,
    pub source_has_lifelink: bool,
}

/// A mana ability's completed damage and the event-time triggers it collected.
pub(in crate::engine) type ManaAbilityDamageOutcome =
    (Vec<CompletedDamage>, Vec<super::triggers::CollectedTrigger>);

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) enum DamageBatchContinuation {
    Combat,
    Stack {
        stack: Box<ParkedStackResolution>,
    },
    /// CR 605.3b: painland damage owns the rest of its unstacked mana ability while parked.
    ManaAbility(Box<crate::state::ManaAbilityResolution>),
}

impl DamageBatchContinuation {
    fn source_object_id(&self, batch: &PendingDamageBatch) -> ObjectId {
        match self {
            Self::Combat => batch
                .damage
                .first()
                .map(|damage| damage.spec.event.source.object_id)
                .unwrap_or(0),
            Self::Stack { stack } => stack.item.source_permanent_id.unwrap_or(stack.item.id),
            Self::ManaAbility(resolution) => resolution.source_object_id,
        }
    }

    fn fallback_controller(&self) -> PlayerId {
        match self {
            Self::Combat => unreachable!("combat choices require a surviving affected recipient"),
            Self::Stack { stack } => stack.item.controller,
            Self::ManaAbility(resolution) => resolution.player,
        }
    }
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct DamageApplicationChoice {
    pub choice_id: u32,
    pub application: DamageReplacementApplication,
    pub event_index: usize,
}

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum DamageReplacementApplication {
    Effect(u32),
    Protection(ProtectionQuality),
    Modification(u32),
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingDamageBatch {
    pub damage: Vec<PendingDamageEvent>,
    pub applications: Vec<DamageApplicationChoice>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingDamageEvent {
    pub spec: DamageSpec,
    pub remaining: u32,
    pub prevented_total: u64,
    pub applied_applications: Vec<DamageReplacementApplication>,
    /// Exact finite shield amounts consumed while reducing this damage occurrence.
    pub prevention_debits: Vec<(u32, u32)>,
    /// Counter side effects from prevention replacements remain proposals until every damage
    /// replacement in the batch is resolved.
    #[serde(default)]
    pub counter_placement_proposals: Vec<super::replacement::ProposedCounterPlacement>,
    #[serde(default)]
    pub additional_counter_logs: Vec<DamageAdditionalCounterLog>,
    pub combat: Option<PendingCombatDamageOccurrence>,
    /// Original noncombat recipient occurrence; never rebound during a parked choice.
    pub recipient_generation: Option<u64>,
}

/// The original combat relation, distinct from the presentation source and current controller.
#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct PendingCombatDamageOccurrence {
    pub attacker: TriggerObjectRef,
    pub recipient_generation: Option<u64>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct CompletedDamage {
    pub spec: DamageSpec,
    pub result: DamageResult,
    /// Exact permanent incarnation that received this damage, when applicable.
    #[serde(default)]
    pub recipient_generation: Option<u64>,
    /// Finite prevention resources consumed while producing this exact result.
    pub prevention_debits: Vec<(u32, u32)>,
    /// Counter events committed before damage results, with their triggers deferred until the
    /// entire damage batch is committed.
    #[serde(default)]
    pub counter_placements: Vec<crate::state::CounterPlacementReceipt>,
    #[serde(default)]
    pub counter_placement_proposals: Vec<super::replacement::ProposedCounterPlacement>,
    #[serde(default)]
    pub additional_counter_logs: Vec<DamageAdditionalCounterLog>,
    /// This event's part of the excess damage dealt to its permanent (CR 120.10). Fixed when the
    /// final amounts are known, before any of the damage's results change the permanent.
    pub excess: u32,
    /// Whether the damaged permanent was a creature when `excess` was fixed.
    pub recipient_was_creature: bool,
}

#[derive(serde::Serialize, Debug, Clone)]
pub(crate) struct DamageAdditionalCounterLog {
    pub source_label: String,
    pub recipient_object_id: ObjectId,
    pub recipient_zone_change_generation: u64,
    pub recipient_label: String,
    pub counter: CounterKind,
    pub count: u32,
}

enum DamageBatchProgress {
    Complete(Vec<CompletedDamage>),
    NeedsChoice {
        batch: PendingDamageBatch,
        raw_candidates: Vec<(usize, DamageReplacementApplication, String)>,
    },
    NeedsCounterChoice {
        batch: PendingDamageBatch,
        damage_event_index: usize,
        counter_batch: super::replacement::PendingCounterPlacementBatch,
        candidates: Vec<(super::replacement::CounterPlacementReplacement, String)>,
    },
}

impl GameEngine {
    fn damage_batch_needs_ordering(&self, damage: &[DamageSpec]) -> bool {
        let by_event: Vec<Vec<DamageReplacementApplication>> = damage
            .iter()
            .map(|spec| self.damage_replacement_applications(&spec.event))
            .collect();
        if by_event.iter().any(|candidates| candidates.len() > 1) {
            return true;
        }
        if by_event.iter().any(|candidates| {
            candidates
                .iter()
                .any(|candidate| matches!(candidate, DamageReplacementApplication::Modification(_)))
        }) {
            // Combat's legacy fast path commits each assigned event directly. Even a single
            // modifier must route the whole simultaneous batch through the shared event pipeline.
            return true;
        }
        self.state.damage_prevention_effects.iter().any(|effect| {
            matches!(effect.amount, DamagePreventionAmount::Remaining(_))
                && by_event
                    .iter()
                    .filter(|candidates| {
                        candidates.contains(&DamageReplacementApplication::Effect(effect.id))
                    })
                    .count()
                    > 1
        })
    }

    fn protection_applications(&self, event: &DamageEvent) -> Vec<ProtectionQuality> {
        let DamageRecipient::Permanent(recipient) = event.recipient else {
            return Vec::new();
        };
        self.characteristics(recipient)
            .map(|characteristics| {
                characteristics
                    .protections
                    .into_iter()
                    .filter(|quality| quality.matches(event.source.protection_subject()))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn damage_replacement_applications(
        &self,
        event: &DamageEvent,
    ) -> Vec<DamageReplacementApplication> {
        self.state
            .damage_prevention_effects
            .iter()
            .filter(|effect| self.prevention_effect_applies(effect, event))
            .map(|effect| DamageReplacementApplication::Effect(effect.id))
            .chain(
                self.state
                    .damage_modifications
                    .iter()
                    .filter(|effect| self.damage_modification_applies(effect, event))
                    .map(|effect| DamageReplacementApplication::Modification(effect.id)),
            )
            .chain(
                self.protection_applications(event)
                    .into_iter()
                    .map(DamageReplacementApplication::Protection),
            )
            .collect()
    }

    fn damage_modification_applies(
        &self,
        effect: &ActiveDamageModification,
        event: &DamageEvent,
    ) -> bool {
        if effect.duration == EffectDuration::WhileSourceOnBattlefield {
            let Some(source) = effect.source_id else {
                return false;
            };
            if effect.static_origin.as_ref().is_some_and(|origin| {
                super::characteristics::normalized_static_origin(&self.state, self.registry, origin)
                    .is_none()
            }) || !self.printed_static_source_available(source)
            {
                return false;
            }
        }
        let you = effect
            .source_id
            .and_then(|source| self.controller_of(source));
        if let Some(condition) = &effect.condition {
            let holds = effect.source_id.zip(you).is_some_and(|(source, you)| {
                self.condition_holds(condition, self.static_source_condition_context(source, you))
            });
            if !holds {
                return false;
            }
        }
        let source_matches = match effect.sources {
            DamageSourceScope::AnySource => true,
            DamageSourceScope::SourceYouControl => you == Some(event.source.controller),
            DamageSourceScope::CreatureYouControl => {
                event
                    .source
                    .types
                    .iter()
                    .any(|kind| kind.eq_ignore_ascii_case("Creature"))
                    && you == Some(event.source.controller)
            }
        };
        source_matches
            && match effect.recipients {
                DamageRecipientScope::Any => true,
                DamageRecipientScope::OpponentOrTheirPermanent => {
                    let recipient = match event.recipient {
                        DamageRecipient::Player(player) => Some(player),
                        DamageRecipient::Permanent(oid) => self.controller_of(oid),
                    };
                    you.zip(recipient)
                        .is_some_and(|(you, recipient)| self.state.are_opponents(you, recipient))
                }
            }
    }

    fn prevention_effect_applies(
        &self,
        effect: &ActiveDamagePrevention,
        event: &DamageEvent,
    ) -> bool {
        if let Some(origin) = &effect.static_origin {
            let Some(source) = effect.source_id else {
                return false;
            };
            if super::characteristics::normalized_static_origin(&self.state, self.registry, origin)
                .is_none()
                || !self.printed_static_source_available(source)
            {
                return false;
            }
        }
        if !effect
            .damage
            .includes(event.classification == DamageClassification::Combat)
        {
            return false;
        }
        let key = event.recipient.prevention_key();
        match &effect.scope {
            &DamagePreventionScope::StaticSubject {
                source_id,
                controller,
                ref subject,
                direction,
                dealt_by,
            } => {
                let dealt_to = direction.covers_recipient()
                    && match event.recipient {
                        DamageRecipient::Permanent(recipient) => {
                            self.static_prevention_subject_includes(
                                source_id, controller, subject, recipient,
                            ) && dealt_by.is_none_or(|filter| {
                                self.prevented_damage_source_matches(filter, recipient, event)
                            })
                        }
                        DamageRecipient::Player(_) => false,
                    };
                let dealt_by_subject = direction.covers_source()
                    && self.damage_source_is_current_permanent(event)
                    && self.static_prevention_subject_includes(
                        source_id,
                        controller,
                        subject,
                        event.source.object_id,
                    );
                dealt_to || dealt_by_subject
            }
            &DamagePreventionScope::Recipient(recipient) => recipient == key,
            &DamagePreventionScope::RecipientInstance {
                object_id,
                zone_change_generation,
            } => {
                event.recipient == DamageRecipient::Permanent(object_id)
                    && self
                        .state
                        .zone_change_generation
                        .get(&object_id)
                        .copied()
                        .unwrap_or(0)
                        == zone_change_generation
            }
            &DamagePreventionScope::SourceInstance {
                object_id,
                zone_change_generation,
            } => {
                event.source.object_id == object_id
                    && event.source.zone_change_generation == Some(zone_change_generation)
            }
            DamagePreventionScope::AnyRecipient => true,
            &DamagePreventionScope::ControllerAndPlaneswalkers { controller } => {
                if self
                    .state
                    .player_idx(controller)
                    .is_none_or(|index| self.state.players[index].has_lost)
                {
                    return false;
                }
                match event.recipient {
                    DamageRecipient::Player(player) => player == controller,
                    DamageRecipient::Permanent(recipient) => {
                        self.state.objects.get(&recipient).is_some_and(|object| {
                            object.zone == Zone::Battlefield && object.phase_status.is_none()
                        }) && self
                            .characteristics(recipient)
                            .is_some_and(|characteristics| {
                                characteristics.controller == controller
                                    && characteristics.has_type("Planeswalker")
                            })
                    }
                }
            }
        }
    }

    /// Whether `object` is, right now, the subject of a static prevention ability from
    /// `source_id` (CR 611.3a). "You" is the source's current controller.
    fn static_prevention_subject_includes(
        &self,
        source_id: ObjectId,
        emitted_controller: PlayerId,
        subject: &DamagePreventionSubject,
        object: ObjectId,
    ) -> bool {
        match subject {
            DamagePreventionSubject::Source => object == source_id,
            DamagePreventionSubject::AttachedObject => {
                self.state.objects.get(&source_id).is_some_and(|source| {
                    source.attached_to == Some(AttachmentRecipient::Object(object))
                })
            }
            DamagePreventionSubject::Creatures(scope) => {
                let controller = self.controller_of(source_id).unwrap_or(emitted_controller);
                self.state.objects.get(&object).is_some_and(|candidate| {
                    candidate.zone == Zone::Battlefield && candidate.phase_status.is_none()
                }) && self.characteristics(object).is_some_and(|characteristics| {
                    super::characteristics::creature_matches_scope(
                        &self.state,
                        self.registry,
                        scope,
                        controller,
                        scope.exclude_self.then_some(source_id),
                        object,
                        &characteristics,
                    )
                })
            }
        }
    }

    /// The event's source is the battlefield incarnation captured on the event, so "dealt by"
    /// subjects never match damage from a stale or departed object (CR 400.7).
    fn damage_source_is_current_permanent(&self, event: &DamageEvent) -> bool {
        let source = event.source.object_id;
        self.state
            .objects
            .get(&source)
            .is_some_and(|object| object.zone == Zone::Battlefield)
            && event.source.zone_change_generation
                == Some(
                    self.state
                        .zone_change_generation
                        .get(&source)
                        .copied()
                        .unwrap_or(0),
                )
    }

    fn prevented_damage_source_matches(
        &self,
        filter: PreventedDamageSourceFilter,
        recipient: ObjectId,
        event: &DamageEvent,
    ) -> bool {
        match filter {
            // CR 509.1h: the source is in the recipient's current block relation.
            PreventedDamageSourceFilter::BlockingRecipient => {
                self.damage_source_is_current_permanent(event)
                    && self.state.combat.as_ref().is_some_and(|combat| {
                        combat
                            .blockers
                            .get(&recipient)
                            .is_some_and(|blockers| blockers.contains(&event.source.object_id))
                    })
            }
        }
    }

    pub(crate) fn process_or_park_damage_batch(
        &mut self,
        item: &StackItem,
        damage: Vec<DamageSpec>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<CompletedDamage>>, EngineError> {
        self.process_or_park_damage_batch_with_stack(
            ParkedStackResolution::dedicated(item.clone()),
            damage,
            events,
        )
    }

    pub(crate) fn process_or_park_damage_batch_with_stack(
        &mut self,
        stack: ParkedStackResolution,
        mut damage: Vec<DamageSpec>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<CompletedDamage>>, EngineError> {
        let item = &stack.item;
        for spec in &mut damage {
            let item_source = item.source_permanent_id.unwrap_or(item.id);
            let stack_source_matches = spec.event.source.object_id == item_source
                && (item.source_permanent_id.is_none()
                    || spec
                        .event
                        .source
                        .zone_change_generation
                        .is_none_or(|generation| generation == item.source_zone_change));
            if item.source_permanent_id.is_some() && stack_source_matches {
                spec.event.source.zone_change_generation = Some(item.source_zone_change);
            } else if item.source_permanent_id.is_none()
                && spec.event.source.object_id == item.id
                && item.is_copy
            {
                spec.event.source.zone_change_generation = None;
            } else if spec.event.source.zone_change_generation.is_none() {
                spec.event.source.zone_change_generation = self
                    .state
                    .objects
                    .contains_key(&spec.event.source.object_id)
                    .then(|| {
                        self.state
                            .zone_change_generation
                            .get(&spec.event.source.object_id)
                            .copied()
                            .unwrap_or(0)
                    });
            }
            spec.event.source.controller = self.damage_source_controller(&spec.event);
            spec.event.source.wither = if stack_source_matches {
                self.resolving_source_has_keyword(item, Keyword::Wither)
            } else {
                spec.event
                    .source
                    .zone_change_generation
                    .is_some_and(|generation| {
                        self.object_has_keyword_at_generation(
                            spec.event.source.object_id,
                            generation,
                            Keyword::Wither,
                        )
                    })
            };
            let source = if stack_source_matches {
                TargetSourceIdentity::for_stack_item(self, item)
            } else {
                spec.event
                    .source
                    .zone_change_generation
                    .map(|generation| {
                        TargetSourceIdentity::captured(spec.event.source.object_id, generation)
                    })
                    .unwrap_or_else(|| {
                        TargetSourceIdentity::current(self, spec.event.source.object_id)
                    })
            };
            spec.event.source.set_qualities(source.quality_values(self));
        }
        let pending = PendingDamageBatch {
            damage: damage
                .into_iter()
                .map(|spec| PendingDamageEvent {
                    recipient_generation: self.damage_recipient_generation(&spec.event),
                    remaining: spec.event.amount,
                    prevented_total: 0,
                    spec,
                    applied_applications: Vec::new(),
                    prevention_debits: Vec::new(),
                    counter_placement_proposals: Vec::new(),
                    additional_counter_logs: Vec::new(),
                    combat: None,
                })
                .collect(),
            applications: Vec::new(),
        };
        self.advance_or_park_damage_batch(
            pending,
            DamageBatchContinuation::Stack {
                stack: Box::new(stack),
            },
            events,
        )
    }

    fn stage_wither_counter_batch(
        &mut self,
        mut completed: Vec<CompletedDamage>,
        mut continuation: DamageBatchContinuation,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<CompletedDamage>>, EngineError> {
        let mut placements = completed
            .iter_mut()
            .flat_map(|damage| std::mem::take(&mut damage.counter_placement_proposals))
            .collect::<Vec<_>>();
        for damage in &completed {
            let event = &damage.spec.event;
            let DamageRecipient::Permanent(recipient) = event.recipient else {
                continue;
            };
            if !event.source.wither || damage.result.dealt == 0 {
                continue;
            }
            let generation = self
                .state
                .zone_change_generation
                .get(&recipient)
                .copied()
                .unwrap_or(0);
            if damage.recipient_generation != Some(generation)
                || !self
                    .state
                    .objects
                    .get(&recipient)
                    .is_some_and(|object| object.zone == Zone::Battlefield)
                || !self
                    .characteristics(recipient)
                    .is_some_and(|characteristics| characteristics.is_creature())
                || !self.can_receive_counters(recipient)
            {
                continue;
            }
            self.state.objects[&recipient]
                .counter_count(CounterKind::MinusOneMinusOne)
                .checked_add(damage.result.dealt)
                .ok_or(EngineError::DamageNumericRange("wither counter total"))?;
            if let Some(placement) = self.proposed_object_counter_placement(
                event.source.controller,
                recipient,
                [(CounterKind::MinusOneMinusOne, damage.result.dealt)],
                super::continuous::CounterPlacementOrigin::Damage,
            ) {
                placements.push(placement);
            }
        }
        if placements.is_empty() {
            return Ok(Some(completed));
        }

        self.suspend_mana_ability_payment(&mut continuation);

        let completion = crate::state::CounterPlacementCompletion::DamageBatch {
            completed: completed.clone(),
            continuation,
        };
        let (batch, candidates) = self.prepare_counter_placement_batch(placements)?;
        if let Some(candidates) = candidates {
            self.park_counter_placement_choice(batch, candidates, None, completion, events);
            return Ok(None);
        }
        let receipts =
            self.commit_counter_placement_batch(&batch.events, &completion, None, events)?;
        Self::attach_counter_placement_receipts(&mut completed, receipts);
        Ok(Some(completed))
    }

    /// CR 120.10: split the batch's excess damage among its events. Damage to one permanent from
    /// several sources is measured together, so each event uses up what the earlier ones left.
    fn assign_excess_damage(&self, completed: &mut [CompletedDamage]) {
        let mut remaining: BTreeMap<ObjectId, u32> = BTreeMap::new();
        for damage in completed {
            let DamageRecipient::Permanent(object_id) = damage.spec.event.recipient else {
                continue;
            };
            let dealt = damage.result.dealt;
            let deathtouch = damage.spec.source_has_deathtouch;
            damage.recipient_was_creature = self
                .characteristics(object_id)
                .is_some_and(|c| c.is_creature());
            let absorbed = match remaining.get(&object_id) {
                // CR 702.2c: any damage from a source with deathtouch is lethal to a creature.
                Some(&left) if deathtouch && damage.recipient_was_creature => left.min(1),
                Some(&left) => left,
                None => self.damage_before_excess(object_id, deathtouch),
            };
            damage.excess = dealt.saturating_sub(absorbed);
            remaining.insert(object_id, absorbed.saturating_sub(dealt));
        }
    }

    /// How much damage this permanent takes before the rest is excess: lethal damage given the
    /// damage already marked, loyalty, or defense. The least of them gives the greatest excess,
    /// which CR 120.10 uses for a permanent with several of those types.
    fn damage_before_excess(&self, object_id: ObjectId, deathtouch: bool) -> u32 {
        let (Some(characteristics), Some(object)) = (
            self.characteristics(object_id),
            self.state.objects.get(&object_id),
        ) else {
            return u32::MAX;
        };
        let lethal = characteristics.is_creature().then(|| {
            let lethal = characteristics
                .signed_toughness
                .unwrap_or(0)
                .saturating_sub(i64::from(object.damage))
                .clamp(0, i64::from(u32::MAX)) as u32;
            if deathtouch {
                lethal.min(1)
            } else {
                lethal
            }
        });
        let loyalty = characteristics
            .has_type("Planeswalker")
            .then(|| object.counter_count(CounterKind::Loyalty));
        let defense = characteristics
            .has_type("Battle")
            .then(|| object.counter_count(CounterKind::Defense));
        [lethal, loyalty, defense]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(u32::MAX)
    }

    /// Publish what a completed damage instruction did: who it damaged and the excess damage.
    pub(crate) fn record_damage_results(
        &self,
        completed: &[CompletedDamage],
        results: &mut OperationResults,
    ) {
        results.set(crate::state::ProgramValue::DamagedPermanents(
            self.damaged_permanents_receipt(completed),
        ));
        results.record_count(
            tricerules_card_model::primitives::CountResultKind::ExcessDamage,
            completed
                .iter()
                .fold(0, |total, damage| total.saturating_add(damage.excess)),
        );
        results.record_count(
            tricerules_card_model::primitives::CountResultKind::ExcessDamageToCreatures,
            completed
                .iter()
                .filter(|damage| damage.recipient_was_creature)
                .fold(0, |total, damage| total.saturating_add(damage.excess)),
        );
    }

    /// CR 120.3: the exact battlefield permanents this committed batch dealt nonzero damage
    /// to, after replacement and prevention, so redirected recipients count and fully
    /// prevented ones do not. Players are never members.
    fn damaged_permanents_receipt(
        &self,
        completed: &[CompletedDamage],
    ) -> Vec<crate::state::TriggerObjectRef> {
        let mut receipt: Vec<crate::state::TriggerObjectRef> = Vec::new();
        for damage in completed {
            let DamageRecipient::Permanent(object_id) = damage.spec.event.recipient else {
                continue;
            };
            let Some(zone_change_generation) = damage.recipient_generation else {
                continue;
            };
            if damage.result.dealt == 0
                || receipt.iter().any(|member| {
                    member.object_id == object_id
                        && member.zone_change_generation == zone_change_generation
                })
            {
                continue;
            }
            let Some(controller_at_event) = self.controller_of(object_id).or_else(|| {
                self.state
                    .objects
                    .get(&object_id)
                    .map(|object| object.controller)
            }) else {
                continue;
            };
            receipt.push(crate::state::TriggerObjectRef {
                object_id,
                zone_change_generation,
                controller_at_event,
            });
        }
        receipt
    }

    /// A parked Program operation receives the batch's damage receipt as its completion; a flat
    /// stack keeps the historical empty completion because no flat consumer reads it.
    fn parked_damage_completion(
        &self,
        stack: &ParkedStackResolution,
        completed: &[CompletedDamage],
    ) -> OperationResults {
        let mut results = OperationResults::default();
        if stack.program().is_some_and(|run| run.in_flight.is_some()) {
            self.record_damage_results(completed, &mut results);
        }
        results
    }

    pub(super) fn attach_counter_placement_receipts(
        completed: &mut [CompletedDamage],
        receipts: Vec<crate::state::CounterPlacementReceipt>,
    ) {
        if let Some(first) = completed.first_mut() {
            first.counter_placements.extend(receipts);
        }
    }

    fn damage_source_controller(&self, event: &DamageEvent) -> PlayerId {
        let Some(generation) = event.source.zone_change_generation else {
            return event.source.controller;
        };
        self.controller_at_generation(event.source.object_id, generation)
            .unwrap_or(event.source.controller)
    }

    /// Capture source qualities before activated costs commit, then resolve this fixed damage
    /// directly through the shared replacement, prevention, damage-trigger, and life pipeline.
    pub(crate) fn prepare_mana_ability_damage(
        &self,
        source_object_id: ObjectId,
        actor: PlayerId,
        source_label: impl Into<String>,
        amount: u32,
    ) -> DamageSpec {
        let generation = self
            .state
            .zone_change_generation
            .get(&source_object_id)
            .copied()
            .unwrap_or(0);
        let source = TargetSourceIdentity::captured(source_object_id, generation);
        let qualities = source.quality_values(self);
        let mut event = DamageEvent::noncombat(
            source_object_id,
            actor,
            source_label,
            DamageRecipient::Player(actor),
            amount,
        );
        event.source.zone_change_generation = Some(generation);
        event.source.wither = self.effective_has_keyword(source_object_id, Keyword::Wither);
        event.source.set_qualities(qualities);
        DamageSpec {
            event,
            source_has_deathtouch: self
                .effective_has_keyword(source_object_id, Keyword::Deathtouch),
            source_has_lifelink: self.effective_has_keyword(source_object_id, Keyword::Lifelink),
        }
    }

    /// Resolve a mana ability's additional damage effect without creating a stack object or
    /// handing priority to another player. `resolution` is the rest of the mana ability: a
    /// parked choice carries it so the remaining riders and the interrupted payment resume only
    /// after the damage finishes. `None` means a choice parked.
    pub(super) fn resolve_mana_ability_damage(
        &mut self,
        damage: DamageSpec,
        resolution: &crate::state::ManaAbilityResolution,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<ManaAbilityDamageOutcome>, EngineError> {
        let continuation = DamageBatchContinuation::ManaAbility(Box::new(resolution.clone()));
        let pending = PendingDamageBatch {
            damage: vec![PendingDamageEvent {
                recipient_generation: self.damage_recipient_generation(&damage.event),
                remaining: damage.event.amount,
                prevented_total: 0,
                spec: damage,
                applied_applications: Vec::new(),
                prevention_debits: Vec::new(),
                counter_placement_proposals: Vec::new(),
                additional_counter_logs: Vec::new(),
                combat: None,
            }],
            applications: Vec::new(),
        };
        let Some(completed) = self.advance_or_park_damage_batch(pending, continuation, events)?
        else {
            return Ok(None);
        };
        let triggers =
            self.commit_completed_damage_batch_collecting_triggers(&completed, events)?;
        Ok(Some((completed, triggers)))
    }

    fn pending_damage_replacement_candidates(
        &self,
        batch: &PendingDamageBatch,
    ) -> Vec<Vec<(DamageReplacementApplication, String)>> {
        batch
            .damage
            .iter()
            .map(|damage| {
                if damage.remaining == 0 {
                    return Vec::new();
                }
                let effects = self
                    .state
                    .damage_prevention_effects
                    .iter()
                    .filter(|effect| {
                        !damage
                            .applied_applications
                            .contains(&DamageReplacementApplication::Effect(effect.id))
                            && self.prevention_effect_applies(effect, &damage.spec.event)
                    })
                    .map(|effect| {
                        (
                            DamageReplacementApplication::Effect(effect.id),
                            effect.source_label.clone(),
                        )
                    });
                let modifiers = self
                    .state
                    .damage_modifications
                    .iter()
                    .filter(|effect| {
                        !damage
                            .applied_applications
                            .contains(&DamageReplacementApplication::Modification(effect.id))
                            && self.damage_modification_applies(effect, &damage.spec.event)
                    })
                    .map(|effect| {
                        (
                            DamageReplacementApplication::Modification(effect.id),
                            effect.source_label.clone(),
                        )
                    });
                let protection = self
                    .protection_applications(&damage.spec.event)
                    .into_iter()
                    .filter(|quality| {
                        !damage
                            .applied_applications
                            .contains(&DamageReplacementApplication::Protection(quality.clone()))
                    })
                    .map(|quality| {
                        let label = quality.label();
                        (DamageReplacementApplication::Protection(quality), label)
                    });
                effects.chain(modifiers).chain(protection).collect()
            })
            .collect()
    }

    fn plan_prevention_counter_placement_after_application(
        &mut self,
        batch: &mut PendingDamageBatch,
        event_index: usize,
        prior_proposal_count: usize,
    ) -> Result<Option<PreparedPreventionCounterPlacement>, EngineError> {
        let damage = batch
            .damage
            .get_mut(event_index)
            .ok_or(EngineError::Illegal(
                "damage event disappeared during replacement",
            ))?;
        if damage.counter_placement_proposals.len() <= prior_proposal_count {
            return Ok(None);
        }
        let proposal = damage
            .counter_placement_proposals
            .pop()
            .expect("a newly added prevention counter placement exists");
        let (counter_batch, candidates) =
            match self.prepare_counter_placement_batch(vec![proposal.clone()]) {
                Ok(prepared) => prepared,
                Err(error) => {
                    batch.damage[event_index]
                        .counter_placement_proposals
                        .push(proposal);
                    return Err(error);
                }
            };
        if let Some(candidates) = candidates {
            return Ok(Some((counter_batch, candidates)));
        }
        let Some(proposal) = counter_batch.events.into_iter().next() else {
            batch.damage[event_index]
                .counter_placement_proposals
                .push(proposal);
            return Err(EngineError::Illegal(
                "prevention counter replacement removed its placement event",
            ));
        };
        batch.damage[event_index]
            .counter_placement_proposals
            .push(proposal);
        Ok(None)
    }

    fn damage_affected_player(&self, event: &DamageEvent) -> Option<PlayerId> {
        let player = match event.recipient {
            DamageRecipient::Player(player) => player,
            DamageRecipient::Permanent(oid) => self.controller_of(oid)?,
        };
        self.state
            .player_idx(player)
            .filter(|&index| !self.state.players[index].has_lost)
            .map(|_| player)
    }

    fn next_damage_ordering_choice(
        &self,
        batch: &PendingDamageBatch,
        by_event: &[Vec<(DamageReplacementApplication, String)>],
    ) -> Vec<(usize, DamageReplacementApplication, String)> {
        let mut pairs = Vec::new();
        for (event_index, candidates) in by_event.iter().enumerate() {
            if candidates.len() > 1 {
                pairs.extend(
                    candidates.iter().map(|(application, label)| {
                        (event_index, application.clone(), label.clone())
                    }),
                );
            }
        }
        for effect in &self.state.damage_prevention_effects {
            if !matches!(effect.amount, DamagePreventionAmount::Remaining(_)) {
                continue;
            }
            let application = DamageReplacementApplication::Effect(effect.id);
            let occurrences: Vec<_> = by_event
                .iter()
                .enumerate()
                .filter(|(_, candidates)| {
                    candidates
                        .iter()
                        .any(|(candidate, _)| *candidate == application)
                })
                .map(|(index, _)| (index, application.clone(), effect.source_label.clone()))
                .collect();
            if occurrences.len() > 1 {
                for pair in occurrences {
                    if !pairs.iter().any(
                        |existing: &(usize, DamageReplacementApplication, String)| {
                            existing.0 == pair.0 && existing.1 == pair.1
                        },
                    ) {
                        pairs.push(pair);
                    }
                }
            }
        }
        let first_player = pairs
            .iter()
            .filter_map(|(index, _, _)| {
                self.damage_affected_player(&batch.damage[*index].spec.event)
            })
            .min_by_key(|&player| self.state.apnap_rank(player));
        pairs.retain(|(index, _, _)| {
            first_player.is_some()
                && self.damage_affected_player(&batch.damage[*index].spec.event) == first_player
        });
        pairs
    }

    fn advance_damage_batch(
        &mut self,
        mut batch: PendingDamageBatch,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<DamageBatchProgress, EngineError> {
        loop {
            let by_event = self.pending_damage_replacement_candidates(&batch);
            let raw_candidates = self.next_damage_ordering_choice(&batch, &by_event);
            if !raw_candidates.is_empty() {
                return Ok(DamageBatchProgress::NeedsChoice {
                    batch,
                    raw_candidates,
                });
            }
            let Some((event_index, application)) =
                by_event
                    .iter()
                    .enumerate()
                    .find_map(|(event_index, candidates)| {
                        candidates
                            .first()
                            .map(|(application, _)| (event_index, application.clone()))
                    })
            else {
                let mut completed: Vec<_> = batch
                    .damage
                    .into_iter()
                    .map(|damage| {
                        let recipient_generation = damage.recipient_generation;
                        CompletedDamage {
                            result: DamageResult {
                                attempted: damage.spec.event.amount,
                                dealt: damage.remaining,
                                prevented: damage.prevented_total,
                            },
                            recipient_generation,
                            prevention_debits: damage.prevention_debits,
                            counter_placements: Vec::new(),
                            counter_placement_proposals: damage.counter_placement_proposals,
                            additional_counter_logs: damage.additional_counter_logs,
                            excess: 0,
                            recipient_was_creature: false,
                            spec: damage.spec,
                        }
                    })
                    .collect();
                self.assign_excess_damage(&mut completed);
                return Ok(DamageBatchProgress::Complete(completed));
            };
            let pending_counter_placements =
                batch.damage[event_index].counter_placement_proposals.len();
            let applied = self.apply_damage_replacement_application(
                &mut batch,
                event_index,
                application,
                events,
            )?;
            debug_assert!(applied);
            if let Some((counter_batch, candidates)) = self
                .plan_prevention_counter_placement_after_application(
                    &mut batch,
                    event_index,
                    pending_counter_placements,
                )?
            {
                return Ok(DamageBatchProgress::NeedsCounterChoice {
                    batch,
                    damage_event_index: event_index,
                    counter_batch,
                    candidates,
                });
            }
        }
    }

    fn suspend_mana_ability_payment(&mut self, continuation: &mut DamageBatchContinuation) {
        if let DamageBatchContinuation::ManaAbility(resolution) = continuation {
            self.suspend_mana_ability_resolution_payment(resolution);
        }
    }

    fn park_damage_counter_replacement_choice(
        &mut self,
        continuation: DamageBatchContinuation,
        damage_batch: PendingDamageBatch,
        damage_event_index: usize,
        counter_batch: super::replacement::PendingCounterPlacementBatch,
        candidates: Vec<(super::replacement::CounterPlacementReplacement, String)>,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let completion = crate::state::CounterPlacementCompletion::DamageReplacement {
            damage_batch,
            damage_event_index,
            continuation,
        };
        self.park_counter_placement_choice(counter_batch, candidates, None, completion, events);
    }

    fn advance_or_park_damage_batch(
        &mut self,
        batch: PendingDamageBatch,
        mut continuation: DamageBatchContinuation,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<CompletedDamage>>, EngineError> {
        match self.advance_damage_batch(batch, events)? {
            DamageBatchProgress::Complete(completed) => {
                self.stage_wither_counter_batch(completed, continuation, events)
            }
            DamageBatchProgress::NeedsChoice {
                batch,
                raw_candidates,
            } => {
                self.suspend_mana_ability_payment(&mut continuation);
                if matches!(continuation, DamageBatchContinuation::Combat) {
                    self.state.combat_damage_priority_pending = true;
                }
                self.park_damage_replacement_choice(continuation, batch, raw_candidates, events);
                Ok(None)
            }
            DamageBatchProgress::NeedsCounterChoice {
                batch,
                damage_event_index,
                counter_batch,
                candidates,
            } => {
                self.suspend_mana_ability_payment(&mut continuation);
                if matches!(continuation, DamageBatchContinuation::Combat) {
                    self.state.combat_damage_priority_pending = true;
                }
                self.park_damage_counter_replacement_choice(
                    continuation,
                    batch,
                    damage_event_index,
                    counter_batch,
                    candidates,
                    events,
                );
                Ok(None)
            }
        }
    }

    fn apply_damage_replacement_application(
        &mut self,
        batch: &mut PendingDamageBatch,
        event_index: usize,
        application: DamageReplacementApplication,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let Some(damage) = batch.damage.get(event_index) else {
            return Ok(false);
        };
        if damage.remaining == 0 || damage.applied_applications.contains(&application) {
            return Ok(false);
        }
        let event = damage.spec.event.clone();
        if let DamageReplacementApplication::Modification(effect_id) = application {
            let Some(effect) = self
                .state
                .damage_modifications
                .iter()
                .find(|effect| effect.id == effect_id)
                .filter(|effect| self.damage_modification_applies(effect, &event))
            else {
                return Ok(false);
            };
            let source_label = effect.source_label.clone();
            let (modified, verb) = match effect.modification {
                DamageModification::Double => (damage.remaining.checked_mul(2), "doubles"),
                DamageModification::Plus(extra) => (damage.remaining.checked_add(extra), "raises"),
            };
            let modified = modified.ok_or(EngineError::DamageNumericRange("modified damage"))?;
            let damage = &mut batch.damage[event_index];
            damage.remaining = modified;
            damage.applied_applications.push(application);
            events.push(ev_log(format!(
                "{source_label} {verb} damage from {} to {modified}.",
                event.source.label
            )));
            return Ok(true);
        }
        if let DamageReplacementApplication::Protection(quality) = &application {
            if !self.protection_applications(&event).contains(quality) {
                return Ok(false);
            }
            let prevented = if self.state.damage_prevention_prohibitions.is_empty() {
                damage.remaining
            } else {
                0
            };
            let prevented_total = damage
                .prevented_total
                .checked_add(u64::from(prevented))
                .ok_or(EngineError::DamageNumericRange("prevented damage total"))?;
            let damage = &mut batch.damage[event_index];
            damage.remaining -= prevented;
            damage.prevented_total = prevented_total;
            let label = quality.label();
            damage.applied_applications.push(application);
            if prevented > 0 {
                events.push(ev_log(format!(
                    "{label} prevents {prevented} damage from {}.",
                    event.source.label
                )));
            }
            return Ok(true);
        }
        let DamageReplacementApplication::Effect(effect_id) = application else {
            unreachable!();
        };
        let Some(effect_index) = self
            .state
            .damage_prevention_effects
            .iter()
            .position(|effect| {
                effect.id == effect_id && self.prevention_effect_applies(effect, &event)
            })
        else {
            return Ok(false);
        };
        let unpreventable = !self.state.damage_prevention_prohibitions.is_empty();
        let application_attempted = damage.remaining;
        let effect = &mut self.state.damage_prevention_effects[effect_index];
        let finite_remaining = matches!(effect.amount, DamagePreventionAmount::Remaining(_));
        let prevented = if unpreventable {
            0
        } else {
            match effect.amount {
                DamagePreventionAmount::All => application_attempted,
                DamagePreventionAmount::AllButOne => application_attempted.saturating_sub(1),
                DamagePreventionAmount::FixedPerEvent(capacity)
                | DamagePreventionAmount::Remaining(capacity) => {
                    application_attempted.min(capacity)
                }
            }
        };
        let prevented_total = damage
            .prevented_total
            .checked_add(u64::from(prevented))
            .ok_or(EngineError::DamageNumericRange("prevented damage total"))?;
        if let DamagePreventionAmount::Remaining(remaining) = &mut effect.amount {
            *remaining -= prevented;
        }
        let source_label = effect.source_label.clone();
        let effect_source_id = effect.source_id;
        let additional_effect = effect.additional_effect;
        let exhausted = matches!(effect.amount, DamagePreventionAmount::Remaining(0));

        {
            let damage = &mut batch.damage[event_index];
            damage.remaining -= prevented;
            damage.prevented_total = prevented_total;
            damage.applied_applications.push(application);
            if finite_remaining && prevented > 0 {
                damage.prevention_debits.push((effect_id, prevented));
            }
            if prevented > 0 {
                events.push(ev_log(format!(
                    "{source_label} prevents {prevented} damage from {}.",
                    event.source.label
                )));
            }
        }
        if let Some(DamagePreventionAdditionalEffect::PutCounters { counter, basis }) =
            additional_effect
        {
            let amount = match basis {
                PreventionAmountBasis::Attempted => application_attempted,
                PreventionAmountBasis::Prevented => prevented,
            };
            if amount > 0 {
                if let DamageRecipient::Permanent(recipient) = event.recipient {
                    let recipient_label =
                        object_display_name(&self.state, self.registry, recipient);
                    let recipient_generation = self
                        .state
                        .zone_change_generation
                        .get(&recipient)
                        .copied()
                        .unwrap_or(0);
                    let actor = effect_source_id
                        .and_then(|source_id| self.controller_of(source_id))
                        .or_else(|| self.controller_of(recipient))
                        .unwrap_or(event.source.controller);
                    if let Some(placement) = self.proposed_object_counter_placement(
                        actor,
                        recipient,
                        [(counter, amount)],
                        super::continuous::CounterPlacementOrigin::Effect,
                    ) {
                        let damage = &mut batch.damage[event_index];
                        damage.counter_placement_proposals.push(placement);
                        damage
                            .additional_counter_logs
                            .push(DamageAdditionalCounterLog {
                                source_label: source_label.clone(),
                                recipient_object_id: recipient,
                                recipient_zone_change_generation: recipient_generation,
                                recipient_label,
                                counter,
                                count: amount,
                            });
                    }
                }
            }
        }
        if exhausted {
            self.state
                .damage_prevention_effects
                .retain(|effect| effect.id != effect_id);
        }
        Ok(true)
    }

    fn park_damage_replacement_choice(
        &mut self,
        completion: DamageBatchContinuation,
        mut batch: PendingDamageBatch,
        raw_candidates: Vec<(usize, DamageReplacementApplication, String)>,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let deciding_event = &batch.damage[raw_candidates[0].0].spec.event;
        let deciding_player = self
            .damage_affected_player(deciding_event)
            .unwrap_or_else(|| completion.fallback_controller());
        let source_object_id = completion.source_object_id(&batch);
        let mut applications = Vec::new();
        let mut candidates = Vec::new();
        let mut candidate_names = Vec::new();
        let mut candidate_effect_ids = Vec::new();
        let mut replacement_options = Vec::new();
        for (event_index, application, effect_label) in raw_candidates {
            let choice_id = self.state.next_replacement_application_id;
            self.state.next_replacement_application_id = choice_id.saturating_add(1);
            applications.push(DamageApplicationChoice {
                choice_id,
                application: application.clone(),
                event_index,
            });
            candidates.push(choice_id);
            candidate_effect_ids.push(match application {
                DamageReplacementApplication::Effect(effect_id) => effect_id,
                DamageReplacementApplication::Modification(effect_id) => effect_id,
                DamageReplacementApplication::Protection(_) => 0,
            });
            let damage = &batch.damage[event_index];
            let (source, description) = match application {
                DamageReplacementApplication::Effect(effect_id) => self
                    .state
                    .damage_prevention_effects
                    .iter()
                    .find(|effect| effect.id == effect_id)
                    .map(|effect| {
                        let mut description = match effect.amount {
                            DamagePreventionAmount::All => "Prevent all damage.".to_string(),
                            DamagePreventionAmount::AllButOne =>
                                "Prevent all but 1 of this damage.".to_string(),
                            DamagePreventionAmount::FixedPerEvent(amount) =>
                                format!("Prevent {amount} damage from this event."),
                            DamagePreventionAmount::Remaining(amount) =>
                                format!("Prevent the next {amount} damage."),
                        };
                        if let Some(DamagePreventionAdditionalEffect::PutCounters { counter, basis }) =
                            effect.additional_effect
                        {
                            let quantity = match basis {
                                PreventionAmountBasis::Attempted => "that would be dealt",
                                PreventionAmountBasis::Prevented => "prevented this way",
                            };
                            description.push_str(&format!(
                                " Put a {} counter on the affected permanent for each 1 damage {quantity}.",
                                counter.label()
                            ));
                        }
                        (effect.source_presentation.clone(), description)
                    })
                    .unwrap_or_else(|| (Default::default(), effect_label.clone())),
                DamageReplacementApplication::Modification(effect_id) => self
                    .state
                    .damage_modifications
                    .iter()
                    .find(|effect| effect.id == effect_id)
                    .map(|effect| {
                        (
                            effect.source_presentation.clone(),
                            match effect.modification {
                                DamageModification::Double => "Double this damage.".to_string(),
                                DamageModification::Plus(extra) => {
                                    format!("Add {extra} to this damage.")
                                }
                            },
                        )
                    })
                    .unwrap_or_else(|| (Default::default(), effect_label.clone())),
                DamageReplacementApplication::Protection(_) => {
                    let source = match damage.spec.event.recipient {
                        DamageRecipient::Permanent(object_id) => {
                            self.replacement_source_presentation(object_id)
                        }
                        DamageRecipient::Player(_) => Default::default(),
                    };
                    (source, format!("{effect_label}: Prevent all damage."))
                },
            };
            let recipient = match damage.spec.event.recipient {
                DamageRecipient::Player(player) => format!("player {player}"),
                DamageRecipient::Permanent(oid) => {
                    object_display_name(&self.state, self.registry, oid)
                }
            };
            let summary = format!(
                "{description} ({} damage from {} to {recipient}.)",
                damage.remaining, damage.spec.event.source.label
            );
            replacement_options.push(source.option(choice_id, summary.clone()));
            candidate_names.push(summary);
        }
        let prompt = "Choose the next damage replacement or prevention effect. Your choice applies immediately; then remaining effects are reevaluated.".to_string();
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: 0,
                    accepted_permanent_selections: Vec::new(),
                    candidate_token_identities: Vec::new(),
                    candidate_player_ids: Vec::new(),
                    deciding_player_id: deciding_player,
                    source_object_id,
                    prompt_text: prompt.clone(),
                    choice_kind: rv1::ChoiceKind::ReplacementEffect as i32,
                    candidate_object_ids: candidates.clone(),
                    candidate_card_ids: vec![String::new(); candidates.len()],
                    min: 1,
                    max: 1,
                    ordered: false,
                    candidate_names,
                    candidate_server_card_ids: Vec::new(),
                    candidate_selectable: Vec::new(),
                    unique_names: false,
                    public_reveal: None,
                    candidate_source_zones: Vec::new(),
                    replacement_options,
                    ..Default::default()
                },
            )),
        });
        events.push(ev_log(prompt.clone()));
        batch.applications = applications;
        self.state.pending_replacement_event =
            Some(super::replacement::PendingReplacementEvent::Damage(batch));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            deciding_player,
            PendingResolutionPresentation {
                source_object_id,
                candidates,
                min: 1,
                max: 1,
                ordered: false,
                prompt,
                choice_kind: rv1::ChoiceKind::ReplacementEffect,
                unique_names: false,
            },
            match completion {
                DamageBatchContinuation::Combat => {
                    ResolutionContinuation::CombatDamageReplacement {
                        effect_ids: candidate_effect_ids,
                    }
                }
                DamageBatchContinuation::Stack { stack } => {
                    ResolutionContinuation::DamageReplacement {
                        stack: *stack,
                        effect_ids: candidate_effect_ids,
                    }
                }
                DamageBatchContinuation::ManaAbility(resolution) => {
                    ResolutionContinuation::ManaAbilityDamageReplacement { resolution }
                }
            },
        ));
    }

    pub(crate) fn process_or_park_combat_damage(
        &mut self,
        event: DamageEvent,
        source_has_deathtouch: bool,
        source_has_lifelink: bool,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<(DamageResult, DamageEvent)>, EngineError> {
        self.process_prepared_combat_damage_batch(
            vec![DamageSpec {
                event,
                source_has_deathtouch,
                source_has_lifelink,
            }],
            events,
        )
        .map(|completed| {
            completed.and_then(|completed| {
                completed
                    .first()
                    .map(|damage| (damage.result, damage.spec.event.clone()))
            })
        })
    }

    pub(super) fn capture_combat_damage_source(&self, event: &mut DamageEvent) {
        let source = event.source.object_id;
        event.source.zone_change_generation = self.state.objects.contains_key(&source).then(|| {
            self.state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0)
        });
        event.source.wither = self.effective_has_keyword(source, Keyword::Wither);
        if let Some(controller) = self
            .state
            .objects
            .get(&source)
            .filter(|object| object.zone == Zone::Battlefield && object.phase_status.is_none())
            .and_then(|_| self.controller_of(source))
        {
            event.source.controller = controller;
        }
        if let Some(characteristics) = self.characteristics(source) {
            event.source.colors = characteristics.colors;
            event.source.types = characteristics.types;
            event.source.all_creature_types = characteristics.all_creature_types;
        }
    }

    fn combat_damage_occurrence(
        &self,
        event: &DamageEvent,
    ) -> Option<PendingCombatDamageOccurrence> {
        let combat = self.state.combat.as_ref()?;
        let attacker = if combat.attacking.contains(&event.source.object_id) {
            event.source.object_id
        } else if let DamageRecipient::Permanent(recipient) = event.recipient {
            recipient
        } else {
            return None;
        };
        let assignment = combat.attack_assignments.get(&attacker)?;
        Some(PendingCombatDamageOccurrence {
            attacker: assignment.attacker,
            recipient_generation: match event.recipient {
                DamageRecipient::Player(_) => None,
                DamageRecipient::Permanent(oid) => {
                    self.state.objects.contains_key(&oid).then(|| {
                        self.state
                            .zone_change_generation
                            .get(&oid)
                            .copied()
                            .unwrap_or(0)
                    })
                }
            },
        })
    }

    fn process_prepared_combat_damage_batch(
        &mut self,
        damage: Vec<DamageSpec>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<CompletedDamage>>, EngineError> {
        let pending = PendingDamageBatch {
            damage: damage
                .into_iter()
                .map(|mut spec| {
                    // Capture before any application, then retain unchanged through every choice.
                    self.capture_combat_damage_source(&mut spec.event);
                    PendingDamageEvent {
                        recipient_generation: self.damage_recipient_generation(&spec.event),
                        remaining: spec.event.amount,
                        prevented_total: 0,
                        combat: self.combat_damage_occurrence(&spec.event),
                        spec,
                        applied_applications: Vec::new(),
                        prevention_debits: Vec::new(),
                        counter_placement_proposals: Vec::new(),
                        additional_counter_logs: Vec::new(),
                    }
                })
                .collect(),
            applications: Vec::new(),
        };
        self.advance_or_park_damage_batch(pending, DamageBatchContinuation::Combat, events)
    }

    /// Preflight a simultaneous combat-damage batch. The legacy commit loop remains the fast path
    /// when there is no modified amount, Wither, or ordering decision. Damage replacements use the
    /// shared result pipeline; CR 616 ordering parks the whole batch before any damage is committed.
    pub(super) fn try_park_ordered_combat_damage(
        &mut self,
        combat: &CombatState,
        pass: super::combat::DamagePass,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<bool, EngineError> {
        let active = self.state.active_player_id();
        let mut damage = Vec::new();

        let mut push =
            |engine: &GameEngine, source: ObjectId, recipient: DamageRecipient, amount: u32| {
                if amount == 0 {
                    return;
                }
                let controller = engine
                    .state
                    .objects
                    .get(&source)
                    .map(|object| object.controller)
                    .unwrap_or(active);
                let mut event = DamageEvent::combat(
                    source,
                    controller,
                    object_display_name(&engine.state, engine.registry, source),
                    recipient,
                    amount,
                );
                engine.capture_combat_damage_source(&mut event);
                damage.push(DamageSpec {
                    event,
                    source_has_deathtouch: engine
                        .effective_has_keyword(source, Keyword::Deathtouch),
                    source_has_lifelink: engine.effective_has_keyword(source, Keyword::Lifelink),
                });
            };

        for &attacker in &combat.attacking {
            if self.state.objects.get(&attacker).map(|object| object.zone)
                != Some(Zone::Battlefield)
            {
                continue;
            }
            let attacker_participates =
                super::combat::object_participates_in_pass(self, combat, pass, attacker, true);
            let attacker_power = self.effective_power(attacker).unwrap_or(0);
            let has_trample = self.effective_has_keyword(attacker, Keyword::Trample);
            let blockers = combat
                .blockers
                .get(&attacker)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            if blockers.is_empty() {
                // CR 510.1c: a blocked creature with no creature left blocking it assigns no
                // combat damage, unless trample assigns it all to the defender (CR 702.19d).
                if attacker_participates && (has_trample || !combat.is_blocked(attacker)) {
                    if let Some(recipient) = self.combat_defender_recipient(combat, attacker) {
                        push(self, attacker, recipient, attacker_power);
                    }
                }
                continue;
            }

            for &blocker in blockers {
                let participates =
                    super::combat::object_participates_in_pass(self, combat, pass, blocker, false)
                        && self.state.objects.get(&blocker).map(|object| object.zone)
                            == Some(Zone::Battlefield);
                if participates {
                    push(
                        self,
                        blocker,
                        DamageRecipient::Permanent(attacker),
                        self.effective_power(blocker).unwrap_or(0),
                    );
                }
            }

            if !attacker_participates {
                continue;
            }
            if blockers.len() == 1 && !has_trample {
                push(
                    self,
                    attacker,
                    DamageRecipient::Permanent(blockers[0]),
                    attacker_power,
                );
            } else {
                let assignments =
                    combat
                        .damage_assignments
                        .get(&attacker)
                        .ok_or(EngineError::Illegal(
                            "combat damage assignments missing for multiply-blocked attacker",
                        ))?;
                for &(blocker, amount) in assignments {
                    push(self, attacker, DamageRecipient::Permanent(blocker), amount);
                }
                let player_damage = combat
                    .trample_player_damage
                    .get(&attacker)
                    .copied()
                    .unwrap_or(0);
                if let Some(recipient) = self.combat_defender_recipient(combat, attacker) {
                    push(self, attacker, recipient, player_damage);
                }
            }
        }

        if !self.damage_batch_needs_ordering(&damage)
            && !damage
                .iter()
                .any(|d| self.effective_has_keyword(d.event.source.object_id, Keyword::Wither))
        {
            return Ok(false);
        }
        let completed = self.process_prepared_combat_damage_batch(damage, events)?;
        if let Some(completed) = completed {
            self.commit_completed_damage_batch(&completed, events)?;
        }
        Ok(true)
    }

    fn combat_damage_occurrence_survives(&self, damage: &PendingDamageEvent) -> bool {
        let Some(original) = &damage.combat else {
            return false;
        };
        let event = &damage.spec.event;
        let current_permanent = |oid, generation| {
            self.state.objects.get(&oid).is_some_and(|object| {
                object.zone == Zone::Battlefield && object.phase_status.is_none()
            }) && Some(
                self.state
                    .zone_change_generation
                    .get(&oid)
                    .copied()
                    .unwrap_or(0),
            ) == generation
        };
        if !current_permanent(event.source.object_id, event.source.zone_change_generation)
            || !current_permanent(
                original.attacker.object_id,
                Some(original.attacker.zone_change_generation),
            )
        {
            return false;
        }
        match event.recipient {
            DamageRecipient::Player(player) => {
                if self
                    .state
                    .player_idx(player)
                    .is_none_or(|index| self.state.players[index].has_lost)
                {
                    return false;
                }
            }
            DamageRecipient::Permanent(oid) => {
                if !current_permanent(oid, original.recipient_generation) {
                    return false;
                }
            }
        }
        let Some(combat) = &self.state.combat else {
            return false;
        };
        let attacker = original.attacker.object_id;
        let Some(assignment) = combat.attack_assignments.get(&attacker) else {
            return false;
        };
        if assignment.attacker != original.attacker
            || !combat.attacking.contains(&attacker)
            || self
                .state
                .player_idx(assignment.defending_player)
                .is_none_or(|index| self.state.players[index].has_lost)
        {
            return false;
        }
        let blockers = combat
            .blockers
            .get(&attacker)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if event.source.object_id == attacker {
            match (event.recipient, assignment.defender) {
                (DamageRecipient::Player(player), CombatDefenderTarget::Player(defender)) => {
                    player == defender
                }
                (DamageRecipient::Permanent(oid), _) if blockers.contains(&oid) => true,
                (DamageRecipient::Permanent(oid), CombatDefenderTarget::Permanent(defender)) => {
                    oid == defender.object_id
                        && original.recipient_generation == Some(defender.zone_change_generation)
                }
                _ => false,
            }
        } else {
            blockers.contains(&event.source.object_id)
                && event.recipient == DamageRecipient::Permanent(attacker)
        }
    }

    fn damage_recipient_generation(&self, event: &DamageEvent) -> Option<u64> {
        match event.recipient {
            DamageRecipient::Player(_) => None,
            DamageRecipient::Permanent(oid) => Some(
                self.state
                    .zone_change_generation
                    .get(&oid)
                    .copied()
                    .unwrap_or(0),
            ),
        }
    }

    fn stack_damage_occurrence_survives(&self, damage: &PendingDamageEvent) -> bool {
        match damage.spec.event.recipient {
            DamageRecipient::Player(player) => self
                .state
                .player_idx(player)
                .is_some_and(|index| !self.state.players[index].has_lost),
            DamageRecipient::Permanent(oid) => {
                self.state.objects.get(&oid).is_some_and(|object| {
                    object.zone == Zone::Battlefield && object.phase_status.is_none()
                }) && self.damage_recipient_generation(&damage.spec.event)
                    == damage.recipient_generation
            }
        }
    }

    /// Reconcile recipients without cancelling independently owed damage from an absent source.
    pub(super) fn refresh_damage_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(pending) = self.state.pending_resolution.clone() else {
            return Ok(());
        };
        let completion = match &pending.continuation {
            ResolutionContinuation::CombatDamageReplacement { .. } => {
                DamageBatchContinuation::Combat
            }
            ResolutionContinuation::DamageReplacement { stack, .. } => {
                DamageBatchContinuation::Stack {
                    stack: Box::new(stack.clone()),
                }
            }
            ResolutionContinuation::ManaAbilityDamageReplacement { resolution } => {
                DamageBatchContinuation::ManaAbility(resolution.clone())
            }
            _ => return Ok(()),
        };
        let Some(super::replacement::PendingReplacementEvent::Damage(mut batch)) =
            self.state.pending_replacement_event.take()
        else {
            return Err(EngineError::Illegal("damage continuation has no batch"));
        };
        let mut indices = Vec::with_capacity(batch.damage.len());
        let mut retained = Vec::new();
        for damage in std::mem::take(&mut batch.damage) {
            let survives = match completion {
                DamageBatchContinuation::Combat => self.combat_damage_occurrence_survives(&damage),
                _ => self.stack_damage_occurrence_survives(&damage),
            };
            if survives {
                indices.push(Some(retained.len()));
                retained.push(damage);
            } else {
                indices.push(None);
            }
        }
        batch.damage = retained;
        batch.applications.retain_mut(|application| {
            let Some(index) = indices[application.event_index] else {
                return false;
            };
            application.event_index = index;
            true
        });
        let old_applications = batch.applications.clone();
        self.state.pending_resolution = None;
        match self.advance_damage_batch(batch, events)? {
            DamageBatchProgress::NeedsChoice {
                mut batch,
                raw_candidates,
            } => {
                let deciding_player =
                    self.damage_affected_player(&batch.damage[raw_candidates[0].0].spec.event);
                let same_published_candidates = old_applications.len()
                    == pending.presentation.candidates.len()
                    && old_applications
                        .iter()
                        .all(|old| pending.presentation.candidates.contains(&old.choice_id));
                let same_pairs = same_published_candidates
                    && old_applications.len() == raw_candidates.len()
                    && old_applications.iter().all(|old| {
                        raw_candidates.iter().any(|(index, application, _)| {
                            *index == old.event_index && *application == old.application
                        })
                    });
                let same_anchor = batch.damage.iter().any(|damage| {
                    damage.spec.event.source.object_id == pending.presentation.source_object_id
                });
                if deciding_player == Some(pending.deciding_player) && same_pairs && same_anchor {
                    batch.applications = old_applications;
                    self.state.pending_replacement_event =
                        Some(super::replacement::PendingReplacementEvent::Damage(batch));
                    self.state.pending_resolution = Some(pending);
                } else {
                    self.park_damage_replacement_choice(completion, batch, raw_candidates, events);
                }
            }
            DamageBatchProgress::NeedsCounterChoice {
                batch,
                damage_event_index,
                counter_batch,
                candidates,
            } => {
                if matches!(completion, DamageBatchContinuation::Combat) {
                    self.state.combat_damage_priority_pending = true;
                }
                self.park_damage_counter_replacement_choice(
                    completion,
                    batch,
                    damage_event_index,
                    counter_batch,
                    candidates,
                    events,
                );
            }
            DamageBatchProgress::Complete(completed) => match completion {
                DamageBatchContinuation::Combat => {
                    self.commit_completed_damage_batch(&completed, events)?;
                    self.state.combat_damage_priority_pending = true
                }
                DamageBatchContinuation::Stack { stack } => {
                    self.commit_completed_damage_batch(&completed, events)?;
                    let receipt = self.parked_damage_completion(&stack, &completed);
                    let completed =
                        self.resume_parked_stack_with_completion(*stack, receipt, Vec::new())?;
                    events.extend(completed.events);
                }
                completion @ DamageBatchContinuation::ManaAbility { .. } => {
                    let damage_triggers =
                        self.commit_completed_damage_batch_collecting_triggers(&completed, events)?;
                    let finished = self.finish_damage_batch_continuation(
                        completion,
                        &completed,
                        damage_triggers,
                        std::mem::take(events),
                    )?;
                    events.extend(finished.events);
                }
            },
        }
        Ok(())
    }

    pub(crate) fn finish_damage_replacement_choice(
        &mut self,
        pending: PendingResolution,
        chosen_application_id: u32,
    ) -> Result<RuledEventBatch, EngineError> {
        let mut completion = match &pending.continuation {
            ResolutionContinuation::CombatDamageReplacement { .. } => {
                DamageBatchContinuation::Combat
            }
            ResolutionContinuation::DamageReplacement { stack, .. } => {
                DamageBatchContinuation::Stack {
                    stack: Box::new(stack.clone()),
                }
            }
            ResolutionContinuation::ManaAbilityDamageReplacement { resolution } => {
                DamageBatchContinuation::ManaAbility(resolution.clone())
            }
            _ => {
                return Err(EngineError::Illegal(
                    "damage-replacement continuation missing",
                ))
            }
        };
        let Some(pending_event) = self.state.pending_replacement_event.take() else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("damage-replacement choice is stale"));
        };
        let mut batch = match pending_event {
            super::replacement::PendingReplacementEvent::Damage(batch) => batch,
            other => {
                self.state.pending_replacement_event = Some(other);
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal("damage-replacement choice is stale"));
            }
        };
        let Some(application) = batch
            .applications
            .iter()
            .find(|application| application.choice_id == chosen_application_id)
            .cloned()
        else {
            self.state.pending_replacement_event =
                Some(super::replacement::PendingReplacementEvent::Damage(batch));
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "damage-replacement application is stale",
            ));
        };
        let mut events = Vec::new();
        let prior_counter_proposal_count = batch
            .damage
            .get(application.event_index)
            .map(|damage| damage.counter_placement_proposals.len())
            .unwrap_or(0);
        if !self.apply_damage_replacement_application(
            &mut batch,
            application.event_index,
            application.application,
            &mut events,
        )? {
            self.state.pending_replacement_event =
                Some(super::replacement::PendingReplacementEvent::Damage(batch));
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "damage-replacement effect is no longer active",
            ));
        }
        if let Some((counter_batch, candidates)) = self
            .plan_prevention_counter_placement_after_application(
                &mut batch,
                application.event_index,
                prior_counter_proposal_count,
            )?
        {
            self.suspend_mana_ability_payment(&mut completion);
            if matches!(completion, DamageBatchContinuation::Combat) {
                self.state.combat_damage_priority_pending = true;
            }
            self.park_damage_counter_replacement_choice(
                completion,
                batch,
                application.event_index,
                counter_batch,
                candidates,
                &mut events,
            );
            return Ok(finish_with_events(self, events));
        }
        let Some(completed) =
            self.advance_or_park_damage_batch(batch, completion.clone(), &mut events)?
        else {
            return Ok(finish_with_events(self, events));
        };
        let damage_triggers =
            self.commit_completed_damage_batch_collecting_triggers(&completed, &mut events)?;
        self.finish_damage_batch_continuation(completion, &completed, damage_triggers, events)
    }

    pub(super) fn finish_counter_replaced_damage_batch(
        &mut self,
        mut completed: Vec<CompletedDamage>,
        continuation: DamageBatchContinuation,
        counter_placements: Vec<crate::state::CounterPlacementReceipt>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        Self::attach_counter_placement_receipts(&mut completed, counter_placements);
        let damage_triggers =
            self.commit_completed_damage_batch_collecting_triggers(&completed, events)?;
        self.finish_damage_batch_continuation(
            continuation,
            &completed,
            damage_triggers,
            std::mem::take(events),
        )
    }

    pub(super) fn finish_prevention_counter_replacement(
        &mut self,
        mut damage_batch: PendingDamageBatch,
        damage_event_index: usize,
        continuation: DamageBatchContinuation,
        placements: Vec<super::replacement::ProposedCounterPlacement>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let [placement] = placements.as_slice() else {
            return Err(EngineError::Illegal(
                "damage-prevention counter replacement must resolve one placement",
            ));
        };
        let Some(damage) = damage_batch.damage.get_mut(damage_event_index) else {
            return Err(EngineError::Illegal(
                "damage-prevention counter replacement lost its damage event",
            ));
        };
        damage.counter_placement_proposals.push(placement.clone());
        let Some(completed) =
            self.advance_or_park_damage_batch(damage_batch, continuation.clone(), events)?
        else {
            return Ok(finish_with_events(self, std::mem::take(events)));
        };
        let damage_triggers =
            self.commit_completed_damage_batch_collecting_triggers(&completed, events)?;
        self.finish_damage_batch_continuation(
            continuation,
            &completed,
            damage_triggers,
            std::mem::take(events),
        )
    }

    fn finish_damage_batch_continuation(
        &mut self,
        completion: DamageBatchContinuation,
        completed: &[CompletedDamage],
        damage_triggers: Vec<super::triggers::CollectedTrigger>,
        events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        match completion {
            DamageBatchContinuation::Combat => {
                self.state.combat_damage_priority_pending = true;
                Ok(finish_with_events(self, events))
            }
            DamageBatchContinuation::Stack { stack } => {
                let receipt = self.parked_damage_completion(&stack, completed);
                self.resume_parked_stack_with_completion(*stack, receipt, events)
            }
            DamageBatchContinuation::ManaAbility(resolution) => {
                self.record_attack_mana_damage_results(
                    resolution.player,
                    resolution.source_object_id,
                    completed,
                    damage_triggers,
                );
                let mut events = events;
                self.continue_mana_ability_resolution(*resolution, &mut events)?;
                Ok(finish_with_events(self, events))
            }
        }
    }

    pub(crate) fn commit_damage_result(
        &mut self,
        event: &DamageEvent,
        result: DamageResult,
        source_has_deathtouch: bool,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<u32, EngineError> {
        match event.recipient {
            DamageRecipient::Player(player) => {
                let Some(index) = self.state.player_idx(player) else {
                    return Ok(0);
                };
                if self.state.players[index].has_lost {
                    return Ok(0);
                }
                let delta = super::life_numeric::loss_delta(result.dealt)?;
                super::history::commit_life_change_checked(&mut self.state, index, delta)?;
                self.record_commander_damage(event, result.dealt);
                events.push(rv1::RuledEvent {
                    ev: Some(rv1::ruled_event::Ev::LifeChanged(rv1::LifeChanged {
                        player_id: player,
                        new_total: self.state.players[index].life,
                        delta,
                    })),
                });
                if result.dealt > 0 {
                    events.push(ev_log(format!(
                        "{} deals {} damage to P{player}",
                        event.source.label, result.dealt
                    )));
                }
                Ok(result.dealt)
            }
            DamageRecipient::Permanent(permanent) => {
                let label = object_display_name(&self.state, self.registry, permanent);
                let Some(characteristics) = self.characteristics(permanent) else {
                    return Ok(0);
                };
                let is_creature = characteristics.is_creature();
                let is_planeswalker = characteristics.has_type("Planeswalker");
                let is_battle = characteristics.has_type("Battle");
                let Some(object) = self.state.objects.get(&permanent) else {
                    return Ok(0);
                };
                if object.zone != Zone::Battlefield
                    || object.phase_status.is_some()
                    || !(is_creature || is_planeswalker || is_battle)
                {
                    return Ok(0);
                }
                let was_defended = object.counter_count(CounterKind::Defense) > 0;
                let marked_damage = if is_creature && !event.source.wither {
                    Some(
                        object
                            .damage
                            .checked_add(result.dealt)
                            .ok_or(EngineError::DamageNumericRange("marked damage total"))?,
                    )
                } else {
                    None
                };
                let Some(object) = self.state.objects.get_mut(&permanent) else {
                    return Ok(0);
                };
                if is_creature {
                    if let Some(marked_damage) = marked_damage {
                        object.damage = marked_damage;
                    }
                    if source_has_deathtouch && result.dealt > 0 {
                        object.deathtouch_damage = true;
                    }
                }
                if is_planeswalker {
                    let loyalty = object.counter_count(CounterKind::Loyalty);
                    object.set_counter(CounterKind::Loyalty, loyalty.saturating_sub(result.dealt));
                }
                if is_battle {
                    let defense = object.counter_count(CounterKind::Defense);
                    object.set_counter(CounterKind::Defense, defense.saturating_sub(result.dealt));
                }
                if result.dealt > 0 {
                    events.push(ev_log(format!(
                        "{} deals {} damage to {label}",
                        event.source.label, result.dealt
                    )));
                }
                let defeated_siege = is_battle
                    && was_defended
                    && object.counter_count(CounterKind::Defense) == 0
                    && characteristics.has_type("Siege");
                let _ = object;
                if defeated_siege {
                    self.stage_siege_defeat_trigger(permanent);
                }
                Ok(result.dealt)
            }
        }
    }

    pub(crate) fn commit_completed_damage_batch(
        &mut self,
        completed: &[CompletedDamage],
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        self.commit_completed_damage_batch_internal(completed, events, None)
            .map(|_| ())
    }

    fn commit_completed_damage_batch_collecting_triggers(
        &mut self,
        completed: &[CompletedDamage],
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Vec<super::triggers::CollectedTrigger>, EngineError> {
        self.commit_completed_damage_batch_internal(completed, events, None)
    }

    pub(super) fn reapply_completed_damage_batch_with_triggers(
        &mut self,
        completed: &[CompletedDamage],
        trigger_snapshot: &[super::triggers::CollectedTrigger],
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        self.commit_completed_damage_batch_internal(completed, events, Some(trigger_snapshot))
            .map(|_| ())
    }

    fn commit_completed_damage_batch_internal(
        &mut self,
        completed: &[CompletedDamage],
        events: &mut Vec<rv1::RuledEvent>,
        replay_trigger_snapshot: Option<&[super::triggers::CollectedTrigger]>,
    ) -> Result<Vec<super::triggers::CollectedTrigger>, EngineError> {
        let mut lifelink_by_source: BTreeMap<(ObjectId, PlayerId), u32> = BTreeMap::new();
        for log in completed
            .iter()
            .flat_map(|damage| &damage.additional_counter_logs)
        {
            let committed = completed
                .iter()
                .flat_map(|damage| &damage.counter_placements)
                .any(|placement| {
                    placement.object.object_id == log.recipient_object_id
                        && placement.object.zone_change_generation
                            == log.recipient_zone_change_generation
                        && placement.counter == log.counter
                });
            if committed {
                events.push(ev_log(format!(
                    "{} puts {} {} counter(s) on {}.",
                    log.source_label,
                    log.count,
                    log.counter.label(),
                    log.recipient_label,
                )));
            }
        }
        let mut trigger_events = completed
            .iter()
            .flat_map(|damage| damage.counter_placements.iter())
            .filter_map(|placement| {
                let object = self.state.objects.get(&placement.object.object_id)?;
                let current_generation = self
                    .state
                    .zone_change_generation
                    .get(&placement.object.object_id)
                    .copied()
                    .unwrap_or(0);
                if object.zone != Zone::Battlefield
                    || current_generation != placement.object.zone_change_generation
                {
                    return None;
                }
                (placement.after > placement.before).then_some(GameEvent::CountersPlaced {
                    object: placement.object,
                    kind: placement.counter,
                    before: placement.before,
                    after: placement.after,
                    read_ahead_entry: false,
                })
            })
            .collect::<Vec<_>>();
        for damage in completed {
            let recipient_is_current = match damage.spec.event.recipient {
                DamageRecipient::Player(_) => true,
                DamageRecipient::Permanent(recipient) => {
                    damage.recipient_generation.is_none_or(|generation| {
                        self.state
                            .zone_change_generation
                            .get(&recipient)
                            .copied()
                            .unwrap_or(0)
                            == generation
                            && self
                                .state
                                .objects
                                .get(&recipient)
                                .is_some_and(|object| object.zone == Zone::Battlefield)
                    })
                }
            };
            let dealt = if recipient_is_current {
                self.commit_damage_result(
                    &damage.spec.event,
                    damage.result,
                    damage.spec.source_has_deathtouch,
                    events,
                )?
            } else {
                0
            };
            if dealt == 0 {
                continue;
            }
            if damage.spec.source_has_lifelink {
                let total = lifelink_by_source
                    .entry((
                        damage.spec.event.source.object_id,
                        damage.spec.event.source.controller,
                    ))
                    .or_insert(0);
                *total = total
                    .checked_add(dealt)
                    .ok_or(EngineError::LifeNumericRange("lifelink source sum"))?;
            }
            let mut event = damage.spec.event.clone();
            event.amount = dealt;
            trigger_events.push(GameEvent::DamageDealt { event });
        }
        let lifelink_gains = lifelink_by_source
            .into_iter()
            .map(|((_, controller), dealt)| (controller, dealt))
            .collect::<Vec<_>>();
        trigger_events.extend(super::resolution::life::apply_simultaneous_life_gains(
            self,
            events,
            &lifelink_gains,
            "lifelink",
        )?);
        if let Some(snapshot) = replay_trigger_snapshot {
            self.refresh_enduring_story_designations();
            self.reconcile_combat_characteristics(events);
            self.record_committed_events(&trigger_events);
            self.stage_triggers(snapshot.to_vec());
            Ok(snapshot.to_vec())
        } else {
            Ok(self.fire_triggers_collecting(&trigger_events, events))
        }
    }

    pub(crate) fn add_damage_prevention(
        &mut self,
        source: Option<&StackItem>,
        source_label: impl Into<String>,
        scope: DamagePreventionScope,
        amount: DamagePreventionAmount,
    ) -> u32 {
        self.add_classified_damage_prevention(
            source,
            source_label,
            scope,
            PreventedDamageClass::Any,
            amount,
        )
    }

    /// Adds a until-end-of-turn prevention effect limited to one damage class (CR 510.2 /
    /// 120.2), such as Fog's combat-only prevention.
    pub(crate) fn add_classified_damage_prevention(
        &mut self,
        source: Option<&StackItem>,
        source_label: impl Into<String>,
        scope: DamagePreventionScope,
        damage: PreventedDamageClass,
        amount: DamagePreventionAmount,
    ) -> u32 {
        let id = self.state.next_damage_prevention_effect_id;
        self.state.next_damage_prevention_effect_id = id.saturating_add(1);
        let source_presentation = source
            .map(|item| self.replacement_stack_source_presentation(item))
            .unwrap_or_default();
        self.state
            .damage_prevention_effects
            .push(ActiveDamagePrevention {
                id,
                static_origin: None,
                source_id: source.map(|item| item.id),
                source_label: source_label.into(),
                source_presentation,
                scope,
                damage,
                amount,
                duration: EffectDuration::UntilEndOfTurn,
                additional_effect: None,
            });
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CR 120.10: excess past what is lethal now, with deathtouch, marked damage and several
    /// sources at once.
    #[test]
    fn excess_damage_is_measured_against_what_the_permanent_can_still_take() {
        let decks = Some(vec![vec!["plains".into(); 7], vec!["plains".into(); 7]]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            326_200,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let bear = move_bear_to_battlefield(&mut engine);
        engine.state.objects.get_mut(&bear).unwrap().card_id = "grizzly_bears".into();
        let excess = |engine: &GameEngine, events: &[(u32, bool)]| {
            let mut completed: Vec<_> = events
                .iter()
                .map(|&(amount, deathtouch)| CompletedDamage {
                    spec: DamageSpec {
                        event: DamageEvent::noncombat(
                            bear,
                            0,
                            "excess",
                            DamageRecipient::Permanent(bear),
                            amount,
                        ),
                        source_has_deathtouch: deathtouch,
                        source_has_lifelink: false,
                    },
                    result: DamageResult {
                        attempted: amount,
                        dealt: amount,
                        prevented: 0,
                    },
                    recipient_generation: None,
                    prevention_debits: Vec::new(),
                    counter_placements: Vec::new(),
                    counter_placement_proposals: Vec::new(),
                    additional_counter_logs: Vec::new(),
                    excess: 0,
                    recipient_was_creature: false,
                })
                .collect();
            engine.assign_excess_damage(&mut completed);
            completed.iter().map(|d| d.excess).collect::<Vec<_>>()
        };
        assert_eq!(excess(&engine, &[(5, false)]), [3]);
        assert_eq!(excess(&engine, &[(2, false)]), [0]);
        assert_eq!(excess(&engine, &[(5, true)]), [4]);
        assert_eq!(excess(&engine, &[(0, true)]), [0]);
        assert_eq!(excess(&engine, &[(1, false), (3, false)]), [0, 2]);
        assert_eq!(excess(&engine, &[(3, false), (2, true)]), [1, 2]);
        engine.state.objects.get_mut(&bear).unwrap().damage = 1;
        assert_eq!(excess(&engine, &[(5, false)]), [4]);
        assert_eq!(excess(&engine, &[(5, true)]), [4]);
    }

    #[test]
    fn pending_stack_damage_is_cancelled_when_permanent_phases_out() {
        let decks = Some(vec![vec!["plains".into(); 7], vec!["plains".into(); 7]]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_100,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let recipient = move_bear_to_battlefield(&mut engine);
        let generation = engine
            .state
            .zone_change_generation
            .get(&recipient)
            .copied()
            .unwrap_or(0);
        let damage = PendingDamageEvent {
            spec: DamageSpec {
                event: DamageEvent::noncombat(
                    recipient,
                    0,
                    "phased target damage",
                    DamageRecipient::Permanent(recipient),
                    1,
                ),
                source_has_deathtouch: false,
                source_has_lifelink: false,
            },
            remaining: 1,
            prevented_total: 0,
            applied_applications: Vec::new(),
            prevention_debits: Vec::new(),
            counter_placement_proposals: Vec::new(),
            additional_counter_logs: Vec::new(),
            combat: None,
            recipient_generation: Some(generation),
        };

        assert!(engine.stack_damage_occurrence_survives(&damage));
        engine
            .state
            .objects
            .get_mut(&recipient)
            .unwrap()
            .phase_status = Some(crate::state::PhasedOutStatus {
            phase_out_under: 0,
            phase_in_due_after_departed_turn: false,
            phase_in_with: None,
            direct_attachment_snapshot: None,
        });
        assert!(
            !engine.stack_damage_occurrence_survives(&damage),
            "phased-out permanent is no longer a pending damage recipient"
        );
    }

    #[test]
    fn prevention_counter_replacement_is_ordered_before_the_remaining_simultaneous_damage() {
        let decks = Some(vec![vec!["plains".into(); 7], vec!["plains".into(); 7]]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_101,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let anti_venom = move_bear_to_battlefield(&mut engine);
        engine.state.objects.get_mut(&anti_venom).unwrap().card_id =
            "anti-venom,_horrifying_healer".into();
        engine.emit_static_abilities_on_enter(anti_venom);
        let laezel = move_bear_to_battlefield(&mut engine);
        engine.state.objects.get_mut(&laezel).unwrap().card_id =
            "laezel,_vlaakiths_champion".into();
        engine.emit_static_abilities_on_enter(laezel);
        assert_eq!(engine.active_static_abilities(laezel).len(), 1);
        assert_eq!(engine.controller_of(laezel), Some(0));
        for _ in 0..2 {
            let doubling_season = move_bear_to_battlefield(&mut engine);
            engine
                .state
                .objects
                .get_mut(&doubling_season)
                .unwrap()
                .card_id = "doubling_season".into();
            engine.emit_static_abilities_on_enter(doubling_season);
            assert_eq!(engine.active_static_abilities(doubling_season).len(), 2);
        }
        let other_recipient = move_bear_to_battlefield(&mut engine);
        engine
            .state
            .objects
            .get_mut(&other_recipient)
            .unwrap()
            .card_id = "grizzly_bears".into();
        let source = move_bear_to_battlefield(&mut engine);
        engine.state.objects.get_mut(&source).unwrap().card_id = "grizzly_bears".into();
        let doubler_id = 99_001;
        engine
            .state
            .damage_modifications
            .push(ActiveDamageModification {
                id: doubler_id,
                static_origin: None,
                source_id: None,
                source_label: "simultaneous damage doubler".into(),
                source_presentation: Default::default(),
                sources: DamageSourceScope::AnySource,
                recipients: DamageRecipientScope::Any,
                modification: DamageModification::Double,
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
            });
        engine.add_damage_prevention(
            None,
            "second-recipient shield",
            DamagePreventionScope::Recipient(other_recipient),
            DamagePreventionAmount::All,
        );

        let prevention_id = engine
            .state
            .damage_prevention_effects
            .iter()
            .find(|effect| effect.source_id == Some(anti_venom))
            .expect("Anti-Venom prevention effect")
            .id;
        assert_eq!(engine.controller_of(anti_venom), Some(0));
        assert!(engine.characteristics(anti_venom).unwrap().is_creature());
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let mut item = source_item(source, source_generation);
        item.card_id = "grizzly_bears".into();
        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![
                    DamageSpec {
                        event: DamageEvent::noncombat(
                            source,
                            0,
                            "simultaneous source",
                            DamageRecipient::Permanent(anti_venom),
                            2,
                        ),
                        source_has_deathtouch: false,
                        source_has_lifelink: false,
                    },
                    DamageSpec {
                        event: DamageEvent::noncombat(
                            source,
                            0,
                            "simultaneous source",
                            DamageRecipient::Permanent(other_recipient),
                            2,
                        ),
                        source_has_deathtouch: false,
                        source_has_lifelink: false,
                    },
                ],
                &mut Vec::new(),
            )
            .unwrap()
            .is_none());

        let Some(super::super::replacement::PendingReplacementEvent::Damage(batch)) =
            engine.state.pending_replacement_event.as_ref()
        else {
            panic!("initial simultaneous damage replacement choice");
        };
        let selected = batch
            .applications
            .iter()
            .find(|application| {
                application.event_index == 0
                    && application.application
                        == DamageReplacementApplication::Effect(prevention_id)
            })
            .expect("Anti-Venom prevention is one of the initial choices")
            .choice_id;
        let pending = engine.state.pending_resolution.take().expect("choice");
        engine
            .finish_damage_replacement_choice(pending, selected)
            .expect("apply Anti-Venom before its contained counter event");

        let Some(super::super::replacement::PendingReplacementEvent::Counters(_)) =
            engine.state.pending_replacement_event.as_ref()
        else {
            panic!("contained counter replacement choice precedes later damage choices");
        };
        let pending = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("counter choice");
        assert!(matches!(
            &pending.continuation,
            crate::state::ResolutionContinuation::CounterReplacement {
                completion: crate::state::CounterPlacementCompletion::DamageReplacement { .. },
                ..
            }
        ));
        assert_eq!(
            engine.state.objects[&anti_venom].counter_count(CounterKind::PlusOnePlusOne),
            0
        );
        assert_eq!(engine.state.objects[&anti_venom].damage, 0);
        assert_eq!(engine.state.objects[&other_recipient].damage, 0);

        while matches!(
            engine.state.pending_replacement_event,
            Some(super::super::replacement::PendingReplacementEvent::Counters(_))
        ) {
            let pending = engine
                .state
                .pending_resolution
                .take()
                .expect("nested choice");
            let selected = pending.presentation.candidates[0];
            engine
                .finish_counter_replacement_choice(pending, selected)
                .expect("finish the contained counter replacement");
            assert_eq!(
                engine.state.objects[&anti_venom].counter_count(CounterKind::PlusOnePlusOne),
                0,
                "counter values stay staged while another damage replacement remains"
            );
            assert_eq!(engine.state.objects[&anti_venom].damage, 0);
            assert_eq!(engine.state.objects[&other_recipient].damage, 0);
        }
        assert!(matches!(
            engine.state.pending_replacement_event,
            Some(super::super::replacement::PendingReplacementEvent::Damage(
                _
            ))
        ));
        assert!(engine.state.pending_resolution.is_some());
        assert!(engine
            .state
            .damage_modifications
            .iter()
            .any(|effect| effect.id == doubler_id));
    }

    /// Issue #409: damage class is a filter orthogonal to the protected subject. `Combat`
    /// is Diamond Weapon / Seraph of the Sword; `Noncombat` with an "other creatures you
    /// control" scope is Tajic, Legion's Edge and Crystal Barricade (CR 120.2a-b / 510.2).
    #[test]
    fn static_prevention_damage_class_filters_combat_and_noncombat_for_each_subject() {
        fn applies(engine: &GameEngine, recipient: ObjectId, combat: bool) -> bool {
            let event = if combat {
                DamageEvent::combat(
                    99,
                    1,
                    "Opposing Source",
                    DamageRecipient::Permanent(recipient),
                    2,
                )
            } else {
                DamageEvent::noncombat(
                    99,
                    1,
                    "Opposing Source",
                    DamageRecipient::Permanent(recipient),
                    2,
                )
            };
            engine
                .state
                .damage_prevention_effects
                .iter()
                .any(|effect| engine.prevention_effect_applies(effect, &event))
        }
        let cases = [
            ("Source", "Any", true, true, false, false),
            ("Source", "Combat", true, false, false, false),
            ("Source", "Noncombat", false, true, false, false),
            (
                "Creatures((controller: Some(YouControl), exclude_self: true))",
                "Combat",
                false,
                false,
                true,
                false,
            ),
            (
                "Creatures((controller: Some(YouControl), exclude_self: true))",
                "Noncombat",
                false,
                false,
                false,
                true,
            ),
        ];
        for (subject, class, self_combat, self_noncombat, other_combat, other_noncombat) in cases {
            let (mut engine, source) = damage_doubler_engine(&format!(
                r#"(ability_id: "prevent", presentation: Fallback,
                    definition: PreventDamage(subject: {subject}, amount: All, damage: {class}))"#
            ));
            let other =
                move_fixture_source_to_battlefield(&mut engine, "plain_creature_fixture", 0);
            assert_eq!(engine.state.damage_prevention_effects.len(), 1);
            let label = format!("{subject}/{class}");
            assert_eq!(
                applies(&engine, source, true),
                self_combat,
                "{label} self combat"
            );
            assert_eq!(
                applies(&engine, source, false),
                self_noncombat,
                "{label} self noncombat"
            );
            assert_eq!(
                applies(&engine, other, true),
                other_combat,
                "{label} other combat"
            );
            assert_eq!(
                applies(&engine, other, false),
                other_noncombat,
                "{label} other noncombat"
            );
        }
    }

    #[test]
    fn controlled_creature_damage_doubler_replaces_noncombat_damage() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
        );
        assert_eq!(engine.state.damage_modifications.len(), 1);

        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let mut item = source_item(source, generation);
        item.card_id = "damage_doubler_fixture".into();
        let completed = engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Player(1),
                        3,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("damage batch processes")
            .expect("unprevented replacement completes immediately");

        assert_eq!(completed[0].result.attempted, 3);
        assert_eq!(completed[0].result.dealt, 6);
        assert_eq!(completed[0].result.prevented, 0);
        engine
            .commit_completed_damage_batch(&completed, &mut Vec::new())
            .expect("damage commits");
        assert_eq!(engine.state.players[1].life, 14);
    }

    #[test]
    fn damage_doubler_follows_its_current_controller_and_stops_when_suppressed() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
        );
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer2Control {
                controller: ControllerReference::Fixed(1),
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });

        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let mut item = source_item(source, generation);
        item.card_id = "damage_doubler_fixture".into();
        let controlled = engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        1,
                        "Damage Doubler Fixture",
                        DamageRecipient::Player(0),
                        3,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("controlled source damage processes")
            .expect("controlled source damage completes immediately");
        assert_eq!(controlled[0].result.dealt, 6);

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 2,
        });
        let suppressed = engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        1,
                        "Damage Doubler Fixture",
                        DamageRecipient::Player(0),
                        3,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("suppressed source damage processes")
            .expect("suppressed source damage completes immediately");
        assert_eq!(suppressed[0].result.dealt, 3);
    }

    #[test]
    fn combat_damage_uses_the_effective_controller_of_a_stolen_creature() {
        let (mut engine, doubler) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
        );
        let attacker = move_fixture_source_to_battlefield(&mut engine, "plain_creature_fixture", 0);
        for (timestamp, object_id) in [(1, doubler), (2, attacker)] {
            engine.state.continuous_effects.push(ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(object_id),
                kind: ContinuousEffectKind::Layer2Control {
                    controller: ControllerReference::Fixed(1),
                },
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp,
            });
        }

        let (result, _event) = engine
            .process_or_park_combat_damage(
                DamageEvent::combat(
                    attacker,
                    0,
                    "stolen creature",
                    DamageRecipient::Player(0),
                    2,
                ),
                false,
                false,
                &mut Vec::new(),
            )
            .expect("combat damage processes")
            .expect("one static doubler needs no ordering choice");

        assert_eq!(result.attempted, 2);
        assert_eq!(result.dealt, 4);
    }

    #[test]
    fn controlled_permanent_orders_damage_replacements_by_its_effective_controller() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: AnySource, modification: Double))"#,
        );
        let target = move_fixture_source_to_battlefield(&mut engine, "plain_creature_fixture", 0);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(target),
            kind: ContinuousEffectKind::Layer2Control {
                controller: ControllerReference::Fixed(1),
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });
        engine.add_damage_prevention(
            None,
            "one damage shield",
            DamagePreventionScope::Recipient(target),
            DamagePreventionAmount::FixedPerEvent(1),
        );
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let mut item = source_item(source, generation);
        item.card_id = "damage_doubler_fixture".into();

        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "damage source",
                        DamageRecipient::Permanent(target),
                        2,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("replacement choice is valid")
            .is_none());
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .expect("two replacements require an order")
                .deciding_player,
            1
        );
    }

    #[test]
    fn leaving_battlefield_removes_a_static_damage_doubler() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
        );
        assert_eq!(engine.state.damage_modifications.len(), 1);

        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("source leaves the battlefield");

        assert!(
            engine.state.damage_modifications.is_empty(),
            "the battlefield static is removed with its source"
        );
    }

    fn damage_doubler_engine(abilities: &str) -> (GameEngine, ObjectId) {
        let fixture = format!(
            r#"(
                id: "damage_doubler_fixture",
                name: "Damage Doubler Fixture",
                face_id: "damage_doubler_fixture",
                types: ["Creature"],
                power: 2,
                toughness: 2,
                static_abilities: [{abilities}],
            )"#
        );
        let plain_creature = r#"(
            id: "plain_creature_fixture",
            name: "Plain Creature Fixture",
            face_id: "plain_creature_fixture",
            types: ["Creature"],
            power: 2,
            toughness: 2,
        )"#;
        let noncreature = r#"(
            id: "noncreature_source_fixture",
            name: "Noncreature Source Fixture",
            face_id: "noncreature_source_fixture",
            types: ["Enchantment"],
        )"#;
        let registry =
            CardRegistry::from_chunks_and_tokens(&[&fixture, plain_creature, noncreature], &[])
                .expect("damage-doubling static ability fixture");
        let registry = Box::leak(Box::new(registry));
        let decks = Some(vec![
            vec!["damage_doubler_fixture".into(); 7],
            vec!["damage_doubler_fixture".into(); 7],
        ]);
        let mut engine =
            GameEngine::new(registry, 614_501, &[0, 1], 20, decks, true).expect("engine");
        let source = engine.state.players[0].hand.remove(0);
        engine.state.players[0].battlefield.push(source);
        engine.state.objects.get_mut(&source).unwrap().zone = Zone::Battlefield;
        engine.emit_static_abilities_on_enter(source);
        (engine, source)
    }

    fn move_fixture_source_to_battlefield(
        engine: &mut GameEngine,
        card_id: &str,
        controller: PlayerId,
    ) -> ObjectId {
        let source = engine.state.players[0].hand.remove(0);
        engine.state.players[controller as usize]
            .battlefield
            .push(source);
        let object = engine.state.objects.get_mut(&source).unwrap();
        object.card_id = card_id.into();
        object.controller = controller;
        object.base_controller = controller;
        object.zone = Zone::Battlefield;
        source
    }

    fn grant_wither_for_damage_test(engine: &mut GameEngine, source: ObjectId) {
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6AddKeyword(Keyword::Wither),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 0,
            trigger_grant_origin: None,
        });
    }

    #[test]
    fn prevention_and_doubling_order_changes_the_dealt_amount_and_prevented_total() {
        fn result_when_first_application_is_doubler(double_first: bool) -> DamageResult {
            let (mut engine, source) = damage_doubler_engine(
                r#"(ability_id: "double_damage", presentation: Fallback,
                    definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
            );
            let shield = engine.add_damage_prevention(
                None,
                "one damage shield",
                DamagePreventionScope::Recipient(1),
                DamagePreventionAmount::FixedPerEvent(1),
            );
            let generation = engine
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0);
            let mut item = source_item(source, generation);
            item.card_id = "damage_doubler_fixture".into();
            assert!(engine
                .process_or_park_damage_batch(
                    &item,
                    vec![DamageSpec {
                        event: DamageEvent::noncombat(
                            source,
                            0,
                            "Damage Doubler Fixture",
                            DamageRecipient::Player(1),
                            3,
                        ),
                        source_has_deathtouch: false,
                        source_has_lifelink: false,
                    }],
                    &mut Vec::new(),
                )
                .unwrap()
                .is_none());
            let Some(super::super::replacement::PendingReplacementEvent::Damage(mut batch)) =
                engine.state.pending_replacement_event.take()
            else {
                panic!("damage order choice must park the event")
            };
            engine.state.pending_resolution = None;
            let chosen = batch
                .applications
                .iter()
                .find(|application| {
                    matches!(
                        application.application,
                        DamageReplacementApplication::Modification(_)
                    ) == double_first
                })
                .expect("requested first application is offered")
                .clone();
            if !double_first {
                assert!(matches!(
                    chosen.application,
                    DamageReplacementApplication::Effect(id) if id == shield
                ));
            }
            engine
                .apply_damage_replacement_application(
                    &mut batch,
                    chosen.event_index,
                    chosen.application,
                    &mut Vec::new(),
                )
                .unwrap();
            let DamageBatchProgress::Complete(completed) =
                engine.advance_damage_batch(batch, &mut Vec::new()).unwrap()
            else {
                panic!("the remaining single application resolves without another choice")
            };
            completed[0].result
        }

        let prevention_first = result_when_first_application_is_doubler(false);
        assert_eq!(prevention_first.attempted, 3);
        assert_eq!(prevention_first.dealt, 4);
        assert_eq!(prevention_first.prevented, 1);

        let doubling_first = result_when_first_application_is_doubler(true);
        assert_eq!(doubling_first.attempted, 3);
        assert_eq!(doubling_first.dealt, 5);
        assert_eq!(doubling_first.prevented, 1);
    }

    #[test]
    fn each_doubler_applies_once_and_two_instances_are_ordered() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "first_double", presentation: Fallback,
                definition: ModifyDamage(sources: AnySource, modification: Double)),
                (ability_id: "second_double", presentation: Fallback,
                definition: ModifyDamage(sources: AnySource, modification: Double))"#,
        );
        assert_eq!(engine.state.damage_modifications.len(), 2);
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let mut item = source_item(source, generation);
        item.card_id = "damage_doubler_fixture".into();
        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Player(1),
                        2,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .unwrap()
            .is_none());
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .deciding_player,
            1,
            "the damaged player orders both replacements"
        );
        let Some(super::super::replacement::PendingReplacementEvent::Damage(mut batch)) =
            engine.state.pending_replacement_event.take()
        else {
            panic!("two modifiers require an ordering choice")
        };
        engine.state.pending_resolution = None;
        let chosen = batch.applications[0].clone();
        engine
            .apply_damage_replacement_application(
                &mut batch,
                chosen.event_index,
                chosen.application,
                &mut Vec::new(),
            )
            .unwrap();
        let DamageBatchProgress::Complete(completed) =
            engine.advance_damage_batch(batch, &mut Vec::new()).unwrap()
        else {
            panic!("the remaining single doubler resolves without another choice")
        };
        assert_eq!(completed[0].result.attempted, 2);
        assert_eq!(completed[0].result.dealt, 8);
        assert_eq!(completed[0].result.prevented, 0);
    }

    #[test]
    fn creature_you_control_scope_uses_the_event_source_and_ability_controller() {
        for (card_id, controller, expected) in [
            ("plain_creature_fixture", 1, 3),
            ("noncreature_source_fixture", 0, 3),
        ] {
            let (mut engine, doubler) = damage_doubler_engine(
                r#"(ability_id: "double_damage", presentation: Fallback,
                    definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
            );
            let source = move_fixture_source_to_battlefield(&mut engine, card_id, controller);
            let generation = engine
                .state
                .zone_change_generation
                .get(&doubler)
                .copied()
                .unwrap_or(0);
            let mut item = source_item(doubler, generation);
            item.card_id = "damage_doubler_fixture".into();
            let completed = engine
                .process_or_park_damage_batch(
                    &item,
                    vec![DamageSpec {
                        event: DamageEvent::noncombat(
                            source,
                            0,
                            "test source",
                            DamageRecipient::Player(1),
                            3,
                        ),
                        source_has_deathtouch: false,
                        source_has_lifelink: false,
                    }],
                    &mut Vec::new(),
                )
                .unwrap()
                .expect("one nonmatching source has no ordering choice");
            assert_eq!(completed[0].result.dealt, expected, "{card_id}");
        }
    }

    #[test]
    fn any_source_scope_doubles_noncreature_damage_from_an_opponent_controlled_source() {
        let (mut engine, doubler) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: AnySource, modification: Double))"#,
        );
        let source =
            move_fixture_source_to_battlefield(&mut engine, "noncreature_source_fixture", 1);
        let generation = engine
            .state
            .zone_change_generation
            .get(&doubler)
            .copied()
            .unwrap_or(0);
        let mut item = source_item(doubler, generation);
        item.card_id = "damage_doubler_fixture".into();
        let completed = engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        1,
                        "opponent's enchantment source",
                        DamageRecipient::Player(0),
                        2,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .unwrap()
            .expect("one all-source doubler applies immediately");
        assert_eq!(completed[0].result.dealt, 4);
    }

    #[test]
    fn full_prevention_ends_the_event_before_an_unapplied_doubler() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: AnySource, modification: Double))"#,
        );
        let shield = engine.add_damage_prevention(
            None,
            "all damage shield",
            DamagePreventionScope::Recipient(1),
            DamagePreventionAmount::All,
        );
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let item = source_item(source, generation);
        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Player(1),
                        3,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .unwrap()
            .is_none());
        let Some(super::super::replacement::PendingReplacementEvent::Damage(mut batch)) =
            engine.state.pending_replacement_event.take()
        else {
            panic!("prevention and doubling require an ordering choice");
        };
        engine.state.pending_resolution = None;
        let shield_choice = batch
            .applications
            .iter()
            .find(|application| {
                application.application == DamageReplacementApplication::Effect(shield)
            })
            .unwrap()
            .clone();
        engine
            .apply_damage_replacement_application(
                &mut batch,
                shield_choice.event_index,
                shield_choice.application,
                &mut Vec::new(),
            )
            .unwrap();
        let DamageBatchProgress::Complete(completed) =
            engine.advance_damage_batch(batch, &mut Vec::new()).unwrap()
        else {
            panic!("fully prevented damage cannot leave a pending replacement");
        };
        assert_eq!(completed[0].result.attempted, 3);
        assert_eq!(completed[0].result.dealt, 0);
        assert_eq!(completed[0].result.prevented, 3);
    }

    #[test]
    fn damage_prevention_prohibition_does_not_block_a_doubler() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: AnySource, modification: Double))"#,
        );
        let shield = engine.add_damage_prevention(
            None,
            "all damage shield",
            DamagePreventionScope::Recipient(1),
            DamagePreventionAmount::All,
        );
        engine
            .state
            .damage_prevention_prohibitions
            .push(DamagePreventionProhibition { source_id: None });
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let item = source_item(source, generation);
        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Player(1),
                        3,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .unwrap()
            .is_none());
        let Some(super::super::replacement::PendingReplacementEvent::Damage(mut batch)) =
            engine.state.pending_replacement_event.take()
        else {
            panic!("the prohibited shield and doubler are both applicable choices");
        };
        engine.state.pending_resolution = None;
        let shield_choice = batch
            .applications
            .iter()
            .find(|application| {
                application.application == DamageReplacementApplication::Effect(shield)
            })
            .unwrap()
            .clone();
        engine
            .apply_damage_replacement_application(
                &mut batch,
                shield_choice.event_index,
                shield_choice.application,
                &mut Vec::new(),
            )
            .unwrap();
        let DamageBatchProgress::Complete(completed) =
            engine.advance_damage_batch(batch, &mut Vec::new()).unwrap()
        else {
            panic!("the remaining single doubler resolves automatically");
        };
        assert_eq!(completed[0].result.dealt, 6);
        assert_eq!(completed[0].result.prevented, 0);
        assert!(engine
            .state
            .damage_prevention_effects
            .iter()
            .any(|effect| effect.id == shield));
    }

    #[test]
    fn doubled_damage_cannot_saturate_marked_damage_total() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
        );
        let target = move_fixture_source_to_battlefield(&mut engine, "plain_creature_fixture", 1);
        engine.state.objects.get_mut(&target).unwrap().damage = u32::MAX;
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let item = source_item(source, generation);
        let completed = engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Permanent(target),
                        1,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .unwrap()
            .expect("a single doubler resolves without an ordering choice");
        assert_eq!(completed[0].result.dealt, 2);
        assert!(matches!(
            engine.commit_completed_damage_batch(&completed, &mut Vec::new()),
            Err(EngineError::DamageNumericRange("marked damage total"))
        ));
        assert_eq!(engine.state.objects[&target].damage, u32::MAX);
    }

    #[test]
    fn doubled_wither_damage_places_counters_for_the_final_amount() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
        );
        grant_wither_for_damage_test(&mut engine, source);
        let target = move_fixture_source_to_battlefield(&mut engine, "plain_creature_fixture", 1);
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let item = source_item(source, generation);
        let completed = engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Permanent(target),
                        1,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .unwrap()
            .expect("one controlled-creature doubler resolves immediately");
        assert_eq!(completed[0].result.dealt, 2);
        assert!(completed[0].spec.event.source.wither);
        engine
            .commit_completed_damage_batch(&completed, &mut Vec::new())
            .expect("doubled wither damage commits as counters");
        assert_eq!(engine.state.objects[&target].damage, 0);
        assert_eq!(
            engine.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
            2
        );
    }

    #[test]
    fn wither_counter_replacement_order_finishes_before_damage_commits() {
        let abilities = r#"
            (ability_id: "laezel", presentation: Fallback,
                definition: ReplaceCounterPlacement((placer: Controller, permanents: Some((controllers: Controller, filter: (any_of: Some([(permanent_type: Some(Creature)), (permanent_type: Some(Planeswalker))])))), players: Some(Controller), modification: PlusOne))),
            (ability_id: "doubling_season_one", presentation: Fallback,
                definition: ReplaceCounterPlacement((effects_only: true, permanents: Some((controllers: Controller)), modification: Double))),
            (ability_id: "doubling_season_two", presentation: Fallback,
                definition: ReplaceCounterPlacement((effects_only: true, permanents: Some((controllers: Controller)), modification: Double)))
        "#;

        let (mut engine, source) = damage_doubler_engine(abilities);
        grant_wither_for_damage_test(&mut engine, source);
        let target = move_fixture_source_to_battlefield(&mut engine, "plain_creature_fixture", 0);
        {
            let target = engine.state.objects.get_mut(&target).unwrap();
            target.power = Some(20);
            target.toughness = Some(20);
        }
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let item = source_item(source, generation);
        let mut events = Vec::new();

        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Permanent(target),
                        1,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut events,
            )
            .expect("wither damage reaches counter replacement planning")
            .is_none());
        engine.publish_resolution_prompt_ids(&mut events).unwrap();

        let choice = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("replacement order is requested before damage commits");
        assert_eq!(
            choice.presentation.choice_kind,
            rv1::ChoiceKind::ReplacementEffect
        );
        assert_eq!(choice.presentation.candidates.len(), 2);
        assert_eq!(
            engine.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
            0,
            "wither counters stay staged while their replacements are ordered"
        );
        assert_eq!(
            engine.state.objects[&target].damage, 0,
            "the damage result stays uncommitted with the wither placement"
        );
        assert_eq!(
            engine
                .characteristics(target)
                .map(|characteristics| { (characteristics.power, characteristics.toughness) }),
            Some((Some(20), Some(20)))
        );
        let chosen = choice.presentation.candidates[0];
        engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            chosen_object_ids: vec![chosen],
                            ..Default::default()
                        },
                    )),
                },
            )
            .expect("counter replacement order completes the damage batch");

        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(engine.state.objects[&target].zone, Zone::Battlefield);
        assert_eq!(engine.state.objects[&target].damage, 0);
        assert_eq!(
            engine.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
            8
        );
    }

    #[test]
    fn doubled_wither_damage_reports_counter_total_overflow() {
        let (mut engine, source) = damage_doubler_engine(
            r#"(ability_id: "double_damage", presentation: Fallback,
                definition: ModifyDamage(sources: CreatureYouControl, modification: Double))"#,
        );
        grant_wither_for_damage_test(&mut engine, source);
        let target = move_fixture_source_to_battlefield(&mut engine, "plain_creature_fixture", 1);
        engine
            .state
            .objects
            .get_mut(&target)
            .unwrap()
            .set_counter(CounterKind::MinusOneMinusOne, u32::MAX);
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let item = source_item(source, generation);
        assert!(matches!(
            engine.process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Permanent(target),
                        1,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            ),
            Err(EngineError::DamageNumericRange("wither counter total"))
        ));
        assert_eq!(
            engine.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
            u32::MAX
        );
        assert_eq!(engine.state.objects[&target].damage, 0);
    }

    #[test]
    fn damage_overflow_during_choice_restores_the_entire_command_checkpoint() {
        let abilities = (0..32)
            .map(|index| {
                format!(
                    r#"(ability_id: "double_{index}", presentation: Fallback,
                    definition: ModifyDamage(sources: AnySource, modification: Double))"#
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let (mut engine, source) = damage_doubler_engine(&abilities);
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let item = source_item(source, generation);
        let mut events = Vec::new();
        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Damage Doubler Fixture",
                        DamageRecipient::Player(1),
                        1,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut events,
            )
            .unwrap()
            .is_none());
        engine.publish_resolution_prompt_ids(&mut events).unwrap();

        for _ in 0..30 {
            let choice = engine
                .state
                .pending_resolution
                .as_ref()
                .expect("remaining modifiers stay ordered")
                .presentation
                .candidates[0];
            engine
                .apply_scenario_command(
                    1,
                    &RuledCommand {
                        cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                            rv1::SubmitResolutionChoice {
                                chosen_object_ids: vec![choice],
                                ..Default::default()
                            },
                        )),
                    },
                )
                .unwrap();
        }
        let pending_before = engine.state.pending_resolution.clone();
        let replacement_before = engine.state.pending_replacement_event.clone();
        assert_eq!(
            pending_before
                .as_ref()
                .unwrap()
                .presentation
                .candidates
                .len(),
            2
        );
        let snapshot_before = engine.diagnostic_snapshot().unwrap();
        let choice = pending_before.as_ref().unwrap().presentation.candidates[0];
        assert!(matches!(
            engine.apply_scenario_command(
                1,
                &RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            chosen_object_ids: vec![choice],
                            ..Default::default()
                        },
                    )),
                }
            ),
            Err(EngineError::DamageNumericRange("modified damage"))
        ));
        assert_eq!(engine.diagnostic_snapshot().unwrap(), snapshot_before);
        assert_eq!(
            format!("{:?}", engine.state.pending_resolution),
            format!("{:?}", pending_before)
        );
        assert_eq!(
            format!("{:?}", engine.state.pending_replacement_event),
            format!("{:?}", replacement_before)
        );
    }

    #[test]
    fn one_combat_doubler_routes_and_doubles_the_whole_simultaneous_batch() {
        let decks = Some(vec![vec!["grizzly_bears".into(); 7]; 2]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            614_502,
            &[0, 1],
            20,
            decks,
            true,
        )
        .unwrap();
        engine.state.turn_step = TurnStep::CombatDamage;
        engine.state.active_player_idx = 0;
        let first = move_bear_to_battlefield(&mut engine);
        let second = move_bear_to_battlefield(&mut engine);
        let assignment = |attacker| CombatAttackAssignment {
            attacker: TriggerObjectRef {
                object_id: attacker,
                zone_change_generation: 0,
                controller_at_event: 0,
            },
            defender: CombatDefenderTarget::Player(1),
            defending_player: 1,
        };
        let combat = CombatState {
            attacking: vec![first, second],
            attack_assignments: HashMap::from([
                (first, assignment(first)),
                (second, assignment(second)),
            ]),
            blockers: HashMap::new(),
            blocking: Vec::new(),
            damage_assignments: HashMap::new(),
            trample_player_damage: HashMap::new(),
            damage_assignment_needed: false,
            attackers_declared: true,
            blockers_declared_by: vec![1],
            blockers_declared: true,
            assign_combat_damage_phase: false,
            first_strike_attackers: Vec::new(),
            first_strike_blockers: HashMap::new(),
            first_strike_damage_done: false,
        };
        engine.state.combat = Some(combat.clone());
        engine
            .state
            .damage_modifications
            .push(ActiveDamageModification {
                id: 1,
                static_origin: None,
                source_id: None,
                source_label: "test global doubler".into(),
                source_presentation: Default::default(),
                sources: DamageSourceScope::AnySource,
                recipients: DamageRecipientScope::Any,
                modification: DamageModification::Double,
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
            });
        let mut events = Vec::new();
        assert!(engine
            .try_park_ordered_combat_damage(
                &combat,
                super::super::combat::DamagePass::Normal,
                &mut events,
            )
            .unwrap());
        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(
            engine.state.players[1].life, 12,
            "both 2-power attackers deal doubled damage in the shared simultaneous batch"
        );
    }

    #[test]
    fn outgoing_combat_prevention_uses_captured_generation_and_excludes_noncombat_and_copies() {
        let decks = Some(vec![
            vec!["grizzly_bears".into(); 7],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_513,
            &[0, 1],
            20,
            decks,
            true,
        )
        .unwrap();
        let source = move_bear_to_battlefield(&mut engine);
        let id = engine.add_classified_damage_prevention(
            None,
            "Maze outgoing",
            DamagePreventionScope::SourceInstance {
                object_id: source,
                zone_change_generation: 0,
            },
            PreventedDamageClass::Combat,
            DamagePreventionAmount::All,
        );
        let effect = engine
            .state
            .damage_prevention_effects
            .iter()
            .find(|effect| effect.id == id)
            .unwrap()
            .clone();
        let mut event =
            DamageEvent::combat(source, 0, "Grizzly Bears", DamageRecipient::Player(1), 2);
        engine.capture_combat_damage_source(&mut event);
        assert_eq!(
            event.source.zone_change_generation,
            Some(0),
            "physical generation zero is distinct from no object"
        );
        assert!(engine.prevention_effect_applies(&effect, &event));
        engine.state.objects.get_mut(&source).unwrap().controller = 1;
        engine.state.objects.get_mut(&source).unwrap().face_down = true;
        assert!(
            engine.prevention_effect_applies(&effect, &event),
            "controller/face do not change captured incarnation"
        );
        engine.state.zone_change_generation.insert(source, 1);
        assert!(
            engine.prevention_effect_applies(&effect, &event),
            "a retained damage snapshot is not rebound to current generation"
        );
        event.source.zone_change_generation = Some(1);
        assert!(!engine.prevention_effect_applies(&effect, &event));
        event.source.zone_change_generation = None;
        assert!(
            !engine.prevention_effect_applies(&effect, &event),
            "copy/no-physical-object does not match"
        );
        event.source.zone_change_generation = Some(0);
        event.classification = DamageClassification::Noncombat;
        assert!(!engine.prevention_effect_applies(&effect, &event));
        let pending = engine
            .process_or_park_damage_batch(
                &source_item(source, 0),
                vec![DamageSpec {
                    event,
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .unwrap()
            .expect("unprevented damage completes");
        assert_eq!(
            pending[0].result.dealt, 2,
            "shielded creature still deals noncombat damage"
        );
    }

    #[test]
    fn combat_departure_refresh_preserves_unchanged_choices_and_applied_prevention() {
        let mut engine = parked_departure_combat(1, false);
        let original = engine.state.pending_resolution.clone().unwrap();
        let before_id = engine.state.next_replacement_application_id;
        let mut refresh_events = Vec::new();
        engine
            .refresh_damage_departure(&mut refresh_events)
            .unwrap();
        engine
            .publish_resolution_prompt_ids(&mut refresh_events)
            .unwrap();
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .presentation
                .candidates,
            original.presentation.candidates
        );
        assert_eq!(engine.state.next_replacement_application_id, before_id);
        let Some(super::super::replacement::PendingReplacementEvent::Damage(batch)) =
            engine.state.pending_replacement_event.as_ref()
        else {
            panic!("damage")
        };
        let DamageRecipient::Permanent(attacker) = batch.damage[0].spec.event.recipient else {
            panic!("attacker")
        };
        let fixed = engine.add_damage_prevention(
            None,
            "fixed shield",
            DamagePreventionScope::Recipient(attacker),
            DamagePreventionAmount::FixedPerEvent(1),
        );
        let finite = engine.add_damage_prevention(
            None,
            "finite shield",
            DamagePreventionScope::Recipient(attacker),
            DamagePreventionAmount::Remaining(3),
        );
        let mut changed_offer_events = Vec::new();
        engine
            .refresh_damage_departure(&mut changed_offer_events)
            .unwrap();
        engine
            .publish_resolution_prompt_ids(&mut changed_offer_events)
            .unwrap();
        let Some(super::super::replacement::PendingReplacementEvent::Damage(batch)) =
            engine.state.pending_replacement_event.as_ref()
        else {
            panic!("damage")
        };
        let fixed_choice = batch
            .applications
            .iter()
            .find(|application| {
                application.application == DamageReplacementApplication::Effect(fixed)
            })
            .unwrap()
            .choice_id;
        let command = rv1::RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                rv1::SubmitResolutionChoice {
                    chosen_object_ids: vec![fixed_choice],
                    ..Default::default()
                },
            )),
        };
        engine.apply_scenario_command(0, &command).unwrap();
        let before_departure = engine
            .state
            .pending_resolution
            .as_ref()
            .unwrap()
            .presentation
            .candidates
            .clone();
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .deciding_player,
            1
        );
        engine
            .apply_scenario_command(
                2,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .presentation
                .candidates,
            before_departure,
            "unrelated occurrence removal remaps indices without replacing valid opaque IDs"
        );
        let choice = engine
            .state
            .pending_resolution
            .as_ref()
            .unwrap()
            .presentation
            .candidates[0];
        engine
            .apply_scenario_command(
                1,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            chosen_object_ids: vec![choice],
                            ..Default::default()
                        },
                    )),
                },
            )
            .unwrap();
        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(
            engine
                .state
                .damage_prevention_effects
                .iter()
                .find(|effect| effect.id == finite)
                .unwrap()
                .amount,
            DamagePreventionAmount::Remaining(2),
            "fixed prevention applied once; the finite shield covers only the remaining one damage"
        );
    }

    fn parked_departure_combat(blocker_owner: usize, shield_attacker: bool) -> GameEngine {
        let decks = Some(vec![vec!["grizzly_bears".into(); 7]; 3]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_512,
            &[0, 1, 2],
            20,
            decks,
            true,
        )
        .unwrap();
        engine.state.opening = None;
        engine.state.turn_step = TurnStep::CombatDamage;
        let mut move_card = |owner: usize, controller: usize| {
            let oid = engine.state.players[owner].hand.remove(0);
            engine.state.players[controller].battlefield.push(oid);
            let object = engine.state.objects.get_mut(&oid).unwrap();
            object.zone = Zone::Battlefield;
            object.controller = controller as PlayerId;
            oid
        };
        let attacker = move_card(0, 0);
        let unrelated = move_card(0, 0);
        let blocker = move_card(blocker_owner, 1);
        let shielded = if shield_attacker { attacker } else { blocker };
        engine.state.add_damage_prevention_shield(shielded, 1);
        engine.state.add_damage_prevention_shield(shielded, 1);
        let unrelated_defender = if blocker_owner == 1 { 2 } else { 1 };
        let assignments = [(attacker, 1), (unrelated, unrelated_defender)]
            .into_iter()
            .map(|(oid, defender)| {
                (
                    oid,
                    CombatAttackAssignment {
                        attacker: TriggerObjectRef {
                            object_id: oid,
                            zone_change_generation: 0,
                            controller_at_event: 0,
                        },
                        defender: CombatDefenderTarget::Player(defender),
                        defending_player: defender,
                    },
                )
            })
            .collect();
        let combat = CombatState {
            attacking: vec![attacker, unrelated],
            attack_assignments: assignments,
            blockers: HashMap::from([(attacker, vec![blocker])]),
            blocking: vec![blocker],
            damage_assignments: HashMap::new(),
            trample_player_damage: HashMap::new(),
            damage_assignment_needed: false,
            attackers_declared: true,
            blockers_declared_by: vec![1, unrelated_defender],
            blockers_declared: true,
            assign_combat_damage_phase: false,
            first_strike_attackers: vec![],
            first_strike_blockers: HashMap::new(),
            first_strike_damage_done: false,
        };
        engine.state.combat = Some(combat.clone());
        let mut events = Vec::new();
        assert!(engine
            .try_park_ordered_combat_damage(
                &combat,
                super::super::combat::DamagePass::Normal,
                &mut events
            )
            .unwrap());
        engine.publish_resolution_prompt_ids(&mut events).unwrap();
        assert!(engine.state.pending_resolution.is_some());
        assert_eq!(engine.state.players[unrelated_defender as usize].life, 20);
        engine
    }

    #[test]
    fn combat_departure_refreshes_removed_candidates_with_surviving_anchor_and_chooser() {
        let mut engine = parked_departure_combat(1, true);
        engine.state.pending_resolution = None;
        engine.state.pending_replacement_event = None;
        let combat = engine.state.combat.as_mut().unwrap();
        let unrelated = combat.attacking[1];
        let assignment = combat.attack_assignments.get_mut(&unrelated).unwrap();
        assignment.defender = CombatDefenderTarget::Player(1);
        assignment.defending_player = 1;
        combat.blockers_declared_by = vec![1];
        let departing_blocker = engine.state.players[2].hand.remove(0);
        engine.state.players[1].battlefield.push(departing_blocker);
        let object = engine.state.objects.get_mut(&departing_blocker).unwrap();
        object.zone = Zone::Battlefield;
        object.controller = 1;
        combat.record_block(unrelated, departing_blocker);
        let combat = combat.clone();
        engine.state.add_damage_prevention_shield(unrelated, 1);
        engine.state.add_damage_prevention_shield(unrelated, 1);
        assert!(engine
            .try_park_ordered_combat_damage(
                &combat,
                super::super::combat::DamagePass::Normal,
                &mut Vec::new()
            )
            .unwrap());
        let original = engine.state.pending_resolution.clone().unwrap();
        assert_eq!(original.deciding_player, 0);
        assert_eq!(original.presentation.candidates.len(), 4);
        engine
            .apply_scenario_command(
                2,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();
        let refreshed = engine.state.pending_resolution.as_ref().unwrap();
        assert_eq!(refreshed.deciding_player, 0);
        assert_eq!(
            refreshed.presentation.source_object_id,
            original.presentation.source_object_id
        );
        assert_eq!(
            refreshed.presentation.candidates.len(),
            2,
            "removed simultaneous occurrences must disappear from the published prompt"
        );
        assert!(refreshed
            .presentation
            .candidates
            .iter()
            .all(|choice| !original.presentation.candidates.contains(choice)));
        let choice = refreshed.presentation.candidates[0];
        for stale in original.presentation.candidates {
            let before = engine.diagnostic_snapshot().unwrap();
            assert!(engine
                .apply_scenario_command(
                    0,
                    &rv1::RuledCommand {
                        cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                            rv1::SubmitResolutionChoice {
                                chosen_object_ids: vec![stale],
                                ..Default::default()
                            }
                        )),
                    }
                )
                .is_err());
            assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
        }
        engine
            .apply_scenario_command(
                0,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            chosen_object_ids: vec![choice],
                            ..Default::default()
                        },
                    )),
                },
            )
            .unwrap();
        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.pending_replacement_event.is_none());
        assert_eq!(engine.state.objects[&unrelated].damage, 0);
    }

    #[test]
    fn combat_departed_chooser_refreshes_to_surviving_player_and_rejects_old_ids() {
        let mut engine = parked_departure_combat(1, false);
        engine.state.add_damage_prevention_shield(2, 1);
        engine.state.add_damage_prevention_shield(2, 1);
        engine.refresh_damage_departure(&mut Vec::new()).unwrap();
        let old = engine
            .state
            .pending_resolution
            .as_ref()
            .unwrap()
            .presentation
            .candidates[0];
        engine
            .apply_scenario_command(
                1,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .deciding_player,
            2
        );
        assert_eq!(
            engine.state.players[2].life, 20,
            "surviving damage waits for the refreshed choice"
        );
        let before = engine.diagnostic_snapshot().unwrap();
        assert!(engine
            .apply_scenario_command(
                2,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            chosen_object_ids: vec![old],
                            ..Default::default()
                        }
                    ))
                }
            )
            .is_err());
        assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
        let choice = engine
            .state
            .pending_resolution
            .as_ref()
            .unwrap()
            .presentation
            .candidates[0];
        engine
            .apply_scenario_command(
                2,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::SubmitResolutionChoice(
                        rv1::SubmitResolutionChoice {
                            chosen_object_ids: vec![choice],
                            ..Default::default()
                        },
                    )),
                },
            )
            .unwrap();
        assert!(engine.state.pending_resolution.is_none());
        assert_eq!(engine.state.players[2].life, 20);
    }

    #[test]
    fn defending_player_departure_removes_relation_even_when_stolen_blocker_survives() {
        let mut engine = parked_departure_combat(2, true);
        let combat = engine.state.combat.as_ref().unwrap();
        let attacker = combat.attacking[0];
        let blocker = combat.blockers[&attacker][0];
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(blocker),
            kind: ContinuousEffectKind::Layer2Control {
                controller: ControllerReference::Fixed(1),
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });
        engine
            .apply_scenario_command(
                1,
                &rv1::RuledCommand {
                    cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
                },
            )
            .unwrap();
        assert_eq!(engine.state.objects[&blocker].controller, 2);
        assert_eq!(
            engine.state.objects[&blocker].zone,
            Zone::Battlefield,
            "the surviving blocker is no longer in the departed defender's combat relation"
        );
        assert_eq!(engine.state.objects[&attacker].damage, 0);
        assert_eq!(engine.state.objects[&blocker].damage, 0);
        assert!(engine.state.pending_resolution.is_none());
    }

    #[test]
    fn combat_prevention_chooser_departure_settles_surviving_damage_once() {
        let mut engine = parked_departure_combat(1, false);
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .deciding_player,
            1
        );
        let command = rv1::RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
        };
        engine.apply_scenario_command(1, &command).unwrap();
        assert!(
            engine.state.pending_resolution.is_none(),
            "departed chooser cannot strand combat"
        );
        assert!(engine.state.pending_replacement_event.is_none());
        assert_eq!(
            engine.state.players[2].life, 18,
            "unrelated simultaneous damage remains owed"
        );
        engine.reconcile_departed_players(&mut Vec::new()).unwrap();
        assert_eq!(
            engine.state.players[2].life, 18,
            "departure refresh cannot commit damage twice"
        );
        assert_eq!(engine.state.turn_step, TurnStep::CombatDamage);
        assert_eq!(engine.state.priority_player_id(), 0);
    }

    #[test]
    fn combat_prevention_presentation_source_owner_departure_preserves_other_damage() {
        let mut engine = parked_departure_combat(2, true);
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .deciding_player,
            0
        );
        let command = rv1::RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::Concede(rv1::Concede {})),
        };
        engine.apply_scenario_command(2, &command).unwrap();
        assert_eq!(
            engine.state.players[1].life, 18,
            "combat is not an owned stack resolution that disappears with its presentation source"
        );
        assert!(engine.state.pending_resolution.is_none());
        assert!(engine.state.pending_replacement_event.is_none());
    }

    #[test]
    fn simultaneous_prevention_choices_follow_apnap_and_allow_own_event_order() {
        let decks = Some(vec![vec!["grizzly_bears".into(); 7]; 3]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_511,
            &[7, 13, 29],
            20,
            decks,
            true,
        )
        .unwrap();
        let mut move_card = |player_index: usize| {
            let oid = engine.state.players[player_index].hand.remove(0);
            engine.state.players[player_index].battlefield.push(oid);
            engine.state.objects.get_mut(&oid).unwrap().zone = Zone::Battlefield;
            oid
        };
        let first = move_card(0);
        let second = move_card(1);
        let third = move_card(0);
        let source = move_card(2);
        for recipient in [first, second, third] {
            engine.state.add_damage_prevention_shield(recipient, 1);
            engine.state.add_damage_prevention_shield(recipient, 1);
        }
        let damage = [first, second, third]
            .into_iter()
            .map(|recipient| DamageSpec {
                event: DamageEvent::noncombat(
                    source,
                    29,
                    "Grizzly Bears",
                    DamageRecipient::Permanent(recipient),
                    3,
                ),
                source_has_deathtouch: false,
                source_has_lifelink: false,
            })
            .collect();
        let mut item = source_item(source, 0);
        item.controller = 29;
        item.source_owner = Some(29);
        assert!(engine
            .process_or_park_damage_batch(&item, damage, &mut Vec::new())
            .unwrap()
            .is_none());
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .deciding_player,
            7
        );
        let Some(super::super::replacement::PendingReplacementEvent::Damage(batch)) =
            engine.state.pending_replacement_event.as_ref()
        else {
            panic!("parked damage batch");
        };
        assert_eq!(batch.applications.len(), 4, "active player can choose either of their simultaneous events before the defender decides");
        let chosen = batch
            .applications
            .iter()
            .find(|application| application.event_index == 2)
            .unwrap()
            .choice_id;
        let pending = engine.state.pending_resolution.take().unwrap();
        engine
            .finish_damage_replacement_choice(pending, chosen)
            .unwrap();
        assert_eq!(
            engine
                .state
                .pending_resolution
                .as_ref()
                .unwrap()
                .deciding_player,
            7,
            "all remaining active-player choices precede the defender's choice"
        );
        assert_eq!(
            engine.state.objects[&first].damage, 0,
            "no simultaneous damage commits during choices"
        );
        assert_eq!(engine.state.objects[&second].damage, 0);
        assert_eq!(engine.state.objects[&third].damage, 0);
    }

    fn source_item(source: ObjectId, generation: u64) -> StackItem {
        StackItem {
            phyrexian_symbols_paid_with_life: 0,
            prototyped: false,
            mana_spent_to_cast: Default::default(),
            id: source,
            controller: 0,
            card_id: "grizzly_bears".into(),
            targets: Vec::new(),
            ability_text: Some("test damage".into()),
            source_permanent_id: Some(source),
            source_owner: Some(0),
            source_zone_change: generation,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: None,
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: false,
            is_copy: false,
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
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: TriggerContext::default(),
        }
    }

    fn move_bear_to_battlefield(engine: &mut GameEngine) -> ObjectId {
        let object_id = engine.state.players[0].hand.remove(0);
        engine.state.players[0].battlefield.push(object_id);
        engine.state.objects.get_mut(&object_id).unwrap().zone = Zone::Battlefield;
        object_id
    }

    #[test]
    fn early_layer_static_prevention_suppression_preserves_resolved_shields() {
        let decks = Some(vec![
            vec!["anti-venom,_horrifying_healer".into(); 7],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_010,
            &[0, 1],
            20,
            decks,
            true,
        )
        .unwrap();
        let source = move_bear_to_battlefield(&mut engine);
        engine.emit_static_abilities_on_enter(source);
        let shield = engine.add_damage_prevention(
            None,
            "independent shield",
            DamagePreventionScope::Recipient(source),
            DamagePreventionAmount::All,
        );
        let event =
            DamageEvent::noncombat(source, 0, "test", DamageRecipient::Permanent(source), 1);
        assert_eq!(engine.damage_replacement_applications(&event).len(), 2);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer4SetTypeLine(
                tricerules_card_model::TypeLineReplacement {
                    artifact_types: Vec::new(),
                    card_types: vec![PermanentTypeFilter::Land],
                    creature_types: Vec::new(),
                    land_types: vec![BasicLandType::Forest],
                },
            ),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 5,
        });
        engine.refresh_source_static_abilities(source);
        assert_eq!(
            engine.damage_replacement_applications(&event),
            vec![DamageReplacementApplication::Effect(shield)],
            "printed prevention is suppressed; independent resolving prevention remains"
        );
        engine
            .state
            .continuous_effects
            .retain(|effect| !matches!(effect.kind, ContinuousEffectKind::Layer4SetTypeLine(_)));
        assert_eq!(engine.damage_replacement_applications(&event).len(), 2);
        *engine
            .state
            .zone_change_generation
            .entry(source)
            .or_default() += 1;
        assert_eq!(
            engine.damage_replacement_applications(&event),
            vec![DamageReplacementApplication::Effect(shield)],
            "a retained static record cannot bind to a later incarnation"
        );
    }

    #[test]
    fn issue_464_damage_pipeline_records_only_positive_source_incarnations() {
        let decks = Some(vec![
            vec!["grizzly_bears".into(); 7],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            464_003,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let source = move_bear_to_battlefield(&mut engine);
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let completed = engine
            .process_or_park_damage_batch(
                &source_item(source, generation),
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        source,
                        0,
                        "Grizzly Bears",
                        DamageRecipient::Player(1),
                        1,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("damage batch processes")
            .expect("unprevented damage completes immediately");
        assert_eq!(completed[0].result.dealt, 1);
        engine
            .commit_completed_damage_batch(&completed, &mut Vec::new())
            .unwrap();
        assert_eq!(
            engine.state.turn_history.current.dealt_damage_objects,
            vec![(source, generation)]
        );

        let prevented_source = move_bear_to_battlefield(&mut engine);
        engine.add_damage_prevention(
            None,
            "test prevention",
            DamagePreventionScope::Recipient(1),
            DamagePreventionAmount::All,
        );
        let prevented_generation = engine
            .state
            .zone_change_generation
            .get(&prevented_source)
            .copied()
            .unwrap_or(0);
        let prevented = engine
            .process_or_park_damage_batch(
                &source_item(prevented_source, prevented_generation),
                vec![DamageSpec {
                    event: DamageEvent::noncombat(
                        prevented_source,
                        0,
                        "Grizzly Bears",
                        DamageRecipient::Player(1),
                        1,
                    ),
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("damage batch processes")
            .expect("fully prevented damage completes immediately");
        assert_eq!(prevented[0].result.dealt, 0);
        engine
            .commit_completed_damage_batch(&prevented, &mut Vec::new())
            .unwrap();
        assert_eq!(
            engine.state.turn_history.current.dealt_damage_objects,
            vec![(source, generation)],
            "damage prevented to zero does not create a source fact"
        );
    }

    #[test]
    fn damage_preparation_preserves_explicit_departed_source_information() {
        let decks = Some(vec![
            vec!["grizzly_bears".into(); 7],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_230,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let source = move_bear_to_battlefield(&mut engine);
        let old_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        for (timestamp, keyword) in [Keyword::Deathtouch, Keyword::Lifelink, Keyword::Wither]
            .into_iter()
            .enumerate()
        {
            engine.state.continuous_effects.push(ContinuousEffect {
                trigger_grant_origin: None,
                source_id: None,
                affected: AffectedScope::Single(source),
                kind: ContinuousEffectKind::Layer6AddKeyword(keyword),
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: timestamp as u64,
            });
        }
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("depart source");
        engine.state.continuous_effects.clear();
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(1),
        )
        .expect("return same object under the other player");
        engine.state.objects.get_mut(&source).unwrap().card_id = "serra_angel".into();
        assert_ne!(engine.state.zone_change_generation[&source], old_generation);
        assert_eq!(engine.controller_of(source), Some(1));

        let mut resolving_spell = source_item(900, 0);
        resolving_spell.id = 900;
        resolving_spell.source_permanent_id = None;
        resolving_spell.source_owner = None;
        resolving_spell.ability_text = None;
        resolving_spell.is_triggered = false;
        resolving_spell.card_id = "test_spell".into();
        let mut event = DamageEvent::noncombat(
            source,
            1,
            "Grizzly Bears LKI",
            DamageRecipient::Player(0),
            1,
        );
        event.source.zone_change_generation = Some(old_generation);
        let completed = engine
            .process_or_park_damage_batch(
                &resolving_spell,
                vec![DamageSpec {
                    event,
                    source_has_deathtouch: true,
                    source_has_lifelink: true,
                }],
                &mut Vec::new(),
            )
            .expect("damage batch processes")
            .expect("unprevented damage completes immediately");
        let source = &completed[0].spec.event.source;
        assert_eq!(source.zone_change_generation, Some(old_generation));
        assert_eq!(source.controller, 0);
        assert!(source.wither);
        assert_eq!(source.colors, vec![Color::Green]);
        assert_eq!(source.types, vec!["Creature", "Bear"]);
        assert_eq!(source.label, "Grizzly Bears LKI");
        assert!(completed[0].spec.source_has_deathtouch);
        assert!(completed[0].spec.source_has_lifelink);
    }

    #[test]
    fn direct_combat_damage_to_permanent_returns_captured_source_snapshot() {
        let decks = Some(vec![
            vec!["grizzly_bears".into(); 7],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_233,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let source = move_bear_to_battlefield(&mut engine);
        let recipient = move_bear_to_battlefield(&mut engine);
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let event = DamageEvent::combat(
            source,
            0,
            "Grizzly Bears combat snapshot",
            DamageRecipient::Permanent(recipient),
            2,
        );

        // This captured event is returned to the direct combat fast path for its
        // permanent-recipient branches, including attacker-to-blocker damage.
        let (result, captured_event) = engine
            .process_or_park_combat_damage(event, false, false, &mut Vec::new())
            .expect("combat damage processes")
            .expect("no replacement choice is needed");
        assert_eq!(result.dealt, 2);
        assert_eq!(
            captured_event.recipient,
            DamageRecipient::Permanent(recipient)
        );
        engine
            .commit_damage_result(&captured_event, result, false, &mut Vec::new())
            .expect("the captured event commits damage to the recipient");
        assert_eq!(engine.state.objects[&recipient].damage, 2);

        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("the source leaves after combat damage");
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(1),
        )
        .expect("the same ObjectId returns under another controller");
        engine.state.objects.get_mut(&source).unwrap().card_id = "serra_angel".into();
        assert_ne!(
            engine
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            source_generation
        );
        assert_eq!(engine.controller_of(source), Some(1));
        assert_eq!(captured_event.source.object_id, source);
        assert_eq!(
            captured_event.source.zone_change_generation,
            Some(source_generation)
        );
        assert_eq!(captured_event.source.controller, 0);
        assert_eq!(captured_event.source.colors, vec![Color::Green]);
        assert_eq!(captured_event.source.types, vec!["Creature", "Bear"]);
        assert_eq!(captured_event.source.label, "Grizzly Bears combat snapshot");
    }

    #[test]
    fn chosen_damage_keeps_receipt_generation_when_it_aliases_the_ability_source() {
        let decks = Some(vec![
            vec!["grizzly_bears".into(); 7],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_232,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let source = move_bear_to_battlefield(&mut engine);
        let recipient = move_bear_to_battlefield(&mut engine);
        let ability_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6AddKeyword(Keyword::Wither),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .expect("ability source leaves");
        engine.state.continuous_effects.clear();
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(1),
        )
        .expect("same ObjectId returns under the other player");
        let returned_generation = engine.state.zone_change_generation[&source];
        engine
            .state
            .objects
            .get_mut(&source)
            .expect("returned source")
            .card_id = "serra_angel".into();
        let mut values = engine.copiable_values_for(source).expect("copiable values");
        values.face.types = vec!["Artifact".into()];
        engine
            .state
            .objects
            .get_mut(&source)
            .expect("returned source")
            .copiable_values = Some(values);
        assert_ne!(ability_generation, returned_generation);
        assert_eq!(engine.controller_of(source), Some(1));

        let mut ability = source_item(900, ability_generation);
        ability.source_permanent_id = Some(source);
        ability.source_owner = Some(0);
        let mut event = DamageEvent::noncombat(
            source,
            0,
            "chosen source",
            DamageRecipient::Permanent(recipient),
            1,
        );
        event.source.zone_change_generation = Some(returned_generation);
        let completed = engine
            .process_or_park_damage_batch(
                &ability,
                vec![DamageSpec {
                    event,
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("damage completes")
            .expect("no replacement choice is needed");

        let prepared = &completed[0].spec.event.source;
        assert_eq!(prepared.zone_change_generation, Some(returned_generation));
        assert_eq!(prepared.controller, 1);
        assert!(!prepared.wither, "the returned incarnation lacks Wither");
        assert_eq!(prepared.colors, vec![Color::White]);
        assert_eq!(prepared.types, vec!["Artifact"]);
        engine
            .commit_completed_damage_batch(&completed, &mut Vec::new())
            .expect("damage commits");
        assert_eq!(engine.state.objects[&recipient].damage, 1);
        assert_eq!(
            engine.state.objects[&recipient].counter_count(CounterKind::MinusOneMinusOne),
            0,
            "the old ability source's Wither must not affect returned-source damage"
        );
    }

    #[test]
    fn parked_prevention_keeps_old_damage_source_and_commits_once() {
        let decks = Some(vec![
            vec!["grizzly_bears".into(); 7],
            vec!["island".into(); 7],
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            305_231,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let source = move_bear_to_battlefield(&mut engine);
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
            Some(1),
        )
        .expect("same object returns under the other player");
        assert_ne!(
            engine
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            old_generation
        );
        engine.add_damage_prevention(
            None,
            "first fixed shield",
            DamagePreventionScope::Recipient(1),
            DamagePreventionAmount::FixedPerEvent(1),
        );
        engine.add_damage_prevention(
            None,
            "second fixed shield",
            DamagePreventionScope::Recipient(1),
            DamagePreventionAmount::FixedPerEvent(1),
        );
        let mut item = source_item(900, 0);
        item.source_permanent_id = None;
        item.source_owner = None;
        item.is_triggered = false;
        item.card_id = "test_spell".into();
        let mut event = DamageEvent::noncombat(
            source,
            0,
            "Grizzly Bears LKI",
            DamageRecipient::Player(1),
            3,
        );
        event.source.zone_change_generation = Some(old_generation);
        assert!(engine
            .process_or_park_damage_batch(
                &item,
                vec![DamageSpec {
                    event,
                    source_has_deathtouch: false,
                    source_has_lifelink: false,
                }],
                &mut Vec::new(),
            )
            .expect("damage batch parks for the prevention order")
            .is_none());
        let Some(super::super::replacement::PendingReplacementEvent::Damage(mut batch)) =
            engine.state.pending_replacement_event.take()
        else {
            panic!("two prevention effects require an order choice")
        };
        engine.state.pending_resolution = None;
        assert_eq!(
            batch.damage[0].spec.event.source.zone_change_generation,
            Some(old_generation)
        );
        assert_eq!(batch.damage[0].spec.event.source.controller, 0);
        assert_eq!(batch.damage[0].spec.event.source.colors, vec![Color::Green]);
        assert_eq!(
            batch.damage[0].spec.event.source.types,
            vec!["Creature", "Bear"]
        );
        assert_eq!(batch.damage[0].spec.event.source.label, "Grizzly Bears LKI");

        let first = batch.applications[0].clone();
        engine
            .apply_damage_replacement_application(
                &mut batch,
                first.event_index,
                first.application,
                &mut Vec::new(),
            )
            .expect("apply the selected shield");
        let DamageBatchProgress::Complete(completed) = engine
            .advance_damage_batch(batch, &mut Vec::new())
            .expect("the single remaining shield completes")
        else {
            panic!("one remaining fixed shield should not require another choice")
        };
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].result.dealt, 1);
        engine
            .commit_completed_damage_batch(&completed, &mut Vec::new())
            .expect("damage completion commits once");
        assert_eq!(engine.state.players[1].life, 19);
        assert_eq!(
            engine.state.turn_history.current.dealt_damage_objects,
            vec![(source, old_generation)]
        );
    }
}
