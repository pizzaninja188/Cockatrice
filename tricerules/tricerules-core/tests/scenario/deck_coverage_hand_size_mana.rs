//! Exact deck-corpus coverage for four cards sharing the existing NoMaximumHandSize ability.
//!
//! Oracle text is from the pinned Scryfall corpus. CR 514.1 applies the maximum hand size during
//! cleanup; CR 604.1 describes static abilities as continuously true while they apply.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

fn two_player_engine(seed: u64) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("island", &[]), deck_with("forest", &[])]),
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn verify_no_maximum_hand_size(card_id: &str, seed: u64, is_land: bool, mana_cost: u32) {
    let mut engine = two_player_engine(seed);
    let source = inject_card_into_hand(&mut engine, 0, card_id);
    let slot = hand_index_for_card(&engine, 0, card_id);

    if is_land {
        engine
            .apply_scenario_command(0, &play_land(slot))
            .expect("play Reliquary Tower as a land");
    } else {
        engine.state.players[0].mana_pool.ordinary_mut().colorless = mana_cost;
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast the hand-size artifact");
        resolve_entire_stack_two_player(&mut engine);
    }
    assert_eq!(engine.state.objects[&source].zone, Zone::Battlefield);

    for player in 0..2 {
        while engine.state.players[player].hand.len() < 9 {
            inject_card_into_hand(&mut engine, player, "forest");
        }
    }

    engine.state.turn_step = tricerules_core::TurnStep::EndStep;
    engine
        .apply_scenario_command(0, &pass())
        .expect("pass the active player's end step");
    engine
        .apply_scenario_command(1, &pass())
        .expect("pass the opponent's end step");

    assert_eq!(engine.state.cleanup_discard_player, None);
    assert_eq!(engine.state.players[0].hand.len(), 9);
    assert_eq!(engine.state.active_player_id(), 1);

    engine.state.turn_step = tricerules_core::TurnStep::EndStep;
    engine
        .apply_scenario_command(1, &pass())
        .expect("pass the next active player's end step");
    engine
        .apply_scenario_command(0, &pass())
        .expect("pass priority to the next active player");
    assert_eq!(engine.state.cleanup_discard_player, Some(1));
}

#[test]
fn spellbook_removes_its_controllers_hand_limit_at_cleanup() {
    verify_no_maximum_hand_size("spellbook", 20_260_951, false, 0);
}

#[test]
fn decanter_of_endless_water_removes_its_controllers_hand_limit_at_cleanup() {
    verify_no_maximum_hand_size("decanter_of_endless_water", 20_260_952, false, 3);
}

#[test]
fn thought_vessel_removes_its_controllers_hand_limit_at_cleanup() {
    verify_no_maximum_hand_size("thought_vessel", 20_260_953, false, 2);
}

#[test]
fn reliquary_tower_removes_its_controllers_hand_limit_at_cleanup() {
    verify_no_maximum_hand_size("reliquary_tower", 20_260_954, true, 0);
}

#[test]
fn hand_limit_mana_sources_produce_every_printed_option_immediately() {
    type Mana = (u32, u32, u32, u32, u32, u32);
    let cards: [(&str, bool, u32, &[Mana]); 3] = [
        ("thought_vessel", false, 2, &[(0, 0, 0, 0, 0, 1)]),
        (
            "decanter_of_endless_water",
            false,
            3,
            &[
                (1, 0, 0, 0, 0, 0),
                (0, 1, 0, 0, 0, 0),
                (0, 0, 1, 0, 0, 0),
                (0, 0, 0, 1, 0, 0),
                (0, 0, 0, 0, 1, 0),
            ],
        ),
        ("reliquary_tower", true, 0, &[(0, 0, 0, 0, 0, 1)]),
    ];
    for (card_index, (card, is_land, cost, options)) in cards.iter().enumerate() {
        for (option, expected) in options.iter().enumerate() {
            let mut engine = two_player_engine(20_261_100 + (card_index * 5 + option) as u64);
            let source = inject_card_into_hand(&mut engine, 0, card);
            let slot = hand_index_for_card(&engine, 0, card);
            if *is_land {
                engine
                    .apply_scenario_command(0, &play_land(slot))
                    .expect("play land");
            } else {
                engine.state.players[0].mana_pool.ordinary_mut().colorless = *cost;
                engine
                    .apply_scenario_command(0, &cast_spell(slot, vec![]))
                    .expect("cast artifact");
                resolve_entire_stack_two_player(&mut engine);
            }
            assert_eq!(engine.state.objects[&source].zone, Zone::Battlefield);
            assert!(!engine.state.objects[&source].tapped);
            engine.state.players[0].mana_pool = Default::default();
            let mut command = activate_ability_for(&engine, source, 0, vec![]);
            let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
                unreachable!()
            };
            ability.mana_option_index = option as u32;
            let before = serde_json::to_value(&engine.state).unwrap();
            engine
                .apply_scenario_command(1, &command)
                .expect_err("opponent cannot tap this source");
            assert_eq!(serde_json::to_value(&engine.state).unwrap(), before);
            engine
                .apply_scenario_command(0, &command)
                .expect("produce printed mana");
            let pool = &engine.state.players[0].mana_pool.unrestricted();
            assert_eq!(
                (
                    pool.white,
                    pool.blue,
                    pool.black,
                    pool.red,
                    pool.green,
                    pool.colorless
                ),
                *expected,
                "{card} option {option}"
            );
            assert!(engine.state.objects[&source].tapped);
            assert!(
                engine.state.stack.is_empty(),
                "mana ability resolves immediately"
            );
            assert!(engine.state.pending_resolution.is_none());
            let after = serde_json::to_value(&engine.state).unwrap();
            engine
                .apply_scenario_command(0, &command)
                .expect_err("tapped source cannot pay again");
            assert_eq!(serde_json::to_value(&engine.state).unwrap(), after);
        }
    }
}
