use super::legal_actions::fill_legal;
use super::*;

impl GameEngine {
    /// CR 104.1: keep committed state, but abandon every unfinished rules transaction.
    /// Terminal publication is shared by command dispatch and internal automatic passes.
    pub(super) fn finish_terminal_batch(&mut self, mut batch: RuledEventBatch) -> RuledEventBatch {
        let outcome = self.state.outcome.expect("terminal batch has an outcome");
        self.state.pending_resolution = None;
        self.state.pending_replacement_event = None;
        self.state.combat_damage_priority_pending = false;
        self.state.turn_ending = None;
        self.state.pending_spell_cast = None;
        self.state.pending_ability_activation = None;
        self.pending_ability_activation_internal = None;
        self.pending_counter_cost_internal = None;
        self.state.pending_trigger_order = None;
        self.state.pending_triggers.clear();
        self.state.staged_trigger_groups.clear();
        self.state.pending_immediate_observer_actions.clear();
        self.state.pending_observer_return_batch = None;
        self.state.cleanup_discard_player = None;
        self.state.opening = None;
        self.state.undoable_mana_abilities.clear();
        batch.payment_preview = None;
        batch.events.retain(|event| {
            !matches!(
                event.ev.as_ref(),
                Some(
                    rv1::ruled_event::Ev::ResolutionChoiceRequired(_)
                        | rv1::ruled_event::Ev::TriggerNeedsTarget(_)
                        | rv1::ruled_event::Ev::TriggerOrderRequired(_)
                        | rv1::ruled_event::Ev::PriorityChanged(_)
                )
            )
        });
        batch.events.push(ev_game_over(outcome));
        self.reconcile_activated_ability_slots();
        // Terminal publication also serves startup/reconnect responses, which must
        // seed every physical zone even when an earlier batch populated the caches.
        batch.events.push(self.ev_zone_view_sync());
        for player in 0..self.state.players.len() {
            batch.events.push(self.ev_mana_pool_updated(player));
        }
        legal_actions::fill_legal(&mut batch, self);
        batch
    }

    fn rules_annotation_labels(
        &self,
        oid: ObjectId,
        object: &GameObject,
        characteristics: Option<&Characteristics>,
        face: Option<&CardFace>,
    ) -> Vec<String> {
        let mut labels = Vec::new();
        labels.extend(self.linked_choice_labels(oid));
        if object.zone == Zone::Battlefield
            && face.is_some_and(|face| !face.class_level_bars.is_empty())
        {
            labels.push(format!("Level {}", self.state.class_level(oid)));
        }
        // CR 701.60b / 719.3b: designations belong to this exact permanent incarnation and are
        // public nonintrinsic state, so every controller's battlefield snapshot carries them.
        labels.extend(
            self.state
                .designations_of(oid)
                .into_iter()
                .map(|designation| designation.label().to_string()),
        );
        if self.state.prepared_permanents.contains_key(&oid) {
            labels.push("Prepared".into());
        } else if self.copiable_values_for(oid).is_some_and(|v| {
            self.registry
                .get(&v.source_card_id)
                .is_some_and(|d| d.layout == Layout::Preparation && v.source_face_index == 0)
        }) {
            labels.push("Unprepared".into());
        }
        if super::characteristics::latest_active_ability_removal(&self.state, self.registry, oid)
            .is_some()
        {
            labels.push("Loses all abilities".to_string());
        }
        if self.activated_abilities_prohibited(oid) {
            labels.push("Activated abilities can't be activated".to_string());
        }
        if let Some((_, _, land_type)) =
            super::characteristics::basic_land_type_setting(&self.state, oid)
        {
            labels.push(format!("Chosen basic land type: {}", land_type.as_str()));
        }
        if let Some(current) = characteristics.filter(|current| current.has_type("Land")) {
            let basic_types = BasicLandType::ALL
                .into_iter()
                .filter(|land_type| current.has_type(land_type.as_str()))
                .map(BasicLandType::as_str)
                .collect::<Vec<_>>();
            let original_types = BasicLandType::ALL
                .into_iter()
                .filter(|land_type| {
                    !object.face_down
                        && face.is_some_and(|face| {
                            face.types.iter().any(|kind| kind == land_type.as_str())
                        })
                })
                .map(BasicLandType::as_str)
                .collect::<Vec<_>>();
            if !basic_types.is_empty() && basic_types != original_types {
                labels.push(format!("Basic land types: {}", basic_types.join(", ")));
            }
        }
        if let (Some(current), Some(intrinsic)) = (characteristics, face) {
            // A converted physical card keeps its Oracle name. Publish its effective Treasure
            // type through the existing public annotations rather than client display data.
            if current.has_type("Treasure")
                && (object.face_down || !intrinsic.types.iter().any(|kind| kind == "Treasure"))
            {
                labels.push(format!("Types: {}", current.types.join(", ")));
            }
            if current.is_creature() {
                let printed_all_creature_types = !object.face_down
                    && intrinsic
                        .characteristic_defining_abilities
                        .iter()
                        .any(|ability| {
                            matches!(
                                ability.definition,
                                CharacteristicDefiningAbility::Changeling
                            )
                        });
                let current_creature_types = current
                    .types
                    .iter()
                    .filter(|value| is_creature_type(value))
                    .cloned()
                    .collect::<Vec<_>>();
                let printed_creature_types = if object.face_down {
                    Vec::new()
                } else {
                    intrinsic
                        .types
                        .iter()
                        .filter(|value| is_creature_type(value))
                        .cloned()
                        .collect::<Vec<_>>()
                };
                if current.all_creature_types && !printed_all_creature_types {
                    labels.push("Creature types: All creature types".to_string());
                } else if !current.all_creature_types
                    && (printed_all_creature_types
                        || current_creature_types != printed_creature_types)
                {
                    let types = if current_creature_types.is_empty() {
                        "None".to_string()
                    } else {
                        current_creature_types.join(", ")
                    };
                    labels.push(format!("Creature types: {types}"));
                }
            }
        }
        labels.extend(
            characteristics
                .zip(face)
                .into_iter()
                .flat_map(|(effective, intrinsic)| {
                    effective
                        .keywords
                        .iter()
                        .copied()
                        .filter(|keyword| !intrinsic.keywords.contains(keyword))
                        .map(|keyword| keyword.as_str().to_string())
                }),
        );

        if let Some(characteristics) = characteristics {
            labels.extend(
                characteristics
                    .protections
                    .iter()
                    .map(ProtectionQuality::label),
            );
        }

        if let Some(characteristics) = characteristics {
            let restrictions = self.combat_restrictions_for(oid, characteristics);
            labels.extend(restrictions.labels());
        }

        let generation = self
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0);
        if self
            .state
            .warped_permanent_incarnations
            .contains(&(oid, generation))
        {
            labels.push("Warped".to_string());
        }
        if self.state.skip_next_untap.contains(&(oid, generation)) {
            labels.push("Doesn't untap during its controller's next untap step".to_string());
        }
        if self.doesnt_untap_during_untap_step(oid) {
            labels.push("Doesn't untap during its controller's untap step".to_string());
        }

        let face_name = if object.face_down {
            "Face-down permanent".to_string()
        } else {
            self.effective_face(oid)
                .map(|face| face.name.clone())
                .unwrap_or_else(|| object.card_id.clone())
        };
        for effective in self.effective_activated_abilities(oid) {
            let fallback = effective.fallback_text(&face_name);
            if effective.granted && !labels.contains(&fallback) {
                labels.push(fallback);
            }
        }

        match object.regeneration_shields {
            0 => {}
            1 => labels.push("Regeneration shield".to_string()),
            count => labels.push(format!("{count} regeneration shields")),
        }

        let mut remaining_prevention = 0u32;
        let mut per_event_prevention = 0u32;
        let mut prevents_all = false;
        let mut prevents_all_combat = false;
        let mut prevents_all_noncombat = false;
        let mut prevents_all_combat_by = false;
        let this_instance = (oid, generation);
        for effect in &self.state.damage_prevention_effects {
            if effect.duration != EffectDuration::UntilEndOfTurn {
                continue;
            }
            let protects_this = match effect.scope {
                DamagePreventionScope::Recipient(recipient) => recipient == oid,
                DamagePreventionScope::RecipientInstance {
                    object_id,
                    zone_change_generation,
                } => (object_id, zone_change_generation) == this_instance,
                DamagePreventionScope::SourceInstance {
                    object_id,
                    zone_change_generation,
                } => {
                    if (object_id, zone_change_generation) == this_instance
                        && effect.damage == PreventedDamageClass::Combat
                    {
                        prevents_all_combat_by |= effect.amount == DamagePreventionAmount::All;
                    }
                    continue;
                }
                DamagePreventionScope::AnyRecipient
                | DamagePreventionScope::StaticSubject { .. }
                | DamagePreventionScope::ControllerAndPlaneswalkers { .. } => false,
            };
            if !protects_this {
                continue;
            }
            match (effect.damage, effect.amount) {
                (PreventedDamageClass::Combat, DamagePreventionAmount::All) => {
                    prevents_all_combat = true;
                }
                (PreventedDamageClass::Noncombat, DamagePreventionAmount::All) => {
                    prevents_all_noncombat = true;
                }
                // No temporary class-limited partial shield exists; never mislabel one as
                // covering every damage event.
                (PreventedDamageClass::Combat | PreventedDamageClass::Noncombat, _) => {}
                (PreventedDamageClass::Any, DamagePreventionAmount::Remaining(amount)) => {
                    remaining_prevention = remaining_prevention.saturating_add(amount);
                }
                (PreventedDamageClass::Any, DamagePreventionAmount::FixedPerEvent(amount)) => {
                    per_event_prevention = per_event_prevention.saturating_add(amount);
                }
                (PreventedDamageClass::Any, DamagePreventionAmount::All) => prevents_all = true,
                // The emblem is indefinite and never contributes a temporary object label.
                (PreventedDamageClass::Any, DamagePreventionAmount::AllButOne) => {}
            }
        }
        if remaining_prevention > 0 {
            labels.push(format!("Prevent next {remaining_prevention} damage"));
        }
        if prevents_all {
            labels.push("Prevent all damage".to_string());
        }
        if prevents_all_combat {
            labels.push("Prevent all combat damage".to_string());
        }
        if prevents_all_noncombat {
            labels.push("Prevent all noncombat damage".to_string());
        }
        if prevents_all_combat_by {
            labels.push("Prevent all combat damage dealt by this creature".to_string());
        }
        if per_event_prevention > 0 {
            labels.push(format!(
                "Prevent up to {per_event_prevention} damage per event"
            ));
        }

        labels
    }

    pub fn initial_response_batch(&mut self) -> RuledEventBatch {
        self.reconcile_activated_ability_slots();
        let mut batch = RuledEventBatch::default();
        // Catalog first: Servatrice resolves the zone-view card ids below through it.
        batch.events.push(self.ev_card_catalog());
        if self.state.is_terminal() {
            return self.finish_terminal_batch(batch);
        }
        batch.events.push(self.ev_zone_view_sync());
        if let Some(op) = &self.state.opening {
            batch
                .events
                .push(ev_phase(self, rv1::PhaseId::OpeningChooseFirst));
            batch.events.push(ev_priority_changed(self));
            batch
                .events
                .push(ev_log(format!("P{} chooses who goes first.", op.chooser)));
            fill_legal(&mut batch, self);
            return batch;
        }
        batch.events.push(ev_phase(self, rv1::PhaseId::Upkeep));
        batch.events.push(ev_priority_changed(self));
        if let Some(event) = self.special_cast_commander_choice_event() {
            batch.events.push(event);
        }
        if let Some(event) = self.revealed_top_bottom_choice_event() {
            batch.events.push(event);
        }
        if let Some(event) = self.replacement_order_choice_event() {
            batch.events.push(event);
        }
        batch.events.push(ev_log(format!(
            "Game started — active P{}, priority P{} (upkeep).",
            self.state.active_player_id(),
            self.state.priority_player_id(),
        )));
        fill_legal(&mut batch, self);
        batch
    }

    /// Publish an ability arrow anchor only for its still-current public battlefield source.
    pub(super) fn public_stack_ability_source(
        &self,
        source_id: ObjectId,
        generation: u64,
    ) -> Option<rv1::StackAbilitySource> {
        let object = self.state.objects.get(&source_id)?;
        (object.zone == Zone::Battlefield
            && self
                .state
                .zone_change_generation
                .get(&source_id)
                .copied()
                .unwrap_or(0)
                == generation)
            .then_some(rv1::StackAbilitySource {
                object_id: source_id,
                zone_change_generation: generation,
            })
    }

    /// Engine-owned card identity for the session: the union of all deck card ids mapped
    /// to Oracle names plus the mechanical info Servatrice needs without querying Oracle.
    /// Server-only — Servatrice strips it from client broadcasts (it enumerates decks).
    pub(super) fn ev_card_catalog(&self) -> RuledEvent {
        // BTreeSet: dedupe + deterministic entry order for replays.
        let ids: BTreeSet<&str> = self
            .state
            .objects
            .values()
            .map(|o| o.card_id.as_str())
            .collect();
        let entries = ids
            .into_iter()
            .filter_map(|id| self.registry.get(id))
            .map(|def| rv1::card_catalog::Entry {
                card_id: def.id.clone(),
                name: def.name.clone(),
                // Multi-face cards carry no flat types; describe by the primary (front) face.
                types: def.primary_face().types.to_vec(),
                is_permanent: def.primary_face().is_permanent(),
                // The registry admits each of these names for one card only, so the relay's name
                // index cannot confuse a preparation inset (Studious First-Year // Rampant
                // Growth) with the separately printed card.
                face_names: def
                    .deck_input_names()
                    .filter(|name| *name != def.name)
                    .map(str::to_owned)
                    .collect(),
                // Cockatrice's cards.xml stores Transform, Flip, and Modal DFC faces as separate
                // cards, while Split and Adventure cards have one whole-card entry. Keep the
                // physical CardRef mapping separate from the face labels used by cast choices.
                face_display_names: if def.is_multiface() {
                    match def.layout {
                        Layout::Transform | Layout::Flip | Layout::ModalDfc => {
                            def.faces.iter().map(|f| f.name.clone()).collect()
                        }
                        Layout::Split
                        | Layout::Room
                        | Layout::Adventure
                        | Layout::Omen
                        | Layout::Preparation => {
                            vec![def.name.clone(); def.faces.len()]
                        }
                        Layout::Normal => Vec::new(),
                    }
                } else {
                    Vec::new()
                },
            })
            .collect();
        RuledEvent {
            ev: Some(rv1::ruled_event::Ev::CardCatalog(rv1::CardCatalog {
                entries,
            })),
        }
    }

    /// Deck + hand for Cockatrice server to line up with tricerules state.
    /// Build a `ManaPoolUpdated` event (CR 106) carrying player `idx`'s current absolute pool.
    pub(super) fn ev_mana_pool_updated(&self, idx: usize) -> RuledEvent {
        let p = &self.state.players[idx];
        let pool = p.mana_pool.unrestricted();
        let restricted_groups = p
            .mana_pool
            .restricted_by_group()
            .into_iter()
            .filter_map(|(restriction_group_id, amount)| {
                let group = self
                    .state
                    .mana_restriction_groups
                    .get(restriction_group_id)?;
                let restriction = &group.restriction;
                let origin = group.origin.as_ref();
                let display_label = origin.map_or_else(
                    || restriction.fallback_label(),
                    |origin| {
                        super::mana_spending::source_bound_mana_group_label(
                            restriction,
                            origin,
                            restriction_group_id,
                        )
                    },
                );
                let mut presentation = group.presentation.clone();
                if let Some(presentation) = presentation.as_mut() {
                    if origin.is_some() {
                        // A static Oracle line describes every physical copy of Path alike. The
                        // source-bound pool column needs the concrete producer to distinguish
                        // otherwise identical restriction groups.
                        presentation.oracle_spans.clear();
                        presentation.fallback_text = display_label.clone();
                    }
                }
                Some(rv1::RestrictedManaGroup {
                    restriction_group_id,
                    w: amount.white,
                    u: amount.blue,
                    b: amount.black,
                    r: amount.red,
                    g: amount.green,
                    c: amount.colorless,
                    display_label,
                    presentation,
                })
            })
            .collect();
        RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ManaPoolUpdated(
                rv1::ManaPoolUpdated {
                    player_id: p.id,
                    w: pool.white,
                    u: pool.blue,
                    b: pool.black,
                    r: pool.red,
                    g: pool.green,
                    c: pool.colorless,
                    restricted_groups,
                },
            )),
        }
    }

    /// A zone view with every player's hand and library spelled out in full.
    ///
    /// The startup path needs this: Servatrice seeds each player's physical deck and hand from the
    /// first view it sees, so that one can never be an omission. Every later view goes through
    /// [`GameEngine::ev_zone_view_sync_tracked`] instead.
    pub(super) fn ev_zone_view_sync(&mut self) -> RuledEvent {
        let battlefield_snapshot = self.battlefield_view_snapshot();
        let first_strike_step_pending = self.current_first_strike_step_pending();
        let per_player = self
            .state
            .players
            .iter()
            .enumerate()
            .map(|(idx, _)| self.per_player_view(idx, true, true, first_strike_step_pending))
            .collect();
        self.private_zone_cache = self
            .state
            .players
            .iter()
            .map(|player| {
                (
                    player.id,
                    PrivateZoneSnapshot {
                        hand: player.hand.clone(),
                        library: self.state.library_card_objects(player.id).collect(),
                    },
                )
            })
            .collect();
        self.battlefield_view_cache = Some(battlefield_snapshot);
        self.first_strike_step_pending_cache = first_strike_step_pending;
        RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ZoneView(rv1::ZoneViewSync {
                per_player,
                battlefields_unchanged: false,
            })),
        }
    }

    /// The same zone view, but omitting the concealed zones of any player whose hand and library
    /// are unchanged since their last broadcast view (`private_zones_unchanged`).
    ///
    /// This is the emission path for every batch after startup. Most commands — priority passes,
    /// mana taps, phase rolls — touch neither zone, and re-sending ~60 library card ids per player
    /// per batch cost a clone in the engine, a serialization per participant in the relay, and an
    /// O(n²) card-by-card pool reconcile in Servatrice that concluded "identical" every time.
    ///
    /// The decision is per player, so a draw re-sends only the player who drew. Hand and library
    /// are omitted **jointly**: Servatrice reconciles them against a single pool of physical cards
    /// (deck zone + hand zone), so half a snapshot is not something it can apply.
    ///
    /// A batch may carry two views (the untap-step roll emits one mid-batch); the first updates the
    /// cache, so the second correctly reports unchanged.
    pub(super) fn ev_zone_view_sync_tracked(&mut self) -> RuledEvent {
        // Every view below reads the same state, so its derived queries share one memo scope.
        // Cache updates wait until the scope (and its shared borrow) has ended.
        let (battlefield_snapshot, battlefields_unchanged, first_strike_step_pending, views) = {
            let _memo = self.read_memo_scope();
            let battlefield_snapshot = self.battlefield_view_snapshot();
            let battlefields_unchanged =
                self.battlefield_view_cache.as_ref() == Some(&battlefield_snapshot);
            let first_strike_step_pending = if battlefields_unchanged {
                self.first_strike_step_pending_cache
            } else {
                self.current_first_strike_step_pending()
            };
            let views = (0..self.state.players.len())
                .map(|idx| {
                    let p = &self.state.players[idx];
                    let current = PrivateZoneSnapshot {
                        hand: p.hand.to_vec(),
                        library: self.state.library_card_objects(p.id).collect(),
                    };
                    let unchanged = self.private_zone_cache.get(&p.id) == Some(&current);
                    let view = self.per_player_view(
                        idx,
                        !unchanged,
                        !battlefields_unchanged,
                        first_strike_step_pending,
                    );
                    (current, unchanged, view)
                })
                .collect::<Vec<_>>();
            (
                battlefield_snapshot,
                battlefields_unchanged,
                first_strike_step_pending,
                views,
            )
        };
        let mut per_player = Vec::with_capacity(views.len());
        for (current, unchanged, mut view) in views {
            if unchanged {
                view.private_zones_unchanged = true;
            } else {
                self.private_zone_cache.insert(view.player_id, current);
            }
            per_player.push(view);
        }
        if !battlefields_unchanged {
            self.battlefield_view_cache = Some(battlefield_snapshot);
            self.first_strike_step_pending_cache = first_strike_step_pending;
        }
        RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ZoneView(rv1::ZoneViewSync {
                per_player,
                battlefields_unchanged,
            })),
        }
    }

    /// One player's zone view. `include_private` fills the server-only hand and library; when
    /// false the caller is asserting they are unchanged and sets `private_zones_unchanged`.
    /// The rules control index contains active permanents only. Phased permanents are merged back
    /// into their last physical display table; a Battle keeps its protector-table projection.
    fn battlefield_view_ids(&self, player_id: PlayerId) -> Vec<ObjectId> {
        let mut object_ids = self
            .state
            .player_idx(player_id)
            .map(|index| self.state.players[index].battlefield.clone())
            .unwrap_or_default();
        object_ids.extend(self.state.objects.values().filter_map(|object| {
            if object.zone != Zone::Battlefield || object.phase_status.is_none() {
                return None;
            }
            // While phased out, controller is retained only as the physical display anchor that
            // was in effect at phase-out. It is never sent as a current controller or used for
            // rules decisions. Battles keep the separate protector-table presentation anchor.
            let display_player = self
                .state
                .battle_protectors
                .get(&object.id)
                .copied()
                .unwrap_or(object.controller);
            (display_player == player_id).then_some(object.id)
        }));
        object_ids.sort_unstable();
        object_ids.dedup();
        object_ids
    }

    fn per_player_view(
        &self,
        idx: usize,
        include_private: bool,
        include_battlefield: bool,
        first_strike_step_pending: bool,
    ) -> rv1::RuledPerPlayerView {
        let p = &self.state.players[idx];
        let battlefield_object_ids = self.battlefield_view_ids(p.id);
        // CR 401.5: a pending cast from the top of this library has moved that top card to the
        // stack, so its newly exposed successor stays concealed until the cast is committed or
        // canceled. A hand cast or an announced ability whose costs have not changed this library
        // does not hide its unchanged top. The view is a full replacement each batch, so `None`
        // also clears a previously known top when permission ends.
        let library_top_blocked = self
            .state
            .pending_spell_cast
            .as_ref()
            .is_some_and(|pending| {
                pending.original_zone == Zone::Library
                    && pending.original_position == 0
                    && pending.original_holder == p.id
            });
        let private_library_top = if !library_top_blocked && self.may_look_at_library_top(p.id) {
            p.library.front().and_then(|object_id| {
                let object = self.state.objects.get(object_id)?;
                let generation = self
                    .state
                    .zone_change_generation
                    .get(object_id)
                    .copied()
                    .unwrap_or(0);
                let card_id = object.card_id.clone();
                let card_name = self
                    .registry
                    .get(&card_id)
                    .map(|definition| definition.name.clone())
                    .unwrap_or_else(|| card_id.clone());
                Some(rv1::PrivateLibraryTopView {
                    object_id: *object_id,
                    zone_change_generation: generation,
                    card_id,
                    card_name,
                })
            })
        } else {
            None
        };
        let mut private_hideaway_exiles = BTreeMap::new();
        for ((_, object_id, generation), viewers) in &self.state.hideaway_look_permissions {
            if !viewers.contains(&p.id)
                || self
                    .state
                    .zone_change_generation
                    .get(object_id)
                    .copied()
                    .unwrap_or(0)
                    != *generation
            {
                continue;
            }
            let Some(object) = self
                .state
                .objects
                .get(object_id)
                .filter(|object| object.zone == Zone::Exile && object.face_down)
            else {
                continue;
            };
            private_hideaway_exiles.insert(
                (*object_id, *generation),
                (object.card_id.clone(), object.owner),
            );
        }
        // A search that exiled its card face down lets only that player look at it while it is
        // offered.
        if let Some(ResolutionContinuation::SpecialCast {
            exiled,
            completion:
                crate::state::SpecialCastCompletion::FaceDownSearchCard { library_owner, .. },
            ..
        }) = self
            .state
            .pending_resolution
            .as_ref()
            .map(|pending| &pending.continuation)
        {
            if let Some(object) = self.state.objects.get(&exiled.object_id).filter(|object| {
                *library_owner == p.id
                    && object.zone == Zone::Exile
                    && object.face_down
                    && self
                        .state
                        .zone_change_generation
                        .get(&exiled.object_id)
                        .copied()
                        .unwrap_or(0)
                        == exiled.zone_change_generation
            }) {
                private_hideaway_exiles.insert(
                    (exiled.object_id, exiled.zone_change_generation),
                    (object.card_id.clone(), object.owner),
                );
            }
        }
        rv1::RuledPerPlayerView {
            player_id: p.id,
            public_hand: self.has_active_zur_weirding().then(|| rv1::PublicHandView {
                cards: p
                    .hand
                    .iter()
                    .map(|&oid| {
                        let object = self.state.objects.get(&oid);
                        let card_id = object
                            .map(|object| object.card_id.clone())
                            .unwrap_or_default();
                        rv1::PublicHandCard {
                            object_id: oid,
                            zone_change_generation: self
                                .state
                                .zone_change_generation
                                .get(&oid)
                                .copied()
                                .unwrap_or(0),
                            card_name: self
                                .registry
                                .get(&card_id)
                                .map(|definition| definition.name.clone())
                                .unwrap_or_else(|| card_id.clone()),
                            card_id,
                        }
                    })
                    .collect(),
            }),
            player_counters: p
                .counters
                .iter()
                .map(|(kind, &count)| rv1::PlayerCounterView {
                    name: kind.label(),
                    count,
                })
                .collect(),
            has_enduring_story: p.has_enduring_story,
            speed: p.speed,
            static_emblems: self
                .state
                .static_emblems
                .iter()
                .filter(|emblem| emblem.controller == p.id)
                .map(|emblem| rv1::EmblemMarkerView {
                    object_id: emblem.object_id,
                    display_name: emblem.display_name.clone(),
                })
                .collect(),
            private_zones_unchanged: false,
            hand_cards: if include_private {
                p.hand
                    .iter()
                    .map(|&oid| {
                        let card_id = self
                            .state
                            .objects
                            .get(&oid)
                            .map(|o| o.card_id.clone())
                            .unwrap_or_default();
                        rv1::HandCard {
                            card_id,
                            object_id: oid,
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            },
            library_cards: if include_private {
                self.state
                    .library_card_objects(p.id)
                    .map(|oid| {
                        let card_id = self
                            .state
                            .objects
                            .get(&oid)
                            .map(|o| o.card_id.clone())
                            .unwrap_or_default();
                        rv1::LibraryCard {
                            card_id,
                            object_id: oid,
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            },
            battlefield_objects: if include_battlefield {
                battlefield_object_ids
                    .iter()
                    .map(|&oid| {
                        let Some(object) = self.state.objects.get(&oid) else {
                            return rv1::BattlefieldObject {
                                object_id: oid,
                                ..Default::default()
                            };
                        };
                        let phased_out = object.phase_status.is_some();
                        let characteristics =
                            (!phased_out).then(|| self.characteristics(oid)).flatten();
                        let is_creature = characteristics
                            .as_ref()
                            .is_some_and(Characteristics::is_creature);
                        let is_land = characteristics
                            .as_ref()
                            .is_some_and(|value| value.has_type("Land"));
                        let face = self.effective_face(oid);
                        let rules_annotation_labels = self.rules_annotation_labels(
                            oid,
                            object,
                            characteristics.as_ref(),
                            face.as_deref(),
                        );
                        let copiable_values = self.copiable_values_for(oid);
                        let activated_abilities = if phased_out {
                            Vec::new()
                        } else {
                            self.effective_activated_abilities(oid)
                                .into_iter()
                                .map(|effective| {
                                    super::legal_actions::activated_ability_info(
                                        self, oid, &effective,
                                    )
                                })
                                .collect()
                        };
                        let keywords = if phased_out {
                            Vec::new()
                        } else {
                            // Each published keyword appears once, in presentation order,
                            // however many instances the permanent has.
                            let mut published: Vec<_> = characteristics
                                .iter()
                                .flat_map(|value| value.keywords.iter().copied())
                                .filter_map(|keyword| {
                                    Some((keyword.permanent_presentation_rank()?, keyword))
                                })
                                .collect();
                            published.sort_unstable();
                            published.dedup();
                            published
                                .into_iter()
                                .map(|(_, keyword)| keyword)
                                .map(|keyword| match keyword {
                                    tricerules_card_model::Keyword::FirstStrike => {
                                        "FirstStrike".to_string()
                                    }
                                    tricerules_card_model::Keyword::DoubleStrike => {
                                        "DoubleStrike".to_string()
                                    }
                                    _ => keyword.as_str().to_string(),
                                })
                                .collect()
                        };
                        let effective_display_name = if object.face_down {
                            "Face-down creature".to_string()
                        } else if let Some(name) = characteristics.as_ref().and_then(|value| {
                            let derived = value.primary_name()?;
                            let printed = face.as_deref().map(|current| current.name.as_str());
                            (Some(derived) != printed).then(|| derived.to_string())
                        }) {
                            name
                        } else {
                            object
                                .copiable_values
                                .as_ref()
                                .or(object.token_origin.as_ref())
                                .map(|values| values.display_name.clone())
                                .or_else(|| {
                                    self.registry.get(&object.card_id).and_then(|definition| {
                                        definition
                                            .face_display_name(object.face_up_index)
                                            .map(str::to_string)
                                    })
                                })
                                .unwrap_or_default()
                        };
                        let copy_annotation = if object.face_down {
                            String::new()
                        } else {
                            object
                                .copiable_values
                                .as_ref()
                                .and_then(|_| self.registry.get(&object.card_id))
                                .map(|definition| format!("Copy: {}", definition.name))
                                .unwrap_or_default()
                        };
                        let room_doors = self
                            .state
                            .room_states
                            .get(&oid)
                            .copied()
                            .zip(self.room_faces(oid))
                            .map(|(room, faces)| {
                                faces
                                    .iter()
                                    .enumerate()
                                    .map(|(face_index, face)| rv1::RoomDoorState {
                                        face_index: face_index as u32,
                                        name: face.name.clone(),
                                        unlocked: room.unlocked[face_index],
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        rv1::BattlefieldObject {
                            object_id: oid,
                            card_id: object.card_id.clone(),
                            tapped: object.tapped,
                            summoning_sick: object.summoning_sick,
                            is_creature,
                            power: if is_creature {
                                characteristics
                                    .as_ref()
                                    .and_then(|value| value.signed_power)
                                    .map_or(0, wire_signed_stat)
                            } else {
                                0
                            },
                            toughness: if is_creature {
                                characteristics
                                    .as_ref()
                                    .and_then(|value| value.signed_toughness)
                                    .map_or(0, wire_signed_stat)
                            } else {
                                0
                            },
                            damage: if is_creature { object.damage } else { 0 },
                            keywords,
                            activated_abilities,
                            counters_annotation: object.counter_annotation(),
                            attachment_recipient: object
                                .attached_to
                                .map(attachment_recipient_proto),
                            face_up_index: object.face_up_index as u32,
                            // CR 108.3. The per-player view already says who *controls* this
                            // permanent (it is listed under its controller); the owner is the
                            // half the relay needs for the "Owner:" annotation and for routing
                            // the card home when it leaves the battlefield.
                            owner_player_id: object.owner,
                            rules_annotation_labels,
                            effective_display_name,
                            copy_annotation,
                            face_down: object.face_down,
                            zone_change_generation: self
                                .state
                                .zone_change_generation
                                .get(&oid)
                                .copied()
                                .unwrap_or(0),
                            room_doors,
                            is_land,
                            is_planeswalker: characteristics
                                .as_ref()
                                .is_some_and(|value| value.has_type("Planeswalker")),
                            is_battle: characteristics
                                .as_ref()
                                .is_some_and(|value| value.has_type("Battle")),
                            loyalty: object.counter_count(CounterKind::Loyalty),
                            defense: object.counter_count(CounterKind::Defense),
                            battle_protector_player_id: self
                                .state
                                .battle_protectors
                                .get(&oid)
                                .copied(),
                            controller_player_id: (!phased_out).then_some(object.controller),
                            preparation: self.preparation_view(oid),
                            token_identity: object
                                .is_token()
                                .then_some(copiable_values.as_ref())
                                .flatten()
                                .map(super::resolution::token_identity),
                            prototyped: copiable_values
                                .as_ref()
                                .map_or(object.prototyped, |values| values.prototyped),
                            phased_out,
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            },
            // CR 510.4: true while combat is set up with at least one attacker or blocker
            // having FirstStrike/DoubleStrike and the first-strike step has not yet resolved.
            first_strike_step_pending,
            // Engine ObjectIds for each card in this player's graveyard (in graveyard order).
            graveyard_object_ids: p.graveyard.clone(),
            // Engine ObjectIds for each card in this player's public exile zone.
            exile_object_ids: p.exile.clone(),
            presentation_face_down_exiles: p
                .exile
                .iter()
                .filter(|id| {
                    self.state
                        .objects
                        .get(id)
                        .is_some_and(|object| object.face_down)
                })
                .map(|id| rv1::PresentationExileIdentity {
                    object_id: *id,
                    zone_change_generation: self
                        .state
                        .zone_change_generation
                        .get(id)
                        .copied()
                        .unwrap_or(0),
                })
                .collect(),
            hideaway_exile_cards: private_hideaway_exiles
                .into_iter()
                .map(|((object_id, generation), (card_id, owner_player_id))| {
                    rv1::HideawayExileCard {
                        card_id,
                        object_id,
                        zone_change_generation: generation,
                        owner_player_id,
                    }
                })
                .collect(),
            private_face_down_creatures: self.private_face_down_creatures(p.id),
            // Declared Commander cards are public, but are not part of this player's library.
            command_zone_object_ids: p.command_zone.clone(),
            exile_card_copies: p
                .exile
                .iter()
                .filter_map(|id| {
                    let origin = self.state.card_copies.get(id)?;
                    let object = self.state.objects.get(id)?;
                    let definition = self.registry.get(&object.card_id)?;
                    let display_name = definition.face_display_name(object.face_up_index)?;
                    Some(rv1::ExileCardCopyView {
                        object_id: *id,
                        zone_change_generation: self
                            .state
                            .zone_change_generation
                            .get(id)
                            .copied()
                            .unwrap_or(0),
                        preparation_source: origin.preparation_source().map(|source| {
                            rv1::PreparationSource {
                                object_id: source.object_id,
                                zone_change_generation: source.zone_change_generation,
                            }
                        }),
                        display_name: display_name.to_string(),
                        card_id: object.card_id.clone(),
                        face_index: object.face_up_index as u32,
                    })
                })
                .collect(),
            private_library_top,
        }
    }

    fn has_active_zur_weirding(&self) -> bool {
        self.state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .any(|source| {
                self.printed_static_source_available(source)
                    && self
                        .active_static_abilities(source)
                        .iter()
                        .any(|ability| matches!(ability.definition, StaticAbilityDef::ZurWeirding))
            })
    }

    fn battlefield_view_snapshot(&self) -> BattlefieldViewSnapshot {
        let players = self
            .state
            .players
            .iter()
            .map(|player| PlayerBattlefieldSnapshot {
                player_id: player.id,
                object_ids: self.battlefield_view_ids(player.id),
                objects: self
                    .battlefield_view_ids(player.id)
                    .iter()
                    .filter_map(|oid| self.state.objects.get(oid))
                    .map(|object| BattlefieldObjectSnapshot {
                        linked_choice_labels: self.linked_choice_labels(object.id),
                        preparation: self.prepared_designation_view(object.id),
                        phased_out: object.phase_status.is_some(),
                        object_id: object.id,
                        card_id: object.card_id.clone(),
                        owner: object.owner,
                        controller: object.phase_status.is_none().then_some(object.controller),
                        zone: object.zone,
                        tapped: object.tapped,
                        summoning_sick: object.summoning_sick,
                        power: object.power,
                        toughness: object.toughness,
                        damage: object.damage,
                        counters: object.counters.clone(),
                        attached_to: object.attached_to,
                        face_up_index: object.face_up_index,
                        face_down: object.face_down,
                        room_state: self.state.room_states.get(&object.id).copied(),
                        battle_protector: self.state.battle_protectors.get(&object.id).copied(),
                        zone_change_generation: self
                            .state
                            .zone_change_generation
                            .get(&object.id)
                            .copied()
                            .unwrap_or(0),
                        copy_revision: object.copy_revision,
                    })
                    .collect(),
            })
            .collect();
        BattlefieldViewSnapshot {
            players,
            duplicant_linked_exile_characteristics: self
                .duplicant_linked_exile_characteristic_snapshot(),
            continuous_effects: self.state.continuous_effects.clone(),
            static_emblems: self.state.static_emblems.clone(),
            activation_uses_this_turn: self.state.activation_uses_this_turn.clone(),
            chain_veil_permissions: self.state.chain_veil_permissions.clone(),
            activation_uses_per_object: self.state.activation_uses_per_object.clone(),
            activated_ability_slots: self.state.activated_ability_slots.clone(),
            turn_history: self.state.turn_history.clone(),
            active_player: self.state.active_player_id(),
            turn_step: self.state.turn_step,
            cleanup_priority_active: self.state.cleanup_priority_active,
            stack_empty: self.state.stack.is_empty(),
            combat: self.state.combat.as_ref().map(|combat| {
                let mut blockers: Vec<_> = combat
                    .blockers
                    .iter()
                    .map(|(&attacker, blockers)| (attacker, blockers.clone()))
                    .collect();
                blockers.sort_by_key(|(attacker, _)| *attacker);
                BattlefieldCombatSnapshot {
                    attacking: combat.attacking.clone(),
                    blocking: combat.blocking.clone(),
                    blockers,
                    first_strike_damage_done: combat.first_strike_damage_done,
                }
            }),
        }
    }

    fn duplicant_linked_exile_characteristic_snapshot(&self) -> Vec<DuplicantLinkedExileSnapshot> {
        let mut sources = self
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .collect::<Vec<_>>();
        sources.sort_unstable();
        sources
            .into_iter()
            .filter_map(|source_object_id| {
                let object = self.state.objects.get(&source_object_id)?;
                let face =
                    super::effective_face_from(&self.state, self.registry, source_object_id)?;
                let (producer_ability_id, linked_exile_id) = face
                    .static_abilities
                    .iter()
                    .find_map(|ability| match &ability.definition {
                        StaticAbilityDef::DuplicantImprint {
                            producer_ability_id,
                            linked_exile_id,
                        } => Some((producer_ability_id, linked_exile_id)),
                        _ => None,
                    })?;
                let linked_pair = super::characteristics::printed_exile_link_key(
                    &self.state,
                    self.registry,
                    source_object_id,
                    producer_ability_id,
                    linked_exile_id,
                )?;
                let source_zone_change_generation = self
                    .state
                    .zone_change_generation
                    .get(&source_object_id)
                    .copied()
                    .unwrap_or(0);
                let linked_objects = self
                    .state
                    .linked_exile_records
                    .get(&linked_pair)
                    .into_iter()
                    .flatten()
                    .map(|record| {
                        let object = self.state.objects.get(&record.object_id);
                        let current_zone_change_generation = self
                            .state
                            .zone_change_generation
                            .get(&record.object_id)
                            .copied()
                            .unwrap_or(0);
                        let characteristics = object
                            .filter(|object| {
                                object.zone == Zone::Exile
                                    && current_zone_change_generation
                                        == record.zone_change_generation
                            })
                            .and_then(|_| self.characteristics(record.object_id));
                        LinkedExileCharacteristicSnapshot {
                            object_id: record.object_id,
                            recorded_zone_change_generation: record.zone_change_generation,
                            current_zone_change_generation,
                            zone: object.map(|object| object.zone),
                            types: characteristics.as_ref().map(|value| value.types.clone()),
                            all_creature_types: characteristics
                                .as_ref()
                                .map(|value| value.all_creature_types),
                            power: characteristics
                                .as_ref()
                                .and_then(|value| value.signed_power),
                            toughness: characteristics
                                .as_ref()
                                .and_then(|value| value.signed_toughness),
                        }
                    })
                    .collect();
                Some(DuplicantLinkedExileSnapshot {
                    source_object_id,
                    source_zone_change_generation,
                    source_copy_revision: object.copy_revision,
                    linked_pair,
                    linked_objects,
                })
            })
            .collect()
    }

    fn current_first_strike_step_pending(&self) -> bool {
        self.state.combat.as_ref().is_some_and(|combat| {
            !combat.first_strike_damage_done && combat::combat_needs_first_strike_step(self, combat)
        })
    }
}

pub(super) fn ev_game_over(outcome: crate::state::GameOutcome) -> RuledEvent {
    match outcome {
        crate::state::GameOutcome::Winner(winner) => ev_log(format!("Game over. Winner: {winner}")),
        crate::state::GameOutcome::Draw => ev_log("Game over. Draw.".into()),
    }
}

/// Render a color set as Cockatrice's lowercase WUBRG color string (e.g. `[White, Blue]` → "wu",
/// colorless → ""). Used to populate the token identity the relay feeds to Event_CreateToken.
/// Saturate a signed rules value into the `int32` wire field.
fn wire_signed_stat(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

pub(super) fn color_string(colors: &[Color]) -> String {
    // Canonical WUBRG order regardless of input order.
    [
        (Color::White, 'w'),
        (Color::Blue, 'u'),
        (Color::Black, 'b'),
        (Color::Red, 'r'),
        (Color::Green, 'g'),
    ]
    .iter()
    .filter(|(c, _)| colors.contains(c))
    .map(|(_, ch)| ch)
    .collect()
}

pub(super) fn object_display_name(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
) -> String {
    state
        .objects
        .get(&oid)
        .and_then(|object| {
            // Face-down permanents and exiled cards have no public identity (CR 708, 406.3a);
            // never fall through to the registry's printed identity.
            if object.face_down {
                match object.zone {
                    Zone::Battlefield => return Some("Face-down creature".to_string()),
                    Zone::Stack => {
                        return Some(super::face_down::FACE_DOWN_SPELL_DESCRIPTION.to_string())
                    }
                    Zone::Exile => return Some("Face-down exiled card".to_string()),
                    _ => {}
                }
            }
            if object.zone == Zone::Battlefield {
                if let Some(name) =
                    super::characteristics::characteristics_from(state, registry, oid)
                        .and_then(|value| value.primary_name().map(str::to_string))
                {
                    return Some(name);
                }
            }
            object
                .copiable_values
                .as_ref()
                .or(object.token_origin.as_ref())
                .map(|values| values.display_name.clone())
                .or_else(|| registry.get(&object.card_id).map(|d| d.name.clone()))
        })
        .unwrap_or_else(|| "[object]".to_string())
}

fn describe_target_for_log(
    state: &GameState,
    registry: &'static CardRegistry,
    tid: ObjectId,
) -> String {
    if state.player_idx(tid as i32).is_some() {
        format!("P{tid}")
    } else {
        object_display_name(state, registry, tid)
    }
}

pub(super) fn format_spell_targets_log(
    state: &GameState,
    registry: &'static CardRegistry,
    targets: &[ObjectId],
) -> String {
    if targets.is_empty() {
        String::new()
    } else {
        let s: Vec<String> = targets
            .iter()
            .map(|&t| describe_target_for_log(state, registry, t))
            .collect();
        format!(" — {}", s.join(", "))
    }
}

pub(super) fn default_deck_list(player_index: usize) -> Vec<String> {
    if player_index == 0 {
        let mut d: Vec<String> = std::iter::repeat_n("mountain".into(), 20).collect();
        d.extend(std::iter::repeat_n("lightning_bolt".into(), 20));
        d.extend(std::iter::repeat_n("grizzly_bears".into(), 20));
        d.truncate(60);
        d
    } else {
        let mut d: Vec<String> = std::iter::repeat_n("forest".into(), 20).collect();
        d.extend(std::iter::repeat_n("giant_growth".into(), 20));
        d.extend(std::iter::repeat_n("counterspell".into(), 20));
        d.truncate(60);
        d
    }
}

pub(super) fn finish_with_events(eng: &GameEngine, events: Vec<RuledEvent>) -> RuledEventBatch {
    let mut b = RuledEventBatch {
        payment_preview: None,
        resolution_prompt_state: None,
        replace_stack_presentation: false,
        automation_continuation: None,
        events,
        legal_by_player: Default::default(),
    };
    legal_actions::fill_legal(&mut b, eng);
    b
}

/// Render one [`ManaAmount`] as a brace-less symbol run for the zone view's mana-produced field
/// (e.g. `{g:1}` → `"G"`, `{c:2}` → `"CC"`, `{w:1,u:1}` → `"WU"`). Order W U B R G C is canonical.
pub(super) fn mana_amount_symbols(a: &tricerules_card_model::ManaAmount) -> String {
    let mut s = String::new();
    for (sym, n) in [
        ('W', a.w),
        ('U', a.u),
        ('B', a.b),
        ('R', a.r),
        ('G', a.g),
        ('C', a.c),
    ] {
        for _ in 0..n {
            s.push(sym);
        }
    }
    s
}

pub(super) fn ev_log(text: String) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::Log(rv1::LogMessage {
            text,
            visible_to_player_id: None,
            hidden_from_player_id: None,
            ability_presentation: None,
            private_card_look: None,
        })),
    }
}

/// Keep the engine's complete fallback while allowing the client to resolve the ability text.
pub(super) fn ev_log_ability(
    prefix: String,
    fallback: &str,
    ability: Option<rv1::PresentationRef>,
    suffix: String,
) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::Log(rv1::LogMessage {
            text: format!("{prefix}{fallback}{suffix}"),
            ability_presentation: ability.map(|ability| rv1::AbilityLogPresentation {
                prefix,
                ability: Some(ability),
                suffix,
            }),
            visible_to_player_id: None,
            hidden_from_player_id: None,
            private_card_look: None,
        })),
    }
}

pub(super) fn ev_log_private(text: String, player_id: i32) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::Log(rv1::LogMessage {
            text,
            visible_to_player_id: Some(player_id),
            hidden_from_player_id: None,
            ability_presentation: None,
            private_card_look: None,
        })),
    }
}

/// Owner-private display data for a full-card look. Validate the schema and routing contract at
/// the engine producer boundary so malformed names or viewer IDs fail closed before relay use.
pub(super) fn ev_log_private_card_look(
    text: String,
    player_id: i32,
    external_card_names: Vec<String>,
) -> Result<RuledEvent, EngineError> {
    let message = rv1::LogMessage {
        text,
        visible_to_player_id: Some(player_id),
        hidden_from_player_id: None,
        ability_presentation: None,
        private_card_look: Some(rv1::PrivateCardLook {
            viewer_player_id: Some(player_id),
            external_card_names,
        }),
    };
    tricerules_proto::validate_private_card_look(&message)
        .map_err(|_| EngineError::Illegal("invalid owner-private card look payload"))?;
    Ok(RuledEvent {
        ev: Some(rv1::ruled_event::Ev::Log(message)),
    })
}

pub(super) fn ev_log_hidden_from(text: String, player_id: i32) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::Log(rv1::LogMessage {
            text,
            visible_to_player_id: None,
            hidden_from_player_id: Some(player_id),
            ability_presentation: None,
            private_card_look: None,
        })),
    }
}

pub(super) fn ev_presentation_identity_break(object_id: ObjectId, generation: u64) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::PresentationIdentityBreak(
            rv1::PresentationIdentityBreak {
                object_id,
                zone_change_generation: generation,
            },
        )),
    }
}

/// CR 603.3b: ask `deciding_player` for the order their simultaneous triggers go on the stack.
///
/// Self-describing by design — the candidates are not on the stack yet, so a client cannot resolve
/// them to anything it already holds. `source_card_name` is carried rather than looked up because a
/// dies trigger's source may have left the battlefield in the very event that triggered it
/// (CR 603.6/603.10).
pub(super) fn ev_trigger_order_required(
    deciding_player: PlayerId,
    candidates: &[StagedTrigger],
) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::TriggerOrderRequired(
            rv1::TriggerOrderRequired {
                deciding_player_id: deciding_player,
                candidates: candidates
                    .iter()
                    .map(|staged| rv1::TriggerOrderCandidate {
                        trigger_object_id: staged.object_id,
                        source_permanent_id: staged.source_permanent_id.unwrap_or(0),
                        ability_index: staged.ability_index as u32,
                        source_card_name: staged.card_name.clone(),
                        ability_text: staged.ability_text.clone(),
                        ability_presentation: staged.presentation.clone(),
                        source_zone_change_generation: staged
                            .source_permanent_id
                            .map(|_| staged.source_zone_change),
                    })
                    .collect(),
            },
        )),
    }
}

pub(super) fn ev_phase(eng: &GameEngine, phase: rv1::PhaseId) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::PhaseChanged(rv1::PhaseChanged {
            phase_id: phase as i32,
            active_player_id: eng.state.active_player_id(),
        })),
    }
}

pub(super) fn ev_priority_changed(eng: &GameEngine) -> RuledEvent {
    RuledEvent {
        ev: Some(rv1::ruled_event::Ev::PriorityChanged(
            rv1::PriorityChanged {
                player_id: eng.state.priority_player_id(),
            },
        )),
    }
}

#[cfg(test)]
mod library_card_projection_tests {
    use super::*;

    fn token_in_library(engine: &mut GameEngine, position: usize) -> ObjectId {
        let oid = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let mut token = engine.state.objects.values().next().unwrap().clone();
        token.id = oid;
        token.card_id = "grizzly_bears".into();
        token.zone = Zone::Library;
        token.owner = 0;
        token.controller = 0;
        token.copiable_values = None;
        engine.state.objects.insert(oid, token);
        let values = engine.copiable_values_for(oid).unwrap();
        engine.state.objects.get_mut(&oid).unwrap().token_origin = Some(values);
        engine.state.players[0].library.insert(position, oid);
        oid
    }

    fn view(event: &RuledEvent) -> &rv1::RuledPerPlayerView {
        per_player(event, 0)
    }

    fn per_player(event: &RuledEvent, player_id: PlayerId) -> &rv1::RuledPerPlayerView {
        let Some(rv1::ruled_event::Ev::ZoneView(view)) = &event.ev else {
            panic!("zone view");
        };
        view.per_player
            .iter()
            .find(|player| player.player_id == player_id)
            .unwrap()
    }

    #[test]
    fn hideaway_exile_identity_is_projected_only_for_players_with_look_permission() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            700_114,
            &[0, 1],
            20,
            Some(vec![vec!["island".into(); 10], vec!["forest".into(); 10]]),
            true,
        )
        .unwrap();
        engine.state.players.push(PlayerState::new(2, 20));
        let hidden = engine.state.players[0].library.pop_front().unwrap();
        engine.state.players[0].exile.push(hidden);
        let object = engine.state.objects.get_mut(&hidden).unwrap();
        object.zone = Zone::Exile;
        object.face_down = true;
        let generation = 17;
        engine
            .state
            .zone_change_generation
            .insert(hidden, generation);
        let producer = engine
            .registry
            .get("nautiloid_ship")
            .unwrap()
            .primary_face();
        let key = LinkedExileKey {
            source_object_id: 900_114,
            source_zone_change: 0,
            producer: AbilityDefinitionId {
                card_id: "nautiloid_ship".into(),
                face_id: producer.face_id.clone(),
                ability_path: vec![producer.triggered_abilities[0].ability_id.clone()],
            },
            ability_link_id: tricerules_card_model::AbilityLinkId::new("exiled_cards").unwrap(),
            occurrence: LinkedExileOccurrence::NativeOrTokenBase,
        };
        engine
            .state
            .hideaway_look_permissions
            .insert((key, hidden, generation), BTreeSet::from([0, 1]));

        let event = engine.ev_zone_view_sync();

        for viewer in [0, 1] {
            let private = per_player(&event, viewer);
            assert_eq!(private.hideaway_exile_cards.len(), 1);
            assert_eq!(private.hideaway_exile_cards[0].object_id, hidden);
            assert_eq!(
                private.hideaway_exile_cards[0].zone_change_generation,
                generation
            );
            assert_eq!(private.hideaway_exile_cards[0].card_id, "island");
        }
        assert!(per_player(&event, 2).hideaway_exile_cards.is_empty());
    }

    // Internal mid-resolution fixture: normal command completion runs the token SBA.
    #[test]
    fn deferred_library_tokens_are_not_physical_cards_in_full_or_tracked_views() {
        for position in [0, 1, 3] {
            let mut engine = GameEngine::new(
                tricerules_cards::registry::global(),
                700_111,
                &[0, 1],
                20,
                Some(vec![vec!["island".into(); 10], vec!["forest".into(); 10]]),
                true,
            )
            .unwrap();
            let cards: Vec<_> = engine.state.players[0].library.iter().copied().collect();
            let token = token_in_library(&mut engine, position);
            let full = engine.ev_zone_view_sync();
            assert_eq!(
                view(&full)
                    .library_cards
                    .iter()
                    .map(|card| card.object_id)
                    .collect::<Vec<_>>(),
                cards
            );
            assert!(engine.state.objects[&token].is_token());
            assert!(
                engine.state.players[0].library.contains(&token),
                "SBA is deferred"
            );
            let tracked = engine.ev_zone_view_sync_tracked();
            assert!(view(&tracked).private_zones_unchanged);
            assert!(view(&tracked).library_cards.is_empty());
        }
    }

    #[test]
    fn private_library_cache_ignores_token_only_changes_but_detects_card_order_changes() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            700_112,
            &[0, 1],
            20,
            Some(vec![vec!["island".into(); 10], vec!["forest".into(); 10]]),
            true,
        )
        .unwrap();
        engine.ev_zone_view_sync();
        let token = token_in_library(&mut engine, 0);
        assert!(
            view(&engine.ev_zone_view_sync_tracked()).private_zones_unchanged,
            "adding a noncard must not change the physical library projection"
        );
        let card = engine.state.players[0].library.remove(1).unwrap();
        engine.state.players[0].library.push_back(card);
        let changed = engine.ev_zone_view_sync_tracked();
        assert!(!view(&changed).private_zones_unchanged);
        assert_eq!(view(&changed).library_cards.len(), 3);
        assert_eq!(view(&changed).library_cards.last().unwrap().object_id, card);
        engine.state.players[0].library.retain(|oid| *oid == token);
        let token_only = engine.ev_zone_view_sync_tracked();
        assert!(!view(&token_only).private_zones_unchanged);
        assert!(view(&token_only).library_cards.is_empty());
        engine.state.players[0].library.clear();
        assert!(view(&engine.ev_zone_view_sync_tracked()).private_zones_unchanged);
        assert!(
            engine.state.objects.contains_key(&token),
            "projection never deletes tokens"
        );
    }
}

#[cfg(test)]
mod phased_battlefield_view_tests {
    use super::*;

    fn per_player(event: &RuledEvent, player_id: PlayerId) -> &rv1::RuledPerPlayerView {
        let Some(rv1::ruled_event::Ev::ZoneView(view)) = &event.ev else {
            panic!("zone view");
        };
        view.per_player
            .iter()
            .find(|player| player.player_id == player_id)
            .unwrap()
    }

    fn animated_battle() -> (GameEngine, ObjectId) {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            702_260,
            &[3, 11],
            20,
            None,
            true,
        )
        .unwrap();
        engine.state.players.push(PlayerState::new(299, 20));
        let id = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let definition = engine
            .registry
            .get("invasion_of_ulgrotha_grandmother_ravi_sengir")
            .unwrap();
        engine.state.objects.insert(
            id,
            new_object_from_card(
                id,
                3,
                &definition.id,
                Zone::Battlefield,
                definition.primary_face(),
            ),
        );
        engine.state.players[0].battlefield.push(id);
        engine.state.zone_change_generation.insert(id, 1);
        engine.state.battle_protectors.insert(id, 11);
        let mut values = engine.copiable_values_for(id).unwrap();
        values.face.types.push("Creature".into());
        values.face.power = Some(5);
        values.face.toughness = Some(5);
        engine.state.objects.get_mut(&id).unwrap().copiable_values = Some(values);
        engine.state.objects.get_mut(&id).unwrap().tapped = true;
        engine
            .state
            .objects
            .get_mut(&id)
            .unwrap()
            .counters
            .insert(CounterKind::Defense, 3);
        (engine, id)
    }

    #[test]
    fn phased_animated_battle_stays_on_its_protectors_table_without_live_rules_data() {
        let (mut engine, id) = animated_battle();
        let before = engine.ev_zone_view_sync();
        assert!(per_player(&before, 3)
            .battlefield_objects
            .iter()
            .any(|object| object.object_id == id));

        assert!(engine
            .phase_out_chosen_creature(id, 11, &mut Vec::new())
            .unwrap());
        let event = engine.ev_zone_view_sync_tracked();
        let Some(rv1::ruled_event::Ev::ZoneView(zone_view)) = &event.ev else {
            panic!("zone view");
        };
        assert!(!zone_view.battlefields_unchanged);
        assert!(!per_player(&event, 3)
            .battlefield_objects
            .iter()
            .any(|object| object.object_id == id));
        let view = per_player(&event, 11);
        let object = view
            .battlefield_objects
            .iter()
            .find(|object| object.object_id == id)
            .expect("out Battle remains on its protector's physical display table");
        assert!(object.phased_out);
        assert_eq!(object.controller_player_id, None);
        assert_eq!(object.battle_protector_player_id, Some(11));
        assert_eq!(object.zone_change_generation, 1);
        assert!(!object.is_creature);
        assert_eq!((object.power, object.toughness, object.damage), (0, 0, 0));
        assert!(object.keywords.is_empty());
        assert!(object.activated_abilities.is_empty());
        assert_eq!(object.defense, 3);
        assert!(object.tapped);
        assert!(!object.effective_display_name.is_empty());
    }

    #[test]
    fn phased_face_down_permanent_remains_anonymous_and_changes_tracked_snapshot() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            702_261,
            &[3, 11],
            20,
            None,
            true,
        )
        .unwrap();
        let id = engine.state.next_object_id;
        engine.state.next_object_id += 1;
        let definition = engine.registry.get("grizzly_bears").unwrap();
        let mut object = new_object_from_card(
            id,
            3,
            &definition.id,
            Zone::Battlefield,
            definition.primary_face(),
        );
        object.face_down = true;
        engine.state.objects.insert(id, object);
        engine.state.players[0].battlefield.push(id);
        engine.state.zone_change_generation.insert(id, 1);
        engine.ev_zone_view_sync();

        assert!(engine
            .phase_out_chosen_creature(id, 11, &mut Vec::new())
            .unwrap());
        let event = engine.ev_zone_view_sync_tracked();
        let Some(rv1::ruled_event::Ev::ZoneView(zone_view)) = &event.ev else {
            panic!("zone view");
        };
        assert!(!zone_view.battlefields_unchanged);
        let object = per_player(&event, 3)
            .battlefield_objects
            .iter()
            .find(|object| object.object_id == id)
            .expect("phased face-down object remains physically represented");
        assert!(object.phased_out);
        assert_eq!(object.controller_player_id, None);
        assert!(object.face_down);
        assert_eq!(object.effective_display_name, "Face-down creature");
        assert!(object.copy_annotation.is_empty());
        assert!(!object.is_creature);
        assert_eq!((object.power, object.toughness), (0, 0));
        assert!(object.keywords.is_empty());
        assert!(object.activated_abilities.is_empty());
    }
}

#[cfg(test)]
mod face_down_exile_projection_tests {
    use super::*;

    #[test]
    fn public_display_name_does_not_reveal_face_down_exile_identity() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            700_113,
            &[0, 1],
            20,
            Some(vec![vec!["island".into(); 10], vec!["forest".into(); 10]]),
            true,
        )
        .unwrap();
        let hidden = engine.state.players[0].library[0];
        let object = engine.state.objects.get_mut(&hidden).unwrap();
        object.zone = Zone::Exile;
        object.face_down = true;

        assert_eq!(
            object_display_name(&engine.state, engine.registry, hidden),
            "Face-down exiled card"
        );
    }
}
