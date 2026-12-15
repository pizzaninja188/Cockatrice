//! Issue #347: the Endure cohort on the typed `Endure` instruction (CR 701.63).
//!
//! Each card is played from the real registry: the trigger or activation fires, the enduring
//! permanent's controller picks counters or the N/N white Spirit, and endure 0 does nothing.

use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::primitives::CounterKind;
use tricerules_proto::ruled::v1::{
    self as rv1, ruled_command::Cmd, ActivateAbility, ChoiceKind, ResolutionChoiceDecision,
    RuledCommand, SubmitResolutionChoice,
};

const SPIRIT: &str = tricerules_cards::primitives::ENDURE_SPIRIT_TOKEN_ID;
const COUNTERS: u32 = 0;
const SPIRIT_BRANCH: u32 = 1;

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        std::iter::repeat_n("plains".to_string(), 20).collect(),
        std::iter::repeat_n("mountain".to_string(), 20).collect(),
    ]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            flex_payments: vec![],
            resolution_prompt_id: 0,
            chosen_object_ids: Vec::new(),
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            cast_spell: None,
            spell_cast_announcement: None,
            chosen_combat_defender: None,
            payment: None,
            restricted_mana: vec![],
            chosen_player_ids: vec![],
        })),
    }
}

/// A printed-P/T permanent on P0's battlefield (the inject helper would force 2/2).
fn on_battlefield(engine: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(engine, player, card_id);
    put_creature_on_battlefield(engine, player, card_id)
}

fn cast_from_hand(
    engine: &mut GameEngine,
    player: usize,
    card_id: &str,
    targets: Vec<rv1::TargetRef>,
) {
    inject_card_into_hand(engine, player, card_id);
    grant_pool(engine, player);
    let index = hand_index_for_card(engine, player, card_id);
    engine
        .apply_scenario_command(player as i32, &cast_spell(index, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
}

fn endure_prompt_player(engine: &GameEngine) -> i32 {
    let pending = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("endure counters-or-Spirit choice");
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    pending.deciding_player
}

fn plus_one_counters(engine: &GameEngine, object: u32) -> u32 {
    engine.state.objects[&object].counter_count(CounterKind::PlusOnePlusOne)
}

fn spirit_sizes(engine: &GameEngine, player: usize) -> Vec<(u32, u32)> {
    battlefield_token_oids(engine, player, SPIRIT)
        .into_iter()
        .map(|spirit| {
            (
                engine.effective_power(spirit).expect("Spirit power"),
                engine
                    .effective_toughness(spirit)
                    .expect("Spirit toughness"),
            )
        })
        .collect()
}

/// Declare `card_id` (already on P0's battlefield) as the lone attacker and put its attack
/// trigger on the stack.
fn attack_with(seed: u64, card_id: &str) -> (GameEngine, u32) {
    let decks = Some(vec![
        deck_with("plains", &[card_id]),
        deck_with("mountain", &[]),
    ]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new engine");
    advance_to_declare_attackers(&mut engine);
    let attacker = relocate_to_battlefield(&mut engine, 0, card_id, false);
    semantic::accepted(&mut engine, 0, &declare_attackers(vec![attacker]));
    answer_trigger_order_in_engine_order(&mut engine);
    (engine, attacker)
}

#[test]
fn issue_347_anafenza_endures_two_for_another_nontoken_creature_you_control_dying() {
    let mut engine = engine(347_001);
    let anafenza = on_battlefield(&mut engine, 0, "anafenza,_unyielding_lineage");
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");

    // An opponent's creature dying is not "you control": no trigger.
    cast_from_hand(&mut engine, 0, "lightning_bolt", target_object(opposing));
    pass_both_players(&mut engine);
    assert!(engine.state.stack.is_empty());
    assert!(engine.state.pending_resolution.is_none());

    cast_from_hand(&mut engine, 0, "lightning_bolt", target_object(bears));
    pass_both_players(&mut engine);
    answer_trigger_order_in_engine_order(&mut engine);
    pass_both_players(&mut engine);
    assert_eq!(endure_prompt_player(&engine), 0);
    engine
        .apply_scenario_command(0, &select_branch(COUNTERS))
        .expect("Anafenza takes the counters");
    assert_eq!(plus_one_counters(&engine, anafenza), 2);
    assert!(spirit_sizes(&engine, 0).is_empty());
}

#[test]
fn issue_347_anafenza_dying_alongside_others_endures_for_each_through_a_spirit() {
    let mut engine = engine(347_002);
    let anafenza = on_battlefield(&mut engine, 0, "anafenza,_unyielding_lineage");
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");

    // Ruling 2025-04-04: Anafenza's ability looks back and triggers for each other nontoken
    // creature that died with it; the departed Anafenza can't take counters, so each endure
    // creates its 2/2 Spirit without a prompt.
    cast_from_hand(&mut engine, 0, "wrath_of_god", Vec::new());
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.objects[&anafenza].zone,
        tricerules_core::Zone::Graveyard
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(spirit_sizes(&engine, 0), vec![(2, 2), (2, 2)]);
}

#[test]
fn issue_347_descendant_of_storms_endures_only_when_the_optional_cost_is_paid() {
    let (mut paid, descendant) = attack_with(347_010, "descendant_of_storms");
    grant_pool(&mut paid, 0);
    pass_both_players(&mut paid);
    paid.apply_scenario_command(0, &select_branch(0))
        .expect("choose to pay {1}{W}");
    assert_eq!(
        paid.state
            .pending_resolution
            .as_ref()
            .expect("mana payment")
            .presentation
            .choice_kind,
        ChoiceKind::ManaPayment
    );
    submit_mana_resolution_decision(&mut paid, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {1}{W}");
    assert_eq!(endure_prompt_player(&paid), 0);
    paid.apply_scenario_command(0, &select_branch(SPIRIT_BRANCH))
        .expect("create the Spirit");
    assert_eq!(spirit_sizes(&paid, 0), vec![(1, 1)]);
    assert_eq!(plus_one_counters(&paid, descendant), 0);

    let (mut declined, descendant) = attack_with(347_011, "descendant_of_storms");
    grant_pool(&mut declined, 0);
    pass_both_players(&mut declined);
    declined
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline to pay");
    assert!(declined.state.pending_resolution.is_none());
    assert!(spirit_sizes(&declined, 0).is_empty());
    assert_eq!(plus_one_counters(&declined, descendant), 0);
}

#[test]
fn issue_347_inspirited_vanguard_endures_two_on_entry_and_on_attack() {
    let mut entry = engine(347_020);
    cast_from_hand(&mut entry, 0, "inspirited_vanguard", Vec::new());
    pass_both_players(&mut entry);
    pass_both_players(&mut entry);
    assert_eq!(endure_prompt_player(&entry), 0);
    entry
        .apply_scenario_command(0, &select_branch(SPIRIT_BRANCH))
        .expect("create the Spirit");
    assert_eq!(spirit_sizes(&entry, 0), vec![(2, 2)]);

    let (mut attack, vanguard) = attack_with(347_021, "inspirited_vanguard");
    pass_both_players(&mut attack);
    assert_eq!(endure_prompt_player(&attack), 0);
    attack
        .apply_scenario_command(0, &select_branch(COUNTERS))
        .expect("take the counters");
    assert_eq!(plus_one_counters(&attack, vanguard), 2);
}

#[test]
fn issue_347_sinkhole_surveyor_loses_one_life_then_endures_one() {
    let (mut engine, surveyor) = attack_with(347_030, "sinkhole_surveyor");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.players[0].life, 19);
    assert_eq!(endure_prompt_player(&engine), 0);
    engine
        .apply_scenario_command(0, &select_branch(COUNTERS))
        .expect("take the counter");
    assert_eq!(plus_one_counters(&engine, surveyor), 1);
}

fn activate_krumar(
    engine: &mut GameEngine,
    krumar: u32,
    x_value: u32,
) -> Result<(), tricerules_core::EngineError> {
    let command = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: krumar,
            ability_index: 0,
            x_value,
            expected_zone_change_generation: engine
                .state
                .zone_change_generation
                .get(&krumar)
                .copied()
                .unwrap_or(0),
            ..Default::default()
        })),
    };
    engine.apply_scenario_command(0, &command).map(|_| ())
}

#[test]
fn issue_347_krumar_initiate_pays_x_life_and_endures_x() {
    let mut engine = engine(347_040);
    let krumar = on_battlefield(&mut engine, 0, "krumar_initiate");
    grant_pool(&mut engine, 0);
    activate_krumar(&mut engine, krumar, 3).expect("activate with X = 3");
    // CR 107.3 / 119.4: X is announced with the activation and the life is paid as a cost.
    assert_eq!(engine.state.players[0].life, 17);
    assert!(engine.state.objects[&krumar].tapped);
    pass_both_players(&mut engine);
    assert_eq!(endure_prompt_player(&engine), 0);
    engine
        .apply_scenario_command(0, &select_branch(SPIRIT_BRANCH))
        .expect("create the Spirit");
    assert_eq!(spirit_sizes(&engine, 0), vec![(3, 3)]);
}

#[test]
fn issue_347_krumar_initiate_rejects_x_above_life_and_endure_zero_does_nothing() {
    let mut engine = engine(347_041);
    let krumar = on_battlefield(&mut engine, 0, "krumar_initiate");
    grant_pool(&mut engine, 0);
    engine.state.players[0].life = 2;
    activate_krumar(&mut engine, krumar, 3).expect_err("cannot pay 3 life from 2");
    assert_eq!(engine.state.players[0].life, 2);
    assert!(!engine.state.objects[&krumar].tapped);

    // CR 701.63b: endure 0 does nothing; X = 0 pays no life.
    activate_krumar(&mut engine, krumar, 0).expect("activate with X = 0");
    assert_eq!(engine.state.players[0].life, 2);
    pass_both_players(&mut engine);
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.stack.is_empty());
    assert!(spirit_sizes(&engine, 0).is_empty());
    assert_eq!(plus_one_counters(&engine, krumar), 0);
}

#[test]
fn issue_347_krumar_initiate_activates_only_as_a_sorcery() {
    let mut engine = engine(347_042);
    let krumar = on_battlefield(&mut engine, 0, "krumar_initiate");
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast_from_hand(&mut engine, 0, "lightning_bolt", target_object(bears));
    activate_krumar(&mut engine, krumar, 1).expect_err("the stack is not empty");
    assert_eq!(engine.state.players[0].life, 20);
}

#[test]
fn issue_347_warden_of_the_grove_makes_the_entering_creature_endure_its_counter_total() {
    let mut engine = engine(347_050);
    let warden = on_battlefield(&mut engine, 0, "warden_of_the_grove");
    engine
        .state
        .objects
        .get_mut(&warden)
        .expect("Warden")
        .set_counter(CounterKind::PlusOnePlusOne, 2);
    cast_from_hand(&mut engine, 0, "grizzly_bears", Vec::new());
    pass_both_players(&mut engine);
    let bears = battlefield_object_for_card(&engine, 0, "grizzly_bears");
    pass_both_players(&mut engine);
    assert_eq!(endure_prompt_player(&engine), 0);
    engine
        .apply_scenario_command(0, &select_branch(COUNTERS))
        .expect("the entering creature takes the counters");
    assert_eq!(plus_one_counters(&engine, bears), 2);
    assert_eq!(plus_one_counters(&engine, warden), 2);
}

#[test]
fn issue_347_warden_of_the_grove_uses_last_known_counters_and_endure_zero_does_nothing() {
    // No counters on Warden: endure 0 does nothing (CR 701.63b).
    let mut empty = engine(347_051);
    on_battlefield(&mut empty, 0, "warden_of_the_grove");
    cast_from_hand(&mut empty, 0, "grizzly_bears", Vec::new());
    pass_both_players(&mut empty);
    resolve_entire_stack_two_player(&mut empty);
    assert!(empty.state.pending_resolution.is_none());
    assert!(spirit_sizes(&empty, 0).is_empty());

    // Ruling 2025-04-04: X uses Warden's last-known counters once it has left.
    let mut engine = engine(347_052);
    let warden = on_battlefield(&mut engine, 0, "warden_of_the_grove");
    engine
        .state
        .objects
        .get_mut(&warden)
        .expect("Warden")
        .set_counter(CounterKind::PlusOnePlusOne, 3);
    cast_from_hand(&mut engine, 0, "grizzly_bears", Vec::new());
    pass_both_players(&mut engine);
    answer_trigger_order_in_engine_order(&mut engine);
    cast_from_hand(&mut engine, 0, "murder", target_object(warden));
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.objects[&warden].zone,
        tricerules_core::Zone::Graveyard
    );
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(0, &select_branch(SPIRIT_BRANCH))
        .expect("create the Spirit");
    assert_eq!(spirit_sizes(&engine, 0), vec![(3, 3)]);
}
