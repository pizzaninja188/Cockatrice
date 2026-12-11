//! Actual-card scenarios for the queue-v132 three-family batch.
//!
//! * `q132-01-combat-triggers`: Luminarch Aspirant, Combat Professor, Training Regimen;
//! * `q132-02-etb-triggers`: Vexing Drone, Goretusk Firebeast, Fathom Fleet Cutthroat,
//!   Somberwald Stag;
//! * `q132-03-keyword-pump`: Cavern Crawler, Ruins Recluse, Viashino Branchrider.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/115.3 (targets), 119.3 (life), 120.3a/c (damage to players and planeswalkers),
//! 122.1a (a +1/+1 counter modifies power and toughness), 508.1/508.2 (attack triggers),
//! 509.1b (evasion restrictions), 514.2 (cleanup expiry), 601.2 (casting), 602.1/602.2
//! (activation), 603.2/603.4/603.5/603.6a (trigger events and resolution-time choices), 608.2b
//! (target revalidation), 611.2a (until-end-of-turn effects), 614.1c/614.12 (entry replacements),
//! 701.14 (fight), 702.2 (deathtouch), 702.14a-c (Mountain landwalk), 702.15 (reach), 702.33
//! (kicker) and 704.5f (zero toughness).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand, RuledEventBatch, TargetRef,
    TargetRefKind,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let mut e = game_start_engine(seed, own, opposing);
    advance_to_main1_from_game_start(&mut e);
    e
}

fn game_start_engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
    ]);
    GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine")
}

fn plus_one_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

fn trigger_player(player_id: i32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id: player_id as u32,
                group_index: 0,
                kind: 0,
                ..Default::default()
            }],
        })),
    }
}

fn begin_combat(e: &mut GameEngine) -> RuledEventBatch {
    let batch = e
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::BeginCombat);
    batch
}

/// Pass through the rest of the active turn and the opponent's turn until `player` is back in
/// their first main phase on a later turn instance. Used to prove until-end-of-turn effects have
/// expired.
fn advance_to_main1_for(e: &mut GameEngine, player: i32) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..200 {
        if e.state.turn_instance > starting_turn
            && e.state.turn_step == TurnStep::Main1
            && e.state.active_player_id() == player
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority_player = e.state.priority_player_id();
        e.apply_scenario_command(priority_player, &pass())
            .expect("pass toward the requested main phase");
    }
    panic!("game did not reach player {player}'s next main phase");
}

fn mark_damaged(e: &mut GameEngine, object_id: u32) {
    let generation = e
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    e.state
        .turn_history
        .current
        .damaged_objects
        .push((object_id, generation));
}

// ── 01 beginning-of-combat triggers ───────────────────────────────────────

#[test]
fn q132_combat_triggers_luminarch_aspirant_counts_at_combat_and_rejects_an_opponent() {
    let mut e = engine(132_010_001, &["luminarch_aspirant"], &["grizzly_bears"]);
    let other_own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let aspirant = move_ready_to_battlefield(&mut e, 0, "luminarch_aspirant");
    begin_combat(&mut e);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the beginning-of-combat trigger waits for one target"
    );
    assert!(
        e.apply_scenario_command(0, &trigger_target(enemy)).is_err(),
        "CR 115.1: a creature an opponent controls is not a legal target"
    );
    // Pinned 2020-09-25 ruling: Luminarch Aspirant can target itself.
    e.apply_scenario_command(0, &trigger_target(aspirant))
        .expect("target the source with its own combat trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(plus_one_counters(&e, aspirant), 1);
    assert_eq!(
        plus_one_counters(&e, other_own),
        0,
        "only the chosen target"
    );
    assert_eq!(
        (e.effective_power(aspirant), e.effective_toughness(aspirant)),
        (Some(2), Some(2)),
        "the counter is reflected in the printed 1/1 body"
    );
}

#[test]
fn q132_combat_triggers_combat_professor_pumps_with_vigilance_until_cleanup() {
    let mut e = engine(132_011_001, &["combat_professor"], &["grizzly_bears"]);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let professor = move_ready_to_battlefield(&mut e, 0, "combat_professor");
    assert!(
        e.effective_has_keyword(professor, Keyword::Flying),
        "the printed Flying keyword is independent of the trigger"
    );
    begin_combat(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &trigger_target(enemy)).is_err(),
        "the pump targets only a creature you control"
    );
    e.apply_scenario_command(0, &trigger_target(own))
        .expect("target the controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(2)),
        "printed +1/+0 on a 2/2"
    );
    assert!(
        e.effective_has_keyword(own, Keyword::Vigilance),
        "the same target gains vigilance until end of turn"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(2)),
        "the pump still applies in the declare-attackers step"
    );
    assert!(
        e.effective_has_keyword(own, Keyword::Vigilance),
        "vigilance still applies in the declare-attackers step"
    );
    advance_to_main1_for(&mut e, 0);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "CR 514.2: the pump expires during cleanup"
    );
    assert!(
        !e.effective_has_keyword(own, Keyword::Vigilance),
        "the vigilance grant expires with the pump"
    );
}

#[test]
fn q132_combat_triggers_training_regimen_anthem_reads_its_own_counters() {
    let mut e = engine(132_012_001, &["training_regimen"], &["grizzly_bears"]);
    let countered = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bare = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _regimen = move_ready_to_battlefield(&mut e, 0, "training_regimen");
    e.state
        .objects
        .get_mut(&countered)
        .expect("countered creature")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    e.state
        .objects
        .get_mut(&enemy)
        .expect("opposing creature")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    assert!(
        e.effective_has_keyword(countered, Keyword::Trample),
        "a controlled creature with a +1/+1 counter has trample"
    );
    assert!(
        !e.effective_has_keyword(bare, Keyword::Trample),
        "a controlled creature without a counter does not"
    );
    assert!(
        !e.effective_has_keyword(enemy, Keyword::Trample),
        "an opponent's countered creature is outside the anthem"
    );
    begin_combat(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &trigger_target(bare))
        .expect("target the creature without a counter");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(plus_one_counters(&e, bare), 1);
    assert_eq!(
        plus_one_counters(&e, countered),
        1,
        "the older counter stays"
    );
    assert!(
        e.effective_has_keyword(bare, Keyword::Trample),
        "the new counter turns the anthem on for the trigger's target"
    );
}

// ── 02 enters-the-battlefield triggers ────────────────────────────────────

#[test]
fn q132_etb_triggers_vexing_drone_taps_only_an_opposing_creature() {
    let mut e = engine(132_020_001, &["vexing_drone"], &["grizzly_bears"]);
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other_enemy = inject_creature_on_battlefield(&mut e, 1, "savannah_lions");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    move_ready_to_battlefield(&mut e, 0, "vexing_drone");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &trigger_target(own)).is_err(),
        "only a creature an opponent controls is a legal target"
    );
    e.apply_scenario_command(0, &trigger_target(enemy))
        .expect("tap the chosen opposing creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&enemy].tapped);
    assert!(
        !e.state.objects[&other_enemy].tapped,
        "only the chosen target"
    );
    assert!(
        !e.state.objects[&own].tapped,
        "the source's controller is unaffected"
    );
}

#[test]
fn q132_etb_triggers_goretusk_firebeast_damages_a_player_or_planeswalker() {
    let mut e = engine(132_021_001, &["goretusk_firebeast"], &["grizzly_bears"]);
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    move_ready_to_battlefield(&mut e, 0, "goretusk_firebeast");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &trigger_target(enemy)).is_err(),
        "a creature is not a player or planeswalker target"
    );
    e.apply_scenario_command(0, &trigger_player(1))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 16, "the printed 4 damage");
    assert_eq!(e.state.players[0].life, 20, "the controller is unaffected");

    let mut walker_engine = engine(132_021_002, &["goretusk_firebeast"], &["grizzly_bears"]);
    let walker = inject_permanent_on_battlefield(&mut walker_engine, 1, "jace_beleren");
    walker_engine
        .state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, 6);
    move_ready_to_battlefield(&mut walker_engine, 0, "goretusk_firebeast");
    walker_engine
        .apply_scenario_command(0, &trigger_target(walker))
        .expect("target the planeswalker");
    resolve_entire_stack_two_player(&mut walker_engine);
    assert_eq!(
        walker_engine.state.objects[&walker].counter_count(CounterKind::Loyalty),
        2,
        "CR 120.3c: four damage removes four loyalty counters"
    );
    assert_eq!(walker_engine.state.players[1].life, 20);

    let mut self_engine = engine(132_021_003, &["goretusk_firebeast"], &["grizzly_bears"]);
    move_ready_to_battlefield(&mut self_engine, 0, "goretusk_firebeast");
    self_engine
        .apply_scenario_command(0, &trigger_player(0))
        .expect("the printing also allows the controller as the player target");
    resolve_entire_stack_two_player(&mut self_engine);
    assert_eq!(
        self_engine.state.players[0].life, 16,
        "AnyPlayer includes the source's controller"
    );
    assert_eq!(self_engine.state.players[1].life, 20);

    let mut own_walker_engine = engine(132_021_004, &["goretusk_firebeast"], &["grizzly_bears"]);
    let own_walker = inject_permanent_on_battlefield(&mut own_walker_engine, 0, "jace_beleren");
    own_walker_engine
        .state
        .objects
        .get_mut(&own_walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, 6);
    move_ready_to_battlefield(&mut own_walker_engine, 0, "goretusk_firebeast");
    own_walker_engine
        .apply_scenario_command(0, &trigger_target(own_walker))
        .expect("a controlled planeswalker is also legal");
    resolve_entire_stack_two_player(&mut own_walker_engine);
    assert_eq!(
        own_walker_engine.state.objects[&own_walker].counter_count(CounterKind::Loyalty),
        2,
        "the planeswalker branch is not restricted to opponents"
    );
}

#[test]
fn q132_etb_triggers_fathom_fleet_cutthroat_destroys_only_a_damaged_creature() {
    let mut e = engine(
        132_022_001,
        &["fathom_fleet_cutthroat"],
        &["grizzly_bears", "hill_giant"],
    );
    let marked = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let undamaged = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    mark_damaged(&mut e, marked);
    mark_damaged(&mut e, own);
    ensure_in_hand(&mut e, 0, "fathom_fleet_cutthroat");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "fathom_fleet_cutthroat");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Fathom Fleet Cutthroat");
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    for illegal in [undamaged, own] {
        assert!(
            e.apply_scenario_command(0, &trigger_target(illegal))
                .is_err(),
            "an undamaged or controlled creature is not a legal target"
        );
    }
    e.apply_scenario_command(0, &trigger_target(marked))
        .expect("target the damage-marked opposing creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&marked].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&undamaged].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].mana_pool, Default::default());
}

#[test]
fn q132_etb_triggers_fathom_fleet_cutthroat_fizzles_when_its_target_leaves() {
    let mut e = engine(132_022_002, &["fathom_fleet_cutthroat"], &["grizzly_bears"]);
    let marked = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    mark_damaged(&mut e, marked);
    ensure_in_hand(&mut e, 0, "fathom_fleet_cutthroat");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "fathom_fleet_cutthroat");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Fathom Fleet Cutthroat");
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &trigger_target(marked))
        .expect("target the damage-marked opposing creature");
    // Bounce the chosen target before the trigger resolves (CR 608.2b).
    inject_card_into_hand(&mut e, 0, "unsummon");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let bounce = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(0, &cast_spell(bounce, target_object(marked)))
        .expect("bounce the chosen target above the trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&marked].zone,
        Zone::Hand,
        "the trigger's only target is illegal and is not destroyed"
    );
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q132_etb_triggers_somberwald_stag_may_fight_and_may_decline() {
    let mut decline = engine(132_023_001, &["somberwald_stag"], &["grizzly_bears"]);
    let bear = inject_creature_on_battlefield(&mut decline, 1, "grizzly_bears");
    let own = inject_creature_on_battlefield(&mut decline, 0, "grizzly_bears");
    let stag = move_ready_to_battlefield(&mut decline, 0, "somberwald_stag");
    assert_eq!(decline.state.pending_triggers.len(), 1);
    assert!(
        decline
            .apply_scenario_command(0, &trigger_target(own))
            .is_err(),
        "CR 115.1: a creature you control is not a legal fight target"
    );
    decline
        .apply_scenario_command(0, &trigger_target(bear))
        .expect("choose the fight target before the resolution-time may choice");
    resolve_entire_stack_two_player(&mut decline);
    answer_optional_triggered_ability_choice(&mut decline, ResolutionChoiceDecision::Decline);
    assert_eq!(decline.state.objects[&bear].zone, Zone::Battlefield);
    assert_eq!(decline.state.objects[&bear].damage, 0);
    assert_eq!(
        decline.state.objects[&stag].damage, 0,
        "declining fights nothing"
    );

    let mut fight = engine(132_023_002, &["somberwald_stag"], &["grizzly_bears"]);
    let bear = inject_creature_on_battlefield(&mut fight, 1, "grizzly_bears");
    let stag = move_ready_to_battlefield(&mut fight, 0, "somberwald_stag");
    fight
        .apply_scenario_command(0, &trigger_target(bear))
        .expect("choose the fight target");
    resolve_entire_stack_two_player(&mut fight);
    answer_optional_triggered_ability_choice(&mut fight, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(
        fight.state.objects[&bear].zone,
        Zone::Graveyard,
        "the printed 4/3 Stag deals four to the 2/2 Bear"
    );
    assert_eq!(
        fight.state.objects[&stag].damage, 2,
        "the Bear's 2 power is dealt back to the Stag"
    );
}

#[test]
fn q132_etb_triggers_somberwald_stag_does_not_resolve_with_an_illegal_target() {
    let mut e = engine(132_023_003, &["somberwald_stag"], &["grizzly_bears"]);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let stag = move_ready_to_battlefield(&mut e, 0, "somberwald_stag");
    e.apply_scenario_command(0, &trigger_target(bear))
        .expect("choose the fight target while it is legal");
    // Pinned 2016-07-13 ruling: an illegal target at resolution makes the ability not resolve.
    inject_card_into_hand(&mut e, 0, "unsummon");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let bounce = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(0, &cast_spell(bounce, target_object(bear)))
        .expect("bounce the chosen target above the trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Hand);
    assert_eq!(
        e.state.objects[&stag].damage, 0,
        "an illegal target deals no damage in either direction"
    );
    assert!(
        e.state.pending_resolution.is_none(),
        "the ability does not offer its resolution-time fight choice to an illegal target"
    );
}

// ── 03 printed keyword plus one activated pump ────────────────────────────

#[test]
fn q132_keyword_pump_cavern_crawler_mountainwalk_and_exact_pump() {
    let mut mountain_engine =
        game_start_engine(132_030_001, &["cavern_crawler"], &["grizzly_bears"]);
    advance_to_declare_attackers(&mut mountain_engine);
    let blocker = inject_creature_on_battlefield(&mut mountain_engine, 1, "grizzly_bears");
    inject_permanent_on_battlefield(&mut mountain_engine, 1, "mountain");
    let crawler = inject_creature_on_battlefield(&mut mountain_engine, 0, "cavern_crawler");
    let vanilla = battlefield_object_for_card(&mountain_engine, 0, "grizzly_bears");
    mountain_engine
        .apply_scenario_command(0, &declare_attackers(vec![crawler, vanilla]))
        .expect("attack with the Mountainwalk creature and a vanilla attacker");
    mountain_engine
        .apply_scenario_command(0, &pass())
        .expect("active pass declare attackers");
    mountain_engine
        .apply_scenario_command(1, &pass())
        .expect("defender pass reaches blockers");
    let error = mountain_engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: crawler,
                blocker_id: blocker,
            }]),
        )
        .expect_err("Mountainwalk rejects a block while the defender controls a Mountain");
    assert!(
        error.to_string().contains("evasion"),
        "unexpected Mountainwalk error: {error}"
    );

    let mut plain_engine = game_start_engine(132_030_002, &["cavern_crawler"], &["grizzly_bears"]);
    advance_to_declare_attackers(&mut plain_engine);
    let blocker = inject_creature_on_battlefield(&mut plain_engine, 1, "grizzly_bears");
    inject_permanent_on_battlefield(&mut plain_engine, 1, "forest");
    let crawler = inject_creature_on_battlefield(&mut plain_engine, 0, "cavern_crawler");
    let vanilla = battlefield_object_for_card(&plain_engine, 0, "grizzly_bears");
    plain_engine
        .apply_scenario_command(0, &declare_attackers(vec![crawler, vanilla]))
        .expect("attack without the defending land type");
    plain_engine
        .apply_scenario_command(0, &pass())
        .expect("active pass declare attackers");
    plain_engine
        .apply_scenario_command(1, &pass())
        .expect("defender pass reaches blockers");
    plain_engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: crawler,
                blocker_id: blocker,
            }]),
        )
        .expect("the same creature is blockable without a Mountain");

    let mut pump_engine = engine(132_030_003, &["cavern_crawler"], &[]);
    let crawler = move_ready_to_battlefield(&mut pump_engine, 0, "cavern_crawler");
    assert_eq!(
        (
            pump_engine.effective_power(crawler),
            pump_engine.effective_toughness(crawler)
        ),
        (Some(0), Some(3)),
        "printed 0/3"
    );
    give_mana(
        &mut pump_engine,
        0,
        ManaGift {
            r: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut pump_engine, 0, crawler, 0, vec![]).expect("activate {R}: +1/-1");
    assert_eq!(pump_engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut pump_engine);
    assert_eq!(
        (
            pump_engine.effective_power(crawler),
            pump_engine.effective_toughness(crawler)
        ),
        (Some(1), Some(2)),
        "the printed +1/-1 applies"
    );
    apply_ability(&mut pump_engine, 0, crawler, 0, vec![]).expect("activate a second +1/-1");
    resolve_entire_stack_two_player(&mut pump_engine);
    assert_eq!(
        (
            pump_engine.effective_power(crawler),
            pump_engine.effective_toughness(crawler)
        ),
        (Some(2), Some(1)),
        "repeated activations accumulate"
    );
    apply_ability(&mut pump_engine, 0, crawler, 0, vec![]).expect("activate a third +1/-1");
    resolve_entire_stack_two_player(&mut pump_engine);
    assert_eq!(
        pump_engine.state.objects[&crawler].zone,
        Zone::Graveyard,
        "CR 704.5f: the 0/3 at 3/0 is put into its owner's graveyard"
    );
    assert_eq!(pump_engine.state.players[0].mana_pool, Default::default());

    let mut expiry_engine = engine(132_030_004, &["cavern_crawler"], &[]);
    let crawler = move_ready_to_battlefield(&mut expiry_engine, 0, "cavern_crawler");
    give_mana(
        &mut expiry_engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut expiry_engine, 0, crawler, 0, vec![]).expect("activate {R}: +1/-1");
    resolve_entire_stack_two_player(&mut expiry_engine);
    assert_eq!(
        (
            expiry_engine.effective_power(crawler),
            expiry_engine.effective_toughness(crawler)
        ),
        (Some(1), Some(2))
    );
    advance_to_main1_for(&mut expiry_engine, 0);
    assert_eq!(
        (
            expiry_engine.effective_power(crawler),
            expiry_engine.effective_toughness(crawler)
        ),
        (Some(0), Some(3)),
        "CR 514.2: the pump expires during cleanup"
    );
}

#[test]
fn q132_keyword_pump_ruins_recluse_reach_deathtouch_and_counter_activation() {
    let mut e = engine(132_031_001, &["ruins_recluse"], &[]);
    let recluse = move_ready_to_battlefield(&mut e, 0, "ruins_recluse");
    assert!(e.effective_has_keyword(recluse, Keyword::Reach));
    assert!(e.effective_has_keyword(recluse, Keyword::Deathtouch));
    assert_eq!(
        (e.effective_power(recluse), e.effective_toughness(recluse)),
        (Some(1), Some(1)),
        "printed 1/1"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, recluse, 0, vec![]).expect("activate {3}{G}: +1/+1 counter");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(plus_one_counters(&e, recluse), 1);
    assert_eq!(
        (e.effective_power(recluse), e.effective_toughness(recluse)),
        (Some(2), Some(2)),
        "the counter is reflected in the body"
    );
    assert_eq!(e.state.players[0].mana_pool, Default::default());
}

#[test]
fn q132_keyword_pump_viashino_branchrider_kicked_counters_haste_and_pump() {
    for (index, kicked) in [false, true].into_iter().enumerate() {
        let decks = Some(vec![
            deck_with("mountain", &["viashino_branchrider"]),
            deck_with("forest", &[]),
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            132_032_000 + index as u64,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        advance_to_main1_from_game_start(&mut e);
        inject_card_into_hand(&mut e, 0, "viashino_branchrider");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                g: 1,
                c: 2,
                ..Default::default()
            },
        );
        let spell = hand_index_for_card(&e, 0, "viashino_branchrider");
        let selections = if kicked {
            vec![CastCostGroupSelection {
                group_index: 0,
                option_index: 0,
                ..Default::default()
            }]
        } else {
            Vec::new()
        };
        e.apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(spell, vec![], selections),
        )
        .unwrap_or_else(|error| panic!("kicked={kicked}: cast: {error:?}"));
        assert_eq!(
            e.state
                .stack
                .last()
                .expect("spell")
                .cast_cost_receipts
                .len(),
            usize::from(kicked),
            "kicked={kicked}: one receipt iff the kicker fee was paid"
        );
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, "viashino_branchrider");
        assert_eq!(
            plus_one_counters(&e, permanent),
            if kicked { 2 } else { 0 },
            "kicked={kicked}: only a kicked entry gets two counters"
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            if kicked {
                (Some(3), Some(3))
            } else {
                (Some(1), Some(1))
            },
            "kicked={kicked}: counters are reflected in the body"
        );
        assert!(
            e.effective_has_keyword(permanent, Keyword::Haste),
            "kicked={kicked}: haste is printed"
        );
        let pool = e.state.players[0].mana_pool.unrestricted();
        if kicked {
            assert_eq!(
                e.state.players[0].mana_pool,
                Default::default(),
                "kicked: the full base plus kicker fee was paid"
            );
        } else {
            assert_eq!(
                (pool.red, pool.green, pool.colorless),
                (0, 1, 2),
                "unkicked: the payable kicker fee was declined and stayed unspent"
            );
        }
        if kicked {
            give_mana(
                &mut e,
                0,
                ManaGift {
                    r: 1,
                    c: 2,
                    ..Default::default()
                },
            );
            apply_ability(&mut e, 0, permanent, 0, vec![]).expect("activate {2}{R}: +2/+0");
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(
                (
                    e.effective_power(permanent),
                    e.effective_toughness(permanent)
                ),
                (Some(5), Some(3)),
                "the printed +2/+0 applies on top of the counters"
            );
            assert_eq!(e.state.players[0].mana_pool, Default::default());
            advance_to_main1_for(&mut e, 0);
            assert_eq!(
                (
                    e.effective_power(permanent),
                    e.effective_toughness(permanent)
                ),
                (Some(3), Some(3)),
                "CR 514.2: the pump expires and the counters remain"
            );
        }
    }
}

#[test]
fn q132_keyword_pump_viashino_branchrider_not_kicked_when_put_onto_the_battlefield() {
    // Pinned 2024-11-08 ruling: a permanent put onto the battlefield without being cast cannot be
    // kicked, so the kicker-linked entry replacement must not add counters.
    let decks = Some(vec![
        deck_with("mountain", &["viashino_branchrider"]),
        deck_with("forest", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        132_032_010,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    let permanent = move_ready_to_battlefield(&mut e, 0, "viashino_branchrider");
    assert_eq!(
        plus_one_counters(&e, permanent),
        0,
        "a non-cast entry is not kicked"
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(1), Some(1))
    );
    assert!(e.effective_has_keyword(permanent, Keyword::Haste));
}
