//! Actual-card scenarios for the queue-v205 three-family batch.
//!
//! * `q205-01-omen-enchantments`: Omen of the Dead; Omen of the Forge; Omen of the Hunt;
//!   Omen of the Sea; Omen of the Sun.
//! * `q205-02-mass-flying-damage`: Claws of Wirewood; Hurricane; Squall Line;
//!   Rockcaster Platoon.
//! * `q205-03-sacrifice-damage-target`: Blighted Gorge; Ember Hauler; Fanatical Firebrand;
//!   Pyrite Spellbomb; Scaldkin.
//!
//! Expectations are printed Oracle values or Comprehensive Rules consequences, never values
//! read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, ChoiceKind, ChooseTriggerTarget, ResolutionChoiceDecision,
    RuledCommand, SubmitResolutionChoice, TargetRef,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool_of(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn fresh_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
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

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let oids: Vec<u32> = card_ids
        .iter()
        .map(|cid| inject_library_card(e, player, cid))
        .collect();
    e.state.players[player]
        .library
        .retain(|oid| !oids.contains(oid));
    for &oid in oids.iter().rev() {
        e.state.players[player].library.push_front(oid);
    }
    oids
}

fn enter_from_hand(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    move_ready_to_battlefield(e, player, card_id)
}

// ============================================================================
// q205-01-omen-enchantments
// ============================================================================

#[test]
fn q205_canary_omen_simplest_omen_of_the_forge_deals_two_and_scries() {
    let mut e = fresh_engine(205_010_001);
    let source = enter_from_hand(&mut e, 0, "omen_of_the_forge");
    assert_eq!(e.state.pending_triggers.len(), 1, "ETB trigger staged");
    e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("choose the opponent for the entry damage");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18, "exactly two damage");
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears", "hill_giant"]);
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate sacrificed scry");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the source is sacrificed as a cost"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{R}}");
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("Scry 2 parks a choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!((choice.min, choice.max), (0, 2));
    assert_eq!(choice.candidate_object_ids, top[..2]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the first card on the bottom");
    assert_eq!(e.state.players[0].library.back(), Some(&top[0]));
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
}

#[test]
fn q205_canary_omen_hardest_omen_of_the_hunt_optional_search() {
    let mut e = fresh_engine(205_010_002);
    let source = enter_from_hand(&mut e, 0, "omen_of_the_hunt");
    let forest = inject_library_card(&mut e, 0, "forest");
    let nonbasic = inject_library_card(&mut e, 0, "grizzly_bears");
    let opponent_forest = inject_library_card(&mut e, 1, "forest");
    resolve_entire_stack_two_player(&mut e);
    let branch = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the optional search opens a resolution choice");
    assert_eq!(
        branch.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    assert_eq!(branch.deciding_player, e.state.players[0].id);
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to search");
    let search = e
        .state
        .pending_resolution
        .as_ref()
        .expect("private library search");
    assert_eq!(search.presentation.choice_kind, ChoiceKind::LibrarySearch);
    assert_eq!(search.deciding_player, e.state.players[0].id);
    assert!(search.presentation.candidates.contains(&forest));
    assert!(!search.presentation.candidates.contains(&nonbasic));
    assert!(!search.presentation.candidates.contains(&opponent_forest));
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![forest]))
        .expect("find the basic land");
    assert_eq!(e.state.objects[&forest].zone, Zone::Battlefield);
    assert!(e.state.objects[&forest].tapped, "the land enters tapped");
    assert!(e.state.players[0].battlefield.contains(&forest));
    assert!(completion.events.iter().any(
        |event| matches!(&event.ev, Some(Ev::Log(log)) if log.text == "P0 shuffles their library.")
    ));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(e.state.players[1].life, 20);
}

// ============================================================================
// q205-02-mass-flying-damage
// ============================================================================

#[test]
fn q205_canary_mass_flying_simplest_claws_of_wirewood_deals_three_to_flyers_and_players() {
    let mut e = fresh_engine(205_020_001);
    let own_flyer = inject_creature_with_stats(&mut e, 0, "storm_crow", 1, 2);
    let opp_flyer = inject_creature_with_stats(&mut e, 1, "wind_drake", 2, 2);
    let own_ground = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "claws_of_wirewood");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 3));
    let slot = hand_index_for_card(&e, 0, "claws_of_wirewood");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Claws of Wirewood");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}}{{G}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_flyer].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_flyer].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_ground].damage, 0);
    assert_eq!(e.state.objects[&opp_ground].damage, 0);
    assert_eq!(e.state.objects[&own_ground].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_ground].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 17);
    assert_eq!(e.state.players[1].life, 17);

    let mut cycle = fresh_engine(205_020_002);
    inject_card_into_hand(&mut cycle, 0, "claws_of_wirewood");
    ensure_in_hand(&mut cycle, 0, "claws_of_wirewood");
    let cycled = cycle.state.players[0].hand[hand_index_for_card(&cycle, 0, "claws_of_wirewood")];
    let drawn = seat_on_top(&mut cycle, 0, &["grizzly_bears"])[0];
    give_mana(&mut cycle, 0, mana(0, 0, 0, 0, 0, 2));
    let command = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: cycled,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: cycle
                .state
                .zone_change_generation
                .get(&cycled)
                .copied()
                .unwrap_or(0),
            ability_index: 0,
            ..Default::default()
        })),
    };
    cycle
        .apply_scenario_command(0, &command)
        .expect("activate Cycling {2}");
    assert_eq!(cycle.state.objects[&cycled].zone, Zone::Graveyard);
    assert_eq!(pool_of(&cycle, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut cycle);
    assert_eq!(cycle.state.objects[&drawn].zone, Zone::Hand);
    assert!(cycle.state.players[0].hand.contains(&drawn));
    assert_eq!(cycle.state.players[1].life, 20, "cycling has no damage");
}

#[test]
fn q205_canary_mass_flying_hardest_hurricane_x_damage_checks_flying_at_resolution() {
    let mut e = fresh_engine(205_020_003);
    let own_flyer = inject_creature_with_stats(&mut e, 0, "storm_crow", 1, 2);
    let opp_flyer = inject_creature_with_stats(&mut e, 1, "wind_drake", 2, 2);
    let own_ground = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "hurricane");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    let hurricane_slot = hand_index_for_card(&e, 0, "hurricane");
    e.apply_scenario_command(0, &cast_spell_x(hurricane_slot, vec![], 2))
        .expect("cast Hurricane with X=2");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{G}}");
    inject_card_into_hand(&mut e, 0, "aerial_maneuver");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let maneuver_slot = hand_index_for_card(&e, 0, "aerial_maneuver");
    e.apply_scenario_command(0, &cast_spell(maneuver_slot, target_object(own_ground)))
        .expect("grant flying in response");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(own_ground, Keyword::Flying));
    assert_eq!(e.state.objects[&own_ground].damage, 2);
    assert_eq!(e.state.objects[&own_ground].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&own_flyer].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_flyer].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_ground].damage, 0);
    assert_eq!(e.state.objects[&opp_ground].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].life, 18);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(
        e.state.players[0]
            .graveyard
            .iter()
            .filter(|oid| e.state.objects[oid].card_id == "hurricane")
            .count(),
        1
    );
}

// ============================================================================
// q205-03-sacrifice-damage-target
// ============================================================================

#[test]
fn q205_canary_sacrifice_damage_simplest_ember_hauler_deals_two_and_sacrifices() {
    let mut e = fresh_engine(205_030_001);
    inject_card_into_hand(&mut e, 0, "ember_hauler");
    give_mana(&mut e, 0, mana(0, 0, 0, 2, 0, 0));
    let slot = hand_index_for_card(&e, 0, "ember_hauler");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Ember Hauler");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{R}}{{R}}");
    resolve_entire_stack_two_player(&mut e);
    let source = battlefield_object_for_card(&e, 0, "ember_hauler");
    assert_eq!(e.effective_power(source), Some(2));
    assert_eq!(e.effective_toughness(source), Some(2));
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, source, 0, target_player(1)).expect("activate sacrifice ping");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the creature is sacrificed as a cost"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.players[0].life, 20);
}

#[test]
fn q205_canary_sacrifice_damage_hardest_blighted_gorge_mana_and_sacrifice() {
    let mut e = fresh_engine(205_030_002);
    inject_card_into_hand(&mut e, 0, "blighted_gorge");
    let land_slot = hand_index_for_card(&e, 0, "blighted_gorge");
    e.apply_scenario_command(0, &play_land(land_slot))
        .expect("play Blighted Gorge");
    let source = battlefield_object_for_card(&e, 0, "blighted_gorge");
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect("{T}: Add {C}");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    e.state.players[0].mana_pool = Default::default();
    e.state.objects.get_mut(&source).expect("source").tapped = false;
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    apply_ability(&mut e, 0, source, 1, target_player(1)).expect("activate sacrifice ping");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the land is sacrificed as a cost"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{4}}{{R}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.players[0].life, 20);
}

// ============================================================================
// q205-01-omen-enchantments: complete card coverage
// ============================================================================

fn underfunded_payment(payment: ManaGift) -> ManaGift {
    let mut m = payment;
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else if m.c > 0 {
        m.c -= 1;
    } else {
        panic!("underfunded payment requires a nonzero cost");
    }
    m
}

fn assert_cast_rejected(e: &mut GameEngine, card_id: &str, payment: ManaGift) {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card_id);
    let before = pool_of(e, 0);
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "{card_id}: illegal cast rejected"
    );
    assert_eq!(
        pool_of(e, 0),
        before,
        "{card_id}: rejected cast spends no mana"
    );
    assert!(e.state.stack.is_empty(), "{card_id}: stack remains empty");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Hand,
        "{card_id}: card stays in hand"
    );
}

#[test]
fn q205_omen_enchantments_cast_costs_flash_and_underfunded_rejections() {
    let cases = [
        ("omen_of_the_dead", mana(0, 0, 1, 0, 0, 0)),
        ("omen_of_the_forge", mana(0, 0, 0, 1, 0, 1)),
        ("omen_of_the_hunt", mana(0, 0, 0, 0, 1, 2)),
        ("omen_of_the_sea", mana(0, 1, 0, 0, 0, 1)),
        ("omen_of_the_sun", mana(1, 0, 0, 0, 0, 2)),
    ];
    for (index, (card_id, payment)) in cases.into_iter().enumerate() {
        // Flash: cast each Omen during the opponent's main phase.
        let mut e = fresh_engine(205_011_000 + index as u64);
        end_active_turn(&mut e, 0);
        pass_both_players(&mut e);
        pass_both_players(&mut e);
        assert_eq!(
            e.state.priority_player_id(),
            e.state.players[1].id,
            "{card_id}: opponent has priority on their turn"
        );
        e.apply_scenario_command(e.state.players[1].id, &pass())
            .expect("opponent passes priority");
        let card = inject_card_into_hand(&mut e, 0, card_id);
        give_mana(&mut e, 0, payment);
        let slot = hand_index_for_card(&e, 0, card_id);
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{card_id}: flash cast failed: {error:?}"));
        assert_eq!(
            pool_of(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{card_id}: exact printed cost"
        );
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Stack,
            "{card_id}: spell on stack"
        );
        assert_eq!(e.state.stack.len(), 1, "{card_id}: one spell on stack");

        // Underfunded casts are rejected atomically on the controller's main phase.
        let mut under = fresh_engine(205_012_000 + index as u64);
        assert_cast_rejected(&mut under, card_id, underfunded_payment(payment));
    }
}

#[test]
fn q205_omen_of_the_dead_returns_creature_card_and_fizzles_stale_target() {
    // Successful return: own creature card in graveyard moves to hand.
    let mut e = fresh_engine(205_013_001);
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let instant = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let opponent_creature = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let source = enter_from_hand(&mut e, 0, "omen_of_the_dead");
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "entry trigger waits for a target"
    );
    for illegal in [instant, opponent_creature] {
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(target_object(illegal)))
                .is_err(),
            "only a creature card in the controller's graveyard is legal"
        );
        assert_eq!(e.state.pending_triggers.len(), 1);
    }
    e.apply_scenario_command(0, &choose_trigger_target(target_object(creature)))
        .expect("target the own creature card");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&creature));
    assert_eq!(e.state.objects[&instant].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opponent_creature].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

    // Stale target: Coffin Purge exiles the selected graveyard card in response.
    let mut stale = fresh_engine(205_013_002);
    let target = inject_graveyard_card(&mut stale, 0, "grizzly_bears");
    let source = enter_from_hand(&mut stale, 0, "omen_of_the_dead");
    stale
        .apply_scenario_command(0, &choose_trigger_target(target_object(target)))
        .expect("target the graveyard creature");
    stale.apply_scenario_command(0, &pass()).expect("P0 passes");
    inject_card_into_hand(&mut stale, 1, "coffin_purge");
    give_mana(&mut stale, 1, mana(0, 0, 1, 0, 0, 0));
    let purge = hand_index_for_card(&stale, 1, "coffin_purge");
    stale
        .apply_scenario_command(1, &cast_spell(purge, target_object(target)))
        .expect("cast Coffin Purge in response");
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&target].zone, Zone::Exile);
    assert!(!stale.state.players[0].hand.contains(&target));
    assert_eq!(stale.state.objects[&source].zone, Zone::Battlefield);
}

#[test]
fn q205_omen_of_the_forge_entry_damage_targets_player_or_creature_and_fizzles_stale() {
    // Player target: damage to the opponent.
    let mut to_player = fresh_engine(205_014_001);
    let source = enter_from_hand(&mut to_player, 0, "omen_of_the_forge");
    to_player
        .apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("target opponent player");
    resolve_entire_stack_two_player(&mut to_player);
    assert_eq!(to_player.state.players[1].life, 18);
    assert_eq!(to_player.state.players[0].life, 20);
    assert_eq!(to_player.state.objects[&source].zone, Zone::Battlefield);

    // Creature target: any target includes creatures controlled by either player.
    let mut to_creature = fresh_engine(205_014_002);
    let bear = inject_creature_with_stats(&mut to_creature, 1, "grizzly_bears", 2, 3);
    enter_from_hand(&mut to_creature, 0, "omen_of_the_forge");
    to_creature
        .apply_scenario_command(0, &choose_trigger_target(target_object(bear)))
        .expect("target the 2/3 creature");
    resolve_entire_stack_two_player(&mut to_creature);
    assert_eq!(to_creature.state.objects[&bear].damage, 2);
    assert_eq!(to_creature.state.objects[&bear].zone, Zone::Battlefield);
    assert_eq!(to_creature.state.players[1].life, 20);

    // Noncreature nonplayer permanent is not an any-target target.
    let mut artifact = fresh_engine(205_014_003);
    let bonesplitter = inject_permanent_on_battlefield(&mut artifact, 1, "bonesplitter");
    enter_from_hand(&mut artifact, 0, "omen_of_the_forge");
    assert!(
        artifact
            .apply_scenario_command(0, &choose_trigger_target(target_object(bonesplitter)))
            .is_err(),
        "an artifact is not a legal any-target"
    );
    assert_eq!(artifact.state.pending_triggers.len(), 1);

    // Stale target: Unsummon returns the creature before the trigger resolves.
    let mut stale = fresh_engine(205_014_004);
    let bear = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 3);
    enter_from_hand(&mut stale, 0, "omen_of_the_forge");
    stale
        .apply_scenario_command(0, &choose_trigger_target(target_object(bear)))
        .expect("target the bear");
    stale.apply_scenario_command(0, &pass()).expect("P0 passes");
    inject_card_into_hand(&mut stale, 1, "unsummon");
    give_mana(&mut stale, 1, mana(0, 1, 0, 0, 0, 0));
    let unsummon = hand_index_for_card(&stale, 1, "unsummon");
    stale
        .apply_scenario_command(1, &cast_spell(unsummon, target_object(bear)))
        .expect("cast Unsummon in response");
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&bear].zone, Zone::Hand);
    assert_eq!(stale.state.objects[&bear].damage, 0);
    assert_eq!(stale.state.players[1].life, 20);
    assert_eq!(stale.state.players[0].life, 20);
}

#[test]
fn q205_omen_of_the_hunt_declining_search_does_not_shuffle() {
    let mut e = fresh_engine(205_015_001);
    let forest = inject_library_card(&mut e, 0, "forest");
    let nonbasic = inject_library_card(&mut e, 0, "grizzly_bears");
    let opponent_forest = inject_library_card(&mut e, 1, "forest");
    let source = enter_from_hand(&mut e, 0, "omen_of_the_hunt");
    resolve_entire_stack_two_player(&mut e);
    let branch = e
        .state
        .pending_resolution
        .as_ref()
        .expect("optional search branch");
    assert_eq!(
        branch.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    assert!(branch.presentation.candidates.is_empty());
    assert_eq!(branch.deciding_player, e.state.players[0].id);
    let library_before = e.state.players[0].library.clone();
    let completion = e
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the search");
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[0].library, library_before);
    assert_eq!(e.state.objects[&forest].zone, Zone::Library);
    assert_eq!(e.state.objects[&nonbasic].zone, Zone::Library);
    assert_eq!(e.state.objects[&opponent_forest].zone, Zone::Library);
    assert!(!completion.events.iter().any(|event| {
        matches!(&event.ev, Some(Ev::Log(log)) if log.text.contains("shuffles their library"))
    }));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].battlefield.len(), 1);
}

#[test]
fn q205_omen_of_the_sea_entry_scries_then_draws_privately() {
    let mut e = fresh_engine(205_016_001);
    let top = seat_on_top(&mut e, 0, &["grizzly_bears", "storm_crow", "hill_giant"]);
    enter_from_hand(&mut e, 0, "omen_of_the_sea");
    let batch = pass_both_players_with_batch(&mut e);
    let event_choice = find_resolution_choice(&batch).expect("Scry 2 parks before the draw");
    assert_eq!(event_choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(event_choice.deciding_player_id, e.state.players[0].id);
    assert_eq!(event_choice.candidate_object_ids, top[..2]);
    assert!(event_choice.public_reveal.is_none());
    let choice = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Scry 2 parks before the draw");
    assert_eq!(choice.presentation.choice_kind, ChoiceKind::LibraryTop);
    assert_eq!(choice.deciding_player, e.state.players[0].id);
    assert_eq!((choice.presentation.min, choice.presentation.max), (0, 2));
    assert_eq!(choice.presentation.candidates, top[..2]);
    let hand_before = e.state.players[0].hand.len();
    let opponent_hand_before = e.state.players[1].hand.clone();
    let library_before = e.state.players[0].library.clone();
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0], top[1], top[2]]))
            .is_err(),
        "only the top two cards can be scried"
    );
    assert_eq!(e.state.players[0].library, library_before);
    assert!(e.state.pending_resolution.is_some());
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put top[0] on bottom, keep top[1] on top");
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert!(
        e.state.players[0].hand.contains(&top[1]),
        "draw follows scry"
    );
    assert_eq!(e.state.players[0].library.front(), Some(&top[2]));
    assert_eq!(e.state.players[0].library.back(), Some(&top[0]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.players[1].hand, opponent_hand_before);
}

#[test]
fn q205_omen_of_the_sun_creates_two_human_soldiers_and_gains_two_life() {
    let mut e = fresh_engine(205_017_001);
    let source = enter_from_hand(&mut e, 0, "omen_of_the_sun");
    resolve_entire_stack_two_player(&mut e);
    let tokens = battlefield_token_oids(&e, 0, "human_soldier_w_1_1");
    assert_eq!(tokens.len(), 2, "exactly two Human Soldier tokens");
    for token in &tokens {
        assert_eq!(e.state.objects[token].zone, Zone::Battlefield);
        assert_eq!(e.effective_power(*token), Some(1));
        assert_eq!(e.effective_toughness(*token), Some(1));
        assert!(!e.effective_has_keyword(*token, Keyword::Flying));
        assert!(e.state.players[0].battlefield.contains(token));
    }
    assert_ne!(tokens[0], tokens[1]);
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
}

#[test]
fn q205_omen_enchantments_sacrifice_scry_two_and_reject_bad_costs_atomically() {
    let cases = [
        (
            "omen_of_the_dead",
            mana(0, 0, 1, 0, 0, 2),
            mana(0, 0, 1, 0, 0, 1),
            mana(0, 0, 0, 1, 0, 2),
        ),
        (
            "omen_of_the_forge",
            mana(0, 0, 0, 1, 0, 2),
            mana(0, 0, 0, 1, 0, 1),
            mana(0, 1, 0, 0, 0, 2),
        ),
        (
            "omen_of_the_hunt",
            mana(0, 0, 0, 0, 1, 2),
            mana(0, 0, 0, 0, 1, 1),
            mana(0, 0, 0, 1, 0, 2),
        ),
        (
            "omen_of_the_sea",
            mana(0, 1, 0, 0, 0, 2),
            mana(0, 1, 0, 0, 0, 1),
            mana(0, 0, 0, 0, 1, 2),
        ),
        (
            "omen_of_the_sun",
            mana(1, 0, 0, 0, 0, 2),
            mana(1, 0, 0, 0, 0, 1),
            mana(0, 1, 0, 0, 0, 2),
        ),
    ];
    for (index, (card_id, exact, short, wrong_color)) in cases.into_iter().enumerate() {
        let mut e = fresh_engine(205_018_000 + index as u64);
        let source = inject_permanent_on_battlefield(&mut e, 0, card_id);
        let p0 = e.state.players[0].id;
        let p1 = e.state.players[1].id;
        e.apply_scenario_command(p0, &pass()).expect("P0 passes");
        give_mana(&mut e, p1, exact);
        assert!(
            apply_ability(&mut e, p1, source, 0, vec![]).is_err(),
            "{card_id}: foreign controller cannot activate"
        );
        assert_eq!(
            pool_of(&e, 1),
            (exact.w, exact.u, exact.b, exact.r, exact.g, exact.c)
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());

        let mut clean = fresh_engine(205_019_000 + index as u64);
        let source = inject_permanent_on_battlefield(&mut clean, 0, card_id);
        let top = seat_on_top(
            &mut clean,
            0,
            &["storm_crow", "grizzly_bears", "hill_giant"],
        );
        for bad in [short, wrong_color] {
            give_mana(&mut clean, 0, bad);
            let before = pool_of(&clean, 0);
            assert!(
                apply_ability(&mut clean, 0, source, 0, vec![]).is_err(),
                "{card_id}: bad cost rejected"
            );
            assert_eq!(pool_of(&clean, 0), before, "{card_id}: no mana spent");
            assert_eq!(clean.state.objects[&source].zone, Zone::Battlefield);
            assert!(clean.state.stack.is_empty());
            clean.state.players[0].mana_pool = Default::default();
        }
        give_mana(&mut clean, 0, exact);
        apply_ability(&mut clean, 0, source, 0, vec![])
            .unwrap_or_else(|error| panic!("{card_id}: activate: {error:?}"));
        assert_eq!(clean.state.objects[&source].zone, Zone::Graveyard);
        assert_eq!(pool_of(&clean, 0), (0, 0, 0, 0, 0, 0));
        assert!(
            apply_ability(&mut clean, 0, source, 0, vec![]).is_err(),
            "{card_id}: a sacrificed source cannot be activated again"
        );
        let batch = pass_both_players_with_batch(&mut clean);
        let choice = find_resolution_choice(&batch).expect("Scry 2 parks");
        assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
        assert_eq!(choice.deciding_player_id, clean.state.players[0].id);
        assert_eq!((choice.min, choice.max), (0, 2));
        assert_eq!(choice.candidate_object_ids, top[..2]);
        clean
            .apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
            .expect("choose the bottom card");
        assert_eq!(clean.state.players[0].library.back(), Some(&top[0]));
        assert_eq!(clean.state.players[0].library.front(), Some(&top[1]));
    }
}

// ============================================================================
// q205-02-mass-flying-damage: complete card coverage
// ============================================================================

#[test]
fn q205_mass_flying_damage_cast_costs_bodies_and_underfunded_rejections() {
    let spell_cases = [
        ("claws_of_wirewood", mana(0, 0, 0, 0, 1, 3), 0u32),
        ("hurricane", mana(0, 0, 0, 0, 1, 2), 2u32),
        ("squall_line", mana(0, 0, 0, 0, 2, 2), 2u32),
    ];
    for (index, (card_id, payment, x_value)) in spell_cases.into_iter().enumerate() {
        let mut e = fresh_engine(205_021_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, card_id);
        give_mana(&mut e, 0, payment);
        let slot = hand_index_for_card(&e, 0, card_id);
        e.apply_scenario_command(0, &cast_spell_x(slot, vec![], x_value))
            .unwrap_or_else(|error| panic!("{card_id}: cast: {error:?}"));
        assert_eq!(
            pool_of(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{card_id}: exact printed cost"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Stack);
        assert_eq!(e.state.stack.len(), 1);

        let mut bad = fresh_engine(205_022_000 + index as u64);
        let card = inject_card_into_hand(&mut bad, 0, card_id);
        give_mana(&mut bad, 0, underfunded_payment(payment));
        let slot = hand_index_for_card(&bad, 0, card_id);
        let before = pool_of(&bad, 0);
        assert!(
            bad.apply_scenario_command(0, &cast_spell_x(slot, vec![], x_value))
                .is_err(),
            "{card_id}: underfunded cast rejected"
        );
        assert_eq!(pool_of(&bad, 0), before);
        assert_eq!(bad.state.objects[&card].zone, Zone::Hand);
        assert!(bad.state.stack.is_empty());
    }

    let mut rockcaster = fresh_engine(205_021_004);
    let card = inject_card_into_hand(&mut rockcaster, 0, "rockcaster_platoon");
    give_mana(&mut rockcaster, 0, mana(2, 0, 0, 0, 0, 5));
    let slot = hand_index_for_card(&rockcaster, 0, "rockcaster_platoon");
    rockcaster
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Rockcaster Platoon");
    assert_eq!(
        pool_of(&rockcaster, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{5}}{{W}}{{W}}"
    );
    resolve_entire_stack_two_player(&mut rockcaster);
    assert_eq!(rockcaster.state.objects[&card].zone, Zone::Battlefield);
    let source = battlefield_object_for_card(&rockcaster, 0, "rockcaster_platoon");
    assert_eq!(rockcaster.effective_power(source), Some(5));
    assert_eq!(rockcaster.effective_toughness(source), Some(7));

    let mut bad = fresh_engine(205_021_005);
    let card = inject_card_into_hand(&mut bad, 0, "rockcaster_platoon");
    give_mana(&mut bad, 0, mana(2, 0, 0, 0, 0, 4));
    let slot = hand_index_for_card(&bad, 0, "rockcaster_platoon");
    let before = pool_of(&bad, 0);
    assert!(bad
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    assert_eq!(pool_of(&bad, 0), before);
    assert_eq!(bad.state.objects[&card].zone, Zone::Hand);
    assert!(bad.state.stack.is_empty());
}

#[test]
fn q205_mass_flying_damage_shared_scope_applies_to_flyers_and_each_player() {
    struct Case {
        id: &'static str,
        cast_payment: ManaGift,
        x_value: u32,
        activation_payment: Option<ManaGift>,
        amount: u32,
    }
    let cases = [
        Case {
            id: "claws_of_wirewood",
            cast_payment: mana(0, 0, 0, 0, 1, 3),
            x_value: 0,
            activation_payment: None,
            amount: 3,
        },
        Case {
            id: "hurricane",
            cast_payment: mana(0, 0, 0, 0, 1, 2),
            x_value: 2,
            activation_payment: None,
            amount: 2,
        },
        Case {
            id: "squall_line",
            cast_payment: mana(0, 0, 0, 0, 2, 2),
            x_value: 2,
            activation_payment: None,
            amount: 2,
        },
        Case {
            id: "rockcaster_platoon",
            cast_payment: mana(2, 0, 0, 0, 0, 5),
            x_value: 0,
            activation_payment: Some(mana(0, 0, 0, 0, 1, 4)),
            amount: 2,
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        let mut e = fresh_engine(205_023_000 + index as u64);
        let own_flyer = inject_creature_with_stats(&mut e, 0, "storm_crow", 1, 4);
        let opp_flyer = inject_creature_with_stats(&mut e, 1, "wind_drake", 1, 1);
        let own_ground = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let opp_ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card_oid = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.cast_payment);
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell_x(slot, vec![], case.x_value))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        assert_eq!(
            pool_of(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact cast cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        let source = if let Some(activation) = case.activation_payment {
            let source = battlefield_object_for_card(&e, 0, case.id);
            give_mana(&mut e, 0, activation);
            apply_ability(&mut e, 0, source, 0, vec![])
                .unwrap_or_else(|error| panic!("{}: activate: {error:?}", case.id));
            assert_eq!(
                pool_of(&e, 0),
                (0, 0, 0, 0, 0, 0),
                "{}: exact activation cost",
                case.id
            );
            assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
            assert!(!e.state.objects[&source].tapped, "{}: no tap cost", case.id);
            resolve_entire_stack_two_player(&mut e);
            source
        } else {
            assert_eq!(e.state.objects[&card_oid].zone, Zone::Graveyard);
            card_oid
        };
        assert_eq!(
            e.state.objects[&own_flyer].damage, case.amount,
            "{}: own flyer",
            case.id
        );
        assert_eq!(
            e.state.objects[&own_flyer].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&opp_flyer].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        assert_eq!(e.state.objects[&own_ground].damage, 0, "{}", case.id);
        assert_eq!(e.state.objects[&opp_ground].damage, 0, "{}", case.id);
        assert_eq!(
            e.state.objects[&own_ground].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&opp_ground].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[0].life,
            20 - case.amount as i32,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[1].life,
            20 - case.amount as i32,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&source].zone,
            if case.activation_payment.is_some() {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        end_active_turn(&mut e, 0);
        assert_eq!(
            e.state.objects[&own_flyer].damage, 0,
            "{}: damage clears at cleanup",
            case.id
        );
        assert_eq!(e.state.objects[&own_flyer].zone, Zone::Battlefield);
    }
}

#[test]
fn q205_hurricane_and_squall_line_x_zero_varied_x_and_instant_timing() {
    for (index, (card_id, x0_payment, x3_payment)) in [
        ("hurricane", mana(0, 0, 0, 0, 1, 0), mana(0, 0, 0, 0, 1, 3)),
        (
            "squall_line",
            mana(0, 0, 0, 0, 2, 0),
            mana(0, 0, 0, 0, 2, 3),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut zero = fresh_engine(205_024_000 + (index * 2) as u64);
        let flyer = inject_creature_with_stats(&mut zero, 0, "storm_crow", 1, 4);
        let ground = inject_creature_with_stats(&mut zero, 1, "grizzly_bears", 2, 2);
        inject_card_into_hand(&mut zero, 0, card_id);
        give_mana(&mut zero, 0, x0_payment);
        let slot = hand_index_for_card(&zero, 0, card_id);
        zero.apply_scenario_command(0, &cast_spell_x(slot, vec![], 0))
            .unwrap_or_else(|error| panic!("{card_id}: X=0 cast: {error:?}"));
        assert_eq!(
            pool_of(&zero, 0),
            (0, 0, 0, 0, 0, 0),
            "{card_id}: X=0 printed cost"
        );
        resolve_entire_stack_two_player(&mut zero);
        assert_eq!(zero.state.objects[&flyer].damage, 0, "{card_id}: X=0");
        assert_eq!(zero.state.objects[&ground].damage, 0);
        assert_eq!(zero.state.objects[&flyer].zone, Zone::Battlefield);
        assert_eq!(zero.state.players[0].life, 20);
        assert_eq!(zero.state.players[1].life, 20);

        let mut three = fresh_engine(205_025_000 + (index * 2) as u64);
        let flyer = inject_creature_with_stats(&mut three, 0, "storm_crow", 1, 4);
        inject_card_into_hand(&mut three, 0, card_id);
        give_mana(&mut three, 0, x3_payment);
        let slot = hand_index_for_card(&three, 0, card_id);
        three
            .apply_scenario_command(0, &cast_spell_x(slot, vec![], 3))
            .unwrap_or_else(|error| panic!("{card_id}: X=3 cast: {error:?}"));
        assert_eq!(
            pool_of(&three, 0),
            (0, 0, 0, 0, 0, 0),
            "{card_id}: X=3 printed cost"
        );
        resolve_entire_stack_two_player(&mut three);
        assert_eq!(three.state.objects[&flyer].damage, 3);
        assert_eq!(three.state.objects[&flyer].zone, Zone::Battlefield);
        assert_eq!(three.state.players[0].life, 17);
        assert_eq!(three.state.players[1].life, 17);
    }

    // Squall Line is an instant: cast it with X=1 on the opponent's main phase.
    let mut e = fresh_engine(205_026_001);
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(e.state.priority_player_id(), e.state.players[1].id);
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    let card = inject_card_into_hand(&mut e, 0, "squall_line");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 1));
    let slot = hand_index_for_card(&e, 0, "squall_line");
    e.apply_scenario_command(0, &cast_spell_x(slot, vec![], 1))
        .expect("cast instant on opponent turn");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 19);
    assert_eq!(e.state.players[1].life, 19);
}

fn hand_activated_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

#[test]
fn q205_claws_of_wirewood_cycling_is_hand_activated_and_rejects_illegal_costs() {
    let mut e = fresh_engine(205_027_001);
    let card = inject_card_into_hand(&mut e, 0, "claws_of_wirewood");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(
        e.apply_scenario_command(0, &hand_activated_ability(&e, card, 0))
            .is_err(),
        "Cycling {{2}} rejects one mana"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 1));
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let drawn = seat_on_top(&mut e, 0, &["grizzly_bears"])[0];
    e.apply_scenario_command(0, &hand_activated_ability(&e, card, 0))
        .expect("Cycling {2} activates from hand");
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[0].hand.contains(&drawn));
    assert_eq!(e.state.players[1].life, 20);

    // The cycling ability belongs only to the card's hand zone.
    let mut grave = fresh_engine(205_027_002);
    let card = inject_card_into_hand(&mut grave, 0, "claws_of_wirewood");
    give_mana(&mut grave, 0, mana(0, 0, 0, 0, 1, 3));
    let slot = hand_index_for_card(&grave, 0, "claws_of_wirewood");
    grave
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Claws");
    resolve_entire_stack_two_player(&mut grave);
    assert_eq!(grave.state.objects[&card].zone, Zone::Graveyard);
    give_mana(&mut grave, 0, mana(0, 0, 0, 0, 0, 2));
    assert!(
        grave
            .apply_scenario_command(0, &hand_activated_ability(&grave, card, 0))
            .is_err(),
        "cycling cannot be activated from the graveyard"
    );
    assert_eq!(pool_of(&grave, 0), (0, 0, 0, 0, 0, 2));
    let field = inject_permanent_on_battlefield(&mut grave, 0, "claws_of_wirewood");
    assert!(
        grave
            .apply_scenario_command(0, &hand_activated_ability(&grave, field, 0))
            .is_err(),
        "cycling cannot be activated from the battlefield"
    );
    assert_eq!(pool_of(&grave, 0), (0, 0, 0, 0, 0, 2));
    assert!(grave.state.stack.is_empty());
}

#[test]
fn q205_rockcaster_platoon_activation_costs_and_rejections() {
    let mut e = fresh_engine(205_028_001);
    inject_card_into_hand(&mut e, 0, "rockcaster_platoon");
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 5));
    let slot = hand_index_for_card(&e, 0, "rockcaster_platoon");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Rockcaster Platoon");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    let source = battlefield_object_for_card(&e, 0, "rockcaster_platoon");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(5), Some(7))
    );

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 3));
    let before = pool_of(&e, 0);
    assert!(
        apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
        "underfunded activation rejected"
    );
    assert_eq!(pool_of(&e, 0), before);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.players[1].life, 20);
    e.state.players[0].mana_pool = Default::default();
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 4));
    let before = pool_of(&e, 0);
    assert!(
        apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
        "green is required"
    );
    assert_eq!(pool_of(&e, 0), before);
    assert_eq!(e.state.players[1].life, 20);
    e.state.players[0].mana_pool = Default::default();

    let p0 = e.state.players[0].id;
    let p1 = e.state.players[1].id;
    e.apply_scenario_command(p0, &pass()).expect("P0 passes");
    give_mana(&mut e, p1, mana(0, 0, 0, 0, 1, 4));
    let p1_before = pool_of(&e, 1);
    assert!(
        apply_ability(&mut e, p1, source, 0, vec![]).is_err(),
        "noncontroller cannot activate Rockcaster Platoon"
    );
    assert_eq!(pool_of(&e, 1), p1_before);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    e.apply_scenario_command(p1, &pass())
        .expect("P1 passes back");
    assert_eq!(e.state.priority_player_id(), p0);

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 4));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate Rockcaster Platoon");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(
        !e.state.objects[&source].tapped,
        "activation has no tap cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 18);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    // A second activation is legal (no once-per-turn limit and no tap cost).
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 4));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("second activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 16);
    assert_eq!(e.state.players[1].life, 16);
}

// ============================================================================
// q205-03-sacrifice-damage-target: complete card coverage
// ============================================================================

#[test]
fn q205_sacrifice_damage_cards_cast_costs_bodies_and_keywords() {
    struct CastCase {
        id: &'static str,
        payment: ManaGift,
        body: Option<(u32, u32)>,
        keyword: Option<Keyword>,
    }
    let cases = [
        CastCase {
            id: "ember_hauler",
            payment: mana(0, 0, 0, 2, 0, 0),
            body: Some((2, 2)),
            keyword: None,
        },
        CastCase {
            id: "fanatical_firebrand",
            payment: mana(0, 0, 0, 1, 0, 0),
            body: Some((1, 1)),
            keyword: Some(Keyword::Haste),
        },
        CastCase {
            id: "pyrite_spellbomb",
            payment: mana(0, 0, 0, 0, 0, 1),
            body: None,
            keyword: None,
        },
        CastCase {
            id: "scaldkin",
            payment: mana(0, 1, 0, 0, 0, 3),
            body: Some((2, 2)),
            keyword: Some(Keyword::Flying),
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        let mut e = fresh_engine(205_031_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.payment);
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        assert_eq!(
            pool_of(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        if let Some((power, toughness)) = case.body {
            assert_eq!(e.effective_power(card), Some(power), "{}: power", case.id);
            assert_eq!(e.effective_toughness(card), Some(toughness), "{}", case.id);
        } else {
            let characteristics = e.characteristics(card).expect("characteristics");
            assert!(characteristics.has_type("Artifact"), "{}", case.id);
            assert!(!characteristics.is_creature(), "{}", case.id);
        }
        if let Some(keyword) = case.keyword {
            assert!(
                e.effective_has_keyword(card, keyword),
                "{}: keyword",
                case.id
            );
        }
        let mut bad = fresh_engine(205_032_000 + index as u64);
        assert_cast_rejected(&mut bad, case.id, underfunded_payment(case.payment));
    }

    // Blighted Gorge is a land played from hand without spending mana.
    let mut e = fresh_engine(205_031_004);
    let card = inject_card_into_hand(&mut e, 0, "blighted_gorge");
    let slot = hand_index_for_card(&e, 0, "blighted_gorge");
    e.apply_scenario_command(0, &play_land(slot))
        .expect("play Blighted Gorge");
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert!(e.state.players[0].battlefield.contains(&card));
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q205_sacrifice_damage_cards_deal_printed_damage_to_player_or_creature_and_sacrifice() {
    struct Case {
        id: &'static str,
        ability_index: u32,
        activation: ManaGift,
        amount: u32,
    }
    let cases = [
        Case {
            id: "blighted_gorge",
            ability_index: 1,
            activation: mana(0, 0, 0, 1, 0, 4),
            amount: 2,
        },
        Case {
            id: "ember_hauler",
            ability_index: 0,
            activation: mana(0, 0, 0, 0, 0, 1),
            amount: 2,
        },
        Case {
            id: "fanatical_firebrand",
            ability_index: 0,
            activation: mana(0, 0, 0, 0, 0, 0),
            amount: 1,
        },
        Case {
            id: "pyrite_spellbomb",
            ability_index: 0,
            activation: mana(0, 0, 0, 1, 0, 0),
            amount: 2,
        },
        Case {
            id: "scaldkin",
            ability_index: 0,
            activation: mana(0, 0, 0, 1, 0, 2),
            amount: 2,
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        // Opponent player target.
        let mut to_opponent = fresh_engine(205_033_000 + (index * 4) as u64);
        let source = inject_permanent_on_battlefield(&mut to_opponent, 0, case.id);
        give_mana(&mut to_opponent, 0, case.activation);
        apply_ability(
            &mut to_opponent,
            0,
            source,
            case.ability_index,
            target_player(1),
        )
        .unwrap_or_else(|error| panic!("{}: player target: {error:?}", case.id));
        assert_eq!(
            to_opponent.state.objects[&source].zone,
            Zone::Graveyard,
            "{}: sacrifice cost",
            case.id
        );
        assert_eq!(
            pool_of(&to_opponent, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact activation cost",
            case.id
        );
        assert!(!to_opponent.state.players[0].graveyard.is_empty());
        resolve_entire_stack_two_player(&mut to_opponent);
        assert_eq!(
            to_opponent.state.players[1].life,
            20 - case.amount as i32,
            "{}: opponent life",
            case.id
        );
        assert_eq!(
            to_opponent.state.players[0].life, 20,
            "{}: controller life",
            case.id
        );
        assert!(to_opponent.state.stack.is_empty(), "{}", case.id);

        // Own player target proves "any target" includes the controller.
        let mut to_self = fresh_engine(205_033_000 + (index * 4 + 1) as u64);
        let source = inject_permanent_on_battlefield(&mut to_self, 0, case.id);
        give_mana(&mut to_self, 0, case.activation);
        apply_ability(
            &mut to_self,
            0,
            source,
            case.ability_index,
            target_player(0),
        )
        .unwrap_or_else(|error| panic!("{}: own player target: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut to_self);
        assert_eq!(
            to_self.state.players[0].life,
            20 - case.amount as i32,
            "{}: own life",
            case.id
        );
        assert_eq!(to_self.state.players[1].life, 20, "{}", case.id);

        // Creature target.
        let mut to_creature = fresh_engine(205_033_000 + (index * 4 + 2) as u64);
        let source = inject_permanent_on_battlefield(&mut to_creature, 0, case.id);
        let bear = inject_creature_with_stats(&mut to_creature, 1, "grizzly_bears", 2, 2);
        give_mana(&mut to_creature, 0, case.activation);
        apply_ability(
            &mut to_creature,
            0,
            source,
            case.ability_index,
            target_object(bear),
        )
        .unwrap_or_else(|error| panic!("{}: creature target: {error:?}", case.id));
        assert_eq!(to_creature.state.objects[&source].zone, Zone::Graveyard);
        resolve_entire_stack_two_player(&mut to_creature);
        if case.amount >= 2 {
            assert_eq!(
                to_creature.state.objects[&bear].zone,
                Zone::Graveyard,
                "{}: lethal damage",
                case.id
            );
        } else {
            assert_eq!(
                to_creature.state.objects[&bear].zone,
                Zone::Battlefield,
                "{}",
                case.id
            );
            assert_eq!(
                to_creature.state.objects[&bear].damage, case.amount,
                "{}: printed damage",
                case.id
            );
        }
        assert_eq!(
            to_creature.state.players[1].life, 20,
            "{}: creature target leaves life alone",
            case.id
        );

        // Stale target: Unsummon removes the creature in response; the source is still
        // sacrificed as a cost and the ability deals no damage to any other recipient.
        let mut stale = fresh_engine(205_033_000 + (index * 4 + 3) as u64);
        let source = inject_permanent_on_battlefield(&mut stale, 0, case.id);
        let bear = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
        give_mana(&mut stale, 0, case.activation);
        apply_ability(
            &mut stale,
            0,
            source,
            case.ability_index,
            target_object(bear),
        )
        .unwrap_or_else(|error| panic!("{}: stale setup activation: {error:?}", case.id));
        assert_eq!(stale.state.objects[&source].zone, Zone::Graveyard);
        stale.apply_scenario_command(0, &pass()).expect("P0 passes");
        inject_card_into_hand(&mut stale, 1, "unsummon");
        give_mana(&mut stale, 1, mana(0, 1, 0, 0, 0, 0));
        let unsummon = hand_index_for_card(&stale, 1, "unsummon");
        stale
            .apply_scenario_command(1, &cast_spell(unsummon, target_object(bear)))
            .expect("Unsummon the target in response");
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            stale.state.objects[&bear].zone,
            Zone::Hand,
            "{}: target left",
            case.id
        );
        assert_eq!(
            stale.state.objects[&bear].damage, 0,
            "{}: stale target takes no damage",
            case.id
        );
        assert_eq!(
            stale.state.objects[&source].zone,
            Zone::Graveyard,
            "{}: source stays sacrificed",
            case.id
        );
        assert_eq!(
            stale.state.players[0].life, 20,
            "{}: no player damage",
            case.id
        );
        assert_eq!(
            stale.state.players[1].life, 20,
            "{}: no player damage",
            case.id
        );
        assert!(stale.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q205_sacrifice_damage_cards_reject_underfunded_tapped_empty_illegal_and_foreign_activations() {
    struct Case {
        id: &'static str,
        ability_index: u32,
        activation: ManaGift,
        underfunded: Option<ManaGift>,
        wrong_color: Option<ManaGift>,
        taps_source: bool,
    }
    let cases = [
        Case {
            id: "blighted_gorge",
            ability_index: 1,
            activation: mana(0, 0, 0, 1, 0, 4),
            underfunded: Some(mana(0, 0, 0, 1, 0, 3)),
            wrong_color: Some(mana(1, 0, 0, 0, 0, 4)),
            taps_source: true,
        },
        Case {
            id: "ember_hauler",
            ability_index: 0,
            activation: mana(0, 0, 0, 0, 0, 1),
            underfunded: Some(mana(0, 0, 0, 0, 0, 0)),
            wrong_color: None,
            taps_source: false,
        },
        Case {
            id: "fanatical_firebrand",
            ability_index: 0,
            activation: mana(0, 0, 0, 0, 0, 0),
            underfunded: None,
            wrong_color: None,
            taps_source: true,
        },
        Case {
            id: "pyrite_spellbomb",
            ability_index: 0,
            activation: mana(0, 0, 0, 1, 0, 0),
            underfunded: Some(mana(0, 0, 0, 0, 0, 0)),
            wrong_color: Some(mana(1, 0, 0, 0, 0, 0)),
            taps_source: false,
        },
        Case {
            id: "scaldkin",
            ability_index: 0,
            activation: mana(0, 0, 0, 1, 0, 2),
            underfunded: Some(mana(0, 0, 0, 1, 0, 1)),
            wrong_color: Some(mana(0, 3, 0, 0, 0, 0)),
            taps_source: false,
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        // Empty target is rejected before any cost is paid.
        let mut empty = fresh_engine(205_034_000 + (index * 5) as u64);
        let source = inject_permanent_on_battlefield(&mut empty, 0, case.id);
        give_mana(&mut empty, 0, case.activation);
        let before = pool_of(&empty, 0);
        assert!(
            apply_ability(&mut empty, 0, source, case.ability_index, vec![]).is_err(),
            "{}: any target is mandatory",
            case.id
        );
        assert_eq!(pool_of(&empty, 0), before, "{}: no mana spent", case.id);
        assert_eq!(empty.state.objects[&source].zone, Zone::Battlefield);
        assert!(!empty.state.objects[&source].tapped);
        assert!(empty.state.stack.is_empty());

        // A noncreature nonplayer permanent is not an any-target.
        let artifact = inject_permanent_on_battlefield(&mut empty, 1, "bonesplitter");
        assert!(
            apply_ability(
                &mut empty,
                0,
                source,
                case.ability_index,
                target_object(artifact)
            )
            .is_err(),
            "{}: artifact is not a legal any-target",
            case.id
        );
        assert_eq!(pool_of(&empty, 0), before);
        assert_eq!(empty.state.objects[&source].zone, Zone::Battlefield);
        assert!(!empty.state.objects[&source].tapped);
        assert!(empty.state.stack.is_empty());

        // Underfunded activation is rejected atomically.
        if let Some(short) = case.underfunded {
            let mut under = fresh_engine(205_034_000 + (index * 5 + 1) as u64);
            let source = inject_permanent_on_battlefield(&mut under, 0, case.id);
            give_mana(&mut under, 0, short);
            let before = pool_of(&under, 0);
            assert!(
                apply_ability(&mut under, 0, source, case.ability_index, target_player(1)).is_err(),
                "{}: underfunded activation rejected",
                case.id
            );
            assert_eq!(pool_of(&under, 0), before);
            assert_eq!(under.state.objects[&source].zone, Zone::Battlefield);
            assert!(!under.state.objects[&source].tapped);
            assert!(under.state.players[0].graveyard.is_empty());
            assert!(under.state.stack.is_empty());
            assert_eq!(under.state.players[1].life, 20);
        }

        // A full-quantity pool in the wrong mana color is rejected atomically, isolating the
        // printed color requirement from any generic shortfall.
        if let Some(wrong) = case.wrong_color {
            let mut wrong_color = fresh_engine(205_034_000 + (index * 5 + 4) as u64);
            let source = inject_permanent_on_battlefield(&mut wrong_color, 0, case.id);
            give_mana(&mut wrong_color, 0, wrong);
            let before = pool_of(&wrong_color, 0);
            assert!(
                apply_ability(
                    &mut wrong_color,
                    0,
                    source,
                    case.ability_index,
                    target_player(1)
                )
                .is_err(),
                "{}: wrong-color full pool rejected",
                case.id
            );
            assert_eq!(pool_of(&wrong_color, 0), before);
            assert_eq!(wrong_color.state.objects[&source].zone, Zone::Battlefield);
            assert!(!wrong_color.state.objects[&source].tapped);
            assert!(wrong_color.state.players[0].graveyard.is_empty());
            assert!(wrong_color.state.stack.is_empty());
            assert_eq!(wrong_color.state.players[1].life, 20);
        }

        // Foreign controller activation is rejected atomically after passing priority.
        let mut foreign = fresh_engine(205_034_000 + (index * 5 + 2) as u64);
        let source = inject_permanent_on_battlefield(&mut foreign, 0, case.id);
        let p0 = foreign.state.players[0].id;
        let p1 = foreign.state.players[1].id;
        foreign
            .apply_scenario_command(p0, &pass())
            .expect("P0 passes");
        give_mana(&mut foreign, p1, case.activation);
        let p1_before = pool_of(&foreign, 1);
        assert!(
            apply_ability(
                &mut foreign,
                p1,
                source,
                case.ability_index,
                target_player(0)
            )
            .is_err(),
            "{}: noncontroller cannot activate",
            case.id
        );
        assert_eq!(pool_of(&foreign, 1), p1_before);
        assert_eq!(pool_of(&foreign, 0), (0, 0, 0, 0, 0, 0));
        assert_eq!(foreign.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(foreign.state.objects[&source].controller, p0);
        assert!(!foreign.state.objects[&source].tapped);
        assert!(foreign.state.stack.is_empty());

        // A {T} cost cannot be paid by an already-tapped source.
        if case.taps_source {
            let mut tapped = fresh_engine(205_034_000 + (index * 5 + 3) as u64);
            let source = inject_permanent_on_battlefield(&mut tapped, 0, case.id);
            tapped
                .state
                .objects
                .get_mut(&source)
                .expect("source")
                .tapped = true;
            give_mana(&mut tapped, 0, case.activation);
            let before = pool_of(&tapped, 0);
            assert!(
                apply_ability(&mut tapped, 0, source, case.ability_index, target_player(1))
                    .is_err(),
                "{}: tapped source cannot pay {{T}}",
                case.id
            );
            assert_eq!(pool_of(&tapped, 0), before);
            assert!(tapped.state.objects[&source].tapped);
            assert_eq!(tapped.state.objects[&source].zone, Zone::Battlefield);
            assert!(tapped.state.stack.is_empty());
            assert_eq!(tapped.state.players[1].life, 20);
        }
    }
}

#[test]
fn q205_pyrite_spellbomb_draw_ability_and_blighted_gorge_mana_ability() {
    let mut e = fresh_engine(205_035_001);
    let pyrite = inject_permanent_on_battlefield(&mut e, 0, "pyrite_spellbomb");
    let drawn = seat_on_top(&mut e, 0, &["grizzly_bears"])[0];
    assert!(
        apply_ability(&mut e, 0, pyrite, 1, vec![]).is_err(),
        "draw ability requires {{1}}"
    );
    assert_eq!(e.state.objects[&pyrite].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Library);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, pyrite, 1, vec![]).expect("activate sacrifice draw");
    assert_eq!(e.state.objects[&pyrite].zone, Zone::Graveyard);
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[0].hand.contains(&drawn));
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Blighted Gorge's first ability is a colorless mana ability with only a tap cost.
    let mut gorge = fresh_engine(205_035_002);
    let card = inject_card_into_hand(&mut gorge, 0, "blighted_gorge");
    let slot = hand_index_for_card(&gorge, 0, "blighted_gorge");
    gorge
        .apply_scenario_command(0, &play_land(slot))
        .expect("play land");
    let land = battlefield_object_for_card(&gorge, 0, "blighted_gorge");
    assert_eq!(land, card);
    gorge
        .apply_scenario_command(0, &activate_ability_for(&gorge, land, 0, vec![]))
        .expect("{{T}}: Add {{C}}");
    assert_eq!(pool_of(&gorge, 0), (0, 0, 0, 0, 0, 1));
    assert!(gorge.state.objects[&land].tapped);
    assert!(gorge.state.stack.is_empty());
    assert!(
        apply_ability(&mut gorge, 0, land, 0, vec![]).is_err(),
        "an already-tapped land cannot pay {{T}} again"
    );
    assert_eq!(pool_of(&gorge, 0), (0, 0, 0, 0, 0, 1));

    let mut foreign = fresh_engine(205_035_003);
    let land = inject_permanent_on_battlefield(&mut foreign, 0, "blighted_gorge");
    let p0 = foreign.state.players[0].id;
    let p1 = foreign.state.players[1].id;
    foreign
        .apply_scenario_command(p0, &pass())
        .expect("P0 passes");
    assert!(
        apply_ability(&mut foreign, p1, land, 0, vec![]).is_err(),
        "noncontroller cannot activate the mana ability"
    );
    assert_eq!(pool_of(&foreign, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(pool_of(&foreign, 1), (0, 0, 0, 0, 0, 0));
    assert!(!foreign.state.objects[&land].tapped);
    assert!(foreign.state.stack.is_empty());
}
