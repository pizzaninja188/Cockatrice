//! Issue #557: the five Preparation cards admitted once the source check could classify Scryfall's
//! `prepare` layout. Each test casts the actual creature face, proves it enters prepared
//! (CR 723.3a/c), casts the exiled prepare-spell copy (which unprepares the source as it becomes
//! cast, CR 723.3c / 601.2i) and asserts the inset spell's printed result.

use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;

fn new_engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([vec!["forest".into(); 20], vec!["island".into(); 20]]),
    )
}

/// Casts the creature face from hand and returns (permanent, exiled prepare-spell copy).
fn enter_prepared(engine: &mut GameEngine, card_id: &str, mana: ManaGift) -> (u32, u32) {
    inject_card_into_hand(engine, 0, card_id);
    give_mana(engine, 0, mana);
    let index = hand_index_for_card(engine, 0, card_id);
    engine
        .apply_scenario_command(0, &cast_spell_face(index, vec![], 0))
        .unwrap();
    let permanent = engine.state.stack.last().unwrap().id;
    resolve_entire_stack_two_player(engine);
    assert_eq!(engine.state.objects[&permanent].zone, Zone::Battlefield);
    let copy = engine.state.prepared_permanents[&permanent]
        .active_exile_copy
        .expect("enters prepared with a castable copy in exile")
        .object_id;
    assert_eq!(engine.state.objects[&copy].zone, Zone::Exile);
    (permanent, copy)
}

fn inset_cast(
    engine: &mut GameEngine,
    copy: u32,
    targets: Vec<rv1::TargetRef>,
) -> rv1::RuledCommand {
    let batch = engine.initial_response_batch();
    let action = batch.legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|a| a.object_id == copy)
        .expect("prepared copy has a cast action");
    rv1::RuledCommand {
        cmd: Some(Cmd::CastSpell(rv1::CastSpell {
            source: Some(rv1::CastSource {
                location: Some(rv1::cast_source::Location::ExileObjectId(copy)),
                expected_zone_change_generation: Some(action.zone_change_generation),
            }),
            face_index: action.face_index,
            casting_permission_id: action.casting_permission_id,
            cast_method: action.cast_method,
            targets,
            ..Default::default()
        })),
    }
}

/// Casts the copy, asserting the source unprepares as the spell becomes cast and stays put.
fn cast_prepared_copy(
    engine: &mut GameEngine,
    permanent: u32,
    copy: u32,
    targets: Vec<rv1::TargetRef>,
    mana: ManaGift,
) {
    let command = inset_cast(engine, copy, targets);
    give_mana(engine, 0, mana);
    engine.apply_scenario_command(0, &command).unwrap();
    assert!(!engine.state.prepared_permanents.contains_key(&permanent));
    assert!(engine.state.stack.last().unwrap().is_copy);
    assert_eq!(engine.state.objects[&permanent].zone, Zone::Battlefield);
}

fn no_copy_cast_action(engine: &mut GameEngine) -> bool {
    engine.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .is_empty()
}

#[test]
fn issue_557_goblin_glasswright_craft_with_pride_creates_exactly_one_treasure() {
    let mut engine = new_engine(55_701);
    let (glasswright, copy) = enter_prepared(
        &mut engine,
        "goblin_glasswright_craft_with_pride",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(engine.effective_power(glasswright), Some(2));
    assert_eq!(engine.effective_toughness(glasswright), Some(2));
    assert!(battlefield_token_oids(&engine, 0, "treasure").is_empty());
    cast_prepared_copy(
        &mut engine,
        glasswright,
        copy,
        vec![],
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(battlefield_token_oids(&engine, 0, "treasure").len(), 1);
    assert!(battlefield_token_oids(&engine, 1, "treasure").is_empty());
    assert!(!engine.state.objects.contains_key(&copy));
    assert!(no_copy_cast_action(&mut engine), "one copy per preparation");
}

#[test]
fn issue_557_landscape_painter_vibrant_idea_draws_exactly_two_cards() {
    let mut engine = new_engine(55_702);
    let (painter, copy) = enter_prepared(
        &mut engine,
        "landscape_painter_vibrant_idea",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(engine.effective_power(painter), Some(2));
    assert_eq!(engine.effective_toughness(painter), Some(1));
    let unpaid = inset_cast(&mut engine, copy, vec![]);
    assert!(
        engine.apply_scenario_command(0, &unpaid).is_err(),
        "{{4}}{{U}} must be paid"
    );
    assert!(engine.state.prepared_permanents.contains_key(&painter));
    let hand = engine.state.players[0].hand.len();
    let library = engine.state.players[0].library.len();
    cast_prepared_copy(
        &mut engine,
        painter,
        copy,
        vec![],
        ManaGift {
            u: 1,
            c: 4,
            ..Default::default()
        },
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].hand.len(), hand + 2);
    assert_eq!(engine.state.players[0].library.len(), library - 2);
    assert!(no_copy_cast_action(&mut engine));
}

#[test]
fn issue_557_honorbound_page_forums_favor_pumps_and_grants_flying_until_cleanup() {
    let mut engine = new_engine(55_703);
    let (page, copy) = enter_prepared(
        &mut engine,
        "honorbound_page_forums_favor",
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
    );
    assert!(engine.effective_has_keyword(page, Keyword::FirstStrike));
    assert!(!engine.effective_has_keyword(page, Keyword::Flying));
    inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    let other = put_creature_on_battlefield(&mut engine, 0, "grizzly_bears");

    let player_target = inset_cast(&mut engine, copy, target_player(1));
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    assert!(
        engine.apply_scenario_command(0, &player_target).is_err(),
        "Forum's Favor targets a creature"
    );
    assert!(engine.state.prepared_permanents.contains_key(&page));

    let command = inset_cast(&mut engine, copy, target_object(page));
    engine.apply_scenario_command(0, &command).unwrap();
    assert!(!engine.state.prepared_permanents.contains_key(&page));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(page), Some(4));
    assert_eq!(engine.effective_toughness(page), Some(3));
    assert!(engine.effective_has_keyword(page, Keyword::Flying));
    assert!(engine.effective_has_keyword(page, Keyword::FirstStrike));
    assert_eq!(engine.effective_power(other), Some(2), "only the target");
    assert!(!engine.effective_has_keyword(other, Keyword::Flying));

    end_active_turn(&mut engine, 0);
    assert_eq!(engine.effective_power(page), Some(3));
    assert!(!engine.effective_has_keyword(page, Keyword::Flying));
    assert!(engine.effective_has_keyword(page, Keyword::FirstStrike));
}

#[test]
fn issue_557_cheerful_osteomancer_raise_dead_returns_only_a_creature_card() {
    let mut engine = new_engine(55_704);
    let (osteomancer, copy) = enter_prepared(
        &mut engine,
        "cheerful_osteomancer_raise_dead",
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    assert_eq!(engine.effective_power(osteomancer), Some(4));
    assert_eq!(engine.effective_toughness(osteomancer), Some(2));
    let bears = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let shock = inject_graveyard_card(&mut engine, 0, "shock");
    let opposing_bears = inject_graveyard_card(&mut engine, 1, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    for illegal in [shock, opposing_bears] {
        let command = inset_cast(&mut engine, copy, target_object(illegal));
        assert!(
            engine.apply_scenario_command(0, &command).is_err(),
            "target creature card from your graveyard rejects {illegal}"
        );
        assert!(engine.state.prepared_permanents.contains_key(&osteomancer));
    }
    let command = inset_cast(&mut engine, copy, target_object(bears));
    engine.apply_scenario_command(0, &command).unwrap();
    assert!(!engine.state.prepared_permanents.contains_key(&osteomancer));
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.players[0].hand.contains(&bears));
    assert_eq!(engine.state.objects[&bears].zone, Zone::Hand);
    assert!(engine.state.players[0].graveyard.contains(&shock));
    assert!(engine.state.players[1].graveyard.contains(&opposing_bears));
}

#[test]
fn issue_557_studious_first_year_rampant_growth_fetches_a_tapped_basic_land() {
    let mut engine = new_engine(55_705);
    let (first_year, copy) = enter_prepared(
        &mut engine,
        "studious_first-year_rampant_growth",
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    assert_eq!(engine.effective_power(first_year), Some(1));
    assert_eq!(engine.effective_toughness(first_year), Some(1));
    let forest = inject_library_card(&mut engine, 0, "forest");
    let taiga = inject_library_card(&mut engine, 0, "taiga");
    cast_prepared_copy(
        &mut engine,
        first_year,
        copy,
        vec![],
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine.apply_scenario_command(0, &pass()).unwrap();
    let batch = engine.apply_scenario_command(1, &pass()).unwrap();
    let choice = find_resolution_choice(&batch).expect("basic-land search choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert!(choice.candidate_object_ids.contains(&forest));
    assert!(!choice.candidate_object_ids.contains(&taiga));
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![forest]))
        .unwrap();
    assert_eq!(engine.state.objects[&forest].zone, Zone::Battlefield);
    assert!(engine.state.objects[&forest].tapped);
    assert!(engine.state.players[0].library.contains(&taiga));
    assert!(no_copy_cast_action(&mut engine));
}

#[test]
fn blazing_firesinger_seething_song_adds_five_red_mana() {
    let mut engine = new_engine(55_706);
    let (firesinger, copy) = enter_prepared(
        &mut engine,
        "blazing_firesinger_seething_song",
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(engine.effective_power(firesinger), Some(2));
    assert_eq!(engine.effective_toughness(firesinger), Some(3));
    cast_prepared_copy(
        &mut engine,
        firesinger,
        copy,
        vec![],
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().red, 0);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].mana_pool.unrestricted().red, 5);
    assert_eq!(engine.state.players[1].mana_pool.unrestricted().red, 0);
    assert!(no_copy_cast_action(&mut engine));
}

#[test]
fn spellbook_seeker_careful_study_draws_two_then_discards_two() {
    let mut engine = new_engine(55_707);
    let (seeker, copy) = enter_prepared(
        &mut engine,
        "spellbook_seeker_careful_study",
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    assert_eq!(engine.effective_power(seeker), Some(3));
    assert_eq!(engine.effective_toughness(seeker), Some(3));
    assert!(engine.effective_has_keyword(seeker, Keyword::Flying));
    let hand = engine.state.players[0].hand.len();
    let library = engine.state.players[0].library.len();
    cast_prepared_copy(
        &mut engine,
        seeker,
        copy,
        vec![],
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = find_resolution_choice(&batch).expect("choose two cards to discard");
    assert_eq!(engine.state.players[0].hand.len(), hand + 2, "draws first");
    let chosen: Vec<u32> = choice
        .candidate_object_ids
        .iter()
        .take(2)
        .copied()
        .collect();
    engine
        .apply_scenario_command(0, &submit_resolution_choice(chosen.clone()))
        .unwrap();
    assert_eq!(engine.state.players[0].hand.len(), hand);
    assert_eq!(engine.state.players[0].library.len(), library - 2);
    assert!(chosen
        .iter()
        .all(|id| engine.state.players[0].graveyard.contains(id)));
}

#[test]
fn pompous_battlemage_improvised_act_loots_only_after_a_discard_and_triggers_prowess() {
    for discard in [true, false] {
        let mut engine = new_engine(55_708);
        let (battlemage, copy) = enter_prepared(
            &mut engine,
            "pompous_battlemage_improvised_act",
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        assert_eq!(engine.effective_power(battlemage), Some(1));
        assert_eq!(engine.effective_toughness(battlemage), Some(1));
        let hand = engine.state.players[0].hand.len();
        let library = engine.state.players[0].library.len();
        // The shared cast helper expects the copy on top, but prowess goes above it.
        let command = inset_cast(&mut engine, copy, vec![]);
        give_mana(
            &mut engine,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        engine.apply_scenario_command(0, &command).unwrap();
        assert!(!engine.state.prepared_permanents.contains_key(&battlemage));
        // Casting the copy is casting a noncreature spell: prowess resolves first.
        pass_both_players_with_batch(&mut engine);
        assert_eq!(engine.effective_power(battlemage), Some(2));
        assert_eq!(engine.effective_toughness(battlemage), Some(2));
        let batch = pass_both_players_with_batch(&mut engine);
        let choice = find_resolution_choice(&batch).expect("may discard a card");
        let chosen: Vec<u32> = choice
            .candidate_object_ids
            .iter()
            .take(usize::from(discard))
            .copied()
            .collect();
        engine
            .apply_scenario_command(0, &submit_resolution_choice(chosen.clone()))
            .unwrap();
        assert_eq!(engine.state.players[0].hand.len(), hand);
        assert_eq!(
            engine.state.players[0].library.len(),
            library - usize::from(discard)
        );
        assert!(chosen
            .iter()
            .all(|id| engine.state.players[0].graveyard.contains(id)));
    }
}
