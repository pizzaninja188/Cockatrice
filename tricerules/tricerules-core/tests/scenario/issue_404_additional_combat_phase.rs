//! Issue #404: additional combat phases (CR 500.8) through Fear of Missing Out and Aurelia, the
//! Warleader, plus the "attacks for the first time each turn" trigger qualifier.
//!
//! Each combat is driven through the authoritative command path. Expectations come from the
//! printed cards and the rulings: the added combat phase follows the current combat directly,
//! with no main phase in between, the second main phase still occurs exactly once, and a
//! creature's later attacks that turn never satisfy "for the first time each turn", even when
//! its first attack did not trigger because the Delirium condition failed (CR 603.4). An
//! illegal target stops Fear of Missing Out's whole ability, so no combat is added (CR 608.2b).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ChooseTriggerTarget, DeclareAttackers, ResolutionChoiceDecision,
};

const FOMO: &str = "fear_of_missing_out";
const AURELIA: &str = "aurelia,_the_warleader";

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[FOMO, AURELIA, "battle-rattle_shaman"]),
        deck_with("forest", &[]),
    ]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

/// Graveyard cards of `types` distinct card types (CR 205.2a): creature, instant, sorcery, land.
fn fill_graveyard(engine: &mut GameEngine, types: usize) {
    for card in ["grizzly_bears", "lightning_bolt", "pyroclasm", "forest"]
        .into_iter()
        .take(types)
    {
        inject_graveyard_card(engine, 0, card);
    }
}

fn life(engine: &GameEngine, player: usize) -> i32 {
    engine.state.players[player].life
}

/// Pass empty-stack priority rounds until `step`, recording each step entered on the way.
fn advance_to(engine: &mut GameEngine, step: TurnStep) -> Vec<TurnStep> {
    let mut trace = Vec::new();
    for _ in 0..12 {
        if engine.state.turn_step == step {
            return trace;
        }
        assert!(
            engine.state.stack.is_empty(),
            "no stack item while advancing"
        );
        assert!(
            engine.state.pending_triggers.is_empty(),
            "no unanswered trigger while advancing"
        );
        pass_priority_round(engine);
        trace.push(engine.state.turn_step);
    }
    panic!("did not reach {step:?}; visited {trace:?}");
}

/// From the beginning of combat, enter the declare attackers step and declare `attackers`.
fn attack_with(engine: &mut GameEngine, attackers: &[u32]) {
    assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
    advance_to(engine, TurnStep::DeclareAttackers);
    let legal = engine.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let assignments = attackers
        .iter()
        .map(|attacker| {
            legal
                .iter()
                .find(|assignment| assignment.attacker_object_id == *attacker)
                .cloned()
                .unwrap_or_else(|| panic!("{attacker} may attack"))
        })
        .collect();
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(DeclareAttackers { assignments })),
            },
        )
        .expect("declare attackers");
}

fn choose_trigger_target(engine: &mut GameEngine, target: u32) {
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                    targets: target_object(target),
                    ..Default::default()
                })),
            },
        )
        .expect("choose the trigger target");
}

/// Number of triggered abilities waiting for targets or already on the stack.
fn triggered_abilities_waiting(engine: &GameEngine) -> usize {
    engine.state.pending_triggers.len() + engine.state.stack.len()
}

#[test]
fn issue_404_aurelia_untaps_and_adds_exactly_one_combat_before_the_second_main_phase() {
    let mut engine = engine(404_001);
    let aurelia = relocate_to_battlefield(&mut engine, 0, AURELIA, false);
    // Haste: Aurelia may attack the turn it comes under its controller's control.
    engine
        .state
        .objects
        .get_mut(&aurelia)
        .expect("Aurelia")
        .summoning_sick = true;
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");

    // First combat: both attack; the bears tap, Aurelia has vigilance.
    attack_with(&mut engine, &[aurelia, bears]);
    assert!(engine.state.objects[&bears].tapped);
    assert!(!engine.state.objects[&aurelia].tapped, "vigilance");
    assert_eq!(
        triggered_abilities_waiting(&engine),
        1,
        "Aurelia's first attack this turn triggers"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        !engine.state.objects[&bears].tapped,
        "untap all creatures you control, attacking ones included"
    );
    assert_eq!(
        advance_to(&mut engine, TurnStep::BeginCombat),
        [
            TurnStep::DeclareBlockers,
            TurnStep::CombatDamage,
            TurnStep::EndCombat,
            TurnStep::BeginCombat,
        ],
        "end of combat leads straight to the added combat's beginning of combat step"
    );
    assert_eq!(life(&engine, 1), 20 - 3 - 2);

    // Second combat: attacking again is not Aurelia's first attack this turn.
    attack_with(&mut engine, &[aurelia, bears]);
    assert_eq!(triggered_abilities_waiting(&engine), 0);
    assert_eq!(
        advance_to(&mut engine, TurnStep::Main2),
        [
            TurnStep::DeclareBlockers,
            TurnStep::CombatDamage,
            TurnStep::EndCombat,
            TurnStep::Main2,
        ],
        "no further combat: the second main phase follows the added combat"
    );
    assert_eq!(life(&engine, 1), 20 - 2 * (3 + 2));
    assert_eq!(
        advance_to(&mut engine, TurnStep::EndStep),
        [TurnStep::EndStep],
        "the second main phase happens once, then the ending phase"
    );
}

#[test]
fn issue_404_fear_of_missing_out_untaps_its_target_and_adds_a_combat_with_delirium() {
    let mut engine = engine(404_002);
    let fomo = relocate_to_battlefield(&mut engine, 0, FOMO, false);
    fill_graveyard(&mut engine, 4);
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");

    attack_with(&mut engine, &[fomo]);
    assert!(engine.state.objects[&fomo].tapped);
    assert_eq!(engine.state.pending_triggers.len(), 1);
    choose_trigger_target(&mut engine, fomo);
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        !engine.state.objects[&fomo].tapped,
        "the attacking target untaps and stays attacking"
    );
    assert_eq!(
        advance_to(&mut engine, TurnStep::BeginCombat).last(),
        Some(&TurnStep::BeginCombat)
    );
    assert_eq!(life(&engine, 1), 18);

    attack_with(&mut engine, &[fomo]);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        0,
        "the second attack this turn is not the first"
    );
    assert_eq!(
        advance_to(&mut engine, TurnStep::Main2),
        [
            TurnStep::DeclareBlockers,
            TurnStep::CombatDamage,
            TurnStep::EndCombat,
            TurnStep::Main2,
        ]
    );
    assert_eq!(life(&engine, 1), 16);
}

#[test]
fn issue_404_a_first_attack_below_delirium_still_spends_the_first_attack() {
    // A trigger-use cap would let Fear of Missing Out trigger in the added combat here, because
    // its first attack never triggered. "For the first time each turn" forbids that.
    let mut engine = engine(404_003);
    let fomo = relocate_to_battlefield(&mut engine, 0, FOMO, false);
    let aurelia = relocate_to_battlefield(&mut engine, 0, AURELIA, false);
    fill_graveyard(&mut engine, 3);
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");

    attack_with(&mut engine, &[fomo, aurelia]);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        1,
        "only Aurelia triggers; three card types fail Delirium"
    );
    assert!(engine.state.pending_triggers.is_empty());
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.objects[&fomo].tapped, "Aurelia untapped it");

    fill_graveyard_fourth_type(&mut engine);
    advance_to(&mut engine, TurnStep::BeginCombat);
    attack_with(&mut engine, &[fomo, aurelia]);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        0,
        "Delirium now holds, but this is not Fear of Missing Out's first attack this turn"
    );
    assert_eq!(
        advance_to(&mut engine, TurnStep::Main2).last(),
        Some(&TurnStep::Main2)
    );
}

fn fill_graveyard_fourth_type(engine: &mut GameEngine) {
    inject_graveyard_card(engine, 0, "forest");
}

#[test]
fn issue_404_two_combats_added_after_the_same_combat_both_occur() {
    let mut engine = engine(404_004);
    let fomo = relocate_to_battlefield(&mut engine, 0, FOMO, false);
    let aurelia = relocate_to_battlefield(&mut engine, 0, AURELIA, false);
    fill_graveyard(&mut engine, 4);
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");

    attack_with(&mut engine, &[fomo, aurelia]);
    answer_trigger_order_in_engine_order(&mut engine);
    assert_eq!(
        engine.state.pending_triggers.len(),
        1,
        "Fear of Missing Out's target"
    );
    choose_trigger_target(&mut engine, fomo);
    resolve_entire_stack_two_player(&mut engine);
    advance_to(&mut engine, TurnStep::BeginCombat);

    // Neither creature attacks in the two added combats, which still both occur.
    let mut added_combats = 1;
    loop {
        advance_to(&mut engine, TurnStep::DeclareAttackers);
        engine
            .apply_scenario_command(0, &primitive_yield())
            .expect("declare no attackers");
        let trace = advance_to(&mut engine, TurnStep::EndCombat);
        assert!(!trace.contains(&TurnStep::Main2));
        pass_priority_round(&mut engine);
        match engine.state.turn_step {
            TurnStep::BeginCombat => added_combats += 1,
            TurnStep::Main2 => break,
            other => panic!("unexpected step after end of combat: {other:?}"),
        }
    }
    assert_eq!(added_combats, 2, "both added combats follow the first one");
    assert_eq!(life(&engine, 1), 20 - 2 - 3);
}

#[test]
fn issue_404_an_illegal_target_means_no_additional_combat() {
    let mut engine = engine(404_005);
    let fomo = relocate_to_battlefield(&mut engine, 0, FOMO, false);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    fill_graveyard(&mut engine, 4);
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");

    attack_with(&mut engine, &[fomo]);
    choose_trigger_target(&mut engine, bears);
    assert_eq!(engine.state.stack.len(), 1);
    move_permanent_to_graveyard(&mut engine, 0, bears);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(
        advance_to(&mut engine, TurnStep::Main2),
        [
            TurnStep::DeclareBlockers,
            TurnStep::CombatDamage,
            TurnStep::EndCombat,
            TurnStep::Main2,
        ],
        "the ability did not resolve, so no combat phase was added"
    );
}

#[test]
fn issue_404_beginning_of_combat_triggers_fire_in_the_added_combat() {
    let mut engine = engine(404_006);
    let aurelia = relocate_to_battlefield(&mut engine, 0, AURELIA, false);
    let shaman = relocate_to_battlefield(&mut engine, 0, "battle-rattle_shaman", false);
    let mut beginning_of_combat_triggers = 0;
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    for combat in 0..2 {
        assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
        assert_eq!(
            engine.state.pending_triggers.len(),
            1,
            "Battle-Rattle Shaman triggers at the beginning of combat {combat}"
        );
        beginning_of_combat_triggers += 1;
        choose_trigger_target(&mut engine, shaman);
        pass_both_players(&mut engine);
        answer_optional_triggered_ability_choice(&mut engine, ResolutionChoiceDecision::Decline);
        assert!(engine.state.stack.is_empty());
        attack_with(&mut engine, &[aurelia]);
        resolve_entire_stack_two_player(&mut engine);
        let trace = advance_to(&mut engine, TurnStep::EndCombat);
        assert_eq!(trace.last(), Some(&TurnStep::EndCombat));
        pass_priority_round(&mut engine);
    }
    assert_eq!(beginning_of_combat_triggers, 2);
    assert_eq!(engine.state.turn_step, TurnStep::Main2);
}

#[test]
fn issue_404_fear_of_missing_out_enters_and_discards_then_draws() {
    let mut engine = engine(404_007);
    ensure_card_in_hand(&mut engine, 0, FOMO);
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(&engine, 0, FOMO), vec![]),
        )
        .expect("cast Fear of Missing Out");
    let hand_before = engine.state.players[0].hand.clone();
    let top = *engine.state.players[0]
        .library
        .front()
        .expect("library top");
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.stack.len(),
        1,
        "the enters trigger is on the stack"
    );
    pass_both_players(&mut engine);
    let pending = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("the discard comes first");
    assert_eq!(pending.deciding_player, 0);
    assert!(
        !engine.state.players[0].hand.contains(&top),
        "nothing is drawn before the discard"
    );
    let discarded = hand_before[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![discarded]))
        .expect("discard one card");
    assert_eq!(engine.state.objects[&discarded].zone, Zone::Graveyard);
    assert!(
        engine.state.players[0].hand.contains(&top),
        "then draw a card"
    );
    assert_eq!(engine.state.players[0].hand.len(), hand_before.len());
}

#[test]
fn issue_404_fear_of_missing_out_still_draws_from_an_empty_hand() {
    let mut engine = engine(404_008);
    ensure_card_in_hand(&mut engine, 0, FOMO);
    let fomo_card = engine.state.players[0].hand[hand_index_for_card(&engine, 0, FOMO)];
    let others: Vec<u32> = engine.state.players[0]
        .hand
        .iter()
        .copied()
        .filter(|card| *card != fomo_card)
        .collect();
    for card in others {
        engine.state.players[0]
            .hand
            .retain(|candidate| *candidate != card);
        engine.state.players[0].library.push_back(card);
        engine.state.objects.get_mut(&card).expect("card").zone = Zone::Library;
    }
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell(0, vec![]))
        .expect("cast Fear of Missing Out");
    let top = *engine.state.players[0]
        .library
        .front()
        .expect("library top");
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.players[0].hand, [top]);
}
