//! Actual-card scenarios for the queue-v174 three-family batch.
//!
//! * `q174-01-rebound-spells`: nine Rebound instants and sorceries.
//! * `q174-02-affinity-spells`: five affinity spells and permanents.
//! * `q174-03-onna-spirit-bounce`: Haru-Onna, Kemuri-Onna, Kiri-Onna, Nikko-Onna, Yuki-Onna.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 702.88 (Rebound and the optional next-upkeep Exile cast), 702.41a/601.2f/202.3 (affinity),
//! 610.3b (linked exile until the source leaves), 603.6a/601.2i/603.2/603.3 (ETB and cast
//! triggers), 115.1/608.2b (target and stale target), 701.9a-b (discard), 701.18/121.5 (private
//! look, not a draw), 701.26/502.3 (tap and skipped untap step), 400.3/400.7 (zone changes),
//! 111.1/111.4 (tokens), 611.2a/611.2c/514.2 (until-end-of-turn duration) and 701.8a (destroy).
use super::helpers::{choose_trigger_targets, first_player_mana, mana_gift, stack_library_top};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChoiceKind, ResolutionChoiceDecision, RuledCommand, TargetRef, TargetRefKind,
};

fn engine(seed: u64) -> GameEngine {
    let mut e = engine_at_main1(seed, None);
    for player in 0..2 {
        let mut removed: Vec<u32> = Vec::new();
        removed.append(&mut e.state.players[player].hand);
        removed.extend(e.state.players[player].library.iter().copied());
        e.state.players[player].library.clear();
        removed.append(&mut e.state.players[player].graveyard);
        for oid in removed {
            if let Some(object) = e.state.objects.get_mut(&oid) {
                object.zone = Zone::Exile;
            }
        }
    }
    e
}

fn stock_library(e: &mut GameEngine, player: usize, count: usize) {
    for _ in 0..count {
        inject_library_card(e, player, "forest");
    }
}

fn permanent_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        ..Default::default()
    }]
}

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }]
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{card_id}: cast: {error:?}"));
    card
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

fn pass_until_choice(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = e.initial_response_batch();
    for _ in 0..24 {
        if e.state.pending_resolution.is_some() {
            return last;
        }
        let actor = e.state.priority_player_id();
        last = e
            .apply_scenario_command(actor, &pass())
            .expect("pass toward a resolution choice");
    }
    panic!("no resolution choice parked");
}

/// Move from the active controller's main phase through the opponent's turn to the controller's
/// next upkeep before its draw step.
fn advance_to_next_own_upkeep(e: &mut GameEngine, controller: i32) {
    stock_library(e, 0, 4);
    stock_library(e, 1, 4);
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

fn accept_rebound_cast(
    e: &mut GameEngine,
    controller: i32,
    card_id: &str,
    targets: Vec<TargetRef>,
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
    assert_eq!(
        e.state.objects[&object_id].card_id, card_id,
        "the exact exiled card is offered"
    );
    let legal = e.initial_response_batch();
    let action = legal.legal_by_player[&controller]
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
        targets,
        ..Default::default()
    };
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: prompt_id,
                decision: rv1::ResolutionChoiceDecision::CastSpell as i32,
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
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    let prompt_id = pending.resolution_prompt_id.get();
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: prompt_id,
                decision: rv1::ResolutionChoiceDecision::Decline as i32,
                ..Default::default()
            })),
        },
    )
    .expect("decline the optional Rebound cast");
    assert!(e.state.pending_resolution.is_none());
}

// ============================================================================
// Family 01: Rebound spells
// ============================================================================

#[test]
fn q174_canary_rebound_simplest_preys_vengeance_exiles_and_recasts_free() {
    let mut e = engine(174_010_001);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "preys_vengeance",
        mana_gift(0, 0, 0, 0, 1, 0),
        permanent_target(bear),
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed cast cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4)),
        "+2/+2 until end of turn"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Exile, "hand cast exiles");
    assert!(e.state.players[0].graveyard.is_empty());

    advance_to_next_own_upkeep(&mut e, 0);
    assert_eq!(e.state.stack.len(), 1, "one deferred Rebound trigger");
    assert!(e.state.stack[0].is_triggered);
    assert_eq!(e.state.stack[0].card_id, "preys_vengeance");
    let recast = accept_rebound_cast(&mut e, 0, "preys_vengeance", permanent_target(bear));
    assert_eq!(recast, card, "the same physical card is recast");
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "the Rebound cast is free"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4)),
        "the second resolution applies +2/+2 again"
    );
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "a spell cast from Exile goes to the graveyard after resolving"
    );
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());

    advance_to_next_own_upkeep(&mut e, 0);
    assert!(e.state.stack.iter().all(|item| !item.is_triggered));
    assert!(
        e.state.pending_resolution.is_none(),
        "no second Rebound offer"
    );
}

#[test]
fn q174_canary_rebound_hardest_sight_beyond_sight_recasts_a_sorcery_at_upkeep() {
    let mut e = engine(174_010_002);
    let top = stack_library_top(&mut e, 0, &["grizzly_bears", "island", "forest"]);
    stock_library(&mut e, 0, 2);
    let card = cast_from_hand(
        &mut e,
        0,
        "sight_beyond_sight",
        mana_gift(0, 1, 0, 0, 0, 3),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed cast cost"
    );
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("private top-two look");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert!(choice.public_reveal.is_none());
    assert_eq!(choice.candidate_object_ids, top[..2]);
    assert_eq!((choice.min, choice.max), (1, 1));
    let draws_before = e.state.turn_history.current.player(0).cards_drawn;
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("choose one of the top two");
    assert_private_look_batch(&batch, &["Grizzly Bears", "Island", "Forest"]);
    assert_private_look_batch(&completion, &["Grizzly Bears", "Island", "Forest"]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.turn_history.current.player(0).cards_drawn,
        draws_before,
        "the private top-two look is not a draw"
    );
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(
        e.state.players[0].library.back().copied(),
        Some(top[1]),
        "the other looked card goes to the bottom"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);

    advance_to_next_own_upkeep(&mut e, 0);
    let top2 = stack_library_top(&mut e, 0, &["lightning_bolt", "forest"]);
    let recast = accept_rebound_cast(&mut e, 0, "sight_beyond_sight", vec![]);
    assert_eq!(recast, card);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "the upkeep cast is free"
    );
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("second private top-two look");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert!(choice.public_reveal.is_none());
    assert_eq!(choice.candidate_object_ids, top2);
    let draws_before_second = e.state.turn_history.current.player(0).cards_drawn;
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![top2[1]]))
        .expect("choose the Forest");
    assert_private_look_batch(
        &batch,
        &["Lightning Bolt", "Forest", "Grizzly Bears", "Island"],
    );
    assert_private_look_batch(
        &completion,
        &["Lightning Bolt", "Forest", "Grizzly Bears", "Island"],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.turn_history.current.player(0).cards_drawn,
        draws_before_second,
        "the second look is still not a draw"
    );
    assert_eq!(e.state.objects[&top2[1]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&top2[0]].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.back().copied(), Some(top2[0]));
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "the second cast resolves despite its Sorcery type at upkeep"
    );
    assert!(e.state.pending_resolution.is_none());
}

struct ReboundCase {
    id: &'static str,
    payment: ManaGift,
    target: &'static str,
}

#[test]
fn q174_rebound_cards_cast_at_exact_costs_and_offer_free_recast_at_next_upkeep() {
    let cases = [
        ReboundCase {
            id: "staggershock",
            payment: mana_gift(0, 0, 0, 1, 0, 2),
            target: "opponent_player",
        },
        ReboundCase {
            id: "ojutais_breath",
            payment: mana_gift(0, 1, 0, 0, 0, 2),
            target: "opponent_creature",
        },
        ReboundCase {
            id: "preys_vengeance",
            payment: mana_gift(0, 0, 0, 0, 1, 0),
            target: "own_creature",
        },
        ReboundCase {
            id: "trumpeting_herd",
            payment: mana_gift(0, 0, 0, 0, 2, 2),
            target: "none",
        },
        ReboundCase {
            id: "virulent_swipe",
            payment: mana_gift(0, 0, 1, 0, 0, 0),
            target: "own_creature",
        },
        ReboundCase {
            id: "artful_maneuver",
            payment: mana_gift(1, 0, 0, 0, 0, 1),
            target: "own_creature",
        },
        ReboundCase {
            id: "great_teachers_decree",
            payment: mana_gift(1, 0, 0, 0, 0, 3),
            target: "none",
        },
        ReboundCase {
            id: "sight_beyond_sight",
            payment: mana_gift(0, 1, 0, 0, 0, 3),
            target: "none",
        },
        ReboundCase {
            id: "void_squall",
            payment: mana_gift(0, 1, 0, 0, 0, 4),
            target: "opponent_creature",
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(174_011_000 + index as u64);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        stack_library_top(&mut e, 0, &["forest", "island", "forest", "island"]);
        stock_library(&mut e, 0, 3);
        stock_library(&mut e, 1, 3);
        let targets = match case.target {
            "none" => vec![],
            "own_creature" => permanent_target(own),
            "opponent_creature" => permanent_target(opposing),
            "opponent_player" => player_target(1),
            other => panic!("unknown target {other}"),
        };
        let card = cast_from_hand(&mut e, 0, case.id, case.payment, targets);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        if case.id == "sight_beyond_sight" {
            let batch = pass_until_choice(&mut e);
            let choice = find_resolution_choice(&batch).expect("look choice");
            assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
            assert!(choice.public_reveal.is_none());
            let chosen = choice.candidate_object_ids[0];
            let draws_before = e.state.turn_history.current.player(0).cards_drawn;
            let completion = e
                .apply_scenario_command(0, &submit_resolution_choice(vec![chosen]))
                .expect("choose one card for Sight Beyond Sight");
            assert_private_look_batch(&batch, &["Forest", "Island"]);
            assert_private_look_batch(&completion, &["Forest", "Island"]);
            assert_eq!(
                e.state.turn_history.current.player(0).cards_drawn,
                draws_before,
                "Sight Beyond Sight is not a draw"
            );
        }
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Exile,
            "{}: hand cast resolves into exile",
            case.id
        );
        advance_to_next_own_upkeep(&mut e, 0);
        assert_eq!(
            e.state.stack.len(),
            1,
            "{}: deferred Rebound trigger",
            case.id
        );
        let pending = {
            pass_until_choice(&mut e);
            e.state.pending_resolution.as_ref().expect("Rebound offer")
        };
        assert_eq!(
            pending.presentation.choice_kind,
            ChoiceKind::SpecialCast,
            "{}",
            case.id
        );
        assert_eq!(pending.presentation.candidates, vec![card], "{}", case.id);
        decline_rebound_offer(&mut e, 0);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Exile,
            "{}: declined Rebound remains exiled",
            case.id
        );
    }
}

#[test]
fn q174_rebound_decline_leaves_the_card_exiled_without_later_retry() {
    let mut e = engine(174_012_001);
    let card = cast_from_hand(
        &mut e,
        0,
        "staggershock",
        mana_gift(0, 0, 0, 1, 0, 2),
        player_target(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18, "Staggershock deals 2");
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    advance_to_next_own_upkeep(&mut e, 0);
    decline_rebound_offer(&mut e, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    while e.state.turn_step != TurnStep::Main1 {
        pass_priority_round(&mut e);
    }
    end_active_turn(&mut e, 0);
    pass_priority_round(&mut e);
    pass_priority_round(&mut e);
    end_active_turn(&mut e, 1);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    assert!(e.state.stack.iter().all(|item| !item.is_triggered));
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
}

#[test]
fn q174_rebound_fizzled_spell_goes_to_graveyard_without_rebound() {
    let mut e = engine(174_012_002);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "staggershock",
        mana_gift(0, 0, 0, 1, 0, 2),
        permanent_target(bear),
    );
    let bolt = cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        mana_gift(0, 0, 0, 1, 0, 0),
        permanent_target(bear),
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Stack);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Stack);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "all targets illegal means no resolution and no Rebound"
    );
    assert_eq!(e.state.players[1].life, 20, "no damage to the player");
    advance_to_next_own_upkeep(&mut e, 0);
    assert!(e.state.stack.iter().all(|item| !item.is_triggered));
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q174_rebound_target_spells_fizzle_without_rebound_when_target_leaves() {
    let cases = [
        ("staggershock", mana_gift(0, 0, 0, 1, 0, 2)),
        ("ojutais_breath", mana_gift(0, 1, 0, 0, 0, 2)),
        ("preys_vengeance", mana_gift(0, 0, 0, 0, 1, 0)),
        ("virulent_swipe", mana_gift(0, 0, 1, 0, 0, 0)),
        ("artful_maneuver", mana_gift(1, 0, 0, 0, 0, 1)),
        ("void_squall", mana_gift(0, 1, 0, 0, 0, 4)),
    ];
    for (index, (id, payment)) in cases.into_iter().enumerate() {
        let mut e = engine(174_012_100 + index as u64);
        let target = if id == "void_squall" {
            inject_permanent_on_battlefield(&mut e, 1, "sol_ring")
        } else {
            inject_creature_on_battlefield(&mut e, 1, "grizzly_bears")
        };
        let card = cast_from_hand(&mut e, 0, id, payment, permanent_target(target));
        move_permanent_to_graveyard(&mut e, 1, target);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{id}: stale sole target means no resolution and no Rebound"
        );
        advance_to_next_own_upkeep(&mut e, 0);
        assert!(e.state.stack.iter().all(|item| !item.is_triggered), "{id}");
        assert!(e.state.pending_resolution.is_none(), "{id}");
    }
}

#[test]
fn q174_rebound_effects_pump_expire_and_keywords() {
    // Prey's Vengeance and Artful Maneuver.
    for (index, (id, payment)) in [
        ("preys_vengeance", mana_gift(0, 0, 0, 0, 1, 0)),
        ("artful_maneuver", mana_gift(1, 0, 0, 0, 0, 1)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(174_013_000 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        cast_from_hand(&mut e, 0, id, payment, permanent_target(bear));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(4), Some(4)),
            "{id}: +2/+2"
        );
        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(2), Some(2)),
            "{id}: pump expires at cleanup"
        );
    }

    // Virulent Swipe grants +2/+0 and deathtouch until cleanup.
    let mut e = engine(174_013_010);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "virulent_swipe",
        mana_gift(0, 0, 1, 0, 0, 0),
        permanent_target(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(2))
    );
    assert!(e.effective_has_keyword(bear, Keyword::Deathtouch));
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(bear, Keyword::Deathtouch));
}

#[test]
fn q174_rebound_ojutais_breath_taps_and_skips_next_untap_from_tapped_state() {
    for (index, already_tapped) in [false, true].into_iter().enumerate() {
        let mut e = engine(174_013_100 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        if already_tapped {
            e.state.objects.get_mut(&bear).expect("bear").tapped = true;
        }
        cast_from_hand(
            &mut e,
            0,
            "ojutais_breath",
            mana_gift(0, 1, 0, 0, 0, 2),
            permanent_target(bear),
        );
        resolve_entire_stack_two_player(&mut e);
        assert!(e.state.objects[&bear].tapped, "target is tapped");
        end_active_turn(&mut e, 0);
        assert_eq!(e.state.active_player_id(), 1);
        assert!(
            e.state.objects[&bear].tapped,
            "skipped untap step leaves the creature tapped"
        );
    }
}

#[test]
fn q174_rebound_great_teachers_decree_only_pumps_creatures_controlled_as_it_resolves() {
    let mut e = engine(174_013_200);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "great_teachers_decree",
        mana_gift(1, 0, 0, 0, 0, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(3)),
        "controller's creature gets +2/+1"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "opponent's creature is unaffected"
    );
    let late = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(2)),
        "a creature controlled later is not affected"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "the team pump expires at cleanup"
    );
}

#[test]
fn q174_rebound_trumpeting_herd_creates_exactly_one_green_elephant_token() {
    let mut e = engine(174_013_300);
    let before = e.state.players[0].battlefield.clone();
    let card = cast_from_hand(
        &mut e,
        0,
        "trumpeting_herd",
        mana_gift(0, 0, 0, 0, 2, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    let new_objects: Vec<u32> = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .filter(|oid| !before.contains(oid))
        .collect();
    assert_eq!(new_objects.len(), 1, "exactly one token enters");
    let token = new_objects[0];
    let stats = e.characteristics(token).expect("token characteristics");
    assert_eq!(stats.names, vec!["Elephant"]);
    assert_eq!(stats.colors, vec![Color::Green]);
    assert!(stats.has_type("Creature") && stats.has_type("Elephant"));
    assert_eq!((stats.power, stats.toughness), (Some(3), Some(3)));
    assert!(stats.keywords.is_empty());
    assert_eq!(e.state.objects[&token].card_id, "elephant_g_3_3");
}

#[test]
fn q174_rebound_void_squall_bounces_nonland_and_rejects_land_atomically() {
    let mut e = engine(174_013_400);
    let forest = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let card = inject_card_into_hand(&mut e, 0, "void_squall");
    give_mana(&mut e, 0, mana_gift(0, 1, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "void_squall");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(forest)))
            .is_err(),
        "a land is not a legal target"
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 1, 0, 0, 0, 4),
        "rejected cast spends no mana"
    );
    assert_eq!(e.state.players[0].hand, vec![card]);
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(artifact)))
        .expect("cast Void Squall targeting an artifact");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&artifact));
    assert_eq!(e.state.objects[&forest].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
}

// ============================================================================
// Family 02: affinity spells
// ============================================================================

#[test]
fn q174_canary_affinity_simplest_into_thin_air_reduces_and_bounces_artifact() {
    let mut e = engine(174_020_001);
    let first = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let second = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let card = cast_from_hand(
        &mut e,
        0,
        "into_thin_air",
        mana_gift(0, 1, 0, 0, 0, 3),
        permanent_target(first),
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "{{3}}{{U}} after two artifacts"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&first].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&first));
    assert_eq!(e.state.objects[&second].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

#[test]
fn q174_canary_affinity_hardest_banish_to_another_universe_counts_historic_and_exiles_until_leaves()
{
    let mut e = engine(174_020_002);
    let _artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let _legendary = inject_creature_on_battlefield(&mut e, 0, "kami_of_the_crescent_moon");
    let _saga = inject_permanent_on_battlefield(&mut e, 0, "the_birth_of_meletis");
    let _legendary_artifact = inject_permanent_on_battlefield(&mut e, 0, "mithril_coat");
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let card = inject_card_into_hand(&mut e, 0, "banish_to_another_universe");
    give_mana(&mut e, 0, mana_gift(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "banish_to_another_universe");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("four historic permanents pay exactly {W}");
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact affinity-reduced cost"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(own_bear)))
            .is_err(),
        "must target a permanent an opponent controls"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(land)))
            .is_err(),
        "a land is not a legal nonland permanent target"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(bear)))
        .expect("target the opponent's nonland permanent");
    resolve_entire_stack_two_player(&mut e);
    let banish = battlefield_object_for_card(&e, 0, "banish_to_another_universe");
    assert_eq!(banish, card);
    assert_eq!(e.state.objects[&bear].zone, Zone::Exile);

    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 1, 1));
    let naturalize = inject_card_into_hand(&mut e, 0, "naturalize");
    let slot = hand_index_for_card(&e, 0, "naturalize");
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(banish)))
        .expect("destroy Banish with Naturalize");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&naturalize].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&banish].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "the linked exiled card returns when Banish leaves"
    );
    assert_eq!(e.state.objects[&bear].controller, 1);
}

#[test]
fn q174_affinity_historic_counts_each_permanent_once_and_keeps_colored_pips() {
    let mut e = engine(174_020_003);
    // Mithril Coat is both artifact and legendary, so 3 distinct historic permanents cannot pay
    // {4}{W}; paying only {1}{W} would over-count the overlap.
    let _coat = inject_permanent_on_battlefield(&mut e, 0, "mithril_coat");
    let _ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let _legend = inject_creature_on_battlefield(&mut e, 0, "kami_of_the_crescent_moon");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "banish_to_another_universe");
    give_mana(&mut e, 0, mana_gift(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "banish_to_another_universe");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "three distinct historic permanents still leave one generic to pay"
    );
    assert_eq!(first_player_mana(&e), (1, 0, 0, 0, 0, 0));
    assert_eq!(e.state.players[0].hand, vec![card]);
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("{1}{W} is payable after counting the overlap once");
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
        .expect("legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Exile);
}

#[test]
fn q174_affinity_banish_target_remains_if_source_leaves_before_trigger_resolves() {
    let mut e = engine(174_020_004);
    let _a = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let _b = inject_creature_on_battlefield(&mut e, 0, "kami_of_the_crescent_moon");
    let _c = inject_permanent_on_battlefield(&mut e, 0, "the_birth_of_meletis");
    let _d = inject_permanent_on_battlefield(&mut e, 0, "mithril_coat");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let banish_card = cast_from_hand(
        &mut e,
        0,
        "banish_to_another_universe",
        mana_gift(1, 0, 0, 0, 0, 0),
        vec![],
    );
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
        .expect("target the opposing creature");
    let banish = battlefield_object_for_card(&e, 0, "banish_to_another_universe");
    assert_eq!(banish, banish_card);
    // Destroy Banish while its ETB trigger is still on the stack.
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 1, 1));
    let naturalize = inject_card_into_hand(&mut e, 0, "naturalize");
    let slot = hand_index_for_card(&e, 0, "naturalize");
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(banish)))
        .expect("destroy Banish in response");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&naturalize].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&banish].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "the 2023-10-13 ruling: no exile if Banish left before its trigger resolved"
    );
}

#[test]
fn q174_affinity_banish_stale_target_stays_in_its_new_zone() {
    let mut e = engine(174_020_005);
    let _a = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let _b = inject_creature_on_battlefield(&mut e, 0, "kami_of_the_crescent_moon");
    let _c = inject_permanent_on_battlefield(&mut e, 0, "the_birth_of_meletis");
    let _d = inject_permanent_on_battlefield(&mut e, 0, "mithril_coat");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "banish_to_another_universe",
        mana_gift(1, 0, 0, 0, 0, 0),
        vec![],
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
        .expect("target the opposing creature");
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "the stale target stays in its new zone"
    );
    assert!(e.state.players[1].graveyard.contains(&target));
    assert!(!e.state.players[0].hand.contains(&target));
    assert!(!e.state.players[1].hand.contains(&target));
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
}

#[test]
fn q174_affinity_travel_the_overworld_counts_towns_and_draws_four() {
    let mut e = engine(174_020_010);
    for _ in 0..5 {
        inject_permanent_on_battlefield(&mut e, 0, "adventurers_inn");
    }
    let _opposing_town = inject_permanent_on_battlefield(&mut e, 1, "adventurers_inn");
    stock_library(&mut e, 0, 8);
    stock_library(&mut e, 1, 5);
    let library_before = e.state.players[0].library.len();
    let opponent_library_before = e.state.players[1].library.len();
    let opponent_hand_before = e.state.players[1].hand.clone();
    let card = cast_from_hand(
        &mut e,
        0,
        "travel_the_overworld",
        mana_gift(0, 2, 0, 0, 0, 0),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "five Towns pay exactly {{U}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 4,
        "draws exactly four cards"
    );
    assert_eq!(e.state.players[0].hand.len(), 4);
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library_before,
        "only the controller draws"
    );
    assert_eq!(e.state.players[1].hand, opponent_hand_before);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

#[test]
fn q174_affinity_travel_the_overworld_rejects_unreduced_cost_and_ignores_opposing_towns() {
    let mut e = engine(174_020_011);
    for _ in 0..4 {
        inject_permanent_on_battlefield(&mut e, 0, "adventurers_inn");
    }
    for _ in 0..4 {
        inject_permanent_on_battlefield(&mut e, 1, "adventurers_inn");
    }
    stock_library(&mut e, 0, 8);
    let library_before = e.state.players[0].library.len();
    let card = inject_card_into_hand(&mut e, 0, "travel_the_overworld");
    give_mana(&mut e, 0, mana_gift(0, 2, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "travel_the_overworld");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "four own Towns leave one generic; opposing Towns do not reduce it"
    );
    assert_eq!(first_player_mana(&e), (0, 2, 0, 0, 0, 0));
    assert_eq!(e.state.players[0].hand, vec![card]);
    assert_eq!(e.state.players[0].library.len(), library_before);
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("pay the remaining generic");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].library.len(), library_before - 4);
}

#[test]
fn q174_affinity_voyage_home_artifacts_draw_three_and_gain_three() {
    let mut e = engine(174_020_020);
    for _ in 0..5 {
        inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    }
    for _ in 0..3 {
        inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    }
    stock_library(&mut e, 0, 6);
    stock_library(&mut e, 1, 5);
    let library_before = e.state.players[0].library.len();
    let opponent_library_before = e.state.players[1].library.len();
    let opponent_hand_before = e.state.players[1].hand.clone();
    let life_before = e.state.players[0].life;
    let card = cast_from_hand(
        &mut e,
        0,
        "voyage_home",
        mana_gift(1, 1, 0, 0, 0, 0),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "five own artifacts pay {{W}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].library.len(), library_before - 3);
    assert_eq!(e.state.players[0].hand.len(), 3);
    assert_eq!(e.state.players[0].life, life_before + 3);
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library_before,
        "only the controller draws"
    );
    assert_eq!(e.state.players[1].hand, opponent_hand_before);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

#[test]
fn q174_affinity_voyage_home_ignores_opponent_artifacts_and_requires_full_cost() {
    let mut e = engine(174_020_021);
    for _ in 0..5 {
        inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    }
    stock_library(&mut e, 0, 6);
    let library_before = e.state.players[0].library.len();
    let card = inject_card_into_hand(&mut e, 0, "voyage_home");
    give_mana(&mut e, 0, mana_gift(1, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "voyage_home");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "opponent artifacts do not pay the generic cost"
    );
    assert_eq!(first_player_mana(&e), (1, 1, 0, 0, 0, 0));
    assert_eq!(e.state.players[0].hand, vec![card]);
    assert_eq!(e.state.players[0].library.len(), library_before);
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 5));
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("full printed cost is payable");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 23);
    assert_eq!(e.state.players[0].library.len(), library_before - 3);
}

#[test]
fn q174_affinity_thought_monitor_is_a_2_2_flyer_that_draws_two() {
    let mut e = engine(174_020_030);
    for _ in 0..6 {
        inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    }
    stock_library(&mut e, 0, 5);
    stock_library(&mut e, 1, 5);
    let library_before = e.state.players[0].library.len();
    let opponent_library_before = e.state.players[1].library.len();
    let opponent_hand_before = e.state.players[1].hand.clone();
    cast_from_hand(
        &mut e,
        0,
        "thought_monitor",
        mana_gift(0, 1, 0, 0, 0, 0),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "six artifacts pay exactly {{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    let monitor = battlefield_object_for_card(&e, 0, "thought_monitor");
    let stats = e.characteristics(monitor).expect("Thought Monitor");
    assert_eq!(
        stats.types,
        vec!["Artifact", "Creature", "Construct"],
        "artifact creature Construct"
    );
    assert_eq!((stats.power, stats.toughness), (Some(2), Some(2)));
    assert!(stats.has_keyword(Keyword::Flying));
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(e.state.players[0].hand.len(), 2);
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library_before,
        "only the controller draws"
    );
    assert_eq!(e.state.players[1].hand, opponent_hand_before);
}

#[test]
fn q174_affinity_cards_cast_at_full_printed_cost_without_matching_permanents() {
    let cases = [
        ("into_thin_air", mana_gift(0, 1, 0, 0, 0, 5)),
        ("banish_to_another_universe", mana_gift(1, 0, 0, 0, 0, 4)),
        ("travel_the_overworld", mana_gift(0, 2, 0, 0, 0, 5)),
        ("voyage_home", mana_gift(1, 1, 0, 0, 0, 5)),
        ("thought_monitor", mana_gift(0, 1, 0, 0, 0, 6)),
    ];
    for (index, (id, payment)) in cases.into_iter().enumerate() {
        let mut e = engine(174_020_100 + index as u64);
        stock_library(&mut e, 0, 6);
        let opposing_artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
        let opposing_creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let targets = if id == "into_thin_air" {
            permanent_target(opposing_artifact)
        } else {
            vec![]
        };
        let card = cast_from_hand(&mut e, 0, id, payment, targets);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{id}: full printed cost"
        );
        if id == "banish_to_another_universe" {
            pass_both_players(&mut e);
            e.apply_scenario_command(
                0,
                &choose_trigger_targets(permanent_target(opposing_creature)),
            )
            .expect("{id}: ETB target");
        }
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            if id == "thought_monitor" || id == "banish_to_another_universe" {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            },
            "{id}: finished in its printed destination"
        );
        if id == "into_thin_air" {
            assert_eq!(
                e.state.objects[&opposing_artifact].zone,
                Zone::Hand,
                "returned artifact goes to its owner's hand"
            );
            assert!(e.state.players[1].hand.contains(&opposing_artifact));
            assert!(!e.state.players[0].hand.contains(&opposing_artifact));
        }
    }
}

#[test]
fn q174_affinity_opposing_matching_permanents_never_reduce_or_partially_spend() {
    for (index, (id, reduced_payment)) in [
        ("into_thin_air", mana_gift(0, 1, 0, 0, 0, 0)),
        ("banish_to_another_universe", mana_gift(1, 0, 0, 0, 0, 0)),
        ("travel_the_overworld", mana_gift(0, 2, 0, 0, 0, 0)),
        ("voyage_home", mana_gift(1, 1, 0, 0, 0, 0)),
        ("thought_monitor", mana_gift(0, 1, 0, 0, 0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(174_021_000 + index as u64);
        for _ in 0..5 {
            inject_permanent_on_battlefield(
                &mut e,
                1,
                if id == "travel_the_overworld" {
                    "adventurers_inn"
                } else {
                    "sol_ring"
                },
            );
        }
        stock_library(&mut e, 0, 6);
        let target = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
        let targets = if id == "into_thin_air" {
            permanent_target(target)
        } else {
            vec![]
        };
        let card = inject_card_into_hand(&mut e, 0, id);
        give_mana(&mut e, 0, reduced_payment);
        let slot = hand_index_for_card(&e, 0, id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "{id}: opponent permanents do not reduce the generic cost"
        );
        assert_eq!(
            first_player_mana(&e),
            (
                reduced_payment.w,
                reduced_payment.u,
                reduced_payment.b,
                reduced_payment.r,
                reduced_payment.g,
                reduced_payment.c
            )
        );
        assert_eq!(e.state.players[0].hand, vec![card]);
    }
}

#[test]
fn q174_affinity_into_thin_air_fizzles_when_target_artifact_is_gone() {
    let mut e = engine(174_022_001);
    let _own = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let target = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let card = inject_card_into_hand(&mut e, 0, "into_thin_air");
    give_mana(&mut e, 0, mana_gift(0, 1, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "into_thin_air");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(bear)))
            .is_err(),
        "a non-artifact creature is not a legal target"
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 1, 0, 0, 0, 4),
        "rejected cast spends no mana"
    );
    assert_eq!(e.state.players[0].hand, vec![card]);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(target)))
        .expect("cast targeting the opponent's artifact");
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(!e.state.players[1].hand.contains(&target));
}

// ============================================================================
// Family 03: Onna Spirit bounce
// ============================================================================

fn cast_onna_with_etb_target(
    e: &mut GameEngine,
    card_id: &str,
    payment: ManaGift,
    target: Vec<TargetRef>,
) -> u32 {
    let card = cast_from_hand(e, 0, card_id, payment, vec![]);
    assert_eq!(
        first_player_mana(e),
        (0, 0, 0, 0, 0, 0),
        "{card_id}: exact printed cast cost"
    );
    pass_both_players(e);
    assert_eq!(e.state.pending_triggers.len(), 1, "{card_id}: ETB target");
    e.apply_scenario_command(0, &choose_trigger_targets(target))
        .unwrap_or_else(|error| panic!("{card_id}: ETB target: {error:?}"));
    resolve_entire_stack_two_player(e);
    card
}

#[test]
fn q174_canary_onnas_simplest_haru_onna_draws_and_bounces_on_spirit_cast() {
    let mut e = engine(174_030_001);
    let drawn = stack_library_top(&mut e, 0, &["grizzly_bears", "forest"])[0];
    let card = cast_from_hand(&mut e, 0, "haru-onna", mana_gift(0, 0, 0, 0, 1, 3), vec![]);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed cast cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    assert_eq!(
        e.state.objects[&drawn].zone,
        Zone::Hand,
        "ETB draws exactly one card"
    );
    assert_eq!(e.state.players[0].hand, vec![drawn]);

    cast_from_hand(
        &mut e,
        0,
        "child_of_thorns",
        mana_gift(0, 0, 0, 0, 1, 0),
        vec![],
    );
    pass_until_choice(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Spirit cast triggers optional Haru-Onna return");
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    assert_eq!(pending.deciding_player, 0);
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Hand,
        "accepting returns Haru-Onna to its owner's hand"
    );
    assert!(e.state.players[0].hand.contains(&card));
}

#[test]
fn q174_canary_onnas_hardest_kiri_onna_targets_itself_when_alone() {
    let mut e = engine(174_030_002);
    let card = cast_from_hand(&mut e, 0, "kiri-onna", mana_gift(0, 1, 0, 0, 0, 4), vec![]);
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(player_target(1)))
            .is_err(),
        "a player is not a legal creature target"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(card)))
        .expect("the 2005-06-01 ruling requires targeting Kiri-Onna itself when alone");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Hand,
        "Kiri-Onna bounces itself"
    );
    assert!(e.state.players[0].hand.contains(&card));
}

#[test]
fn q174_onnas_cast_at_printed_costs_bodies_and_etb_effects() {
    // Haru-Onna
    let mut e = engine(174_031_001);
    let drawn = stack_library_top(&mut e, 0, &["forest", "forest"])[0];
    cast_from_hand(&mut e, 0, "haru-onna", mana_gift(0, 0, 0, 0, 1, 3), vec![]);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "Haru-Onna exact printed cast cost"
    );
    resolve_entire_stack_two_player(&mut e);
    let haru = battlefield_object_for_card(&e, 0, "haru-onna");
    assert_eq!(
        (e.effective_power(haru), e.effective_toughness(haru)),
        (Some(2), Some(1))
    );
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand);

    // Kemuri-Onna
    let mut e = engine(174_031_002);
    let opponent_card = inject_card_into_hand(&mut e, 1, "island");
    let opponent_kept = inject_card_into_hand(&mut e, 1, "forest");
    let _kemuri_card = cast_from_hand(
        &mut e,
        0,
        "kemuri-onna",
        mana_gift(0, 0, 1, 0, 0, 4),
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "Kemuri-Onna exact printed cast cost"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_targets(player_target(1)))
        .expect("target the opponent to discard");
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("Kemuri-Onna discard choice");
    assert_eq!(choice.deciding_player_id, 1);
    assert!(
        choice.public_reveal.is_none(),
        "the discard choice is private to the targeted opponent"
    );
    assert!(choice.candidate_object_ids.contains(&opponent_card));
    assert!(choice.candidate_object_ids.contains(&opponent_kept));
    e.apply_scenario_command(1, &submit_resolution_choice(vec![opponent_card]))
        .expect("the targeted opponent discards");
    resolve_entire_stack_two_player(&mut e);
    let kemuri = battlefield_object_for_card(&e, 0, "kemuri-onna");
    assert_eq!(
        (e.effective_power(kemuri), e.effective_toughness(kemuri)),
        (Some(3), Some(3))
    );
    assert_eq!(e.state.objects[&opponent_card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand, vec![opponent_kept]);
    assert_eq!(e.state.objects[&opponent_kept].zone, Zone::Hand);

    // Kiri-Onna
    let mut e = engine(174_031_003);
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_onna_with_etb_target(
        &mut e,
        "kiri-onna",
        mana_gift(0, 1, 0, 0, 0, 4),
        permanent_target(other),
    );
    let kiri = battlefield_object_for_card(&e, 0, "kiri-onna");
    assert_eq!(
        (e.effective_power(kiri), e.effective_toughness(kiri)),
        (Some(2), Some(2))
    );
    assert_eq!(e.state.objects[&other].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&other));

    // Nikko-Onna
    let mut e = engine(174_031_004);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "propaganda");
    cast_onna_with_etb_target(
        &mut e,
        "nikko-onna",
        mana_gift(1, 0, 0, 0, 0, 2),
        permanent_target(enchantment),
    );
    let nikko = battlefield_object_for_card(&e, 0, "nikko-onna");
    assert_eq!(
        (e.effective_power(nikko), e.effective_toughness(nikko)),
        (Some(2), Some(2))
    );
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&enchantment));
    assert!(!e.state.players[0].graveyard.contains(&enchantment));

    // Yuki-Onna
    let mut e = engine(174_031_005);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    cast_onna_with_etb_target(
        &mut e,
        "yuki-onna",
        mana_gift(0, 0, 0, 1, 0, 3),
        permanent_target(artifact),
    );
    let yuki = battlefield_object_for_card(&e, 0, "yuki-onna");
    assert_eq!(
        (e.effective_power(yuki), e.effective_toughness(yuki)),
        (Some(3), Some(1))
    );
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&artifact));
    assert!(!e.state.players[0].graveyard.contains(&artifact));
}

#[test]
fn q174_onnas_etb_targets_allow_self_or_opponent_scope_and_stale_targets() {
    // Kemuri-Onna may target the controller and forces that player to discard exactly one card.
    let mut e = engine(174_032_001);
    let own_card = inject_card_into_hand(&mut e, 0, "island");
    let own_kept = inject_card_into_hand(&mut e, 0, "forest");
    let nonplayer = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "kemuri-onna",
        mana_gift(0, 0, 1, 0, 0, 4),
        vec![],
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(nonplayer)))
            .is_err(),
        "Kemuri-Onna must target a player"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert_eq!(e.state.objects[&nonplayer].zone, Zone::Battlefield);
    e.apply_scenario_command(0, &choose_trigger_targets(player_target(0)))
        .expect("target the controller to discard");
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("own discard choice");
    assert_eq!(choice.deciding_player_id, 0);
    assert!(
        choice.public_reveal.is_none(),
        "the discard choice is private to the controller"
    );
    assert!(choice.candidate_object_ids.contains(&own_card));
    assert!(choice.candidate_object_ids.contains(&own_kept));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![own_card]))
        .expect("controller discards the chosen card");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand, vec![own_kept]);
    assert_eq!(e.state.objects[&own_kept].zone, Zone::Hand);

    // Restricted ETB targets reject wrong kinds, and stale Kiri-Onna, Nikko-Onna and Yuki-Onna
    // targets do nothing.
    for (index, (id, payment, target_card)) in [
        ("kiri-onna", mana_gift(0, 1, 0, 0, 0, 4), "grizzly_bears"),
        ("nikko-onna", mana_gift(1, 0, 0, 0, 0, 2), "propaganda"),
        ("yuki-onna", mana_gift(0, 0, 0, 1, 0, 3), "sol_ring"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(174_032_100 + index as u64);
        let target = if target_card == "grizzly_bears" {
            inject_creature_on_battlefield(&mut e, 1, target_card)
        } else {
            inject_permanent_on_battlefield(&mut e, 1, target_card)
        };
        let wrong_target = match id {
            "kiri-onna" => inject_permanent_on_battlefield(&mut e, 1, "sol_ring"),
            "nikko-onna" => inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"),
            "yuki-onna" => inject_permanent_on_battlefield(&mut e, 1, "propaganda"),
            _ => unreachable!(),
        };
        let card = cast_from_hand(&mut e, 0, id, payment, vec![]);
        pass_both_players(&mut e);
        assert!(
            e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(wrong_target)))
                .is_err(),
            "{id}: rejects a wrong-type target"
        );
        assert_eq!(e.state.pending_triggers.len(), 1, "{id}");
        assert_eq!(
            e.state.objects[&wrong_target].zone,
            Zone::Battlefield,
            "{id}"
        );
        e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
            .expect("choose the target before it leaves");
        move_permanent_to_graveyard(&mut e, 1, target);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&target].zone, Zone::Graveyard, "{id}");
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
    }
}

#[test]
fn q174_onnas_spirit_or_arcane_cast_returns_each_creature_optional() {
    for (index, (id, payment)) in [
        ("haru-onna", mana_gift(0, 0, 0, 0, 1, 3)),
        ("kemuri-onna", mana_gift(0, 0, 1, 0, 0, 4)),
        ("kiri-onna", mana_gift(0, 1, 0, 0, 0, 4)),
        ("nikko-onna", mana_gift(1, 0, 0, 0, 0, 2)),
        ("yuki-onna", mana_gift(0, 0, 0, 1, 0, 3)),
    ]
    .into_iter()
    .enumerate()
    {
        // Spirit cast triggers the optional return; accepting returns the Onna to hand.
        let mut e = engine(174_033_000 + index as u64);
        let onna = inject_creature_on_battlefield(&mut e, 0, id);
        let _ = payment;
        cast_from_hand(
            &mut e,
            0,
            "child_of_thorns",
            mana_gift(0, 0, 0, 0, 1, 0),
            vec![],
        );
        pass_until_choice(&mut e);
        assert!(
            e.state.pending_resolution.is_some(),
            "{id}: Spirit cast offers the optional return"
        );
        answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&onna].zone,
            Zone::Hand,
            "{id}: accepting returns the Onna to hand"
        );
        assert!(e.state.players[0].hand.contains(&onna));

        // Declining keeps the Onna on the battlefield.
        let mut e = engine(174_033_100 + index as u64);
        let onna = inject_creature_on_battlefield(&mut e, 0, id);
        cast_from_hand(
            &mut e,
            0,
            "child_of_thorns",
            mana_gift(0, 0, 0, 0, 1, 0),
            vec![],
        );
        pass_until_choice(&mut e);
        answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::Decline);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&onna].zone,
            Zone::Battlefield,
            "{id}: declining leaves the Onna on the battlefield"
        );
    }
}

#[test]
fn q174_onnas_arcane_triggers_and_other_spells_do_not() {
    // Arcane spell: Rend Flesh triggers Haru-Onna's optional self return.
    let mut e = engine(174_034_001);
    let haru = inject_creature_on_battlefield(&mut e, 0, "haru-onna");
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "rend_flesh",
        mana_gift(0, 0, 1, 0, 0, 2),
        permanent_target(bear),
    );
    pass_until_choice(&mut e);
    assert!(
        e.state.pending_resolution.is_some(),
        "an Arcane spell triggers Haru-Onna"
    );
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&haru].zone, Zone::Hand);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);

    // Non-Spirit, non-Arcane spell does not trigger.
    let mut e = engine(174_034_002);
    let haru = inject_creature_on_battlefield(&mut e, 0, "haru-onna");
    cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        mana_gift(0, 0, 0, 1, 0, 0),
        player_target(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&haru].zone, Zone::Battlefield);
}

#[test]
fn q174_onnas_trigger_only_for_their_controllers_casts() {
    let mut e = engine(174_035_001);
    let haru = inject_creature_on_battlefield(&mut e, 0, "haru-onna");
    stock_library(&mut e, 0, 4);
    stock_library(&mut e, 1, 4);
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(&mut e);
    pass_priority_round(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    cast_from_hand(
        &mut e,
        1,
        "child_of_thorns",
        mana_gift(0, 0, 0, 0, 1, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.pending_resolution.is_none(),
        "an opponent's Spirit cast does not trigger your Onna"
    );
    assert_eq!(e.state.objects[&haru].zone, Zone::Battlefield);
}

#[test]
fn q174_onnas_optional_bounce_is_a_noop_when_source_already_left() {
    let mut e = engine(174_036_001);
    let haru = inject_creature_on_battlefield(&mut e, 0, "haru-onna");
    cast_from_hand(
        &mut e,
        0,
        "child_of_thorns",
        mana_gift(0, 0, 0, 0, 1, 0),
        vec![],
    );
    pass_until_choice(&mut e);
    assert!(e.state.pending_resolution.is_some());
    move_permanent_to_graveyard(&mut e, 0, haru);
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&haru].zone,
        Zone::Graveyard,
        "the stale source is not returned from the graveyard"
    );
}
