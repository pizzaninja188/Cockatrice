//! "Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards
//! with that name and exile them. Then that player shuffles." (The Rise of Sozin). The name is
//! chosen as this resolves, so nobody can respond to it, and it is public. "Search its owner's
//! graveyard, hand, and library for any number of cards with that name" (Deadly Cover-Up) skips the
//! choice and makes the same search for the names of a card an earlier instruction picked.
use super::events::{ev_log, finish_with_events, object_display_name};
use super::*;
use crate::state::{
    NamedCardSearchStage, PendingNamedCardSearch, PendingResolution, PendingResolutionPresentation,
    PlayerOutcome, ProgramValue, ResolutionContinuation,
};

impl GameEngine {
    /// CR 201.4: the player names one card, so one face of a multiface card, never "A // B". Only
    /// cards this engine knows can be in a deck, so naming any other card would find nothing.
    fn canonical_card_name(&self, name: &str) -> Option<String> {
        let name = name.trim();
        self.registry
            .definitions()
            .filter(|definition| !self.registry.is_token(&definition.id))
            .flat_map(|definition| definition.faces_iter())
            .find(|face| face.name.eq_ignore_ascii_case(name))
            .map(|face| face.name.clone())
    }

    pub(super) fn begin_named_card_search(
        &mut self,
        stack: ParkedStackResolution,
        searched_player: PlayerId,
        max: Option<u32>,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        let player = stack.item.controller;
        let prompt = format!("P{player}: choose a card name.");
        let source_object_id = stack.item.id;
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    deciding_player_id: player,
                    source_object_id,
                    prompt_text: prompt.clone(),
                    choice_kind: rv1::ChoiceKind::CardName as i32,
                    min: 1,
                    max: 1,
                    ..Default::default()
                },
            )),
        });
        events.push(ev_log(prompt.clone()));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            player,
            PendingResolutionPresentation {
                source_object_id,
                candidates: Vec::new(),
                min: 1,
                max: 1,
                ordered: false,
                prompt,
                choice_kind: rv1::ChoiceKind::CardName,
                unique_names: false,
            },
            ResolutionContinuation::NamedCardSearch {
                stack,
                search: PendingNamedCardSearch {
                    searched_player,
                    max,
                    stage: NamedCardSearchStage::ChoosingName,
                },
            },
        ));
    }

    /// Look through `searched_player`'s zones for cards with any of `names`. Returns the completed
    /// result, or `None` while the search is waiting for an answer.
    pub(super) fn begin_same_name_search(
        &mut self,
        stack: ParkedStackResolution,
        searched_player: PlayerId,
        names: Vec<String>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<ProgramValue>, EngineError> {
        let live = self
            .state
            .player_idx(searched_player)
            .is_some_and(|index| !self.state.players[index].has_lost);
        if !live {
            return Ok(Some(ProgramValue::PlayerOutcomes(Vec::new())));
        }
        let search = PendingNamedCardSearch {
            searched_player,
            max: None,
            stage: NamedCardSearchStage::ChoosingName,
        };
        if self.offer_named_card_search(&stack, &search, &names, events) {
            return Ok(None);
        }
        self.carry_out_named_card_search(stack.item.controller, searched_player, &[], events)
            .map(Some)
    }

    /// Accept the chosen name and look through the searched player's zones for it.
    pub(super) fn finish_card_name_choice(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::NamedCardSearch { stack, search } = &pending.continuation
        else {
            unreachable!("the caller matched this continuation")
        };
        let only_a_name = *answer
            == rv1::SubmitResolutionChoice {
                resolution_prompt_id: answer.resolution_prompt_id,
                chosen_card_name: answer.chosen_card_name.clone(),
                ..Default::default()
            };
        let Some(name) = self
            .canonical_card_name(&answer.chosen_card_name)
            .filter(|_| only_a_name)
        else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("that is not the name of a known card"));
        };
        let (stack, search) = (stack.clone(), search.clone());
        let mut events = vec![ev_log(format!(
            "P{} chooses the card name {name}.",
            pending.deciding_player
        ))];
        self.state.pending_resolution = None;
        if self.offer_named_card_search(&stack, &search, &[name], &mut events) {
            return Ok(finish_with_events(self, events));
        }
        self.complete_named_card_search(stack, &search, &[], events)
    }

    /// CR 701.23a: searching a zone means looking at all of it, so every card is shown and only
    /// the named ones can be taken. Returns whether there was anything to look at.
    fn offer_named_card_search(
        &mut self,
        stack: &ParkedStackResolution,
        search: &PendingNamedCardSearch,
        names: &[String],
        events: &mut Vec<rv1::RuledEvent>,
    ) -> bool {
        let Some(index) = self.state.player_idx(search.searched_player) else {
            return false;
        };
        let zones = &self.state.players[index];
        let mut library = zones.library.iter().copied().collect::<Vec<_>>();
        // The search doesn't reveal the library's order, which nobody has looked at.
        library.sort_by_cached_key(|oid| {
            (
                object_display_name(&self.state, self.registry, *oid),
                self.state.objects[oid].card_id.clone(),
                *oid,
            )
        });
        let shown = zones
            .graveyard
            .iter()
            .map(|oid| (*oid, rv1::ChoiceCandidateSourceZone::Graveyard))
            .chain(
                zones
                    .hand
                    .iter()
                    .map(|oid| (*oid, rv1::ChoiceCandidateSourceZone::Hand)),
            )
            .chain(
                library
                    .into_iter()
                    .map(|oid| (oid, rv1::ChoiceCandidateSourceZone::Library)),
            )
            .filter(|(oid, _)| self.state.is_card_object(*oid))
            .collect::<Vec<_>>();
        if shown.is_empty() {
            return false;
        }
        let definition_of = |oid: &ObjectId| self.registry.get(&self.state.objects[oid].card_id);
        let selectable = shown
            .iter()
            .map(|(oid, _)| {
                definition_of(oid).is_some_and(|definition| {
                    names
                        .iter()
                        .any(|name| definition.names_outside_stack().contains(&name.as_str()))
                })
            })
            .collect::<Vec<_>>();
        let candidates = shown.iter().map(|(oid, _)| *oid).collect::<Vec<_>>();
        let matching = shown
            .iter()
            .zip(&selectable)
            .filter(|(_, selectable)| **selectable)
            .map(|((oid, _), _)| (*oid, self.zone_generation(*oid)))
            .collect();
        let player = stack.item.controller;
        // Everyone sees the bounds, so they must not depend on what the hidden zones hold.
        let max = search.max.unwrap_or(candidates.len() as u32);
        let quantity = match search.max {
            Some(max) => format!("up to {max} card(s)"),
            None => "any number of cards".to_owned(),
        };
        let prompt = format!(
            "P{player}: search P{}'s graveyard, hand, and library for {quantity} named {}.",
            search.searched_player,
            names.join(" or ")
        );
        events.push(rv1::RuledEvent {
            ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
                rv1::ResolutionChoiceRequired {
                    deciding_player_id: player,
                    source_object_id: stack.item.id,
                    prompt_text: prompt.clone(),
                    choice_kind: rv1::ChoiceKind::ZoneSearch as i32,
                    candidate_card_ids: candidates
                        .iter()
                        .map(|oid| self.state.objects[oid].card_id.clone())
                        .collect(),
                    candidate_names: candidates
                        .iter()
                        .map(|oid| object_display_name(&self.state, self.registry, *oid))
                        .collect(),
                    candidate_source_zones: shown.iter().map(|(_, zone)| *zone as i32).collect(),
                    candidate_selectable: selectable,
                    candidate_object_ids: candidates.clone(),
                    min: 0,
                    max,
                    ..Default::default()
                },
            )),
        });
        events.push(ev_log(prompt.clone()));
        self.state.pending_resolution = Some(PendingResolution::new_choice(
            player,
            PendingResolutionPresentation {
                source_object_id: stack.item.id,
                candidates,
                min: 0,
                max,
                ordered: false,
                prompt,
                choice_kind: rv1::ChoiceKind::ZoneSearch,
                unique_names: false,
            },
            ResolutionContinuation::NamedCardSearch {
                stack: stack.clone(),
                search: PendingNamedCardSearch {
                    stage: NamedCardSearchStage::Searching { matching },
                    ..search.clone()
                },
            },
        ));
        true
    }

    pub(super) fn finish_named_card_search(
        &mut self,
        pending: PendingResolution,
        chosen: &[ObjectId],
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::NamedCardSearch { stack, search } = &pending.continuation
        else {
            unreachable!("the caller matched this continuation")
        };
        let NamedCardSearchStage::Searching { matching } = &search.stage else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("choose a card name first"));
        };
        let legal = chosen.len() <= search.max.map_or(usize::MAX, |max| max as usize)
            && chosen.iter().collect::<HashSet<_>>().len() == chosen.len()
            && chosen
                .iter()
                .all(|oid| matching.contains(&(*oid, self.zone_generation(*oid))));
        if !legal {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "that card does not have the chosen name",
            ));
        }
        let (stack, search) = (stack.clone(), search.clone());
        self.state.pending_resolution = None;
        self.complete_named_card_search(stack, &search, chosen, Vec::new())
    }

    fn complete_named_card_search(
        &mut self,
        stack: ParkedStackResolution,
        search: &PendingNamedCardSearch,
        chosen: &[ObjectId],
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let outcomes = self.carry_out_named_card_search(
            stack.item.controller,
            search.searched_player,
            chosen,
            &mut events,
        )?;
        self.resume_parked_stack_with_completion(
            stack,
            OperationResults::from_value(outcomes),
            events,
        )
    }

    /// Exile the chosen cards and shuffle. The result has one entry for the searched player per
    /// card exiled from their hand.
    fn carry_out_named_card_search(
        &mut self,
        searcher: PlayerId,
        searched: PlayerId,
        chosen: &[ObjectId],
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<ProgramValue, EngineError> {
        let mut outcomes = Vec::new();
        if chosen.is_empty() {
            events.push(ev_log(format!("P{searcher} exiles no card.")));
        } else {
            let moves = chosen
                .iter()
                .map(|oid| (*oid, Zone::Exile, None))
                .collect::<Vec<_>>();
            let mut observed = Vec::new();
            for receipt in self.commit_observed_zone_move_batch(&moves, &mut observed)? {
                if receipt.origin == Zone::Hand && receipt.destination == Zone::Exile {
                    outcomes.push(PlayerOutcome {
                        player: searched,
                        acted: true,
                        able: true,
                        discarded: Vec::new(),
                    });
                }
                events.push(ev_log(format!(
                    "P{searcher} exiles {} from P{searched}'s {}.",
                    object_display_name(&self.state, self.registry, receipt.object_id),
                    match receipt.origin {
                        Zone::Graveyard => "graveyard",
                        Zone::Hand => "hand",
                        _ => "library",
                    }
                )));
                events.push(resolution::permanent_moved_event(
                    &self.state,
                    receipt.object_id,
                    receipt.owner,
                    rv1::permanent_moved::Destination::Exile,
                ));
            }
            events.extend(observed);
        }
        super::shuffle_player_library_for_current_command(&mut self.state, searched);
        events.push(ev_log(format!("P{searched} shuffles their library.")));
        self.fire_triggers(
            &[GameEvent::LibrarySearched {
                searcher,
                library_owner: searched,
            }],
            events,
        );
        Ok(ProgramValue::PlayerOutcomes(outcomes))
    }

    /// The searched player's cards leave the game with them, so nothing is left to search.
    pub(super) fn refresh_named_card_search_departure(
        &mut self,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(ResolutionContinuation::NamedCardSearch { stack, search }) = self
            .state
            .pending_resolution
            .as_ref()
            .map(|pending| &pending.continuation)
        else {
            return Ok(());
        };
        let departed = self
            .state
            .player_idx(search.searched_player)
            .is_none_or(|index| self.state.players[index].has_lost);
        if !departed {
            return Ok(());
        }
        let stack = stack.clone();
        self.state.pending_resolution = None;
        let resumed = self.resume_parked_stack_with_completion(
            stack,
            OperationResults::from_value(ProgramValue::PlayerOutcomes(Vec::new())),
            std::mem::take(events),
        )?;
        events.extend(resumed.events);
        Ok(())
    }
}
