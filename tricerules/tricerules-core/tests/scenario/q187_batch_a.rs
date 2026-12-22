//! Actual-card scenarios for the queue-v187 three-family batch.
//!
//! * `q187-01-counter-card-selection-modal`: Soul Read, Supreme Will, Confounding Riddle.
//! * `q187-02-five-charms`: Crosis's Charm, Darigaaz's Charm, Esper Charm, Izzet Charm,
//!   Sultai Charm.
//! * `q187-03-rebound-spells`: Fantastic Elasticity, Into the Time Vortex,
//!   It's Clobberin' Time!.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 700.2/601.2b-c (modal choice and per-mode targets), 115.1a (mode-owned target group),
//! 608.2b (stale targets), 118.12/118.12a (optional "unless its controller pays" payment),
//! 121.1-121.2 (draw), 121.5 (look is not a draw), 401.2/401.4 (private look and library order),
//! 701.6a (counter), 701.8 (destroy), 701.9 (discard), 701.13 (exile), 702.88 (Rebound),
//! 702.85a-c (Cascade), 105.2/105.2b (monocolored), 202.2 (nonblack/colors), 120.3 (damage)
//! and 611.2a/514.2 (until-end-of-turn expiry).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use std::collections::HashSet;
use tricerules_cards::primitives::CounterKind;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChoiceKind, ResolutionChoiceDecision, RuledCommand, SelectedSpellMode, TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn replace_library(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let old: Vec<u32> = e.state.players[player].library.drain(..).collect();
    for oid in old {
        if let Some(object) = e.state.objects.get_mut(&oid) {
            object.zone = Zone::Exile;
        }
    }
    card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect()
}

fn clear_hand_to_library(e: &mut GameEngine, player: usize) {
    let hand = std::mem::take(&mut e.state.players[player].hand);
    for oid in hand {
        e.state.objects.get_mut(&oid).expect("object").zone = Zone::Library;
        e.state.players[player].library.push_back(oid);
    }
}

fn inject_graveyard_card(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let oid = inject_card_into_hand(e, player, card_id);
    e.state.players[player]
        .hand
        .retain(|candidate| *candidate != oid);
    e.state.players[player].graveyard.push(oid);
    e.state.objects.get_mut(&oid).expect("object").zone = Zone::Graveyard;
    oid
}

fn move_graveyard_card_to_exile(e: &mut GameEngine, player: usize, oid: u32) {
    e.state.players[player]
        .graveyard
        .retain(|candidate| *candidate != oid);
    e.state.players[player].exile.push(oid);
    e.state.objects.get_mut(&oid).expect("object").zone = Zone::Exile;
    *e.state.zone_change_generation.entry(oid).or_default() += 1;
}

fn permanent_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn graveyard_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Graveyard as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn spell_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Stack as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn clobber_targets(source: u32, recipient: u32) -> Vec<TargetRef> {
    vec![
        TargetRef {
            object_id: source,
            kind: TargetRefKind::Permanent as i32,
            group_index: 0,
            ..Default::default()
        },
        TargetRef {
            object_id: recipient,
            kind: TargetRefKind::Permanent as i32,
            group_index: 1,
            ..Default::default()
        },
    ]
}

fn cast_modal_card(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_modal_spell(slot, modes));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    card_oid
}

fn expect_modal_rejected(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    let before_pool = pool(e, 0);
    let stack_before = e.state.stack.len();
    let p0_hand = e.state.players[0].hand.len();
    let p1_hand = e.state.players[1].hand.len();
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let p0_graveyard = e.state.players[0].graveyard.len();
    let p1_graveyard = e.state.players[1].graveyard.len();
    let p0_battlefield = e.state.players[0].battlefield.len();
    let p1_battlefield = e.state.players[1].battlefield.len();
    let life = (e.state.players[0].life, e.state.players[1].life);
    assert!(
        e.apply_scenario_command(0, &cast_modal_spell(slot, modes))
            .is_err(),
        "{card}: illegal target or mode must be rejected"
    );
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Hand,
        "{card}: rejected cast leaves the card in hand"
    );
    assert_eq!(before_pool, pool(e, 0), "{card}: no mana was spent");
    assert_eq!(
        e.state.stack.len(),
        stack_before,
        "{card}: rejected cast adds no stack item"
    );
    assert_eq!(
        (
            e.state.players[0].hand.len(),
            e.state.players[1].hand.len(),
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[0].battlefield.len(),
            e.state.players[1].battlefield.len(),
            e.state.players[0].life,
            e.state.players[1].life,
        ),
        (
            p0_hand,
            p1_hand,
            p0_library,
            p1_library,
            p0_graveyard,
            p1_graveyard,
            p0_battlefield,
            p1_battlefield,
            life.0,
            life.1,
        ),
        "{card}: rejected cast preserves both players' zones and life totals"
    );
}

fn expect_modal_rejections(
    seed: u64,
    card: &str,
    payment: ManaGift,
    cases: Vec<Vec<(u32, Vec<TargetRef>)>>,
) {
    for (index, modes) in cases.into_iter().enumerate() {
        let mut e = engine(seed + index as u64);
        expect_modal_rejected(&mut e, card, payment, modes);
    }
}

fn pass_until_choice(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = e.initial_response_batch();
    for _ in 0..32 {
        if e.state.pending_resolution.is_some() {
            return last;
        }
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        let actor = e.state.priority_player_id();
        last = e
            .apply_scenario_command(actor, &pass())
            .expect("pass toward a resolution choice");
    }
    panic!("no resolution choice parked");
}

fn answer_choice(e: &mut GameEngine, actor: i32, chosen: Vec<u32>) -> RuledEventBatch {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("resolution choice pending");
    assert_eq!(
        pending.deciding_player, actor,
        "the expected player answers the prompt"
    );
    e.apply_scenario_command(actor, &submit_resolution_choice(chosen))
        .expect("answer resolution choice")
}

fn assert_private_look_batch(batch: &RuledEventBatch, hidden_names: &[&str]) {
    for event in &batch.events {
        match &event.ev {
            Some(rv1::ruled_event::Ev::CardsRevealed(_)) => {
                panic!("private look must not publish CardsRevealed")
            }
            Some(rv1::ruled_event::Ev::Log(log)) if log.visible_to_player_id.is_none() => {
                for name in hidden_names {
                    assert!(
                        !log.text.contains(name),
                        "private look leaked {name} in public log: {}",
                        log.text
                    );
                }
            }
            _ => {}
        }
    }
}

fn start_bolt_on_stack(e: &mut GameEngine) -> u32 {
    inject_card_into_hand(e, 0, "lightning_bolt");
    give_mana(e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(e, 0, "lightning_bolt");
    semantic::accepted(e, 0, &cast_spell(slot, player_target(1)));
    e.state.stack.last().expect("Lightning Bolt on stack").id
}

/// P0 casts Lightning Bolt at P1; P1 answers with a modal soft counter; P0 then either declines
/// or pays the printed generic amount. Returns the modal counter's object id.
fn cast_soft_counter_over_bolt(
    e: &mut GameEngine,
    card: &str,
    mode_index: u32,
    cost: ManaGift,
    expected_payment: u32,
    pay: bool,
) -> (u32, u32) {
    let bolt = start_bolt_on_stack(e);
    semantic::accepted(e, 0, &pass());
    let card_oid = inject_card_into_hand(e, 1, card);
    give_mana(e, 1, cost);
    let slot = hand_index_for_card(e, 1, card);
    semantic::accepted(
        e,
        1,
        &cast_modal_spell(slot, vec![(mode_index, spell_target(bolt))]),
    );
    assert_eq!(pool(e, 1), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    semantic::accepted(e, 1, &pass());
    let parked = semantic::accepted(e, 0, &pass());
    let choice = find_resolution_choice(&parked).expect("soft-counter payment choice");
    assert_eq!(
        choice.deciding_player_id, 0,
        "targeted spell's controller decides"
    );
    assert_eq!(choice.generic_mana_cost, expected_payment, "{card}");
    if pay {
        give_mana(e, 0, mana(0, 0, 0, 0, 0, expected_payment));
        submit_mana_resolution_decision(e, 0, ResolutionChoiceDecision::PayMana)
            .expect("pay the exact generic amount");
        assert!(e.state.stack.iter().any(|item| item.id == bolt));
        assert!(!e.state.stack.iter().any(|item| item.card_id == card));
        resolve_entire_stack_two_player(e);
        assert_eq!(
            e.state.players[1].life, 17,
            "{card}: the targeted Lightning Bolt resolved for 3 damage"
        );
    } else {
        semantic::accepted(
            e,
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        );
        assert!(e.state.players[0].graveyard.contains(&bolt), "{card}");
        assert!(
            e.state.players[1].graveyard.contains(&card_oid),
            "{card}: countered attacker spell goes to its owner's graveyard"
        );
        assert_eq!(
            e.state.players[1].life, 20,
            "{card}: the targeted Bolt never resolved"
        );
        assert!(e.state.stack.is_empty(), "{card}");
    }
    (card_oid, bolt)
}

/// P0's Bolt is targeted by P1's modal counter, then removed from the stack by P0's Counterspell
/// before the modal spell resolves. The modal spell's sole target is stale and it fizzles.
fn stale_counter_over_bolt(
    e: &mut GameEngine,
    card: &str,
    mode_index: u32,
    cost: ManaGift,
) -> (u32, u32) {
    let bolt = start_bolt_on_stack(e);
    semantic::accepted(e, 0, &pass());
    let card_oid = inject_card_into_hand(e, 1, card);
    give_mana(e, 1, cost);
    let slot = hand_index_for_card(e, 1, card);
    semantic::accepted(
        e,
        1,
        &cast_modal_spell(slot, vec![(mode_index, spell_target(bolt))]),
    );
    semantic::accepted(e, 1, &pass());
    inject_card_into_hand(e, 0, "counterspell");
    give_mana(e, 0, mana(0, 2, 0, 0, 0, 0));
    let cs_slot = hand_index_for_card(e, 0, "counterspell");
    semantic::accepted(e, 0, &cast_spell(cs_slot, spell_target(bolt)));
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Graveyard,
        "{card}: stale sole target fizzles the modal spell"
    );
    assert!(
        e.state.players[0].graveyard.contains(&bolt),
        "{card}: Counterspell removed the Bolt from the stack"
    );
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    (card_oid, bolt)
}

fn advance_to_next_own_upkeep(e: &mut GameEngine, controller: i32) {
    while e.state.turn_step != TurnStep::Main1 {
        pass_priority_round(e);
    }
    end_active_turn(e, controller);
    assert_eq!(e.state.active_player_id(), 1 - controller);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(e);
    pass_priority_round(e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    end_active_turn(e, 1 - controller);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    assert_eq!(e.state.active_player_id(), controller);
}

fn advance_from_own_upkeep_to_next_own_upkeep(e: &mut GameEngine, controller: i32) {
    pass_priority_round(e);
    pass_priority_round(e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    end_active_turn(e, controller);
    assert_eq!(e.state.active_player_id(), 1 - controller);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(e);
    pass_priority_round(e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    end_active_turn(e, 1 - controller);
    assert_eq!(e.state.active_player_id(), controller);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
}

fn assert_no_rebound_trigger(e: &GameEngine, card_id: &str) {
    assert!(
        e.state
            .stack
            .iter()
            .all(|item| !(item.is_triggered && item.card_id == card_id)),
        "{card_id}: no delayed Rebound trigger remains"
    );
    assert!(
        e.state.pending_resolution.is_none(),
        "{card_id}: no Rebound offer is pending"
    );
}

fn accept_rebound_cast_modal(
    e: &mut GameEngine,
    controller: i32,
    card_id: &str,
    selected_modes: Vec<(u32, Vec<TargetRef>)>,
) -> u32 {
    pass_until_choice(e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Rebound offer is pending");
    assert_eq!(pending.deciding_player, controller);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    let prompt_id = pending.resolution_prompt_id.get();
    let object_id = pending.presentation.candidates[0];
    let generation = e.state.zone_change_generation[&object_id];
    assert_eq!(e.state.objects[&object_id].card_id, card_id);
    let action = e.initial_response_batch().legal_by_player[&controller]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == object_id)
        .cloned()
        .expect("current free Rebound cast offer");
    assert_eq!(action.source_zone, rv1::CastSourceZone::Exile as i32);
    assert_eq!(action.cast_method, rv1::CastMethod::Permission as i32);
    assert_eq!(action.cost, "", "Rebound waives the mana cost");
    let announcement = rv1::SpellCastAnnouncement {
        source: Some(exile_cast_source(object_id, generation)),
        face_index: action.face_index,
        cast_method: action.cast_method,
        casting_permission_id: action.casting_permission_id,
        selected_modes: selected_modes
            .into_iter()
            .map(|(mode_index, targets)| SelectedSpellMode {
                mode_index,
                targets,
            })
            .collect(),
        ..Default::default()
    };
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: prompt_id,
                decision: ResolutionChoiceDecision::CastSpell as i32,
                spell_cast_announcement: Some(announcement),
                ..Default::default()
            })),
        },
    )
    .expect("accept the free Rebound offer");
    let pending_cast = e
        .state
        .pending_spell_cast
        .as_ref()
        .expect("accepted Rebound cast awaits payment commit");
    assert!(pending_cast.resolution_time_offer);
    let transaction_id = pending_cast.transaction_id;
    let revision = e.state.command_index;
    let preview = e.preview_payment_scenario(
        controller,
        &rv1::PreviewPayment {
            transaction_id,
            revision,
            commit_spell_cast: Some(rv1::CommitSpellCast {
                transaction_id,
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    assert!(preview.valid && preview.complete, "{preview:?}");
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::CommitSpellCast(rv1::CommitSpellCast {
                transaction_id,
                payment: preview.selection,
                restricted_mana: preview.restricted_mana,
            })),
        },
    )
    .expect("commit the free Rebound cast");
    assert!(e.state.pending_spell_cast.is_none());
    assert!(e.state.pending_resolution.is_none());
    object_id
}

fn decline_rebound_offer(e: &mut GameEngine, controller: i32) {
    pass_until_choice(e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Rebound offer is pending");
    assert_eq!(pending.deciding_player, controller);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    let prompt_id = pending.resolution_prompt_id.get();
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: prompt_id,
                decision: ResolutionChoiceDecision::Decline as i32,
                ..Default::default()
            })),
        },
    )
    .expect("decline the optional Rebound cast");
    assert!(e.state.pending_resolution.is_none());
}

fn accept_cascade_cast(e: &mut GameEngine, controller: i32, found: u32) {
    pass_until_choice(e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Cascade offer is pending");
    assert_eq!(pending.deciding_player, controller);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    assert_eq!(pending.presentation.candidates, [found]);
    let prompt = pending.resolution_prompt_id.get();
    let generation = e.state.zone_change_generation[&found];
    let action = e.initial_response_batch().legal_by_player[&controller]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == found)
        .cloned()
        .expect("Cascade publishes the qualifying free cast");
    let announcement = rv1::CastSpell {
        source: Some(exile_cast_source(found, generation)),
        face_index: action.face_index,
        cast_method: action.cast_method,
        casting_permission_id: action.casting_permission_id,
        ..Default::default()
    };
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: prompt,
                decision: ResolutionChoiceDecision::CastSpell as i32,
                cast_spell: Some(announcement),
                ..Default::default()
            })),
        },
    )
    .expect("cast the cascaded card for free");
}

fn decline_cascade_cast(e: &mut GameEngine, controller: i32) {
    pass_until_choice(e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Cascade offer is pending");
    assert_eq!(pending.deciding_player, controller);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    semantic::accepted(
        e,
        controller,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else {
        m.g -= 1;
    }
    m
}

// ============================================================================
// Family 01: counter/card-selection modal trio
// ============================================================================

#[test]
fn q187_canary_counter_modal_simplest_soul_read() {
    let mut e = engine(187_010_001);
    let card_oid = inject_card_into_hand(&mut e, 0, "soul_read");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 3));
    let hand_before_cast = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let slot = hand_index_for_card(&e, 0, "soul_read");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(1, vec![])]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{3}}{{U}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before_cast + 1,
        "spell left hand (-1) and drew two (+2)"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 2,
        "two cards drawn privately"
    );
    assert_eq!(e.state.objects[&card_oid].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);
}

#[test]
fn q187_canary_counter_modal_hardest_supreme_will() {
    let mut e = engine(187_011_001);
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "island", "forest"],
    );
    let card_oid = inject_card_into_hand(&mut e, 0, "supreme_will");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let hand_before_cast = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let draws_before = e.state.turn_history.current.player(0).cards_drawn;
    let slot = hand_index_for_card(&e, 0, "supreme_will");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(1, vec![])]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{2}}{{U}}");
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("private top-four look");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (1, 1));
    assert_eq!(choice.candidate_object_ids, top);
    assert!(choice.public_reveal.is_none(), "look is private");
    let selected = answer_choice(&mut e, 0, vec![top[2]]);
    assert_private_look_batch(&batch, &["Storm Crow", "Grizzly Bears", "Island", "Forest"]);
    assert_private_look_batch(
        &selected,
        &["Storm Crow", "Grizzly Bears", "Island", "Forest"],
    );
    let order_choice = find_resolution_choice(&selected).expect("order the rest on bottom");
    assert_eq!(order_choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(
        order_choice
            .candidate_object_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>(),
        [top[0], top[1], top[3]].into_iter().collect::<HashSet<_>>(),
        "only the other three looked-at cards remain"
    );
    answer_choice(&mut e, 0, vec![top[3], top[0], top[1]]);
    assert_eq!(
        e.state.objects[&top[2]].zone,
        Zone::Hand,
        "the chosen card goes to hand"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before_cast,
        "spell left hand and exactly one card entered"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "three of the four looked-at cards return to the library bottom"
    );
    let lib: Vec<u32> = e.state.players[0].library.iter().copied().collect();
    assert_eq!(
        &lib[lib.len() - 3..],
        &[top[3], top[0], top[1]],
        "the rest are on the bottom in the chosen order"
    );
    for oid in [top[0], top[1], top[3]] {
        assert_eq!(e.state.objects[&oid].zone, Zone::Library);
    }
    assert_eq!(
        e.state.turn_history.current.player(0).cards_drawn,
        draws_before,
        "looking at cards is not drawing (CR 121.5)"
    );
    assert_eq!(e.state.objects[&card_oid].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());

    // Short library: only the two available cards are looked at.
    let mut e = engine(187_011_002);
    let short = replace_library(&mut e, 0, &["opt", "forest"]);
    let _card = inject_card_into_hand(&mut e, 0, "supreme_will");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "supreme_will");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(1, vec![])]));
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("short private look");
    assert_eq!(choice.candidate_object_ids, short);
    let selected = answer_choice(&mut e, 0, vec![short[0]]);
    if find_resolution_choice(&selected).is_some() {
        answer_choice(&mut e, 0, vec![short[1]]);
    }
    assert_eq!(e.state.objects[&short[0]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&short[1]].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.len(), 1);
}

#[test]
fn q187_counter_modal_confounding_riddle_and_exact_costs() {
    let mut e = engine(187_012_001);
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "island", "forest"],
    );
    let card_oid = inject_card_into_hand(&mut e, 0, "confounding_riddle");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let hand_before_cast = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let draws_before = e.state.turn_history.current.player(0).cards_drawn;
    let slot = hand_index_for_card(&e, 0, "confounding_riddle");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(0, vec![])]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{2}}{{U}}");
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("private top-four look");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (1, 1));
    assert_eq!(choice.candidate_object_ids, top);
    assert!(choice.public_reveal.is_none(), "look is private");
    let selected = answer_choice(&mut e, 0, vec![top[1]]);
    assert_private_look_batch(&batch, &["Storm Crow", "Grizzly Bears", "Island", "Forest"]);
    assert_private_look_batch(
        &selected,
        &["Storm Crow", "Grizzly Bears", "Island", "Forest"],
    );
    let rest_choice = find_resolution_choice(&selected).expect("order the rest into graveyard");
    assert_eq!(
        rest_choice
            .candidate_object_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>(),
        [top[0], top[2], top[3]].into_iter().collect::<HashSet<_>>()
    );
    answer_choice(&mut e, 0, vec![top[3], top[0], top[2]]);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Hand);
    for binned in [top[0], top[2], top[3]] {
        assert_eq!(
            e.state.objects[&binned].zone,
            Zone::Graveyard,
            "the rest goes to the graveyard"
        );
    }
    assert_eq!(e.state.players[0].hand.len(), hand_before_cast);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 4,
        "exactly the top four cards left the library"
    );
    assert_eq!(
        e.state.turn_history.current.player(0).cards_drawn,
        draws_before,
        "looking at cards is not drawing (CR 121.5)"
    );
    assert_eq!(e.state.objects[&card_oid].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());

    // Short-library clamping: only two cards exist to look at.
    let mut e = engine(187_012_002);
    let short = replace_library(&mut e, 0, &["opt", "forest"]);
    let _card = inject_card_into_hand(&mut e, 0, "confounding_riddle");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "confounding_riddle");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(0, vec![])]));
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("short private look");
    assert_eq!(choice.candidate_object_ids, short);
    let selected = answer_choice(&mut e, 0, vec![short[0]]);
    if find_resolution_choice(&selected).is_some() {
        answer_choice(&mut e, 0, vec![short[1]]);
    }
    assert_eq!(e.state.objects[&short[0]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&short[1]].zone, Zone::Graveyard);
}

#[test]
fn q187_counter_modal_soft_counters_pay_or_decline_and_stale_targets() {
    for (index, (card, mode_index, cost, payment)) in [
        ("soul_read", 0u32, mana(0, 1, 0, 0, 0, 3), 4u32),
        ("supreme_will", 0, mana(0, 1, 0, 0, 0, 2), 3),
        ("confounding_riddle", 1, mana(0, 1, 0, 0, 0, 2), 4),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(187_013_000 + index as u64 * 10);
        let p1_library = e.state.players[1].library.len();
        let p1_hand = e.state.players[1].hand.len();
        let p0_library = e.state.players[0].library.len();
        let p0_hand = e.state.players[0].hand.len();
        cast_soft_counter_over_bolt(&mut e, card, mode_index, cost, payment, false);
        // The spell left its caster's hand and went to the graveyard; the unchosen mode did not
        // draw or look at cards.
        assert_eq!(e.state.players[1].hand.len(), p1_hand, "{card}");
        assert_eq!(e.state.players[1].library.len(), p1_library, "{card}");
        assert_eq!(
            e.state.players[0].hand.len(),
            p0_hand,
            "{card}: injected Bolt left hand"
        );
        assert_eq!(
            e.state.players[0].library.len(),
            p0_library,
            "{card}: counter mode never draws or looks"
        );

        let mut e = engine(187_013_001 + index as u64 * 10);
        let pay_library = e.state.players[1].library.len();
        let pay_p1_hand = e.state.players[1].hand.len();
        let pay_p0_library = e.state.players[0].library.len();
        let pay_p0_hand = e.state.players[0].hand.len();
        let (paid_card, _bolt) =
            cast_soft_counter_over_bolt(&mut e, card, mode_index, cost, payment, true);
        assert_eq!(
            e.state.objects[&paid_card].zone,
            Zone::Graveyard,
            "{card}: paid counter resolves normally to its owner's graveyard"
        );
        assert_eq!(
            e.state.players[0]
                .graveyard
                .iter()
                .filter(|oid| {
                    e.state.objects.get(oid).map(|o| o.card_id.as_str()) == Some("lightning_bolt")
                })
                .count(),
            1,
            "{card}: the paid-for targeted spell resolved to the graveyard"
        );
        assert_eq!(e.state.players[1].hand.len(), pay_p1_hand, "{card}");
        assert_eq!(e.state.players[1].library.len(), pay_library, "{card}");
        assert_eq!(e.state.players[0].hand.len(), pay_p0_hand, "{card}");
        assert_eq!(
            e.state.players[0].library.len(),
            pay_p0_library,
            "{card}: paid counter mode never uses the unchosen draw/look mode"
        );

        let mut e = engine(187_013_002 + index as u64 * 10);
        let library_before = e.state.players[1].library.len();
        let p1_hand_before = e.state.players[1].hand.len();
        let p0_library_before = e.state.players[0].library.len();
        let p0_hand_before = e.state.players[0].hand.len();
        stale_counter_over_bolt(&mut e, card, mode_index, cost);
        assert_eq!(e.state.players[1].hand.len(), p1_hand_before, "{card}");
        assert_eq!(e.state.players[1].library.len(), library_before, "{card}");
        assert_eq!(
            e.state.players[0].hand.len(),
            p0_hand_before,
            "{card}: injected Bolt and Counterspell left hand"
        );
        assert_eq!(
            e.state.players[0].library.len(),
            p0_library_before,
            "{card}: stale target skips the unchosen draw/look mode"
        );
        assert_eq!(e.state.players[0].life, 20, "{card}");
        assert_eq!(e.state.players[1].life, 20, "{card}");
    }
}

#[test]
fn q187_counter_modal_rejects_illegal_and_missing_targets() {
    for card in ["soul_read", "supreme_will"] {
        let mut e = engine(187_014_001);
        let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        expect_modal_rejected(
            &mut e,
            card,
            mana(0, 1, 0, 0, 0, 3),
            vec![(0, permanent_target(bear))],
        );
    }
    let mut e = engine(187_014_002);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "confounding_riddle",
        mana(0, 1, 0, 0, 0, 2),
        vec![(1, permanent_target(bear))],
    );
    for (card, cost) in [
        ("soul_read", mana(0, 1, 0, 0, 0, 3)),
        ("supreme_will", mana(0, 1, 0, 0, 0, 2)),
    ] {
        let mut e = engine(187_014_003);
        expect_modal_rejected(&mut e, card, cost, vec![(0, vec![])]);
    }
    let mut e = engine(187_014_004);
    expect_modal_rejected(
        &mut e,
        "confounding_riddle",
        mana(0, 1, 0, 0, 0, 2),
        vec![(1, vec![])],
    );
    for (card, payment) in [
        ("soul_read", mana(0, 1, 0, 0, 0, 3)),
        ("supreme_will", mana(0, 1, 0, 0, 0, 2)),
        ("confounding_riddle", mana(0, 1, 0, 0, 0, 2)),
    ] {
        expect_modal_rejections(187_014_010, card, payment, vec![vec![]]);
    }
}

// ============================================================================
// Family 02: five charms
// ============================================================================

#[test]
fn q187_canary_charms_simplest_crosis_charm() {
    // Mode 0: bounce target permanent (including a land), leaving other permanents untouched.
    let mut e = engine(187_020_001);
    let land = inject_permanent_on_battlefield(&mut e, 1, "island");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let enemy_hand = e.state.players[1].hand.len();
    let card = cast_modal_card(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(0, permanent_target(land))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&land].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&land));
    assert_eq!(e.state.players[1].hand.len(), enemy_hand + 1);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Mode 1: destroy nonblack creature; regeneration cannot replace this destruction.
    let mut e = engine(187_020_002);
    let green = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state
        .objects
        .get_mut(&green)
        .expect("green")
        .regeneration_shields = 1;
    let black = inject_creature_with_stats(&mut e, 1, "gavony_unhallowed", 2, 4);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let card = cast_modal_card(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(1, permanent_target(green))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&green].zone,
        Zone::Graveyard,
        "destroy without regeneration"
    );
    assert_eq!(e.state.objects[&black].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Colorless is nonblack, so the nonblack creature mode can destroy an artifact creature.
    let mut e = engine(187_020_004);
    let colorless = inject_creature_with_stats(&mut e, 1, "ornithopter", 0, 2);
    cast_modal_card(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(1, permanent_target(colorless))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&colorless].zone, Zone::Graveyard);

    // Mode 2: destroy target artifact.
    let mut e = engine(187_020_003);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(2, permanent_target(artifact))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

#[test]
fn q187_canary_charms_hardest_izzet_charm() {
    // Mode 0: counter a noncreature spell unless its controller pays {2}; both outcomes.
    for (offset, pay) in [(0u64, false), (1, true)] {
        let mut e = engine(187_021_000 + offset);
        let (card, _bolt) =
            cast_soft_counter_over_bolt(&mut e, "izzet_charm", 0, mana(0, 1, 0, 1, 0, 0), 2, pay);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert_eq!(e.state.players[1].hand.len(), 7);
        assert_eq!(e.state.players[1].library.len(), 13);
    }
    // Mode 0 rejects a creature spell (noncreature filter).
    let mut e = engine(187_021_002);
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(bear_slot, vec![]));
    let bear_spell = e.state.stack.last().expect("creature spell").id;
    expect_modal_rejected(
        &mut e,
        "izzet_charm",
        mana(0, 1, 0, 1, 0, 0),
        vec![(0, spell_target(bear_spell))],
    );

    // Mode 1: 2 damage to target creature; 2/2 dies, 3/3 survives with 2 marked damage.
    let mut e = engine(187_021_003);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let large = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let card = cast_modal_card(
        &mut e,
        "izzet_charm",
        mana(0, 1, 0, 1, 0, 0),
        vec![(1, permanent_target(small))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&small].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&large].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&large].damage, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_021_004);
    let large = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    cast_modal_card(
        &mut e,
        "izzet_charm",
        mana(0, 1, 0, 1, 0, 0),
        vec![(1, permanent_target(large))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&large].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&large].damage, 2);

    // Mode 2: draw two cards, then discard two cards while resolving (pinned 2020-08-07 ruling).
    let mut e = engine(187_021_005);
    clear_hand_to_library(&mut e, 0);
    let top = seat_on_top(&mut e, 0, &["opt", "forest"]);
    let card = inject_card_into_hand(&mut e, 0, "izzet_charm");
    give_mana(&mut e, 0, mana(0, 1, 0, 1, 0, 0));
    let hand_before_cast = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let draws_before = e.state.turn_history.current.player(0).cards_drawn;
    let slot = hand_index_for_card(&e, 0, "izzet_charm");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(2, vec![])]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{U}}{{R}}");
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("discard-two prompt");
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (2, 2));
    assert_eq!(choice.candidate_object_ids.len(), 2);
    for oid in &top {
        assert!(choice.candidate_object_ids.contains(oid));
        assert_eq!(e.state.objects[oid].zone, Zone::Hand);
    }
    assert_eq!(
        e.state.turn_history.current.player(0).cards_drawn,
        draws_before + 2,
        "two cards were drawn before the discard prompt"
    );
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
            .is_err(),
        "Izzet Charm requires discarding exactly two cards"
    );
    semantic::accepted(&mut e, 0, &submit_resolution_choice(top.clone()));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before_cast - 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q187_charms_darigaaz_and_esper_modes() {
    // Darigaaz's Charm mode 0: return target creature card from your own graveyard.
    let mut e = engine(187_022_001);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let enemy_bear = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let enemy_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(0, graveyard_target(bear))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&bear));
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enemy_bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enemy_creature].zone, Zone::Battlefield);
    assert_eq!(
        (
            e.effective_power(enemy_creature),
            e.effective_toughness(enemy_creature)
        ),
        (Some(2), Some(2)),
        "unchosen pump mode did not apply"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "unchosen damage mode did not apply"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Mode 1: 3 damage to any target (player and creature), rejecting a noncreature artifact.
    let mut e = engine(187_022_002);
    let card = cast_modal_card(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(1, player_target(1))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_022_003);
    let large = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_modal_card(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(1, permanent_target(large))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&large].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&large].damage, 3);
    assert_eq!(e.state.objects[&small].zone, Zone::Battlefield);
    let mut e = engine(187_022_004);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    expect_modal_rejected(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(1, permanent_target(artifact))],
    );

    // Mode 2: target creature gets +3/+3 until end of turn and reverts in cleanup.
    let mut e = engine(187_022_005);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_modal_card(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(2, permanent_target(bear))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(5), Some(5))
    );
    assert_eq!(
        (e.effective_power(enemy), e.effective_toughness(enemy)),
        (Some(2), Some(2))
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "the +3/+3 expires in cleanup"
    );

    // Esper Charm mode 0: destroy target enchantment only.
    let mut e = engine(187_022_006);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let hand_before = e.state.players[0].hand.len();
    let card = cast_modal_card(
        &mut e,
        "esper_charm",
        mana(1, 1, 1, 0, 0, 0),
        vec![(0, permanent_target(enchantment))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Esper Charm mode 1: draw two cards.
    let mut e = engine(187_022_007);
    clear_hand_to_library(&mut e, 0);
    let top = seat_on_top(&mut e, 0, &["opt", "forest"]);
    let card = inject_card_into_hand(&mut e, 0, "esper_charm");
    give_mana(&mut e, 0, mana(1, 1, 1, 0, 0, 0));
    let hand_before_cast = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let slot = hand_index_for_card(&e, 0, "esper_charm");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(1, vec![])]));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{W}}{{U}}{{B}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before_cast + 1);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert!(e.state.players[0].hand.contains(&top[1]));
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);

    // Esper Charm mode 2: target player discards two cards; the affected player chooses.
    let mut e = engine(187_022_008);
    clear_hand_to_library(&mut e, 1);
    let first = inject_card_into_hand(&mut e, 1, "forest");
    let second = inject_card_into_hand(&mut e, 1, "island");
    let kept = inject_card_into_hand(&mut e, 1, "mountain");
    let card = cast_modal_card(
        &mut e,
        "esper_charm",
        mana(1, 1, 1, 0, 0, 0),
        vec![(2, player_target(1))],
    );
    let p0_hand_after_cast = e.state.players[0].hand.len();
    let p0_library_after_cast = e.state.players[0].library.len();
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("discard-two choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!(choice.deciding_player_id, 1);
    assert_eq!((choice.min, choice.max), (2, 2));
    assert_eq!(
        choice
            .candidate_object_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>(),
        [first, second, kept].into_iter().collect::<HashSet<_>>()
    );
    semantic::accepted(&mut e, 1, &submit_resolution_choice(vec![first, second]));
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&kept].zone, Zone::Hand);
    assert_eq!(e.state.players[1].hand.len(), 1);
    assert_eq!(e.state.players[0].hand.len(), p0_hand_after_cast);
    assert_eq!(
        e.state.players[0].library.len(),
        p0_library_after_cast,
        "unchosen draw mode did not draw"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());

    // Target player can also be the caster; the caster chooses their own discards.
    let mut e = engine(187_022_009);
    clear_hand_to_library(&mut e, 0);
    let a = inject_card_into_hand(&mut e, 0, "forest");
    let b = inject_card_into_hand(&mut e, 0, "island");
    let _card = inject_card_into_hand(&mut e, 0, "esper_charm");
    give_mana(&mut e, 0, mana(1, 1, 1, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "esper_charm");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(slot, vec![(2, player_target(0))]),
    );
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("self discard choice");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (2, 2));
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![a, b]));
    assert_eq!(e.state.objects[&a].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&b].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), 0);
}

#[test]
fn q187_charms_sultai_modes_and_monocolored_ruling() {
    // Mode 0: destroy target monocolored creature; colorless and multicolor are not monocolored.
    let mut e = engine(187_023_001);
    let mono = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let colorless = inject_creature_with_stats(&mut e, 1, "ornithopter", 0, 2);
    let multicolor = inject_creature_with_stats(&mut e, 1, "azorius_first-wing", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![(0, permanent_target(mono))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&mono].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&colorless].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&multicolor].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[0].library.len(), 13);

    let mut e = engine(187_023_002);
    let colorless = inject_creature_with_stats(&mut e, 1, "ornithopter", 0, 2);
    expect_modal_rejected(
        &mut e,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![(0, permanent_target(colorless))],
    );
    let mut e = engine(187_023_003);
    let multicolor = inject_creature_with_stats(&mut e, 1, "azorius_first-wing", 2, 2);
    expect_modal_rejected(
        &mut e,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![(0, permanent_target(multicolor))],
    );

    // Mode 1: destroy target artifact or enchantment.
    for (offset, target) in [(0u64, "bonesplitter"), (1, "honor_of_the_pure")] {
        let mut e = engine(187_023_004 + offset);
        let permanent = inject_permanent_on_battlefield(&mut e, 1, target);
        let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        cast_modal_card(
            &mut e,
            "sultai_charm",
            mana(0, 1, 1, 0, 1, 0),
            vec![(1, permanent_target(permanent))],
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&permanent].zone,
            Zone::Graveyard,
            "{target}"
        );
        assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    }
    let mut e = engine(187_023_006);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![(1, permanent_target(creature))],
    );

    // Mode 2: draw two cards, then discard one card while resolving.
    let mut e = engine(187_023_007);
    clear_hand_to_library(&mut e, 0);
    let top = seat_on_top(&mut e, 0, &["opt", "forest"]);
    let card = inject_card_into_hand(&mut e, 0, "sultai_charm");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 1, 0));
    let hand_before_cast = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let draws_before = e.state.turn_history.current.player(0).cards_drawn;
    let slot = hand_index_for_card(&e, 0, "sultai_charm");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(2, vec![])]));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{B}}{{G}}{{U}}"
    );
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("discard-one prompt");
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (1, 1));
    assert_eq!(choice.candidate_object_ids.len(), 2);
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(top.clone()))
            .is_err(),
        "Sultai Charm requires discarding exactly one card"
    );
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![top[0]]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before_cast);
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(
        e.state.turn_history.current.player(0).cards_drawn,
        draws_before + 2
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q187_charms_target_legality_and_stale_targets() {
    // Crosis's Charm mode 0/1/2 stale targets and illegal targets.
    let mut e = engine(187_024_001);
    let land = inject_permanent_on_battlefield(&mut e, 1, "island");
    let card = cast_modal_card(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(0, permanent_target(land))],
    );
    move_permanent_to_graveyard(&mut e, 1, land);
    let hand_before = e.state.players[1].hand.len();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[1].hand.len(),
        hand_before,
        "stale bounce fizzles"
    );
    let mut e = engine(187_024_002);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(1, permanent_target(bear))],
    );
    move_permanent_to_graveyard(&mut e, 1, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_024_003);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let card = cast_modal_card(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(2, permanent_target(artifact))],
    );
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_024_004);
    let black = inject_creature_with_stats(&mut e, 1, "gavony_unhallowed", 2, 4);
    expect_modal_rejected(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(1, permanent_target(black))],
    );
    let mut e = engine(187_024_005);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![(2, permanent_target(creature))],
    );

    // Darigaaz's Charm stale modes and illegal targets.
    let mut e = engine(187_024_006);
    let gy_bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let card = cast_modal_card(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(0, graveyard_target(gy_bear))],
    );
    move_graveyard_card_to_exile(&mut e, 0, gy_bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), 7, "stale return fizzles");
    let mut e = engine(187_024_007);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(1, permanent_target(bear))],
    );
    move_permanent_to_graveyard(&mut e, 1, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].life, 20);
    let mut e = engine(187_024_008);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(2, permanent_target(bear))],
    );
    move_permanent_to_graveyard(&mut e, 0, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_024_009);
    let enemy_bear = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    expect_modal_rejected(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(0, graveyard_target(enemy_bear))],
    );
    let mut e = engine(187_024_010);
    let instant = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    expect_modal_rejected(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(0, graveyard_target(instant))],
    );
    let mut e = engine(187_024_011);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    expect_modal_rejected(
        &mut e,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![(2, permanent_target(artifact))],
    );

    // Esper Charm mode 0 stale target and illegal target; player target has no stale path.
    let mut e = engine(187_024_012);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let card = cast_modal_card(
        &mut e,
        "esper_charm",
        mana(1, 1, 1, 0, 0, 0),
        vec![(0, permanent_target(enchantment))],
    );
    move_permanent_to_graveyard(&mut e, 1, enchantment);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before);
    let mut e = engine(187_024_013);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    expect_modal_rejected(
        &mut e,
        "esper_charm",
        mana(1, 1, 1, 0, 0, 0),
        vec![(0, permanent_target(artifact))],
    );

    // Izzet Charm stale counter and damage targets; illegal creature counter and player damage.
    let mut e = engine(187_024_014);
    let (card, _bolt) = stale_counter_over_bolt(&mut e, "izzet_charm", 0, mana(0, 1, 0, 1, 0, 0));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);
    let mut e = engine(187_024_015);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "izzet_charm",
        mana(0, 1, 0, 1, 0, 0),
        vec![(1, permanent_target(bear))],
    );
    move_permanent_to_graveyard(&mut e, 1, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_024_016);
    expect_modal_rejected(
        &mut e,
        "izzet_charm",
        mana(0, 1, 0, 1, 0, 0),
        vec![(1, player_target(1))],
    );

    // Sultai Charm stale modes and illegal targets.
    let mut e = engine(187_024_017);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![(0, permanent_target(bear))],
    );
    move_permanent_to_graveyard(&mut e, 1, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_024_018);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let card = cast_modal_card(
        &mut e,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![(1, permanent_target(artifact))],
    );
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    let mut e = engine(187_024_019);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![(1, permanent_target(creature))],
    );

    // Zero-mode and missing-target rejections for every modal mode that targets.
    expect_modal_rejections(
        187_024_100,
        "crosiss_charm",
        mana(0, 1, 1, 1, 0, 0),
        vec![
            vec![],
            vec![(0, vec![])],
            vec![(1, vec![])],
            vec![(2, vec![])],
        ],
    );
    expect_modal_rejections(
        187_024_110,
        "darigaazs_charm",
        mana(0, 0, 1, 1, 1, 0),
        vec![
            vec![],
            vec![(0, vec![])],
            vec![(1, vec![])],
            vec![(2, vec![])],
        ],
    );
    expect_modal_rejections(
        187_024_120,
        "esper_charm",
        mana(1, 1, 1, 0, 0, 0),
        vec![vec![], vec![(0, vec![])], vec![(2, vec![])]],
    );
    expect_modal_rejections(
        187_024_130,
        "izzet_charm",
        mana(0, 1, 0, 1, 0, 0),
        vec![vec![], vec![(0, vec![])], vec![(1, vec![])]],
    );
    expect_modal_rejections(
        187_024_140,
        "sultai_charm",
        mana(0, 1, 1, 0, 1, 0),
        vec![vec![], vec![(0, vec![])], vec![(1, vec![])]],
    );
}

// ============================================================================
// Family 03: Rebound spells
// ============================================================================

#[test]
fn q187_canary_rebound_simplest_fantastic_elasticity() {
    let mut e = engine(187_030_001);
    let bounce_target = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let gy_target = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let gy_bystander = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let card_oid = inject_card_into_hand(&mut e, 0, "fantastic_elasticity");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "fantastic_elasticity");
    let p0_hand_before = e.state.players[0].hand.len();
    let p1_hand_before = e.state.players[1].hand.len();
    let p0_library_before = e.state.players[0].library.len();
    let p1_library_before = e.state.players[1].library.len();
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(slot, vec![(0, permanent_target(bounce_target))]),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{2}}{{U}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bounce_target].zone, Zone::Hand);
    assert!(
        e.state.players[1].hand.contains(&bounce_target),
        "the bounced permanent returns to its owner's hand"
    );
    assert!(
        !e.state.players[0].hand.contains(&bounce_target),
        "the controller of the spell does not gain the bounced permanent"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        p0_hand_before - 1,
        "the spell left its caster's hand"
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before + 1,
        "the owner gained exactly the bounced permanent"
    );
    assert_eq!(e.state.players[0].library.len(), p0_library_before);
    assert_eq!(e.state.players[1].library.len(), p1_library_before);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Exile,
        "a hand-cast resolving spell is exiled by Rebound"
    );
    assert_eq!(e.state.objects[&gy_target].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&gy_bystander].zone, Zone::Graveyard);

    advance_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.stack.len(), 1, "one deferred Rebound trigger");
    assert!(e.state.stack[0].is_triggered);
    let recast = accept_rebound_cast_modal(
        &mut e,
        0,
        "fantastic_elasticity",
        vec![(1, graveyard_target(gy_target))],
    );
    assert_eq!(recast, card_oid);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "Rebound cast is free");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&gy_target].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&gy_target));
    assert_eq!(e.state.objects[&gy_bystander].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand.len(),
        p0_hand_before,
        "the returned instant replaces the original hand spell"
    );
    assert_eq!(e.state.players[0].library.len(), p0_library_before);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Graveyard,
        "a spell cast from exile does not rebound again"
    );
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q187_canary_rebound_hardest_into_the_time_vortex() {
    let mut e = engine(187_031_001);
    let cohort = seat_on_top(
        &mut e,
        0,
        &["island", "bituminous_blast", "grizzly_bears", "opt"],
    );
    let library_before = e.state.players[0].library.len();
    let card_oid = inject_card_into_hand(&mut e, 0, "into_the_time_vortex");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    let slot = hand_index_for_card(&e, 0, "into_the_time_vortex");
    let p0_hand_before = e.state.players[0].hand.len();
    let p1_hand_before = e.state.players[1].hand.len();
    let p1_library_before = e.state.players[1].library.len();
    let p0_graveyard_before = e.state.players[0].graveyard.len();
    let p1_graveyard_before = e.state.players[1].graveyard.len();
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{4}}{{R}}");
    assert_eq!(
        e.state.stack.len(),
        2,
        "spell plus Cascade trigger on the stack"
    );
    let cascade = e
        .state
        .stack
        .iter()
        .find(|item| item.triggered_ability.is_some())
        .expect("Cascade trigger is separate from the spell");
    assert_eq!(
        cascade.triggered_ability.as_ref().expect("trigger").effect,
        [tricerules_cards::primitives::SpellEffectKind::Cascade {
            source_mana_value: 5
        }],
        "CR 702.85a: cascade compares the printed mana value 5"
    );
    let batch = pass_until_choice(&mut e);
    let revealed: HashSet<u32> = batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(rv1::ruled_event::Ev::CardsRevealed(reveal)) => Some(
                reveal
                    .cards
                    .iter()
                    .map(|card| card.object_id)
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .flatten()
        .collect();
    for (oid, label) in [
        (cohort[0], "island: land is skipped by cascade"),
        (
            cohort[1],
            "Bituminous Blast: mana value 5 is not less than 5",
        ),
        (
            cohort[2],
            "Grizzly Bears: mana value 2 is the first legal hit",
        ),
    ] {
        assert_eq!(
            e.state.objects[&oid].zone,
            Zone::Exile,
            "{label}; cascade exiles the prefix face up"
        );
        assert!(!e.state.objects[&oid].face_down, "{label}: face up");
        assert!(
            revealed.contains(&oid),
            "{label}: cascade publicly reveals the exiled prefix"
        );
    }
    assert!(
        e.state
            .stack
            .iter()
            .any(|item| item.card_id == "into_the_time_vortex" && !item.is_triggered),
        "Cascade resolves above and before the spell, which is still on the stack"
    );
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Cascade offers the qualifying card");
    assert_eq!(offer.presentation.choice_kind, ChoiceKind::SpecialCast);
    assert_eq!(offer.presentation.candidates, [cohort[2]]);
    accept_cascade_cast(&mut e, 0, cohort[2]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&cohort[2]].zone, Zone::Battlefield);
    assert_eq!(
        (
            e.effective_power(cohort[2]),
            e.effective_toughness(cohort[2])
        ),
        (Some(2), Some(2)),
        "the cascaded Grizzly Bears enters with its printed body"
    );
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Exile,
        "the spell resolves into exile for Rebound"
    );
    let uncast: HashSet<u32> = e.state.players[0]
        .library
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect();
    assert_eq!(
        uncast,
        HashSet::from([cohort[0], cohort[1]]),
        "the uncast exiled prefix is put on the bottom"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "only the cascaded creature left the library"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "the cascaded cast is free");
    assert_eq!(e.state.players[0].hand.len(), p0_hand_before - 1);
    assert_eq!(e.state.players[1].hand.len(), p1_hand_before);
    assert_eq!(e.state.players[1].library.len(), p1_library_before);
    assert_eq!(e.state.players[0].graveyard.len(), p0_graveyard_before);
    assert_eq!(e.state.players[1].graveyard.len(), p1_graveyard_before);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    let recast_top = seat_on_top(&mut e, 0, &["opt"]);
    advance_to_next_own_upkeep(&mut e, 0);
    assert!(e.state.stack.iter().any(|item| item.is_triggered));
    let p0_hand_recast = e.state.players[0].hand.len();
    let p1_hand_recast = e.state.players[1].hand.len();
    let p0_library_recast = e.state.players[0].library.len();
    let p1_library_recast = e.state.players[1].library.len();
    let p0_gy_recast = e.state.players[0].graveyard.len();
    let p1_gy_recast = e.state.players[1].graveyard.len();
    let recast = accept_rebound_cast_modal(&mut e, 0, "into_the_time_vortex", vec![]);
    assert_eq!(recast, card_oid);
    let batch = pass_until_choice(&mut e);
    assert!(
        e.state
            .stack
            .iter()
            .any(|item| item.card_id == "into_the_time_vortex" && !item.is_triggered),
        "the rebound cast still waits below its resolving Cascade trigger"
    );
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the rebound cast cascades again");
    assert_eq!(offer.presentation.choice_kind, ChoiceKind::SpecialCast);
    assert_eq!(offer.presentation.candidates, [recast_top[0]]);
    let _ = batch;
    decline_cascade_cast(&mut e, 0);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card_oid].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&recast_top[0]].zone,
        Zone::Library,
        "the declined card is put back on the bottom"
    );
    assert_eq!(e.state.players[0].library.back(), Some(&recast_top[0]));
    assert_eq!(e.state.players[0].hand.len(), p0_hand_recast);
    assert_eq!(e.state.players[1].hand.len(), p1_hand_recast);
    assert_eq!(e.state.players[0].library.len(), p0_library_recast);
    assert_eq!(e.state.players[1].library.len(), p1_library_recast);
    assert_eq!(e.state.players[0].graveyard.len(), p0_gy_recast + 1);
    assert_eq!(e.state.players[1].graveyard.len(), p1_gy_recast);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q187_rebound_fantastic_elasticity_restrictions_and_decline() {
    // Mode 0 rejects a land; mode 1 rejects creature cards and opponent graveyard cards.
    let mut e = engine(187_032_001);
    let land = inject_permanent_on_battlefield(&mut e, 1, "island");
    expect_modal_rejected(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(0, permanent_target(land))],
    );
    let mut e = engine(187_032_002);
    let gy_creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    expect_modal_rejected(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(1, graveyard_target(gy_creature))],
    );
    let mut e = engine(187_032_003);
    let enemy_bolt = inject_graveyard_card(&mut e, 1, "lightning_bolt");
    expect_modal_rejected(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(1, graveyard_target(enemy_bolt))],
    );
    let mut e = engine(187_032_004);
    expect_modal_rejected(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(0, vec![])],
    );

    // Stale targets fizzle without Rebound and leave no delayed trigger at the next upkeep.
    let mut e = engine(187_032_005);
    let target = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let p0_hand = e.state.players[0].hand.len();
    let p1_hand = e.state.players[1].hand.len();
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let card = cast_modal_card(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(0, permanent_target(target))],
    );
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "a fizzled hand cast does not rebound"
    );
    assert_eq!(
        (
            e.state.players[0].hand.len(),
            e.state.players[1].hand.len(),
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
            e.state.players[0].life,
            e.state.players[1].life,
        ),
        (p0_hand, p1_hand, p0_library, p1_library, 20, 20)
    );
    advance_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_no_rebound_trigger(&e, "fantastic_elasticity");

    let mut e = engine(187_032_006);
    let gy_bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let p1_hand = e.state.players[1].hand.len();
    let p1_library = e.state.players[1].library.len();
    let card = cast_modal_card(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(1, graveyard_target(gy_bolt))],
    );
    move_graveyard_card_to_exile(&mut e, 0, gy_bolt);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[1].hand.len(), p1_hand);
    assert_eq!(e.state.players[1].library.len(), p1_library);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    advance_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_no_rebound_trigger(&e, "fantastic_elasticity");

    // Declined Rebound leaves the card exiled and never retries.
    let mut e = engine(187_032_007);
    let bounce = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let _gy_target = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let card = cast_modal_card(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(0, permanent_target(bounce))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(e.state.players[1].hand.contains(&bounce));
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    advance_to_next_own_upkeep(&mut e, 0);
    decline_rebound_offer(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(e.state.pending_resolution.is_none());
    advance_from_own_upkeep_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_no_rebound_trigger(&e, "fantastic_elasticity");
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Mode 1 rejects a missing target and accepts a sorcery card as well as an instant.
    expect_modal_rejections(
        187_032_100,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![vec![], vec![(1, vec![])]],
    );
    let mut e = engine(187_032_101);
    let sorcery = inject_graveyard_card(&mut e, 0, "glimpse_the_future");
    let p0_hand = e.state.players[0].hand.len();
    let p1_hand = e.state.players[1].hand.len();
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let card = cast_modal_card(
        &mut e,
        "fantastic_elasticity",
        mana(0, 1, 0, 0, 0, 2),
        vec![(1, graveyard_target(sorcery))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&sorcery].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&sorcery));
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_eq!(e.state.players[0].hand.len(), p0_hand + 1);
    assert_eq!(e.state.players[1].hand.len(), p1_hand);
    assert_eq!(e.state.players[0].library.len(), p0_library);
    assert_eq!(e.state.players[1].library.len(), p1_library);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
}

#[test]
fn q187_rebound_clobberin_time_modes_and_stale() {
    // Mode 0: creature deals damage equal to its power to an opponent's creature; no return damage.
    let mut e = engine(187_033_001);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let p0_hand = e.state.players[0].hand.len();
    let p1_hand = e.state.players[1].hand.len();
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let p0_graveyard = e.state.players[0].graveyard.len();
    let p1_graveyard = e.state.players[1].graveyard.len();
    let card = cast_modal_card(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(own, enemy))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enemy].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&enemy].damage, 2,
        "damage equal to the source creature's power"
    );
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&own].damage, 0,
        "the source takes no damage"
    );
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_eq!(
        (
            e.state.players[0].hand.len(),
            e.state.players[1].hand.len(),
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[0].life,
            e.state.players[1].life,
        ),
        (
            p0_hand,
            p1_hand,
            p0_library,
            p1_library,
            p0_graveyard,
            p1_graveyard,
            20,
            20,
        )
    );

    // Rebound recast free chooses mode 1 instead: destroy artifact or enchantment.
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    advance_to_next_own_upkeep(&mut e, 0);
    let p0_hand_recast = e.state.players[0].hand.len();
    let p1_hand_recast = e.state.players[1].hand.len();
    let p0_library_recast = e.state.players[0].library.len();
    let p1_library_recast = e.state.players[1].library.len();
    let p0_gy_recast = e.state.players[0].graveyard.len();
    let p1_gy_recast = e.state.players[1].graveyard.len();
    let recast = accept_rebound_cast_modal(
        &mut e,
        0,
        "its_clobberin_time!",
        vec![(1, permanent_target(artifact))],
    );
    assert_eq!(recast, card);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&enemy].zone,
        Zone::Battlefield,
        "mode 1 did not deal damage"
    );
    assert_eq!(
        e.state.objects[&enemy].damage, 0,
        "mode 0 did not re-run; cleanup cleared the first spell's marked damage"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(
        (
            e.state.players[0].hand.len(),
            e.state.players[1].hand.len(),
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[0].life,
            e.state.players[1].life,
        ),
        (
            p0_hand_recast,
            p1_hand_recast,
            p0_library_recast,
            p1_library_recast,
            p0_gy_recast + 1,
            p1_gy_recast + 1,
            20,
            20,
        )
    );
    assert!(e.state.pending_resolution.is_none());

    // Mode 0 illegal target combinations: source must be your creature, target an opponent's.
    let mut e = engine(187_033_002);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(enemy, own))],
    );
    let mut e = engine(187_033_003);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(own, own))],
    );

    // Isolated role checks: group 0 rejects an opponent-controlled source even when group 1 is a
    // distinct legal opponent creature; group 1 rejects a distinct friendly creature even when
    // group 0 is a legal own creature.
    let mut e = engine(187_033_010);
    let enemy_a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let enemy_b = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    expect_modal_rejected(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(enemy_a, enemy_b))],
    );
    let mut e = engine(187_033_011);
    let own_a = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let own_b = inject_creature_with_stats(&mut e, 0, "hill_giant", 4, 4);
    expect_modal_rejected(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(own_a, own_b))],
    );

    // Mode 1 rejects a creature.
    let mut e = engine(187_033_004);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(1, permanent_target(creature))],
    );

    // Mode 0 stale targets: both targets gone means no damage; one gone means no damage either.
    let mut e = engine(187_033_005);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let card = cast_modal_card(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(own, enemy))],
    );
    move_permanent_to_graveyard(&mut e, 0, own);
    move_permanent_to_graveyard(&mut e, 1, enemy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(
        (
            e.state.players[0].hand.len(),
            e.state.players[1].hand.len(),
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
            e.state.players[0].life,
            e.state.players[1].life,
        ),
        (7, 7, p0_library, p1_library, 20, 20)
    );
    advance_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_no_rebound_trigger(&e, "its_clobberin_time!");

    let mut e = engine(187_033_006);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(own, enemy))],
    );
    move_permanent_to_graveyard(&mut e, 1, enemy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "one remaining legal target means the spell resolves and rebounds, but deals no damage"
    );
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[1].hand.len(), 7);

    let mut e = engine(187_033_007);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let p1_library = e.state.players[1].library.len();
    let card = cast_modal_card(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(1, permanent_target(artifact))],
    );
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "a fizzled targeted cast does not rebound"
    );
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), p1_library);
    advance_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_no_rebound_trigger(&e, "its_clobberin_time!");

    // Mode 1 accepts an enchantment target as well as an artifact.
    let mut e = engine(187_033_008);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let card = cast_modal_card(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(1, permanent_target(enchantment))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[0].library.len(), p0_library);
    assert_eq!(e.state.players[1].library.len(), p1_library);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Missing one of the two required target groups is rejected atomically.
    let mut e = engine(187_033_009);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, permanent_target(own))],
    );
    expect_modal_rejections(
        187_033_100,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![vec![], vec![(1, vec![])]],
    );

    // Damage uses the source creature's power at resolution, after a +1/+1 counter is applied.
    let mut e = engine(187_033_101);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    cast_modal_card(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(0, clobber_targets(own, enemy))],
    );
    e.state
        .objects
        .get_mut(&own)
        .expect("own creature")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&enemy].damage, 3,
        "the source had 3 power at resolution"
    );
    assert_eq!(e.state.objects[&own].damage, 0);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Declined Rebound leaves It's Clobberin' Time! exiled and never retries at a later upkeep.
    let mut e = engine(187_033_102);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let card = cast_modal_card(
        &mut e,
        "its_clobberin_time!",
        mana(0, 0, 0, 0, 1, 2),
        vec![(1, permanent_target(artifact))],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    advance_to_next_own_upkeep(&mut e, 0);
    decline_rebound_offer(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    advance_from_own_upkeep_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_no_rebound_trigger(&e, "its_clobberin_time!");
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&enemy].zone, Zone::Battlefield);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
}

#[test]
fn q187_rebound_into_the_time_vortex_countered_and_decline() {
    // Countered cascade spell still cascades; no Rebound because the spell is countered.
    let mut e = engine(187_034_001);
    let top = seat_on_top(&mut e, 0, &["opt"]);
    let vortex = inject_card_into_hand(&mut e, 0, "into_the_time_vortex");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    let slot = hand_index_for_card(&e, 0, "into_the_time_vortex");
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    // P0 casts the spell; P1 counters the spell while cascade remains on the stack.
    semantic::accepted(&mut e, 0, &pass());
    inject_card_into_hand(&mut e, 1, "counterspell");
    give_mana(&mut e, 1, mana(0, 2, 0, 0, 0, 0));
    let cs_slot = hand_index_for_card(&e, 1, "counterspell");
    let vortex_spell = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "into_the_time_vortex" && !item.is_triggered)
        .expect("Into the Time Vortex spell on stack")
        .id;
    semantic::accepted(&mut e, 1, &cast_spell(cs_slot, spell_target(vortex_spell)));
    assert!(
        e.state
            .stack
            .iter()
            .any(|item| item.card_id == "into_the_time_vortex" && !item.is_triggered),
        "the spell remains below the Counterspell and Cascade trigger before resolution"
    );
    pass_until_choice(&mut e);
    decline_cascade_cast(&mut e, 0);
    resolve_entire_stack_two_player(&mut e);
    // Cascade still offered and resolved even though the spell was countered.
    assert_eq!(
        e.state.objects[&vortex].zone,
        Zone::Graveyard,
        "a countered spell is not exiled by Rebound"
    );
    assert_eq!(
        e.state.objects[&top[0]].zone,
        Zone::Library,
        "the declined Cascade hit is bottomed"
    );
    assert_eq!(e.state.players[0].library.back(), Some(&top[0]));
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[0].library.len(), p0_library);
    assert_eq!(e.state.players[1].library.len(), p1_library);
    assert_eq!(e.state.players[0].graveyard.len(), 1);
    assert_eq!(e.state.players[1].graveyard.len(), 1);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    advance_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&vortex].zone, Zone::Graveyard);
    assert_no_rebound_trigger(&e, "into_the_time_vortex");

    // Declined Rebound offer leaves the card exiled without a later retry.
    let mut e = engine(187_034_002);
    let top = seat_on_top(&mut e, 0, &["opt"]);
    let vortex = inject_card_into_hand(&mut e, 0, "into_the_time_vortex");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    let slot = hand_index_for_card(&e, 0, "into_the_time_vortex");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    decline_cascade_cast(&mut e, 0);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&vortex].zone, Zone::Exile);
    assert_eq!(e.state.players[0].library.back(), Some(&top[0]));
    advance_to_next_own_upkeep(&mut e, 0);
    decline_rebound_offer(&mut e, 0);
    assert_eq!(e.state.objects[&vortex].zone, Zone::Exile);
    assert!(e.state.pending_resolution.is_none());
    advance_from_own_upkeep_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.objects[&vortex].zone, Zone::Exile);
    assert_no_rebound_trigger(&e, "into_the_time_vortex");
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // A library with only lands has no qualifying nonland: Cascade finishes without an offer and
    // the spell still resolves into Rebound exile.
    let mut e = engine(187_034_003);
    let lands = replace_library(&mut e, 0, &["island", "forest"]);
    let vortex = inject_card_into_hand(&mut e, 0, "into_the_time_vortex");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    let slot = hand_index_for_card(&e, 0, "into_the_time_vortex");
    let p1_hand = e.state.players[1].hand.len();
    let p1_library = e.state.players[1].library.len();
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&vortex].zone, Zone::Exile);
    assert_eq!(e.state.players[0].library.len(), 2);
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[1].hand.len(), p1_hand);
    assert_eq!(e.state.players[1].library.len(), p1_library);
    assert_eq!(e.state.players[0].graveyard.len(), 0);
    assert_eq!(e.state.players[1].graveyard.len(), 0);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    for oid in lands {
        assert_eq!(e.state.objects[&oid].zone, Zone::Library);
    }
}

#[test]
fn q187_all_cards_reject_underfunded_casts_atomically() {
    struct Case {
        id: &'static str,
        full: ManaGift,
        mode: Option<(u32, &'static str)>,
    }
    let cases = [
        Case {
            id: "soul_read",
            full: mana(0, 1, 0, 0, 0, 3),
            mode: Some((1, "none")),
        },
        Case {
            id: "supreme_will",
            full: mana(0, 1, 0, 0, 0, 2),
            mode: Some((1, "none")),
        },
        Case {
            id: "confounding_riddle",
            full: mana(0, 1, 0, 0, 0, 2),
            mode: Some((0, "none")),
        },
        Case {
            id: "crosiss_charm",
            full: mana(0, 1, 1, 1, 0, 0),
            mode: Some((0, "creature")),
        },
        Case {
            id: "darigaazs_charm",
            full: mana(0, 0, 1, 1, 1, 0),
            mode: Some((1, "player")),
        },
        Case {
            id: "esper_charm",
            full: mana(1, 1, 1, 0, 0, 0),
            mode: Some((1, "none")),
        },
        Case {
            id: "izzet_charm",
            full: mana(0, 1, 0, 1, 0, 0),
            mode: Some((2, "none")),
        },
        Case {
            id: "sultai_charm",
            full: mana(0, 1, 1, 0, 1, 0),
            mode: Some((2, "none")),
        },
        Case {
            id: "fantastic_elasticity",
            full: mana(0, 1, 0, 0, 0, 2),
            mode: Some((0, "creature")),
        },
        Case {
            id: "into_the_time_vortex",
            full: mana(0, 0, 0, 1, 0, 4),
            mode: None,
        },
        Case {
            id: "its_clobberin_time!",
            full: mana(0, 0, 0, 0, 1, 2),
            mode: Some((1, "artifact")),
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(187_040_000 + index as u64);
        let payment = underfunded(case.full);
        match case.mode {
            None => {
                let card_oid = inject_card_into_hand(&mut e, 0, case.id);
                give_mana(&mut e, 0, payment);
                let before = pool(&e, 0);
                let slot = hand_index_for_card(&e, 0, case.id);
                assert!(
                    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                        .is_err(),
                    "{}: underfunded cast",
                    case.id
                );
                assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{}", case.id);
                assert_eq!(pool(&e, 0), before, "{}", case.id);
                assert!(e.state.stack.is_empty(), "{}", case.id);
            }
            Some((mode_index, target_kind)) => {
                let targets = match target_kind {
                    "none" => vec![],
                    "creature" => {
                        let oid = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
                        permanent_target(oid)
                    }
                    "player" => player_target(1),
                    "artifact" => {
                        let oid = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
                        permanent_target(oid)
                    }
                    other => panic!("unknown target kind {other}"),
                };
                expect_modal_rejected(&mut e, case.id, payment, vec![(mode_index, targets)]);
                assert!(e.state.stack.is_empty(), "{}: atomic rejection", case.id);
            }
        }
    }
}
