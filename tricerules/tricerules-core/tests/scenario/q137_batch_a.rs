//! Actual-card scenarios for the queue-v137 three-family batch.
//!
//! * `q137-01-etb-optional-tap`: Leonin Snarecaster, Niblis of the Mist, Somnomancer;
//! * `q137-02-dies-opponent-discard`: Elvish Doomsayer, Noxious Toad, Screeching Buzzard;
//! * `q137-03-dies-mass-pump`: Death's-Head Buzzard, Havoc Demon, Plague Dogs.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 603.6a (enters triggers), 603.5 (the controller may decline a "you may" trigger),
//! 115.1/608.2b (one target creature, rechecked on resolution), 701.26 (tap), 603.6c/700.4
//! (dies means battlefield to graveyard), 701.9 (discard), 611.2c/613.4c/514.2 (the affected
//! set and until-end-of-turn shrink), 701.21a (sacrifice) and 121.1 (draw).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChooseTriggerTarget, RuledCommand, TargetRef, TargetRefKind,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", own),
        deck_with("forest", opposing),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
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

fn cast_from_hand(e: &mut GameEngine, card_id: &str, mana: ManaGift) -> u32 {
    give_mana(e, 0, mana);
    let card = inject_card_into_hand(e, 0, card_id);
    let slot = hand_index_for_card(e, 0, card_id);
    e.apply_scenario_command(0, &cast_spell(slot, Vec::new()))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    pass_both_players(e);
    card
}

fn finish_optional_tap(
    e: &mut GameEngine,
    decision: tricerules_proto::ruled::v1::ResolutionChoiceDecision,
) {
    resolve_entire_stack_two_player(e);
    if e.state.pending_resolution.is_some() {
        answer_optional_triggered_ability_choice(e, decision);
    }
    assert!(e.state.pending_resolution.is_none());
}

// ── 01 enters-the-battlefield optional tap ───────────────────────────────

#[test]
fn q137_etb_optional_tap_leonin_snarecaster_taps_the_chosen_opponent_creature() {
    let mut e = engine(137_010_001, &[], &["grizzly_bears"]);
    let bear = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    let snarecaster = cast_from_hand(
        &mut e,
        "leonin_snarecaster",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the enters trigger is staged"
    );
    assert_eq!(
        (
            e.effective_power(snarecaster),
            e.effective_toughness(snarecaster)
        ),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    e.apply_scenario_command(0, &choose_trigger_target(bear))
        .expect("target an opponent's creature");
    finish_optional_tap(
        &mut e,
        tricerules_proto::ruled::v1::ResolutionChoiceDecision::SelectBranch,
    );
    assert!(
        e.state.objects[&bear].tapped,
        "the chosen creature is tapped"
    );
    assert!(
        !e.state.objects[&snarecaster].tapped,
        "the source itself was not the chosen target"
    );
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    let mana = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            mana.white,
            mana.blue,
            mana.black,
            mana.red,
            mana.green,
            mana.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the printed mana cost was paid"
    );
}

#[test]
fn q137_etb_optional_tap_niblis_of_the_mist_is_flying_and_taps_a_chosen_creature() {
    let mut e = engine(137_011_001, &[], &[]);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let niblis = cast_from_hand(
        &mut e,
        "niblis_of_the_mist",
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        e.effective_has_keyword(niblis, Keyword::Flying),
        "printed flying is effective"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(own))
        .expect("target your own creature");
    finish_optional_tap(
        &mut e,
        tricerules_proto::ruled::v1::ResolutionChoiceDecision::SelectBranch,
    );
    assert!(e.state.objects[&own].tapped);
    assert_eq!(
        (e.effective_power(niblis), e.effective_toughness(niblis)),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    let mana = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            mana.white,
            mana.blue,
            mana.black,
            mana.red,
            mana.green,
            mana.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}}{{W}} was paid"
    );
}

#[test]
fn q137_etb_optional_tap_somnomancer_pays_hybrid_and_taps_a_creature() {
    let mut e = engine(137_012_001, &[], &["grizzly_bears"]);
    let bear = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    let somnomancer = cast_from_hand(
        &mut e,
        "somnomancer",
        // {1}{W/U}: the blue half of the hybrid symbol is a legal payment.
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(bear))
        .expect("target an opponent's creature");
    finish_optional_tap(
        &mut e,
        tricerules_proto::ruled::v1::ResolutionChoiceDecision::SelectBranch,
    );
    assert!(e.state.objects[&bear].tapped);
    assert_eq!(
        (
            e.effective_power(somnomancer),
            e.effective_toughness(somnomancer)
        ),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    let mana = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            mana.white,
            mana.blue,
            mana.black,
            mana.red,
            mana.green,
            mana.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the hybrid {{1}}{{W/U}} was paid with the blue half"
    );
}

#[test]
fn q137_etb_optional_tap_cards_may_decline_after_choosing_a_target() {
    for (index, case) in [
        (
            "leonin_snarecaster",
            ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "niblis_of_the_mist",
            ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "somnomancer",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(137_013_000 + index as u64, &[], &[]);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_from_hand(&mut e, case.0, case.1);
        assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.0);
        e.apply_scenario_command(0, &choose_trigger_target(target))
            .expect("choose a target before declining");
        finish_optional_tap(
            &mut e,
            tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
        );
        assert!(
            !e.state.objects[&target].tapped,
            "{}: declining the may ability does not tap the target",
            case.0
        );
    }
}

#[test]
fn q137_etb_optional_tap_cards_accept_an_already_tapped_target() {
    for (index, case) in [
        (
            "leonin_snarecaster",
            ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "niblis_of_the_mist",
            ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "somnomancer",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(137_015_000 + index as u64, &[], &[]);
        let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        e.state.objects.get_mut(&target).expect("target").tapped = true;
        cast_from_hand(&mut e, case.0, case.1);
        assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.0);
        e.apply_scenario_command(0, &choose_trigger_target(target))
            .expect("an already tapped creature is a legal target");
        finish_optional_tap(
            &mut e,
            tricerules_proto::ruled::v1::ResolutionChoiceDecision::SelectBranch,
        );
        assert!(
            e.state.objects[&target].tapped,
            "{}: the already tapped target stays tapped",
            case.0
        );
    }
}

#[test]
fn q137_etb_optional_tap_cards_target_any_creature_in_a_three_player_game() {
    for (index, case) in [
        (
            "leonin_snarecaster",
            ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "niblis_of_the_mist",
            ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "somnomancer",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let decks = Some(vec![
            deck_with("plains", &[case.0]),
            deck_with("forest", &["grizzly_bears"]),
            deck_with("forest", &["grizzly_bears"]),
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            137_014_000 + index as u64,
            &[0, 1, 2],
            20,
            decks,
            true,
        )
        .expect("engine");
        advance_to_main1_from_game_start(&mut e);
        let defender_creature = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
        let bystander = move_ready_to_battlefield(&mut e, 2, "grizzly_bears");
        inject_card_into_hand(&mut e, 0, case.0);
        give_mana(&mut e, 0, case.1);
        let slot = hand_index_for_card(&e, 0, case.0);
        e.apply_scenario_command(0, &cast_spell(slot, Vec::new()))
            .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.0));
        pass_priority_round(&mut e);
        assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.0);
        e.apply_scenario_command(0, &choose_trigger_target(bystander))
            .expect("target a creature controlled by a non-defending opponent");
        while !e.state.stack.is_empty() {
            pass_priority_round(&mut e);
        }
        if e.state.pending_resolution.is_some() {
            answer_optional_triggered_ability_choice(
                &mut e,
                tricerules_proto::ruled::v1::ResolutionChoiceDecision::SelectBranch,
            );
        }
        assert!(e.state.objects[&bystander].tapped, "{}", case.0);
        assert!(!e.state.objects[&defender_creature].tapped, "{}", case.0);
    }
}

// ── 02 dies, each opponent discards a card ──────────────────────────────

fn run_dies_discard_case(seed: u64, card_id: &str, mana: ManaGift, flying: bool) {
    let mut e = engine(seed, &[], &[]);
    let opponent_card = inject_card_into_hand(&mut e, 1, "island");
    let controller_card = inject_card_into_hand(&mut e, 0, "forest");
    let source = cast_from_hand(&mut e, card_id, mana);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    if flying {
        assert!(
            e.effective_has_keyword(source, Keyword::Flying),
            "{card_id}: printed flying is effective"
        );
    }
    e.state.objects.get_mut(&source).expect("source").damage = 99;
    e.apply_scenario_command(0, &pass())
        .expect("state-based action destroys the source");
    let choice = drive_to_discard_choice(&mut e);
    assert_eq!(
        choice.choice_kind(),
        tricerules_proto::ruled::v1::ChoiceKind::HandCards,
        "{card_id}: the discard is a hidden hand choice"
    );
    assert_eq!(
        choice.deciding_player_id, 1,
        "{card_id}: the opponent chooses"
    );
    assert_eq!(
        (choice.min, choice.max),
        (1, 1),
        "{card_id}: exactly one card"
    );
    assert!(choice.candidate_object_ids.contains(&opponent_card));
    assert!(
        !choice.candidate_object_ids.contains(&controller_card),
        "{card_id}: the controller's hand is not offered"
    );
    e.apply_scenario_command(1, &submit_resolution_choice(vec![opponent_card]))
        .expect("the opponent discards");
    assert_eq!(e.state.objects[&opponent_card].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&controller_card].zone, Zone::Hand);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none());
}

fn drive_to_discard_choice(
    e: &mut GameEngine,
) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..30 {
        answer_trigger_order_in_engine_order(e);
        let player = e.state.priority_player_id();
        let batch = e
            .apply_scenario_command(player, &pass())
            .expect("pass toward the discard choice");
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
        if e.state.stack.is_empty() && e.state.pending_resolution.is_none() {
            break;
        }
    }
    panic!("resolution never parked on a discard choice");
}

#[test]
fn q137_dies_opponent_discard_elvish_doomsayer_makes_each_opponent_discard() {
    run_dies_discard_case(
        137_020_001,
        "elvish_doomsayer",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
        false,
    );
}

#[test]
fn q137_dies_opponent_discard_noxious_toad_makes_each_opponent_discard() {
    run_dies_discard_case(
        137_021_001,
        "noxious_toad",
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
        false,
    );
}

#[test]
fn q137_dies_opponent_discard_screeching_buzzard_is_flying_and_makes_each_opponent_discard() {
    run_dies_discard_case(
        137_022_001,
        "screeching_buzzard",
        ManaGift {
            b: 3,
            c: 1,
            ..Default::default()
        },
        true,
    );
}

// ── 03 dies, all creatures get -N/-N until end of turn ───────────────────

fn kill_source_with_damage(e: &mut GameEngine, source: u32) {
    e.state.objects.get_mut(&source).expect("source").damage = 99;
    e.apply_scenario_command(0, &pass())
        .expect("state-based action destroys the source");
    resolve_entire_stack_two_player(e);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(e.state.pending_triggers.len(), 0);
}

#[test]
fn q137_dies_mass_pump_deaths_head_buzzard_shrinks_every_creature_on_resolution() {
    let mut e = engine(137_030_001, &[], &[]);
    let own_two = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let own_one = inject_creature_with_stats(&mut e, 0, "savannah_lions", 1, 1);
    let their_two = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let buzzard = cast_from_hand(
        &mut e,
        "deaths-head_buzzard",
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        e.effective_has_keyword(buzzard, Keyword::Flying),
        "printed flying is effective"
    );
    assert_eq!(
        (e.effective_power(buzzard), e.effective_toughness(buzzard)),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    kill_source_with_damage(&mut e, buzzard);
    for creature in [own_two, their_two] {
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(1), Some(1)),
            "every 2/2 on the battlefield at resolution gets -1/-1"
        );
    }
    assert_eq!(
        e.state.objects[&own_one].zone,
        Zone::Graveyard,
        "a 1/1 dies from the printed -1/-1"
    );
    let late = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(2)),
        "the pinned ruling: a creature entering later in the turn is not affected"
    );
}

#[test]
fn q137_dies_mass_pump_havoc_demon_applies_the_printed_minus_five() {
    let mut e = engine(137_031_001, &[], &[]);
    let own_five = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
    let their_six = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    let demon = cast_from_hand(
        &mut e,
        "havoc_demon",
        ManaGift {
            b: 2,
            c: 5,
            ..Default::default()
        },
    );
    assert!(
        e.effective_has_keyword(demon, Keyword::Flying),
        "printed flying is effective"
    );
    assert_eq!(
        (e.effective_power(demon), e.effective_toughness(demon)),
        (Some(5), Some(5)),
        "printed 5/5 body"
    );
    kill_source_with_damage(&mut e, demon);
    assert_eq!(
        e.state.objects[&own_five].zone,
        Zone::Graveyard,
        "a 5/5 dies from the printed -5/-5"
    );
    assert_eq!(
        (
            e.effective_power(their_six),
            e.effective_toughness(their_six)
        ),
        (Some(1), Some(1)),
        "a 6/6 survives the printed -5/-5 at 1/1"
    );
}

#[test]
fn q137_dies_mass_pump_plague_dogs_shrinks_every_creature_and_can_be_sacrificed_to_draw() {
    let mut e = engine(137_032_001, &[], &[]);
    let own_two = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let their_two = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let dogs = cast_from_hand(
        &mut e,
        "plague_dogs",
        ManaGift {
            b: 1,
            c: 4,
            ..Default::default()
        },
    );
    assert_eq!(
        (e.effective_power(dogs), e.effective_toughness(dogs)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );

    // The dies trigger shrinks every creature, including both 2/2s.
    let trigger_dogs = inject_creature_on_battlefield(&mut e, 0, "plague_dogs");
    kill_source_with_damage(&mut e, trigger_dogs);
    for creature in [own_two, their_two] {
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(1), Some(1)),
            "the printed -1/-1 applies to every creature"
        );
    }

    // The independent activated ability pays {2} and sacrifices this exact source to draw one.
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, dogs, 0, Vec::new()))
        .expect("activate the sacrifice draw");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&dogs].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    let mana = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            mana.white,
            mana.blue,
            mana.black,
            mana.red,
            mana.green,
            mana.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}} was spent"
    );
}

#[test]
fn q137_dies_opponent_discard_does_not_trigger_when_the_source_is_exiled() {
    for (index, (card_id, mana)) in [
        (
            "elvish_doomsayer",
            ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "noxious_toad",
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "screeching_buzzard",
            ManaGift {
                b: 3,
                c: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(137_023_000 + index as u64, &[], &[]);
        let opponent_card = inject_card_into_hand(&mut e, 1, "island");
        let source = cast_from_hand(&mut e, card_id, mana);
        inject_card_into_hand(&mut e, 0, "swords_to_plowshares");
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 1,
                ..Default::default()
            },
        );
        let swords = hand_index_for_card(&e, 0, "swords_to_plowshares");
        e.apply_scenario_command(0, &cast_spell(swords, target_object(source)))
            .expect("exile the source");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&source].zone, Zone::Exile, "{card_id}");
        assert!(
            e.state.pending_resolution.is_none() && e.state.stack.is_empty(),
            "{card_id}: exiling is not dying, so the discard trigger never fires"
        );
        assert_eq!(
            e.state.objects[&opponent_card].zone,
            Zone::Hand,
            "{card_id}"
        );
    }
}
