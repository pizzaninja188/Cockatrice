//! Spells cast while an effect resolves (CR 608.2g). Without paying their mana costs: Kaya's one
//! legendary spell, Jetsam's one spell from each opponent's graveyard, Improvisation Capstone's any
//! number from among the cards it exiled and The Dawning Archaic's target graveyard card. For its own
//! costs: Boiling Rock Rioter's one Ally spell. Source zones retain their own identity.
use super::card_predicates::ProposedSpell;
use super::events::{ev_log, finish_with_events};
use super::*;
use crate::state::{ResolutionCastScope, ResolutionCastTerms};

impl GameEngine {
    fn current_resolution_cast_cohort(
        &self,
        player: PlayerId,
    ) -> Vec<crate::state::ResolutionCastCandidate> {
        let Some(index) = self.state.player_idx(player) else {
            return vec![];
        };
        let mut seen = BTreeSet::new();
        legal_actions::resolution_cast_candidates(self, player)
            .into_iter()
            .filter(|(id, _, _)| seen.insert(*id))
            .map(|(id, zone, _)| crate::state::ResolutionCastCandidate {
                reference: crate::state::CardChoiceCandidateRef {
                    object_id: id,
                    zone_change_generation: self
                        .state
                        .zone_change_generation
                        .get(&id)
                        .copied()
                        .unwrap_or(0),
                    source_zone: zone,
                },
                hand_index: (zone == Zone::Hand).then(|| {
                    self.state.players[index]
                        .hand
                        .iter()
                        .position(|candidate| *candidate == id)
                        .expect("offered hand card") as u32
                }),
            })
            .collect()
    }

    pub(super) fn refresh_resolution_cast_cohort(&mut self) {
        let Some(player) = self
            .state
            .pending_resolution
            .as_ref()
            .filter(|pending| self.resolution_cast_offer_for(pending.deciding_player))
            .map(|pending| pending.deciding_player)
        else {
            return;
        };
        if self.state.pending_spell_cast.is_some() {
            return;
        }
        let current = self.current_resolution_cast_cohort(player);
        let pending = self
            .state
            .pending_resolution
            .as_mut()
            .expect("resolution cast parent");
        let ResolutionContinuation::ResolutionCast { candidates, .. } = &mut pending.continuation
        else {
            unreachable!()
        };
        if *candidates != current {
            *candidates = current;
            pending.resolution_prompt_id = crate::state::ResolutionPromptId::UNASSIGNED;
            pending.resolution_prompt_semantics = None;
        }
    }

    pub(super) fn resolution_cast_candidate_is_current(
        &self,
        player: PlayerId,
        oid: ObjectId,
    ) -> bool {
        let Some(pending) = self.state.pending_resolution.as_ref() else {
            return false;
        };
        let ResolutionContinuation::ResolutionCast { candidates, .. } = &pending.continuation
        else {
            return false;
        };
        *candidates == self.current_resolution_cast_cohort(player)
            && candidates
                .iter()
                .any(|candidate| candidate.reference.object_id == oid)
    }

    pub(super) fn resolution_cast_offer_for(&self, player: PlayerId) -> bool {
        self.state
            .pending_resolution
            .as_ref()
            .is_some_and(|pending| {
                pending.deciding_player == player
                    && matches!(
                        pending.continuation,
                        ResolutionContinuation::ResolutionCast { .. }
                    )
            })
    }

    /// Whether `player` has an offer that waives the mana cost of the spell they cast.
    pub(super) fn resolution_cast_waives_mana_cost(&self, player: PlayerId) -> bool {
        self.resolution_cast_scope_for(player)
            .is_some_and(|scope| scope.cast_method() == SpellCastMethod::WithoutManaCost)
    }

    fn resolution_cast_scope_for(&self, player: PlayerId) -> Option<&ResolutionCastScope> {
        let pending = self.state.pending_resolution.as_ref()?;
        match &pending.continuation {
            ResolutionContinuation::ResolutionCast { scope, .. }
                if pending.deciding_player == player =>
            {
                Some(scope)
            }
            _ => None,
        }
    }

    pub(super) fn resolution_cast_source_zone(
        &self,
        player: PlayerId,
        oid: ObjectId,
    ) -> Option<Zone> {
        let scope = self.resolution_cast_scope_for(player)?;
        if !self.state.is_card_object(oid) {
            return None;
        }
        if let ResolutionCastScope::OneFromEachGraveyard { remaining } = scope {
            return remaining
                .iter()
                .filter_map(|holder| self.state.player_idx(*holder))
                .any(|index| self.state.players[index].graveyard.contains(&oid))
                .then_some(Zone::Graveyard);
        }
        if let ResolutionCastScope::ExactCards {
            zone, remaining, ..
        } = scope
        {
            return remaining
                .iter()
                .any(|card| card.object_id == oid && self.exact_card_is_current(*card, *zone))
                .then_some(*zone);
        }
        let object = self.state.objects.get(&oid)?;
        let index = self.state.player_idx(player)?;
        match object.zone {
            Zone::Hand if self.state.players[index].hand.contains(&oid) => Some(Zone::Hand),
            Zone::Graveyard if self.state.players[index].graveyard.contains(&oid) => {
                Some(Zone::Graveyard)
            }
            Zone::Exile
                if object.owner == player
                    && self.state.players.iter().any(|p| p.exile.contains(&oid)) =>
            {
                let generation = self
                    .state
                    .zone_change_generation
                    .get(&oid)
                    .copied()
                    .unwrap_or(0);
                if object.face_down
                    && !self.state.hideaway_look_permissions.iter().any(
                        |((_, id, gen), viewers)| {
                            *id == oid && *gen == generation && viewers.contains(&player)
                        },
                    )
                {
                    return None;
                }
                Some(Zone::Exile)
            }
            _ => None,
        }
    }

    pub(super) fn resolution_cast_face_allowed(
        &self,
        player: PlayerId,
        oid: ObjectId,
        face_index: usize,
        prototyped: bool,
    ) -> bool {
        let Some(scope) = self.resolution_cast_scope_for(player) else {
            return false;
        };
        if self.resolution_cast_source_zone(player, oid).is_none() {
            return false;
        }
        let Some(definition) = self
            .state
            .objects
            .get(&oid)
            .and_then(|o| self.registry.get(&o.card_id))
        else {
            return false;
        };
        definition.face_available_from_hand(face_index)
            && definition.face(face_index).is_some_and(|face| {
                self.resolution_cast_spell_allowed(player, scope, oid, face, prototyped)
            })
    }

    /// Whether `player` may cast `face`, or its prototyped form, under `scope`, wherever its card is
    /// now. Checked for the offer and again as the paid spell commits.
    pub(super) fn resolution_cast_spell_allowed(
        &self,
        player: PlayerId,
        scope: &ResolutionCastScope,
        oid: ObjectId,
        face: &CardFace,
        prototyped: bool,
    ) -> bool {
        // CR 718.3 is another way to pay for the spell, so it needs an offer that has it pay.
        let prototyped_face = match face.prototyped_face() {
            Some(form) if prototyped && scope.cast_method() == SpellCastMethod::Normal => {
                Some(form)
            }
            _ if prototyped => return false,
            _ => None,
        };
        let face = prototyped_face.as_ref().unwrap_or(face);
        let kind_allowed = match scope {
            ResolutionCastScope::LegendaryFromHandGraveyardOrOwnedExile => {
                face.supertypes.iter().any(|s| s == "Legendary")
            }
            ResolutionCastScope::ExactCards {
                terms: ResolutionCastTerms::OneMatchingSpellPayingItsCosts { spell_filter },
                ..
            } => ProposedSpell::new(&self.state, self.registry, oid, player, face)
                .is_some_and(|spell| spell.matches(0, spell_filter)),
            ResolutionCastScope::OneFromEachGraveyard { .. }
            | ResolutionCastScope::ExactCards { .. } => true,
        };
        !face.is_land
            && kind_allowed
            && self.legendary_spell_cast_allowed(player, face)
            && self.spell_cast_permitted(player, face)
    }

    /// Whether a card reserved from `zone`, held there by `holder`, is one `scope` offers.
    pub(super) fn resolution_cast_origin_allowed(
        &self,
        player: PlayerId,
        scope: &ResolutionCastScope,
        zone: Zone,
        holder: PlayerId,
        oid: ObjectId,
    ) -> bool {
        match scope {
            ResolutionCastScope::LegendaryFromHandGraveyardOrOwnedExile => match zone {
                Zone::Hand | Zone::Graveyard => holder == player,
                Zone::Exile => self
                    .state
                    .objects
                    .get(&oid)
                    .is_some_and(|object| object.owner == player),
                _ => false,
            },
            ResolutionCastScope::OneFromEachGraveyard { remaining } => {
                zone == Zone::Graveyard && remaining.contains(&holder)
            }
            ResolutionCastScope::ExactCards {
                zone: offered_zone,
                remaining,
                ..
            } => zone == *offered_zone && remaining.iter().any(|card| card.object_id == oid),
        }
    }

    /// Whether the offer is worth making. Graveyards are public, so an offer over them alone ends
    /// once no card there could be cast. An offer that reaches a hand always waits, because
    /// skipping it would disclose what the hand holds.
    fn resolution_cast_offer_is_open(&self, scope: &ResolutionCastScope) -> bool {
        let ResolutionCastScope::OneFromEachGraveyard { remaining } = scope else {
            return true;
        };
        remaining
            .iter()
            .filter_map(|holder| self.state.player_idx(*holder))
            .flat_map(|index| &self.state.players[index].graveyard)
            .filter_map(|oid| self.registry.get(&self.state.objects.get(oid)?.card_id))
            .any(|definition| {
                definition.faces_iter().enumerate().any(|(index, face)| {
                    !face.is_land && definition.face_available_from_hand(index)
                })
            })
    }

    fn exact_card_is_current(&self, card: TriggerObjectRef, zone: Zone) -> bool {
        self.state
            .objects
            .get(&card.object_id)
            .is_some_and(|object| object.zone == zone)
            && self
                .payment_object_ref(card.object_id)
                .zone_change_generation
                == card.zone_change_generation
    }

    /// The graveyards of every opponent of `player` still in the game.
    pub(super) fn resolution_cast_opponent_graveyards(
        &self,
        player: PlayerId,
    ) -> ResolutionCastScope {
        ResolutionCastScope::OneFromEachGraveyard {
            remaining: self
                .state
                .players
                .iter()
                .filter(|candidate| candidate.id != player && !candidate.has_lost)
                .map(|candidate| candidate.id)
                .collect(),
        }
    }

    /// Park `stack` behind an offer to cast a spell `scope` allows. Returns the parked stack when
    /// nothing could ever be cast, so the caller finishes the resolution.
    pub(super) fn begin_resolution_cast_offer(
        &mut self,
        player: PlayerId,
        stack: ParkedStackResolution,
        scope: ResolutionCastScope,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Option<ParkedStackResolution> {
        if !self.resolution_cast_offer_is_open(&scope) {
            return Some(stack);
        }
        let prompt = match &scope {
            ResolutionCastScope::LegendaryFromHandGraveyardOrOwnedExile => "You may cast a legendary spell from your hand, graveyard, or a card you own in exile without paying its mana cost.",
            ResolutionCastScope::OneFromEachGraveyard { .. } => "You may cast a spell from each opponent's graveyard without paying its mana cost.",
            ResolutionCastScope::ExactCards {
                terms: ResolutionCastTerms::OneMatchingSpellPayingItsCosts { .. },
                ..
            } => "You may cast one of these cards, paying its costs.",
            ResolutionCastScope::ExactCards { zone: Zone::Graveyard, .. } => "You may cast the target card without paying its mana cost.",
            ResolutionCastScope::ExactCards { .. } => "You may cast any number of spells from among the exiled cards without paying their mana costs.",
        };
        let presentation = PendingResolutionPresentation {
            source_object_id: stack.item.id,
            candidates: vec![],
            min: 0,
            max: 1,
            ordered: false,
            unique_names: false,
            prompt: prompt.into(),
            choice_kind: rv1::ChoiceKind::SpecialCast,
        };
        let exact_cards_only = matches!(scope, ResolutionCastScope::ExactCards { .. });
        let continuation = ResolutionContinuation::ResolutionCast {
            stack,
            scope,
            candidates: vec![],
            undo_history_start: self.state.undoable_mana_abilities.len(),
        };
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            player,
            presentation,
            continuation,
        ));
        self.refresh_resolution_cast_cohort();
        // These cards are public and nothing but another of these casts can make one castable, so
        // the offer ends as soon as none is.
        if exact_cards_only && self.current_resolution_cast_cohort(player).is_empty() {
            let pending = self.state.pending_resolution.take();
            let Some(ResolutionContinuation::ResolutionCast { stack, .. }) =
                pending.map(|pending| pending.continuation)
            else {
                unreachable!("the resolution cast offer was just made")
            };
            return Some(stack);
        }
        events.push(
            self.resolution_cast_choice_event()
                .expect("resolution cast offer exists"),
        );
        None
    }

    /// Finish one committed spell of an offer: spend its graveyard or card and offer the next one, or let
    /// the resolving parent continue.
    pub(super) fn continue_resolution_cast_offer(
        &mut self,
        player: PlayerId,
        stack: ParkedStackResolution,
        scope: ResolutionCastScope,
        spell: ObjectId,
        holder: PlayerId,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        self.state.pending_resolution = None;
        let scope = match scope {
            ResolutionCastScope::LegendaryFromHandGraveyardOrOwnedExile => {
                return self.resume_parked_stack(stack, events);
            }
            ResolutionCastScope::OneFromEachGraveyard { mut remaining } => {
                self.exile_spell_instead_of_graveyard(spell);
                remaining.retain(|candidate| *candidate != holder);
                ResolutionCastScope::OneFromEachGraveyard { remaining }
            }
            ResolutionCastScope::ExactCards {
                terms: ResolutionCastTerms::OneMatchingSpellPayingItsCosts { .. },
                ..
            } => {
                return self.resume_parked_stack(stack, events);
            }
            ResolutionCastScope::ExactCards {
                zone,
                mut remaining,
                terms:
                    ResolutionCastTerms::WithoutManaCost {
                        exiled_instead_of_graveyard,
                    },
            } => {
                if exiled_instead_of_graveyard {
                    self.exile_spell_instead_of_graveyard(spell);
                }
                remaining.retain(|card| card.object_id != spell);
                ResolutionCastScope::ExactCards {
                    zone,
                    remaining,
                    terms: ResolutionCastTerms::WithoutManaCost {
                        exiled_instead_of_graveyard,
                    },
                }
            }
        };
        match self.begin_resolution_cast_offer(player, stack, scope, &mut events) {
            None => Ok(finish_with_events(self, events)),
            Some(stack) => self.resume_parked_stack(stack, events),
        }
    }

    /// CR 614.1a: exile this exact spell if it would be put into a graveyard from the stack.
    fn exile_spell_instead_of_graveyard(&mut self, spell: ObjectId) {
        let generation = self.payment_object_ref(spell).zone_change_generation;
        self.state
            .exiled_instead_of_graveyard_spells
            .insert((spell, generation));
    }

    pub(super) fn resolution_cast_choice_event(&self) -> Option<rv1::RuledEvent> {
        let pending = self.state.pending_resolution.as_ref()?;
        if !self.resolution_cast_offer_for(pending.deciding_player)
            || self.state.pending_spell_cast.is_some()
        {
            return None;
        }
        let actions = legal_actions::resolution_cast_candidates(self, pending.deciding_player);
        let mut seen = BTreeSet::new();
        let actions: Vec<_> = actions.into_iter().filter(|a| seen.insert(a.0)).collect();
        Some(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    resolution_prompt_id: pending.resolution_prompt_id.get(),
                    deciding_player_id: pending.deciding_player,
                    source_object_id: pending.presentation.source_object_id,
                    prompt_text: pending.presentation.prompt.clone(),
                    choice_kind: rv1::ChoiceKind::SpecialCast as i32,
                    min: 0,
                    max: 1,
                    candidate_object_ids: actions.iter().map(|a| a.0).collect(),
                    candidate_names: actions.iter().map(|a| a.2.clone()).collect(),
                    candidate_card_ids: actions
                        .iter()
                        .map(|a| self.state.objects[&a.0].card_id.clone())
                        .collect(),
                    candidate_source_zones: actions
                        .iter()
                        .map(|a| match a.1 {
                            Zone::Hand => rv1::ChoiceCandidateSourceZone::Hand,
                            Zone::Graveyard => rv1::ChoiceCandidateSourceZone::Graveyard,
                            Zone::Exile => rv1::ChoiceCandidateSourceZone::Exile,
                            _ => unreachable!(),
                        } as i32)
                        .collect(),
                    candidate_selectable: vec![true; actions.len()],
                    candidate_holder_player_ids: match self
                        .resolution_cast_scope_for(pending.deciding_player)
                    {
                        Some(ResolutionCastScope::OneFromEachGraveyard { .. }) => actions
                            .iter()
                            .map(|action| self.state.objects[&action.0].owner)
                            .collect(),
                        _ => vec![],
                    },
                    ..Default::default()
                },
            )),
        })
    }

    pub(super) fn finish_resolution_cast_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        if !answer.chosen_object_ids.is_empty()
            || !answer.chosen_player_ids.is_empty()
            || answer.selected_branch_index != 0
            || answer.chosen_combat_defender.is_some()
            || answer.payment.is_some()
            || !answer.restricted_mana.is_empty()
            || answer.cast_spell.is_some()
            || !matches!(
                decision,
                rv1::ResolutionChoiceDecision::Decline | rv1::ResolutionChoiceDecision::CastSpell
            )
            || (decision == rv1::ResolutionChoiceDecision::Decline
                && answer.spell_cast_announcement.is_some())
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("invalid resolution cast choice"));
        }
        if decision == rv1::ResolutionChoiceDecision::CastSpell {
            let player = pending.deciding_player;
            self.state.pending_resolution = Some(pending);
            let announcement =
                answer
                    .spell_cast_announcement
                    .as_ref()
                    .ok_or(EngineError::Illegal(
                        "a resolution cast requires an announcement",
                    ))?;
            let batch = self.begin_spell_cast(
                player,
                &rv1::BeginSpellCast {
                    announcement: Some(announcement.clone()),
                },
            )?;
            self.retire_resolution_prompt_during_child_cast();
            return Ok(batch);
        }
        let ResolutionContinuation::ResolutionCast { stack, .. } = pending.continuation else {
            unreachable!()
        };

        self.resume_parked_stack(
            stack,
            vec![ev_log(format!(
                "P{} casts no more spells this way.",
                pending.deciding_player
            ))],
        )
    }
}
