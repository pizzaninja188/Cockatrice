//! "Choose one that hasn't been chosen" (#432): how long an ability remembers its modes, and the
//! instructions its cards brought with them, "you lose the game" and returning a permanent under
//! an opponent's control. Each card's own modes are in card_rows/issue_432_unchosen_modes.ron;
//! the memory that lasts one turn, countering and replay are in
//! deck_coverage_monument_to_endurance.rs.
//!
//! CR 602.2b, 603.3c and 700.2a/b (modes are chosen on activation or as a trigger is put on the
//! stack), 400.7 (a new object remembers nothing), 707.2 (choices aren't copied), 104.3e, 800.4a.
use super::helpers::*;
use tricerules_core::state::GameOutcome;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_event::Ev, ChooseTriggerTarget, LegalSpellMode, SelectedSpellMode,
};

fn three_players(seed: u64) -> GameEngine {
    let cards = tricerules_cards::registry::global();
    let mut engine = GameEngine::new(cards, seed, &[10, 20, 30], 20, None, true).expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn selected(mode_index: u32, targets: Vec<TargetRef>) -> Vec<SelectedSpellMode> {
    vec![SelectedSpellMode {
        mode_index,
        targets,
    }]
}

fn choose_mode(mode_index: u32, targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            selected_modes: selected(mode_index, targets),
            ..Default::default()
        })),
    }
}

fn selectable(modes: &[LegalSpellMode]) -> Vec<bool> {
    modes.iter().map(|mode| mode.selectable).collect()
}

/// Passes until a trigger asks for its mode, and gives the modes its controller can choose.
fn next_mode_prompt(engine: &mut GameEngine) -> Vec<bool> {
    for _ in 0..300 {
        // Discarding at cleanup can itself reach the next upkeep and its prompt.
        let (player, command) = match engine.state.cleanup_discard_player {
            Some(player) => {
                let seat = engine.state.player_idx(player).unwrap();
                let excess = engine.state.players[seat].hand.len() as u32 - 7;
                (player, discard_cleanup_batch((0..excess).collect()))
            }
            None => (engine.state.priority_player_id(), pass()),
        };
        let batch = semantic::accepted(engine, player, &command);
        let prompt = batch.events.iter().find_map(|event| match &event.ev {
            Some(Ev::TriggerNeedsTarget(prompt)) => Some(selectable(&prompt.modes)),
            _ => None,
        });
        if let Some(modes) = prompt {
            return modes;
        }
    }
    panic!("no trigger asked for a mode");
}

fn choose(engine: &mut GameEngine, player: i32, mode_index: u32) {
    semantic::accepted(engine, player, &choose_mode(mode_index, vec![]));
}

fn blue_mana() -> ManaGift {
    gift_for("{3}{U}{U}")
}

#[test]
fn a_permanent_keeps_its_chosen_modes_across_turns_and_controllers_until_it_is_a_new_object() {
    let mut engine = engine_at_main1(20_264_320, None);
    let zuko = inject_permanent_on_battlefield(&mut engine, 0, "zuko,_conflicted");

    assert_eq!(next_mode_prompt(&mut engine), [true; 4]);
    choose(&mut engine, 0, 1);
    resolve_stack_all_pass(&mut engine);
    advance_to_main1_for(&mut engine, 1);
    cast_named(
        &mut engine,
        1,
        "mind_control",
        blue_mana(),
        target_object(zuko),
    );
    resolve_stack_all_pass(&mut engine);
    assert_eq!(engine.state.objects[&zuko].controller, 1);

    // The other player's turn, then the new controller's: the same object, so the same memory.
    assert_eq!(next_mode_prompt(&mut engine), [true, false, true, true]);
    assert_eq!(engine.state.active_player_id(), 1);
    reject_unchanged(&mut engine, 1, &choose_mode(1, vec![]));
    choose(&mut engine, 1, 0);
    resolve_stack_all_pass(&mut engine);
    assert_eq!(engine.state.players[1].life, 18);

    // It leaves and returns under its owner's control as a new object.
    let exile = target_object(zuko);
    cast_named(&mut engine, 1, "ephemerate", gift_for("{W}"), exile);
    resolve_stack_all_pass(&mut engine);
    assert_eq!(next_mode_prompt(&mut engine), [true; 4]);
}

fn bowls_modes(engine: &mut GameEngine, bowls: u32) -> Option<Vec<bool>> {
    let batch = engine.initial_response_batch();
    let key = u64::from(bowls) << 32;
    let modes = batch.legal_by_player[&0]
        .activated_ability_modes
        .get(&key)?;
    Some(selectable(&modes.modes))
}

fn eat(engine: &GameEngine, bowls: u32, mode: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let mut command = activate_ability_for(engine, bowls, 0, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = &mut command.cmd else {
        unreachable!()
    };
    let exact = |mut target: TargetRef| {
        target.expected_zone_change_generation = Some(generation_of(engine, target.object_id));
        target
    };
    ability.selected_modes = selected(mode, targets.into_iter().map(exact).collect());
    command
}

#[test]
fn an_activated_ability_with_every_mode_chosen_cannot_be_activated() {
    let mut engine = engine_at_main1(20_264_321, None);
    let bowls = inject_permanent_on_battlefield(&mut engine, 0, "three_bowls_of_porridge");
    let other = inject_permanent_on_battlefield(&mut engine, 0, "three_bowls_of_porridge");
    let giant = inject_permanent_on_battlefield(&mut engine, 1, "hill_giant");
    give_mana(&mut engine, 0, gift_for("{8}"));

    assert_eq!(bowls_modes(&mut engine, bowls), Some(vec![true; 3]));
    let tap = eat(&engine, bowls, 1, target_object(giant));
    semantic::accepted(&mut engine, 0, &tap);
    // The mode is spent as the ability is activated, before it resolves, and only for this object.
    engine.state.objects.get_mut(&bowls).unwrap().tapped = false;
    assert_eq!(
        bowls_modes(&mut engine, bowls),
        Some(vec![true, false, true])
    );
    assert_eq!(bowls_modes(&mut engine, other), Some(vec![true; 3]));
    let again = eat(&engine, bowls, 1, target_object(giant));
    reject_unchanged(&mut engine, 0, &again);

    let sacrifice = eat(&engine, bowls, 2, vec![]);
    semantic::accepted(&mut engine, 0, &sacrifice);
    engine.state.objects.get_mut(&bowls).unwrap().tapped = false;
    let damage = eat(&engine, bowls, 0, target_object(giant));
    semantic::accepted(&mut engine, 0, &damage);
    engine.state.objects.get_mut(&bowls).unwrap().tapped = false;
    assert_eq!(bowls_modes(&mut engine, bowls), Some(vec![false; 3]));
    assert_eq!(zone_view_ability_flags(&mut engine, 0, bowls), [false]);
    assert_eq!(zone_view_ability_flags(&mut engine, 0, other), [true]);
    for mode in 0..3 {
        let targets = if mode == 2 {
            vec![]
        } else {
            target_object(giant)
        };
        let spent = eat(&engine, bowls, mode, targets);
        reject_unchanged(&mut engine, 0, &spent);
    }

    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bowls].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[0].life, 23);
}

#[test]
fn a_temporary_copy_effect_brings_its_own_memory_and_gives_the_old_one_back() {
    let mut engine = engine_at_main1(20_264_322, None);
    let bowls = inject_permanent_on_battlefield(&mut engine, 0, "three_bowls_of_porridge");
    let copied = inject_permanent_on_battlefield(&mut engine, 0, "three_bowls_of_porridge");
    let shuri = inject_permanent_on_battlefield(&mut engine, 0, "shuri,_wakandan_inventor");
    let giant = inject_permanent_on_battlefield(&mut engine, 1, "hill_giant");
    give_mana(&mut engine, 0, gift_for("{8}"));
    let tap = eat(&engine, bowls, 1, target_object(giant));
    semantic::accepted(&mut engine, 0, &tap);
    resolve_entire_stack_two_player(&mut engine);
    engine.state.objects.get_mut(&bowls).unwrap().tapped = false;

    let targets = vec![target_in_group(0, bowls), target_in_group(1, copied)];
    let become_copy = activate_ability_for(&engine, shuri, 0, targets);
    semantic::accepted(&mut engine, 0, &become_copy);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(bowls_modes(&mut engine, bowls), Some(vec![true; 3]));

    advance_to_main1_for(&mut engine, 0);
    give_mana(&mut engine, 0, gift_for("{2}"));
    assert_eq!(
        bowls_modes(&mut engine, bowls),
        Some(vec![true, false, true])
    );
}

#[test]
fn a_hallcreeper_that_becomes_a_copy_of_another_has_every_mode_again() {
    let mut engine = engine_at_main1(20_264_323, None);
    let first = inject_permanent_on_battlefield(&mut engine, 0, "silent_hallcreeper");
    let second = inject_permanent_on_battlefield(&mut engine, 0, "silent_hallcreeper");
    for (mode, targets) in [(1, vec![]), (2, target_object(second))] {
        attack_and_reach_blockers(&mut engine, first);
        semantic::accepted(&mut engine, 1, &declare_blockers(vec![]));
        let expected = [true, mode == 1, true];
        assert_eq!(next_mode_prompt(&mut engine), expected);
        semantic::accepted(&mut engine, 0, &choose_mode(mode, targets));
        resolve_stack_all_pass(&mut engine);
        advance_to_main1_for(&mut engine, 0);
    }
    attack_and_reach_blockers(&mut engine, first);
    semantic::accepted(&mut engine, 1, &declare_blockers(vec![]));
    assert_eq!(next_mode_prompt(&mut engine), [true; 3]);
}

#[test]
fn demonic_pact_makes_its_controller_lose_not_its_owner() {
    let mut engine = engine_at_main1(20_264_324, None);
    inject_creature_under_foreign_control(&mut engine, 0, 1, "demonic_pact");
    assert_eq!(next_mode_prompt(&mut engine), [true; 4]);
    assert_eq!(engine.state.active_player_id(), 1);
    choose(&mut engine, 1, 3);
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.outcome, Some(GameOutcome::Winner(0)));
    assert!(engine.state.players[1].has_lost);
    assert_eq!(engine.state.players[1].life, 20);
}

#[test]
fn a_player_told_to_lose_leaves_and_the_others_play_on() {
    let mut engine = three_players(20_264_325);
    let pact = inject_permanent_on_battlefield(&mut engine, 0, "demonic_pact");
    let bears = inject_permanent_on_battlefield(&mut engine, 0, "grizzly_bears");
    let giant = inject_permanent_on_battlefield(&mut engine, 1, "hill_giant");
    next_mode_prompt(&mut engine);
    choose(&mut engine, 10, 3);
    pass_priority_round(&mut engine);

    assert!(engine.state.outcome.is_none());
    assert!(engine.state.players[0].has_lost);
    assert!(engine.state.players[0].battlefield.is_empty());
    for gone in [pact, bears] {
        assert!(!engine
            .state
            .players
            .iter()
            .any(|player| player.battlefield.contains(&gone)));
    }
    assert!(engine.state.players[1].battlefield.contains(&giant));
    assert_ne!(engine.state.priority_player_id(), 10);
    advance_to_main1_for(&mut engine, 20);
}

/// Player 10's Zuko has been exiled and that player is choosing who gets him.
fn zuko_awaits_an_opponent(engine: &mut GameEngine) {
    next_mode_prompt(engine);
    choose(engine, 10, 3);
    pass_priority_round(engine);
    let pending = engine.state.pending_resolution.as_ref();
    let pending = pending.expect("two opponents need a choice");
    assert_eq!(pending.deciding_player, 10);
    assert_eq!(engine.state.players[0].life, 18);
}

#[test]
fn zuko_goes_to_the_opponent_his_controller_chooses_with_every_mode_again() {
    let mut engine = three_players(20_264_326);
    let zuko = inject_permanent_on_battlefield(&mut engine, 0, "zuko,_conflicted");
    zuko_awaits_an_opponent(&mut engine);
    assert_eq!(engine.state.objects[&zuko].zone, Zone::Exile);
    reject_unchanged(&mut engine, 20, &select_resolution_branch(0));
    reject_unchanged(&mut engine, 10, &select_resolution_branch(2));
    reject_unchanged(&mut engine, 10, &submit_resolution_player_choice(vec![30]));
    semantic::accepted(&mut engine, 10, &select_resolution_branch(1));
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.objects[&zuko].controller, 30);
    assert_eq!(engine.state.objects[&zuko].owner, 10);
    assert_eq!(next_mode_prompt(&mut engine), [true; 4]);
    assert_eq!(engine.state.active_player_id(), 30);
}

#[test]
fn zuko_goes_to_the_last_opponent_when_the_other_leaves_during_the_choice() {
    let mut engine = three_players(20_264_327);
    let zuko = inject_permanent_on_battlefield(&mut engine, 0, "zuko,_conflicted");
    zuko_awaits_an_opponent(&mut engine);
    semantic::accepted(&mut engine, 20, &concede());
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.objects[&zuko].controller, 30);
    assert_eq!(engine.state.turn_step, TurnStep::Main1);
}

#[test]
fn nobody_gets_zuko_when_his_owner_leaves_during_the_choice() {
    let mut engine = three_players(20_264_328);
    let zuko = inject_creature_under_foreign_control(&mut engine, 1, 0, "zuko,_conflicted");
    zuko_awaits_an_opponent(&mut engine);
    semantic::accepted(&mut engine, 20, &concede());
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine
        .state
        .players
        .iter()
        .all(|player| !player.battlefield.contains(&zuko)));
    assert_eq!(engine.state.priority_player_id(), 10);
}

/// CR 111.8: an exiled token can't return, so there is no opponent to choose.
#[test]
fn a_token_zuko_is_exiled_for_good() {
    let mut engine = three_players(20_264_329);
    let zuko = inject_permanent_on_battlefield(&mut engine, 0, "zuko,_conflicted");
    let target = target_object(zuko);
    inject_card_into_hand(&mut engine, 0, "cackling_counterpart");
    give_mana(&mut engine, 10, blue_mana());
    let slot = hand_index_for_card(&engine, 0, "cackling_counterpart");
    semantic::accepted(&mut engine, 10, &cast_spell(slot, target));
    pass_priority_round(&mut engine);
    let token = *engine.state.players[0]
        .battlefield
        .iter()
        .find(|id| **id != zuko && engine.state.objects[id].token_origin.is_some())
        .expect("a token copy of Zuko");
    semantic::accepted(&mut engine, 10, &submit_resolution_choice(vec![token]));
    assert_eq!(engine.state.objects[&zuko].zone, Zone::Graveyard);

    next_mode_prompt(&mut engine);
    choose(&mut engine, 10, 3);
    pass_priority_round(&mut engine);
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.players[0].life, 18);
    assert!(engine
        .state
        .players
        .iter()
        .all(|player| !player.battlefield.contains(&token)));
}
