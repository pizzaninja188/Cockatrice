//! Actual-card scenarios for the queue-v197 three-family batch.
//!
//! * `q197-01-artifact-utility`: Bat'leth, Type-2 Phaser, Thrór's Map, Copper Tablet,
//!   Contagion Clasp.
//! * `q197-02-return-to-hand-creatures`: Fleeting Image, Sliptide Serpent,
//!   Noggle Bridgebreaker, Stonecloaker.
//! * `q197-03-activated-creature-abilities`: Thornscape Apprentice, Marshal of Zhalfir,
//!   Poison Dart Frog, Carnivorous Moss-Beast, Uktabi Faerie.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
use super::helpers::{choose_trigger_targets, mana_gift, player_mana, shuffle_log_count};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::state::AttachmentRecipient;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChoiceKind, RuledCommand, RuledEventBatch, SubmitResolutionChoice, TargetRef, TargetRefKind,
};

fn pid(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].id
}

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", &[]), deck_with("forest", &[])]),
    )
}

fn permanent_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn graveyard_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Graveyard as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn choose_permanent(object_id: u32) -> RuledCommand {
    submit_resolution_choice(vec![object_id])
}

fn choose_proliferate(objects: Vec<u32>, players: Vec<i32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_object_ids: objects,
            chosen_player_ids: players,
            ..Default::default()
        })),
    }
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(e, player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

// ============================================================================
// Family 01 canaries: artifact-utility permanents
// ============================================================================

#[test]
fn q197_canary_artifact_simplest_batleth() {
    let mut e = engine(197_010_001);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let card = cast_from_hand(&mut e, 0, "batleth", mana_gift(0, 0, 1, 0, 0, 2), vec![]);
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{B}}"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "entry trigger waits for target"
    );
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(target)))
        .expect("choose target creature an opponent controls");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(1), Some(1)),
        "the entry trigger gives -2/-2 until end of turn"
    );

    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, card, 0, target_object(own)).expect("activate equip {2}");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed equip {{2}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(AttachmentRecipient::Object(own)),
        "the Equipment attaches to the chosen creature"
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(2)),
        "equipped creature gets +2/+0"
    );
}

#[test]
fn q197_canary_artifact_hardest_contagion_clasp() {
    let mut e = engine(197_010_002);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let card = cast_from_hand(
        &mut e,
        0,
        "contagion_clasp",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "entry trigger waits for target"
    );
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(target)))
        .expect("choose target creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
        1,
        "the entry trigger puts one -1/-1 counter on the target"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(2), Some(2))
    );

    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    apply_ability(&mut e, 0, card, 0, vec![]).expect("activate {4}, {T}: Proliferate");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{4}}"
    );
    assert!(e.state.objects[&card].tapped, "the tap cost is paid");
    assert_eq!(e.state.stack.len(), 1);
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Proliferate parks a resolution choice");
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::Proliferate,
        "the choice is Proliferate"
    );
    assert!(pending.presentation.candidates.contains(&target));
    e.apply_scenario_command(p0, &choose_proliferate(vec![target], vec![]))
        .expect("choose the counter-bearing creature");
    assert_eq!(
        e.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
        2,
        "Proliferate adds another counter of each kind already there"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(1), Some(1))
    );
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Family 02 canaries: return-to-hand creatures
// ============================================================================

#[test]
fn q197_canary_return_simplest_fleeting_image() {
    let mut e = engine(197_020_001);
    let p0 = pid(&e, 0);
    let card = cast_from_hand(
        &mut e,
        0,
        "fleeting_image",
        mana_gift(0, 1, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    assert!(e.effective_has_keyword(card, Keyword::Flying));

    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 1));
    apply_ability(&mut e, 0, card, 0, vec![]).expect("activate {1}{U}: return this creature");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{U}}"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&card));
    assert!(!e.state.players[0].battlefield.contains(&card));
}

#[test]
fn q197_canary_return_hardest_stonecloaker() {
    let mut e = engine(197_020_002);
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let graveyard_card = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let bystander = inject_graveyard_card(&mut e, 0, "forest");
    let card = cast_from_hand(
        &mut e,
        0,
        "stonecloaker",
        mana_gift(1, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{W}}"
    );

    for _ in 0..12 {
        if e.state.pending_trigger_order.is_some() {
            break;
        }
        let player = e.state.priority_player_id();
        semantic::accepted(&mut e, player, &pass());
    }
    let order = e
        .state
        .pending_trigger_order
        .as_ref()
        .expect("two simultaneous ETB triggers require ordering");
    assert_eq!(order.deciding_player, 0);
    assert_eq!(order.candidates.len(), 2);
    let return_id = order
        .candidates
        .iter()
        .find(|candidate| candidate.ability.program.is_some())
        .expect("return trigger program")
        .object_id;
    let exile_id = order
        .candidates
        .iter()
        .find(|candidate| candidate.ability.program.is_none())
        .expect("graveyard exile trigger")
        .object_id;
    assert_ne!(return_id, exile_id);
    e.apply_scenario_command(0, &submit_trigger_order(return_id))
        .expect("place the return trigger first");
    for _ in 0..20 {
        if !e.state.pending_triggers.is_empty() {
            e.apply_scenario_command(0, &choose_trigger_targets(graveyard_target(graveyard_card)))
                .expect("target the graveyard card");
            continue;
        }
        if let Some(remaining) = e.state.pending_trigger_order.as_ref() {
            let next = remaining.candidates[0].object_id;
            e.apply_scenario_command(0, &submit_trigger_order(next))
                .expect("place the remaining trigger");
            continue;
        }
        break;
    }
    assert_eq!(e.state.stack.len(), 2, "both ETB triggers are on the stack");

    for _ in 0..80 {
        if let Some(pending) = e.state.pending_resolution.as_ref() {
            assert_eq!(
                pending.presentation.choice_kind,
                ChoiceKind::PermanentObjects
            );
            assert_eq!(pending.deciding_player, 0);
            let candidates = pending.presentation.candidates.clone();
            assert!(candidates.contains(&own_creature));
            assert!(candidates.contains(&card), "Stonecloaker can return itself");
            e.apply_scenario_command(0, &choose_permanent(own_creature))
                .expect("return the chosen creature you control");
            continue;
        }
        if e.state.stack.is_empty() {
            break;
        }
        let player = e.state.priority_player_id();
        semantic::accepted(&mut e, player, &pass());
    }
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_creature));
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(2)),
        "printed 3/2 body"
    );
    assert!(e.effective_has_keyword(card, Keyword::Flash));
    assert!(e.effective_has_keyword(card, Keyword::Flying));
    assert_eq!(e.state.objects[&graveyard_card].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&graveyard_card));
    assert_eq!(e.state.objects[&bystander].zone, Zone::Graveyard);
}

// ============================================================================
// Family 03 canaries: activated-creature abilities
// ============================================================================

#[test]
fn q197_canary_activated_simplest_carnivorous_moss_beast() {
    let mut e = engine(197_030_001);
    let p0 = pid(&e, 0);
    let card = cast_from_hand(
        &mut e,
        0,
        "carnivorous_moss-beast",
        mana_gift(0, 0, 0, 0, 2, 4),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{4}}{{G}}{{G}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(5)),
        "printed 4/5 body"
    );

    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 2, 5));
    apply_ability(&mut e, 0, card, 0, vec![])
        .expect("activate {5}{G}{G}: put a +1/+1 counter on this creature");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{5}}{{G}}{{G}}"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "one +1/+1 counter"
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(6)),
        "the counter raises the printed body by +1/+1"
    );
}

#[test]
fn q197_canary_activated_hardest_thornscape_apprentice() {
    let mut e = engine(197_030_002);
    let p0 = pid(&e, 0);
    let card = cast_from_hand(
        &mut e,
        0,
        "thornscape_apprentice",
        mana_gift(0, 0, 0, 0, 1, 0),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{G}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );

    // The printed {T} abilities require a ready creature; advance to the next own main phase.
    let p1 = pid(&e, 1);
    end_active_turn(&mut e, p0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), p1);
    end_active_turn(&mut e, p1);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), p0);

    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, card, 0, target_object(target))
        .expect("activate {R}, {T}: target creature gains first strike");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{R}}"
    );
    assert!(e.state.objects[&card].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(target, Keyword::FirstStrike));

    e.state.objects.get_mut(&card).expect("apprentice").tapped = false;
    let tapped_target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(1, 0, 0, 0, 0, 0));
    apply_ability(&mut e, 0, card, 1, target_object(tapped_target))
        .expect("activate {W}, {T}: tap target creature");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{W}}"
    );
    assert!(e.state.objects[&card].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&tapped_target].tapped);
}

fn put_on_top(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_library_card(e, player, card_id);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

fn clear_hands(e: &mut GameEngine) {
    for player in [0usize, 1] {
        let cards: Vec<u32> = e.state.players[player].hand.drain(..).collect();
        for oid in cards {
            e.state.objects.get_mut(&oid).expect("hand card").zone = Zone::Library;
            e.state.players[player].library.push_back(oid);
        }
    }
}

fn pass_turn_to_next_upkeep(e: &mut GameEngine, active: i32) {
    while e.state.turn_step != TurnStep::Main1 {
        pass_both_players(e);
    }
    for player in 0..2 {
        while e.state.players[player].hand.len() > 5 {
            let oid = e.state.players[player].hand.pop().expect("nonempty hand");
            e.state.players[player].graveyard.push(oid);
            e.state.objects.get_mut(&oid).expect("object").zone = Zone::Graveyard;
        }
    }
    end_active_turn(e, active);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
}

fn advance_to_next_upkeep(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..240 {
        if e.state.turn_instance > starting_turn && e.state.turn_step == TurnStep::Upkeep {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        let _ = e.apply_scenario_command(priority, &pass());
    }
    panic!("turn advancement stalled before the next upkeep");
}

fn clear_pool(e: &mut GameEngine, player: usize) {
    let pool = e.state.players[player].mana_pool.ordinary_mut();
    pool.white = 0;
    pool.blue = 0;
    pool.black = 0;
    pool.red = 0;
    pool.green = 0;
    pool.colorless = 0;
}

fn advance_to_next_own_turn(e: &mut GameEngine) {
    let p0 = pid(e, 0);
    let p1 = pid(e, 1);
    end_active_turn(e, p0);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p1, "opponent turn");
    end_active_turn(e, p1);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p0, "own next turn");
}

fn move_graveyard_to_hand(e: &mut GameEngine, player: usize, object: u32) {
    e.state.players[player]
        .graveyard
        .retain(|candidate| *candidate != object);
    e.state.players[player].hand.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Hand;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

fn pass_until_choice(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = RuledEventBatch::default();
    for _ in 0..32 {
        if e.state.pending_resolution.is_some() {
            return last;
        }
        let player = e.state.priority_player_id();
        last = e
            .apply_scenario_command(player, &pass())
            .expect("pass until resolution choice");
    }
    panic!("expected a pending resolution choice");
}

// ============================================================================
// Family 01 additional actual-card scenarios
// ============================================================================

#[test]
fn q197_batleth_entry_target_scope_expiry_and_equip_rules() {
    let mut e = engine(197_011_001);
    let p0 = pid(&e, 0);
    let large = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let row_card = cast_from_hand(&mut e, 0, "batleth", mana_gift(0, 0, 1, 0, 0, 2), vec![]);
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&row_card].zone, Zone::Battlefield);
    assert_eq!(e.state.pending_triggers.len(), 1);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(own)))
            .is_err(),
        "the trigger cannot target the controller's own creature"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(large)))
        .expect("target opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(large), e.effective_toughness(large)),
        (Some(2), Some(2)),
        "4/4 gets -2/-2"
    );
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(large), e.effective_toughness(large)),
        (Some(4), Some(4)),
        "-2/-2 expires during cleanup"
    );

    // Equip grants exactly +2/+0 to the chosen controlled creature and moves on re-equip.
    let mut equip = engine(197_011_005);
    let p0_id = pid(&equip, 0);
    let equip_card = inject_card_into_hand(&mut equip, 0, "batleth");
    let own_first = inject_creature_with_stats(&mut equip, 0, "grizzly_bears", 2, 2);
    let own_second = inject_creature_with_stats(&mut equip, 0, "grizzly_bears", 2, 2);
    let opponent_creature = inject_creature_with_stats(&mut equip, 1, "grizzly_bears", 2, 2);
    give_mana(&mut equip, p0_id, mana_gift(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&equip, 0, "batleth");
    equip
        .apply_scenario_command(p0_id, &cast_spell(slot, vec![]))
        .expect("cast Bat'leth");
    pass_both_players(&mut equip);
    equip
        .apply_scenario_command(
            p0_id,
            &choose_trigger_targets(permanent_target(opponent_creature)),
        )
        .expect("target opponent creature");
    resolve_entire_stack_two_player(&mut equip);
    assert_eq!(equip.state.objects[&equip_card].zone, Zone::Battlefield);
    give_mana(&mut equip, p0_id, mana_gift(0, 0, 0, 0, 0, 2));
    let pool_before = player_mana(&equip, 0);
    assert!(
        apply_ability(
            &mut equip,
            0,
            equip_card,
            0,
            target_object(opponent_creature)
        )
        .is_err(),
        "equip targets only a creature you control"
    );
    assert_eq!(player_mana(&equip, 0), pool_before);
    assert_eq!(equip.state.objects[&equip_card].attached_to, None);
    apply_ability(&mut equip, 0, equip_card, 0, target_object(own_first))
        .expect("equip own creature");
    assert_eq!(player_mana(&equip, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut equip);
    assert_eq!(
        equip.state.objects[&equip_card].attached_to,
        Some(AttachmentRecipient::Object(own_first))
    );
    assert_eq!(
        (
            equip.effective_power(own_first),
            equip.effective_toughness(own_first)
        ),
        (Some(4), Some(2))
    );
    assert_eq!(
        (
            equip.effective_power(opponent_creature),
            equip.effective_toughness(opponent_creature)
        ),
        (Some(2), Some(2))
    );
    give_mana(&mut equip, p0_id, mana_gift(0, 0, 0, 0, 0, 2));
    apply_ability(&mut equip, 0, equip_card, 0, target_object(own_second))
        .expect("re-equip to second creature");
    resolve_entire_stack_two_player(&mut equip);
    assert_eq!(
        (
            equip.effective_power(own_first),
            equip.effective_toughness(own_first)
        ),
        (Some(2), Some(2)),
        "old host loses the bonus"
    );
    assert_eq!(
        (
            equip.effective_power(own_second),
            equip.effective_toughness(own_second)
        ),
        (Some(4), Some(2))
    );

    // Foreign controller cannot activate the equip ability.
    give_mana(&mut equip, 1, mana_gift(0, 0, 0, 0, 0, 2));
    let foreign_pool = player_mana(&equip, 1);
    assert!(
        apply_ability(&mut equip, 1, equip_card, 0, target_object(own_first)).is_err(),
        "a foreign controller cannot equip"
    );
    assert_eq!(player_mana(&equip, 1), foreign_pool);

    // On the opponent's turn, equip is not available at sorcery speed.
    end_active_turn(&mut equip, p0_id);
    assert_eq!(equip.state.active_player_id(), 1);
    give_mana(&mut equip, p0_id, mana_gift(0, 0, 0, 0, 0, 2));
    assert!(
        apply_ability(&mut equip, 0, equip_card, 0, target_object(own_first)).is_err(),
        "equip only as a sorcery"
    );

    // Stale entry target: destroying the target before trigger resolution leaves no effect.
    let mut stale = engine(197_011_002);
    let stale_target = inject_creature_with_stats(&mut stale, 1, "hill_giant", 4, 4);
    let _stale_card = cast_from_hand(
        &mut stale,
        0,
        "batleth",
        mana_gift(0, 0, 1, 0, 0, 2),
        vec![],
    );
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(stale_target)))
        .expect("target");
    move_permanent_to_graveyard(&mut stale, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&stale_target].zone, Zone::Graveyard);
    assert!(stale.state.stack.is_empty());

    // No legal target: the entry trigger is removed and the Equipment still enters.
    let mut none = engine(197_011_003);
    let only_own = inject_creature_with_stats(&mut none, 0, "grizzly_bears", 2, 2);
    let bare = cast_from_hand(&mut none, 0, "batleth", mana_gift(0, 0, 1, 0, 0, 2), vec![]);
    pass_both_players(&mut none);
    assert!(none.state.pending_triggers.is_empty());
    assert_eq!(none.state.objects[&bare].zone, Zone::Battlefield);
    assert_eq!(
        (
            none.effective_power(only_own),
            none.effective_toughness(only_own)
        ),
        (Some(2), Some(2)),
        "no legal target means no shrink"
    );

    // A 2/2 target dies to the state-based action for zero toughness.
    let mut kill = engine(197_011_004);
    let victim = inject_creature_with_stats(&mut kill, 1, "grizzly_bears", 2, 2);
    let _kill_card = cast_from_hand(&mut kill, 0, "batleth", mana_gift(0, 0, 1, 0, 0, 2), vec![]);
    pass_both_players(&mut kill);
    kill.apply_scenario_command(0, &choose_trigger_targets(permanent_target(victim)))
        .expect("target");
    resolve_entire_stack_two_player(&mut kill);
    assert_eq!(kill.state.objects[&victim].zone, Zone::Graveyard);
}

#[test]
fn q197_type_2_phaser_taps_stuns_and_equips() {
    let mut e = engine(197_011_010);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    e.state.objects.get_mut(&target).expect("target").tapped = true;
    let card = cast_from_hand(
        &mut e,
        0,
        "type-2_phaser",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    assert!(e
        .apply_scenario_command(p0, &choose_trigger_targets(permanent_target(own)))
        .is_err());
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(target)))
        .expect("target opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&target].tapped);
    assert_eq!(
        e.state.objects[&target].counter_count(CounterKind::Stun),
        1,
        "an already-tapped legal target still gets the stun counter"
    );

    // Equip grants exactly +3/+0 and moves.
    let p0_id = pid(&e, 0);
    give_mana(&mut e, p0_id, mana_gift(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, card, 0, target_object(own)).expect("equip {3}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(AttachmentRecipient::Object(own))
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(5), Some(2)),
        "equipped creature gets +3/+0"
    );
    let second = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0_id, mana_gift(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, card, 0, target_object(second)).expect("re-equip");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "old host loses the bonus"
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(5), Some(2))
    );

    // The stun counter replaces the target's next untap and is removed instead.
    advance_to_next_upkeep(&mut e);
    assert!(e.state.objects[&target].tapped);
    assert_eq!(e.state.objects[&target].counter_count(CounterKind::Stun), 0);

    // Stale entry target and foreign equip target.
    let mut stale = engine(197_011_011);
    let stale_target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let _stale_card = cast_from_hand(
        &mut stale,
        0,
        "type-2_phaser",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(stale_target)))
        .expect("target");
    move_permanent_to_graveyard(&mut stale, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&stale_target].zone, Zone::Graveyard);
    assert!(stale.state.stack.is_empty());

    let mut foreign = engine(197_011_012);
    let _own = inject_creature_with_stats(&mut foreign, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut foreign, 1, "grizzly_bears", 2, 2);
    let _enemy_target = inject_creature_with_stats(&mut foreign, 0, "grizzly_bears", 2, 2);
    let equ = cast_from_hand(
        &mut foreign,
        0,
        "type-2_phaser",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    pass_both_players(&mut foreign);
    foreign
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(enemy)))
        .expect("target");
    resolve_entire_stack_two_player(&mut foreign);
    give_mana(&mut foreign, 1, mana_gift(0, 0, 0, 0, 0, 3));
    let before = player_mana(&foreign, 1);
    assert!(
        apply_ability(&mut foreign, 1, equ, 0, target_object(enemy)).is_err(),
        "a foreign controller cannot activate this Equipment's equip ability"
    );
    assert_eq!(player_mana(&foreign, 1), before);
}

#[test]
fn q197_thrors_map_basic_search_and_loot_program() {
    let mut e = engine(197_011_020);
    let p0 = pid(&e, 0);
    clear_hands(&mut e);
    let basic = inject_library_card(&mut e, 0, "forest");
    let nonbasic = inject_library_card(&mut e, 0, "grizzly_bears");
    let opponent_basic = inject_library_card(&mut e, 1, "island");
    let card = cast_from_hand(&mut e, 0, "thrors_map", mana_gift(0, 0, 0, 0, 0, 2), vec![]);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("basic-land search parks");
    assert_eq!(pending.deciding_player, 0);
    let candidates = pending.presentation.candidates.clone();
    assert!(candidates.contains(&basic), "own basic land is offered");
    assert!(
        !candidates.contains(&nonbasic),
        "nonbasic is not a basic land"
    );
    assert!(
        !candidates.contains(&opponent_basic),
        "opponent's library is not searched"
    );
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![basic]))
        .expect("choose the basic land");
    assert_eq!(e.state.objects[&basic].zone, Zone::Hand);
    assert_eq!(shuffle_log_count(&completion, 0), 1, "one shuffle");
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);

    // Draw a card, then discard a card: private mandatory discard after the draw.
    let top = put_on_top(&mut e, 0, "grizzly_bears");
    let known_hand = inject_card_into_hand(&mut e, 0, "hill_giant");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, card, 0, vec![]).expect("activate {2}, {T}: loot");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&card].tapped);
    let batch = pass_until_choice(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand, "top card was drawn");
    let wire = find_resolution_choice(&batch).expect("discard choice event");
    assert_eq!(wire.choice_kind(), ChoiceKind::HandCards);
    assert!(
        wire.public_reveal.is_none(),
        "the discard choice is private"
    );
    let choice = e
        .state
        .pending_resolution
        .as_ref()
        .expect("mandatory discard");
    assert_eq!(choice.presentation.choice_kind, ChoiceKind::HandCards);
    assert_eq!(choice.deciding_player, 0);
    assert_eq!((choice.presentation.min, choice.presentation.max), (1, 1));
    assert!(choice.presentation.candidates.contains(&top));
    assert!(choice.presentation.candidates.contains(&known_hand));
    assert!(
        e.apply_scenario_command(p0, &submit_resolution_choice(vec![]))
            .is_err(),
        "an empty discard is rejected"
    );
    assert!(
        e.apply_scenario_command(1, &submit_resolution_choice(vec![top]))
            .is_err(),
        "only the controller may answer the private discard"
    );
    e.apply_scenario_command(p0, &submit_resolution_choice(vec![known_hand]))
        .expect("discard the known card");
    assert_eq!(e.state.objects[&known_hand].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "draw 1 then discard 1"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand.len(), opponent_hand_before);
    assert!(e.state.stack.is_empty());

    // Loot ability rejects underfunded/tapped/foreign activation atomically.
    let mut under = engine(197_011_021);
    let _m = inject_permanent_on_battlefield(&mut under, 0, "thrors_map");
    let source = battlefield_object_for_card(&under, 0, "thrors_map");
    give_mana(&mut under, 0, mana_gift(0, 0, 0, 0, 0, 1));
    let before_pool = player_mana(&under, 0);
    assert!(apply_ability(&mut under, 0, source, 0, vec![]).is_err());
    assert_eq!(player_mana(&under, 0), before_pool);
    under.state.objects.get_mut(&source).expect("map").tapped = true;
    give_mana(&mut under, 0, mana_gift(0, 0, 0, 0, 0, 2));
    assert!(apply_ability(&mut under, 0, source, 0, vec![]).is_err());
    under.state.objects.get_mut(&source).expect("map").tapped = false;
    give_mana(&mut under, 0, mana_gift(0, 0, 0, 0, 0, 2));
    let foreign_pool = player_mana(&under, 1);
    assert!(apply_ability(&mut under, 1, source, 0, vec![]).is_err());
    assert_eq!(player_mana(&under, 1), foreign_pool);
}

#[test]
fn q197_copper_tablet_hits_each_upkeep_player() {
    let mut e = engine(197_011_030);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let card = cast_from_hand(
        &mut e,
        0,
        "copper_tablet",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    pass_turn_to_next_upkeep(&mut e, p0);
    assert_eq!(e.state.stack.len(), 1, "upkeep trigger on the stack");
    assert_eq!(
        e.state.stack[0].controller, 0,
        "trigger belongs to the artifact's controller"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 19));

    pass_turn_to_next_upkeep(&mut e, p1);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (19, 19),
        "each player's own upkeep damages that player"
    );
}

#[test]
fn q197_contagion_clasp_target_and_proliferate_rulings() {
    // Mandatory target can be the controller's own creature; +/-1 counters cancel in pairs.
    let mut e = engine(197_011_040);
    let p0 = pid(&e, 0);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    e.state
        .objects
        .get_mut(&own)
        .expect("own creature")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(3))
    );
    let clasp_card = cast_from_hand(
        &mut e,
        0,
        "contagion_clasp",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&clasp_card].zone, Zone::Battlefield);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(own)))
        .expect("the only creature is the controller's and is a legal mandatory target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&own].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "+1/+1 and -1/-1 counters are removed in pairs"
    );
    assert_eq!(
        e.state.objects[&own].counter_count(CounterKind::MinusOneMinusOne),
        0
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2))
    );

    // No legal creature removes the entry trigger.
    let mut none = engine(197_011_041);
    let _clasp = cast_from_hand(
        &mut none,
        0,
        "contagion_clasp",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    pass_both_players(&mut none);
    assert!(none.state.pending_triggers.is_empty());
    assert!(none.state.stack.is_empty());

    // A stale entry target fizzles without placing a counter.
    let mut stale = engine(197_011_043);
    let stale_target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let _stale_clasp = cast_from_hand(
        &mut stale,
        0,
        "contagion_clasp",
        mana_gift(0, 0, 0, 0, 0, 2),
        vec![],
    );
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(stale_target)))
        .expect("target");
    move_permanent_to_graveyard(&mut stale, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&stale_target].zone, Zone::Graveyard);
    assert_eq!(
        stale.state.objects[&stale_target].counter_count(CounterKind::MinusOneMinusOne),
        0
    );
    assert!(stale.state.stack.is_empty());

    // Proliferate choices: zero allowed and still triggers WheneverYouProliferate; opponents,
    // multi-kind permanents and players with counters are legal; graveyard cards are not.
    let mut p = engine(197_011_042);
    let clasp = inject_permanent_on_battlefield(&mut p, 0, "contagion_clasp");
    let ezuri = inject_creature_with_stats(&mut p, 0, "ezuri,_stalker_of_spheres", 3, 4);
    assert_eq!(p.state.objects[&clasp].zone, Zone::Battlefield);
    assert_eq!(p.state.objects[&ezuri].zone, Zone::Battlefield);
    let own_bear = inject_creature_with_stats(&mut p, 0, "grizzly_bears", 2, 2);
    let opp_giant = inject_creature_with_stats(&mut p, 1, "hill_giant", 4, 4);
    let artifact = inject_permanent_on_battlefield(&mut p, 0, "short_sword");
    p.state
        .objects
        .get_mut(&own_bear)
        .expect("own bear")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    p.state
        .objects
        .get_mut(&opp_giant)
        .expect("opp giant")
        .set_counter(CounterKind::MinusOneMinusOne, 1);
    {
        let art = p.state.objects.get_mut(&artifact).expect("artifact");
        art.set_counter(CounterKind::PlusOnePlusOne, 1);
        art.set_counter(CounterKind::Charge, 1);
    }
    let grave_bear = inject_graveyard_card(&mut p, 0, "grizzly_bears");
    p.state
        .objects
        .get_mut(&grave_bear)
        .expect("grave bear")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    let p0_index = p.state.player_idx(p0).expect("p0");
    let p1 = p.state.players[1].id;
    let p1_index = p.state.player_idx(p1).expect("p1");
    p.state.players[p0_index]
        .counters
        .insert(CounterKind::Poison, 1);
    p.state.players[p1_index]
        .counters
        .insert(CounterKind::Poison, 1);
    let top = put_on_top(&mut p, 0, "storm_crow");
    let hand_before = p.state.players[0].hand.len();

    let activate_clasp = |e: &mut GameEngine| {
        give_mana(e, p0, mana_gift(0, 0, 0, 0, 0, 4));
        apply_ability(e, 0, clasp, 0, vec![]).expect("activate {4}, {T}: Proliferate");
        assert_eq!(player_mana(e, 0), (0, 0, 0, 0, 0, 0));
        for _ in 0..12 {
            if e.state.pending_resolution.is_some() {
                break;
            }
            let actor = e.state.priority_player_id();
            semantic::accepted(e, actor, &pass());
        }
    };

    activate_clasp(&mut p);
    let pending = p
        .state
        .pending_resolution
        .as_ref()
        .expect("proliferate choice");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::Proliferate);
    assert_eq!(pending.deciding_player, 0);
    assert!(!pending.presentation.candidates.contains(&grave_bear));
    assert!(pending.presentation.candidates.contains(&own_bear));
    assert!(pending.presentation.candidates.contains(&opp_giant));
    assert!(pending.presentation.candidates.contains(&artifact));
    assert!(p
        .apply_scenario_command(p0, &choose_proliferate(vec![grave_bear], vec![]))
        .is_err());
    assert!(
        p.apply_scenario_command(p1, &choose_proliferate(vec![], vec![]))
            .is_err(),
        "only the controller answers the Proliferate choice"
    );
    assert!(p.state.pending_resolution.is_some());
    p.apply_scenario_command(p0, &choose_proliferate(vec![], vec![]))
        .expect("choosing zero is legal");
    assert_eq!(
        p.state.players[p0_index].counters.get(&CounterKind::Poison),
        Some(&1),
        "zero chosen leaves counters unchanged"
    );
    resolve_entire_stack_two_player(&mut p);
    assert_eq!(
        p.state.objects[&top].zone,
        Zone::Hand,
        "WheneverYouProliferate still triggers after choosing zero recipients"
    );
    assert_eq!(p.state.players[0].hand.len(), hand_before + 1);

    // Second activation chooses an opponent permanent, multi-kind artifact and opponent player.
    p.state.objects.get_mut(&clasp).expect("clasp").tapped = false;
    activate_clasp(&mut p);
    let pending = p
        .state
        .pending_resolution
        .as_ref()
        .expect("proliferate choice");
    assert_eq!(pending.deciding_player, 0);
    assert!(p
        .apply_scenario_command(p0, &choose_proliferate(vec![opp_giant, artifact], vec![p1]))
        .is_ok());
    assert_eq!(
        p.state.objects[&opp_giant].counter_count(CounterKind::MinusOneMinusOne),
        2
    );
    assert_eq!(
        p.state.objects[&artifact].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "one more of each existing kind"
    );
    assert_eq!(
        p.state.objects[&artifact].counter_count(CounterKind::Charge),
        2
    );
    assert_eq!(
        p.state.objects[&own_bear].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "unchosen permanent unchanged"
    );
    assert_eq!(
        p.state.objects[&grave_bear].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "nonbattlefield permanent unchanged"
    );
    assert_eq!(
        p.state.players[p1_index].counters.get(&CounterKind::Poison),
        Some(&2),
        "opponent player counter proliferates"
    );
    assert_eq!(
        p.state.players[p0_index].counters.get(&CounterKind::Poison),
        Some(&1),
        "unchosen player unchanged"
    );
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else if m.c > 0 {
        m.c -= 1;
    }
    m
}

// ============================================================================
// Family 02 additional actual-card scenarios
// ============================================================================

#[test]
fn q197_self_bounce_cards_cast_return_and_rejections() {
    let cases = [
        (
            "fleeting_image",
            mana_gift(0, 1, 0, 0, 0, 2),
            mana_gift(0, 1, 0, 0, 0, 1),
            (2, 1),
            true,
        ),
        (
            "sliptide_serpent",
            mana_gift(0, 2, 0, 0, 0, 4),
            mana_gift(0, 1, 0, 0, 0, 3),
            (4, 4),
            false,
        ),
    ];
    for (index, (id, cast_cost, ability_cost, body, flying)) in cases.into_iter().enumerate() {
        let mut e = engine(197_021_000 + index as u64);
        let p0 = pid(&e, 0);
        let p1 = pid(&e, 1);
        let card = cast_from_hand(&mut e, 0, id, cast_cost, vec![]);
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact cast cost"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(body.0), Some(body.1)),
            "{id}: printed body"
        );
        assert_eq!(
            e.effective_has_keyword(card, Keyword::Flying),
            flying,
            "{id}: printed Flying"
        );

        // Underfunded/missing-color activation is rejected atomically.
        let short = underfunded(ability_cost);
        give_mana(
            &mut e,
            p0,
            ManaGift {
                w: short.w,
                u: short.u,
                b: short.b,
                r: short.r,
                g: short.g,
                c: short.c,
            },
        );
        let before = player_mana(&e, 0);
        assert!(
            apply_ability(&mut e, 0, card, 0, vec![]).is_err(),
            "{id}: underfunded activation is rejected"
        );
        assert_eq!(
            player_mana(&e, 0),
            before,
            "{id}: no mana spent on rejection"
        );
        assert!(!e.state.objects[&card].tapped);
        assert!(e.state.stack.is_empty());

        // Foreign controller cannot activate the ability.
        give_mana(
            &mut e,
            p1,
            ManaGift {
                w: ability_cost.w,
                u: ability_cost.u,
                b: ability_cost.b,
                r: ability_cost.r,
                g: ability_cost.g,
                c: ability_cost.c,
            },
        );
        let foreign_before = player_mana(&e, 1);
        assert!(
            apply_ability(&mut e, 1, card, 0, vec![]).is_err(),
            "{id}: foreign activation is rejected"
        );
        assert_eq!(player_mana(&e, 1), foreign_before);
        assert!(e.state.stack.is_empty());

        // A source that leaves before resolution does not return from the graveyard.
        let mut stale = engine(197_022_000 + index as u64);
        let stale_card = cast_from_hand(&mut stale, 0, id, cast_cost, vec![]);
        resolve_entire_stack_two_player(&mut stale);
        let stale_pid = pid(&stale, 0);
        give_mana(
            &mut stale,
            stale_pid,
            ManaGift {
                w: ability_cost.w,
                u: ability_cost.u,
                b: ability_cost.b,
                r: ability_cost.r,
                g: ability_cost.g,
                c: ability_cost.c,
            },
        );
        apply_ability(&mut stale, 0, stale_card, 0, vec![])
            .unwrap_or_else(|error| panic!("{id}: activate: {error:?}"));
        move_permanent_to_graveyard(&mut stale, 0, stale_card);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(stale.state.objects[&stale_card].zone, Zone::Graveyard);
        assert!(!stale.state.players[0].hand.contains(&stale_card));
        assert!(stale.state.stack.is_empty());

        // Successful activation returns the card to its owner's hand and it can be recast.
        let mut ok = engine(197_023_000 + index as u64);
        let ok_card = cast_from_hand(&mut ok, 0, id, cast_cost, vec![]);
        resolve_entire_stack_two_player(&mut ok);
        let ok_pid = pid(&ok, 0);
        give_mana(
            &mut ok,
            ok_pid,
            ManaGift {
                w: ability_cost.w,
                u: ability_cost.u,
                b: ability_cost.b,
                r: ability_cost.r,
                g: ability_cost.g,
                c: ability_cost.c,
            },
        );
        apply_ability(&mut ok, 0, ok_card, 0, vec![])
            .unwrap_or_else(|error| panic!("{id}: activate: {error:?}"));
        assert_eq!(player_mana(&ok, 0), (0, 0, 0, 0, 0, 0));
        assert_eq!(ok.state.stack.len(), 1);
        resolve_entire_stack_two_player(&mut ok);
        assert_eq!(ok.state.objects[&ok_card].zone, Zone::Hand);
        assert!(ok.state.players[0].hand.contains(&ok_card));
        let hand_slot = hand_index_for_card(&ok, 0, id);
        let ok_pid = pid(&ok, 0);
        give_mana(
            &mut ok,
            ok_pid,
            ManaGift {
                w: cast_cost.w,
                u: cast_cost.u,
                b: cast_cost.b,
                r: cast_cost.r,
                g: cast_cost.g,
                c: cast_cost.c,
            },
        );
        ok.apply_scenario_command(pid(&ok, 0), &cast_spell(hand_slot, vec![]))
            .unwrap_or_else(|error| panic!("{id}: recast: {error:?}"));
        resolve_entire_stack_two_player(&mut ok);
        assert_eq!(ok.state.objects[&ok_card].zone, Zone::Battlefield);
        assert_eq!(
            (ok.effective_power(ok_card), ok.effective_toughness(ok_card)),
            (Some(body.0), Some(body.1))
        );
    }
}

#[test]
fn q197_noggle_bridgebreaker_hybrid_cost_and_land_return_paths() {
    for (index, payment) in [
        mana_gift(0, 2, 0, 0, 0, 2),
        mana_gift(0, 0, 0, 2, 0, 2),
        mana_gift(0, 1, 0, 1, 0, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(197_021_100 + index as u64);
        let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
        let card = cast_from_hand(&mut e, 0, "noggle_bridgebreaker", payment, vec![]);
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "hybrid payment paid exactly"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(4), Some(3)),
            "printed 4/3 body"
        );
        assert_eq!(
            e.state.objects[&land].zone,
            Zone::Hand,
            "land returned to hand"
        );
        assert!(e.state.players[0].hand.contains(&land));
    }

    // Candidate scope: only lands the controller controls, not an opponent's lands.
    let mut e = engine(197_021_110);
    let own_forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let own_island = inject_permanent_on_battlefield(&mut e, 0, "island");
    let enemy_land = inject_permanent_on_battlefield(&mut e, 1, "swamp");
    let card = cast_from_hand(
        &mut e,
        0,
        "noggle_bridgebreaker",
        mana_gift(0, 1, 0, 1, 0, 2),
        vec![],
    );
    pass_both_players(&mut e);
    pass_until_choice(&mut e);
    let choice = e.state.pending_resolution.as_ref().expect("choose land");
    assert_eq!(
        choice.presentation.choice_kind,
        ChoiceKind::PermanentObjects
    );
    assert_eq!(choice.deciding_player, 0);
    assert!(choice.presentation.candidates.contains(&own_forest));
    assert!(choice.presentation.candidates.contains(&own_island));
    assert!(
        !choice.presentation.candidates.contains(&enemy_land),
        "opponent's land is not offered"
    );
    assert!(
        e.apply_scenario_command(0, &choose_permanent(enemy_land))
            .is_err(),
        "an opponent's land is rejected"
    );
    e.apply_scenario_command(0, &choose_permanent(own_island))
        .expect("return own island");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_island].zone, Zone::Hand);
    assert_eq!(e.state.objects[&own_forest].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&enemy_land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);

    // No controlled lands: the trigger resolves without a return or error.
    let mut no_land = engine(197_021_111);
    let _enemy = inject_permanent_on_battlefield(&mut no_land, 1, "forest");
    let bare = cast_from_hand(
        &mut no_land,
        0,
        "noggle_bridgebreaker",
        mana_gift(0, 1, 0, 1, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut no_land);
    assert_eq!(no_land.state.objects[&bare].zone, Zone::Battlefield);
    assert!(no_land.state.pending_resolution.is_none());
    assert!(no_land.state.stack.is_empty());
    assert_eq!(no_land.state.objects[&_enemy].zone, Zone::Battlefield);

    // A foreign-owned land controlled by this player returns to its owner's hand.
    let mut foreign = engine(197_021_112);
    let foreign_land = inject_creature_under_foreign_control(&mut foreign, 1, 0, "forest");
    let _f = cast_from_hand(
        &mut foreign,
        0,
        "noggle_bridgebreaker",
        mana_gift(0, 1, 0, 1, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut foreign);
    assert_eq!(foreign.state.objects[&foreign_land].zone, Zone::Hand);
    assert!(foreign.state.players[1].hand.contains(&foreign_land));
    assert!(!foreign.state.players[0].hand.contains(&foreign_land));
}

fn place_stonecloaker_triggers(
    e: &mut GameEngine,
    return_first: bool,
    graveyard_target_oid: Option<u32>,
) {
    for _ in 0..16 {
        if e.state.pending_trigger_order.is_some() {
            break;
        }
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
    let order = e
        .state
        .pending_trigger_order
        .as_ref()
        .expect("Stonecloaker ETB triggers require ordering");
    let return_id = order
        .candidates
        .iter()
        .find(|candidate| candidate.ability.program.is_some())
        .expect("return trigger program")
        .object_id;
    let exile_id = order
        .candidates
        .iter()
        .find(|candidate| candidate.ability.program.is_none())
        .expect("graveyard exile trigger")
        .object_id;
    let first = if return_first { return_id } else { exile_id };
    e.apply_scenario_command(0, &submit_trigger_order(first))
        .expect("choose trigger order");
    for _ in 0..24 {
        if !e.state.pending_triggers.is_empty() {
            let target = graveyard_target_oid.expect("graveyard trigger needs a target");
            e.apply_scenario_command(0, &choose_trigger_targets(graveyard_target(target)))
                .expect("choose target card in a graveyard");
            continue;
        }
        if let Some(remaining) = e.state.pending_trigger_order.as_ref() {
            let next = remaining.candidates[0].object_id;
            e.apply_scenario_command(0, &submit_trigger_order(next))
                .expect("place remaining trigger");
            continue;
        }
        break;
    }
}

fn finish_stonecloaker_stack(e: &mut GameEngine, mut pick: impl FnMut(&[u32]) -> u32) {
    for _ in 0..80 {
        if let Some(pending) = e.state.pending_resolution.as_ref() {
            assert_eq!(
                pending.presentation.choice_kind,
                ChoiceKind::PermanentObjects
            );
            assert_eq!(pending.deciding_player, 0);
            let candidates = pending.presentation.candidates.clone();
            let chosen = pick(&candidates);
            e.apply_scenario_command(0, &choose_permanent(chosen))
                .expect("choose returned creature");
            continue;
        }
        if e.state.stack.is_empty() {
            break;
        }
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q197_stonecloaker_alone_returns_itself_and_flashes() {
    // Alone: it must return itself and the targeted graveyard trigger still resolves.
    let mut e = engine(197_021_200);
    let graveyard_card = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "stonecloaker",
        mana_gift(1, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    place_stonecloaker_triggers(&mut e, true, Some(graveyard_card));
    finish_stonecloaker_stack(&mut e, |candidates| {
        assert_eq!(
            candidates,
            &[card],
            "the source is the only creature you control"
        );
        card
    });
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&card));
    assert_eq!(e.state.objects[&graveyard_card].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&graveyard_card));

    // Flash: cast on the opponent's upkeep.
    let mut flash = engine(197_021_201);
    let own = inject_creature_with_stats(&mut flash, 0, "grizzly_bears", 2, 2);
    let gy = inject_graveyard_card(&mut flash, 1, "forest");
    end_active_turn(&mut flash, 0);
    assert_eq!(flash.state.active_player_id(), 1);
    assert_eq!(flash.state.turn_step, TurnStep::Upkeep);
    flash
        .apply_scenario_command(1, &pass())
        .expect("opponent passes in upkeep");
    let card = inject_card_into_hand(&mut flash, 0, "stonecloaker");
    give_mana(&mut flash, 0, mana_gift(1, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&flash, 0, "stonecloaker");
    flash
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("Flash permits casting on the opponent's turn");
    assert_eq!(flash.state.stack.len(), 1);
    place_stonecloaker_triggers(&mut flash, true, Some(gy));
    finish_stonecloaker_stack(&mut flash, |candidates| {
        assert!(candidates.contains(&card));
        assert!(candidates.contains(&own));
        own
    });
    assert!(flash.state.stack.is_empty());
    assert_eq!(flash.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(flash.state.objects[&own].zone, Zone::Hand);
    assert_eq!(flash.state.objects[&gy].zone, Zone::Exile);
}

#[test]
fn q197_stonecloaker_order_exile_scope_stale_and_validation() {
    for (index, return_first) in [false, true].into_iter().enumerate() {
        let mut e = engine(197_021_300 + index as u64);
        let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let gy = inject_graveyard_card(&mut e, 0, "storm_crow");
        let card = cast_from_hand(
            &mut e,
            0,
            "stonecloaker",
            mana_gift(1, 0, 0, 0, 0, 2),
            vec![],
        );
        place_stonecloaker_triggers(&mut e, return_first, Some(gy));
        assert_eq!(e.state.stack.len(), 2);
        finish_stonecloaker_stack(&mut e, |candidates| {
            assert!(candidates.contains(&card));
            assert!(candidates.contains(&own));
            own
        });
        assert_eq!(e.state.objects[&own].zone, Zone::Hand);
        assert_eq!(e.state.objects[&gy].zone, Zone::Exile);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    }

    // Target rejection and stale graveyard target.
    let mut bad = engine(197_021_310);
    let own = inject_creature_with_stats(&mut bad, 0, "grizzly_bears", 2, 2);
    let gy = inject_graveyard_card(&mut bad, 1, "storm_crow");
    let bystander = inject_graveyard_card(&mut bad, 0, "forest");
    let card = cast_from_hand(
        &mut bad,
        0,
        "stonecloaker",
        mana_gift(1, 0, 0, 0, 0, 2),
        vec![],
    );
    for _ in 0..16 {
        if bad.state.pending_trigger_order.is_some() {
            break;
        }
        let player = bad.state.priority_player_id();
        semantic::accepted(&mut bad, player, &pass());
    }
    let order = bad
        .state
        .pending_trigger_order
        .as_ref()
        .expect("two triggers");
    let return_id = order
        .candidates
        .iter()
        .find(|c| c.ability.program.is_some())
        .expect("return")
        .object_id;
    bad.apply_scenario_command(0, &submit_trigger_order(return_id))
        .expect("order trigger");
    for _ in 0..12 {
        if !bad.state.pending_triggers.is_empty() {
            break;
        }
        if let Some(rem) = bad.state.pending_trigger_order.as_ref() {
            let next = rem.candidates[0].object_id;
            bad.apply_scenario_command(0, &submit_trigger_order(next))
                .expect("place next");
            continue;
        }
        break;
    }
    assert_eq!(bad.state.pending_triggers.len(), 1);
    assert!(
        bad.apply_scenario_command(0, &choose_trigger_targets(permanent_target(own)))
            .is_err(),
        "the exile trigger requires a graveyard card, not a permanent"
    );
    assert_eq!(bad.state.pending_triggers.len(), 1);
    let player_ref = vec![TargetRef {
        object_id: 1,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }];
    assert!(
        bad.apply_scenario_command(0, &choose_trigger_targets(player_ref))
            .is_err(),
        "the exile trigger requires a graveyard card, not a player"
    );
    assert_eq!(bad.state.pending_triggers.len(), 1);
    bad.apply_scenario_command(0, &choose_trigger_targets(graveyard_target(gy)))
        .expect("valid graveyard card target");
    move_graveyard_to_hand(&mut bad, 1, gy);
    finish_stonecloaker_stack(&mut bad, |_| own);
    assert_eq!(
        bad.state.objects[&gy].zone,
        Zone::Hand,
        "stale target fizzles"
    );
    assert_eq!(bad.state.objects[&bystander].zone, Zone::Graveyard);
    assert_eq!(bad.state.objects[&own].zone, Zone::Hand);
    assert_eq!(bad.state.objects[&card].zone, Zone::Battlefield);
}

// ============================================================================
// Family 03 additional actual-card scenarios
// ============================================================================

#[test]
fn q197_thornscape_apprentice_timing_targets_expiry_and_rejections() {
    let mut e = engine(197_031_000);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let card = cast_from_hand(
        &mut e,
        0,
        "thornscape_apprentice",
        mana_gift(0, 0, 0, 0, 1, 0),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");

    // Summoning sickness rejects the {T} cost on the cast turn.
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 1, 0, 0));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, 0, card, 0, target_object(own)).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.state.objects[&card].tapped);

    advance_to_next_own_turn(&mut e);

    // Target restrictions: creature only.
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 1, 0, 0));
    assert!(apply_ability(&mut e, 0, card, 0, target_object(land)).is_err());
    assert!(apply_ability(&mut e, 0, card, 0, target_player(p1)).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(!e.state.objects[&card].tapped);
    clear_pool(&mut e, 0);

    // Missing red rejects; exact {R} grants first strike to any creature target.
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    assert!(apply_ability(&mut e, 0, card, 0, target_object(own)).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));
    clear_pool(&mut e, 0);

    give_mana(&mut e, p0, mana_gift(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, card, 0, target_object(enemy))
        .expect("grant first strike to opponent's creature");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&card].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(enemy, Keyword::FirstStrike));
    assert!(!e.effective_has_keyword(own, Keyword::FirstStrike));

    // Expires at cleanup and untaps on the next own turn.
    end_active_turn(&mut e, p0);
    advance_to_main1_from_game_start(&mut e);
    end_active_turn(&mut e, p1);
    advance_to_main1_from_game_start(&mut e);
    assert!(!e.effective_has_keyword(enemy, Keyword::FirstStrike));
    assert!(!e.state.objects[&card].tapped);

    // Tap ability rejects wrong/missing mana and foreign activation; already-tapped targets are legal.
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 1, 0, 0));
    assert!(apply_ability(&mut e, 0, card, 1, target_object(own)).is_err());
    clear_pool(&mut e, 0);
    give_mana(&mut e, p1, mana_gift(1, 0, 0, 0, 0, 0));
    let p1_before = player_mana(&e, 1);
    assert!(apply_ability(&mut e, 1, card, 1, target_object(enemy)).is_err());
    assert_eq!(player_mana(&e, 1), p1_before);
    e.state.objects.get_mut(&enemy).expect("enemy").tapped = true;
    give_mana(&mut e, p0, mana_gift(1, 0, 0, 0, 0, 0));
    apply_ability(&mut e, 0, card, 1, target_object(enemy))
        .expect("tap an already-tapped creature is legal");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&enemy].tapped);
    assert!(!e.state.objects[&own].tapped);

    // A stale target fizzles for both abilities while the activation cost remains paid.
    for (index, (ability, printed_mana)) in [
        (0u32, mana_gift(0, 0, 0, 1, 0, 0)),
        (1, mana_gift(1, 0, 0, 0, 0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut stale = engine(197_031_050 + index as u64);
        let apprentice = cast_from_hand(
            &mut stale,
            0,
            "thornscape_apprentice",
            mana_gift(0, 0, 0, 0, 1, 0),
            vec![],
        );
        resolve_entire_stack_two_player(&mut stale);
        advance_to_next_own_turn(&mut stale);
        let victim = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
        give_mana(&mut stale, 0, printed_mana);
        apply_ability(&mut stale, 0, apprentice, ability, target_object(victim))
            .expect("activate at a legal target");
        move_permanent_to_graveyard(&mut stale, 1, victim);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(stale.state.objects[&victim].zone, Zone::Graveyard);
        assert!(stale.state.objects[&apprentice].tapped);
        assert!(stale.state.stack.is_empty());
    }
}

#[test]
fn q197_marshal_of_zhalfir_anthem_and_tap_another() {
    let mut e = engine(197_031_100);
    let marshal = cast_from_hand(
        &mut e,
        0,
        "marshal_of_zhalfir",
        mana_gift(1, 1, 0, 0, 0, 0),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(marshal), e.effective_toughness(marshal)),
        (Some(2), Some(2))
    );
    let own_knight = inject_creature_with_stats(&mut e, 0, "white_shield_crusader", 2, 1);
    let own_bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy_knight = inject_creature_with_stats(&mut e, 1, "white_shield_crusader", 2, 1);
    assert_eq!(
        (
            e.effective_power(own_knight),
            e.effective_toughness(own_knight)
        ),
        (Some(3), Some(2)),
        "other controlled Knights get +1/+1"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(2), Some(2)),
        "non-Knights are unaffected"
    );
    assert_eq!(
        (
            e.effective_power(enemy_knight),
            e.effective_toughness(enemy_knight)
        ),
        (Some(2), Some(1)),
        "opponent's Knights are unaffected"
    );
    assert_eq!(
        (e.effective_power(marshal), e.effective_toughness(marshal)),
        (Some(2), Some(2)),
        "Marshal does not buff itself"
    );

    // Two Marshals buff each other as other Knights.
    let second = inject_card_into_hand(&mut e, 0, "marshal_of_zhalfir");
    let p0 = pid(&e, 0);
    give_mana(&mut e, p0, mana_gift(1, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "marshal_of_zhalfir");
    e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
        .expect("cast the second Marshal");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(marshal), e.effective_toughness(marshal)),
        (Some(3), Some(3))
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(3), Some(3))
    );
    assert_eq!(
        (
            e.effective_power(own_knight),
            e.effective_toughness(own_knight)
        ),
        (Some(4), Some(3))
    );
    move_permanent_to_graveyard(&mut e, 0, second);
    assert_eq!(
        (e.effective_power(marshal), e.effective_toughness(marshal)),
        (Some(2), Some(2))
    );
    assert_eq!(
        (
            e.effective_power(own_knight),
            e.effective_toughness(own_knight)
        ),
        (Some(3), Some(2))
    );

    // Summoning sickness blocks the {T} activation; after advancing the printed ability works.
    let mut ready = engine(197_031_101);
    let marshal = cast_from_hand(
        &mut ready,
        0,
        "marshal_of_zhalfir",
        mana_gift(1, 1, 0, 0, 0, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut ready);
    let own = inject_creature_with_stats(&mut ready, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut ready, 1, "grizzly_bears", 2, 2);
    give_mana(&mut ready, 0, mana_gift(1, 1, 0, 0, 0, 0));
    let before = player_mana(&ready, 0);
    assert!(apply_ability(&mut ready, 0, marshal, 0, target_object(own)).is_err());
    assert_eq!(player_mana(&ready, 0), before);
    clear_pool(&mut ready, 0);
    advance_to_next_own_turn(&mut ready);
    give_mana(&mut ready, 0, mana_gift(1, 1, 0, 0, 0, 0));
    assert!(
        apply_ability(&mut ready, 0, marshal, 0, target_object(marshal)).is_err(),
        "the activated ability targets another creature, not Marshal itself"
    );
    assert_eq!(player_mana(&ready, 0), (1, 1, 0, 0, 0, 0));
    apply_ability(&mut ready, 0, marshal, 0, target_object(own)).expect("tap own creature");
    assert_eq!(player_mana(&ready, 0), (0, 0, 0, 0, 0, 0));
    assert!(ready.state.objects[&marshal].tapped);
    resolve_entire_stack_two_player(&mut ready);
    assert!(ready.state.objects[&own].tapped);

    // Already-tapped target is legal; foreign/underfunded rejections preserve state.
    ready
        .state
        .objects
        .get_mut(&marshal)
        .expect("marshal")
        .tapped = false;
    ready.state.objects.get_mut(&enemy).expect("enemy").tapped = true;
    give_mana(&mut ready, 1, mana_gift(1, 1, 0, 0, 0, 0));
    let p1_before = player_mana(&ready, 1);
    assert!(apply_ability(&mut ready, 1, marshal, 0, target_object(enemy)).is_err());
    assert_eq!(player_mana(&ready, 1), p1_before);
    give_mana(&mut ready, 0, mana_gift(1, 0, 0, 0, 0, 0));
    let short = player_mana(&ready, 0);
    assert!(apply_ability(&mut ready, 0, marshal, 0, target_object(enemy)).is_err());
    assert_eq!(player_mana(&ready, 0), short);
    give_mana(&mut ready, 0, mana_gift(0, 1, 0, 0, 0, 0));
    apply_ability(&mut ready, 0, marshal, 0, target_object(enemy))
        .expect("tap an already-tapped creature");
    resolve_entire_stack_two_player(&mut ready);
    assert!(ready.state.objects[&enemy].tapped);

    // Stale target fizzles but the tap cost stays paid.
    ready
        .state
        .objects
        .get_mut(&marshal)
        .expect("marshal")
        .tapped = false;
    give_mana(&mut ready, 0, mana_gift(1, 1, 0, 0, 0, 0));
    apply_ability(&mut ready, 0, marshal, 0, target_object(own)).expect("target own creature");
    move_permanent_to_graveyard(&mut ready, 0, own);
    resolve_entire_stack_two_player(&mut ready);
    assert_eq!(ready.state.objects[&own].zone, Zone::Graveyard);
    assert!(ready.state.objects[&marshal].tapped);
}

#[test]
fn q197_poison_dart_frog_reach_mana_and_deathtouch() {
    let mut e = engine(197_031_200);
    let card = cast_from_hand(
        &mut e,
        0,
        "poison_dart_frog",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(1), Some(1))
    );
    assert!(e.effective_has_keyword(card, Keyword::Reach));

    // Summoning sickness rejects the tap mana ability on the cast turn.
    assert!(apply_ability(&mut e, 0, card, 0, vec![]).is_err());
    assert!(!e.state.objects[&card].tapped);
    // Foreign activation is rejected.
    assert!(apply_ability(&mut e, 1, card, 0, vec![]).is_err());
    // Deathtouch is a tap-free {2} activation and works while summoning sick.
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, card, 1, vec![]).expect("activate {2}: deathtouch");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(!e.state.objects[&card].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(card, Keyword::Deathtouch));

    // Deathtouch expires at cleanup.
    end_active_turn(&mut e, 0);
    assert!(!e.effective_has_keyword(card, Keyword::Deathtouch));

    // Underfunded deathtouch activation rejects atomically.
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 1));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, 0, card, 1, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);

    // Each printed color option produces exactly one mana of that color.
    let options = [
        (0u32, (1u32, 0u32, 0u32, 0u32, 0u32, 0u32)),
        (1, (0, 1, 0, 0, 0, 0)),
        (2, (0, 0, 1, 0, 0, 0)),
        (3, (0, 0, 0, 1, 0, 0)),
        (4, (0, 0, 0, 0, 1, 0)),
    ];
    for (index, (option, expected_pool)) in options.into_iter().enumerate() {
        let mut m = engine(197_031_210 + index as u64);
        let frog = cast_from_hand(
            &mut m,
            0,
            "poison_dart_frog",
            mana_gift(0, 0, 0, 0, 1, 1),
            vec![],
        );
        resolve_entire_stack_two_player(&mut m);
        advance_to_next_own_turn(&mut m);
        let mut command = activate_ability_for(&m, frog, 0, vec![]);
        let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
            unreachable!();
        };
        activation.mana_option_index = option;
        m.apply_scenario_command(0, &command)
            .expect("activate five-color mana ability");
        assert_eq!(player_mana(&m, 0), expected_pool, "option {option}");
        assert!(m.state.objects[&frog].tapped);
        assert!(m.state.stack.is_empty());
    }
}

#[test]
fn q197_carnivorous_moss_beast_repeat_counters_and_rejections() {
    let mut e = engine(197_031_300);
    let p0 = pid(&e, 0);
    let card = cast_from_hand(
        &mut e,
        0,
        "carnivorous_moss-beast",
        mana_gift(0, 0, 0, 0, 2, 4),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 4, 10));
    apply_ability(&mut e, 0, card, 0, vec![]).expect("first counter");
    apply_ability(&mut e, 0, card, 0, vec![]).expect("second counter");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(6), Some(7))
    );

    // Underfunded/missing-green/foreign activations reject atomically.
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 5));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, 0, card, 0, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);
    let mut no_green = engine(197_031_301);
    let beast = inject_creature_with_stats(&mut no_green, 0, "carnivorous_moss-beast", 4, 5);
    give_mana(&mut no_green, 0, mana_gift(0, 0, 0, 0, 0, 7));
    let before = player_mana(&no_green, 0);
    assert!(apply_ability(&mut no_green, 0, beast, 0, vec![]).is_err());
    assert_eq!(player_mana(&no_green, 0), before);
    give_mana(&mut no_green, 1, mana_gift(0, 0, 0, 0, 2, 5));
    let foreign_before = player_mana(&no_green, 1);
    assert!(apply_ability(&mut no_green, 1, beast, 0, vec![]).is_err());
    assert_eq!(player_mana(&no_green, 1), foreign_before);

    // Source leaving before resolution: ability does nothing and leaves the card in the graveyard.
    let mut stale = engine(197_031_302);
    let victim = cast_from_hand(
        &mut stale,
        0,
        "carnivorous_moss-beast",
        mana_gift(0, 0, 0, 0, 2, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut stale);
    let stale_pid = pid(&stale, 0);
    give_mana(&mut stale, stale_pid, mana_gift(0, 0, 0, 0, 2, 5));
    apply_ability(&mut stale, 0, victim, 0, vec![]).expect("activate");
    move_permanent_to_graveyard(&mut stale, 0, victim);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&victim].zone, Zone::Graveyard);
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q197_uktabi_faerie_sacrifice_destroy_and_stale_paths() {
    let mut e = engine(197_031_400);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let faerie = cast_from_hand(
        &mut e,
        0,
        "uktabi_faerie",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(faerie), e.effective_toughness(faerie)),
        (Some(1), Some(1))
    );
    assert!(e.effective_has_keyword(faerie, Keyword::Flying));
    let enemy_artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 3));
    apply_ability(&mut e, 0, faerie, 0, target_object(enemy_artifact))
        .expect("sacrifice Faerie to destroy artifact");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        e.state.objects[&faerie].zone,
        Zone::Graveyard,
        "sacrifice is a cost"
    );
    assert_eq!(e.state.objects[&enemy_artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enemy_artifact].zone, Zone::Graveyard);

    // Artifact creature target works and own artifact is legal.
    for (index, artifact_id) in ["ornithopter", "bonesplitter"].into_iter().enumerate() {
        let mut own = engine(197_031_410 + index as u64);
        let _faerie = cast_from_hand(
            &mut own,
            0,
            "uktabi_faerie",
            mana_gift(0, 0, 0, 0, 1, 1),
            vec![],
        );
        resolve_entire_stack_two_player(&mut own);
        let faerie = battlefield_object_for_card(&own, 0, "uktabi_faerie");
        let target = inject_permanent_on_battlefield(&mut own, 0, artifact_id);
        give_mana(&mut own, 0, mana_gift(0, 0, 0, 0, 1, 3));
        apply_ability(&mut own, 0, faerie, 0, target_object(target))
            .unwrap_or_else(|error| panic!("{artifact_id}: {error:?}"));
        resolve_entire_stack_two_player(&mut own);
        assert_eq!(
            own.state.objects[&target].zone,
            Zone::Graveyard,
            "{artifact_id}"
        );
    }

    // Rejections: nonartifact creatures, underfunded/missing green and foreign activation.
    let mut reject = engine(197_031_420);
    let _faerie = cast_from_hand(
        &mut reject,
        0,
        "uktabi_faerie",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut reject);
    let faerie = battlefield_object_for_card(&reject, 0, "uktabi_faerie");
    let creature = inject_creature_with_stats(&mut reject, 1, "grizzly_bears", 2, 2);
    let artifact = inject_permanent_on_battlefield(&mut reject, 1, "bonesplitter");
    give_mana(&mut reject, 0, mana_gift(0, 0, 0, 0, 1, 3));
    let before = player_mana(&reject, 0);
    assert!(apply_ability(&mut reject, 0, faerie, 0, target_object(creature)).is_err());
    assert!(apply_ability(&mut reject, 0, faerie, 0, target_player(p1)).is_err());
    assert_eq!(player_mana(&reject, 0), before);
    assert_eq!(reject.state.objects[&faerie].zone, Zone::Battlefield);
    assert!(reject.state.stack.is_empty());
    give_mana(&mut reject, 1, mana_gift(0, 0, 0, 0, 1, 3));
    let foreign = player_mana(&reject, 1);
    assert!(apply_ability(&mut reject, 1, faerie, 0, target_object(artifact)).is_err());
    assert_eq!(player_mana(&reject, 1), foreign);
    let mut short = engine(197_031_421);
    let _faerie = cast_from_hand(
        &mut short,
        0,
        "uktabi_faerie",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut short);
    let faerie = battlefield_object_for_card(&short, 0, "uktabi_faerie");
    let art = inject_permanent_on_battlefield(&mut short, 1, "bonesplitter");
    give_mana(&mut short, 0, mana_gift(0, 0, 0, 0, 1, 2));
    let short_before = player_mana(&short, 0);
    assert!(apply_ability(&mut short, 0, faerie, 0, target_object(art)).is_err());
    assert_eq!(player_mana(&short, 0), short_before);
    assert_eq!(short.state.objects[&faerie].zone, Zone::Battlefield);

    // Stale target keeps the paid sacrifice and does not destroy anything else.
    let mut stale = engine(197_031_422);
    let _faerie = cast_from_hand(
        &mut stale,
        0,
        "uktabi_faerie",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut stale);
    let faerie = battlefield_object_for_card(&stale, 0, "uktabi_faerie");
    let target = inject_permanent_on_battlefield(&mut stale, 1, "bonesplitter");
    let bystander = inject_permanent_on_battlefield(&mut stale, 1, "sol_ring");
    give_mana(&mut stale, 0, mana_gift(0, 0, 0, 0, 1, 3));
    apply_ability(&mut stale, 0, faerie, 0, target_object(target)).expect("activate");
    move_permanent_to_graveyard(&mut stale, 1, target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&faerie].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&bystander].zone, Zone::Battlefield);
}

#[test]
fn q197_all_cards_reject_underfunded_casts_atomically() {
    let cases = [
        ("batleth", mana_gift(0, 0, 1, 0, 0, 2)),
        ("type-2_phaser", mana_gift(0, 0, 0, 0, 0, 2)),
        ("thrors_map", mana_gift(0, 0, 0, 0, 0, 2)),
        ("copper_tablet", mana_gift(0, 0, 0, 0, 0, 2)),
        ("contagion_clasp", mana_gift(0, 0, 0, 0, 0, 2)),
        ("fleeting_image", mana_gift(0, 1, 0, 0, 0, 2)),
        ("sliptide_serpent", mana_gift(0, 2, 0, 0, 0, 4)),
        ("noggle_bridgebreaker", mana_gift(0, 1, 0, 1, 0, 2)),
        ("stonecloaker", mana_gift(1, 0, 0, 0, 0, 2)),
        ("thornscape_apprentice", mana_gift(0, 0, 0, 0, 1, 0)),
        ("marshal_of_zhalfir", mana_gift(1, 1, 0, 0, 0, 0)),
        ("poison_dart_frog", mana_gift(0, 0, 0, 0, 1, 1)),
        ("carnivorous_moss-beast", mana_gift(0, 0, 0, 0, 2, 4)),
        ("uktabi_faerie", mana_gift(0, 0, 0, 0, 1, 1)),
    ];
    for (index, (id, cost)) in cases.into_iter().enumerate() {
        let mut e = engine(197_040_000 + index as u64);
        let p0 = pid(&e, 0);
        let card = inject_card_into_hand(&mut e, 0, id);
        let short = underfunded(cost);
        give_mana(
            &mut e,
            p0,
            ManaGift {
                w: short.w,
                u: short.u,
                b: short.b,
                r: short.r,
                g: short.g,
                c: short.c,
            },
        );
        let pool_before = player_mana(&e, 0);
        let hand_before = e.state.players[0].hand.clone();
        let slot = hand_index_for_card(&e, 0, id);
        let error = e
            .apply_scenario_command(p0, &cast_spell(slot, vec![]))
            .expect_err("the printed cost must be paid in full");
        assert!(
            matches!(error, tricerules_core::EngineError::Illegal(_)),
            "{id}: {error:?}"
        );
        assert_eq!(
            player_mana(&e, 0),
            pool_before,
            "{id}: rejected cast spends nothing"
        );
        assert_eq!(
            e.state.players[0].hand, hand_before,
            "{id}: card stays in hand"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
    }
}
