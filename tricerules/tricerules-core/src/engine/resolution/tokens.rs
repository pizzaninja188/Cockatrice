use super::*;
use tricerules_card_model::primitives::{AttachedTokenHosts, CLUE_TOKEN_ID};

pub(super) fn create_token_copies(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateTokenCopies {
        count,
        source,
        who,
        copy_exception,
        sacrifice_timing,
        tapped_and_attacking,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let typed_copy_origin = matches!(
        &source,
        TokenCopySource::TriggerObject | TokenCopySource::LinkedExile { .. }
    );
    let token_batch = |objects| {
        if typed_copy_origin {
            crate::state::ProgramValue::TokenCopyBatch(objects)
        } else {
            crate::state::ProgramValue::CreatedTokenBatch(objects)
        }
    };
    cx.effect_result.set(token_batch(Vec::new()));
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let recipients = player_recipients(cx, who);
    let parked_stack = cx.parked_stack();
    let copy_exception = copy_exception
        .map(|exception| AppliedCopyException::by(cx.engine.registry, cx.top, exception));
    let snapshot = match &source {
        TokenCopySource::Source => cx.engine.source_token_copy_snapshot(cx.top),
        TokenCopySource::SourceCard => {
            copying::printed_card_copy_snapshot(cx.engine.registry, &cx.top.card_id)
        }
        TokenCopySource::TriggerObject => cx.engine.trigger_object_token_copy_snapshot(cx.top),
        TokenCopySource::LinkedExile {
            producer_ability_id,
            linked_exile_id,
        } => zones::linked_exile_copy_snapshot(
            cx.engine,
            cx.top,
            linked_exile_id.clone(),
            producer_ability_id.clone(),
        ),
        // The exact permanent the bound instruction put onto the battlefield. `matching` reads
        // its current characteristics, before the copy exists.
        TokenCopySource::PreviousEffectObject { matching } => cx
            .previous_battlefield_object()
            .filter(|oid| {
                matching.as_ref().is_none_or(|filter| {
                    super::super::targeting::object_matches_scoped_mass_filter(
                        cx.engine,
                        *oid,
                        filter,
                        cx.controller,
                    )
                })
            })
            .and_then(|_| cx.previous_effect_result.object_refs().first().copied())
            .and_then(|returned| {
                copying::observed_token_copy_snapshot(
                    &cx.engine.state,
                    cx.engine.registry,
                    returned,
                )
            }),
        TokenCopySource::ExiledCards => {
            let snapshots = cx.exiled_card_copy_snapshots();
            let mut entries = Vec::new();
            let mut logs = Vec::new();
            for mut snapshot in snapshots {
                if let Some(exception) = copy_exception.as_ref() {
                    copying::apply_token_copy_exception(&mut snapshot, exception)?;
                }
                let (members, messages) = cx.engine.prepare_token_entries(
                    TokenCreationRequest::copies_of(
                        &snapshot,
                        count,
                        recipients.clone(),
                        cx.spell_label,
                    ),
                    false,
                )?;
                entries.extend(members);
                logs.extend(messages);
            }
            let minted_ids = entries
                .iter()
                .map(|entry| entry.event.object_id)
                .collect::<Vec<_>>();
            if cx.engine.begin_token_entry_batch_with_stack(
                parked_stack,
                entries,
                logs,
                TokenEntryBatchOptions {
                    delayed_sacrifice: sacrifice_timing,
                    ..Default::default()
                },
                cx.events,
            )? {
                return Ok(EffectOutcome::Suspended);
            }
            cx.effect_result
                .set(token_batch(cx.engine.token_entry_object_refs(&minted_ids)));
            return Ok(EffectOutcome::Continue);
        }
        TokenCopySource::Chosen(_) => {
            // A targeted recipient is the effect's first target role.
            let copied_role = usize::from(matches!(who, PlayerRecipient::TargetedPlayer { .. }));
            for (_, mut snapshot) in cx.target_token_copy_snapshots_in_role(copied_role) {
                if let Some(exception) = copy_exception.as_ref() {
                    copying::apply_token_copy_exception(&mut snapshot, exception)?;
                }
                let Some(produced_objects) = cx.engine.create_tokens(
                    TokenCreationRequest::copies_of(
                        &snapshot,
                        count,
                        recipients.clone(),
                        cx.spell_label,
                    ),
                    parked_stack.clone(),
                    false,
                    sacrifice_timing,
                    cx.events,
                )?
                else {
                    return Ok(EffectOutcome::Suspended);
                };
                cx.effect_result.append(token_batch(produced_objects))?;
            }
            return Ok(EffectOutcome::Continue);
        }
    };
    if let Some(mut snapshot) = snapshot {
        if let Some(exception) = copy_exception.as_ref() {
            copying::apply_token_copy_exception(&mut snapshot, exception)?;
        }
        let request = TokenCreationRequest::copies_of(&snapshot, count, recipients, cx.spell_label);
        if tapped_and_attacking {
            return begin_attacking_tokens(cx, request, sacrifice_timing);
        }
        let Some(produced_objects) =
            cx.engine
                .create_tokens(request, parked_stack, false, sacrifice_timing, cx.events)?
        else {
            return Ok(EffectOutcome::Suspended);
        };
        cx.effect_result.set(token_batch(produced_objects));
    }
    Ok(EffectOutcome::Continue)
}

impl EffectCx<'_> {
    /// The printed values of each card the bound instruction exiled that is still in exile.
    fn exiled_card_copy_snapshots(&self) -> Vec<TokenCopySnapshot> {
        self.previous_effect_result
            .card_entries()
            .iter()
            .filter(|card| card.action == CardResultAction::Exile)
            .filter_map(|card| {
                let object = self.engine.state.objects.get(&card.object_id)?;
                let current = object.zone == Zone::Exile
                    && self.engine.zone_generation(card.object_id) == card.zone_change_generation;
                current.then(|| {
                    copying::printed_card_copy_snapshot(self.engine.registry, &object.card_id)
                })?
            })
            .collect()
    }
}

pub(super) fn populate(cx: &mut EffectCx<'_>) -> Result<EffectOutcome, EngineError> {
    let mut candidates: Vec<_> = cx
        .engine
        .state
        .objects
        .values()
        .filter(|object| cx.engine.can_populate_from(object.id, cx.controller))
        .map(|object| object.id)
        .collect();
    candidates.sort_unstable();
    if candidates.is_empty() {
        return Ok(EffectOutcome::Continue);
    }
    let candidate_generations = candidates
        .iter()
        .map(|oid| {
            (
                *oid,
                cx.engine
                    .state
                    .zone_change_generation
                    .get(oid)
                    .copied()
                    .unwrap_or(0),
            )
        })
        .collect();
    let prompt = format!(
        "Choose a creature token you control to populate ({}).",
        cx.spell_label
    );
    let parked_stack = cx.parked_stack();
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                candidate_player_ids: Vec::new(),
                deciding_player_id: cx.controller,
                source_object_id: cx.top.id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::CopySource as i32,
                candidate_object_ids: candidates.clone(),
                candidate_names: candidates
                    .iter()
                    .map(|oid| {
                        cx.engine
                            .copiable_values_for(*oid)
                            .map(|values| values.display_name)
                            .unwrap_or_default()
                    })
                    .collect(),
                min: 1,
                max: 1,
                ..Default::default()
            },
        )),
    });
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        cx.controller,
        PendingResolutionPresentation {
            source_object_id: cx.top.id,
            candidates,
            min: 1,
            max: 1,
            ordered: false,
            prompt,
            choice_kind: rv1::ChoiceKind::CopySource,
            unique_names: false,
        },
        ResolutionContinuation::Populate {
            stack: parked_stack,
            candidate_generations,
        },
    ));
    Ok(EffectOutcome::Suspended)
}

impl GameEngine {
    fn can_populate_from(&self, oid: ObjectId, controller: PlayerId) -> bool {
        self.state.objects.get(&oid).is_some_and(|object| {
            object.zone == Zone::Battlefield
                && object.controller == controller
                && object.is_token()
                && self
                    .characteristics(oid)
                    .is_some_and(|face| face.is_creature())
        })
    }

    /// Cackling Counterpart and Populate share snapshot, minting and CR 616 entry ordering.
    fn create_copied_tokens(
        &mut self,
        source: ObjectId,
        count: u32,
        stack: ParkedStackResolution,
        label: &str,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<TriggerObjectRef>>, EngineError> {
        let Some(object) = self.state.objects.get(&source) else {
            return Ok(Some(Vec::new()));
        };
        if object.zone != Zone::Battlefield {
            return Ok(Some(Vec::new()));
        }
        let Some(snapshot) = copying::token_copy_snapshot_from(&self.state, self.registry, source)
        else {
            return Ok(Some(Vec::new()));
        };
        let recipients = vec![stack.item.controller];
        self.create_tokens(
            TokenCreationRequest::copies_of(&snapshot, count, recipients, label),
            stack,
            false,
            None,
            events,
        )
    }

    pub(in crate::engine) fn finish_populate_choice(
        &mut self,
        pending: PendingResolution,
        chosen: ObjectId,
    ) -> Result<RuledEventBatch, EngineError> {
        let ResolutionContinuation::Populate {
            stack,
            candidate_generations,
        } = &pending.continuation
        else {
            return Err(EngineError::Illegal("not a Populate choice"));
        };
        let generation = self
            .state
            .zone_change_generation
            .get(&chosen)
            .copied()
            .unwrap_or(0);
        if !candidate_generations.contains(&(chosen, generation))
            || !self.can_populate_from(chosen, pending.deciding_player)
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal("stale Populate source"));
        }
        let stack = stack.clone();
        let mut events = Vec::new();
        let Some(produced_objects) =
            self.create_copied_tokens(chosen, 1, stack.clone(), "Populate", &mut events)?
        else {
            if let Some(resolution) = self.state.pending_resolution.as_mut() {
                if let Some(parked) = resolution.continuation.stack_mut() {
                    parked.restore_execution_from_owned(stack);
                }
            }
            return Ok(super::super::events::finish_with_events(self, events));
        };
        let mut previous_result = stack.previous_result().clone();
        previous_result.set(crate::state::ProgramValue::CreatedTokenBatch(
            produced_objects,
        ));
        self.resume_parked_stack_with_completion(stack, previous_result, events)
    }
}

pub(super) fn create_tokens(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateTokens {
        token,
        count,
        who,
        tapped,
        sacrifice_timing,
        power_toughness,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    // "Target player creates ..." owns its player target role (role 0). CR 608.2b: when that
    // target is no longer legal (or has left the game), the instruction creates nothing.
    if !targeted_recipient_is_current(cx, who) {
        return Ok(EffectOutcome::Continue);
    }
    let item = cx.top.clone();
    let parked_stack = cx.parked_stack();
    let recipients = player_recipients(cx, who);
    let engine = &mut *cx.engine;
    let events = &mut *cx.events;
    let controller = cx.controller;
    let spell_label = cx.spell_label;
    let count = engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(&item, controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    // CR 111.4: an effect-defined size is fixed once, as this instruction resolves, and becomes
    // part of every created token's copiable values.
    let sized = match &power_toughness {
        Some(size) => {
            let size = engine.resolve_amount(
                size,
                AmountContext::for_stack_item(&item, controller)
                    .with_previous_effect_result(cx.previous_effect_result),
            );
            Some(engine.sized_token_values(&token, size)?)
        }
        None => None,
    };
    let Some(created) = engine.create_tokens(
        TokenCreationRequest {
            token_id: &token,
            copy: sized.as_ref(),
            count,
            recipients,
            spell_label,
        },
        parked_stack,
        tapped,
        sacrifice_timing,
        events,
    )?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    // CR 608.2: publish the created token(s) so a later instruction in this resolution can name
    // "the token it created" through the shipped `PreviousEffectObject` reference.
    cx.effect_result
        .set(crate::state::ProgramValue::CreatedTokenBatch(created));

    Ok(EffectOutcome::Continue)
}

/// CR 111 / 303.4i: create one Aura token attached to each named permanent. Every token carries
/// an entry receipt for its host, so the shared entry pipeline rechecks the host's incarnation and
/// the token's enchant ability (protection included) until the batch commits, and creates nothing
/// for a host that fails.
pub(super) fn create_attached_tokens(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateAttachedTokens { token, attached_to } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let hosts = match &attached_to {
        AttachedTokenHosts::Subject(subject) => cx.resolve_battlefield_subjects(subject),
        AttachedTokenHosts::Each(filter) => snapshot_creature_scope(
            cx.engine,
            filter,
            cx.controller,
            cx.top.source_permanent_id.unwrap_or(cx.top.id),
        ),
    };
    let enchant = cx
        .engine
        .registry
        .get(&token)
        .ok_or_else(|| EngineError::MissingCard(token.clone()))?
        .primary_face()
        .spell_effect
        .iter()
        .find_map(|effect| match effect {
            SpellEffectKind::AuraAttach { target } => Some(target.clone()),
            _ => None,
        })
        .ok_or(EngineError::Illegal("attached token is not an Aura"))?;
    let parked_stack = cx.parked_stack();
    let mut entries = Vec::new();
    let mut logs = Vec::new();
    for host in hosts {
        let host_generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&host)
            .copied()
            .unwrap_or(0);
        let (mut members, messages) = cx.engine.prepare_token_entries(
            TokenCreationRequest {
                token_id: &token,
                copy: None,
                count: 1,
                recipients: vec![cx.controller],
                spell_label: cx.spell_label,
            },
            false,
        )?;
        for member in &mut members {
            member.event.attached_to = Some(AttachmentRecipient::Object(host));
            member.event.accepted_aura_recipient = Some(crate::state::AcceptedAuraEntryRecipient {
                filter: enchant.clone(),
                entering_zone_generation: 0,
                entering_copy_revision: 0,
                recipient_generation: Some(host_generation),
                copy_candidate: None,
            });
        }
        entries.extend(members);
        logs.extend(messages);
    }
    let logs = GameEngine::token_creation_logs(entries.iter(), &logs, cx.spell_label);
    let minted_ids = entries
        .iter()
        .map(|entry| entry.event.object_id)
        .collect::<Vec<_>>();
    if cx.engine.begin_token_entry_batch_with_stack(
        parked_stack,
        entries,
        logs,
        TokenEntryBatchOptions::default(),
        cx.events,
    )? {
        return Ok(EffectOutcome::Suspended);
    }
    cx.effect_result
        .set(crate::state::ProgramValue::CreatedTokenBatch(
            cx.engine.token_entry_object_refs(&minted_ids),
        ));
    Ok(EffectOutcome::Continue)
}

/// Whether an effect that owns its recipient's player target (role 0) may still use it. A
/// recipient of any other kind is not a target.
fn targeted_recipient_is_current(cx: &EffectCx<'_>, who: PlayerRecipient) -> bool {
    let PlayerRecipient::TargetedPlayer { group_index, .. } = who else {
        return true;
    };
    cx.targets.first().copied().is_some_and(|target| {
        target_player_from_group(cx.target_receipts, group_index) == Some(target as PlayerId)
            && targeted_player_is_current(cx, target)
    })
}

fn targeted_player_is_current(cx: &EffectCx<'_>, target: ObjectId) -> bool {
    cx.target_is_current_in_role(target, 0)
        && cx
            .engine
            .state
            .player_idx(target as PlayerId)
            .is_some_and(|idx| !cx.engine.state.players[idx].has_lost)
}

pub(super) fn investigate(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::Investigate { count, who } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    if !targeted_recipient_is_current(cx, who) {
        return Ok(EffectOutcome::Continue);
    }
    let mut item = cx.top.clone();
    // CR 608.2b: a count over "those players" reads no information about an illegal target.
    if !cx.targets_by_role.is_empty() {
        item.targets
            .retain(|target| targeted_player_is_current(cx, target.object_id));
    }
    let parked_stack = cx.parked_stack();
    let recipients = player_recipients(cx, who);
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(&item, cx.controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let actions = recipients
        .into_iter()
        .flat_map(|player| std::iter::repeat_n(player, count as usize))
        .collect();
    let Some(created) = cx.engine.run_investigates(
        parked_stack,
        actions,
        Vec::new(),
        cx.spell_label.to_string(),
        cx.events,
    )?
    else {
        return Ok(EffectOutcome::Suspended);
    };
    // CR 608.2: later instructions may name every Clue this instruction created.
    cx.effect_result
        .set(crate::state::ProgramValue::CreatedTokenBatch(created));
    Ok(EffectOutcome::Continue)
}

impl GameEngine {
    /// The registered token's values with the creating effect's N/N size (CR 111.4). These are
    /// the token's own copiable values, not a copy effect: the token is created from them.
    fn sized_token_values(
        &self,
        token_id: &str,
        size: u32,
    ) -> Result<TokenCopySnapshot, EngineError> {
        let definition = self
            .registry
            .get(token_id)
            .ok_or_else(|| EngineError::MissingCard(token_id.to_string()))?;
        let mut face = definition.primary_face().clone();
        if !face.is_creature {
            return Err(EngineError::Illegal(
                "a sized token must be a creature token",
            ));
        }
        let size = i32::try_from(size).unwrap_or(i32::MAX);
        face.power = Some(size);
        face.toughness = Some(size);
        Ok(TokenCopySnapshot {
            token_id: token_id.to_string(),
            values: CopiableValues {
                source_card_id: token_id.to_string(),
                source_face_index: 0,
                face,
                prototyped: false,
                display_name: definition.name.clone(),
                room_faces: None,
            },
            faces: None,
            face_up_index: 0,
        })
    }

    /// CR 701.16a: perform each investigate action in order. Every action creates its own Clue
    /// batch (token replacements such as doublers apply per action) and completes before the next
    /// begins. Returns `None` when a Clue entry parked for a CR 616 choice; the parked batch
    /// carries the remaining actions and resumes through
    /// [`Self::finish_investigate_after_token_entry`].
    pub(in crate::engine) fn run_investigates(
        &mut self,
        stack: ParkedStackResolution,
        actions: Vec<PlayerId>,
        mut created: Vec<TriggerObjectRef>,
        spell_label: String,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<Option<Vec<TriggerObjectRef>>, EngineError> {
        let mut actions = actions.into_iter();
        while let Some(player) = actions.next() {
            let (entries, logs) = self.prepare_token_entries(
                TokenCreationRequest {
                    token_id: CLUE_TOKEN_ID,
                    copy: None,
                    count: 1,
                    recipients: vec![player],
                    spell_label: &spell_label,
                },
                false,
            )?;
            let ids = entries
                .iter()
                .map(|entry| entry.event.object_id)
                .collect::<Vec<_>>();
            let pending = PendingInvestigate {
                player,
                remaining: actions.clone().collect(),
                created: created.clone(),
                spell_label: spell_label.clone(),
            };
            if self.begin_token_entry_batch_with_stack(
                stack.clone(),
                entries,
                logs,
                TokenEntryBatchOptions {
                    investigate: Some(pending),
                    ..Default::default()
                },
                events,
            )? {
                return Ok(None);
            }
            created.extend(self.token_entry_object_refs(&ids));
            self.complete_investigate(player, &spell_label, events);
        }
        Ok(Some(created))
    }

    fn complete_investigate(
        &mut self,
        player: PlayerId,
        spell_label: &str,
        events: &mut Vec<rv1::RuledEvent>,
    ) {
        // A player who has left the game creates no Clue and performs no action.
        if self
            .state
            .player_idx(player)
            .is_none_or(|index| self.state.players[index].has_lost)
        {
            return;
        }
        events.push(ev_log(format!("P{player} investigates ({spell_label}).")));
        self.fire_triggers(&[GameEvent::Investigated { player }], events);
    }

    /// Resume an investigate instruction after its parked Clue batch entered: complete that
    /// action, perform the remaining actions, then continue the parked resolution.
    pub(in crate::engine) fn finish_investigate_after_token_entry(
        &mut self,
        stack: ParkedStackResolution,
        pending: PendingInvestigate,
        entered: Vec<TriggerObjectRef>,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let PendingInvestigate {
            player,
            remaining,
            mut created,
            spell_label,
        } = pending;
        created.extend(entered);
        self.complete_investigate(player, &spell_label, &mut events);
        let Some(created) =
            self.run_investigates(stack.clone(), remaining, created, spell_label, &mut events)?
        else {
            return Ok(crate::engine::events::finish_with_events(self, events));
        };
        let mut previous_result = stack.previous_result().clone();
        previous_result.set(crate::state::ProgramValue::CreatedTokenBatch(created));
        self.resume_parked_stack_with_completion(stack, previous_result, events)
    }
}

pub(super) fn create_token_batch(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateTokenBatch { tokens } = effect else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let parked_stack = cx.parked_stack();
    let mut entries = Vec::new();
    let mut logs = Vec::new();
    // Prepare every variant before processing any entry replacement or committing any member.
    for token in tokens {
        let (members, messages) = cx.engine.prepare_token_entries(
            TokenCreationRequest {
                token_id: &token,
                copy: None,
                count: 1,
                recipients: vec![cx.controller],
                spell_label: cx.spell_label,
            },
            false,
        )?;
        entries.extend(members);
        logs.extend(messages);
    }
    let minted_ids = entries
        .iter()
        .map(|entry| entry.event.object_id)
        .collect::<Vec<_>>();
    if cx.engine.begin_token_entry_batch_with_stack(
        parked_stack,
        entries,
        logs,
        TokenEntryBatchOptions::default(),
        cx.events,
    )? {
        return Ok(EffectOutcome::Suspended);
    }
    cx.effect_result
        .set(crate::state::ProgramValue::CreatedTokenBatch(
            cx.engine.token_entry_object_refs(&minted_ids),
        ));
    Ok(EffectOutcome::Continue)
}

pub(super) fn create_attacking_tokens(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let SpellEffectKind::CreateAttackingTokens {
        token,
        count,
        sacrifice_timing,
    } = effect
    else {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    };
    let controller = cx.controller;
    let count = cx.engine.resolve_amount(
        &count,
        AmountContext::for_stack_item(cx.top, controller)
            .with_previous_effect_result(cx.previous_effect_result),
    );
    let request = TokenCreationRequest {
        token_id: &token,
        copy: None,
        count,
        recipients: vec![controller],
        spell_label: cx.spell_label,
    };
    begin_attacking_tokens(cx, request, sacrifice_timing)
}

/// CR 508.4: create the requested tokens tapped and attacking. The resolving controller chooses
/// whom each one attacks; with nobody to attack they enter tapped and never attack (CR 508.4a).
fn begin_attacking_tokens(
    cx: &mut EffectCx<'_>,
    request: TokenCreationRequest<'_>,
    sacrifice_timing: Option<DelayedTokenSacrificeTiming>,
) -> Result<EffectOutcome, EngineError> {
    if request.count == 0 {
        return Ok(EffectOutcome::Continue);
    }
    let item = cx.top.clone();
    let parked_stack = cx.parked_stack();
    let controller = cx.controller;
    let options = cx.engine.attacking_entry_options(controller);
    let (entries, logs) = cx.engine.prepare_token_entries(request, true)?;
    let minted_ids = entries
        .iter()
        .map(|entry| entry.event.object_id)
        .collect::<Vec<_>>();
    if options.len() <= 1 || entries.is_empty() {
        let attacking = options.first().map(|&option| AttackingTokenBatch {
            defenders: minted_ids.iter().map(|&token| (token, option)).collect(),
        });
        if cx.engine.begin_token_entry_batch_with_stack(
            parked_stack.clone(),
            entries,
            logs,
            TokenEntryBatchOptions {
                attacking,
                delayed_sacrifice: sacrifice_timing,
                ..Default::default()
            },
            cx.events,
        )? {
            return Ok(EffectOutcome::Suspended);
        }
        cx.effect_result
            .set(crate::state::ProgramValue::CreatedTokenBatch(
                cx.engine.token_entry_object_refs(&minted_ids),
            ));
        return Ok(EffectOutcome::Continue);
    }

    let token_label = entries
        .first()
        .and_then(|entry| entry.created.identity.as_ref())
        .map(|identity| identity.name.clone())
        .unwrap_or_else(|| "token".to_string());
    let prompt = format!(
        "Choose what {token_label} 1 of {} enters attacking ({}).",
        entries.len(),
        cx.spell_label
    );
    cx.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                accepted_permanent_selections: Vec::new(),
                candidate_token_identities: Vec::new(),
                candidate_player_ids: Vec::new(),
                deciding_player_id: controller,
                source_object_id: item.id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::AttackingTokenDefender as i32,
                candidate_object_ids: Vec::new(),
                candidate_card_ids: Vec::new(),
                min: 1,
                max: 1,
                ordered: false,
                candidate_names: Vec::new(),
                candidate_server_card_ids: Vec::new(),
                unique_names: false,
                candidate_selectable: Vec::new(),
                public_reveal: None,
                candidate_source_zones: Vec::new(),
                combat_defender_options: options.clone(),
                ..Default::default()
            },
        )),
    });
    cx.engine.state.pending_resolution = Some(PendingResolution::new_choice(
        controller,
        PendingResolutionPresentation {
            source_object_id: item.id,
            candidates: Vec::new(),
            min: 1,
            max: 1,
            ordered: false,
            prompt,
            choice_kind: rv1::ChoiceKind::AttackingTokenDefender,
            unique_names: false,
        },
        ResolutionContinuation::AttackingTokenDefenders {
            stack: parked_stack,
            entries,
            logs,
            chosen_defenders: Vec::new(),
            current_options: options,
            delayed_sacrifice: sacrifice_timing,
        },
    ));
    Ok(EffectOutcome::Suspended)
}

pub(super) fn sacrifice_observed_objects(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    if effect != SpellEffectKind::SacrificeObservedObjects {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    }
    let observed = cx
        .engine
        .take_observed_cohort(cx.top)
        .ok_or(EngineError::Illegal("delayed token cohort missing"))?;
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let mut dies = Vec::new();
    let mut sacrificed = 0usize;
    let mut departures = Vec::new();
    for reference in observed {
        let generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&reference.object_id)
            .copied()
            .unwrap_or(0);
        let Some(object) = cx.engine.state.objects.get(&reference.object_id) else {
            continue;
        };
        if object.zone != Zone::Battlefield
            || object.controller != cx.controller
            || generation != reference.zone_change_generation
        {
            continue;
        }
        let owner = object.owner;
        let source = cx.engine.trigger_source_snapshot(reference.object_id);
        let was_creature = cx
            .engine
            .characteristics(reference.object_id)
            .is_some_and(|value| value.is_creature());
        departures.push((reference, owner, source, was_creature));
    }
    // The cohort is one simultaneous instruction. Its first departure may remove a static
    // type-granting effect, so all sacrifice snapshots must precede the first move.
    let ids = departures
        .iter()
        .map(|(reference, ..)| reference.object_id)
        .collect::<Vec<_>>();
    let died = sacrifice_permanents(&mut cx.engine.state, cx.engine.registry, &ids)?;
    for ((reference, owner, source, was_creature), died) in departures.into_iter().zip(died) {
        cx.events.push(permanent_moved_event(
            &cx.engine.state,
            reference.object_id,
            owner,
            rv1::permanent_moved::Destination::Graveyard,
        ));
        if let Some(source) = source {
            dies.extend(sacrifice_events(source, was_creature, cx.controller, died));
        }
        sacrificed += 1;
    }
    cx.engine.fire_zone_triggers(zone_snapshot, dies, cx.events);
    cx.events.push(ev_log(format!(
        "P{} sacrifices {sacrificed} delayed token(s).",
        cx.controller
    )));
    Ok(EffectOutcome::Continue)
}

pub(super) fn exile_observed_objects(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    if effect != SpellEffectKind::ExileObservedObjects {
        return Err(EngineError::Illegal("resolution dispatch mismatch"));
    }
    let observed = cx
        .engine
        .take_observed_cohort(cx.top)
        .ok_or(EngineError::Illegal("delayed token cohort missing"))?;
    let zone_snapshot = cx.engine.snapshot_zone_event();
    let mut leave_events = Vec::new();
    let mut departures = Vec::new();
    for reference in observed {
        let generation = cx
            .engine
            .state
            .zone_change_generation
            .get(&reference.object_id)
            .copied()
            .unwrap_or(0);
        let Some(object) = cx.engine.state.objects.get(&reference.object_id) else {
            continue;
        };
        if object.zone != Zone::Battlefield || generation != reference.zone_change_generation {
            continue;
        }
        let owner = object.owner;
        let name = object_display_name(&cx.engine.state, cx.engine.registry, reference.object_id);
        leave_events.extend(cx.engine.battlefield_leave_event(reference.object_id));
        departures.push((reference.object_id, owner, name));
    }
    for (object_id, owner, name) in &departures {
        move_object_to_zone(
            &mut cx.engine.state,
            cx.engine.registry,
            *object_id,
            Zone::Exile,
            None,
        )?;
        cx.events.push(permanent_moved_event(
            &cx.engine.state,
            *object_id,
            *owner,
            rv1::permanent_moved::Destination::Exile,
        ));
        cx.events.push(ev_log(format!(
            "{} exiles {name} from its token-copy cohort.",
            cx.spell_label
        )));
    }
    cx.engine
        .fire_zone_triggers(zone_snapshot, leave_events, cx.events);
    Ok(EffectOutcome::Continue)
}
