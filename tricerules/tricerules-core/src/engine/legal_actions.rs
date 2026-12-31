use super::combat::priority_locked_for_combat_declaration;
use super::events::object_display_name;
use super::modal_choice::ModalOffer;
use super::payment::components::{ObjectPaymentComponent, ObjectPaymentDemand};
use super::presentation::{child_presentation_ref, node_presentation_ref, presentation_ref};
use super::priority::{instant_timing_step_allowed, sorcery_speed_available};
use super::targeting::{
    ability_program, compute_ability_targets_with_context_and_program,
    compute_ability_targets_with_program, compute_spell_targets_with_program, face_mode_program,
    face_program, target_schema_with_program, TargetSourceIdentity,
};
use super::*;
use std::borrow::Cow;
use tricerules_card_model::PresentationPathComponent;

pub(super) fn fill_legal(batch: &mut RuledEventBatch, eng: &GameEngine) {
    let _memo = eng.read_memo_scope();
    // Handlers build their batches before the command-boundary prompt publisher assigns a fresh
    // ID, so this early snapshot deliberately stays inactive for an unassigned offer. The command
    // boundary refreshes it after publication; initial/reconnect/terminal batches end here.
    batch.resolution_prompt_state = Some(eng.resolution_prompt_state_snapshot());
    let reveals = super::reveals::active_reveals(eng);
    super::reveals::preserve_active_occurrences(batch, &reveals);
    batch.events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ActivePublicRevealSnapshot(
            rv1::ActivePublicRevealSnapshot { reveals },
        )),
    });
    if eng.state.is_terminal() {
        batch.legal_by_player.clear();
        return;
    }
    let combat_damage_offers = eng.combat_damage_offers();
    for p in &eng.state.players {
        if p.has_lost {
            batch.legal_by_player.remove(&p.id);
            continue;
        }
        let paying_cast = !eng.command_is_suspended()
            && (eng
                .state
                .pending_spell_cast
                .as_ref()
                .is_some_and(|pending| pending.caster == p.id)
                || eng
                    .state
                    .pending_attack_declaration
                    .as_ref()
                    .is_some_and(|pending| pending.attacking_player_id == p.id)
                || eng.paying_ability_activation(p.id));
        let mut labels = legal_labels(eng, p.id);
        let mut hand_actions = legal_hand_actions(eng, p.id);
        let mut zone_cast_actions = legal_zone_cast_actions(eng, p.id);
        let mut zone_land_actions = legal_zone_land_actions(eng, p.id);
        let mut exile_play_permission_groups = exile_play_permission_groups(eng, p.id);
        let mut permanent_actions = legal_permanent_actions(eng, p.id);
        let mut zone_ability_actions = legal_zone_ability_actions(eng, p.id);
        let mut valid_targets_by_hand_slot = BTreeMap::new();
        let mut valid_targets_by_zone_object = BTreeMap::new();
        let mut valid_targets_by_ability = BTreeMap::new();
        let mut activated_ability_modes = BTreeMap::new();
        let mut cost_choices_by_ability = BTreeMap::new();
        let mut mana_payment_by_ability = BTreeMap::new();
        let mut mana_ability_keys = HashSet::new();
        let mut battlefield_abilities = Vec::new();

        if let Some(idx) = eng.state.player_idx(p.id) {
            for (slot, &oid) in eng.state.players[idx].hand.iter().enumerate() {
                let Some(obj) = eng.state.objects.get(&oid) else {
                    continue;
                };
                let Some(def) = eng.registry.get(&obj.card_id) else {
                    continue;
                };
                for (face_index, face) in def.faces_iter().enumerate() {
                    if !def.face_available_from_hand(face_index)
                        || face.is_land
                        || !target_schema_with_program(
                            &face.spell_effect,
                            face.targeting.as_ref(),
                            face_program(eng, &obj.card_id, &face.face_id),
                        )
                        .has_targets()
                    {
                        continue;
                    }
                    let no_costs = rv1::LegalCostChoices::default();
                    let costs = hand_actions
                        .iter()
                        .find(|action| {
                            action.kind == rv1::HandActionKind::HandActionCastSpell as i32
                                && action.hand_index == slot as u32
                                && action.face_index == face_index as u32
                        })
                        .and_then(|action| action.cost_choices.as_ref())
                        .unwrap_or(&no_costs);
                    let t = legal_spell_targets(
                        eng,
                        p.id,
                        &TargetSourceIdentity::spell_face(eng, oid, face_index, p.id),
                        face,
                        costs,
                        &face.spell_effect,
                        face.targeting.as_ref(),
                        face_program(eng, &obj.card_id, &face.face_id),
                    );
                    let key = (slot as u32) << 8 | face_index as u32;
                    valid_targets_by_hand_slot.insert(key, t);
                }
            }
            for &poid in &eng.state.players[idx].battlefield {
                if !eng.state.objects.contains_key(&poid) {
                    continue;
                }
                let effective_abilities = eng.effective_activated_abilities(poid);
                for effective in &effective_abilities {
                    let ai = effective.slot as usize;
                    let ability = effective.definition.clone();
                    let key = (poid as u64) << 32 | ai as u64;
                    if ability.is_mana_ability() {
                        mana_ability_keys.insert(key);
                    }
                    mana_payment_by_ability.insert(
                        key,
                        rv1::ManaPaymentEligibility {
                            has_waterbend: ability
                                .costs
                                .iter()
                                .any(|c| matches!(c, AbilityCost::Waterbend(_))),
                            eligible_restricted_mana_group_ids: eng
                                .eligible_restricted_mana_for_ability(idx, poid),
                        },
                    );
                    cost_choices_by_ability.insert(
                        key,
                        legal_ability_cost_choices(eng, p.id, poid, ai, &ability),
                    );
                    if let Some(modal) = &ability.modal {
                        let ability_text = ability.fallback_text_with_path(
                            &object_display_name(&eng.state, eng.registry, poid),
                            &effective.ability_path(),
                        );
                        let parent_presentation = effective.presentation_node().map(|node| {
                            node_presentation_ref(
                                eng.registry,
                                &node,
                                &ability.presentation,
                                ability_text.clone(),
                            )
                        });
                        let memory = eng.activation_mode_memory(poid, &effective.occurrence, modal);
                        let modes = modal
                            .modes
                            .iter()
                            .enumerate()
                            .map(|(mode_index, mode)| {
                                let needs_target = target_schema_with_program(
                                    &mode.effects,
                                    mode.targeting.as_ref(),
                                    None,
                                )
                                .has_targets();
                                let mut targets = if needs_target {
                                    compute_ability_targets_with_program(
                                        eng,
                                        p.id,
                                        &TargetSourceIdentity::current(eng, poid),
                                        &mode.effects,
                                        mode.targeting.as_ref(),
                                        None,
                                    )
                                } else {
                                    rv1::SpellTargets::default()
                                };
                                publish_modal_permanent_target_generations(eng, &mut targets);
                                let label = tricerules_card_model::mode_fallback(
                                    &ability_text,
                                    &mode.mode_id,
                                );
                                rv1::LegalSpellMode {
                                    mode_index: mode_index as u32,
                                    label: label.clone(),
                                    selectable: !eng
                                        .mode_was_chosen(memory.as_ref(), &mode.mode_id)
                                        && (!needs_target
                                            || spell_target_groups_are_selectable(&targets)),
                                    needs_target,
                                    targets: Some(targets),
                                    presentation: parent_presentation.as_ref().map(|parent| {
                                        child_presentation_ref(
                                            eng.registry,
                                            parent,
                                            PresentationPathComponent::Mode(mode.mode_id.clone()),
                                            &mode.presentation,
                                            label,
                                        )
                                    }),
                                    linked_cast_cost: None,
                                    budget_cost: mode.budget_cost,
                                }
                            })
                            .collect();
                        activated_ability_modes.insert(
                            key,
                            rv1::LegalActivatedAbilityModes {
                                min_modes: modal.min_modes,
                                max_modes: modal.max_modes,
                                modes,
                            },
                        );
                    }
                    let program = effective_ability_program(eng, &effective.occurrence);
                    if target_schema_with_program(
                        &ability.effect,
                        ability.targeting.as_ref(),
                        program,
                    )
                    .has_targets()
                    {
                        let targets = compute_ability_targets_with_program(
                            eng,
                            p.id,
                            &TargetSourceIdentity::current(eng, poid),
                            &ability.effect,
                            ability.targeting.as_ref(),
                            program,
                        );
                        valid_targets_by_ability.insert(key, targets);
                    }
                }
                if !effective_abilities.is_empty() {
                    battlefield_abilities.push((poid, effective_abilities));
                }
            }
            for action in &zone_ability_actions {
                let source_zone = match action.source_zone() {
                    rv1::AbilitySourceZone::Hand => AbilitySourceZone::Hand,
                    rv1::AbilitySourceZone::Graveyard => AbilitySourceZone::Graveyard,
                    rv1::AbilitySourceZone::Battlefield => continue,
                };
                let Some(effective) = eng
                    .zone_activated_abilities(action.object_id, source_zone)
                    .into_iter()
                    .find(|effective| effective.slot == action.ability_index)
                else {
                    continue;
                };
                let program = eng.program_for_activation_occurrence(&effective.occurrence);
                let ability = effective.definition;
                let key = (u64::from(action.object_id) << 32) | u64::from(action.ability_index);
                mana_payment_by_ability.insert(
                    key,
                    rv1::ManaPaymentEligibility {
                        has_waterbend: ability
                            .costs
                            .iter()
                            .any(|c| matches!(c, AbilityCost::Waterbend(_))),
                        eligible_restricted_mana_group_ids: eng
                            .eligible_restricted_mana_for_ability(idx, action.object_id),
                    },
                );
                cost_choices_by_ability.insert(
                    key,
                    legal_ability_cost_choices(
                        eng,
                        p.id,
                        action.object_id,
                        action.ability_index as usize,
                        &ability,
                    ),
                );
                if target_schema_with_program(&ability.effect, ability.targeting.as_ref(), program)
                    .has_targets()
                {
                    valid_targets_by_ability.insert(
                        key,
                        compute_ability_targets_with_program(
                            eng,
                            p.id,
                            &TargetSourceIdentity::captured_for_ability(
                                action.object_id,
                                action.zone_change_generation,
                                &ability,
                            ),
                            &ability.effect,
                            ability.targeting.as_ref(),
                            program,
                        ),
                    );
                }
            }
        }
        for action in &zone_cast_actions {
            if !action.needs_target {
                continue;
            }
            let Some(object) = eng.state.objects.get(&action.object_id) else {
                continue;
            };
            let Some(face) = eng
                .registry
                .get(&object.card_id)
                .and_then(|definition| definition.face(action.face_index as usize))
            else {
                continue;
            };
            let no_costs = rv1::LegalCostChoices::default();
            let costs = action.cost_choices.as_ref().unwrap_or(&no_costs);
            let targets = legal_spell_targets(
                eng,
                p.id,
                &TargetSourceIdentity::spell_face(
                    eng,
                    action.object_id,
                    action.face_index as usize,
                    p.id,
                ),
                face,
                costs,
                &face.spell_effect,
                face.targeting.as_ref(),
                face_program(eng, &object.card_id, &face.face_id),
            );
            valid_targets_by_zone_object.insert(
                (u64::from(action.object_id) << 8) | u64::from(action.face_index),
                targets,
            );
        }

        // CR 603.3d: a triggered ability chooses its targets as it is put on the stack. While one
        // is parked waiting on its controller, publish its legal targets under the same
        // (source_oid << 32 | ability_index) key an activated ability would use, so the client can
        // highlight them and open the zone they live in (e.g. Gravedigger's graveyard). Only the
        // controller gets them — nobody else may answer the trigger.
        //
        // A same-index activated ability on the same permanent would be overwritten here, which is
        // the right precedence: priority is blocked while a trigger is pending (see priority.rs),
        // so the parked trigger is the only thing its controller can be choosing targets for.
        if let Some(pt) = eng.state.pending_triggers.front() {
            if pt.controller == p.id {
                let program = pt
                    .ability_origin
                    .as_ref()
                    .and_then(trigger_origin_definition)
                    .and_then(|definition| ability_program(eng, definition));
                let targets = compute_ability_targets_with_context_and_program(
                    eng,
                    p.id,
                    &TargetSourceIdentity::captured(pt.source_permanent_id, pt.source_zone_change),
                    &pt.ability.effect,
                    pt.ability.targeting.as_ref(),
                    pt.trigger_context,
                    program,
                );
                let key = (pt.source_permanent_id as u64) << 32 | pt.ability_index as u64;
                valid_targets_by_ability.insert(key, targets);
            }
        }

        let payment_undo_start = eng
            .state
            .pending_resolution
            .as_ref()
            .and_then(|pending| {
                (pending.deciding_player == p.id)
                    .then_some(pending.continuation.mana_window_undo_start()?)
            })
            .unwrap_or(0);
        let undoable_mana_abilities = eng
            .state
            .undoable_mana_abilities
            .iter()
            .enumerate()
            .filter(|(index, _)| *index >= payment_undo_start)
            .filter(|(_, e)| e.player == p.id)
            .count() as u32;

        // CR 508.1d / 509.1c: surface must-attack / must-block sets so the client can gate its
        // combat confirm controls exactly as the engine enforces (see combat.rs). Only the player
        // making that declaration gets the ids: the active player is given required attackers while
        // attackers are still open; the defending player is given required blockers after attackers
        // are declared and before blocks are locked in.
        let combat = eng.state.combat.as_ref();
        let attackers_open = eng.state.turn_step == TurnStep::DeclareAttackers
            && eng.state.blocking_choice().is_none()
            && !combat.map(|c| c.attackers_declared).unwrap_or(false);
        let mut attack_requirement_ids = if attackers_open && p.id == eng.state.active_player_id() {
            eng.attack_requirement_ids()
        } else {
            Vec::new()
        };
        let mut minimum_attack_requirement_count =
            if attackers_open && p.id == eng.state.active_player_id() {
                eng.minimum_attack_requirement_count() as u32
            } else {
                0
            };
        let mut attack_declaration_limits =
            if attackers_open && p.id == eng.state.active_player_id() {
                let limits = eng.attack_limits();
                limits
                    .global
                    .into_iter()
                    .map(|maximum| rv1::AttackDeclarationLimit {
                        attacked_player_id: None,
                        maximum_attackers: maximum as u32,
                    })
                    .chain(limits.players.into_iter().map(|(player, maximum)| {
                        rv1::AttackDeclarationLimit {
                            attacked_player_id: Some(player),
                            maximum_attackers: maximum as u32,
                        }
                    }))
                    .collect()
            } else {
                Vec::new()
            };
        let mut selectable_attacker_ids = if attackers_open && p.id == eng.state.active_player_id()
        {
            eng.eligible_attacker_ids(p.id)
        } else {
            Vec::new()
        };
        // CR 702.22c: which of them can hold a band together.
        let mut banding_attacker_ids: Vec<_> = selectable_attacker_ids
            .iter()
            .copied()
            .filter(|&id| eng.effective_has_keyword(id, Keyword::Banding))
            .collect();
        let mut legal_attack_assignments = if attackers_open && p.id == eng.state.active_player_id()
        {
            eng.legal_attack_assignments(p.id)
        } else {
            Vec::new()
        };
        let blocks_open = eng.state.turn_step == TurnStep::DeclareBlockers
            && !combat.map(|c| c.blockers_declared).unwrap_or(false);
        let (mut legal_block_pairs, mut required_blocker_ids) = if blocks_open
            && p.id == eng.state.priority_player_id()
            && eng.blocking_player_ids().contains(&p.id)
        {
            eng.blocking_options(p.id)
        } else {
            (Vec::new(), Vec::new())
        };

        if eng.state.pending_spell_cast.is_some()
            || eng.state.pending_attack_declaration.is_some()
            || eng.state.pending_ability_activation.is_some()
        {
            labels.clear();
            hand_actions.clear();
            zone_cast_actions.clear();
            zone_land_actions.clear();
            exile_play_permission_groups.clear();
            permanent_actions.clear();
            zone_ability_actions.clear();
            attack_requirement_ids.clear();
            minimum_attack_requirement_count = 0;
            attack_declaration_limits.clear();
            selectable_attacker_ids.clear();
            banding_attacker_ids.clear();
            legal_attack_assignments.clear();
            legal_block_pairs.clear();
            required_blocker_ids.clear();
            valid_targets_by_hand_slot.clear();
            valid_targets_by_zone_object.clear();
            activated_ability_modes.clear();
            if paying_cast {
                valid_targets_by_ability.retain(|key, _| mana_ability_keys.contains(key));
                cost_choices_by_ability.retain(|key, _| mana_ability_keys.contains(key));
                mana_payment_by_ability.retain(|key, _| mana_ability_keys.contains(key));
            } else {
                valid_targets_by_ability.clear();
                cost_choices_by_ability.clear();
                mana_payment_by_ability.clear();
            }
        }
        let pending_spell_cast = eng
            .state
            .pending_spell_cast
            .as_ref()
            .filter(|pending| pending.caster == p.id)
            .map(|pending| {
                let mut payment_preview = eng.preview_payment(
                    p.id,
                    &rv1::PreviewPayment {
                        transaction_id: pending.transaction_id,
                        revision: eng.state.command_index,
                        commit_spell_cast: Some(rv1::CommitSpellCast {
                            transaction_id: pending.transaction_id,
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                );
                // LegalActions is assembled before apply_gameplay_command advances the accepted
                // command index. Any selection published in this batch is for the next command,
                // including reconnect clients that use this snapshot before refreshing.
                if let Some(selection) = payment_preview.selection.as_mut() {
                    selection.expected_state_revision = eng.state.command_index.saturating_add(1);
                }
                rv1::PendingSpellCast {
                    transaction_id: pending.transaction_id,
                    reserved_object_id: pending.reserved_object_id,
                    announcement: Some(pending.announcement.clone()),
                    locked_total_cost: pending.locked_total_cost.clone(),
                    payment_preview: Some(payment_preview),
                    resolution_time_offer: pending.resolution_time_offer,
                    eligible_restricted_mana_group_ids: eng
                        .eligible_restricted_mana_for_pending_spell_cast(pending)
                        .unwrap_or_default(),
                }
            });

        let pending_attack_declaration = eng
            .state
            .pending_attack_declaration
            .as_ref()
            .filter(|pending| pending.attacking_player_id == p.id)
            .map(|pending| {
                let mut payment_preview = eng.preview_payment(
                    p.id,
                    &rv1::PreviewPayment {
                        transaction_id: pending.transaction_id,
                        revision: eng.state.command_index,
                        commit_attack_declaration: Some(rv1::CommitAttackDeclaration {
                            transaction_id: pending.transaction_id,
                            expected_revision: pending.revision,
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                );
                // LegalActions is built before the accepted command index advances; proposals
                // exposed in this batch are therefore for the next accepted command.
                if let Some(selection) = payment_preview.selection.as_mut() {
                    selection.expected_state_revision = eng.state.command_index.saturating_add(1);
                }
                rv1::PendingAttackDeclaration {
                    transaction_id: pending.transaction_id,
                    revision: pending.revision,
                    attacking_player_id: pending.attacking_player_id,
                    assignments: pending.assignments.clone(),
                    generic_mana_cost: pending.generic_mana_cost,
                    payment_preview: Some(payment_preview),
                    eligible_restricted_mana_group_ids: eng
                        .state
                        .player_idx(p.id)
                        .map(|player_index| {
                            eng.eligible_restricted_mana_for_attack_cost(player_index)
                        })
                        .unwrap_or_default(),
                    mana_ability_undo_options: eng.attack_mana_ability_undo_options(p.id),
                }
            });

        batch.legal_by_player.insert(
            p.id,
            LegalActions {
                automation: Some(eng.automation_snapshot(p.id)),
                affordable_hand_indices: Vec::new(),
                affordable_objects: Vec::new(),
                pending_ability_activation: eng.pending_ability_activation_for(p.id),
                opening: opening_actions(eng, p.id),
                labels,
                valid_targets_by_hand_slot,
                valid_targets_by_ability,
                undoable_mana_abilities,
                attack_requirement_ids,
                minimum_attack_requirement_count,
                attack_declaration_limits,
                required_blocker_ids,
                hand_actions,
                selectable_attacker_ids,
                zone_cast_actions,
                valid_targets_by_zone_object,
                activated_ability_modes,
                cost_choices_by_ability,
                legal_block_pairs,
                mana_payment_by_ability,
                permanent_actions,
                zone_ability_actions,
                zone_land_actions,
                exile_play_permission_groups,
                legal_attack_assignments,
                banding_attacker_ids,
                combat_damage_offers: combat_damage_offers
                    .iter()
                    .filter(|offer| offer.assigner == p.id)
                    .map(super::combat::CombatDamageOffer::wire)
                    .collect(),
                pending_spell_cast,
                pending_attack_declaration,
            },
        );
        let actions = batch
            .legal_by_player
            .get_mut(&p.id)
            .expect("inserted legal actions");
        let affordable = super::action_availability::affordable_objects(
            eng,
            p.id,
            actions,
            &battlefield_abilities,
        );
        if let Some(automation) = &mut actions.automation {
            automation.stop_reason = affordable.stop as i32;
        }
        for oid in affordable.objects {
            if let Some(slot) = p.hand.iter().position(|&hand_oid| hand_oid == oid) {
                actions.affordable_hand_indices.push(slot as u32);
            } else {
                actions.affordable_objects.push(eng.payment_object_ref(oid));
            }
        }
    }
}

fn effective_ability_program<'a>(
    engine: &'a GameEngine,
    occurrence: &ActivatedAbilityOccurrence,
) -> Option<&'a tricerules_card_model::primitives::CompiledProgram> {
    ability_program(engine, occurrence.definition()?)
}

fn publish_modal_permanent_target_generations(
    engine: &GameEngine,
    targets: &mut rv1::SpellTargets,
) {
    for group in &mut targets.groups {
        group.valid_permanent_targets = group
            .valid_permanent_ids
            .iter()
            .map(|&object_id| rv1::LegalPermanentTargetCandidate {
                object_id,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0),
            })
            .collect();
    }
}

fn trigger_origin_definition(origin: &TriggerAbilityOrigin) -> Option<&AbilityDefinitionId> {
    match origin {
        TriggerAbilityOrigin::Printed(definition)
        | TriggerAbilityOrigin::StaticGrant { definition, .. } => Some(definition),
        TriggerAbilityOrigin::SpellKeyword(crate::state::SpellKeywordOrigin::StaticGrant {
            definition,
            ..
        }) => Some(definition),
        TriggerAbilityOrigin::ResolvingGrant { definition, .. } => definition.as_ref(),
        TriggerAbilityOrigin::SpellKeyword(
            crate::state::SpellKeywordOrigin::Printed { .. }
            | crate::state::SpellKeywordOrigin::StaticEmblemGrant { .. },
        ) => None,
    }
}

pub(super) fn activated_ability_info(
    eng: &GameEngine,
    source_id: ObjectId,
    effective: &EffectiveActivatedAbility,
) -> rv1::AbilityInfo {
    let ability = &effective.definition;
    let ability_index = effective.slot as usize;
    let ability_path = effective.ability_path();
    let controller = eng
        .state
        .objects
        .get(&source_id)
        .map(|object| object.controller)
        .unwrap_or_default();
    let (mana_cost, floored_generic_reduction) =
        eng.effective_ability_mana_cost(controller, source_id, ability);
    let x_counter_mana_choice = ability.storage_counter_split_mana().map(|(first, second)| {
        rv1::ability_info::XCounterManaChoice {
            counter_label: tricerules_card_model::CounterKind::Storage
                .label()
                .to_string(),
            max_x: eng
                .state
                .objects
                .get(&source_id)
                .map(|object| object.counter_count(tricerules_card_model::CounterKind::Storage))
                .unwrap_or(0),
            first_color: mana_color_symbol(first).to_string(),
            second_color: mana_color_symbol(second).to_string(),
        }
    });
    let loyalty_x_choice = if ability.costs.contains(&AbilityCost::LoyaltyX) {
        let actor = eng.controller_of(source_id).unwrap_or(controller);
        eng.loyalty_x_range(actor, source_id)
            .map(|range| rv1::ability_info::LoyaltyXChoice {
                min_x: range.min_x,
                max_x: range.max_x,
            })
    } else {
        None
    };
    let mana_produced = eng
        .active_mana_options(source_id, ability)
        .map(|options| {
            let rendered = options
                .iter()
                .map(super::events::mana_amount_symbols)
                .collect::<Vec<_>>();
            if rendered.iter().all(|option| option.is_empty()) {
                String::new()
            } else {
                rendered.join("/")
            }
        })
        .unwrap_or_default();
    let mana_option_labels =
        if mana_produced.is_empty() && ability.mana_multiplier_count().is_some() {
            ability
                .mana_options()
                .into_iter()
                .flatten()
                .map(super::events::mana_amount_symbols)
                .collect()
        } else {
            Vec::new()
        };
    let cost_label = ability
        .costs
        .iter()
        .map(|cost| match cost {
            AbilityCost::RemoveCountersFromPermanents { count, .. } => {
                if eng.supports_accepted_aggregate_counter_shape(source_id, ability_index, ability)
                {
                    format!("Remove {count} counters from matching permanents")
                } else {
                    format!("Remove {count} counters from matching permanents (unsupported)")
                }
            }
            AbilityCost::RemoveCounters { counter, count, .. } => format!(
                "Remove {count} {}counter(s)",
                counter
                    .map(|k| format!("{} ", k.label()))
                    .unwrap_or_default()
            ),
            AbilityCost::RemoveXStorageCountersFromSource => {
                "Remove X storage counters from this land".to_string()
            }
            AbilityCost::Tap => "{T}".to_string(),
            AbilityCost::Untap => "{Q}".to_string(),
            AbilityCost::UntapPermanents { count, .. } => {
                format!("Untap {count} tapped permanents")
            }
            AbilityCost::TapPermanents { constraint, .. } => match constraint {
                ObjectPaymentConstraint::ExactCount(count) => format!("Tap {count} permanents"),
                ObjectPaymentConstraint::AggregateMinimum { minimum, .. } => {
                    format!("Tap permanents with total power {minimum} or greater")
                }
            },
            AbilityCost::Blight { count } => format!("Blight {count}"),
            AbilityCost::PayLife { amount } => format!("Pay {amount} life"),
            AbilityCost::PayXLife => "Pay X life".to_string(),
            AbilityCost::PayCommanderColorIdentityLife => eng
                .activated_life_cost(controller, std::slice::from_ref(cost))
                .map(|amount| format!("Pay {amount} life"))
                .unwrap_or_else(|| "Pay life (no commander)".to_string()),
            AbilityCost::ReturnUnblockedAttacker => "Return an unblocked attacker".to_string(),
            AbilityCost::ReturnTappedCreature => "Return a tapped creature".to_string(),
            AbilityCost::Loyalty(printed) => {
                let actor = eng.controller_of(source_id).unwrap_or(controller);
                match eng.effective_loyalty_cost(actor, source_id, *printed) {
                    Some(delta) if delta >= 0 => format!("+{delta}"),
                    Some(delta) => delta.to_string(),
                    None => "Loyalty cost unavailable".to_string(),
                }
            }
            AbilityCost::LoyaltyX => "Loyalty X".to_string(),
            AbilityCost::Mana(cost) => cost.to_string(),
            AbilityCost::Waterbend(cost) => format!("Waterbend {cost}"),
            AbilityCost::Discard => "Discard a card".to_string(),
            AbilityCost::DiscardCard { filter } => format!("Discard a {}", filter.noun()),
            AbilityCost::DiscardSelf => "Discard this card".to_string(),
            AbilityCost::ExileSelf => "Exile this card".to_string(),
            AbilityCost::SacrificeSelf => "Sacrifice this".to_string(),
            AbilityCost::SacrificePermanent { count: 1, .. } => "Sacrifice a permanent".to_string(),
            AbilityCost::SacrificePermanent { count, .. } => {
                format!("Sacrifice {count} permanents")
            }
            AbilityCost::CraftMaterials(materials) => {
                format!("Exile {} (craft)", materials.label())
            }
            AbilityCost::CollectEvidence { minimum } => format!("Collect evidence {minimum}"),
            AbilityCost::ExileGraveyardCards { constraint, .. } => format!(
                "Exile {} graveyard cards",
                constraint.exact_count().unwrap_or_default()
            ),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let concealed = eng
        .state
        .objects
        .get(&source_id)
        .is_some_and(|object| object.zone == Zone::Battlefield && object.face_down);
    let public_name = if concealed {
        "Face-down permanent".into()
    } else {
        eng.effective_face(source_id)
            .map(|face| face.name.clone())
            .unwrap_or_else(|| "Unknown card".into())
    };
    let mut fallback = effective.fallback_text(&public_name);
    // Opt in only for the new dynamic producer with a provably complete cost sequence.
    // Legacy cost labels can omit restrictions (e.g. Fountainport's token sacrifice).
    if ability
        .costs
        .contains(&AbilityCost::PayCommanderColorIdentityLife)
        && ability.costs.iter().all(|cost| {
            matches!(
                cost,
                AbilityCost::Mana(_)
                    | AbilityCost::Tap
                    | AbilityCost::PayLife { .. }
                    | AbilityCost::PayCommanderColorIdentityLife
            )
        })
        && eng
            .activated_life_cost(controller, &ability.costs)
            .is_some()
    {
        if let Some((_, effect)) = fallback.split_once(':') {
            fallback = format!("{cost_label}:{effect}");
        }
    } else if ability.cost_modifiers.is_empty()
        && ability
            .costs
            .iter()
            .any(|cost| matches!(cost, AbilityCost::Loyalty(_) | AbilityCost::LoyaltyX))
        && ability.costs.iter().all(|cost| {
            matches!(
                cost,
                AbilityCost::Mana(_)
                    | AbilityCost::Tap
                    | AbilityCost::PayLife { .. }
                    | AbilityCost::PayCommanderColorIdentityLife
                    | AbilityCost::Loyalty(_)
                    | AbilityCost::LoyaltyX
            )
        })
    {
        let actor = eng.controller_of(source_id).unwrap_or(controller);
        let life_cost = eng.activated_life_cost(controller, &ability.costs);
        let loyalty_costs_resolved = ability.costs.iter().all(|cost| match cost {
            AbilityCost::Loyalty(printed) => eng
                .effective_loyalty_cost(actor, source_id, *printed)
                .is_some(),
            AbilityCost::LoyaltyX => eng.loyalty_x_range(actor, source_id).is_some(),
            _ => true,
        });
        if life_cost.is_some()
            && eng.activated_life_cost(actor, &ability.costs) == life_cost
            && loyalty_costs_resolved
        {
            let identifier = tricerules_card_model::ability_fallback(
                &public_name,
                "activated ability",
                &ability_path,
            );
            if fallback == identifier {
                fallback = format!("{cost_label}: {fallback}");
            } else if let Some((_, effect)) = fallback.split_once(':') {
                fallback = format!("{cost_label}:{effect}");
            }
        }
    }
    let presentation = if concealed || ability.intrinsic_land_mana {
        None
    } else {
        effective.presentation_node().map(|node| {
            node_presentation_ref(eng.registry, &node, &ability.presentation, fallback.clone())
        })
    };
    rv1::AbilityInfo {
        floored_generic_reduction,
        text: fallback.clone(),
        mana_cost,
        mana_produced,
        cost_label,
        mana_option_labels,
        activatable: eng.ability_activatable(source_id, ability_index, ability),
        has_only_tap_cost: matches!(ability.costs.as_slice(), [AbilityCost::Tap]),
        presentation,
        ability_index: ability_index as u32,
        x_counter_mana_choice,
        loyalty_x_choice,
        is_mana_ability: ability.is_mana_ability(),
    }
}

fn mana_color_symbol(color: tricerules_card_model::Color) -> &'static str {
    match color {
        tricerules_card_model::Color::White => "W",
        tricerules_card_model::Color::Blue => "U",
        tricerules_card_model::Color::Black => "B",
        tricerules_card_model::Color::Red => "R",
        tricerules_card_model::Color::Green => "G",
    }
}

fn legal_zone_ability_actions(
    eng: &GameEngine,
    player: PlayerId,
) -> Vec<rv1::LegalZoneAbilityAction> {
    let Some(player_index) = eng.state.player_idx(player) else {
        return Vec::new();
    };
    let mut actions = Vec::new();
    for (source_zone, objects) in [
        (
            AbilitySourceZone::Hand,
            &eng.state.players[player_index].hand,
        ),
        (
            AbilitySourceZone::Graveyard,
            &eng.state.players[player_index].graveyard,
        ),
    ] {
        for (zone_index, &object_id) in objects.iter().enumerate() {
            let Some(object) = eng.state.objects.get(&object_id) else {
                continue;
            };
            let Some(definition) = eng.registry.get(&object.card_id) else {
                continue;
            };
            let generation = eng
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0);
            for effective in eng.zone_activated_abilities(object_id, source_zone) {
                actions.push(rv1::LegalZoneAbilityAction {
                    source_zone: match source_zone {
                        AbilitySourceZone::Hand => rv1::AbilitySourceZone::Hand as i32,
                        AbilitySourceZone::Graveyard => rv1::AbilitySourceZone::Graveyard as i32,
                        AbilitySourceZone::Battlefield | AbilitySourceZone::Exile => {
                            unreachable!("zone ability actions enumerate only hand and graveyard")
                        }
                    },
                    object_id,
                    zone_change_generation: generation,
                    hand_index: (source_zone == AbilitySourceZone::Hand)
                        .then_some(zone_index as u32),
                    ability_index: effective.slot,
                    card_name: definition.name.clone(),
                    ability: Some(activated_ability_info(eng, object_id, &effective)),
                });
            }
        }
    }
    actions
}

fn legal_permanent_actions(eng: &GameEngine, player: PlayerId) -> Vec<rv1::LegalPermanentAction> {
    if eng.state.opening.is_some()
        || eng.state.blocking_choice().is_some()
        || eng.state.priority_player_id() != player
    {
        return Vec::new();
    }
    let Some(player_index) = eng.state.player_idx(player) else {
        return Vec::new();
    };
    let mut actions = Vec::new();
    for &object_id in &eng.state.players[player_index].battlefield {
        let Some(object) = eng.state.objects.get(&object_id) else {
            continue;
        };
        if object.controller != player {
            continue;
        }
        let generation = eng
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0);
        if object.face_down
            && !eng.permanent_change_prohibited(object_id, ProhibitedPermanentChange::TurnFaceUp)
        {
            for option in eng.face_up_options(object_id, None) {
                let mana_cost = option.cost.to_string();
                let label = match option.procedure {
                    rv1::FaceUpProcedure::Disguise => {
                        format!("Turn face up (disguise) — {mana_cost}")
                    }
                    _ => format!("Turn face up — {mana_cost}"),
                };
                actions.push(rv1::LegalPermanentAction {
                    kind: rv1::PermanentActionKind::TurnFaceUp as i32,
                    object_id,
                    zone_change_generation: generation,
                    label,
                    mana_cost,
                    eligible_restricted_mana_group_ids: eng
                        .eligible_restricted_mana_for_special_action(
                            player_index,
                            SpecialActionManaPurpose::TurnFaceUp,
                        ),
                    face_index: None,
                    face_up_procedure: option.procedure as i32,
                    hand_index: None,
                    plot_for_mana_cost: false,
                });
            }
        }

        let room_timing = eng.state.active_player_id() == player
            && matches!(eng.state.turn_step, TurnStep::Main1 | TurnStep::Main2)
            && eng.state.stack.is_empty();
        if room_timing {
            if let (Some(room), Some(faces)) = (
                eng.state.room_states.get(&object_id),
                eng.room_faces(object_id),
            ) {
                for (face_index, face) in faces.iter().enumerate() {
                    if room.unlocked.get(face_index).copied() != Some(false) {
                        continue;
                    }
                    let mana_cost = eng
                        .reduced_special_action_cost(
                            player,
                            SpecialActionManaPurpose::UnlockRoomDoor,
                            &face.mana_cost,
                        )
                        .to_string();
                    actions.push(rv1::LegalPermanentAction {
                        kind: rv1::PermanentActionKind::UnlockRoomDoor as i32,
                        object_id,
                        zone_change_generation: generation,
                        label: format!("Unlock {} — {mana_cost}", face.name),
                        mana_cost,
                        eligible_restricted_mana_group_ids: eng
                            .eligible_restricted_mana_for_special_action(
                                player_index,
                                SpecialActionManaPurpose::UnlockRoomDoor,
                            ),
                        face_index: Some(face_index as u32),
                        face_up_procedure: rv1::FaceUpProcedure::Unspecified as i32,
                        hand_index: None,
                        plot_for_mana_cost: false,
                    });
                }
            }
        }
    }
    // CR 116.2k / 702.170a: plot a card from hand, or from the top of the library with Fblthp,
    // Lost on the Range, during your main phase with an empty stack.
    if eng.plot_timing_available(player) {
        let hand = eng.state.players[player_index].hand.iter().enumerate();
        let library_top = eng.state.players[player_index]
            .library
            .front()
            .filter(|_| !library_action_blocked(eng, player));
        for (hand_index, &object_id) in hand
            .map(|(index, object_id)| (Some(index as u32), object_id))
            .chain(library_top.map(|object_id| (None, object_id)))
        {
            let generation = eng
                .state
                .zone_change_generation
                .get(&object_id)
                .copied()
                .unwrap_or(0);
            for option in eng.plot_options(player, object_id) {
                let name = eng
                    .state
                    .objects
                    .get(&object_id)
                    .and_then(|object| eng.registry.get(&object.card_id))
                    .and_then(|definition| definition.face(option.face_index))
                    .map(|face| face.name.clone())
                    .unwrap_or_default();
                let mana_cost = option.cost.to_string();
                actions.push(rv1::LegalPermanentAction {
                    kind: rv1::PermanentActionKind::Plot as i32,
                    object_id,
                    zone_change_generation: generation,
                    label: format!("Plot {name} — {mana_cost}"),
                    mana_cost,
                    eligible_restricted_mana_group_ids: eng
                        .eligible_restricted_mana_for_special_action(
                            player_index,
                            SpecialActionManaPurpose::Plot,
                        ),
                    face_index: Some(option.face_index as u32),
                    face_up_procedure: rv1::FaceUpProcedure::Unspecified as i32,
                    hand_index,
                    plot_for_mana_cost: option.for_mana_cost,
                });
            }
        }
    }
    actions
}

enum ObjectPaymentRequirement {
    Exact {
        candidates: Vec<ObjectId>,
        count: u32,
    },
    Aggregate {
        candidates: Vec<(ObjectId, i64)>,
        minimum: u32,
    },
}

#[derive(Clone, Copy)]
struct AggregateAssignmentProgress {
    start: usize,
    total: i64,
    minimum: i64,
}

fn payment_assignment_exists(
    requirements: &[ObjectPaymentRequirement],
    requirement_index: usize,
    consumed: &mut HashSet<ObjectId>,
    memo: &mut HashMap<(usize, Vec<ObjectId>), bool>,
) -> bool {
    if requirement_index == requirements.len() {
        return true;
    }
    let mut consumed_key: Vec<_> = consumed.iter().copied().collect();
    consumed_key.sort_unstable();
    let memo_key = (requirement_index, consumed_key);
    if let Some(result) = memo.get(&memo_key) {
        return *result;
    }
    let result = match &requirements[requirement_index] {
        ObjectPaymentRequirement::Exact { candidates, count } => choose_exact_assignment(
            requirements,
            requirement_index,
            candidates,
            0,
            *count,
            consumed,
            memo,
        ),
        ObjectPaymentRequirement::Aggregate {
            candidates,
            minimum,
        } => choose_aggregate_assignment(
            requirements,
            requirement_index,
            candidates,
            AggregateAssignmentProgress {
                start: 0,
                total: 0,
                minimum: i64::from(*minimum),
            },
            consumed,
            memo,
        ),
    };
    memo.insert(memo_key, result);
    result
}

fn choose_exact_assignment(
    requirements: &[ObjectPaymentRequirement],
    requirement_index: usize,
    candidates: &[ObjectId],
    start: usize,
    remaining: u32,
    consumed: &mut HashSet<ObjectId>,
    memo: &mut HashMap<(usize, Vec<ObjectId>), bool>,
) -> bool {
    if remaining == 0 {
        return payment_assignment_exists(requirements, requirement_index + 1, consumed, memo);
    }
    (start..candidates.len()).any(|index| {
        let oid = candidates[index];
        if !consumed.insert(oid) {
            return false;
        }
        let works = choose_exact_assignment(
            requirements,
            requirement_index,
            candidates,
            index + 1,
            remaining - 1,
            consumed,
            memo,
        );
        consumed.remove(&oid);
        works
    })
}

fn choose_aggregate_assignment(
    requirements: &[ObjectPaymentRequirement],
    requirement_index: usize,
    candidates: &[(ObjectId, i64)],
    progress: AggregateAssignmentProgress,
    consumed: &mut HashSet<ObjectId>,
    memo: &mut HashMap<(usize, Vec<ObjectId>), bool>,
) -> bool {
    if progress.total >= progress.minimum
        && payment_assignment_exists(requirements, requirement_index + 1, consumed, memo)
    {
        return true;
    }
    let remaining_positive: i64 = candidates[progress.start..]
        .iter()
        .filter(|(_, contribution)| *contribution > 0)
        .map(|(_, contribution)| *contribution)
        .sum();
    if progress.total + remaining_positive < progress.minimum {
        return false;
    }
    (progress.start..candidates.len()).any(|index| {
        let (oid, contribution) = candidates[index];
        if contribution <= 0 || !consumed.insert(oid) {
            return false;
        }
        let works = choose_aggregate_assignment(
            requirements,
            requirement_index,
            candidates,
            AggregateAssignmentProgress {
                start: index + 1,
                total: progress.total + contribution,
                ..progress
            },
            consumed,
            memo,
        );
        consumed.remove(&oid);
        works
    })
}

fn contribution_kind_proto(kind: ObjectContributionKind) -> i32 {
    match kind {
        ObjectContributionKind::ManaValue => rv1::ObjectContributionKind::ManaValue as i32,
        ObjectContributionKind::CurrentPower => rv1::ObjectContributionKind::CurrentPower as i32,
    }
}

pub(in crate::engine) fn aggregate_constraint_proto(
    constraint: ObjectPaymentConstraint,
) -> Option<rv1::AggregateMinimumConstraint> {
    constraint
        .aggregate_minimum()
        .map(|(minimum, contribution)| rv1::AggregateMinimumConstraint {
            minimum,
            contribution_kind: contribution_kind_proto(contribution),
        })
}

fn cost_object_candidate(
    eng: &GameEngine,
    oid: ObjectId,
    contribution: i64,
) -> rv1::CostObjectCandidate {
    rv1::CostObjectCandidate {
        object: Some(rv1::CostObjectRef {
            object_id: oid,
            zone_change_generation: eng
                .state
                .zone_change_generation
                .get(&oid)
                .copied()
                .unwrap_or(0),
        }),
        contribution,
    }
}

fn object_payment_choice(
    eng: &GameEngine,
    cost_index: usize,
    zone: rv1::CostChoiceZone,
    kind: rv1::CostChoiceKind,
    candidates: Vec<ObjectId>,
    demand: impl Into<ObjectPaymentDemand>,
) -> (ObjectPaymentRequirement, rv1::LegalCostChoice) {
    let ObjectPaymentDemand {
        constraint,
        keyword,
    } = demand.into();
    let requirement = match constraint {
        ObjectPaymentConstraint::ExactCount(count) => ObjectPaymentRequirement::Exact {
            candidates: candidates.clone(),
            count,
        },
        ObjectPaymentConstraint::AggregateMinimum {
            minimum,
            contribution,
        } => ObjectPaymentRequirement::Aggregate {
            candidates: candidates
                .iter()
                .filter_map(|oid| {
                    eng.object_payment_contribution(*oid, contribution, keyword)
                        .map(|value| (*oid, value))
                })
                .collect(),
            minimum,
        },
    };
    let exact_count = constraint.exact_count();
    let contribution_kind = constraint.aggregate_minimum().map(|(_, kind)| kind);
    let choice = rv1::LegalCostChoice {
        cost_index: cost_index as u32,
        zone: zone as i32,
        min: exact_count.unwrap_or(0),
        max: exact_count.unwrap_or(candidates.len() as u32),
        kind: kind as i32,
        candidate_objects: candidates
            .iter()
            .map(|oid| {
                cost_object_candidate(
                    eng,
                    *oid,
                    contribution_kind
                        .and_then(|kind| eng.object_payment_contribution(*oid, kind, keyword))
                        .unwrap_or(0),
                )
            })
            .collect(),
        candidate_ids: candidates,
        aggregate_minimum: aggregate_constraint_proto(constraint),
        ..Default::default()
    };
    (requirement, choice)
}

fn discard_payment_choice(
    cost_index: usize,
    hand: &[ObjectId],
    candidates: Vec<ObjectId>,
) -> (ObjectPaymentRequirement, rv1::LegalCostChoice) {
    // The payment solver uses object IDs; the hand-choice protocol publishes hand slots.
    let choice = rv1::LegalCostChoice {
        cost_index: cost_index as u32,
        zone: rv1::CostChoiceZone::Hand as i32,
        candidate_ids: hand
            .iter()
            .enumerate()
            .filter_map(|(slot, oid)| candidates.contains(oid).then_some(slot as u32))
            .collect(),
        min: 1,
        max: 1,
        kind: rv1::CostChoiceKind::Discard as i32,
        candidate_objects: vec![],
        ..Default::default()
    };
    (
        ObjectPaymentRequirement::Exact {
            candidates,
            count: 1,
        },
        choice,
    )
}

pub(super) fn legal_ability_cost_choices(
    eng: &GameEngine,
    player: PlayerId,
    source: ObjectId,
    ability_index: usize,
    ability: &tricerules_card_model::ActivatedAbilityDef,
) -> rv1::LegalCostChoices {
    let Some(player_idx) = eng.state.player_idx(player) else {
        return rv1::LegalCostChoices::default();
    };
    let mut choices = vec![];
    let mut requirements = vec![];
    let mut consumed = HashSet::new();
    let mut structurally_payable = eng.ability_activatable(source, ability_index, ability);

    for (cost_index, cost) in ability.costs.iter().enumerate() {
        match cost {
            AbilityCost::RemoveCounters {
                counter,
                count,
                payment_source,
            } => {
                let choice = match payment_source {
                    CounterRemovalPaymentSource::Source => {
                        eng.counter_removal_choice(source, cost_index, *counter, *count)
                    }
                    CounterRemovalPaymentSource::SelectedPermanent(filter) => {
                        let Some(counter) = counter else {
                            structurally_payable = false;
                            continue;
                        };
                        eng.selected_counter_removal_choice(
                            player, source, cost_index, *counter, *count, filter,
                        )
                    }
                };
                structurally_payable &=
                    matches!(payment_source, CounterRemovalPaymentSource::Source)
                        || !choice.candidate_objects.is_empty();
                choices.push(choice);
            }
            AbilityCost::RemoveCountersFromPermanents {
                count,
                counter,
                filter,
            } => {
                if !eng.supports_accepted_aggregate_counter_shape(source, ability_index, ability) {
                    structurally_payable = false;
                    continue;
                }
                choices.push(eng.aggregate_counter_removal_group_choice(
                    player, source, cost_index, *count, *counter, filter,
                ));
            }
            AbilityCost::Blight { count } => {
                let choice = eng.blight_cost_choice(player, cost_index, *count);
                structurally_payable &= !choice.candidate_ids.is_empty();
                choices.push(choice);
            }
            AbilityCost::ReturnUnblockedAttacker => {
                let candidate_ids = eng.ninjutsu_return_candidates(player);
                structurally_payable &= !candidate_ids.is_empty();
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Battlefield,
                    rv1::CostChoiceKind::ReturnUnblockedAttacker,
                    candidate_ids,
                    ObjectPaymentConstraint::ExactCount(1),
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::ReturnTappedCreature => {
                let candidate_ids = eng.tapped_creature_return_candidates(player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Battlefield,
                    rv1::CostChoiceKind::ReturnTappedCreature,
                    candidate_ids,
                    ObjectPaymentConstraint::ExactCount(1),
                );
                if !choice.candidate_ids.is_empty() {
                    requirements.push(requirement);
                }
                choices.push(choice);
            }
            AbilityCost::Discard | AbilityCost::DiscardCard { .. } => {
                let component = match cost {
                    AbilityCost::DiscardCard { filter } => {
                        ObjectPaymentComponent::discard_filtered(*filter)
                    }
                    _ => ObjectPaymentComponent::discard(None),
                };
                let candidates = component.candidates(eng, player);
                let (requirement, choice) = discard_payment_choice(
                    cost_index,
                    &eng.state.players[player_idx].hand,
                    candidates,
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::SacrificeSelf | AbilityCost::DiscardSelf | AbilityCost::ExileSelf => {
                structurally_payable &= consumed.insert(source);
            }
            AbilityCost::SacrificePermanent { filter, count } => {
                let candidate_ids =
                    ObjectPaymentComponent::announced_sacrifice(Some(source), filter, *count)
                        .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Battlefield,
                    rv1::CostChoiceKind::Sacrifice,
                    candidate_ids,
                    ObjectPaymentConstraint::ExactCount(*count),
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::TapPermanents {
                constraint,
                filter,
                exclude_source,
            } => {
                let demand = ObjectPaymentDemand {
                    constraint: *constraint,
                    keyword: ability.keyword,
                };
                let candidate_ids = ObjectPaymentComponent::announced_tap(
                    Some(source),
                    filter,
                    demand,
                    (*exclude_source).then(|| eng.payment_object_ref(source)),
                    None,
                )
                .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Battlefield,
                    rv1::CostChoiceKind::Tap,
                    candidate_ids,
                    demand,
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::UntapPermanents { count, filter } => {
                let candidate_ids = ObjectPaymentComponent::announced_untap(
                    eng,
                    source,
                    filter,
                    *count,
                    ability.costs.contains(&AbilityCost::Untap),
                )
                .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Battlefield,
                    rv1::CostChoiceKind::Untap,
                    candidate_ids,
                    ObjectPaymentConstraint::ExactCount(*count),
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::ExileGraveyardCards {
                constraint,
                filter,
                exclude_source,
            } => {
                let candidate_ids = ObjectPaymentComponent::announced_graveyard_exile(
                    eng.payment_object_ref(source),
                    *constraint,
                    filter,
                    *exclude_source,
                )
                .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Graveyard,
                    rv1::CostChoiceKind::Exile,
                    candidate_ids,
                    *constraint,
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::CollectEvidence { minimum } => {
                let component = ObjectPaymentComponent::CollectEvidence {
                    minimum: *minimum,
                    excluded: None,
                };
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Graveyard,
                    rv1::CostChoiceKind::Exile,
                    component.candidates(eng, player),
                    component.demand(),
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::CraftMaterials(materials) => {
                let candidate_ids = ObjectPaymentComponent::ExileCraftMaterials {
                    materials: materials.clone(),
                    source: eng.payment_object_ref(source),
                }
                .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::BattlefieldOrGraveyard,
                    rv1::CostChoiceKind::Exile,
                    candidate_ids,
                    ObjectPaymentConstraint::ExactCount(materials.count),
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AbilityCost::Tap
            | AbilityCost::Untap
            | AbilityCost::PayLife { .. }
            | AbilityCost::PayXLife
            | AbilityCost::PayCommanderColorIdentityLife
            | AbilityCost::Mana(_)
            | AbilityCost::RemoveXStorageCountersFromSource
            | AbilityCost::Waterbend(_)
            | AbilityCost::Loyalty(_)
            | AbilityCost::LoyaltyX => {}
        }
    }
    structurally_payable &=
        payment_assignment_exists(&requirements, 0, &mut consumed, &mut HashMap::new());
    rv1::LegalCostChoices {
        non_mana_costs_payable: structurally_payable,
        choices,
        cast_cost_groups: vec![],
    }
}

fn legal_spell_cost_choices(
    eng: &GameEngine,
    player: PlayerId,
    source: ObjectId,
    card_id: &str,
    face: &CardFace,
    sneak_candidates: Option<&[ObjectId]>,
) -> rv1::LegalCostChoices {
    let Some(player_idx) = eng.state.player_idx(player) else {
        return rv1::LegalCostChoices::default();
    };
    let mut choices = vec![];
    let mut requirements = vec![];
    let costs = &face.additional_costs;
    let cast_cost_groups = &face.cast_cost_groups;
    for (cost_index, cost) in costs.iter().enumerate() {
        match cost {
            AdditionalCost::Blight { count } => {
                choices.push(eng.blight_cost_choice(player, cost_index, *count))
            }
            AdditionalCost::DiscardCard
            | AdditionalCost::DiscardMatchingCard { .. }
            | AdditionalCost::ExileHandCard { .. } => {
                let eligible = ObjectPaymentComponent::announced_hand_card(cost, source)
                    .expect("a hand-card cost")
                    .candidates(eng, player);
                let (requirement, mut choice) = discard_payment_choice(
                    cost_index,
                    &eng.state.players[player_idx].hand,
                    eligible,
                );
                if matches!(cost, AdditionalCost::ExileHandCard { .. }) {
                    choice.kind = rv1::CostChoiceKind::Exile as i32;
                }
                requirements.push(requirement);
                choices.push(choice);
            }
            AdditionalCost::SacrificePermanent { filter } => {
                let candidate_ids = ObjectPaymentComponent::announced_sacrifice(None, filter, 1)
                    .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Battlefield,
                    rv1::CostChoiceKind::Sacrifice,
                    candidate_ids,
                    ObjectPaymentConstraint::ExactCount(1),
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AdditionalCost::TapPermanents {
                constraint,
                filter,
                exclude_source,
            } => {
                let candidate_ids = ObjectPaymentComponent::announced_tap(
                    None,
                    filter,
                    *constraint,
                    (*exclude_source).then(|| eng.payment_object_ref(source)),
                    None,
                )
                .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Battlefield,
                    rv1::CostChoiceKind::Tap,
                    candidate_ids,
                    *constraint,
                );
                requirements.push(requirement);
                choices.push(choice);
            }
            AdditionalCost::ExileGraveyardCards {
                constraint,
                filter,
                exclude_source,
            } => {
                let candidate_ids = ObjectPaymentComponent::announced_graveyard_exile(
                    eng.payment_object_ref(source),
                    *constraint,
                    filter,
                    *exclude_source,
                )
                .candidates(eng, player);
                let (requirement, choice) = object_payment_choice(
                    eng,
                    cost_index,
                    rv1::CostChoiceZone::Graveyard,
                    rv1::CostChoiceKind::Exile,
                    candidate_ids,
                    *constraint,
                );
                requirements.push(requirement);
                choices.push(choice);
            }
        }
    }
    if let Some(candidates) = sneak_candidates {
        let (requirement, choice) = object_payment_choice(
            eng,
            costs.len(),
            rv1::CostChoiceZone::Battlefield,
            rv1::CostChoiceKind::ReturnUnblockedAttacker,
            candidates.to_vec(),
            ObjectPaymentConstraint::ExactCount(1),
        );
        requirements.push(requirement);
        choices.push(choice);
    }
    let mut non_mana_costs_payable =
        payment_assignment_exists(&requirements, 0, &mut HashSet::new(), &mut HashMap::new())
            && choices
                .iter()
                .all(|choice| !choice.candidate_ids.is_empty());
    let legal_cast_cost_groups = cast_cost_groups
        .iter()
        .enumerate()
        .map(|(group_index, group)| {
            let options = group
                .options
                .iter()
                .enumerate()
                .map(|(option_index, option)| {
                    let base = rv1::LegalCastCostOption {
                        option_index: option_index as u32,
                        label: option.fallback_label(),
                        presentation: Some(presentation_ref(
                            eng.registry,
                            card_id,
                            &face.face_id,
                            [
                                PresentationPathComponent::Spell,
                                PresentationPathComponent::CastCostGroup(group.group_id.clone()),
                                PresentationPathComponent::CastCostOption(
                                    option.option_id().clone(),
                                ),
                            ],
                            option.presentation(),
                            option.fallback_label(),
                        )),
                        generic_cost_reduction: GameEngine::cast_cost_option_generic_reduction(
                            &face.cost_modifiers,
                            &group.group_id,
                            option.option_id(),
                        ),
                        ..Default::default()
                    };
                    match option {
                        CastCostOptionDef::Mana { cost, .. } => rv1::LegalCastCostOption {
                            kind: rv1::CastCostOptionKind::Mana as i32,
                            additional_mana_cost: cost.to_string(),
                            maximum_repetitions: option.multikicker_maximum_repetitions(),
                            selectable: true,
                            ..base
                        },
                        CastCostOptionDef::Blight { .. } => {
                            let candidates = eng.blight_candidates(player);
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::Blight as i32,
                                selectable: !candidates.is_empty(),
                                valid_permanent_generations: candidates
                                    .iter()
                                    .map(|oid| {
                                        eng.state
                                            .zone_change_generation
                                            .get(oid)
                                            .copied()
                                            .unwrap_or(0)
                                    })
                                    .collect(),
                                valid_permanent_ids: candidates,
                                ..base
                            }
                        }
                        CastCostOptionDef::Behold { criterion, .. } => {
                            let hand_filter = criterion.hand_filter();
                            let permanent_filter = criterion.permanent_filter();
                            let valid_hand_indices = eng.state.players[player_idx]
                                .hand
                                .iter()
                                .copied()
                                .enumerate()
                                .filter(|(_, oid)| {
                                    *oid != source
                                        && super::card_predicates::zone_card_matches_filter(
                                            &eng.state,
                                            eng.registry,
                                            *oid,
                                            Some(&hand_filter),
                                        )
                                })
                                .map(|(slot, _)| slot as u32)
                                .collect::<Vec<_>>();
                            let valid_permanent_ids = eng
                                .state
                                .players
                                .iter()
                                .flat_map(|state| state.battlefield.iter().copied())
                                .filter(|oid| {
                                    eng.ability_cost_permanent_matches(
                                        player,
                                        None,
                                        *oid,
                                        &permanent_filter,
                                    )
                                })
                                .collect::<Vec<_>>();
                            let valid_permanent_generations = valid_permanent_ids
                                .iter()
                                .map(|oid| {
                                    eng.state
                                        .zone_change_generation
                                        .get(oid)
                                        .copied()
                                        .unwrap_or(0)
                                })
                                .collect::<Vec<_>>();
                            let selectable =
                                !valid_hand_indices.is_empty() || !valid_permanent_ids.is_empty();
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::Behold as i32,
                                additional_mana_cost: String::new(),
                                valid_hand_indices,
                                valid_permanent_ids,
                                valid_permanent_generations,
                                selectable,
                                ..base
                            }
                        }
                        CastCostOptionDef::ChooseObject {
                            permanent, card, ..
                        } => {
                            let permanents = eng
                                .state
                                .players
                                .iter()
                                .flat_map(|state| state.battlefield.iter().copied())
                                .filter(|oid| {
                                    eng.ability_cost_permanent_matches(
                                        player, None, *oid, permanent,
                                    )
                                })
                                .collect::<Vec<_>>();
                            let cards = eng.chosen_cost_card_candidates(player, source, card);
                            let from_hand = matches!(card, ChosenCostCard::RevealFromHand(_));
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::ChooseObject as i32,
                                selectable: !permanents.is_empty() || !cards.is_empty(),
                                valid_permanent_generations: permanents
                                    .iter()
                                    .map(|oid| eng.payment_object_ref(*oid).zone_change_generation)
                                    .collect(),
                                valid_permanent_ids: permanents,
                                valid_hand_indices: eng.state.players[player_idx]
                                    .hand
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, oid)| from_hand && cards.contains(oid))
                                    .map(|(slot, _)| slot as u32)
                                    .collect(),
                                valid_exile_objects: cards
                                    .iter()
                                    .filter(|_| !from_hand)
                                    .map(|oid| cost_object_candidate(eng, *oid, 0))
                                    .collect(),
                                ..base
                            }
                        }
                        CastCostOptionDef::ExileGraveyardCards { .. }
                        | CastCostOptionDef::CollectEvidence { .. } => {
                            let component = ObjectPaymentComponent::cast_graveyard_exile(
                                option,
                                eng.payment_object_ref(source),
                            )
                            .expect("a graveyard-exile option");
                            let constraint = component.demand().constraint;
                            let candidates = component.candidates(eng, player);
                            let value = |oid: &ObjectId| {
                                eng.object_payment_contribution(
                                    *oid,
                                    ObjectContributionKind::ManaValue,
                                    None,
                                )
                                .unwrap_or(0)
                            };
                            let (object_min, object_max, selectable) = match constraint {
                                ObjectPaymentConstraint::ExactCount(count) => {
                                    (count, count, candidates.len() >= count as usize)
                                }
                                ObjectPaymentConstraint::AggregateMinimum { minimum, .. } => (
                                    u32::from(minimum > 0),
                                    candidates.len() as u32,
                                    candidates.iter().map(value).sum::<i64>() >= i64::from(minimum),
                                ),
                            };
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::ExileGraveyardCards as i32,
                                selectable,
                                candidate_objects: candidates
                                    .iter()
                                    .map(|oid| cost_object_candidate(eng, *oid, value(oid)))
                                    .collect(),
                                object_min,
                                object_max,
                                aggregate_minimum: aggregate_constraint_proto(constraint),
                                ..base
                            }
                        }
                        CastCostOptionDef::ReturnPermanent { filter, .. }
                        | CastCostOptionDef::ExilePermanent { filter, .. } => {
                            let exile = matches!(option, CastCostOptionDef::ExilePermanent { .. });
                            let candidates = ObjectPaymentComponent::announced_move(
                                filter,
                                if exile { Zone::Exile } else { Zone::Hand },
                            )
                            .candidates(eng, player);
                            rv1::LegalCastCostOption {
                                kind: if exile {
                                    rv1::CastCostOptionKind::ExilePermanent
                                } else {
                                    rv1::CastCostOptionKind::ReturnPermanent
                                } as i32,
                                selectable: !candidates.is_empty(),
                                candidate_objects: candidates
                                    .iter()
                                    .map(|oid| cost_object_candidate(eng, *oid, 0))
                                    .collect(),
                                object_min: 1,
                                object_max: 1,
                                ..base
                            }
                        }
                        CastCostOptionDef::Waterbend { cost, .. } => rv1::LegalCastCostOption {
                            kind: rv1::CastCostOptionKind::Waterbend as i32,
                            additional_mana_cost: cost.to_string(),
                            maximum_x: option.announces_x().then_some(MAXIMUM_ANNOUNCED_X),
                            selectable: true,
                            ..base
                        },
                        CastCostOptionDef::PayXLife { .. } => rv1::LegalCastCostOption {
                            kind: rv1::CastCostOptionKind::PayLife as i32,
                            maximum_x: Some(
                                u32::try_from(eng.state.players[player_idx].life)
                                    .unwrap_or(0)
                                    .min(MAXIMUM_ANNOUNCED_X),
                            ),
                            selectable: true,
                            ..base
                        },
                        CastCostOptionDef::BlightX { .. } => {
                            let candidates = eng.blight_candidates(player);
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::Blight as i32,
                                maximum_x: Some(if candidates.is_empty() {
                                    0
                                } else {
                                    eng.greatest_controlled_toughness(player)
                                        .min(MAXIMUM_ANNOUNCED_X)
                                }),
                                selectable: true,
                                valid_permanent_generations: candidates
                                    .iter()
                                    .map(|oid| eng.payment_object_ref(*oid).zone_change_generation)
                                    .collect(),
                                valid_permanent_ids: candidates,
                                ..base
                            }
                        }
                        CastCostOptionDef::DiscardCard { .. } => {
                            let eligible = ObjectPaymentComponent::discard(Some(source))
                                .candidates(eng, player);
                            let valid_hand_indices = eng.state.players[player_idx]
                                .hand
                                .iter()
                                .enumerate()
                                .filter_map(|(slot, oid)| {
                                    eligible.contains(oid).then_some(slot as u32)
                                })
                                .collect::<Vec<_>>();
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::DiscardCard as i32,
                                selectable: !valid_hand_indices.is_empty(),
                                valid_hand_indices,
                                ..base
                            }
                        }
                        CastCostOptionDef::Gift { .. } => {
                            let valid_player_ids = eng
                                .gift_recipient_candidates(player)
                                .into_iter()
                                .map(|recipient| recipient as u32)
                                .collect::<Vec<_>>();
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::Gift as i32,
                                selectable: !valid_player_ids.is_empty(),
                                valid_player_ids,
                                ..base
                            }
                        }
                        CastCostOptionDef::PayLife { amount, .. } => rv1::LegalCastCostOption {
                            kind: rv1::CastCostOptionKind::PayLife as i32,
                            selectable: u32::try_from(eng.state.players[player_idx].life)
                                .is_ok_and(|life| life >= *amount),
                            ..base
                        },
                        CastCostOptionDef::TapPermanents {
                            constraint, filter, ..
                        } => {
                            let candidates = ObjectPaymentComponent::announced_tap(
                                None,
                                filter,
                                *constraint,
                                None,
                                None,
                            )
                            .candidates(eng, player);
                            let selectable = match constraint {
                                ObjectPaymentConstraint::ExactCount(count) => {
                                    candidates.len() >= *count as usize
                                }
                                ObjectPaymentConstraint::AggregateMinimum { minimum, .. } => {
                                    candidates
                                        .iter()
                                        .filter_map(|oid| {
                                            eng.object_payment_contribution(
                                                *oid,
                                                ObjectContributionKind::CurrentPower,
                                                None,
                                            )
                                        })
                                        .filter(|value| *value > 0)
                                        .sum::<i64>()
                                        >= i64::from(*minimum)
                                }
                            };
                            let (object_min, object_max) = constraint
                                .exact_count()
                                .map_or((1, candidates.len() as u32), |count| (count, count));
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::TapPermanents as i32,
                                selectable,
                                candidate_objects: candidates
                                    .iter()
                                    .map(|oid| {
                                        cost_object_candidate(
                                            eng,
                                            *oid,
                                            eng.object_payment_contribution(
                                                *oid,
                                                ObjectContributionKind::CurrentPower,
                                                None,
                                            )
                                            .unwrap_or(0),
                                        )
                                    })
                                    .collect(),
                                object_min,
                                object_max,
                                aggregate_minimum: aggregate_constraint_proto(*constraint),
                                ..base
                            }
                        }
                        CastCostOptionDef::SacrificePermanent { filter, .. }
                        | CastCostOptionDef::SacrificeAnyNumber { filter, .. } => {
                            let any_number =
                                matches!(option, CastCostOptionDef::SacrificeAnyNumber { .. });
                            let candidates =
                                ObjectPaymentComponent::announced_sacrifice(None, filter, 1)
                                    .candidates(eng, player);
                            rv1::LegalCastCostOption {
                                kind: rv1::CastCostOptionKind::SacrificePermanent as i32,
                                selectable: !candidates.is_empty(),
                                candidate_objects: candidates
                                    .iter()
                                    .map(|oid| cost_object_candidate(eng, *oid, 0))
                                    .collect(),
                                object_min: 1,
                                object_max: if any_number {
                                    candidates.len() as u32
                                } else {
                                    1
                                },
                                generic_cost_reduction_per_object:
                                    GameEngine::cast_cost_option_object_reduction(
                                        &face.cost_modifiers,
                                        &group.group_id,
                                        option.option_id(),
                                    ),
                                ..base
                            }
                        }
                    }
                })
                .collect::<Vec<_>>();
            if options.iter().filter(|option| option.selectable).count() < group.min as usize {
                non_mana_costs_payable = false;
            }
            rv1::LegalCastCostGroup {
                group_index: group_index as u32,
                prompt: group.fallback_prompt(),
                min: group.min,
                max: group.max,
                options,
                skip_label: String::new(),
                presentation: Some(presentation_ref(
                    eng.registry,
                    card_id,
                    &face.face_id,
                    [
                        PresentationPathComponent::Spell,
                        PresentationPathComponent::CastCostGroup(group.group_id.clone()),
                    ],
                    &group.presentation,
                    group.fallback_prompt(),
                )),
            }
        })
        .collect();
    let mut legal = rv1::LegalCostChoices {
        non_mana_costs_payable,
        choices,
        cast_cost_groups: legal_cast_cost_groups,
    };
    withhold_cast_costs_without_targets(eng, player, source, card_id, face, &mut legal);
    legal
}

/// The largest X a client offers for a cast; the complete payment is validated separately.
const MAXIMUM_ANNOUNCED_X: u32 = 99;

/// CR 601.2c: a cost that changes its spell's targets can't be chosen while too few of the targets
/// it asks for exist. Brave the Wilds can't be bargained by a player who controls no land, and Wear
/// Down's gift can't be promised while only one artifact or enchantment exists.
fn withhold_cast_costs_without_targets(
    eng: &GameEngine,
    player: PlayerId,
    oid: ObjectId,
    card_id: &str,
    face: &CardFace,
    costs: &mut rv1::LegalCostChoices,
) {
    let Some(targeting) = face.targeting.as_ref().filter(|targeting| {
        targeting
            .groups
            .iter()
            .any(|group| group.cast_cost_expansion.is_some())
    }) else {
        return;
    };
    let face_index = eng
        .registry
        .get(card_id)
        .and_then(|card| card.faces_iter().position(|f| f.face_id == face.face_id))
        .unwrap_or(0);
    let targets = compute_spell_targets_with_program(
        eng,
        player,
        &TargetSourceIdentity::spell_face(eng, oid, face_index, player),
        &face.spell_effect,
        Some(targeting),
        &face.cost_modifiers,
        face_program(eng, card_id, &face.face_id),
        Some(&|condition| condition.expected_selected),
    );
    for (authored, legal) in targeting.groups.iter().zip(targets.groups) {
        let Some(expansion) = &authored.cast_cost_expansion else {
            continue;
        };
        if super::targeting::legal_target_group_has_minimum(&legal) {
            continue;
        }
        let condition = &expansion.condition;
        let link = CastCostOptionRef {
            group_id: condition.group_id.clone(),
            option_id: condition.option_id.clone(),
        };
        if let Some((option, _)) = legal_cast_cost_link(face, costs, &link) {
            costs.cast_cost_groups[option.group_index as usize].options
                [option.option_index as usize]
                .selectable = false;
        }
    }
}

fn harmonize_cast_cost_group(
    eng: &GameEngine,
    player: PlayerId,
    group_index: usize,
) -> rv1::LegalCastCostGroup {
    let candidates = eng
        .state
        .players
        .iter()
        .flat_map(|state| state.battlefield.iter().copied())
        .filter_map(|oid| {
            let object = eng.state.objects.get(&oid)?;
            let characteristics = eng.characteristics(oid)?;
            (object.zone == Zone::Battlefield
                && !object.tapped
                && characteristics.controller == player
                && characteristics.is_creature())
            .then_some((
                oid,
                eng.state
                    .zone_change_generation
                    .get(&oid)
                    .copied()
                    .unwrap_or(0),
                characteristics.power.unwrap_or(0),
            ))
        })
        .collect::<Vec<_>>();
    rv1::LegalCastCostGroup {
        group_index: group_index as u32,
        prompt: "Harmonize: you may tap an untapped creature you control to reduce the generic cost by its power."
            .to_string(),
        min: 0,
        max: 1,
        options: vec![rv1::LegalCastCostOption {
            option_index: 0,
            label: "Tap a creature".to_string(),
            kind: rv1::CastCostOptionKind::TapPermanentForGenericReduction as i32,
            valid_permanent_ids: candidates.iter().map(|(oid, _, _)| *oid).collect(),
            valid_permanent_generations: candidates
                .iter()
                .map(|(_, generation, _)| *generation)
                .collect(),
            valid_permanent_generic_reductions: candidates
                .iter()
                .map(|(_, _, power)| *power)
                .collect(),
            selectable: !candidates.is_empty(),
            ..Default::default()
        }],
        skip_label: "Pay full Harmonize cost".to_string(),
        presentation: None,
    }
}

fn legal_mode_cast_cost_link(
    face: &CardFace,
    costs: &rv1::LegalCostChoices,
    mode: &tricerules_card_model::ModeDef,
) -> Option<(rv1::LinkedCastCostOption, bool)> {
    legal_cast_cost_link(face, costs, mode.linked_cast_cost.as_ref()?)
}

fn legal_cast_cost_link(
    face: &CardFace,
    costs: &rv1::LegalCostChoices,
    link: &CastCostOptionRef,
) -> Option<(rv1::LinkedCastCostOption, bool)> {
    let group_index = face
        .cast_cost_groups
        .iter()
        .position(|group| group.group_id == link.group_id)?;
    let option_index = face.cast_cost_groups[group_index]
        .options
        .iter()
        .position(|option| option.option_id() == &link.option_id)?;
    let selectable = costs
        .cast_cost_groups
        .iter()
        .find(|group| group.group_index == group_index as u32)?
        .options
        .iter()
        .find(|option| option.option_index == option_index as u32)?
        .selectable;
    Some((
        rv1::LinkedCastCostOption {
            group_index: group_index as u32,
            option_index: option_index as u32,
        },
        selectable,
    ))
}

fn legal_all_modes_cast_cost(
    face: &CardFace,
    costs: &rv1::LegalCostChoices,
    modal: &ModalDef,
    max_modes: u32,
) -> (u32, Option<rv1::LinkedCastCostOption>) {
    let Some(link) = &modal.all_modes_cast_cost else {
        return (max_modes, None);
    };
    match legal_cast_cost_link(face, costs, link) {
        Some((link, true)) => (max_modes, Some(link)),
        _ => (
            max_modes.min(modal.modes.len().saturating_sub(1) as u32),
            None,
        ),
    }
}

/// Everything a modal face offers as it would be cast now, or `None` when no legal choice of
/// modes exists.
#[allow(clippy::too_many_arguments)]
fn legal_modal_offer(
    eng: &GameEngine,
    player: PlayerId,
    object_id: ObjectId,
    face_index: usize,
    card_id: &str,
    face: &CardFace,
    modal: &ModalDef,
    costs: &rv1::LegalCostChoices,
) -> Option<ModalOffer> {
    let source = TargetSourceIdentity::spell_face(eng, object_id, face_index, player);
    let mut allowance = eng.mode_allowance(modal, player, &source, Some(object_id));
    let (max, all_modes_cast_cost) = legal_all_modes_cast_cost(face, costs, modal, allowance.max);
    allowance.max = max;
    let modes = legal_spell_modes(eng, player, &source, card_id, face, modal, costs);
    allowance.can_be_met_by(&modes).then_some(ModalOffer {
        allowance,
        all_modes_cast_cost,
        modes,
    })
}

fn legal_spell_modes(
    eng: &GameEngine,
    player: PlayerId,
    target_source: &TargetSourceIdentity,
    card_id: &str,
    face: &CardFace,
    modal: &ModalDef,
    costs: &rv1::LegalCostChoices,
) -> Vec<rv1::LegalSpellMode> {
    modal
        .modes
        .iter()
        .enumerate()
        .map(|(mode_index, mode)| {
            let program = face_mode_program(eng, card_id, &face.face_id, &mode.mode_id);
            let needs_target =
                target_schema_with_program(&mode.effects, mode.targeting.as_ref(), program)
                    .has_targets();
            let targets = legal_spell_targets(
                eng,
                player,
                target_source,
                face,
                costs,
                &mode.effects,
                mode.targeting.as_ref(),
                program,
            );
            let linked_cost = legal_mode_cast_cost_link(face, costs, mode);
            rv1::LegalSpellMode {
                mode_index: mode_index as u32,
                label: mode_fallback(&face.name, &mode.mode_id),
                selectable: (!needs_target || spell_target_groups_are_selectable(&targets))
                    && linked_cost
                        .as_ref()
                        .is_none_or(|(_, selectable)| *selectable),
                needs_target,
                targets: Some(targets),
                presentation: Some(presentation_ref(
                    eng.registry,
                    card_id,
                    &face.face_id,
                    [
                        PresentationPathComponent::Spell,
                        PresentationPathComponent::Mode(mode.mode_id.clone()),
                    ],
                    &mode.presentation,
                    mode_fallback(&face.name, &mode.mode_id),
                )),
                linked_cast_cost: linked_cost.map(|(link, _)| link),
                budget_cost: mode.budget_cost,
            }
        })
        .collect()
}

/// The targets one face or mode offers. A group whose shape depends on a cast-cost option
/// publishes the candidates of both shapes, the range without the option in `min`/`max`, the range
/// with it in `required_cast_cost`, and which candidates only one of the shapes accepts.
#[allow(clippy::too_many_arguments)]
fn legal_spell_targets(
    eng: &GameEngine,
    player: PlayerId,
    source: &TargetSourceIdentity,
    face: &CardFace,
    costs: &rv1::LegalCostChoices,
    effects: &[SpellEffectKind],
    targeting: Option<&TargetingDef>,
    program: Option<&tricerules_card_model::primitives::CompiledProgram>,
) -> rv1::SpellTargets {
    let shape = |chosen: bool| {
        compute_spell_targets_with_program(
            eng,
            player,
            source,
            effects,
            targeting,
            &face.cost_modifiers,
            program,
            Some(&|condition| chosen == condition.expected_selected),
        )
    };
    let mut targets = shape(false);
    let expansions = targeting
        .into_iter()
        .flat_map(|targeting| targeting.groups.iter().enumerate())
        .filter_map(|(index, group)| Some((index, group.cast_cost_expansion.as_ref()?)))
        .collect::<Vec<_>>();
    if expansions.is_empty() {
        return targets;
    }
    let paid = shape(true);
    for (index, expansion) in expansions {
        let link = CastCostOptionRef {
            group_id: expansion.condition.group_id.clone(),
            option_id: expansion.condition.option_id.clone(),
        };
        let Some((option, selectable)) = legal_cast_cost_link(face, costs, &link) else {
            continue;
        };
        let (group, paid) = (&mut targets.groups[index], &paid.groups[index]);
        if (group.min, group.max) != (paid.min, paid.max) {
            group.required_cast_cost = Some(rv1::RequiredTargetGroupCost {
                option: Some(option),
                min: paid.min,
                max: paid.max,
            });
        }
        if !selectable {
            continue;
        }
        if group.max == 0 {
            // Without the option the group takes no targets, so no candidate needs a separate mark.
            *group = rv1::LegalTargetGroup {
                min: group.min,
                max: group.max,
                required_cast_cost: group.required_cast_cost,
                ..paid.clone()
            };
            continue;
        }
        let (unpaid_refs, paid_refs) = (candidate_refs(group), candidate_refs(paid));
        let only_in = |refs: &[rv1::TargetCandidateRef], other: &[rv1::TargetCandidateRef]| {
            refs.iter()
                .filter(|candidate| !other.contains(candidate))
                .copied()
                .collect::<Vec<_>>()
        };
        let affected_targets = only_in(&paid_refs, &unpaid_refs);
        let excluded_targets = only_in(&unpaid_refs, &paid_refs);
        for (ids, paid_ids) in [
            (&mut group.valid_permanent_ids, &paid.valid_permanent_ids),
            (&mut group.valid_stack_ids, &paid.valid_stack_ids),
            (&mut group.valid_graveyard_ids, &paid.valid_graveyard_ids),
            (&mut group.valid_exile_ids, &paid.valid_exile_ids),
            (&mut group.valid_player_ids, &paid.valid_player_ids),
        ] {
            let added = paid_ids
                .iter()
                .copied()
                .filter(|id| !ids.contains(id))
                .collect::<Vec<_>>();
            ids.extend(added);
        }
        if !affected_targets.is_empty() || !excluded_targets.is_empty() {
            targets
                .cast_cost_requirements
                .push(rv1::TargetCastCostRequirement {
                    group_index: index as u32,
                    required_cost: Some(option),
                    affected_targets,
                    excluded_targets,
                });
        }
    }
    targets.targeting_cost_applications =
        eng.targeting_cost_applications(player, TargetingCostAction::Spells, &targets.groups);
    targets.targeted_cost_reduction_applications = eng.targeted_cost_reduction_applications(
        player,
        source,
        &face.cost_modifiers,
        &targets.groups,
    );
    targets
}

fn candidate_refs(group: &rv1::LegalTargetGroup) -> Vec<rv1::TargetCandidateRef> {
    [
        (rv1::TargetRefKind::Permanent, &group.valid_permanent_ids),
        (rv1::TargetRefKind::Stack, &group.valid_stack_ids),
        (rv1::TargetRefKind::Graveyard, &group.valid_graveyard_ids),
        (rv1::TargetRefKind::Exile, &group.valid_exile_ids),
        (rv1::TargetRefKind::Player, &group.valid_player_ids),
    ]
    .into_iter()
    .flat_map(|(kind, ids)| {
        ids.iter().map(move |&object_id| rv1::TargetCandidateRef {
            kind: kind as i32,
            object_id,
        })
    })
    .collect()
}

/// Whether `face` may be cast now. When it can only be cast because a cost lets it be cast as though
/// it had flash (CR 601.3c), `costs` is changed to offer that cost as required, so a player isn't
/// offered an announcement that [`GameEngine::prepare_spell_cast`] rejects.
fn face_cast_timing_available(
    eng: &GameEngine,
    pid: PlayerId,
    oid: ObjectId,
    face: &CardFace,
    costs: &mut rv1::LegalCostChoices,
    instant_ok: bool,
    sorcery_ok: bool,
) -> bool {
    // Sorcery timing is always within instant timing.
    sorcery_ok
        || (instant_ok
            && (eng.castable_at_instant_speed(pid, oid, face)
                || require_instant_speed_cast_cost(face, costs)))
}

/// Makes the face's [`CardFace::instant_speed_cast_cost`] option required. False if the face has
/// none or it can't be chosen now. The registry admits only conditions that select an option.
fn require_instant_speed_cast_cost(face: &CardFace, costs: &mut rv1::LegalCostChoices) -> bool {
    let Some(condition) = &face.instant_speed_cast_cost else {
        return false;
    };
    let link = CastCostOptionRef {
        group_id: condition.group_id.clone(),
        option_id: condition.option_id.clone(),
    };
    let Some((required, true)) = legal_cast_cost_link(face, costs, &link) else {
        return false;
    };
    for group in &mut costs.cast_cost_groups {
        if group.group_index != required.group_index {
            continue;
        }
        group.min = group.min.max(1);
        if group.max == 1 {
            for option in &mut group.options {
                option.selectable &= option.option_index == required.option_index;
            }
        }
    }
    true
}

/// The typed part of a spell's cost reduction, as mana symbols; empty when there is none.
fn typed_reduction_text(reduction: FixedMana) -> String {
    let mut text = String::new();
    for (symbol, count) in ["{W}", "{U}", "{B}", "{R}", "{G}", "{C}"]
        .into_iter()
        .zip(reduction.typed)
    {
        text.push_str(&symbol.repeat(count as usize));
    }
    text
}

/// The parts of a face-down cast offer that don't depend on the zone the card is in.
struct DisguiseCast {
    cost: String,
    cost_choices: rv1::LegalCostChoices,
    eligible_restricted_mana_group_ids: Vec<u32>,
    cost_reduction: FixedMana,
}

impl DisguiseCast {
    fn zone_action(
        self,
        source_zone: rv1::CastSourceZone,
        object_id: ObjectId,
        zone_change_generation: u64,
        face_index: usize,
        face: &CardFace,
        casting_permission_id: Option<u64>,
    ) -> rv1::LegalZoneCastAction {
        rv1::LegalZoneCastAction {
            source_zone: source_zone as i32,
            object_id,
            zone_change_generation,
            card_name: face.name.clone(),
            face_index: face_index as u32,
            cost: self.cost,
            cost_choices: Some(self.cost_choices),
            eligible_restricted_mana_group_ids: self.eligible_restricted_mana_group_ids,
            generic_cost_reduction: self.cost_reduction.generic,
            typed_cost_reduction: typed_reduction_text(self.cost_reduction),
            cast_method: rv1::CastMethod::Disguise as i32,
            casting_permission_id,
            ..Default::default()
        }
    }
}

/// CR 702.168a-b: cast this card face down for {3}. Every cast rule reads the face-down
/// 2/2 creature face, so a disguise land (Branch of Vitu-Ghazi) is offered here too and the
/// printed face's timing, targets and additional costs never apply.
fn disguise_cast(
    eng: &GameEngine,
    pid: PlayerId,
    player_index: usize,
    oid: ObjectId,
    face_index: usize,
    face: &CardFace,
    (instant_ok, sorcery_ok): (bool, bool),
) -> Option<DisguiseCast> {
    if face_index != 0 || face.disguise_cost.is_none() {
        return None;
    }
    let face_down = super::face_down::face_down_spell_face();
    if !eng.spell_cast_permitted(pid, face_down)
        || !eng.legendary_spell_cast_allowed(pid, face_down)
    {
        return None;
    }
    let card_id = &eng.state.objects[&oid].card_id;
    let mut cost_choices = legal_spell_cost_choices(eng, pid, oid, card_id, face_down, None);
    if !cost_choices.non_mana_costs_payable
        || !face_cast_timing_available(
            eng,
            pid,
            oid,
            face_down,
            &mut cost_choices,
            instant_ok,
            sorcery_ok,
        )
    {
        return None;
    }
    Some(DisguiseCast {
        cost: "{3}".to_string(),
        cost_choices,
        eligible_restricted_mana_group_ids: eng.eligible_restricted_mana_for_spell(
            player_index,
            oid,
            face_down,
        ),
        cost_reduction: eng.spell_cost_reduction(pid, oid, face_down, &[]),
    })
}

#[allow(clippy::too_many_arguments)]
fn disguise_hand_action(
    eng: &GameEngine,
    pid: PlayerId,
    player_index: usize,
    hand_index: usize,
    oid: ObjectId,
    face_index: usize,
    face: &CardFace,
    timing: (bool, bool),
) -> Option<rv1::LegalHandAction> {
    let cast = disguise_cast(eng, pid, player_index, oid, face_index, face, timing)?;
    let mut action = hand_action(
        rv1::HandActionKind::HandActionCastSpell,
        hand_index,
        &face.name,
        face_index,
        false,
    );
    action.cast_method = rv1::CastMethod::Disguise as i32;
    action.cost = cast.cost;
    action.eligible_restricted_mana_group_ids = cast.eligible_restricted_mana_group_ids;
    action.generic_cost_reduction = cast.cost_reduction.generic;
    action.typed_cost_reduction = typed_reduction_text(cast.cost_reduction);
    action.cost_choices = Some(cast.cost_choices);
    Some(action)
}

fn hand_action(
    kind: rv1::HandActionKind,
    hand_index: usize,
    card_name: &str,
    face_index: usize,
    needs_target: bool,
) -> rv1::LegalHandAction {
    rv1::LegalHandAction {
        alternative_costs: Vec::new(),
        base_cost_unpayable: false,
        kind: kind as i32,
        hand_index: hand_index as u32,
        card_name: card_name.to_string(),
        face_index: face_index as u32,
        needs_target,
        min_modes: 0,
        max_modes: 0,
        mode_budget: None,
        modes_repeatable: false,
        modes: vec![],
        cost: String::new(),
        cost_choices: None,
        eligible_restricted_mana_group_ids: vec![],
        generic_cost_reduction: 0,
        typed_cost_reduction: String::new(),
        has_convoke: false,
        cast_method: rv1::CastMethod::Normal as i32,
        all_modes_cast_cost: None,
        prototyped: false,
    }
}

fn hand_prototype_variant(
    eng: &GameEngine,
    pid: PlayerId,
    player_index: usize,
    oid: ObjectId,
    face: &CardFace,
    action: &rv1::LegalHandAction,
) -> Option<rv1::LegalHandAction> {
    let prototype_face = face.prototyped_face()?;
    if !eng.spell_cast_permitted(pid, &prototype_face) {
        return None;
    }
    let mut prototype = action.clone();
    prototype.prototyped = true;
    if prototype.cast_method == rv1::CastMethod::Normal as i32 {
        prototype.cost = prototype_face.mana_cost.to_string();
    }
    prototype.eligible_restricted_mana_group_ids =
        eng.eligible_restricted_mana_for_spell(player_index, oid, &prototype_face);
    let reduction =
        eng.spell_cost_reduction(pid, oid, &prototype_face, &prototype_face.cost_modifiers);
    prototype.generic_cost_reduction = reduction.generic;
    prototype.typed_cost_reduction = typed_reduction_text(reduction);
    Some(prototype)
}

fn zone_prototype_variant(
    eng: &GameEngine,
    pid: PlayerId,
    player_index: usize,
    oid: ObjectId,
    face: &CardFace,
    action: &rv1::LegalZoneCastAction,
    maximum_mana_value: Option<u32>,
) -> Option<rv1::LegalZoneCastAction> {
    let prototype_face = face.prototyped_face()?;
    if !eng.spell_cast_permitted(pid, &prototype_face) {
        return None;
    }
    if maximum_mana_value.is_some_and(|maximum| prototype_face.mana_cost.mana_value() > maximum) {
        return None;
    }
    let mut prototype = action.clone();
    prototype.prototyped = true;
    if prototype.cast_method == rv1::CastMethod::Normal as i32 {
        prototype.cost = if prototype.source_zone == rv1::CastSourceZone::Command as i32 {
            eng.commander_cost(pid, oid, prototype_face.mana_cost.clone())
                .to_string()
        } else {
            prototype_face.mana_cost.to_string()
        };
    }
    prototype.eligible_restricted_mana_group_ids =
        eng.eligible_restricted_mana_for_spell(player_index, oid, &prototype_face);
    let reduction =
        eng.spell_cost_reduction(pid, oid, &prototype_face, &prototype_face.cost_modifiers);
    prototype.generic_cost_reduction = reduction.generic;
    prototype.typed_cost_reduction = typed_reduction_text(reduction);
    Some(prototype)
}

fn spell_target_groups_are_selectable(targets: &rv1::SpellTargets) -> bool {
    !targets.groups.is_empty()
        && targets.groups.iter().all(|group| {
            group.min == 0
                || !group.valid_permanent_ids.is_empty()
                || !group.valid_stack_ids.is_empty()
                || !group.valid_graveyard_ids.is_empty()
                || !group.valid_exile_ids.is_empty()
                || !group.valid_player_ids.is_empty()
        })
}

/// Number of distinct faces the engine is currently publishing for this exact physical source.
/// Alternative methods such as Warp may publish several actions for one face, but stack display
/// names the chosen face only when the card actually offered more than one face.
pub(super) fn cast_face_count_for_source(
    eng: &GameEngine,
    pid: PlayerId,
    source: &rv1::cast_source::Location,
) -> usize {
    let _memo = eng.read_memo_scope();
    match source {
        rv1::cast_source::Location::HandIndex(hand_index) => {
            legal_hand_actions_for_slots(eng, pid, Some(*hand_index as usize))
                .iter()
                .filter(|action| {
                    action.hand_index == *hand_index
                        && action.kind == rv1::HandActionKind::HandActionCastSpell as i32
                })
                .map(|action| action.face_index)
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        }
        rv1::cast_source::Location::GraveyardObjectId(object_id)
        | rv1::cast_source::Location::ExileObjectId(object_id)
        | rv1::cast_source::Location::CommandZoneObjectId(object_id)
        | rv1::cast_source::Location::LibraryObjectId(object_id) => {
            legal_zone_cast_actions_for(eng, pid, Some(*object_id))
                .iter()
                .filter(|action| action.object_id == *object_id)
                .map(|action| action.face_index)
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        }
    }
}

fn legal_hand_actions(eng: &GameEngine, pid: PlayerId) -> Vec<rv1::LegalHandAction> {
    legal_hand_actions_for_slots(eng, pid, None)
}

/// Hand offers for every slot, or for `only_slot` alone. Each slot's offers depend only on the
/// shared game state, so restricting the enumeration yields exactly that slot's subset of the
/// full list without evaluating the costs, modes and targets of every other hand card.
fn legal_hand_actions_for_slots(
    eng: &GameEngine,
    pid: PlayerId,
    only_slot: Option<usize>,
) -> Vec<rv1::LegalHandAction> {
    let in_scope = |hand_index: usize| only_slot.is_none_or(|slot| slot == hand_index);
    let resolution_cast = eng.resolution_cast_offer_for(pid);
    if let Some(opening) = &eng.state.opening {
        let Some((bottoming_player, _)) = opening.bottom else {
            return Vec::new();
        };
        if pid != bottoming_player {
            return Vec::new();
        }
        let Some(player_index) = eng.state.player_idx(pid) else {
            return Vec::new();
        };
        return eng.state.players[player_index]
            .hand
            .iter()
            .enumerate()
            .filter(|(hand_index, _)| in_scope(*hand_index))
            .map(|(hand_index, &oid)| {
                let name = object_display_name(&eng.state, eng.registry, oid);
                hand_action(
                    rv1::HandActionKind::HandActionOpeningBottom,
                    hand_index,
                    &name,
                    0,
                    false,
                )
            })
            .collect();
    }
    if eng.state.blocking_choice().is_some() && !resolution_cast {
        return Vec::new();
    }
    if eng.state.priority_player_id() != pid && !resolution_cast {
        return Vec::new();
    }

    let Some(player_index) = eng.state.player_idx(pid) else {
        return Vec::new();
    };
    if eng.state.turn_step == TurnStep::Cleanup
        && !eng.state.cleanup_priority_active
        && !resolution_cast
    {
        if eng.state.cleanup_discard_player == Some(pid)
            && eng.state.players[player_index].hand.len() > eng.maximum_hand_size(pid)
        {
            return eng.state.players[player_index]
                .hand
                .iter()
                .enumerate()
                .filter(|(hand_index, _)| in_scope(*hand_index))
                .map(|(hand_index, &oid)| {
                    let name = object_display_name(&eng.state, eng.registry, oid);
                    hand_action(
                        rv1::HandActionKind::HandActionCleanupDiscard,
                        hand_index,
                        &name,
                        0,
                        false,
                    )
                })
                .collect();
        }
        return Vec::new();
    }

    let instant_ok = resolution_cast || instant_timing_step_allowed(&eng.state);
    let sorcery_ok = resolution_cast || sorcery_speed_available(&eng.state, pid);
    let combat_decl_lock = priority_locked_for_combat_declaration(&eng.state);
    let mut actions = Vec::new();
    for (hand_index, &oid) in eng.state.players[player_index].hand.iter().enumerate() {
        if !in_scope(hand_index) {
            continue;
        }
        let Some(card_id) = eng.state.objects.get(&oid).map(|object| &object.card_id) else {
            continue;
        };
        let Some(definition) = eng.registry.get(card_id) else {
            continue;
        };
        for (face_index, face) in definition.faces_iter().enumerate() {
            if !definition.face_available_from_hand(face_index) {
                continue;
            }
            if resolution_cast && !eng.resolution_cast_face_allowed(pid, oid, face_index, false) {
                continue;
            }
            if !resolution_cast && !combat_decl_lock {
                actions.extend(disguise_hand_action(
                    eng,
                    pid,
                    player_index,
                    hand_index,
                    oid,
                    face_index,
                    face,
                    (instant_ok, sorcery_ok),
                ));
            }
            if face.is_land {
                if sorcery_ok && eng.land_play_available(pid) {
                    actions.push(hand_action(
                        rv1::HandActionKind::HandActionPlayLand,
                        hand_index,
                        &face.name,
                        face_index,
                        false,
                    ));
                }
                continue;
            }
            if combat_decl_lock {
                continue;
            }
            let face_cast_permitted = eng.spell_cast_permitted(pid, face);
            let prototype_cast_permitted = face
                .prototyped_face()
                .is_some_and(|prototype_face| eng.spell_cast_permitted(pid, &prototype_face));
            if !face_cast_permitted && !prototype_cast_permitted {
                continue;
            }
            let mut cost_choices = legal_spell_cost_choices(eng, pid, oid, card_id, face, None);
            let cast_ok = eng.legendary_spell_cast_allowed(pid, face)
                && face_cast_timing_available(
                    eng,
                    pid,
                    oid,
                    face,
                    &mut cost_choices,
                    instant_ok,
                    sorcery_ok,
                );
            let sneak_candidates = eng.sneak_return_candidates(pid);
            let sneak_cost_choices = face.sneak_cost.as_ref().map(|_| {
                legal_spell_cost_choices(eng, pid, oid, card_id, face, Some(&sneak_candidates))
            });
            let sneak_ok = sneak_cost_choices
                .as_ref()
                .is_some_and(|choices| choices.non_mana_costs_payable)
                && eng.legendary_spell_cast_allowed(pid, face);
            if cast_ok || sneak_ok {
                let mut action = hand_action(
                    rv1::HandActionKind::HandActionCastSpell,
                    hand_index,
                    &face.name,
                    face_index,
                    target_schema_with_program(
                        &face.spell_effect,
                        face.targeting.as_ref(),
                        face_program(eng, card_id, &face.face_id),
                    )
                    .has_targets(),
                );
                action.eligible_restricted_mana_group_ids =
                    eng.eligible_restricted_mana_for_spell(player_index, oid, face);
                action.cost = face.mana_cost.to_string();
                action.has_convoke = face.keywords.contains(&Keyword::Convoke);
                let reduction = eng.spell_cost_reduction(pid, oid, face, &face.cost_modifiers);
                action.generic_cost_reduction = reduction.generic;
                action.typed_cost_reduction = typed_reduction_text(reduction);
                if !cost_choices.non_mana_costs_payable {
                    continue;
                }
                let mode_cost_choices = cost_choices.clone();
                action.cost_choices = Some(cost_choices);
                if let Some(modal) = &face.modal_spell {
                    let Some(offer) = legal_modal_offer(
                        eng,
                        pid,
                        oid,
                        face_index,
                        card_id,
                        face,
                        modal,
                        &mode_cost_choices,
                    ) else {
                        continue;
                    };
                    action.all_modes_cast_cost = offer.all_modes_cast_cost;
                    action.min_modes = offer.allowance.min;
                    action.max_modes = offer.allowance.max;
                    action.mode_budget = offer.allowance.budget;
                    action.modes_repeatable = offer.allowance.repeatable;
                    action.modes = offer.modes;
                }
                let warp = face.warp_cost.as_ref().map(|cost| {
                    let mut warp = action.clone();
                    warp.cast_method = rv1::CastMethod::Warp as i32;
                    warp.cost = cost.to_string();
                    warp
                });
                let sneak = face.sneak_cost.as_ref().and_then(|cost| {
                    let choices =
                        sneak_cost_choices.filter(|choices| choices.non_mana_costs_payable)?;
                    let mut sneak = action.clone();
                    sneak.cast_method = rv1::CastMethod::Sneak as i32;
                    sneak.cost = cost.to_string();
                    sneak.cost_choices = Some(choices);
                    Some(sneak)
                });
                let mut cast_actions = Vec::new();
                if cast_ok {
                    if face_cast_permitted
                        && (resolution_cast || eng.hand_without_mana_cost_permitted(pid))
                    {
                        let mut without_mana_cost = action.clone();
                        without_mana_cost.cast_method = rv1::CastMethod::WithoutManaCost as i32;
                        without_mana_cost.cost = ManaCost::default().to_string();
                        // This alternative cost cannot combine with Prototype or another
                        // alternative method. Reuse the normal face's targets/additional costs.
                        actions.push(without_mana_cost);
                    }
                    if resolution_cast {
                        continue;
                    }
                    if let Some((mana, choices)) =
                        printed_alternative_offer(eng, pid, oid, card_id, face)
                            .filter(|_| face_cast_permitted)
                    {
                        actions.push(rv1::LegalHandAction {
                            cast_method: rv1::CastMethod::AlternativeCost as i32,
                            cost: mana.to_string(),
                            cost_choices: Some(choices),
                            ..action.clone()
                        });
                    }
                    cast_actions.push(action);
                    cast_actions.extend(warp);
                }
                cast_actions.extend(sneak);
                for cast_action in cast_actions {
                    if face_cast_permitted {
                        actions.push(cast_action.clone());
                    }
                    if let Some(prototype) =
                        hand_prototype_variant(eng, pid, player_index, oid, face, &cast_action)
                    {
                        actions.push(prototype);
                    }
                }
            }
        }
    }
    for action in &mut actions {
        if action.kind != rv1::HandActionKind::HandActionCastSpell as i32
            || action.cast_method != rv1::CastMethod::Normal as i32
        {
            continue;
        }
        let oid = eng.state.players[player_index].hand[action.hand_index as usize];
        if let Some(face) = alternative_cost_face(eng, oid, action.face_index, action.prototyped) {
            action.alternative_costs = eng.alternative_cost_options(pid, oid, &face);
            action.base_cost_unpayable = face.mana_cost.is_empty();
        }
    }
    actions.retain(|action| !action.base_cost_unpayable || !action.alternative_costs.is_empty());
    actions
}

/// The mana and nonmana costs of casting `face` for its own printed alternative cost (CR 118.9), if
/// `pid` may pay them now.
fn printed_alternative_offer(
    eng: &GameEngine,
    pid: PlayerId,
    oid: ObjectId,
    card_id: &str,
    face: &CardFace,
) -> Option<(ManaCost, rv1::LegalCostChoices)> {
    let mana = eng
        .printed_alternative_cost(pid, oid, face)?
        .mana_cost
        .clone();
    let priced = CardFace {
        additional_costs: super::alternative_costs::announced_costs(
            face,
            SpellCastMethod::Normal,
            true,
        ),
        ..face.clone()
    };
    let choices = legal_spell_cost_choices(eng, pid, oid, card_id, &priced, None);
    choices.non_mana_costs_payable.then_some((mana, choices))
}

fn alternative_cost_face(
    eng: &GameEngine,
    oid: ObjectId,
    face_index: u32,
    prototyped: bool,
) -> Option<CardFace> {
    let object = eng.state.objects.get(&oid)?;
    let definition = eng.registry.get(&object.card_id)?;
    let face = definition.face(face_index as usize)?;
    if prototyped {
        face.prototyped_face()
    } else {
        Some((*face).clone())
    }
}

pub(super) fn legal_zone_cast_actions(
    eng: &GameEngine,
    pid: PlayerId,
) -> Vec<rv1::LegalZoneCastAction> {
    legal_zone_cast_actions_for(eng, pid, None)
}

/// Zone cast offers for every card, or at least every offer of `only_object`. Preparing one cast
/// asks about its own card, so skipping the other graveyard and exile cards keeps a static that
/// gives a whole graveyard flashback from costing the square of that graveyard. Every offer
/// depends only on the shared game state, so the named card's offers are the same either way.
fn legal_zone_cast_actions_for(
    eng: &GameEngine,
    pid: PlayerId,
    only_object: Option<ObjectId>,
) -> Vec<rv1::LegalZoneCastAction> {
    let in_scope = |oid: ObjectId| only_object.is_none_or(|only| only == oid);
    if eng.resolution_cast_offer_for(pid) {
        return legal_resolution_zone_cast_actions(eng, pid);
    }
    let special_permission = eng.special_cast_permission(pid);
    let special = special_permission.is_some();
    if !special
        && (eng.state.opening.is_some()
            || eng.state.blocking_choice().is_some()
            || super::priority::cleanup_withholds_priority(&eng.state)
            || eng.state.priority_player_id() != pid
            || priority_locked_for_combat_declaration(&eng.state))
    {
        return Vec::new();
    }
    let Some(player_index) = eng.state.player_idx(pid) else {
        return Vec::new();
    };
    let instant_ok = special || instant_timing_step_allowed(&eng.state);
    let sorcery_ok = special || sorcery_speed_available(&eng.state, pid);
    let mut actions = Vec::new();
    let graveyard_cast_filters = eng.graveyard_cast_filters(pid);
    for &oid in eng.state.players[player_index]
        .graveyard
        .iter()
        .filter(|&&oid| !special && in_scope(oid))
    {
        let Some(card_id) = eng.state.objects.get(&oid).map(|object| &object.card_id) else {
            continue;
        };
        let Some(definition) = eng.registry.get(card_id) else {
            continue;
        };
        if !graveyard_cast_filters.is_empty() || eng.may_cast_self_from_graveyard(oid) {
            for (form, action) in
                ordinary_zone_casts(eng, pid, player_index, oid, definition, Zone::Graveyard)
            {
                if let Some(min_x_value) =
                    eng.graveyard_cast_min_x(pid, oid, &form, None, &graveyard_cast_filters)
                {
                    actions.push(rv1::LegalZoneCastAction {
                        min_x_value,
                        ..action
                    });
                }
            }
        }
        for (face_index, face) in definition.faces_iter().enumerate() {
            if face.is_land {
                continue;
            }
            let face_cast_permitted = eng.spell_cast_permitted(pid, face);
            let prototype_cast_permitted = face
                .prototyped_face()
                .is_some_and(|prototype_face| eng.spell_cast_permitted(pid, &prototype_face));
            if !face_cast_permitted && !prototype_cast_permitted {
                continue;
            }
            let cost_reduction = eng.spell_cost_reduction(pid, oid, face, &face.cost_modifiers);
            for offer in eng.graveyard_cast_offers(oid, definition, face_index) {
                let cast_method = match offer.method {
                    SpellCastMethod::Flashback => rv1::CastMethod::Flashback,
                    SpellCastMethod::Harmonize => rv1::CastMethod::Harmonize,
                    SpellCastMethod::Mayhem => rv1::CastMethod::Mayhem,
                    SpellCastMethod::Retrace => rv1::CastMethod::Retrace,
                    _ => unreachable!("a graveyard offer is a graveyard keyword"),
                };
                let priced = CardFace {
                    additional_costs: super::alternative_costs::announced_costs(
                        face,
                        offer.method,
                        false,
                    ),
                    ..(*face).clone()
                };
                let mut cost_choices =
                    legal_spell_cost_choices(eng, pid, oid, card_id, &priced, None);
                if cast_method == rv1::CastMethod::Harmonize {
                    cost_choices
                        .cast_cost_groups
                        .push(harmonize_cast_cost_group(
                            eng,
                            pid,
                            face.cast_cost_groups.len(),
                        ));
                }
                let cast_ok = eng.legendary_spell_cast_allowed(pid, face)
                    && face_cast_timing_available(
                        eng,
                        pid,
                        oid,
                        face,
                        &mut cost_choices,
                        instant_ok,
                        sorcery_ok,
                    );
                if !cast_ok {
                    continue;
                }
                let mut action = rv1::LegalZoneCastAction {
                    alternative_costs: Vec::new(),
                    base_cost_unpayable: false,
                    source_zone: rv1::CastSourceZone::Graveyard as i32,
                    object_id: oid,
                    zone_change_generation: eng
                        .state
                        .zone_change_generation
                        .get(&oid)
                        .copied()
                        .unwrap_or(0),
                    card_name: face.name.clone(),
                    face_index: face_index as u32,
                    needs_target: target_schema_with_program(
                        &face.spell_effect,
                        face.targeting.as_ref(),
                        face_program(eng, card_id, &face.face_id),
                    )
                    .has_targets(),
                    min_modes: 0,
                    max_modes: 0,
                    mode_budget: None,
                    modes_repeatable: false,
                    modes: vec![],
                    cost: offer.cost.to_string(),
                    cost_choices: None,
                    eligible_restricted_mana_group_ids: eng.eligible_restricted_mana_for_spell(
                        player_index,
                        oid,
                        face,
                    ),
                    generic_cost_reduction: cost_reduction.generic,
                    typed_cost_reduction: typed_reduction_text(cost_reduction),
                    cast_method: cast_method as i32,
                    has_convoke: face.keywords.contains(&Keyword::Convoke),
                    casting_permission_id: offer.permission_id,
                    casting_permission_label: String::new(),
                    min_x_value: 0,
                    all_modes_cast_cost: None,
                    preparation_source: None,
                    prototyped: false,
                };
                if !cost_choices.non_mana_costs_payable {
                    continue;
                }
                let mode_cost_choices = cost_choices.clone();
                action.cost_choices = Some(cost_choices);
                if let Some(modal) = &face.modal_spell {
                    let Some(offer) = legal_modal_offer(
                        eng,
                        pid,
                        oid,
                        face_index,
                        card_id,
                        face,
                        modal,
                        &mode_cost_choices,
                    ) else {
                        continue;
                    };
                    action.all_modes_cast_cost = offer.all_modes_cast_cost;
                    action.min_modes = offer.allowance.min;
                    action.max_modes = offer.allowance.max;
                    action.mode_budget = offer.allowance.budget;
                    action.modes_repeatable = offer.allowance.repeatable;
                    action.modes = offer.modes;
                }
                if face_cast_permitted {
                    actions.push(action.clone());
                }
                if let Some(prototype) =
                    zone_prototype_variant(eng, pid, player_index, oid, face, &action, None)
                {
                    actions.push(prototype);
                }
            }
        }
    }

    let mut emitted = BTreeSet::new();
    for permission in eng
        .exile_play_permissions(pid)
        .filter(|_| !special)
        .chain(special_permission.iter().map(Cow::Borrowed))
        .filter(|permission| {
            in_scope(permission.object_id) && permission.available_on_turn(eng.state.turn_instance)
        })
    {
        let Some(object) = eng.state.objects.get(&permission.object_id) else {
            continue;
        };
        let generation = eng
            .state
            .zone_change_generation
            .get(&object.id)
            .copied()
            .unwrap_or(0);
        if object.zone != Zone::Exile || generation != permission.zone_change_generation {
            continue;
        }
        let Some(definition) = eng.registry.get(&object.card_id) else {
            continue;
        };
        let face_indices: Vec<_> = match permission.scope {
            ExilePlayPermissionScope::CastFace(face_index) => vec![face_index],
            ExilePlayPermissionScope::PlayCard | ExilePlayPermissionScope::CastCard => (0
                ..definition.faces_iter().count())
                .filter(|&face| definition.face_available_from_hand(face))
                .collect(),
        };
        for face_index in face_indices {
            if !emitted.insert((object.id, face_index, permission.group_id)) {
                continue;
            }
            let Some(face) = definition.face(face_index) else {
                continue;
            };
            // Checked before the printed face: a land or an over-the-limit card may still be cast
            // face down.
            if eng.special_cast_method(pid).is_none() && permission.allows_disguise_cast() {
                let timing = if permission.origin.requires_sorcery_timing() {
                    (sorcery_ok, sorcery_ok)
                } else {
                    (
                        instant_ok,
                        sorcery_ok || instant_ok && permission.origin.grants_flash_timing(),
                    )
                };
                if let Some(cast) =
                    disguise_cast(eng, pid, player_index, object.id, face_index, face, timing)
                {
                    actions.push(cast.zone_action(
                        rv1::CastSourceZone::Exile,
                        object.id,
                        generation,
                        face_index,
                        face,
                        Some(permission.group_id),
                    ));
                }
            }
            if face.is_land {
                continue;
            }
            let normal_within_mana_value = permission
                .max_face_mana_value
                .is_none_or(|maximum| face.mana_cost.mana_value() <= maximum);
            let prototype_within_mana_value = face.prototype.as_ref().is_some_and(|prototype| {
                permission
                    .max_face_mana_value
                    .is_none_or(|maximum| prototype.mana_cost.mana_value() <= maximum)
            });
            let normal_cast_permitted =
                normal_within_mana_value && eng.spell_cast_permitted(pid, face);
            let prototype_cast_permitted = face.prototyped_face().is_some_and(|prototype_face| {
                prototype_within_mana_value && eng.spell_cast_permitted(pid, &prototype_face)
            });
            if !normal_cast_permitted && !prototype_cast_permitted {
                continue;
            }
            let mut cost_choices =
                legal_spell_cost_choices(eng, pid, object.id, &object.card_id, face, None);
            // CR 702.170d: a plotted card is cast at sorcery timing whatever its type.
            let timing_ok = if permission.origin.requires_sorcery_timing() {
                sorcery_ok
            } else if instant_ok && permission.origin.grants_flash_timing() {
                true
            } else {
                face_cast_timing_available(
                    eng,
                    pid,
                    object.id,
                    face,
                    &mut cost_choices,
                    instant_ok,
                    sorcery_ok,
                )
            };
            let cast_ok = eng.legendary_spell_cast_allowed(pid, face) && timing_ok;
            if !cast_ok {
                continue;
            }
            let cost_reduction =
                eng.spell_cost_reduction(pid, object.id, face, &face.cost_modifiers);
            let (cost, cast_method) = match &permission.cast_cost {
                crate::state::ExilePermissionCastCost::PrintedManaCost => {
                    (face.mana_cost.to_string(), rv1::CastMethod::Normal)
                }
                crate::state::ExilePermissionCastCost::AlternativeManaCost(cost) => {
                    (cost.to_string(), rv1::CastMethod::Permission)
                }
            };
            let cast_method = match eng.special_cast_method(pid) {
                Some(SpellCastMethod::Madness) => rv1::CastMethod::Madness,
                Some(SpellCastMethod::SiegeDefeat) => rv1::CastMethod::SiegeDefeat,
                _ => cast_method,
            };
            let mut action = rv1::LegalZoneCastAction {
                alternative_costs: Vec::new(),
                base_cost_unpayable: false,
                source_zone: rv1::CastSourceZone::Exile as i32,
                object_id: object.id,
                zone_change_generation: generation,
                card_name: face.name.clone(),
                face_index: face_index as u32,
                needs_target: target_schema_with_program(
                    &face.spell_effect,
                    face.targeting.as_ref(),
                    face_program(eng, &object.card_id, &face.face_id),
                )
                .has_targets(),
                min_modes: 0,
                max_modes: 0,
                mode_budget: None,
                modes_repeatable: false,
                modes: vec![],
                cost,
                cost_choices: None,
                eligible_restricted_mana_group_ids: eng.eligible_restricted_mana_for_spell(
                    player_index,
                    object.id,
                    face,
                ),
                generic_cost_reduction: cost_reduction.generic,
                typed_cost_reduction: typed_reduction_text(cost_reduction),
                cast_method: cast_method as i32,
                has_convoke: face.keywords.contains(&Keyword::Convoke),
                casting_permission_id: Some(permission.group_id),
                casting_permission_label: String::new(),
                min_x_value: 0,
                all_modes_cast_cost: None,
                preparation_source: match permission.origin {
                    crate::state::ExilePlayPermissionOrigin::Preparation {
                        source_object_id,
                        source_generation,
                    } => Some(rv1::PreparationSource {
                        object_id: source_object_id,
                        zone_change_generation: source_generation,
                    }),
                    _ => None,
                },
                prototyped: false,
            };
            if action.needs_target && face.modal_spell.is_none() {
                let target_source =
                    TargetSourceIdentity::spell_face(eng, object.id, face_index, pid);
                let targets = legal_spell_targets(
                    eng,
                    pid,
                    &target_source,
                    face,
                    &cost_choices,
                    &face.spell_effect,
                    face.targeting.as_ref(),
                    face_program(eng, &object.card_id, &face.face_id),
                );
                if !spell_target_groups_are_selectable(&targets) {
                    continue;
                }
            }
            if !cost_choices.non_mana_costs_payable {
                continue;
            }
            let mode_cost_choices = cost_choices.clone();
            action.cost_choices = Some(cost_choices);
            if let Some(modal) = &face.modal_spell {
                let Some(offer) = legal_modal_offer(
                    eng,
                    pid,
                    object.id,
                    face_index,
                    &object.card_id,
                    face,
                    modal,
                    &mode_cost_choices,
                ) else {
                    continue;
                };
                action.all_modes_cast_cost = offer.all_modes_cast_cost;
                action.min_modes = offer.allowance.min;
                action.max_modes = offer.allowance.max;
                action.mode_budget = offer.allowance.budget;
                action.modes_repeatable = offer.allowance.repeatable;
                action.modes = offer.modes;
            }
            if normal_cast_permitted {
                actions.push(action.clone());
                if let Some((mana, choices)) =
                    printed_alternative_offer(eng, pid, object.id, &object.card_id, face)
                        .filter(|_| cast_method == rv1::CastMethod::Normal)
                {
                    actions.push(rv1::LegalZoneCastAction {
                        cast_method: rv1::CastMethod::AlternativeCost as i32,
                        cost: mana.to_string(),
                        cost_choices: Some(choices),
                        ..action.clone()
                    });
                }
            }
            if let Some(prototype) = zone_prototype_variant(
                eng,
                pid,
                player_index,
                object.id,
                face,
                &action,
                permission.max_face_mana_value,
            ) {
                actions.push(prototype);
            }
        }
    }

    if !special {
        for &object_id in &eng.state.players[player_index].command_zone {
            let Some(object) = eng
                .state
                .objects
                .get(&object_id)
                .filter(|o| o.owner == pid && o.zone == Zone::Command)
            else {
                continue;
            };
            if !eng.state.players[player_index]
                .declared_commander_object_ids
                .contains(&object_id)
            {
                continue;
            }
            let Some(definition) = eng.registry.get(&object.card_id) else {
                continue;
            };
            for (face_index, face) in definition.faces_iter().enumerate() {
                if face.is_land || !definition.face_available_from_hand(face_index) {
                    continue;
                }
                actions.extend(legal_zone_face_cast_actions(
                    eng,
                    pid,
                    player_index,
                    object_id,
                    face_index,
                    face,
                    Zone::Command,
                ));
            }
        }
    }

    // The active continuous permission applies to the current top object and each chosen face is
    // checked against it. A second library action is not offered while another command transaction
    // is awaiting a choice or payment. This is a normal cast, so timing and cost choices follow the
    // ordinary spell pipeline.
    if !special && !library_action_blocked(eng, pid) && eng.may_look_at_library_top(pid) {
        if let Some(&object_id) = eng.state.players[player_index].library.front() {
            let Some(object) = eng
                .state
                .objects
                .get(&object_id)
                .filter(|object| object.zone == Zone::Library && object.owner == pid)
            else {
                return actions;
            };
            let card_id = object.card_id.clone();
            let Some(definition) = eng.registry.get(&card_id) else {
                return actions;
            };
            for (form, action) in
                ordinary_zone_casts(eng, pid, player_index, object_id, definition, Zone::Library)
            {
                push_library_top_offers(eng, pid, &form, action, &mut actions);
            }
        }
    }
    if !special {
        add_zone_alternative_costs(eng, pid, &mut actions);
    }
    actions
}

/// CR 118.9: the other costs each normally cast spell may be cast for. A spell with no mana cost can
/// be cast only for one of them.
fn add_zone_alternative_costs(
    eng: &GameEngine,
    pid: PlayerId,
    actions: &mut Vec<rv1::LegalZoneCastAction>,
) {
    for action in actions.iter_mut() {
        // Retrace is an additional cost, so another alternative cost can replace its mana cost.
        if ![
            rv1::CastMethod::Normal as i32,
            rv1::CastMethod::Retrace as i32,
        ]
        .contains(&action.cast_method)
        {
            continue;
        }
        if let Some(face) =
            alternative_cost_face(eng, action.object_id, action.face_index, action.prototyped)
        {
            action.alternative_costs = eng.alternative_cost_options(pid, action.object_id, &face);
            // CR 107.3b: X is 0 with these costs, which a minimum mana value may not allow.
            if action.min_x_value > 0 {
                action.alternative_costs.clear();
            }
            action.base_cost_unpayable = face.mana_cost.is_empty();
        }
    }
    actions.retain(|action| !action.base_cost_unpayable || !action.alternative_costs.is_empty());
}

/// While a player has a spell or ability proposed they may not start another from the library.
fn library_action_blocked(eng: &GameEngine, pid: PlayerId) -> bool {
    eng.state
        .pending_spell_cast
        .as_ref()
        .is_some_and(|pending| pending.caster == pid)
        || eng
            .state
            .pending_ability_activation
            .as_ref()
            .is_some_and(|pending| pending.actor_player_id == pid)
}

/// Every way to cast the card `object_id` from `zone` for its ordinary cost, each with the spell it
/// would become: a chosen face, a prototyped one, or the face-down 2/2, which is available even for
/// a land. The caller checks each form against the permission that lets the player cast it.
fn ordinary_zone_casts(
    eng: &GameEngine,
    pid: PlayerId,
    player_index: usize,
    object_id: ObjectId,
    definition: &CardDefinition,
    zone: Zone,
) -> Vec<(CardFace, rv1::LegalZoneCastAction)> {
    let source_zone = cast_source_zone(zone);
    let timing = (
        instant_timing_step_allowed(&eng.state),
        sorcery_speed_available(&eng.state, pid),
    );
    let mut casts = Vec::new();
    for (face_index, face) in definition.faces_iter().enumerate() {
        if let Some(cast) =
            disguise_cast(eng, pid, player_index, object_id, face_index, face, timing)
        {
            casts.push((
                super::face_down::face_down_spell_face().clone(),
                cast.zone_action(
                    source_zone,
                    object_id,
                    eng.payment_object_ref(object_id).zone_change_generation,
                    face_index,
                    face,
                    None,
                ),
            ));
        }
        if face.is_land || !definition.face_available_from_hand(face_index) {
            continue;
        }
        for action in
            legal_zone_face_cast_actions(eng, pid, player_index, object_id, face_index, face, zone)
        {
            let form = face
                .prototyped_face()
                .filter(|_| action.prototyped)
                .unwrap_or_else(|| (*face).clone());
            casts.push((form, action));
        }
    }
    casts
}

fn cast_source_zone(zone: Zone) -> rv1::CastSourceZone {
    match zone {
        Zone::Graveyard => rv1::CastSourceZone::Graveyard,
        Zone::Exile => rv1::CastSourceZone::Exile,
        Zone::Command => rv1::CastSourceZone::Command,
        Zone::Library => rv1::CastSourceZone::Library,
        _ => unreachable!("hand casts use hand actions"),
    }
}

/// Offer `action`, a library card cast as `face`, once for each permission worth choosing.
fn push_library_top_offers(
    eng: &GameEngine,
    pid: PlayerId,
    face: &CardFace,
    action: rv1::LegalZoneCastAction,
    actions: &mut Vec<rv1::LegalZoneCastAction>,
) {
    for cast in eng.offered_library_top_casts(pid, action.object_id, face) {
        actions.push(rv1::LegalZoneCastAction {
            casting_permission_id: Some(cast.id),
            casting_permission_label: eng.library_top_cast_label(&cast),
            min_x_value: cast.min_x,
            ..action.clone()
        });
    }
}

fn legal_zone_face_cast_actions(
    eng: &GameEngine,
    pid: PlayerId,
    player_index: usize,
    object_id: ObjectId,
    face_index: usize,
    face: &CardFace,
    zone: Zone,
) -> Vec<rv1::LegalZoneCastAction> {
    let generation = eng
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    let resolution_cast = eng.resolution_cast_offer_for(pid);
    let free_cast = eng.resolution_cast_waives_mana_cost(pid);
    let face_cast_permitted = eng.spell_cast_permitted(pid, face);
    let prototype_cast_permitted = !free_cast
        && face
            .prototyped_face()
            .is_some_and(|prototype_face| eng.spell_cast_permitted(pid, &prototype_face));
    if !face_cast_permitted && !prototype_cast_permitted {
        return Vec::new();
    }
    let mut cost_choices = legal_spell_cost_choices(
        eng,
        pid,
        object_id,
        &eng.state.objects[&object_id].card_id,
        face,
        None,
    );
    if !eng.legendary_spell_cast_allowed(pid, face)
        || !face_cast_timing_available(
            eng,
            pid,
            object_id,
            face,
            &mut cost_choices,
            resolution_cast || instant_timing_step_allowed(&eng.state),
            resolution_cast || sorcery_speed_available(&eng.state, pid),
        )
        || !cost_choices.non_mana_costs_payable
    {
        return Vec::new();
    }

    let card_id = &eng.state.objects[&object_id].card_id;
    let needs_target = target_schema_with_program(
        &face.spell_effect,
        face.targeting.as_ref(),
        face_program(eng, card_id, &face.face_id),
    )
    .has_targets();
    let cost_reduction = eng.spell_cost_reduction(pid, object_id, face, &face.cost_modifiers);
    let mut action = rv1::LegalZoneCastAction {
        alternative_costs: Vec::new(),
        base_cost_unpayable: false,
        source_zone: cast_source_zone(zone) as i32,
        object_id,
        zone_change_generation: generation,
        card_name: face.name.clone(),
        face_index: face_index as u32,
        needs_target,
        min_modes: 0,
        max_modes: 0,
        mode_budget: None,
        modes_repeatable: false,
        modes: vec![],
        cost: if free_cast {
            ManaCost::default().to_string()
        } else if zone == Zone::Command {
            eng.commander_cost(pid, object_id, face.mana_cost.clone())
                .to_string()
        } else {
            face.mana_cost.to_string()
        },
        cost_choices: Some(cost_choices.clone()),
        eligible_restricted_mana_group_ids: eng.eligible_restricted_mana_for_spell(
            player_index,
            object_id,
            face,
        ),
        generic_cost_reduction: cost_reduction.generic,
        typed_cost_reduction: typed_reduction_text(cost_reduction),
        cast_method: if free_cast {
            rv1::CastMethod::WithoutManaCost
        } else {
            rv1::CastMethod::Normal
        } as i32,
        has_convoke: face.keywords.contains(&Keyword::Convoke),
        casting_permission_id: None,
        casting_permission_label: String::new(),
        min_x_value: 0,
        all_modes_cast_cost: None,
        preparation_source: None,
        prototyped: false,
    };
    if needs_target && face.modal_spell.is_none() {
        let target_source = TargetSourceIdentity::spell_face(eng, object_id, face_index, pid);
        let targets = legal_spell_targets(
            eng,
            pid,
            &target_source,
            face,
            &cost_choices,
            &face.spell_effect,
            face.targeting.as_ref(),
            face_program(eng, card_id, &face.face_id),
        );
        if !spell_target_groups_are_selectable(&targets) {
            return Vec::new();
        }
    }
    if let Some(modal) = &face.modal_spell {
        let Some(offer) = legal_modal_offer(
            eng,
            pid,
            object_id,
            face_index,
            card_id,
            face,
            modal,
            &cost_choices,
        ) else {
            return Vec::new();
        };
        action.all_modes_cast_cost = offer.all_modes_cast_cost;
        action.min_modes = offer.allowance.min;
        action.max_modes = offer.allowance.max;
        action.mode_budget = offer.allowance.budget;
        action.modes_repeatable = offer.allowance.repeatable;
        action.modes = offer.modes;
    }
    let mut actions = Vec::new();
    if face_cast_permitted {
        actions.push(action.clone());
        if let Some((mana, choices)) =
            printed_alternative_offer(eng, pid, object_id, card_id, face).filter(|_| !free_cast)
        {
            let mana = if zone == Zone::Command {
                eng.commander_cost(pid, object_id, mana)
            } else {
                mana
            };
            actions.push(rv1::LegalZoneCastAction {
                cast_method: rv1::CastMethod::AlternativeCost as i32,
                cost: mana.to_string(),
                cost_choices: Some(choices),
                ..action.clone()
            });
        }
    }
    if !free_cast {
        if let Some(prototype) =
            zone_prototype_variant(eng, pid, player_index, object_id, face, &action, None)
        {
            actions.push(prototype);
        }
    }
    actions
}

pub(super) fn legal_zone_land_actions(
    eng: &GameEngine,
    pid: PlayerId,
) -> Vec<rv1::LegalZoneLandAction> {
    let special_permission = eng
        .special_cast_permission(pid)
        .filter(|permission| permission.scope == ExilePlayPermissionScope::PlayCard);
    let special = special_permission.is_some();
    if eng.state.opening.is_some()
        || (!special && eng.state.blocking_choice().is_some())
        || !eng.land_play_available(pid)
        || (!special && !sorcery_speed_available(&eng.state, pid))
    {
        return Vec::new();
    }
    let mut emitted = BTreeSet::new();
    let mut actions = Vec::new();
    for permission in eng
        .state
        .active_exile_play_permissions
        .iter()
        .filter(|_| !special)
        .chain(special_permission.iter())
        .filter(|permission| {
            eng.exile_permission_controller(permission) == Some(pid)
                && permission.scope == ExilePlayPermissionScope::PlayCard
                && permission.available_on_turn(eng.state.turn_instance)
        })
    {
        let Some(object) = eng.state.objects.get(&permission.object_id) else {
            continue;
        };
        let generation = eng
            .state
            .zone_change_generation
            .get(&object.id)
            .copied()
            .unwrap_or(0);
        if object.zone != Zone::Exile || generation != permission.zone_change_generation {
            continue;
        }
        let Some(definition) = eng.registry.get(&object.card_id) else {
            continue;
        };
        for (face_index, face) in definition.faces_iter().enumerate() {
            if !definition.face_available_from_hand(face_index)
                || !face.is_land
                || !emitted.insert((object.id, face_index))
            {
                continue;
            }
            actions.push(rv1::LegalZoneLandAction {
                source_zone: rv1::CastSourceZone::Exile as i32,
                object_id: object.id,
                card_name: face.name.clone(),
                face_index: face_index as u32,
                zone_change_generation: generation,
            });
        }
    }
    if !special && eng.may_play_graveyard_lands(pid) {
        let Some(player_index) = eng.state.player_idx(pid) else {
            return actions;
        };
        for object_id in &eng.state.players[player_index].graveyard {
            let Some(object) = eng.state.objects.get(object_id) else {
                continue;
            };
            if object.zone != Zone::Graveyard || object.owner != pid {
                continue;
            }
            let Some(definition) = eng.registry.get(&object.card_id) else {
                continue;
            };
            let generation = eng
                .state
                .zone_change_generation
                .get(object_id)
                .copied()
                .unwrap_or(0);
            for (face_index, face) in definition.faces_iter().enumerate() {
                if !definition.face_available_from_hand(face_index)
                    || !face.is_land
                    || !emitted.insert((object.id, face_index))
                {
                    continue;
                }
                actions.push(rv1::LegalZoneLandAction {
                    source_zone: rv1::CastSourceZone::Graveyard as i32,
                    object_id: object.id,
                    card_name: face.name.clone(),
                    face_index: face_index as u32,
                    zone_change_generation: generation,
                });
            }
        }
    }
    let library_action_blocked = eng
        .state
        .pending_spell_cast
        .as_ref()
        .is_some_and(|pending| pending.caster == pid)
        || eng
            .state
            .pending_ability_activation
            .as_ref()
            .is_some_and(|pending| pending.actor_player_id == pid);
    if !special && !library_action_blocked && eng.may_play_library_top_land(pid) {
        let Some(player_index) = eng.state.player_idx(pid) else {
            return actions;
        };
        if let Some(&object_id) = eng.state.players[player_index].library.front() {
            let Some(object) = eng
                .state
                .objects
                .get(&object_id)
                .filter(|object| object.zone == Zone::Library && object.owner == pid)
            else {
                return actions;
            };
            if let Some(definition) = eng.registry.get(&object.card_id) {
                let generation = eng
                    .state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0);
                for (face_index, face) in definition.faces_iter().enumerate() {
                    if !definition.face_available_from_hand(face_index)
                        || !face.is_land
                        || !emitted.insert((object_id, face_index))
                    {
                        continue;
                    }
                    actions.push(rv1::LegalZoneLandAction {
                        source_zone: rv1::CastSourceZone::Library as i32,
                        object_id,
                        card_name: face.name.clone(),
                        face_index: face_index as u32,
                        zone_change_generation: generation,
                    });
                }
            }
        }
    }
    actions
}

fn exile_play_permission_groups(
    eng: &GameEngine,
    pid: PlayerId,
) -> Vec<rv1::ExilePlayPermissionGroup> {
    let mut groups: BTreeMap<u64, (String, BTreeSet<ObjectId>)> = BTreeMap::new();
    for permission in eng.exile_play_permissions(pid) {
        let Some(object) = eng.state.objects.get(&permission.object_id) else {
            continue;
        };
        let generation = eng
            .state
            .zone_change_generation
            .get(&permission.object_id)
            .copied()
            .unwrap_or(0);
        if object.zone != Zone::Exile || generation != permission.zone_change_generation {
            continue;
        }
        groups
            .entry(permission.group_id)
            .or_insert_with(|| (permission.source_label.clone(), BTreeSet::new()))
            .1
            .insert(permission.object_id);
    }
    groups
        .into_iter()
        .map(
            |(group_id, (source_label, object_ids))| rv1::ExilePlayPermissionGroup {
                group_id,
                source_label,
                object_ids: object_ids.into_iter().collect(),
            },
        )
        .collect()
}

fn opening_actions(eng: &GameEngine, pid: PlayerId) -> Option<rv1::OpeningActions> {
    let op = eng.state.opening.as_ref()?;
    let idx = eng.state.player_idx(pid)?;
    let mut actions = rv1::OpeningActions {
        mulligans_taken: op.mulligans_taken[idx],
        ..Default::default()
    };
    if op.starting_player.is_none() {
        actions.stage = rv1::OpeningStage::ChooseStartingPlayer as i32;
        actions.deciding_player_id = op.chooser;
        if pid == op.chooser {
            actions.eligible_starting_player_ids = eng
                .state
                .players
                .iter()
                .filter(|p| !p.has_lost)
                .map(|p| p.id)
                .collect();
        }
    } else if let Some((actor, remaining)) = op.bottom {
        actions.stage = rv1::OpeningStage::Bottom as i32;
        actions.deciding_player_id = actor;
        if pid == actor {
            actions.bottom_cards_remaining = remaining;
        }
    } else if let Some(window) = &op.hand_window {
        actions.stage = rv1::OpeningStage::HandActions as i32;
        actions.deciding_player_id = window.actor;
        if pid == window.actor && eng.state.pending_resolution.is_none() {
            actions.battlefield_entries = eng
                .opening_battlefield_entries(pid)
                .into_iter()
                .map(|(card, profile)| rv1::OpeningBattlefieldEntryOffer {
                    card: Some(card),
                    exiles_card_from_hand: profile.exile_card_from_hand,
                })
                .collect();
            actions.exile_candidates = eng.opening_hand_cards(pid);
            actions.can_finish_hand_actions = true;
        }
    } else if let Some(actor) = op.mulligan_actor {
        actions.stage = rv1::OpeningStage::Mulligan as i32;
        actions.deciding_player_id = actor;
        if pid == actor {
            let taken = op.mulligans_taken[idx];
            actions.can_keep = true;
            actions.can_redraw = true;
            actions.keep_hand_size = op.kept_hand_size(taken);
            actions.redraw_hand_size = op.kept_hand_size(taken + 1);
        }
    }
    Some(actions)
}

fn opening_legal_labels(eng: &GameEngine, pid: PlayerId, op: &OpeningSequence) -> Vec<String> {
    if let Some(window) = &op.hand_window {
        return vec![if window.actor == pid {
            "Take an opening-hand action or finish.".into()
        } else {
            "Wait: another player is taking opening-hand actions.".into()
        }];
    }
    if op.starting_player.is_none() {
        if pid == op.chooser {
            return vec![
                "You start (opening pick)".into(),
                "Opponent starts (opening pick)".into(),
            ];
        }
        return vec!["Wait: opponent chooses who goes first (opening)".into()];
    }
    if let Some((bp, _rem)) = op.bottom {
        if pid != bp {
            return vec!["Wait: opponent is bottoming cards (opening)".into()];
        }
        let idx = eng.state.player_idx(bp).unwrap();
        let hand = &eng.state.players[idx].hand;
        let mut out = Vec::new();
        for (i, &oid) in hand.iter().enumerate() {
            let name = eng
                .state
                .objects
                .get(&oid)
                .and_then(|o| eng.registry.get(&o.card_id))
                .map(|d| d.name.as_str())
                .unwrap_or("card");
            out.push(format!("Put {name} on bottom (opening, hand idx {i})"));
        }
        return out;
    }
    if let Some(actor) = op.mulligan_actor {
        if pid != actor {
            return vec!["Wait: opponent mulligan decision (opening)".into()];
        }
        return vec![
            "Keep opening hand (opening)".into(),
            "Mulligan — redraw to 7 (opening)".into(),
        ];
    }
    vec!["Wait (opening)".into()]
}

fn legal_labels(eng: &GameEngine, pid: PlayerId) -> Vec<String> {
    if let Some(op) = &eng.state.opening {
        return opening_legal_labels(eng, pid, op);
    }
    if let Some(pr) = &eng.state.pending_resolution {
        return if pr.deciding_player == pid {
            vec![format!("Resolve: {}", pr.presentation.prompt)]
        } else {
            vec!["Waiting: opponent making a resolution choice".into()]
        };
    }
    // CR 603.3b, ahead of the target prompt below: the order is fixed before any of the block is
    // placed, so a player never sees both at once.
    if let Some(pto) = &eng.state.pending_trigger_order {
        return if pto.deciding_player == pid {
            vec![format!(
                "Order {} simultaneous triggers",
                pto.candidates.len()
            )]
        } else {
            vec!["Waiting: opponent ordering triggers".into()]
        };
    }
    if let Some(pt) = eng.state.pending_triggers.front() {
        return if pt.controller == pid {
            vec![format!("Choose target for trigger: {}", pt.ability_text)]
        } else {
            vec!["Waiting: opponent choosing trigger target".into()]
        };
    }
    if eng.state.blocking_choice() == Some(BlockingChoice::CombatDamage) {
        let mut out: Vec<_> = eng
            .combat_damage_offers()
            .iter()
            .filter(|offer| offer.assigner == pid)
            .map(|offer| {
                let name = object_display_name(&eng.state, eng.registry, offer.source);
                format!("Assign combat damage for {name}")
            })
            .collect();
        if out.is_empty() {
            out.push("Waiting: opponent assigning combat damage".into());
        }
        return out;
    }
    let mut v = vec!["Pass priority".into()];
    if eng.state.priority_player_id() != pid {
        return v;
    }
    if eng.state.turn_step == TurnStep::Cleanup {
        if let Some(cp) = eng.state.cleanup_discard_player {
            if pid != cp {
                return vec!["Waiting (opponent cleanup discard)".into()];
            }
            let idx = eng.state.player_idx(cp).unwrap();
            let hand = &eng.state.players[idx].hand;
            if hand.len() <= eng.maximum_hand_size(cp) {
                return v;
            }
            let mut out = Vec::new();
            for (i, &oid) in hand.iter().enumerate() {
                let name = eng
                    .state
                    .objects
                    .get(&oid)
                    .and_then(|o| eng.registry.get(&o.card_id))
                    .map(|d| d.name.as_str())
                    .unwrap_or("card");
                out.push(format!("Discard {name} (cleanup, hand idx {i})"));
            }
            return out;
        }
    }
    let idx = match eng.state.player_idx(pid) {
        Some(i) => i,
        None => return v,
    };
    let instant_ok = instant_timing_step_allowed(&eng.state);
    let sorcery_ok = sorcery_speed_available(&eng.state, pid);
    let combat_decl_lock = priority_locked_for_combat_declaration(&eng.state);
    for (i, &oid) in eng.state.players[idx].hand.iter().enumerate() {
        let cid = &eng.state.objects.get(&oid).unwrap().card_id;
        if let Some(def) = eng.registry.get(cid) {
            for (face_index, face) in def.faces_iter().enumerate() {
                if !def.face_available_from_hand(face_index) {
                    continue;
                }
                let name = &face.name;
                if face.is_land {
                    if sorcery_ok && eng.land_play_available(pid) {
                        if def.is_multiface() {
                            v.push(format!(
                                "Play land {name} (hand idx {i}, face {face_index})"
                            ));
                        } else {
                            v.push(format!("Play land {name} (hand idx {i})"));
                        }
                    }
                } else if !combat_decl_lock && eng.spell_cast_permitted(pid, face) {
                    let mut costs = legal_spell_cost_choices(eng, pid, oid, cid, face, None);
                    let cast_ok = eng.legendary_spell_cast_allowed(pid, face)
                        && face_cast_timing_available(
                            eng, pid, oid, face, &mut costs, instant_ok, sorcery_ok,
                        );
                    if cast_ok {
                        let needs_target = target_schema_with_program(
                            &face.spell_effect,
                            face.targeting.as_ref(),
                            face_program(eng, cid, &face.face_id),
                        )
                        .has_targets();
                        if needs_target {
                            v.push(format!("Cast {name} (hand idx {i}, target)"));
                        } else {
                            v.push(format!("Cast {name} (hand idx {i})"));
                        }
                    }
                }
            }
        } else if !combat_decl_lock && (instant_ok || sorcery_ok) {
            v.push(format!("Play unknown card (hand idx {i})"));
        }
    }
    v
}

// Three-zone candidates stay typed internally; hand casts never masquerade as zone actions.
pub(super) fn resolution_cast_candidates(
    eng: &GameEngine,
    pid: PlayerId,
) -> Vec<(ObjectId, Zone, String)> {
    let Some(index) = eng.state.player_idx(pid) else {
        return vec![];
    };
    let mut result: Vec<_> = legal_hand_actions(eng, pid)
        .into_iter()
        .map(|a| {
            (
                eng.state.players[index].hand[a.hand_index as usize],
                Zone::Hand,
                a.card_name,
            )
        })
        .collect();
    result.extend(
        legal_resolution_zone_cast_actions(eng, pid)
            .into_iter()
            .map(|a| {
                (
                    a.object_id,
                    if a.source_zone == rv1::CastSourceZone::Graveyard as i32 {
                        Zone::Graveyard
                    } else {
                        Zone::Exile
                    },
                    a.card_name,
                )
            }),
    );
    result
}
fn legal_resolution_zone_cast_actions(
    eng: &GameEngine,
    pid: PlayerId,
) -> Vec<rv1::LegalZoneCastAction> {
    let Some(index) = eng.state.player_idx(pid) else {
        return vec![];
    };
    if !eng.resolution_cast_offer_for(pid) || eng.state.pending_spell_cast.is_some() {
        return vec![];
    }
    let mut result = vec![];
    // Offers and the captured private cohort must reproduce across fresh replay engines.
    let mut objects: Vec<_> = eng.state.objects.values().collect();
    objects.sort_unstable_by_key(|object| object.id);
    for object in objects {
        let Some(zone) = eng.resolution_cast_source_zone(pid, object.id) else {
            continue;
        };
        if zone == Zone::Hand {
            continue;
        }
        let Some(definition) = eng.registry.get(&object.card_id) else {
            continue;
        };
        for (face_index, face) in definition.faces_iter().enumerate() {
            let allowed = [false, true].map(|prototyped| {
                eng.resolution_cast_face_allowed(pid, object.id, face_index, prototyped)
            });
            if allowed != [false, false] {
                result.extend(
                    legal_zone_face_cast_actions(
                        eng, pid, index, object.id, face_index, face, zone,
                    )
                    .into_iter()
                    .filter(|action| allowed[usize::from(action.prototyped)]),
                );
            }
        }
    }
    add_zone_alternative_costs(eng, pid, &mut result);
    result
}

#[cfg(test)]
mod cast_cost_timing_tests {
    use super::*;

    #[test]
    fn spell_targets_are_selectable_only_when_each_required_group_has_a_candidate() {
        let targets = rv1::SpellTargets {
            groups: vec![
                rv1::LegalTargetGroup {
                    min: 1,
                    ..Default::default()
                },
                rv1::LegalTargetGroup {
                    min: 0,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert!(!spell_target_groups_are_selectable(&targets));

        let targets = rv1::SpellTargets {
            groups: vec![
                rv1::LegalTargetGroup {
                    min: 1,
                    valid_player_ids: vec![1],
                    ..Default::default()
                },
                rv1::LegalTargetGroup {
                    min: 0,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert!(spell_target_groups_are_selectable(&targets));
    }

    #[test]
    fn conditional_instant_timing_is_published_only_with_a_live_cost_option() {
        let group_id = tricerules_card_model::ChoiceId::new("cast_cost_01").unwrap();
        let option_id = tricerules_card_model::ChoiceId::new("option_01").unwrap();
        let face = CardFace {
            is_sorcery: true,
            cast_cost_groups: vec![CastCostGroupDef {
                group_id: group_id.clone(),
                presentation: tricerules_card_model::AbilityPresentation::Fallback,
                min: 0,
                max: 1,
                options: vec![CastCostOptionDef::Mana {
                    option_id: option_id.clone(),
                    presentation: tricerules_card_model::ChoicePresentation::Generated,
                    kind: tricerules_card_model::primitives::ManaCostChoiceKind::AdditionalPayment,
                    cost: ManaCost::parse("{1}").unwrap(),
                }],
            }],
            instant_speed_cast_cost: Some(CastCostReceiptCondition {
                group_id,
                option_id,
                expected_selected: true,
            }),
            ..Default::default()
        };
        let mut costs = rv1::LegalCostChoices {
            non_mana_costs_payable: true,
            cast_cost_groups: vec![rv1::LegalCastCostGroup {
                group_index: 0,
                min: 0,
                max: 1,
                options: vec![rv1::LegalCastCostOption {
                    option_index: 0,
                    selectable: false,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let engine = GameEngine::new(
            tricerules_cards::registry::global(),
            1,
            &[0, 1],
            20,
            None,
            true,
        )
        .expect("engine");
        let available = |costs: &mut rv1::LegalCostChoices, instant_ok, sorcery_ok| {
            face_cast_timing_available(&engine, 0, 0, &face, costs, instant_ok, sorcery_ok)
        };
        assert!(!available(&mut costs, true, false));
        assert_eq!(costs.cast_cost_groups[0].min, 0);
        costs.cast_cost_groups[0].options[0].selectable = true;
        assert!(available(&mut costs, true, true));
        assert_eq!(costs.cast_cost_groups[0].min, 0);
        assert!(available(&mut costs, true, false));
        assert_eq!(costs.cast_cost_groups[0].min, 1);
    }
}
