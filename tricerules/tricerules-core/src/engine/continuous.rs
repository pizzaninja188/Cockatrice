//! Continuous-effect lifecycle.
//!
//! Rules-visible characteristic evaluation lives in `characteristics`; the CR 704 fixed-point
//! loop lives in `state_based`. This module owns creation and expiry of active effects.

use super::resolution::resolve_creature_scope;
use super::*;

mod early_static;
mod land_mana;
pub(super) use early_static::materialize_early_static_components;

#[cfg(test)]
mod land_mana_tests;

/// The rules event that causes a counter placement. Ordinary effect placements participate in
/// the CR 614.16 replacement. Entry counters are replaced on their finalized entry event before
/// entering this funnel; costs, turn-based actions, and damage results do not participate.
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CounterPlacementOrigin {
    Effect,
    Cost,
    TurnBased,
    Entry,
    Damage,
}

#[derive(Clone)]
struct ActivatedAbilityCandidate {
    occurrence: ActivatedAbilityOccurrence,
    /// The cost this offer pays instead of the ability's own; `definition` already carries it.
    alternative_cost: Option<ManaCost>,
    definition: ActivatedAbilityDef,
    granted: bool,
}

impl ActivatedAbilityCandidate {
    fn slot(&self) -> ActivatedAbilitySlot {
        ActivatedAbilitySlot {
            occurrence: self.occurrence.clone(),
            alternative_cost: self.alternative_cost.clone(),
        }
    }
}

/// One live ability with a stable recipient slot and captured occurrence/provenance. The
/// physical activating object stays separate from the definition that supplies its presentation.
#[derive(Debug, Clone)]
pub(super) struct EffectiveActivatedAbility {
    pub slot: u32,
    pub definition: ActivatedAbilityDef,
    pub occurrence: ActivatedAbilityOccurrence,
    pub presentation_definition: Option<AbilityDefinitionId>,
    pub granted: bool,
    /// The cost this offer pays instead of the ability's own; `definition` already carries it.
    pub alternative_cost: Option<ManaCost>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LoyaltyXRange {
    pub min_x: u32,
    pub max_x: u32,
    zero_x_delta: i32,
}

impl LoyaltyXRange {
    pub fn delta_for(self, x_value: u32) -> Option<i32> {
        if x_value < self.min_x || x_value > self.max_x {
            return None;
        }
        let delta = i64::from(self.zero_x_delta).checked_sub(i64::from(x_value))?;
        i32::try_from(delta).ok()
    }
}

impl EffectiveActivatedAbility {
    pub fn authored(
        slot: u32,
        definition: ActivatedAbilityDef,
        identity: AbilityDefinitionId,
    ) -> Self {
        let presentation_definition = (!definition.intrinsic_land_mana).then(|| identity.clone());
        Self {
            slot,
            occurrence: ActivatedAbilityOccurrence::Printed(identity),
            definition,
            presentation_definition,
            granted: false,
            alternative_cost: None,
        }
    }

    /// Engine text for this offer. An alternative cost names itself, because the printed line
    /// shows the cost it replaces.
    pub fn fallback_text(&self, face_name: &str) -> String {
        match &self.alternative_cost {
            Some(cost) => {
                // One Equipment can have several equip abilities (Luxior, Giada's Gift), so the
                // label keeps what each may be attached to.
                let mut words = vec!["Equip".to_string()];
                for effect in &self.definition.effect {
                    match effect {
                        SpellEffectKind::EquipPlaneswalker { .. } => {
                            words.push("planeswalker".to_string());
                        }
                        SpellEffectKind::Equip { target } => {
                            words.extend(target.required_supertypes.iter().cloned());
                            words.extend(target.required_subtypes.iter().cloned());
                        }
                        _ => {}
                    }
                }
                format!("{} {cost} (alternative cost)", words.join(" "))
            }
            None => self
                .definition
                .fallback_text_with_path(face_name, &self.ability_path()),
        }
    }

    /// Where this occurrence's authored node publishes. A printed or static-granted ability
    /// publishes at its definition; a resolving grant at the node fixed on the granting card.
    pub fn presentation_node(&self) -> Option<crate::state::PresentationNode> {
        if let Some(definition) = &self.presentation_definition {
            return Some(super::presentation::definition_presentation_node(
                definition,
            ));
        }
        match &self.occurrence {
            ActivatedAbilityOccurrence::Granted(TriggerAbilityOrigin::ResolvingGrant {
                presentation: Some(node),
                ..
            }) if !self.definition.intrinsic_land_mana => Some(node.clone()),
            _ => None,
        }
    }

    pub fn ability_path(&self) -> Vec<tricerules_card_model::AbilityId> {
        self.presentation_definition
            .as_ref()
            .map(|definition| definition.ability_path.clone())
            .unwrap_or_else(|| vec![self.definition.ability_id.clone()])
    }
}

/// State form of [`GameEngine::can_player_gain_life`], for events prepared before they are committed.
pub(super) fn player_can_gain_life(
    state: &GameState,
    registry: &'static CardRegistry,
    player: PlayerId,
) -> bool {
    if state
        .player_idx(player)
        .is_none_or(|index| state.players[index].has_lost)
    {
        return false;
    }
    !state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .any(|source| {
            active_static_abilities_from(state, registry, source)
                .iter()
                .any(|ability| {
                    let StaticAbilityDef::ProhibitLifeGain { players } = &ability.definition else {
                        return false;
                    };
                    super::characteristics::printed_static_source_is_available(
                        state, registry, source,
                    ) && super::characteristics::characteristics_from(state, registry, source)
                        .is_some_and(|characteristics| {
                            super::history::relative_player_set_contains(
                                state,
                                *players,
                                characteristics.controller,
                                player,
                            )
                        })
                })
        })
}

impl GameEngine {
    /// CR 613.7n: entry-created continuous effects follow the entrant's own simultaneous statics.
    pub(super) fn order_new_entry_statics_before_modifiers(
        &mut self,
        oid: ObjectId,
        static_start: usize,
    ) {
        let boundary = self.state.continuous_effects[..static_start]
            .iter()
            .position(|effect| {
                effect.timestamp == self.state.command_index
                    && effect.trigger_grant_origin.is_none()
                    && matches!(effect.affected, AffectedScope::Single(target) if target == oid)
            });
        if let Some(boundary) = boundary {
            let statics = self.state.continuous_effects.split_off(static_start);
            self.state
                .continuous_effects
                .splice(boundary..boundary, statics);
        }
    }

    /// CR 702.195: Storied is a static ability that establishes an irreversible player
    /// designation. This check runs at every state-stabilization seam that can precede trigger
    /// matching or state-based actions.
    pub(super) fn refresh_enduring_story_designations(&mut self) -> bool {
        let mut newly_designated = Vec::new();
        for (player_index, player) in self.state.players.iter().enumerate() {
            if player.has_enduring_story {
                continue;
            }
            let battlefield = player.battlefield.clone();
            let has_storied = battlefield
                .iter()
                .copied()
                .any(|oid| self.permanent_has_active_storied(oid));
            if !has_storied {
                continue;
            }
            let qualifying = battlefield
                .iter()
                .copied()
                .filter(|oid| {
                    self.characteristics(*oid).is_some_and(|characteristics| {
                        characteristics.is_artifact()
                            || characteristics.has_type("Saga")
                            || characteristics.is_legendary()
                    })
                })
                .count();
            if qualifying >= 3 {
                newly_designated.push(player_index);
            }
        }
        for player_index in &newly_designated {
            self.state.players[*player_index].has_enduring_story = true;
        }
        !newly_designated.is_empty()
    }

    pub(super) fn active_static_abilities(
        &self,
        oid: ObjectId,
    ) -> Vec<tricerules_card_model::IdentifiedStaticAbility> {
        self.memoized_active_static_abilities(oid, || self.compute_active_static_abilities(oid))
    }

    fn compute_active_static_abilities(
        &self,
        oid: ObjectId,
    ) -> Vec<tricerules_card_model::IdentifiedStaticAbility> {
        active_static_abilities_from(&self.state, self.registry, oid)
    }

    pub(super) fn active_static_ability_definitions(&self, oid: ObjectId) -> Vec<StaticAbilityDef> {
        // Most permanents have no static abilities; settle that before the availability check,
        // which evaluates the early layers and removal effects.
        let abilities = self.active_static_abilities(oid);
        if abilities.is_empty() || !self.printed_static_source_available(oid) {
            return Vec::new();
        }
        abilities
            .into_iter()
            .map(|ability| ability.definition)
            .collect()
    }

    /// The live condition context of a static ability on `source`, controlled by `controller`.
    pub(super) fn static_source_condition_context(
        &self,
        source: ObjectId,
        controller: PlayerId,
    ) -> ConditionContext<'_> {
        ConditionContext {
            controller,
            source_object_id: source,
            source_zone_change: self
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        }
    }

    /// CR 604.1 / 611.3a: active static definitions on `source` whose "as long as" wrapper
    /// condition currently holds, for consumers queried outside the layer pipeline (cleanup hand
    /// size, cost totals, trigger instances). The registry admits wrapper conditions only on
    /// layer-free statics, so evaluating them here cannot reenter characteristic computation
    /// for a layer the condition would depend on. Layer and materialization code must keep using
    /// the unfiltered [`Self::active_static_ability_definitions`].
    pub(super) fn applying_layer_free_static_definitions(
        &self,
        source: ObjectId,
    ) -> Vec<StaticAbilityDef> {
        self.applying_layer_free_statics(source)
            .map(|(_, ability)| ability.definition)
            .collect()
    }

    /// [`Self::applying_layer_free_static_definitions`] with each ability's position among the
    /// permanent's static abilities and its identity, for permissions a player names or uses up.
    pub(super) fn applying_layer_free_statics(
        &self,
        source: ObjectId,
    ) -> impl Iterator<Item = (usize, tricerules_card_model::IdentifiedStaticAbility)> + '_ {
        let mut abilities = self.active_static_abilities(source);
        if !abilities.is_empty() && !self.printed_static_source_available(source) {
            abilities.clear();
        }
        abilities
            .into_iter()
            .enumerate()
            .filter(move |(_, ability)| self.static_wrapper_condition_holds(source, ability))
    }

    /// Whether one layer-free static ability's own "as long as" condition currently holds, for
    /// consumers that also need the ability's identity (draw replacements).
    pub(super) fn static_wrapper_condition_holds(
        &self,
        source: ObjectId,
        ability: &tricerules_card_model::IdentifiedStaticAbility,
    ) -> bool {
        let Some(condition) = &ability.condition else {
            return true;
        };
        self.controller_of(source).is_some_and(|controller| {
            self.condition_holds(
                condition,
                self.static_source_condition_context(source, controller),
            )
        })
    }

    /// Carth's additional loyalty cost is combined before payment. The actor, the source's
    /// current planeswalker type and controller, and each active static are evaluated live;
    /// callers lock the resulting signed amount in the existing payment plan.
    pub(super) fn effective_loyalty_cost(
        &self,
        actor: PlayerId,
        source: ObjectId,
        printed: i32,
    ) -> Option<i32> {
        let object = self.state.objects.get(&source)?;
        if object.zone != Zone::Battlefield {
            return Some(printed);
        }
        let characteristics = self.characteristics(source)?;
        if !characteristics.has_type("Planeswalker") || characteristics.controller != actor {
            return Some(printed);
        }
        let mut total = printed;
        for permanent in self
            .state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield)
        {
            if self.controller_of(permanent.id) != Some(actor) {
                continue;
            }
            for ability in self.active_static_ability_definitions(permanent.id) {
                if matches!(
                    ability,
                    StaticAbilityDef::ControllerPlaneswalkerLoyaltyCostsAdditionalOne
                ) {
                    total = total.checked_add(1)?;
                }
            }
        }
        Some(total)
    }

    /// Engine-owned inclusive X range for a loyalty cost of `-X` after live fixed loyalty-cost
    /// modifiers. The direct interval calculation avoids scanning the chosen-X domain.
    pub(super) fn loyalty_x_range(
        &self,
        actor: PlayerId,
        source: ObjectId,
    ) -> Option<LoyaltyXRange> {
        let object = self
            .state
            .objects
            .get(&source)
            .filter(|object| object.zone == Zone::Battlefield)?;
        let zero_x_delta = self.effective_loyalty_cost(actor, source, 0)?;
        let a = i64::from(zero_x_delta);
        let loyalty = i64::from(object.counter_count(CounterKind::Loyalty));

        let mut min_x = 0_i64.max(a.checked_sub(i64::from(i32::MAX))?);
        if !self.can_receive_counters(source) {
            min_x = min_x.max(a);
        }
        let max_x = i64::from(i32::MAX)
            .min(a.checked_sub(i64::from(i32::MIN))?)
            .min(a.checked_add(loyalty)?);
        if min_x > max_x {
            return None;
        }

        Some(LoyaltyXRange {
            min_x: u32::try_from(min_x).ok()?,
            max_x: u32::try_from(max_x).ok()?,
            zero_x_delta,
        })
    }

    /// The resolving item's controller is captured on the stack; Ashiok's controller and
    /// ability availability are checked live when the search would begin.
    pub(super) fn prohibits_own_library_search(
        &self,
        resolving_controller: PlayerId,
        searcher: PlayerId,
    ) -> bool {
        if resolving_controller != searcher
            || self
                .state
                .player_idx(searcher)
                .is_none_or(|index| self.state.players[index].has_lost)
        {
            return false;
        }
        self.state.objects.values().any(|object| {
            object.zone == Zone::Battlefield
                && self.controller_of(object.id).is_some_and(|controller| {
                    self.state
                        .player_idx(controller)
                        .is_some_and(|index| !self.state.players[index].has_lost)
                        && self.state.are_opponents(controller, resolving_controller)
                })
                && self
                    .active_static_ability_definitions(object.id)
                    .iter()
                    .any(|ability| {
                        matches!(
                            ability,
                            StaticAbilityDef::OpponentsCannotCauseOwnLibrarySearch
                        )
                    })
        })
    }

    /// Rules-changing permission is live, unlike characteristic effects which may already have
    /// started in an earlier layer. Look for the exact static on each current battlefield source.
    pub(super) fn mana_spend_permission(&self, player: PlayerId) -> ManaSpendPermission {
        let any_color = self
            .state
            .player_idx(player)
            .is_some_and(|index| !self.state.players[index].has_lost)
            && self
                .battlefield_static_sources()
                .iter()
                .flat_map(|source| &source.abilities)
                .any(|ability| {
                    matches!(
                        ability,
                        StaticAbilityDef::AllPlayersMaySpendManaAsThoughAnyColor
                    )
                });
        if any_color {
            ManaSpendPermission::AnyColor
        } else {
            ManaSpendPermission::None
        }
    }

    fn permanent_has_active_storied(&self, oid: ObjectId) -> bool {
        self.active_static_ability_definitions(oid)
            .iter()
            .any(|ability| matches!(ability, StaticAbilityDef::Storied))
    }

    /// Heirloom Auntie / Brambleback Brute: effects saturate; costs preflight the full debit.
    pub(super) fn remove_counters(
        &mut self,
        target: ObjectId,
        kind: CounterKind,
        count: u32,
    ) -> u32 {
        let Some(object) = self
            .state
            .objects
            .get_mut(&target)
            .filter(|o| o.zone == Zone::Battlefield && o.phase_status.is_none())
        else {
            return 0;
        };
        let before = object.counter_count(kind);
        let removed = before.min(count);
        object.set_counter(kind, before - removed);
        if kind == CounterKind::Defense
            && before > 0
            && before == removed
            && self
                .characteristics(target)
                .is_some_and(|c| c.has_type("Battle") && c.has_type("Siege"))
        {
            self.stage_siege_defeat_trigger(target);
        }
        removed
    }

    /// CR 122.5: check the counter move after simulating the removal, because the destination's
    /// counter permission must be evaluated in the state that would exist between removal and
    /// placement. Replacements that change the moved count, including to zero, are applied later
    /// by the shared counter-placement planner. The simulation is private and restores the exact
    /// source counter timestamp before returning.
    fn counter_move_preflight(
        &mut self,
        source: ObjectId,
        destination: ObjectId,
        kind: CounterKind,
    ) -> Option<u32> {
        if source == destination
            || !self.state.objects.get(&destination).is_some_and(|object| {
                object.zone == Zone::Battlefield && object.phase_status.is_none()
            })
        {
            return None;
        }
        let (before, timestamp) = {
            let source_object = self.state.objects.get(&source).filter(|object| {
                object.zone == Zone::Battlefield && object.phase_status.is_none()
            })?;
            (
                source_object.counter_count(kind),
                source_object.counter_timestamps.get(&kind).copied(),
            )
        };
        if before == 0 {
            return None;
        }

        self.state
            .objects
            .get_mut(&source)
            .expect("counter-move source was checked")
            .set_counter(kind, before - 1);
        let can_place = self.can_receive_counters(destination);
        let source_object = self
            .state
            .objects
            .get_mut(&source)
            .expect("counter-move source remains present during preflight");
        source_object.set_counter(kind, before);
        if let Some(timestamp) = timestamp {
            source_object.counter_timestamps.insert(kind, timestamp);
        } else {
            source_object.counter_timestamps.remove(&kind);
        }
        can_place.then_some(before)
    }

    pub(super) fn counter_move_can_complete(
        &mut self,
        source: ObjectId,
        destination: ObjectId,
        kind: CounterKind,
    ) -> bool {
        self.counter_move_preflight(source, destination, kind)
            .is_some()
    }

    /// Tatterkite / Blossombind: consult live copied abilities and attachment membership.
    /// This also runs after an entrant's face is established, before its entry counters.
    pub(super) fn can_receive_counters(&self, target: ObjectId) -> bool {
        if !self
            .state
            .objects
            .get(&target)
            .is_some_and(|o| o.zone == Zone::Battlefield && o.phase_status.is_none())
        {
            return false;
        }
        !self.state.objects.iter().any(|(&source, object)| {
            if !self.printed_static_source_available(source)
            {
                return false;
            }
            self.active_static_ability_definitions(source)
                .iter()
                .any(|ability| {
                match ability {
                    StaticAbilityDef::ProhibitCounters { affected: tricerules_card_model::primitives::CounterPlacementAffected::Self_ } => source == target,
                    StaticAbilityDef::ProhibitCounters { affected: tricerules_card_model::primitives::CounterPlacementAffected::AttachedPermanent } => object.attached_to == Some(AttachmentRecipient::Object(target)),
                    _ => false,
                }
            })
        })
    }

    /// Synchronous helper retained for engine unit fixtures. Gameplay counter placement resolves
    /// through the shared CR 616 proposal planner before committing state.
    #[cfg(test)]
    pub(super) fn place_counters(
        &mut self,
        target: ObjectId,
        kind: CounterKind,
        count: u32,
        origin: CounterPlacementOrigin,
    ) -> u32 {
        let actor = self.controller_of(target).unwrap_or_default();
        self.place_counters_as(actor, target, kind, count, origin)
    }

    /// Place counters for the player named by the placement instruction. Keeping that actor
    /// explicit is required by Lae'zel: the recipient's controller is not necessarily the player
    /// performing the placement.
    #[cfg(test)]
    pub(super) fn place_counters_as(
        &mut self,
        actor: PlayerId,
        target: ObjectId,
        kind: CounterKind,
        count: u32,
        origin: CounterPlacementOrigin,
    ) -> u32 {
        if count == 0 || !self.can_receive_counters(target) {
            return 0;
        }
        let Some(mut event) =
            self.proposed_object_counter_placement(actor, target, [(kind, count)], origin)
        else {
            return 0;
        };
        // Fixtures apply live replacements in source order; gameplay asks for CR 616.1 order.
        while let Some((instance, _)) = self
            .counter_replacement_candidates(&event)
            .into_iter()
            .next()
        {
            Self::apply_counter_replacement(&mut event, &instance);
        }
        let count = event.counters.get(&kind).copied().unwrap_or(0);
        if count == 0 {
            return 0;
        }
        let timestamp = self.state.command_index;
        self.state
            .objects
            .get_mut(&target)
            .expect("validated counter recipient")
            .add_counters(kind, count, timestamp);
        count
    }

    fn active_static_replacement_instances_for_controller(
        &self,
        controller: PlayerId,
        matches: impl Fn(&StaticAbilityDef) -> bool,
    ) -> u32 {
        let mut sources: Vec<_> = self
            .state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield && object.controller == controller)
            .map(|object| object.id)
            .collect();
        sources.sort_unstable();

        let mut instances = 0u32;
        for source in sources {
            for ability in self.active_static_ability_definitions(source) {
                if matches(&ability) {
                    instances = instances.saturating_add(1);
                }
            }
        }
        instances
    }

    /// Apply active token-creation replacements for this recipient before object IDs are minted,
    /// each exactly once (CR 614.5). Every one of them doubles, so the order the affected player
    /// could choose (CR 616.1) never changes the result. A replacement that adds or changes tokens
    /// does not commute with these and needs that choice. A permanent-spell copy that becomes a
    /// token is not created and does not use this path (CR 111.13).
    pub(super) fn token_creation_replaced_count(&self, controller: PlayerId, count: u32) -> u32 {
        let instances =
            self.active_static_replacement_instances_for_controller(controller, |ability| {
                matches!(
                    ability,
                    StaticAbilityDef::DoubleTokensCreatedUnderYourControl
                )
            });
        (0..instances).fold(count, |count, _| count.saturating_mul(2))
    }

    #[cfg(test)]
    pub(super) fn place_counters_with_event(
        &mut self,
        target: ObjectId,
        kind: CounterKind,
        count: u32,
        read_ahead_entry: bool,
        origin: CounterPlacementOrigin,
    ) -> Option<GameEvent> {
        let before = self.state.objects.get(&target)?.counter_count(kind);
        let placed = self.place_counters(target, kind, count, origin);
        if placed == 0 {
            return None;
        }
        let after = self.state.objects.get(&target)?.counter_count(kind);
        Some(GameEvent::CountersPlaced {
            object: TriggerObjectRef {
                object_id: target,
                zone_change_generation: self
                    .state
                    .zone_change_generation
                    .get(&target)
                    .copied()
                    .unwrap_or(0),
                controller_at_event: self.controller_of(target)?,
            },
            kind,
            before,
            after,
            read_ahead_entry,
        })
    }

    /// Commit a counter instruction whose replacement effects were already applied by the
    /// shared counter-placement planner. Entry batches use this only after every replacement
    /// choice for the parent event has finished, so applying Lae'zel or Doubling Season here
    /// again would duplicate the replacement.
    pub(super) fn commit_prepared_entry_counters_with_event(
        &mut self,
        target: ObjectId,
        kind: CounterKind,
        count: u32,
        read_ahead_entry: bool,
    ) -> Option<GameEvent> {
        if count == 0
            || !self
                .state
                .objects
                .get(&target)
                .is_some_and(|object| object.zone == Zone::Battlefield)
        {
            return None;
        }
        let before = self.state.objects.get(&target)?.counter_count(kind);
        let timestamp = self.state.command_index;
        self.state
            .objects
            .get_mut(&target)?
            .add_counters(kind, count, timestamp);
        let after = self.state.objects.get(&target)?.counter_count(kind);
        Some(GameEvent::CountersPlaced {
            object: TriggerObjectRef {
                object_id: target,
                zone_change_generation: self
                    .state
                    .zone_change_generation
                    .get(&target)
                    .copied()
                    .unwrap_or(0),
                controller_at_event: self.controller_of(target)?,
            },
            kind,
            before,
            after,
            read_ahead_entry,
        })
    }

    /// CR 119.7 / 614.17: query the prohibition before committing a life-gain event.
    /// Printed and copied abilities are live only on the battlefield and while not blanked
    /// in layer 6. There is no historical source binding to retain after a zone change.
    ///
    /// Life-setting, exchanges/redistribution, and gain-life costs are not currently supported.
    /// Future upward setters must use the gain funnel; exchanges and gain-life costs must
    /// consult this query before committing any part of their transaction (CR 119.5 / 119.7).
    pub(super) fn can_player_gain_life(&self, player: PlayerId) -> bool {
        player_can_gain_life(&self.state, self.registry, player)
    }

    pub(super) fn continuous_effect_condition_holds(&self, effect: &ContinuousEffect) -> bool {
        let Some(condition) = effect.condition.as_ref() else {
            return true;
        };
        if let AffectedScope::AttachedTo(source) = effect.affected {
            if let Some(AttachmentRecipient::Object(recipient)) = self
                .state
                .objects
                .get(&source)
                .and_then(|source| source.attached_to)
            {
                if super::characteristics::static_component_started_for(
                    &self.state,
                    self.registry,
                    effect,
                    recipient,
                ) {
                    return true;
                }
            }
        }
        let Some(source_oid) = effect.source_id else {
            return false;
        };
        let Some(controller) = self.controller_of(source_oid) else {
            return false;
        };
        self.condition_holds(
            condition,
            self.static_source_condition_context(source_oid, controller),
        )
    }

    pub(super) fn player_rule_effect_applies(
        &self,
        effect: &ContinuousEffect,
        pid: PlayerId,
    ) -> bool {
        let AffectedScope::Player(mut affected_player) = effect.affected else {
            return false;
        };
        if effect.duration == EffectDuration::WhileSourceOnBattlefield {
            let Some(source) = effect.source_id else {
                return false;
            };
            let source_still_has_rule_ability = self
                .active_static_ability_definitions(source)
                .iter()
                .any(|ability| match (&effect.kind, ability) {
                    (
                        ContinuousEffectKind::ExtraLandPlays(effect_count),
                        StaticAbilityDef::ExtraLandPlays {
                            count: ability_count,
                        },
                    ) => effect_count == ability_count,
                    (
                        ContinuousEffectKind::PlayLandsFromOwnGraveyard,
                        StaticAbilityDef::PlayLandsFromOwnGraveyard,
                    ) => true,
                    _ => false,
                });
            if !source_still_has_rule_ability {
                return false;
            }
            affected_player = self.controller_of(source).unwrap_or(affected_player);
        }
        affected_player == pid
    }

    /// CR 305.2: the number of lands `pid` can play this turn: one, plus every active
    /// `ExtraLandPlays` rule effect, whether a static ability keeps it (Exploration) or a
    /// resolved spell or ability made it for this turn (Explore).
    pub(super) fn land_plays_allowed_this_turn(&self, pid: PlayerId) -> u32 {
        self.state
            .continuous_effects
            .iter()
            .filter(|effect| self.player_rule_effect_applies(effect, pid))
            .filter_map(|effect| match effect.kind {
                ContinuousEffectKind::ExtraLandPlays(count) => Some(count),
                _ => None,
            })
            .fold(1, u32::saturating_add)
    }

    /// CR 702.11c: whether `caster` is stopped from targeting `player` with a spell or ability.
    /// Only that player's opponents are stopped; the player and any teammate still may.
    pub(super) fn player_hexproof_from(&self, player: PlayerId, caster: PlayerId) -> bool {
        self.state.are_opponents(player, caster)
            && self.state.continuous_effects.iter().any(|effect| {
                effect.kind == ContinuousEffectKind::PlayerHexproof
                    && self.player_rule_effect_applies(effect, player)
            })
    }

    /// CR 305.2a-b / 305.3: whether `pid` may play another land now, as far as the turn and the
    /// land-play count are concerned. Only the active player can play lands, so the turn's one
    /// `lands_played_this_turn` counter is that player's count. Timing, priority and the card's
    /// zone are the caller's to check.
    pub(super) fn land_play_available(&self, pid: PlayerId) -> bool {
        self.state.active_player_id() == pid
            && self.state.lands_played_this_turn < self.land_plays_allowed_this_turn(pid)
    }

    pub(super) fn can_play_lands_from_own_graveyard(&self, pid: PlayerId) -> bool {
        self.state.continuous_effects.iter().any(|effect| {
            self.player_rule_effect_applies(effect, pid)
                && effect.kind == ContinuousEffectKind::PlayLandsFromOwnGraveyard
        })
    }

    /// CR 604.3 / 611.3: when a permanent with static anthem abilities enters the battlefield,
    /// push the corresponding `WhileSourceOnBattlefield` continuous effects. The LTB drain in
    /// `move_object_to_zone` removes them when the source leaves.
    /// Rebuild a battlefield permanent's source-bound static effects after its effective face
    /// changes without a zone change: transform or flip (CR 712.9), or new copiable values from
    /// becoming a copy or a copy effect ending (CR 707.2, 613.2). No ETB event is emitted.
    pub(super) fn refresh_static_abilities(&mut self, permanent_id: ObjectId) {
        let from_this = |source_id: Option<ObjectId>, duration: &EffectDuration| {
            source_id == Some(permanent_id) && *duration == EffectDuration::WhileSourceOnBattlefield
        };
        self.state
            .continuous_effects
            .retain(|effect| !from_this(effect.source_id, &effect.duration));
        self.state
            .damage_prevention_effects
            .retain(|effect| !from_this(effect.source_id, &effect.duration));
        self.state
            .damage_modifications
            .retain(|effect| !from_this(effect.source_id, &effect.duration));
        self.emit_static_abilities_on_enter(permanent_id);
    }

    pub(super) fn emit_static_abilities_on_enter(&mut self, object_id: ObjectId) {
        let Some(object) = self.state.objects.get(&object_id) else {
            return;
        };
        if object.face_down {
            return;
        }
        // CR 604.2 / 611.2: a static ability's continuous effect is created by the permanent's
        // controller, and `CreatureScopeController::YouControl` scopes off this value. Reading the owner
        // here would make a reanimated Glorious Anthem pump its *former* controller's creatures.
        let controller = object.controller;
        let card_id = object.card_id.clone();
        let effective_name = self.effective_face(object_id).map(|face| face.name.clone());
        let mut statics = Vec::new();
        if let Some(faces) = self.room_faces(object_id) {
            for door in self
                .state
                .room_states
                .get(&object_id)
                .copied()
                .unwrap_or_default()
                .unlocked_indices()
            {
                for ability in &faces[door].static_abilities {
                    statics.push((
                        self.ability_definition(object_id, door, vec![ability.ability_id.clone()]),
                        ability.clone(),
                    ));
                }
            }
        } else if let Some(face) = self.effective_face(object_id) {
            for ability in face.static_abilities.iter().chain(
                face.class_level_bars
                    .iter()
                    .flat_map(|bar| &bar.static_abilities),
            ) {
                statics.push((
                    self.ability_definition(
                        object_id,
                        object.face_up_index,
                        vec![ability.ability_id.clone()],
                    ),
                    ability.clone(),
                ));
            }
        }
        let source_zone_change = self
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        let timestamp = self.state.command_index;
        let static_effect = |affected, kind, condition| ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(object_id),
            affected,
            kind,
            condition,
            duration: EffectDuration::WhileSourceOnBattlefield,
            timestamp,
        };

        for (definition, mut static_ability) in statics {
            self.bind_linked_type_addition(object_id, &mut static_ability.definition);
            // Store every static component, even while its printed source is suppressed.
            // Evaluation decides availability; refresh must preserve later restoration.
            let static_start = self.state.continuous_effects.len();
            let static_origin = TriggerAbilityOrigin::StaticGrant {
                source_id: object_id,
                source_zone_change,
                definition: definition.clone(),
            };
            self.state
                .continuous_effects
                .extend(materialize_early_static_components(
                    object_id,
                    controller,
                    source_zone_change,
                    timestamp,
                    &definition,
                    &static_ability.definition,
                ));
            // CR 604.1 / 611.3a: a layer-free wrapper condition travels with the materialized
            // rule effect and is reevaluated wherever that effect is queried.
            let ability_condition = static_ability.condition;
            match static_ability.definition {
                StaticAbilityDef::AddTypesToPermanents { .. }
                | StaticAbilityDef::SetColorsOfPermanents { .. }
                | StaticAbilityDef::AllCardsSpellsAndPermanentsAreColorless
                | StaticAbilityDef::AllPlayersMaySpendManaAsThoughAnyColor
                | StaticAbilityDef::ControllerMaySpendManaAsThoughAnyTypeOnSpells { .. }
                | StaticAbilityDef::SourceLoyaltyAbilitiesAtInstantTiming => {
                    // The source-bound loyalty timing rule is read from active definitions at
                    // activation time; it does not materialize a continuous-effect payload.
                }
                StaticAbilityDef::DoubleControllerProliferations => {
                    // CR 701.34a: this replaces the resolving Proliferate action in its
                    // controller's resolution path; it emits no layer effect on entry.
                }
                StaticAbilityDef::GrantKeywordToPermanents { filter, keyword } => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::PermanentsMatching {
                            reference_player: controller,
                            filter: Box::new(filter),
                            exclude: Some(object_id),
                        },
                        ContinuousEffectKind::Layer6AddKeywordFromStatic {
                            keyword,
                            source_zone_change,
                        },
                        None,
                    ));
                }
                StaticAbilityDef::SetBasePowerToughnessOfPermanents {
                    filter,
                    power,
                    toughness,
                } => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::PermanentsMatching {
                            reference_player: controller,
                            filter: Box::new(filter),
                            // The reference for an explicit Source exclusion predicate.
                            exclude: Some(object_id),
                        },
                        match power {
                            Some(power) => ContinuousEffectKind::Layer7bSetPt { power, toughness },
                            None => ContinuousEffectKind::Layer7bSetToughness { toughness },
                        },
                        None,
                    ));
                }
                StaticAbilityDef::Madness { .. }
                | StaticAbilityDef::GraveyardAnthemKeyword { .. }
                | StaticAbilityDef::DiscardToLibrary
                | StaticAbilityDef::DoubleControllerDraws { .. }
                | StaticAbilityDef::LimitDrawsPerTurn { .. }
                | StaticAbilityDef::ReplaceControllerLifeGain(_)
                | StaticAbilityDef::ReplaceMill { .. }
                | StaticAbilityDef::WinControllerInsteadOfEmptyLibraryDraw
                | StaticAbilityDef::ReplaceControllerDrawWithLibraryChoice { .. }
                | StaticAbilityDef::ZurWeirding
                | StaticAbilityDef::MaximumHandSize { .. }
                | StaticAbilityDef::SpellCannotBeCountered
                | StaticAbilityDef::GrantSpellKeyword { .. }
                | StaticAbilityDef::GrantGraveyardKeyword { .. }
                | StaticAbilityDef::MayCastSelfFromGraveyard
                | StaticAbilityDef::MayCastSelfAsThoughFlash
                | StaticAbilityDef::ControllerMayCastSpellsAsThoughFlash { .. }
                | StaticAbilityDef::ControllerSpellsCannotBeCountered { .. }
                | StaticAbilityDef::SpellsAndAbilitiesCannotBeCountered
                | StaticAbilityDef::Storied
                | StaticAbilityDef::AdditionalTriggeredAbilityInstances { .. }
                | StaticAbilityDef::EnteringDoesntCauseTriggers { .. }
                | StaticAbilityDef::ProhibitLifeGain { .. }
                | StaticAbilityDef::ProhibitSpellCasts(_)
                | StaticAbilityDef::ProhibitCounters { .. }
                | StaticAbilityDef::LimitAttackers { .. }
                | StaticAbilityDef::AttackTax { .. }
                | StaticAbilityDef::ControllerMayActivatePlaneswalkerLoyaltyTwicePerTurn
                | StaticAbilityDef::ControllerPlaneswalkerLoyaltyCostsAdditionalOne
                | StaticAbilityDef::OpponentsCannotCauseOwnLibrarySearch
                | StaticAbilityDef::ReplaceCounterPlacement(_)
                | StaticAbilityDef::ExileInsteadOfGraveyard(_)
                | StaticAbilityDef::ContributesToKeywordCosts(_)
                | StaticAbilityDef::DoubleTokensCreatedUnderYourControl
                | StaticAbilityDef::MultiplyManaFromTappedPermanents { .. } => {
                    // Queried at the relevant event; no independent effect record is needed.
                }
                StaticAbilityDef::EntersAsCopy { .. }
                | StaticAbilityDef::EntersAsCopyWithHasteUntilEndOfTurn { .. } => {
                    // CR 614.12 / 707.5 entry replacement, handled before zone commitment in
                    // `engine::replacement`; there is no post-entry continuous effect to emit.
                }
                StaticAbilityDef::EntersPrepared
                | StaticAbilityDef::EntersTapped { .. }
                | StaticAbilityDef::EntersWithChosenBasicLandType { .. }
                | StaticAbilityDef::AsEntersChoose { .. } => {
                    // CR 614.12 entry replacements are evaluated against the proposed event in
                    // `engine::replacement`; there is no post-entry continuous effect to emit.
                }
                StaticAbilityDef::Compleated => {
                    // CR 702.150a describes an entry-only ability, not a persistent layer effect.
                }
                StaticAbilityDef::EntersWithCounters { .. } => {
                    // CR 614.1c / 122.6 entry replacements are evaluated against the proposed
                    // event in `engine::replacement`; there is no post-entry effect to emit.
                }
                StaticAbilityDef::TurnedFaceUpWithCounters { .. } => {
                    // CR 614.1e: applied while turning face up (`engine::turn_face_up`).
                }
                StaticAbilityDef::UntapsDuringOtherPlayersUntapSteps
                | StaticAbilityDef::UntapControlledPermanentsDuringOtherPlayersUntapSteps {
                    ..
                } => {
                    // CR 502.3 turn-based hook, queried at the untap boundary. It emits no
                    // independent continuous-effect record.
                }
                StaticAbilityDef::SelfDoesntUntapDuringUntapStep => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::Single(object_id),
                        ContinuousEffectKind::DoesntUntapDuringUntapStep,
                        None,
                    ));
                }
                StaticAbilityDef::SelfDoesntUntapDuringUntapStepUnless { condition } => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::Single(object_id),
                        ContinuousEffectKind::DoesntUntapDuringUntapStepUnless(Box::new(condition)),
                        None,
                    ));
                }
                StaticAbilityDef::PreventDamage {
                    subject,
                    amount,
                    damage,
                    direction,
                    dealt_by,
                    additional_effect,
                } => {
                    let scope = DamagePreventionScope::StaticSubject {
                        source_id: object_id,
                        controller,
                        subject,
                        direction,
                        dealt_by,
                    };
                    let amount = match amount {
                        StaticDamagePreventionAmount::All => DamagePreventionAmount::All,
                        StaticDamagePreventionAmount::FixedPerEvent(amount) => {
                            DamagePreventionAmount::FixedPerEvent(amount)
                        }
                    };
                    let id = self.state.next_damage_prevention_effect_id;
                    self.state.next_damage_prevention_effect_id = id.saturating_add(1);
                    let source_label = effective_name.clone().unwrap_or_else(|| card_id.clone());
                    let source_presentation = self.replacement_source_presentation(object_id);
                    self.state
                        .damage_prevention_effects
                        .push(ActiveDamagePrevention {
                            id,
                            static_origin: Some(static_origin.clone()),
                            source_id: Some(object_id),
                            source_label,
                            source_presentation,
                            scope,
                            damage,
                            amount,
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            additional_effect,
                        });
                }
                StaticAbilityDef::ModifyDamage {
                    sources,
                    recipients,
                    modification,
                } => {
                    let id = self.state.next_damage_modification_id;
                    self.state.next_damage_modification_id = id.saturating_add(1);
                    let source_label = effective_name.clone().unwrap_or_else(|| card_id.clone());
                    let source_presentation = self.replacement_source_presentation(object_id);
                    self.state
                        .damage_modifications
                        .push(ActiveDamageModification {
                            id,
                            static_origin: Some(static_origin.clone()),
                            source_id: Some(object_id),
                            source_label,
                            source_presentation,
                            sources,
                            recipients,
                            modification,
                            condition: ability_condition,
                            duration: EffectDuration::WhileSourceOnBattlefield,
                        });
                }
                StaticAbilityDef::AnthemPt {
                    filter,
                    condition,
                    delta_power,
                    delta_toughness,
                    count,
                } => {
                    let filter = self.bind_linked_scope(object_id, filter);
                    self.state.continuous_effects.push(static_effect(
                        resolve_creature_scope(&filter, controller, object_id),
                        match count {
                            Some(count) => ContinuousEffectKind::PtModifyByCount {
                                count,
                                power_per_match: delta_power,
                                toughness_per_match: delta_toughness,
                            },
                            None => ContinuousEffectKind::PtModify {
                                delta_power,
                                delta_toughness,
                            },
                        },
                        condition,
                    ));
                }
                StaticAbilityDef::TargetingCostIncrease { .. }
                | StaticAbilityDef::SpellGenericReduction { .. }
                | StaticAbilityDef::SpellManaReduction { .. }
                | StaticAbilityDef::ActivatedAbilityGenericReduction { .. }
                | StaticAbilityDef::ControllerFirstEquipAlternativeCost { .. }
                | StaticAbilityDef::SpecialActionGenericReduction { .. } => {
                    // Evaluated live while an action's targets and total cost are finalized.
                }
                StaticAbilityDef::ProhibitPermanentChange { change, affected } => {
                    let affected = match affected {
                        ProhibitedPermanentScope::AttachedPermanent => {
                            AffectedScope::AttachedTo(object_id)
                        }
                        ProhibitedPermanentScope::Permanents(filter) => {
                            AffectedScope::PermanentsMatching {
                                reference_player: controller,
                                filter,
                                exclude: None,
                            }
                        }
                    };
                    self.state.continuous_effects.push(static_effect(
                        affected,
                        ContinuousEffectKind::ProhibitPermanentChange(change),
                        ability_condition,
                    ));
                }
                StaticAbilityDef::ProhibitActivatedAbilitiesOfAttachedPermanent => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::AttachedTo(object_id),
                        ContinuousEffectKind::ProhibitActivatedAbilities,
                        None,
                    ));
                }
                StaticAbilityDef::AttachedModifier {
                    condition,
                    add_types: _,
                    set_types: _,
                    remove_planeswalker: _,
                    set_name: _,
                    set_colors: _,
                    delta_power,
                    delta_toughness,
                    count,
                    power_per_match,
                    toughness_per_match,
                    set_power,
                    set_toughness,
                    remove_all_abilities,
                    remove_keywords,
                    keywords,
                    protections,
                    activated_abilities,
                    triggered_abilities,
                    restriction,
                    doesnt_untap_during_untap_step,
                    cant_untap,
                } => {
                    let affected = AffectedScope::AttachedTo(object_id);
                    if delta_power != 0 || delta_toughness != 0 {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::PtModify {
                                delta_power,
                                delta_toughness,
                            },
                            condition.clone(),
                        ));
                    }
                    if let Some(count) = count {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::PtModifyByCount {
                                count: count.clone(),
                                power_per_match,
                                toughness_per_match,
                            },
                            condition.clone(),
                        ));
                    }
                    if let (Some(power), Some(toughness)) = (set_power, set_toughness) {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::Layer7bSetPt {
                                power: i64::from(power),
                                toughness: i64::from(toughness),
                            },
                            condition.clone(),
                        ));
                    }
                    if remove_all_abilities {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::Layer6RemoveAllAbilities,
                            condition.clone(),
                        ));
                    }
                    for keyword in remove_keywords {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::Layer6RemoveKeyword(keyword),
                            condition.clone(),
                        ));
                    }
                    for keyword in keywords {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::Layer6AddKeyword(keyword),
                            condition.clone(),
                        ));
                    }
                    for protection in protections {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::Layer6AddProtection(protection),
                            condition.clone(),
                        ));
                    }
                    for ability in activated_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.continuous_effects.push(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantActivatedAbility(Box::new(ability)),
                            condition: None,
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                    for ability in triggered_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.add_triggered_ability_grant(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
                            condition: None,
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                    if !restriction.is_empty() {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::CombatRestriction(restriction),
                            None,
                        ));
                    }
                    if cant_untap {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::ProhibitUntap,
                            condition.clone(),
                        ));
                    }
                    if doesnt_untap_during_untap_step {
                        self.state.continuous_effects.push(static_effect(
                            affected,
                            ContinuousEffectKind::DoesntUntapDuringUntapStep,
                            None,
                        ));
                    }
                }
                StaticAbilityDef::SelfCombatRestriction {
                    restriction,
                    condition,
                } => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::Single(object_id),
                        ContinuousEffectKind::CombatRestriction(restriction),
                        condition,
                    ));
                }
                StaticAbilityDef::CreatureScopeCombatRestriction {
                    filter,
                    restriction,
                } => {
                    self.state.continuous_effects.push(static_effect(
                        resolve_creature_scope(&filter, controller, object_id),
                        ContinuousEffectKind::CombatRestriction(restriction),
                        None,
                    ));
                }
                StaticAbilityDef::ControlsAttached => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::AttachedTo(object_id),
                        ContinuousEffectKind::Layer2Control {
                            controller: ControllerReference::SourceController,
                        },
                        None,
                    ));
                }
                StaticAbilityDef::AnthemKeyword {
                    filter,
                    condition,
                    keyword,
                } => {
                    let filter = self.bind_linked_scope(object_id, filter);
                    self.state.continuous_effects.push(static_effect(
                        resolve_creature_scope(&filter, controller, object_id),
                        ContinuousEffectKind::Layer6AddKeyword(keyword),
                        condition,
                    ));
                }
                StaticAbilityDef::GrantActivatedAbilityToPermanents {
                    filter,
                    activated_abilities,
                } => {
                    let affected = AffectedScope::PermanentsMatching {
                        reference_player: controller,
                        filter: Box::new(filter),
                        // This is the reference for an explicit Source exclusion predicate.
                        exclude: Some(object_id),
                    };
                    for ability in activated_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.add_activated_ability_grant(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantActivatedAbility(Box::new(ability)),
                            condition: None,
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                }
                StaticAbilityDef::HasActivatedAbilitiesOfGraveyardCards { players, filter } => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::Single(object_id),
                        ContinuousEffectKind::GrantActivatedAbilitiesOfGraveyardCards {
                            players,
                            filter: Box::new(filter),
                        },
                        None,
                    ));
                }
                StaticAbilityDef::GrantTriggeredAbilityToPermanents {
                    filter,
                    condition,
                    triggered_abilities,
                } => {
                    let affected = AffectedScope::PermanentsMatching {
                        reference_player: controller,
                        filter: Box::new(filter),
                        // The reference for an explicit Source exclusion predicate, as for the
                        // activated grant above (Hexing Squelcher's "Other creatures").
                        exclude: Some(object_id),
                    };
                    for ability in triggered_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.add_triggered_ability_grant(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
                            condition: condition.clone(),
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                }
                StaticAbilityDef::PermanentTransformation {
                    filter,
                    condition,
                    base_power,
                    base_toughness,
                    keywords,
                    activated_abilities,
                    triggered_abilities,
                    ..
                } => {
                    let affected = AffectedScope::PermanentsMatching {
                        reference_player: controller,
                        filter: Box::new(filter),
                        // The reference for an explicit Source exclusion predicate.
                        exclude: Some(object_id),
                    };
                    if let (Some(power), Some(toughness)) = (base_power, base_toughness) {
                        self.state.continuous_effects.push(ContinuousEffect {
                            trigger_grant_origin: Some(static_origin.clone()),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::Layer7bSetPt { power, toughness },
                            condition: condition.clone(),
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                    for keyword in keywords {
                        self.state.continuous_effects.push(ContinuousEffect {
                            trigger_grant_origin: Some(static_origin.clone()),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::Layer6AddKeyword(keyword),
                            condition: condition.clone(),
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                    for ability in activated_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.add_activated_ability_grant(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantActivatedAbility(Box::new(ability)),
                            condition: condition.clone(),
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                    for ability in triggered_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.add_triggered_ability_grant(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
                            condition: condition.clone(),
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                }
                StaticAbilityDef::ConditionalSelfModifier {
                    condition,
                    remove_creature: _,
                    set_types: _,
                    add_types: _,
                    base_power,
                    base_toughness,
                    delta_power,
                    delta_toughness,
                    keywords,
                    activated_abilities,
                    triggered_abilities,
                    can_attack_as_though_without_defender,
                } => {
                    let affected = AffectedScope::Single(object_id);
                    if let (Some(power), Some(toughness)) = (base_power, base_toughness) {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::Layer7bSetPt { power, toughness },
                            Some(condition.clone()),
                        ));
                    }
                    if delta_power != 0 || delta_toughness != 0 {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::PtModify {
                                delta_power,
                                delta_toughness,
                            },
                            Some(condition.clone()),
                        ));
                    }
                    for keyword in keywords {
                        self.state.continuous_effects.push(static_effect(
                            affected.clone(),
                            ContinuousEffectKind::Layer6AddKeyword(keyword),
                            Some(condition.clone()),
                        ));
                    }
                    for ability in activated_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.continuous_effects.push(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantActivatedAbility(Box::new(ability)),
                            condition: Some(condition.clone()),
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                    for ability in triggered_abilities {
                        let mut granted_definition = definition.clone();
                        granted_definition
                            .ability_path
                            .push(ability.ability_id.clone());
                        self.state.add_triggered_ability_grant(ContinuousEffect {
                            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                                source_id: object_id,
                                source_zone_change,
                                definition: granted_definition,
                            }),
                            source_id: Some(object_id),
                            affected: affected.clone(),
                            kind: ContinuousEffectKind::GrantTriggeredAbility(Box::new(ability)),
                            condition: Some(condition.clone()),
                            duration: EffectDuration::WhileSourceOnBattlefield,
                            timestamp,
                        });
                    }
                    if can_attack_as_though_without_defender {
                        self.state.continuous_effects.push(static_effect(
                            affected,
                            ContinuousEffectKind::AttackAsThoughWithoutDefender,
                            Some(condition),
                        ));
                    }
                }
                StaticAbilityDef::CountScaledSelfPt {
                    count,
                    power_per_match,
                    toughness_per_match,
                } => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::Single(object_id),
                        ContinuousEffectKind::PtModifyByCount {
                            count,
                            power_per_match,
                            toughness_per_match,
                        },
                        None,
                    ));
                }
                StaticAbilityDef::ExtraLandPlays { count } => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::Player(controller),
                        ContinuousEffectKind::ExtraLandPlays(count),
                        None,
                    ));
                }
                StaticAbilityDef::PlayLandsFromOwnGraveyard => {
                    self.state.continuous_effects.push(static_effect(
                        AffectedScope::Player(controller),
                        ContinuousEffectKind::PlayLandsFromOwnGraveyard,
                        None,
                    ));
                }
                // Read live from the permanent by `library_top`.
                StaticAbilityDef::LibraryTopPermission(_) => {}
                StaticAbilityDef::DuplicantImprint { .. } => {}
                StaticAbilityDef::BeginGameOnBattlefield(_) => {}
                StaticAbilityDef::AsForetoldAlternativeCost
                | StaticAbilityDef::ControllerSpellAlternativeCost { .. } => {}
            }
            for effect in &mut self.state.continuous_effects[static_start..] {
                if effect.trigger_grant_origin.is_none() {
                    effect.trigger_grant_origin = Some(static_origin.clone());
                }
            }
        }
    }

    /// Mutable accepted-state publication allocates slots; immutable catalogs only read them.
    /// Build every update before installation so no partially reconciled catalog is observable.
    pub(crate) fn reconcile_activated_ability_slots(&mut self) {
        let mut next = BTreeMap::new();
        let mut recipients: Vec<_> = self
            .state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield)
            .map(|object| object.id)
            .collect();
        recipients.sort_unstable();
        let memo = self.read_memo_scope();
        for source_id in recipients {
            let generation = self
                .state
                .zone_change_generation
                .get(&source_id)
                .copied()
                .unwrap_or(0);
            let mut ledger = self
                .state
                .activated_ability_slots
                .get(&source_id)
                .filter(|ledger| ledger.zone_change_generation == generation)
                .cloned()
                .unwrap_or(ActivatedAbilitySlotLedger {
                    zone_change_generation: generation,
                    slots: Vec::new(),
                });
            // Include authored inactive/private-zone entries as holes, but never let a hidden
            // face's authored span influence its first public slot.
            if !self.state.objects[&source_id].face_down {
                if let Some(face) = self.effective_face(source_id) {
                    let face_index = self
                        .effective_card_identity(source_id)
                        .map_or(0, |(_, index)| index);
                    for ability in &face.activated_abilities {
                        let occurrence = if ability.intrinsic_land_mana {
                            ActivatedAbilityOccurrence::IntrinsicLandMana
                        } else {
                            ActivatedAbilityOccurrence::Printed(self.ability_definition(
                                source_id,
                                face_index,
                                vec![ability.ability_id.clone()],
                            ))
                        };
                        let slot = occurrence.into();
                        if !ledger.slots.contains(&slot) {
                            ledger.slots.push(slot);
                        }
                    }
                }
            }
            let intrinsic = ActivatedAbilityOccurrence::IntrinsicLandMana.into();
            if !ledger.slots.contains(&intrinsic) {
                ledger.slots.push(intrinsic);
            }
            for candidate in self.activated_ability_candidates(source_id) {
                let slot = candidate.slot();
                if !ledger.slots.contains(&slot) {
                    ledger.slots.push(slot);
                }
            }
            // This is an engine resource invariant, never a reject after gameplay costs. Slots
            // grow only with real encountered occurrences, not encoded object identifiers.
            u32::try_from(ledger.slots.len().saturating_sub(1))
                .expect("activated ability slot capacity exhausted");
            next.insert(source_id, ledger);
        }
        drop(memo);
        self.state.activated_ability_slots = next;
    }

    /// CR 113.2c: a removed grant leaves a tombstone, so its stale slot cannot activate a
    /// different occurrence. Reads and rejected commands never allocate or compact slots.
    pub(super) fn effective_activated_abilities(
        &self,
        source_id: ObjectId,
    ) -> Vec<EffectiveActivatedAbility> {
        let generation = self
            .state
            .zone_change_generation
            .get(&source_id)
            .copied()
            .unwrap_or(0);
        let Some(ledger) = self
            .state
            .activated_ability_slots
            .get(&source_id)
            .filter(|ledger| ledger.zone_change_generation == generation)
        else {
            return Vec::new();
        };
        let mut abilities: Vec<_> = self
            .activated_ability_candidates(source_id)
            .into_iter()
            .filter_map(|candidate| {
                let key = candidate.slot();
                let slot = ledger.slots.iter().position(|slot| *slot == key)?;
                // Basic land mana is a rules ability, not a line of Oracle text.
                let presentation_definition = candidate
                    .occurrence
                    .definition()
                    .filter(|_| !candidate.definition.intrinsic_land_mana)
                    .cloned();
                Some(EffectiveActivatedAbility {
                    slot: u32::try_from(slot).expect("reconciled ability slot fits the wire"),
                    definition: candidate.definition,
                    occurrence: candidate.occurrence,
                    presentation_definition,
                    granted: candidate.granted,
                    alternative_cost: candidate.alternative_cost,
                })
            })
            .collect();
        abilities.sort_by_key(|ability| ability.slot);
        abilities
    }

    /// Pure live selection in authored order, then grant timestamp/insertion order.
    fn activated_ability_candidates(&self, source_id: ObjectId) -> Vec<ActivatedAbilityCandidate> {
        let Some(object) = self
            .state
            .objects
            .get(&source_id)
            .filter(|object| object.zone == Zone::Battlefield && object.phase_status.is_none())
        else {
            return Vec::new();
        };
        let face_down = object.face_down;
        let face = (!face_down)
            .then(|| self.effective_face(source_id))
            .flatten();
        let face_index = self
            .effective_card_identity(source_id)
            .map_or(0, |(_, index)| index);
        let removed_at = super::characteristics::latest_active_ability_removal(
            &self.state,
            self.registry,
            source_id,
        );
        let mut abilities = (!face_down
            && removed_at.is_none()
            && super::characteristics::printed_rules_text_is_present(
                &self.state,
                self.registry,
                source_id,
            ))
        .then(|| face.clone())
        .flatten()
        .map(|face| {
            let mut candidates: Vec<_> =
                face.activated_abilities
                    .iter()
                    .filter(|ability| {
                        ability.source_zone == AbilitySourceZone::Battlefield
                            && !ability.intrinsic_land_mana
                    })
                    .map(|ability| {
                        let path = vec![ability.ability_id.clone()];
                        ActivatedAbilityCandidate {
                            occurrence: ActivatedAbilityOccurrence::Printed(
                                self.ability_definition(source_id, face_index, path.clone()),
                            ),
                            definition: ability.clone(),
                            granted: false,
                            alternative_cost: None,
                        }
                    })
                    .collect();
            for retained in &face.retained_activated_abilities {
                let occurrence = ActivatedAbilityOccurrence::Printed(retained.definition.clone());
                // Likeness Looter copying another Likeness Looter card already has the ability;
                // a second instance would add nothing.
                if candidates
                    .iter()
                    .all(|candidate| candidate.occurrence != occurrence)
                {
                    candidates.push(ActivatedAbilityCandidate {
                        occurrence,
                        definition: retained.ability.clone(),
                        granted: false,
                        alternative_cost: None,
                    });
                }
            }
            let level = self.state.class_level(source_id);
            for bar in &face.class_level_bars {
                if bar.level.checked_sub(1) == Some(level) {
                    let ability = &bar.level_ability;
                    let path = vec![ability.ability_id.clone()];
                    candidates.push(ActivatedAbilityCandidate {
                        occurrence: ActivatedAbilityOccurrence::Printed(
                            self.ability_definition(source_id, face_index, path),
                        ),
                        definition: ability.clone(),
                        granted: false,
                        alternative_cost: None,
                    });
                }
                if level >= bar.level {
                    for ability in &bar.activated_abilities {
                        let path = vec![ability.ability_id.clone()];
                        candidates.push(ActivatedAbilityCandidate {
                            occurrence: ActivatedAbilityOccurrence::Printed(
                                self.ability_definition(source_id, face_index, path),
                            ),
                            definition: ability.clone(),
                            granted: false,
                            alternative_cost: None,
                        });
                    }
                }
            }
            candidates
        })
        .unwrap_or_default();
        let Some(characteristics) = self.characteristics(source_id) else {
            return abilities;
        };
        if removed_at.is_none() {
            if let Some((_, ability)) =
                land_mana::derived_intrinsic_land_mana(face.as_deref(), &characteristics)
            {
                abilities.push(ActivatedAbilityCandidate {
                    occurrence: ActivatedAbilityOccurrence::IntrinsicLandMana,
                    definition: ability,
                    granted: false,
                    alternative_cost: None,
                });
            }
        }
        let mut granted: Vec<_> = self
            .state
            .continuous_effects
            .iter()
            .enumerate()
            .filter_map(|(insertion_index, effect)| {
                if !matches!(
                    effect.kind,
                    ContinuousEffectKind::GrantActivatedAbility(_)
                        | ContinuousEffectKind::GrantActivatedAbilitiesOfGraveyardCards { .. }
                ) {
                    return None;
                }
                if removed_at
                    .is_some_and(|position| (effect.timestamp, insertion_index) <= position)
                {
                    return None;
                }
                // CR 604.1 / 611.3: a granted activated ability exists only while the granting
                // continuous effect applies. ConditionalSelfModifier and conditioned
                // AttachedModifier grants must therefore honor their condition here, or a
                // below-threshold Station ability would wrongly stay activatable.
                (super::characteristics::effect_affects(
                    &self.state,
                    self.registry,
                    effect,
                    source_id,
                    &characteristics,
                ) && self.continuous_effect_condition_holds(effect))
                .then(|| {
                    let origin = effect.trigger_grant_origin.as_ref()?;
                    if matches!(origin, TriggerAbilityOrigin::Printed(_)) {
                        return None;
                    }
                    let candidates = match &effect.kind {
                        ContinuousEffectKind::GrantActivatedAbility(ability) => {
                            vec![ActivatedAbilityCandidate {
                                occurrence: ActivatedAbilityOccurrence::Granted(origin.clone()),
                                definition: (**ability).clone(),
                                granted: true,
                                alternative_cost: None,
                            }]
                        }
                        ContinuousEffectKind::GrantActivatedAbilitiesOfGraveyardCards {
                            players,
                            filter,
                        } => self.graveyard_card_ability_candidates(origin, *players, filter),
                        _ => return None,
                    };
                    Some((effect.timestamp, insertion_index, candidates))
                })
                .flatten()
            })
            .collect();
        granted.sort_by_key(|(timestamp, insertion_index, _)| (*timestamp, *insertion_index));
        abilities.extend(
            granted
                .into_iter()
                .flat_map(|(_, _, candidates)| candidates),
        );
        self.append_alternative_equip_offers(source_id, &mut abilities);
        abilities
    }

    /// The abilities a [`StaticAbilityDef::HasActivatedAbilitiesOfGraveyardCards`] with this origin
    /// gives now, in player, graveyard and printed order. Abilities that work only from another
    /// zone are left out, as they are for the permanent's own printed ones (CR 113.6).
    fn graveyard_card_ability_candidates(
        &self,
        origin: &TriggerAbilityOrigin,
        players: RelativePlayerSet,
        filter: &tricerules_card_model::primitives::ZoneCardFilter,
    ) -> Vec<ActivatedAbilityCandidate> {
        let TriggerAbilityOrigin::StaticGrant {
            source_id,
            source_zone_change,
            definition: grant,
        } = origin
        else {
            return Vec::new();
        };
        let Some(controller) = self.controller_of(*source_id) else {
            return Vec::new();
        };
        let mut candidates = Vec::new();
        for player in &self.state.players {
            if !super::history::relative_player_set_contains(
                &self.state,
                players,
                controller,
                player.id,
            ) {
                continue;
            }
            for &card in &player.graveyard {
                let mut abilities: Vec<_> = self
                    .authored_zone_activated_abilities(card, AbilitySourceZone::Battlefield)
                    .into_iter()
                    .filter(|(_, ability, _)| !ability.intrinsic_land_mana)
                    .map(|(_, ability, face_index)| (ability, face_index))
                    .collect();
                let land = self
                    .state
                    .objects
                    .get(&card)
                    .and_then(|object| self.registry.get(&object.card_id))
                    .map(|definition| definition.primary_face())
                    .filter(|face| face.is_land);
                // Most cards have nothing to give, so check that before their characteristics.
                if (abilities.is_empty() && land.is_none())
                    || !zone_card_matches_filter(&self.state, self.registry, card, Some(filter))
                {
                    continue;
                }
                // CR 305.6: a land card with a basic land type has that type's mana ability.
                abilities.extend(
                    land.and_then(|face| {
                        let characteristics =
                            super::card_predicates::zone_card_characteristics_through_layer_5(
                                &self.state,
                                self.registry,
                                card,
                            )?;
                        land_mana::derived_intrinsic_land_mana(Some(face), &characteristics)
                    })
                    .map(|(_, ability)| (ability, 0)),
                );
                let card_zone_change = self.payment_object_ref(card).zone_change_generation;
                candidates.extend(abilities.into_iter().map(|(ability, face_index)| {
                    ActivatedAbilityCandidate {
                        occurrence: ActivatedAbilityOccurrence::OfGraveyardCard(
                            crate::state::GraveyardCardAbility {
                                source_id: *source_id,
                                source_zone_change: *source_zone_change,
                                grant: grant.clone(),
                                card,
                                card_zone_change,
                                definition: self.ability_definition(
                                    card,
                                    face_index,
                                    vec![ability.ability_id.clone()],
                                ),
                            },
                        ),
                        definition: ability,
                        granted: true,
                        alternative_cost: None,
                    }
                }));
            }
        }
        candidates
    }

    /// CR 118.9 / 602.2b: an alternative equip cost is a choice, so it is offered as another way to
    /// activate each equip ability and the printed cost stays. It replaces the whole cost; cost
    /// changes, limits and timing still apply. Every Equipment's offer ends when the player
    /// activates any equip ability this turn.
    fn append_alternative_equip_offers(
        &self,
        source_id: ObjectId,
        abilities: &mut Vec<ActivatedAbilityCandidate>,
    ) {
        if !abilities
            .iter()
            .any(|candidate| candidate.definition.is_equip())
        {
            return;
        }
        let Some(player) = self.controller_of(source_id) else {
            return;
        };
        if self
            .state
            .turn_history
            .current
            .player(player)
            .activated_equip
        {
            return;
        }
        let mut costs: Vec<ManaCost> = Vec::new();
        for permanent in self
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
        {
            if self.controller_of(permanent) != Some(player) {
                continue;
            }
            for ability in self.applying_layer_free_static_definitions(permanent) {
                if let StaticAbilityDef::ControllerFirstEquipAlternativeCost { cost } = ability {
                    if !costs.contains(&cost) {
                        costs.push(cost);
                    }
                }
            }
        }
        let offers: Vec<_> = abilities
            .iter()
            .filter(|candidate| candidate.definition.is_equip())
            .flat_map(|candidate| {
                costs.iter().map(|cost| {
                    let mut offer = candidate.clone();
                    offer.definition.costs = vec![AbilityCost::Mana(cost.clone())];
                    offer.definition.presentation =
                        tricerules_card_model::AbilityPresentation::Fallback;
                    // The ability itself already carries the granted-ability annotation.
                    offer.granted = false;
                    offer.alternative_cost = Some(cost.clone());
                    offer
                })
            })
            .collect();
        abilities.extend(offers);
    }

    /// "This combat" effects end with the combat phase they were created in or before.
    pub(super) fn expire_until_end_of_combat_effects(&mut self) {
        self.state
            .continuous_effects
            .retain(|effect| effect.duration != EffectDuration::UntilEndOfCombat);
    }

    /// CR 514.2: drain ordinary turn effects and extended effects ending during this cleanup.
    pub(super) fn cleanup_until_end_of_turn_effects(&mut self) -> Result<(), EngineError> {
        let active_player = self.state.active_player_id();
        let turn_instance = self.state.turn_instance;
        self.state.continuous_effects.retain(|effect| {
            !effect
                .duration
                .ends_at_cleanup(active_player, turn_instance)
        });
        self.state.graveyard_keyword_grants.clear();
        // CR 702.171b: a saddled permanent stays saddled only until the end of the turn.
        self.state.end_turn_scoped_designations();
        // A phased-out object's default controller can leave when a temporary control effect
        // expires. Reconcile it synchronously before cleanup advances to any other rules work.
        self.reconcile_phased_out_default_controller_departures()?;
        self.state
            .active_event_observers
            .retain(|observer| match &observer.matcher {
                EventObserverMatcher::WhenWatchedObjectDiesThisTurn
                | EventObserverMatcher::NextInstantOrSorceryThisTurn { .. }
                | EventObserverMatcher::NextHandInstantOrSorceryThisTurn { .. }
                | EventObserverMatcher::CreatureCombatDamageToPlayerThisTurn { .. }
                | EventObserverMatcher::CreatureDiesThisTurn { .. } => false,
                EventObserverMatcher::PlayerCastsSpell { duration } => {
                    !duration.ends_at_cleanup(active_player, turn_instance)
                }
                _ => true,
            });
        Ok(())
    }

    /// CR 707.2 / 614.12: expire a committed temporary entry-copy effect, restoring its exact
    /// previous copiable values only if no later copy effect has replaced it.
    pub(super) fn cleanup_temporary_copies(&mut self) -> bool {
        let turn_instance = self.state.turn_instance;
        let effects = std::mem::take(&mut self.state.active_temporary_copies);
        let mut remaining = Vec::with_capacity(effects.len());
        let mut changed = false;
        let mut restored = Vec::new();
        for effect in effects {
            let current_generation = self
                .state
                .zone_change_generation
                .get(&effect.object_id)
                .copied()
                .unwrap_or(0);
            let current_object = self.state.objects.get(&effect.object_id);
            if current_generation != effect.zone_change_generation
                || !current_object.is_some_and(|object| object.zone == Zone::Battlefield)
            {
                continue;
            }
            if effect.expires_at_cleanup_turn_instance > turn_instance {
                remaining.push(effect);
                continue;
            }
            let Some(object) = self.state.objects.get_mut(&effect.object_id) else {
                continue;
            };
            if object.copy_revision != effect.installed_copy_revision {
                // A later copy effect is now authoritative. Expiring a shadowed effect must not
                // invalidate linked choices or disturb the later copy's copiable values.
                continue;
            }
            object.copiable_values = effect.baseline.copiable_values;
            object.active_copy_occurrence = effect.baseline.active_copy_occurrence;
            object.copy_revision = object.copy_revision.saturating_add(1);
            restored.push((
                effect.object_id,
                current_generation,
                effect.baseline.printed_ability_uses,
            ));
            changed = true;
        }
        self.state.active_temporary_copies = remaining;
        for (object_id, generation, printed_ability_uses) in restored {
            self.take_printed_ability_uses(object_id, generation);
            for (occurrence, uses) in printed_ability_uses {
                let key = self.persistent_activation_use_key(object_id, occurrence);
                self.state.activation_uses_per_object.insert(key, uses);
            }
            self.refresh_static_abilities(object_id);
        }
        changed
    }

    /// CR 101.2: whether a static "can't" ability currently forbids `change` for this
    /// permanent. Every path that would make the change consults this one predicate.
    pub(super) fn permanent_change_prohibited(
        &self,
        object_id: ObjectId,
        change: ProhibitedPermanentChange,
    ) -> bool {
        let Some(characteristics) = self.characteristics(object_id) else {
            return false;
        };
        self.state.continuous_effects.iter().any(|effect| {
            if !matches!(effect.kind, ContinuousEffectKind::ProhibitPermanentChange(kind) if kind == change)
                || !super::characteristics::effect_affects(
                    &self.state,
                    self.registry,
                    effect,
                    object_id,
                    &characteristics,
                )
            {
                return false;
            }
            let Some(condition) = effect.condition.as_ref() else {
                return true;
            };
            let Some(source_id) = effect.source_id else {
                return false;
            };
            let Some(controller) = self.controller_of(source_id) else {
                return false;
            };
            self.condition_holds(
                condition,
                ConditionContext {
                    controller,
                    source_object_id: source_id,
                    source_zone_change: self
                        .state
                        .zone_change_generation
                        .get(&source_id)
                        .copied()
                        .unwrap_or(0),
                    resolving_spell_id: None,
                    stack_item: None,
                    previous_effect_result: None,
                },
            )
        })
    }

    /// CR 602.5: whether an active rule-changing effect prohibits beginning an activated ability
    /// on this permanent. Its abilities remain in the effective list and are still visible.
    pub(super) fn activated_abilities_prohibited(&self, object_id: ObjectId) -> bool {
        let Some(characteristics) = self.characteristics(object_id) else {
            return false;
        };
        self.state.continuous_effects.iter().any(|effect| {
            matches!(
                effect.kind,
                ContinuousEffectKind::ProhibitActivatedAbilities
            ) && super::characteristics::effect_affects(
                &self.state,
                self.registry,
                effect,
                object_id,
                &characteristics,
            )
        })
    }

    /// CR 502.3: whether the normal untap-step turn-based action excludes this permanent.
    /// Explicit untap effects do not consult this restriction.
    pub(super) fn doesnt_untap_during_untap_step(&self, oid: ObjectId) -> bool {
        let Some(characteristics) = self.characteristics(oid) else {
            return false;
        };
        self.state.continuous_effects.iter().any(|effect| {
            let restricted = match &effect.kind {
                ContinuousEffectKind::DoesntUntapDuringUntapStep => true,
                ContinuousEffectKind::DoesntUntapDuringUntapStepUnless(condition) => {
                    let Some(source_id) = effect.source_id else {
                        return false;
                    };
                    let Some(controller) = self.controller_of(source_id) else {
                        return false;
                    };
                    !self.condition_holds(
                        condition,
                        ConditionContext {
                            controller,
                            source_object_id: source_id,
                            source_zone_change: self
                                .state
                                .zone_change_generation
                                .get(&source_id)
                                .copied()
                                .unwrap_or(0),
                            resolving_spell_id: None,
                            stack_item: None,
                            previous_effect_result: None,
                        },
                    )
                }
                _ => false,
            };
            restricted
                && super::characteristics::effect_affects(
                    &self.state,
                    self.registry,
                    effect,
                    oid,
                    &characteristics,
                )
        })
    }

    /// CR 502.3: this printed/copied static ability adds an untap attempt during each other
    /// player's untap step. A layer-6 remove-all-abilities effect suppresses the hook.
    pub(super) fn untaps_during_other_players_untap_steps(&self, oid: ObjectId) -> bool {
        if !self.printed_static_source_available(oid) {
            return false;
        }
        self.active_static_ability_definitions(oid)
            .contains(&StaticAbilityDef::UntapsDuringOtherPlayersUntapSteps)
    }

    /// CR 502.3: determine nonactive recipients before any part of the untap action changes state.
    pub(super) fn other_player_untap_cohort(&self, active: PlayerId) -> BTreeSet<ObjectId> {
        let candidates = self
            .state
            .objects
            .values()
            .filter(|object| object.zone == Zone::Battlefield && object.phase_status.is_none())
            .filter_map(|object| {
                self.characteristics(object.id)
                    .map(|snapshot| (object.id, snapshot))
            })
            .filter(|(_, snapshot)| snapshot.controller != active)
            .collect::<Vec<_>>();
        let mut groups = Vec::new();
        let mut recipients = BTreeSet::new();
        for (source, snapshot) in &candidates {
            if !self.printed_static_source_available(*source) {
                continue;
            }
            if self.untaps_during_other_players_untap_steps(*source) {
                recipients.insert(*source);
            }
            for ability in self.active_static_ability_definitions(*source) {
                if let StaticAbilityDef::UntapControlledPermanentsDuringOtherPlayersUntapSteps {
                    permanent_types,
                } = ability
                {
                    groups.push((snapshot.controller, permanent_types));
                }
            }
        }
        for (oid, snapshot) in candidates {
            if groups.iter().any(|(controller, types)| {
                *controller == snapshot.controller
                    && (types.is_empty()
                        || types.iter().any(|kind| snapshot.has_type(kind.as_str())))
            }) {
                recipients.insert(oid);
            }
        }
        recipients
    }

    /// CR 514.2: remove marked damage and expire turn-scoped prevention/regeneration shields.
    pub(super) fn cleanup_marked_damage(&mut self) {
        for object in self.state.objects.values_mut() {
            if object.zone == Zone::Battlefield {
                object.damage = 0;
                object.deathtouch_damage = false;
                object.regeneration_shields = 0;
            }
        }
        self.state
            .damage_prevention_effects
            .retain(|effect| effect.duration != EffectDuration::UntilEndOfTurn);
        self.state.damage_prevention_prohibitions.clear();
        self.state.death_replacement_effects.clear();
    }
}

/// The static abilities a face-up, phased-in battlefield permanent has: its unlocked Room
/// doors', or its effective face's plus those of the Class levels it has reached. Whether they
/// function is a separate check ([`super::characteristics::printed_static_source_is_available`]).
pub(super) fn active_static_abilities_from(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> Vec<tricerules_card_model::IdentifiedStaticAbility> {
    super::read_memo::count_evaluation();
    let Some(_object) = state.objects.get(&oid).filter(|object| {
        object.zone == Zone::Battlefield && object.phase_status.is_none() && !object.face_down
    }) else {
        return Vec::new();
    };
    if let Some(faces) = super::room_faces_from(state, registry, oid) {
        return state
            .room_states
            .get(&oid)
            .copied()
            .unwrap_or_default()
            .unlocked_indices()
            .flat_map(|door| faces[door].static_abilities.iter().cloned())
            .collect();
    }
    let Some(face) = super::effective_face_from(state, registry, oid) else {
        return Vec::new();
    };
    let level = state.class_level(oid);
    face.static_abilities
        .iter()
        .cloned()
        .chain(
            face.class_level_bars
                .iter()
                .filter(|bar| level >= bar.level)
                .flat_map(|bar| bar.static_abilities.iter().cloned()),
        )
        .collect()
}

/// Materialize zone-specific statics only after the common zone funnel has cleared
/// battlefield copy state and committed the new incarnation. The record exists even
/// while its land condition is false, preserving the timestamp of graveyard entry.
pub(super) fn emit_graveyard_static_abilities(
    state: &mut GameState,
    registry: &'static CardRegistry,
    source_id: ObjectId,
) {
    let Some(source) = state.objects.get(&source_id) else {
        return;
    };
    if source.zone != Zone::Graveyard {
        return;
    }
    let owner = source.owner;
    let source_zone_change = state
        .zone_change_generation
        .get(&source_id)
        .copied()
        .unwrap_or(0);
    let Some(face) = effective_face_from(state, registry, source_id) else {
        return;
    };
    let abilities = face.static_abilities.clone();
    for ability in abilities {
        let StaticAbilityDef::GraveyardAnthemKeyword { keyword, .. } = ability.definition else {
            continue;
        };
        let definition = super::triggers::ability_definition_from(
            state,
            registry,
            source_id,
            state.objects[&source_id].face_up_index,
            vec![ability.ability_id],
        );
        state.continuous_effects.push(ContinuousEffect {
            source_id: Some(source_id),
            trigger_grant_origin: Some(TriggerAbilityOrigin::StaticGrant {
                source_id,
                source_zone_change,
                definition,
            }),
            affected: AffectedScope::PermanentsMatching {
                reference_player: owner,
                filter: Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: TargetController::You,
                    ..ObjectFilter::default()
                }),
                exclude: None,
            },
            kind: ContinuousEffectKind::Layer6AddKeywordFromStatic {
                keyword,
                source_zone_change,
            },
            condition: None,
            duration: EffectDuration::WhileSourceInGraveyard,
            timestamp: state.command_index,
        });
    }
}

#[cfg(test)]
mod issue_461_activation_prohibition_tests {
    use super::*;
    use std::collections::BTreeMap;

    fn fixture_object(
        id: ObjectId,
        card_id: &str,
        attached_to: Option<AttachmentRecipient>,
    ) -> GameObject {
        GameObject {
            prototyped: false,
            id,
            owner: 0,
            base_controller: 0,
            controller: 0,
            card_id: card_id.into(),
            copiable_values: None,
            token_origin: None,
            token_faces: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            zone: Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power: Some(1),
            toughness: Some(1),
            damage: 0,
            deathtouch_damage: false,
            counters: BTreeMap::new(),
            counter_timestamps: BTreeMap::new(),
            attached_to,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
            phase_status: None,
        }
    }

    #[test]
    fn attached_aura_static_ability_compiles_to_a_live_dynamic_prohibition() {
        let target = r#"(
            id: "test_ability_target",
            name: "Test Ability Target",
            face_id: "test_ability_target",
            types: ["Creature"],
            power: 1,
            toughness: 1,
            keywords: [Flying],
        )"#;
        let aura = r#"(
            id: "test_activation_lock_aura",
            name: "Test Activation Lock Aura",
            face_id: "test_activation_lock_aura",
            types: ["Enchantment", "Aura"],
            spell_effect: [AuraAttach(target: (kind: Creature))],
            static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: ProhibitActivatedAbilitiesOfAttachedPermanent)],
        )"#;
        let registry =
            tricerules_card_model::CardRegistry::from_chunks_and_tokens(&[target, aura], &[])
                .expect("Aura prohibition fixture");
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            461_001,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new engine");
        engine.registry = Box::leak(Box::new(registry));

        let target_id = 20;
        let aura_id = 21;
        engine.state.objects.insert(
            target_id,
            fixture_object(target_id, "test_ability_target", None),
        );
        engine.state.objects.insert(
            aura_id,
            fixture_object(
                aura_id,
                "test_activation_lock_aura",
                Some(AttachmentRecipient::Object(target_id)),
            ),
        );
        engine.state.players[0]
            .battlefield
            .extend([target_id, aura_id]);
        engine.emit_static_abilities_on_enter(aura_id);

        assert!(engine.state.continuous_effects.iter().any(|effect| {
            effect.affected == AffectedScope::AttachedTo(aura_id)
                && effect.kind == ContinuousEffectKind::ProhibitActivatedAbilities
                && effect.duration == EffectDuration::WhileSourceOnBattlefield
        }));
        assert!(engine.activated_abilities_prohibited(target_id));
        assert!(engine
            .characteristics(target_id)
            .is_some_and(|characteristics| characteristics.has_keyword(Keyword::Flying)));

        engine.state.objects.get_mut(&aura_id).unwrap().attached_to = None;
        assert!(!engine.activated_abilities_prohibited(target_id));
        engine.state.objects.get_mut(&aura_id).unwrap().attached_to =
            Some(AttachmentRecipient::Object(target_id));
        assert!(engine.activated_abilities_prohibited(target_id));
        engine.state.objects.get_mut(&aura_id).unwrap().zone = Zone::Graveyard;
        assert!(!engine.activated_abilities_prohibited(target_id));
    }
}

#[cfg(test)]
mod static_permanent_keyword_grant_tests {
    use super::*;
    use tricerules_card_model::primitives::{
        BasicLandType, RelativePlayerSet, TargetObjectExclusion,
    };

    fn fixture(engine: &mut GameEngine, card: &str) -> ObjectId {
        let id = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let mut object = engine.state.objects.values().next().unwrap().clone();
        object.id = id;
        object.owner = 0;
        object.base_controller = 0;
        object.controller = 0;
        object.card_id = card.into();
        object.zone = Zone::Battlefield;
        object.power = None;
        object.toughness = None;
        engine.state.objects.insert(id, object);
        engine.state.players[0].battlefield.push(id);
        engine.emit_static_abilities_on_enter(id);
        id
    }

    fn grant(engine: &GameEngine, id: ObjectId) -> bool {
        engine
            .characteristics(id)
            .unwrap()
            .has_keyword(Keyword::Indestructible)
    }

    #[test]
    fn sword_condition_groups_attached_protection_with_pt() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            49940,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let host = fixture(&mut engine, "grizzly_bears");
        let sword = fixture(&mut engine, "sword_of_war_and_peace");
        engine.state.objects.get_mut(&sword).unwrap().attached_to =
            Some(AttachmentRecipient::Object(host));
        for (players, applies) in [
            (RelativePlayerSet::Opponents, false),
            (RelativePlayerSet::Controller, true),
        ] {
            let mut values = engine.copiable_values_for(sword).unwrap();
            let StaticAbilityDef::AttachedModifier { condition, .. } =
                &mut values.face.static_abilities[0].definition
            else {
                panic!("Sword modifier")
            };
            *condition = Some(GameCondition::ActivePlayer { players });
            engine
                .state
                .objects
                .get_mut(&sword)
                .unwrap()
                .copiable_values = Some(values);
            engine.refresh_source_static_abilities(sword);
            let c = engine.characteristics(host).unwrap();
            assert_eq!(
                (c.power, c.toughness),
                if applies {
                    (Some(4), Some(4))
                } else {
                    (Some(2), Some(2))
                }
            );
            assert_eq!(c.protections.len(), if applies { 2 } else { 0 });
        }
    }

    fn witness_with_sibling(engine: &mut GameEngine, host: ObjectId) -> ObjectId {
        let aura = fixture(engine, "witness_protection");
        engine.state.objects.get_mut(&aura).unwrap().attached_to =
            Some(AttachmentRecipient::Object(host));
        let mut values = engine.copiable_values_for(aura).unwrap();
        let mut sibling = engine
            .registry
            .get("indestructibility")
            .unwrap()
            .primary_face()
            .static_abilities[0]
            .clone();
        sibling.ability_id = tricerules_card_model::AbilityId::new("static_02").unwrap();
        values.face.static_abilities.push(sibling);
        engine.state.objects.get_mut(&aura).unwrap().copiable_values = Some(values);
        engine.refresh_source_static_abilities(aura);
        aura
    }

    #[test]
    fn static_keyword_grant_started_group_does_not_authorize_unstarted_sibling_after_refresh() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_806,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let host = fixture(&mut engine, "grizzly_bears");
        let aura = witness_with_sibling(&mut engine, host);
        assert!(grant(&engine, host));
        // The resolved removal predates refreshed records. Source removal changes existence,
        // so its dependency cannot be bypassed by the refreshed timestamp.
        remove(&mut engine, aura);
        engine
            .state
            .continuous_effects
            .last_mut()
            .unwrap()
            .timestamp = 0;
        engine.state.command_index = 100;
        engine.refresh_source_static_abilities(aura);
        assert!(
            !grant(&engine, host),
            "only Witness's actual multi-layer group started"
        );
        let snapshot = engine.characteristics(host).unwrap();
        assert_eq!(snapshot.names, ["Legitimate Businessperson"]);
        assert_eq!(snapshot.toughness, Some(1));
        engine
            .state
            .continuous_effects
            .retain(|effect| effect.duration != EffectDuration::UntilEndOfTurn);
        assert!(grant(&engine, host));
    }

    #[test]
    fn static_keyword_grant_false_early_condition_and_unattached_scope_create_no_start() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_807,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let host = fixture(&mut engine, "grizzly_bears");
        let aura = witness_with_sibling(&mut engine, host);
        let values = engine
            .state
            .objects
            .get_mut(&aura)
            .unwrap()
            .copiable_values
            .as_mut()
            .unwrap();
        let StaticAbilityDef::AttachedModifier { condition, .. } =
            &mut values.face.static_abilities[0].definition
        else {
            panic!("Witness modifier");
        };
        *condition = Some(GameCondition::ActivePlayer {
            players: RelativePlayerSet::Opponents,
        });
        remove(&mut engine, aura);
        engine.refresh_source_static_abilities(aura);
        let snapshot = engine.characteristics(host).unwrap();
        assert_eq!(snapshot.names, ["Grizzly Bears"]);
        assert_eq!(snapshot.toughness, Some(2));
        assert!(!grant(&engine, host));
        engine.state.active_player_idx = 1;
        assert_eq!(engine.characteristics(host).unwrap().toughness, Some(1));
        engine.state.objects.get_mut(&aura).unwrap().attached_to = None;
        assert_eq!(engine.characteristics(host).unwrap().toughness, Some(2));
    }

    #[test]
    fn static_keyword_grant_started_recipient_and_incarnation_are_not_reused() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_808,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let first = fixture(&mut engine, "grizzly_bears");
        let second = fixture(&mut engine, "grizzly_bears");
        let aura = witness_with_sibling(&mut engine, first);
        remove(&mut engine, aura);
        assert_eq!(engine.characteristics(first).unwrap().toughness, Some(1));
        engine.state.objects.get_mut(&aura).unwrap().attached_to =
            Some(AttachmentRecipient::Object(second));
        assert_eq!(engine.characteristics(first).unwrap().toughness, Some(2));
        assert_eq!(engine.characteristics(second).unwrap().toughness, Some(1));
        engine.state.zone_change_generation.insert(aura, 1);
        assert_eq!(engine.characteristics(second).unwrap().toughness, Some(2));
        engine.refresh_source_static_abilities(aura);
        assert_eq!(engine.characteristics(second).unwrap().toughness, Some(1));
        engine.state.objects.get_mut(&aura).unwrap().face_down = true;
        assert_eq!(engine.characteristics(second).unwrap().toughness, Some(2));
        engine.state.objects.get_mut(&aura).unwrap().face_down = false;
        engine.state.objects.get_mut(&aura).unwrap().zone = Zone::Graveyard;
        assert_eq!(engine.characteristics(second).unwrap().toughness, Some(2));
    }

    #[test]
    fn static_keyword_grant_started_layer_six_grants_keep_nested_ability_identity() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_809,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let host = fixture(&mut engine, "grizzly_bears");
        let aura = witness_with_sibling(&mut engine, host);
        let activated = engine
            .registry
            .get("sol_ring")
            .unwrap()
            .primary_face()
            .activated_abilities[0]
            .clone();
        let StaticAbilityDef::AttachedModifier {
            triggered_abilities: triggers,
            ..
        } = &engine
            .registry
            .get("infernal_scarring")
            .unwrap()
            .primary_face()
            .static_abilities[0]
            .definition
        else {
            panic!("Scarring modifier");
        };
        let triggers = triggers.clone();
        let values = engine
            .state
            .objects
            .get_mut(&aura)
            .unwrap()
            .copiable_values
            .as_mut()
            .unwrap();
        let StaticAbilityDef::AttachedModifier {
            activated_abilities,
            triggered_abilities,
            remove_all_abilities,
            ..
        } = &mut values.face.static_abilities[0].definition
        else {
            panic!("Witness modifier");
        };
        *remove_all_abilities = false;
        *activated_abilities = vec![activated];
        *triggered_abilities = triggers;
        engine.refresh_source_static_abilities(aura);
        remove(&mut engine, aura);
        engine.reconcile_activated_ability_slots();
        assert_eq!(engine.effective_activated_abilities(host).len(), 1);
        let triggered = engine.effective_triggered_abilities(host, "grizzly_bears", 0);
        assert_eq!(triggered.len(), 1);
        let TriggerAbilityOrigin::StaticGrant {
            source_id,
            definition,
            ..
        } = &triggered[0].2
        else {
            panic!("static nested grant");
        };
        assert_eq!(*source_id, aura);
        assert_eq!(definition.ability_path.len(), 2);
        assert_eq!(definition.ability_path[0].as_str(), "static_01");
        assert_eq!(definition.ability_path[1].as_str(), "triggered_01");
        assert_eq!(
            engine.effective_activated_abilities(host)[0]
                .ability_path()
                .len(),
            2
        );
    }

    #[test]
    fn static_keyword_grant_layer_continuation_does_not_preserve_direct_rule_effects() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_810,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let host = fixture(&mut engine, "grizzly_bears");
        let aura = witness_with_sibling(&mut engine, host);
        let values = engine
            .state
            .objects
            .get_mut(&aura)
            .unwrap()
            .copiable_values
            .as_mut()
            .unwrap();
        let StaticAbilityDef::AttachedModifier {
            restriction,
            cant_untap,
            doesnt_untap_during_untap_step,
            remove_all_abilities,
            ..
        } = &mut values.face.static_abilities[0].definition
        else {
            panic!("Witness modifier");
        };
        *remove_all_abilities = false;
        restriction.cant_attack = true;
        *cant_untap = true;
        *doesnt_untap_during_untap_step = true;
        engine.refresh_source_static_abilities(aura);
        assert!(
            engine
                .combat_restrictions_for(host, &engine.characteristics(host).unwrap())
                .cant_attack
        );
        assert!(engine.doesnt_untap_during_untap_step(host));
        let restriction_effect = engine
            .state
            .continuous_effects
            .iter()
            .find(|effect| {
                effect.source_id == Some(aura) && effect.kind == ContinuousEffectKind::ProhibitUntap
            })
            .unwrap()
            .clone();
        assert!(super::super::characteristics::effect_affects(
            &engine.state,
            engine.registry,
            &restriction_effect,
            host,
            &engine.characteristics(host).unwrap()
        ));
        remove(&mut engine, aura);
        engine
            .state
            .continuous_effects
            .last_mut()
            .unwrap()
            .timestamp = 0;
        engine.state.command_index = 100;
        engine.refresh_source_static_abilities(aura);
        let snapshot = engine.characteristics(host).unwrap();
        assert_eq!(snapshot.colors, [Color::White, Color::Green]);
        assert!(!engine.combat_restrictions_for(host, &snapshot).cant_attack);
        assert!(!engine.doesnt_untap_during_untap_step(host));
        assert!(!super::super::characteristics::effect_affects(
            &engine.state,
            engine.registry,
            &restriction_effect,
            host,
            &snapshot
        ));
    }

    #[test]
    fn static_keyword_grant_started_condition_is_not_rechecked_after_its_name_change() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_811,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let host = fixture(&mut engine, "grizzly_bears");
        let aura = witness_with_sibling(&mut engine, host);
        let values = engine
            .state
            .objects
            .get_mut(&aura)
            .unwrap()
            .copiable_values
            .as_mut()
            .unwrap();
        let StaticAbilityDef::AttachedModifier { condition, .. } =
            &mut values.face.static_abilities[0].definition
        else {
            panic!("Witness modifier");
        };
        *condition = Some(GameCondition::Quantity {
            count: CountExpression::Cohort {
                cohort: Cohort::Battlefield(BattlefieldPermanentFilter {
                    any_of: None,
                    controllers: RelativePlayerSet::Controller,
                    exclude_source: false,
                    matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                        kind: tricerules_card_model::primitives::TargetKind::AnyPermanent,
                        name: Some("Grizzly Bears".into()),
                        ..tricerules_card_model::primitives::ObjectFilter::default()
                    }),
                }),
                aggregate: CohortAggregate::Count,
            },
            min: Some(1),
            max: None,
        });
        engine.refresh_source_static_abilities(aura);
        remove(&mut engine, aura);
        let snapshot = engine.characteristics(host).unwrap();
        assert_eq!(snapshot.names, ["Legitimate Businessperson"]);
        assert_eq!(
            snapshot.toughness,
            Some(1),
            "the group started before its own name change"
        );
        assert_eq!(snapshot.colors, [Color::White, Color::Green]);
    }

    #[test]
    fn static_keyword_grant_copied_aura_group_uses_copy_identity_and_survives_donor_departure() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_812,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let host = fixture(&mut engine, "grizzly_bears");
        let donor = witness_with_sibling(&mut engine, host);
        let copy = fixture(&mut engine, "mirrormade");
        let values = engine.copiable_values_for(donor).unwrap();
        let object = engine.state.objects.get_mut(&copy).unwrap();
        object.copiable_values = Some(values);
        object.attached_to = Some(AttachmentRecipient::Object(host));
        engine.refresh_source_static_abilities(copy);
        engine.state.objects.get_mut(&donor).unwrap().zone = Zone::Graveyard;
        remove(&mut engine, copy);
        engine.refresh_source_static_abilities(copy);
        assert_eq!(engine.characteristics(host).unwrap().toughness, Some(1));
        assert!(engine.state.continuous_effects.iter().filter(|effect| effect.source_id == Some(copy))
            .all(|effect| matches!(effect.trigger_grant_origin, Some(TriggerAbilityOrigin::StaticGrant {
                source_id, .. }) if source_id == copy)));
        engine.state.objects.get_mut(&copy).unwrap().copiable_values = None;
        assert_eq!(engine.characteristics(host).unwrap().toughness, Some(2));
    }

    fn remove(engine: &mut GameEngine, source: ObjectId) {
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1_000_000,
        });
    }

    #[test]
    fn static_keyword_grant_refresh_while_suppressed_retains_one_inert_record_and_restores() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_801,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = fixture(&mut engine, "darksteel_forge");
        let ring = fixture(&mut engine, "sol_ring");
        remove(&mut engine, source);
        engine.refresh_source_static_abilities(source);
        engine.refresh_source_static_abilities(source);
        assert!(!grant(&engine, ring));
        assert_eq!(
            engine
                .state
                .continuous_effects
                .iter()
                .filter(|effect| {
                    effect.source_id == Some(source)
                        && matches!(
                            effect.kind,
                            ContinuousEffectKind::Layer6AddKeywordFromStatic { .. }
                        )
                })
                .count(),
            1
        );
        engine
            .state
            .continuous_effects
            .retain(|effect| effect.duration != EffectDuration::UntilEndOfTurn);
        assert!(grant(&engine, ring));
        engine.state.zone_change_generation.insert(source, 1);
        assert!(
            !grant(&engine, ring),
            "retained record cannot cross incarnations"
        );
        engine.refresh_source_static_abilities(source);
        assert!(grant(&engine, ring));
    }

    #[test]
    fn static_keyword_grant_requires_current_copied_face_and_face_up_source() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_802,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = fixture(&mut engine, "darksteel_forge");
        let ring = fixture(&mut engine, "sol_ring");
        let values = engine.copiable_values_for(ring).unwrap();
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = Some(values);
        assert!(!grant(&engine, ring));
        engine.refresh_source_static_abilities(source);
        assert!(!grant(&engine, ring));
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = None;
        engine.refresh_source_static_abilities(source);
        assert!(grant(&engine, ring));
        engine.state.objects.get_mut(&source).unwrap().face_down = true;
        assert!(!grant(&engine, ring));
        engine.state.objects.get_mut(&source).unwrap().face_down = false;
        assert!(grant(&engine, ring));
    }

    #[test]
    fn static_keyword_grant_other_permanents_scope_excludes_its_own_source() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_803,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = fixture(&mut engine, "darksteel_forge");
        let ring = fixture(&mut engine, "sol_ring");
        let mut values = engine.copiable_values_for(source).unwrap();
        let StaticAbilityDef::GrantKeywordToPermanents { filter, .. } =
            &mut values.face.static_abilities[0].definition
        else {
            panic!("Forge static");
        };
        filter.excluded_objects.push(TargetObjectExclusion::Source);
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .copiable_values = Some(values);
        engine.refresh_source_static_abilities(source);
        assert!(!grant(&engine, source));
        assert!(grant(&engine, ring));
    }

    #[test]
    fn class_level_gated_keyword_grant_turns_on_and_off_with_its_bar() {
        let class = r#"(
            id: "class_keyword_fixture", name: "Class Keyword Fixture",
            face_id: "class_keyword_fixture", mana_cost: "{1}",
            types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 2,
                level_ability: (ability_id: "level_two", presentation: Fallback,
                    costs: [Mana("{2}")], effect: [SetClassLevel(level: 2)],
                    timing: SorcerySpeed),
                static_abilities: [(ability_id: "artifact_indestructible",
                    presentation: Fallback,
                    definition: GrantKeywordToPermanents(
                        filter: (kind: AnyPermanent, controller: You,
                            permanent_types: [Artifact]),
                        keyword: Indestructible,
                    ))],
            ), (
                level: 3,
                level_ability: (ability_id: "level_three", presentation: Fallback,
                    costs: [Mana("{3}")], effect: [SetClassLevel(level: 3)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let registry = tricerules_card_model::CardRegistry::from_chunks_and_tokens(
            &[
                class,
                include_str!("../../../tricerules-cards/data/sol_ring.ron"),
            ],
            &[],
        )
        .unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_813,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        let source = fixture(&mut engine, "class_keyword_fixture");
        let ring = fixture(&mut engine, "sol_ring");

        assert!(
            !grant(&engine, ring),
            "level-two keyword grant starts dormant"
        );
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        assert!(engine.change_class_level(source, generation, 2).is_some());
        assert!(grant(&engine, ring));
        assert!(engine.change_class_level(source, generation, 1).is_some());
        assert!(
            !grant(&engine, ring),
            "level-one source no longer grants it"
        );
    }

    #[test]
    fn class_level_activation_keeps_the_entry_timestamp_of_its_static_grant() {
        let class = r#"(
            id: "class_timestamp_fixture", name: "Class Timestamp Fixture",
            face_id: "class_timestamp_fixture", mana_cost: "{1}",
            types: ["Enchantment", "Class"],
            class_level_bars: [(
                level: 2,
                level_ability: (ability_id: "level_two", presentation: Fallback,
                    costs: [Mana("{2}")], effect: [SetClassLevel(level: 2)],
                    timing: SorcerySpeed),
                static_abilities: [(ability_id: "grant_haste", presentation: Fallback,
                    definition: GrantKeywordToPermanents(
                        filter: (kind: Creature, controller: You),
                        keyword: Haste,
                    ))],
            ), (
                level: 3,
                level_ability: (ability_id: "level_three", presentation: Fallback,
                    costs: [Mana("{3}")], effect: [SetClassLevel(level: 3)],
                    timing: SorcerySpeed),
            )],
        )"#;
        let registry = tricerules_card_model::CardRegistry::from_chunks_and_tokens(
            &[
                class,
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
            ],
            &[],
        )
        .unwrap();
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_814,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        engine.registry = Box::leak(Box::new(registry));
        engine.state.command_index = 11;
        let source = fixture(&mut engine, "class_timestamp_fixture");
        let target = fixture(&mut engine, "grizzly_bears");
        let source_generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let grant_timestamp = engine
            .state
            .continuous_effects
            .iter()
            .find(|effect| {
                effect.source_id == Some(source)
                    && matches!(
                        effect.kind,
                        ContinuousEffectKind::Layer6AddKeywordFromStatic {
                            keyword: Keyword::Haste,
                            ..
                        }
                    )
            })
            .expect("the level-two static grant is recorded at entry")
            .timestamp;
        assert_eq!(grant_timestamp, 11);

        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(target),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 12,
        });
        engine.state.command_index = 13;
        assert!(engine
            .change_class_level(source, source_generation, 2)
            .is_some());
        assert!(
            !engine
                .characteristics(target)
                .unwrap()
                .has_keyword(Keyword::Haste),
            "the entry-time grant is older than the later ability-removing effect"
        );
        assert_eq!(
            engine
                .state
                .continuous_effects
                .iter()
                .find(|effect| {
                    effect.source_id == Some(source)
                        && matches!(
                            effect.kind,
                            ContinuousEffectKind::Layer6AddKeywordFromStatic {
                                keyword: Keyword::Haste,
                                ..
                            }
                        )
                })
                .unwrap()
                .timestamp,
            11,
            "leveling activates the existing grant without retimestamping it"
        );

        engine.state.continuous_effects.retain(|effect| {
            !matches!(effect.kind, ContinuousEffectKind::Layer6RemoveAllAbilities)
        });
        assert!(engine
            .characteristics(target)
            .unwrap()
            .has_keyword(Keyword::Haste));
        assert!(engine
            .change_class_level(source, source_generation, 1)
            .is_some());
        assert!(!engine
            .characteristics(target)
            .unwrap()
            .has_keyword(Keyword::Haste));
    }

    #[test]
    fn static_keyword_grant_ignores_false_conditional_and_unattached_removal() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_804,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = fixture(&mut engine, "darksteel_forge");
        let ring = fixture(&mut engine, "sol_ring");
        remove(&mut engine, source);
        engine
            .state
            .continuous_effects
            .last_mut()
            .unwrap()
            .source_id = Some(source);
        engine
            .state
            .continuous_effects
            .last_mut()
            .unwrap()
            .condition = Some(
            tricerules_card_model::primitives::GameCondition::ActivePlayer {
                players: RelativePlayerSet::Opponents,
            },
        );
        assert!(grant(&engine, ring));
        engine.state.active_player_idx = 1;
        assert!(!grant(&engine, ring));
        engine.state.continuous_effects.pop();
        let aura = fixture(&mut engine, "indestructibility");
        remove(&mut engine, source);
        let removal = engine.state.continuous_effects.last_mut().unwrap();
        removal.source_id = Some(aura);
        removal.affected = AffectedScope::AttachedTo(aura);
        removal.duration = EffectDuration::WhileSourceOnBattlefield;
        assert!(grant(&engine, ring), "unattached scope removes no ability");
        engine.state.objects.get_mut(&aura).unwrap().attached_to =
            Some(AttachmentRecipient::Object(source));
        assert!(!grant(&engine, ring));
        engine.state.objects.get_mut(&aura).unwrap().zone = Zone::Graveyard;
        assert!(grant(&engine, ring), "departed removal source is inactive");
    }

    #[test]
    fn static_keyword_grant_basic_land_setting_suppresses_rules_text_and_expiry_restores() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_805,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = fixture(&mut engine, "darksteel_forge");
        let ring = fixture(&mut engine, "sol_ring");
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(source),
            // The artifact first becomes a land; CR 305.7 subtype-only setting requires Land.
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
            timestamp: 1000,
        });
        assert!(!grant(&engine, ring));
        engine.refresh_source_static_abilities(source);
        engine
            .state
            .continuous_effects
            .retain(|effect| effect.duration != EffectDuration::UntilEndOfTurn);
        assert!(grant(&engine, ring));
    }
}

#[cfg(test)]
mod issue_499_effect_counter_replacement_tests {
    use super::*;
    use std::collections::BTreeMap;

    fn fixture_object(id: ObjectId, card_id: &str) -> GameObject {
        GameObject {
            prototyped: false,
            id,
            owner: 0,
            base_controller: 0,
            controller: 0,
            card_id: card_id.into(),
            copiable_values: None,
            token_origin: None,
            token_faces: None,
            copy_revision: 0,
            active_copy_occurrence: None,
            zone: Zone::Battlefield,
            tapped: false,
            summoning_sick: false,
            power: None,
            toughness: None,
            damage: 0,
            deathtouch_damage: false,
            counters: BTreeMap::new(),
            counter_timestamps: BTreeMap::new(),
            attached_to: None,
            regeneration_shields: 0,
            face_up_index: 0,
            face_down: false,
            face_down_effect: None,
            phase_status: None,
        }
    }

    #[test]
    fn ordinary_effect_counter_replacement_excludes_other_placement_origins() {
        let target = r#"(
            id: "counter_target", name: "Counter Target", face_id: "counter_target",
            types: ["Land"],
        )"#;
        let replacement = r#"(
            id: "effect_counter_replacement", name: "Effect Counter Replacement",
            face_id: "effect_counter_replacement", types: ["Enchantment"],
            static_abilities: [(
                ability_id: "static_01", presentation: Fallback,
                definition: ReplaceCounterPlacement((effects_only: true, permanents: Some((controllers: Controller)), modification: Double)),
            )],
        )"#;
        let registry = tricerules_card_model::CardRegistry::from_chunks_and_tokens(
            &[target, replacement],
            &[],
        )
        .expect("typed replacement fixture");

        let registry: &'static tricerules_card_model::CardRegistry = Box::leak(Box::new(registry));
        // Entry counters are proposed for the entering object by the parent entry-event planner
        // (covered by the entry-layer tests); an existing object only receives these origins.
        for (index, (origin, expected)) in [
            (CounterPlacementOrigin::Effect, 2),
            (CounterPlacementOrigin::Cost, 1),
            (CounterPlacementOrigin::TurnBased, 1),
            (CounterPlacementOrigin::Damage, 1),
        ]
        .into_iter()
        .enumerate()
        {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                499_100 + index as u64,
                &[0, 1],
                20,
                None,
                true,
            )
            .expect("new engine");
            engine.registry = registry;
            let target_id = 20;
            let replacement_id = 21;
            engine
                .state
                .objects
                .insert(target_id, fixture_object(target_id, "counter_target"));
            engine.state.objects.insert(
                replacement_id,
                fixture_object(replacement_id, "effect_counter_replacement"),
            );
            engine.state.players[0]
                .battlefield
                .extend([target_id, replacement_id]);

            assert_eq!(
                engine.place_counters(target_id, CounterKind::Storage, 1, origin),
                expected,
                "origin {origin:?}"
            );
            assert_eq!(
                engine.state.objects[&target_id].counter_count(CounterKind::Storage),
                expected,
                "origin {origin:?}"
            );
        }
    }

    #[test]
    fn phased_out_permanent_cannot_receive_counters() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            499_120,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new engine");
        let target = 20;
        engine
            .state
            .objects
            .insert(target, fixture_object(target, "forest"));
        engine.state.players[0].battlefield.push(target);

        assert!(engine.can_receive_counters(target));
        engine.state.objects.get_mut(&target).unwrap().phase_status =
            Some(crate::state::PhasedOutStatus {
                phase_out_under: 0,
                phase_in_due_after_departed_turn: false,
                phase_in_with: None,
                direct_attachment_snapshot: None,
            });
        assert!(
            !engine.can_receive_counters(target),
            "a phased-out permanent has no active counter-receiving status"
        );
    }

    #[test]
    fn phased_out_permanent_cannot_have_counters_removed() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            499_122,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new engine");
        let target = 20;
        let mut object = fixture_object(target, "forest");
        object.set_counter(CounterKind::Storage, 2);
        engine.state.objects.insert(target, object);
        engine.state.players[0].battlefield.push(target);
        engine.state.objects.get_mut(&target).unwrap().phase_status =
            Some(crate::state::PhasedOutStatus {
                phase_out_under: 0,
                phase_in_due_after_departed_turn: false,
                phase_in_with: None,
                direct_attachment_snapshot: None,
            });

        assert_eq!(
            engine.remove_counters(target, CounterKind::Storage, 1),
            0,
            "an effect cannot remove counters from a phased-out permanent"
        );
        assert_eq!(
            engine.state.objects[&target].counter_count(CounterKind::Storage),
            2,
            "phasing preserves the permanent's counter bag"
        );
    }

    #[test]
    fn phased_out_permanent_cannot_supply_a_counter_move() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            499_121,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("new engine");
        let source = 20;
        let destination = 21;
        engine
            .state
            .objects
            .insert(source, fixture_object(source, "forest"));
        engine
            .state
            .objects
            .insert(destination, fixture_object(destination, "forest"));
        engine
            .state
            .objects
            .get_mut(&source)
            .unwrap()
            .set_counter(CounterKind::Storage, 1);
        engine.state.players[0]
            .battlefield
            .extend([source, destination]);

        assert!(engine.counter_move_can_complete(source, destination, CounterKind::Storage));
        engine.state.objects.get_mut(&source).unwrap().phase_status =
            Some(crate::state::PhasedOutStatus {
                phase_out_under: 0,
                phase_in_due_after_departed_turn: false,
                phase_in_with: None,
                direct_attachment_snapshot: None,
            });
        assert!(
            !engine.counter_move_can_complete(source, destination, CounterKind::Storage),
            "a phased-out permanent cannot supply a counter to a move effect"
        );
    }
}

#[cfg(test)]
mod graveyard_keyword_grant_tests {
    use super::*;

    #[test]
    fn anger_same_graveyard_move_replaces_source_incarnation_and_token_origin_survives_commit() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            613_813,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let source = *engine.state.objects.keys().next().unwrap();
        engine.state.objects.get_mut(&source).unwrap().card_id = "anger".into();
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        let first = engine
            .state
            .continuous_effects
            .iter()
            .find(|effect| effect.source_id == Some(source))
            .unwrap()
            .clone();
        let generation = engine.state.zone_change_generation[&source];
        engine.state.command_index += 1;
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        assert_eq!(engine.state.zone_change_generation[&source], generation + 1);
        let records: Vec<_> = engine
            .state
            .continuous_effects
            .iter()
            .filter(|effect| effect.source_id == Some(source))
            .collect();
        assert_eq!(records.len(), 1);
        assert!(records[0].timestamp > first.timestamp);
        assert_ne!(records[0].trigger_grant_origin, first.trigger_grant_origin);
        // A copy token has no physical Anger definition; its retained origin supplies the static
        // until the immediately following token-cessation SBA. Inspect the funnel boundary.
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            None,
        )
        .unwrap();
        let values = engine.copiable_values_for(source).unwrap();
        let object = engine.state.objects.get_mut(&source).unwrap();
        object.card_id = "runtime_anger_copy".into();
        object.token_origin = Some(values.clone());
        object.copiable_values = Some(values);
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        assert!(engine.state.objects[&source].copiable_values.is_none());
        assert!(engine.state.continuous_effects.iter().any(|effect| matches!(
            &effect.trigger_grant_origin,
            Some(TriggerAbilityOrigin::StaticGrant { definition, .. }) if definition.card_id == "anger"
        )));
    }
}
