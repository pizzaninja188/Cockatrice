//! Actual-card scenarios for the queue-v153 split-card remainder.
//!
//! Each card is a `Layout::Split` card whose two halves are independently castable. The canaries
//! exercise each printed half, its exact cost, targets and resolution; the shared split-card
//! lifecycle is already covered by the queue-v152 split cohort.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::{TurnStep, Zone};

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("forest", ours), deck_with("forest", theirs)]);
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

fn hand_slot(engine: &GameEngine, card: &str) -> usize {
    engine.state.players[0]
        .hand
        .iter()
        .position(|&object| engine.state.objects[&object].card_id == card)
        .expect("card in hand")
}

fn advance_to_upkeep_of(engine: &mut GameEngine, player: usize) {
    let player_id = engine.state.players[player].id;
    for _ in 0..400 {
        if engine.state.active_player_id() == player_id
            && engine.state.turn_step == TurnStep::Upkeep
        {
            return;
        }
        resolve_cleanup_discards_if_any(engine);
        let priority = engine.state.priority_player_id();
        engine
            .apply_scenario_command(priority, &pass())
            .expect("advance to the next upkeep");
    }
    panic!("turn advancement stalled before {player}'s upkeep");
}

#[test]
fn q153_split_canary_simplest_said_done_returns_and_skips_untap() {
    // Said: return one instant-or-sorcery card from your graveyard to your hand.
    let mut engine = game(153_020_001, &[], &[]);
    let spell_card = inject_graveyard_card(&mut engine, 0, "divination");
    inject_card_into_hand(&mut engine, 0, "said_done");
    let slot = hand_slot(&engine, "said_done");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(spell_card), 0))
        .expect("cast Said");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell_card].zone, Zone::Hand);
    assert_eq!(
        engine.state.objects[&spell_card].card_id, "divination",
        "the returned card keeps its identity"
    );

    // Said reads only its controller's graveyard.
    let mut engine = game(153_020_004, &[], &[]);
    let opponent_spell = inject_graveyard_card(&mut engine, 1, "divination");
    inject_card_into_hand(&mut engine, 0, "said_done");
    let slot = hand_slot(&engine, "said_done");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell_face(slot, target_object(opponent_spell), 0))
            .is_err(),
        "Said cannot target a card in an opponent's graveyard"
    );

    // Done: tap up to two target creatures; they skip their controller's next untap step.
    let mut engine = game(153_020_002, &[], &[]);
    let first = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut engine, 1, "savannah_lions");
    let control = inject_creature_on_battlefield(&mut engine, 1, "hill_giant");
    inject_card_into_hand(&mut engine, 0, "said_done");
    let slot = hand_slot(&engine, "said_done");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let mut targets = target_object(first);
    targets.extend(target_object(second));
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, targets, 1))
        .expect("cast Done");
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.objects[&first].tapped);
    assert!(engine.state.objects[&second].tapped);
    assert!(!engine.state.objects[&control].tapped);
    // The skip set holds exactly the two chosen incarnations.
    let chosen_skip: Vec<_> = [first, second]
        .into_iter()
        .map(|object| {
            (
                object,
                engine
                    .state
                    .zone_change_generation
                    .get(&object)
                    .copied()
                    .unwrap_or(0),
            )
        })
        .collect();
    assert_eq!(engine.state.skip_next_untap.len(), 2);
    for entry in &chosen_skip {
        assert!(
            engine.state.skip_next_untap.contains(entry),
            "chosen creature {entry:?} is skipped"
        );
    }

    // The controller's next untap step skips only the chosen creatures. The control creature is
    // tapped first so its untap proves the skip is not mass-applied.
    engine
        .state
        .objects
        .get_mut(&control)
        .expect("control")
        .tapped = true;
    advance_to_upkeep_of(&mut engine, 1);
    assert!(engine.state.objects[&first].tapped);
    assert!(engine.state.objects[&second].tapped);
    assert!(
        !engine.state.objects[&control].tapped,
        "an unchosen creature still untaps"
    );
    assert!(engine.state.skip_next_untap.is_empty());

    // Their following untap step is no longer skipped.
    advance_to_upkeep_of(&mut engine, 0);
    advance_to_upkeep_of(&mut engine, 1);
    assert!(!engine.state.objects[&first].tapped);
    assert!(!engine.state.objects[&second].tapped);

    // "Up to two" accepts zero targets and still resolves.
    let mut engine = game(153_020_003, &[], &[]);
    inject_card_into_hand(&mut engine, 0, "said_done");
    let slot = hand_slot(&engine, "said_done");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .expect("cast Done with no targets");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].graveyard.len(), 1);
}

#[test]
fn q153_split_canary_hardest_integrity_intervention_damages_gains_and_fizzles() {
    // Integrity: hybrid {R/W} pays red for +2/+2.
    let mut engine = game(153_021_001, &[], &[]);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "integrity_intervention");
    let slot = hand_slot(&engine, "integrity_intervention");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(bears), 0))
        .expect("cast Integrity with red");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(4));
    assert_eq!(engine.effective_toughness(bears), Some(4));

    // Intervention: three damage to the opponent and three life to its controller.
    let mut engine = game(153_021_002, &[], &[]);
    inject_card_into_hand(&mut engine, 0, "integrity_intervention");
    let slot = hand_slot(&engine, "integrity_intervention");
    let life_before = engine.state.players[0].life;
    let opponent_before = engine.state.players[1].life;
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_player(1), 1))
        .expect("cast Intervention at the opponent");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].life, opponent_before - 3);
    assert_eq!(engine.state.players[0].life, life_before + 3);

    // The 2018-10-05 ruling: an illegal target stops the whole spell, so no life is gained.
    let mut engine = game(153_021_003, &[], &[]);
    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "integrity_intervention");
    let slot = hand_slot(&engine, "integrity_intervention");
    let life_before = engine.state.players[0].life;
    let opponent_before = engine.state.players[1].life;
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(victim), 1))
        .expect("cast Intervention at a creature");
    move_permanent_to_graveyard(&mut engine, 1, victim);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].life, life_before);
    assert_eq!(engine.state.players[1].life, opponent_before);
    assert_eq!(
        engine.state.players[0].graveyard.len(),
        1,
        "the fizzled split card goes to the graveyard"
    );
}

#[test]
fn q153_split_collision_colossus_apply_their_halves() {
    // Collision deals six damage to a flying creature only.
    let mut engine = game(153_022_001, &[], &["ornithopter", "grizzly_bears"]);
    let flyer = move_ready_to_battlefield(&mut engine, 1, "ornithopter");
    let grounded = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "collision_colossus");
    let slot = hand_slot(&engine, "collision_colossus");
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
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(flyer), 0))
        .expect("cast Collision");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&flyer].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&grounded].zone, Zone::Battlefield);

    // A creature without flying is not a legal Collision target.
    let mut engine = game(153_022_002, &[], &["grizzly_bears"]);
    let grounded = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "collision_colossus");
    let slot = hand_slot(&engine, "collision_colossus");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell_face(slot, target_object(grounded), 0))
            .is_err(),
        "Collision must reject a creature without flying"
    );

    // Colossus gives +4/+2 and trample until end of turn.
    let mut engine = game(153_022_003, &[], &[]);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "collision_colossus");
    let slot = hand_slot(&engine, "collision_colossus");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            g: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(bears), 1))
        .expect("cast Colossus");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(6));
    assert_eq!(engine.effective_toughness(bears), Some(4));
    assert!(engine.effective_has_keyword(bears, Keyword::Trample));
}
