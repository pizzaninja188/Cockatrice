//! Copies of spells that differ from the original, and spells that can't be copied (#438).
//!
//! CR 113.6g, 707.9a, 707.10, 707.10c and 707.10f; Choreographed Sparks Oracle text.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_card_model::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{self as rv1, TargetRef};

const SPARKS: &str = "choreographed_sparks";

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("mountain", &[]), deck_with("mountain", &[])]),
    )
}

/// Cast `card` and return the spell.
fn announce(engine: &mut GameEngine, player: i32, card: &str, targets: Vec<TargetRef>) -> u32 {
    let index = player as usize;
    inject_card_into_hand(engine, index, card);
    grant_pool(engine, index);
    let slot = hand_index_for_card(engine, index, card);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    engine.state.stack.last().unwrap().id
}

fn cast_sparks(engine: &mut GameEngine, modes: Vec<(u32, Vec<TargetRef>)>) -> bool {
    let sparks = inject_card_into_hand(engine, 0, SPARKS);
    grant_pool(engine, 0);
    let slot = hand_index_for_card(engine, 0, SPARKS);
    let cast = engine
        .apply_scenario_command(0, &cast_modal_spell(slot, modes))
        .is_ok();
    if !cast {
        engine.state.players[0].hand.retain(|id| *id != sparks);
        engine.state.objects.remove(&sparks);
    }
    cast
}

fn copies(engine: &GameEngine) -> Vec<u32> {
    let stack = &engine.state.stack;
    stack
        .iter()
        .filter(|item| item.is_copy)
        .map(|item| item.id)
        .collect()
}

/// Copy `spell` with the creature mode and return the copy, still on the stack.
fn copy_creature(engine: &mut GameEngine, spell: u32) -> u32 {
    assert!(cast_sparks(engine, vec![(1, target_object(spell))]));
    pass_both_players(engine);
    *copies(engine).last().expect("a copy on the stack")
}

#[test]
fn both_modes_copy_in_order_and_the_creature_copy_is_sacrificed_at_the_end_step() {
    let mut engine = engine(438_001);
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let giant = announce(&mut engine, 0, "hill_giant", vec![]);
    let bolt = announce(&mut engine, 0, "lightning_bolt", target_player(1));
    assert!(cast_sparks(
        &mut engine,
        vec![(0, target_object(bolt)), (1, target_object(giant))],
    ));
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = find_resolution_choice(&batch).expect("new targets for the Bolt copy");
    assert_eq!(choice.deciding_player_id, 0);
    assert!(copies(&engine).is_empty(), "the second mode waits");
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![bears]))
        .expect("the copy may target the creature");

    let order: Vec<_> = engine
        .state
        .stack
        .iter()
        .map(|item| (item.card_id.as_str(), item.is_copy))
        .collect();
    assert_eq!(
        order,
        [
            ("hill_giant", false),
            ("lightning_bolt", false),
            ("lightning_bolt", true),
            ("hill_giant", true),
        ]
    );
    let token = engine.state.stack.last().unwrap().id;
    let entered = pass_both_players_with_batch(&mut engine);
    let [created] = token_created_events(&entered)[..] else {
        panic!("the copy becomes one token");
    };
    let identity = created.identity.as_ref().unwrap();
    assert_eq!(identity.name, "Hill Giant");
    assert_eq!(identity.keywords, ["Haste"]);
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[1].life, 17, "the original Bolt");
    assert!(engine.effective_has_keyword(token, Keyword::Haste));
    assert!(!engine.effective_has_keyword(giant, Keyword::Haste));

    advance_to_end_step(&mut engine, 0);
    let [trigger] = &engine.state.stack[..] else {
        panic!("only the token has the ability");
    };
    assert_eq!(trigger.source_permanent_id, Some(token));
    let text = engine.state.stack_presentations[&trigger.id]
        .primary
        .clone()
        .expect("the ability shows its printed text");
    assert_eq!(text.card_id, SPARKS);
    assert_eq!(text.path.len(), 1);
    assert_ne!(text.oracle_text_sha256, "");
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.players[0].battlefield.contains(&token));
    assert!(engine.state.players[0].battlefield.contains(&giant));
}

#[test]
fn each_mode_targets_only_your_spells_of_its_types() {
    let mut engine = engine(438_002);
    let giant = announce(&mut engine, 0, "hill_giant", vec![]);
    let bolt = announce(&mut engine, 0, "lightning_bolt", target_player(1));
    engine
        .apply_scenario_command(0, &pass())
        .expect("P1 receives priority");
    let theirs = announce(&mut engine, 1, "lightning_bolt", target_player(0));
    engine
        .apply_scenario_command(1, &pass())
        .expect("P0 receives priority");
    for (mode, spell) in [(0, theirs), (0, giant), (1, bolt)] {
        assert!(
            !cast_sparks(&mut engine, vec![(mode, target_object(spell))]),
            "mode {mode}"
        );
    }
    assert!(cast_sparks(&mut engine, vec![(0, target_object(bolt))]));
}

#[test]
fn a_spell_that_cant_be_copied_is_a_legal_target_but_no_effect_copies_it() {
    let mut engine = engine(438_003);
    // Doublecast copies the next instant or sorcery spell through a trigger.
    announce(&mut engine, 0, "doublecast", vec![]);
    pass_both_players(&mut engine);
    let giant = announce(&mut engine, 0, "hill_giant", vec![]);
    assert!(cast_sparks(&mut engine, vec![(1, target_object(giant))]));
    let sparks = engine
        .state
        .stack
        .iter()
        .find(|item| item.card_id == SPARKS)
        .unwrap()
        .id;
    assert!(engine.state.stack.last().unwrap().is_triggered);
    pass_both_players(&mut engine);
    assert!(copies(&engine).is_empty(), "Doublecast");

    announce(&mut engine, 0, "twincast", target_object(sparks));
    let batch = pass_both_players_with_batch(&mut engine);
    assert!(engine.state.pending_resolution.is_none());
    assert!(copies(&engine).is_empty(), "Twincast");
    assert!(!batch
        .events
        .iter()
        .any(|event| matches!(&event.ev, Some(Ev::StackPushed(_)))));
    pass_both_players(&mut engine);
    assert_eq!(copies(&engine).len(), 1, "Sparks itself still resolves");
}

#[test]
fn copies_of_the_copy_and_of_its_token_have_the_added_abilities() {
    let mut engine = engine(438_004);
    let giant = announce(&mut engine, 0, "hill_giant", vec![]);
    let first = copy_creature(&mut engine, giant);
    let second = copy_creature(&mut engine, first);
    resolve_entire_stack_two_player(&mut engine);
    announce(
        &mut engine,
        0,
        "cackling_counterpart",
        target_object(second),
    );
    resolve_entire_stack_two_player(&mut engine);
    let third = *engine.state.players[0].battlefield.last().unwrap();
    for token in [first, second, third] {
        assert!(engine.effective_has_keyword(token, Keyword::Haste));
    }

    advance_to_end_step(&mut engine, 0);
    // CR 707.9a: the second copy gained the ability beside the one it copied.
    answer_trigger_order_in_engine_order(&mut engine);
    let triggers = |source| {
        let stack = engine.state.stack.iter();
        stack
            .filter(|item| item.source_permanent_id == Some(source))
            .count()
    };
    assert_eq!([first, second, third].map(triggers), [1, 2, 2]);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].battlefield, [giant]);
}

#[test]
fn a_copied_face_down_creature_spell_gains_the_abilities_and_reveals_nothing() {
    let mut engine = engine(438_005);
    inject_card_into_hand(&mut engine, 0, "alley_assailant");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "alley_assailant");
    let face_down = RuledCommand {
        cmd: Some(Cmd::CastSpell(rv1::CastSpell {
            cast_method: rv1::CastMethod::Disguise as i32,
            source: Some(hand_cast_source(slot)),
            ..Default::default()
        })),
    };
    engine
        .apply_scenario_command(0, &face_down)
        .expect("cast face down");
    let original = engine.state.stack.last().unwrap().id;
    let token = copy_creature(&mut engine, original);
    let entered = pass_both_players_with_batch(&mut engine);
    assert!(!format!("{:?}", entered.events)
        .to_lowercase()
        .contains("assailant"));
    assert_eq!(engine.effective_power(token), Some(2));
    assert!(engine.effective_has_keyword(token, Keyword::Haste));
    resolve_entire_stack_two_player(&mut engine);
    advance_to_end_step(&mut engine, 0);
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.players[0].battlefield.contains(&token));
}

#[test]
fn the_token_is_sacrificed_at_an_opponents_end_step_too() {
    let mut engine = engine(438_006);
    advance_to_main1_for(&mut engine, 1);
    engine
        .apply_scenario_command(1, &pass())
        .expect("P0 receives priority");
    let viper = announce(&mut engine, 0, "ambush_viper", vec![]);
    let token = copy_creature(&mut engine, viper);
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.players[0].battlefield.contains(&token));
    advance_to_end_step(&mut engine, 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].battlefield, [viper]);
}
