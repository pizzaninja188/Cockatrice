//! Actual-card scenarios for the queue-v152 split cohort.
//!
//! Each card is one physical card with two independently castable faces. The canaries exercise
//! each face's printed cost, target and effect; the shared split lifecycle is already covered by
//! Fire // Ice.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;

fn game(seed: u64, specials: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", specials),
        vec!["forest".into(); 20],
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

#[test]
fn q152_split_canary_hardest_night_day_scopes_each_half_to_its_own_target() {
    let mut engine = game(152_011_001, &["night_day", "night_day"]);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let opponent_bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let card = relocate_to_hand(&mut engine, 0, "night_day");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("Night // Day in hand");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(bears), 0))
        .expect("cast Night");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(1));
    assert_eq!(engine.effective_toughness(bears), Some(1));

    let card = relocate_to_hand(&mut engine, 0, "night_day");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("second Night // Day in hand");
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_player(1), 1))
        .expect("cast Day");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(1));
    assert_eq!(engine.effective_toughness(bears), Some(1));
    assert_eq!(engine.effective_power(opponent_bears), Some(3));
    assert_eq!(engine.effective_toughness(opponent_bears), Some(3));
}

#[test]
fn q152_split_pain_suffering_apply_their_printed_effects() {
    let mut engine = game(152_012_001, &["pain_suffering"]);
    let victim_cards = [
        inject_card_into_hand(&mut engine, 1, "plains"),
        inject_card_into_hand(&mut engine, 1, "island"),
    ];
    let card = relocate_to_hand(&mut engine, 0, "pain_suffering");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("Pain // Suffering in hand");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_player(1), 0))
        .expect("cast Pain");
    let batch = pass_both_players_with_batch(&mut engine);
    let offer = find_resolution_choice(&batch).expect("the targeted player chooses a discard");
    assert_eq!(offer.deciding_player_id, 1);
    engine
        .apply_scenario_command(
            offer.deciding_player_id,
            &submit_resolution_choice(vec![victim_cards[1]]),
        )
        .expect("choose the discard");
    assert_eq!(
        engine.state.objects[&victim_cards[1]].zone,
        tricerules_core::Zone::Graveyard
    );
    assert_eq!(
        engine.state.objects[&victim_cards[0]].zone,
        tricerules_core::Zone::Hand
    );

    let mut engine = game(152_012_002, &["pain_suffering", "pain_suffering"]);
    let land = relocate_to_battlefield(&mut engine, 1, "forest", false);
    let card = relocate_to_hand(&mut engine, 0, "pain_suffering");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("second Pain // Suffering in hand");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(land), 1))
        .expect("cast Suffering");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&land].zone,
        tricerules_core::Zone::Graveyard
    );
}

#[test]
fn q152_split_rough_tumble_scope_the_flying_filters() {
    for (face_index, expected_nonflyer_zone, expected_flyer_zone) in [
        (
            0,
            tricerules_core::Zone::Graveyard,
            tricerules_core::Zone::Battlefield,
        ),
        (
            1,
            tricerules_core::Zone::Battlefield,
            tricerules_core::Zone::Graveyard,
        ),
    ] {
        let mut engine = game(152_013_000 + face_index as u64, &["rough_tumble"]);
        let nonflyer = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let flyer = inject_creature_on_battlefield(&mut engine, 1, "ornithopter");
        let card = relocate_to_hand(&mut engine, 0, "rough_tumble");
        let slot = engine.state.players[0]
            .hand
            .iter()
            .position(|&object| object == card)
            .expect("Rough // Tumble in hand");
        give_mana(
            &mut engine,
            0,
            if face_index == 0 {
                ManaGift {
                    r: 1,
                    c: 1,
                    ..Default::default()
                }
            } else {
                ManaGift {
                    r: 1,
                    c: 5,
                    ..Default::default()
                }
            },
        );
        engine
            .apply_scenario_command(0, &cast_spell_face(slot, vec![], face_index))
            .expect("cast the chosen half");
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&nonflyer].zone, expected_nonflyer_zone,
            "face {face_index}: nonflying creature"
        );
        assert_eq!(
            engine.state.objects[&flyer].zone, expected_flyer_zone,
            "face {face_index}: flying creature"
        );
        if expected_nonflyer_zone == tricerules_core::Zone::Battlefield {
            assert_eq!(engine.state.objects[&nonflyer].damage, 0);
        }
        if expected_flyer_zone == tricerules_core::Zone::Battlefield {
            assert_eq!(engine.state.objects[&flyer].damage, 0);
        }
    }
}

#[test]
fn q152_split_assault_battery_deal_damage_and_make_an_elephant() {
    let mut engine = game(152_014_001, &["assault_battery"]);
    let card = relocate_to_hand(&mut engine, 0, "assault_battery");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("Assault // Battery in hand");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_player(1), 0))
        .expect("cast Assault");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].life, 18);

    let mut engine = game(152_014_002, &["assault_battery", "assault_battery"]);
    let card = relocate_to_hand(&mut engine, 0, "assault_battery");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("second Assault // Battery in hand");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .expect("cast Battery");
    resolve_entire_stack_two_player(&mut engine);
    let elephants = battlefield_token_oids(&engine, 0, "elephant_g_3_3");
    assert_eq!(elephants.len(), 1, "Battery creates one Elephant token");
    assert_eq!(engine.effective_power(elephants[0]), Some(3));
    assert_eq!(engine.effective_toughness(elephants[0]), Some(3));
}

#[test]
fn q152_split_wane_destroys_only_the_chosen_enchantment() {
    let mut engine = game(152_015_001, &["wax_wane"]);
    let survivor = inject_permanent_on_battlefield(&mut engine, 1, "seal_of_fire");
    let doomed = inject_permanent_on_battlefield(&mut engine, 1, "seal_of_fire");
    let card = relocate_to_hand(&mut engine, 0, "wax_wane");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("Wax // Wane in hand");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(doomed), 1))
        .expect("cast Wane");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&doomed].zone,
        tricerules_core::Zone::Graveyard
    );
    assert_eq!(
        engine.state.objects[&survivor].zone,
        tricerules_core::Zone::Battlefield
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        tricerules_core::Zone::Graveyard
    );
}

#[test]
fn q152_split_canary_simplest_wax_pumps_the_chosen_creature() {
    let mut engine = game(152_010_001, &["wax_wane"]);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let card = relocate_to_hand(&mut engine, 0, "wax_wane");
    let slot = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == card)
        .expect("Wax // Wane in hand");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(bears), 0))
        .expect("cast Wax");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(4));
    assert_eq!(engine.effective_toughness(bears), Some(4));
    assert_eq!(
        engine.state.objects[&card].zone,
        tricerules_core::Zone::Graveyard
    );
}
