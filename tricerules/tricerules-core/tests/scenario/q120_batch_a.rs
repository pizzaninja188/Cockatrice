//! Actual-card scenarios for the queue-v120 three-family batch.
//!
//! * `q120-01-trample-riders`: Excavation Mole, Grizzly Ghoul, Mounted Dreadknight,
//!   Munitions Enthusiast, Siege Rhino, Siegebreaker Giant;
//! * `q120-02-flying-riders`: Advanced Hoverguard, Bloodied Ghost, Foundry Screecher,
//!   Helionaut, Oneirophage, Windborn Muse;
//! * `q120-03-etb-discard`: Fugitive Listener, Mardu Skullhunter, Rank Rat, Ravenous Rats.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 702.9a-b (flying), 702.19 (trample), 603.6a (entry triggers), 603.6c/700.4 (dies triggers),
//! 614.1c/614.12/122.1/122.6 (entry counters), 614.1d/614.12 (enters tapped), 603.4/508.1 (raid),
//! 115.1/701.9 (discard), 119.3/119.4 (life loss and gain, including paid life), 508.1d/h/508.5a (attack tax),
//! 605.1a/605.3b/106.1a (mana abilities), 611.2a/514.2 (until-end-of-turn grants) and
//! 701.17a-b (mill).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_core::{TurnStep, Zone};

fn main1_engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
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

fn three_player_engine(seed: u64, own: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", &[]),
        deck_with("forest", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn choose_target(target: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(target),
        })),
    }
}

fn choose_player_target(pid: i32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_player(pid),
        })),
    }
}

/// Pass priority rounds until the engine parks a private resolution choice; return the batch
/// that published it.
fn resolve_to_first_choice(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = e.initial_response_batch();
    for _ in 0..24 {
        if e.state.pending_resolution.is_some() {
            return last;
        }
        let actor = e.state.priority_player_id();
        last = e
            .apply_scenario_command(actor, &pass())
            .expect("pass toward the private resolution choice");
    }
    panic!("no private resolution choice was published");
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect::<Vec<_>>();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn kill_with_murder(e: &mut GameEngine, target: u32) {
    inject_card_into_hand(e, 0, "murder");
    give_mana(
        e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("destroy a creature with Murder");
    resolve_entire_stack_two_player(e);
}

fn to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes beginning of combat");
    e.apply_scenario_command(1, &pass())
        .expect("opponent passes beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn advance_after_end_turn_to_main1(e: &mut GameEngine, player: i32) {
    assert_eq!(e.state.turn_step, TurnStep::Upkeep, "next turn upkeep");
    assert_eq!(e.state.active_player_id(), player);
    pass_priority_round(e); // upkeep -> draw
    pass_priority_round(e); // draw -> main1
    assert_eq!(e.state.turn_step, TurnStep::Main1);
}

fn to_raid_main2(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    let attacker = battlefield_object_for_card(e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare an attacker for raid");
    for _ in 0..20 {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass through combat");
        if e.state.turn_step == TurnStep::Main2 {
            return;
        }
    }
    panic!("combat did not reach main2");
}

// ============================================================================
// Family 01: trample riders
// ============================================================================

#[test]
fn q120_trample_canary_simplest_excavation_mole_mills_three() {
    let mut e = main1_engine(120_010_001, &["excavation_mole"], &[]);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "hill_giant", "forest", "island"]);
    let mole = move_ready_to_battlefield(&mut e, 0, "excavation_mole");
    resolve_entire_stack_two_player(&mut e);
    for milled in &top[..3] {
        assert_eq!(
            e.state.objects[milled].zone,
            Zone::Graveyard,
            "the entry trigger mills the top three cards"
        );
    }
    assert_eq!(e.state.objects[&top[3]].zone, Zone::Library);
    assert_eq!(
        e.state.players[0].library.front().copied(),
        Some(top[3]),
        "the fourth card is now on top"
    );
    assert_eq!(
        (e.effective_power(mole), e.effective_toughness(mole)),
        (Some(3), Some(3))
    );
}

#[test]
fn q120_trample_canary_hardest_siegebreaker_giant_restricts_a_blocker() {
    let mut e = main1_engine(120_010_002, &["siegebreaker_giant"], &[]);
    let giant = move_ready_to_battlefield(&mut e, 0, "siegebreaker_giant");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert_eq!(
        (e.effective_power(giant), e.effective_toughness(giant)),
        (Some(6), Some(3))
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, giant, 0, target_object(victim))
        .expect("activate the printed block restriction");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}}{{R}} activation cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 1, victim),
        vec!["Can't block"],
        "the chosen creature cannot block this turn"
    );
    end_active_turn(&mut e, 0);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, victim).is_empty(),
        "the restriction expires with the turn"
    );
}

#[test]
fn q120_trample_siegebreaker_giant_does_not_remove_an_already_declared_block() {
    let mut e = main1_engine(120_010_003, &["siegebreaker_giant"], &[]);
    let giant = move_ready_to_battlefield(&mut e, 0, "siegebreaker_giant");
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "savannah_lions");
    to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes declare attackers");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the blocker");
    assert!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker].contains(&blocker),
        "the block is recorded before the activation"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, giant, 0, target_object(blocker))
        .expect("activate the block restriction after the block was declared");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker].contains(&blocker),
        "CR 506.4/509.1g-h: an already-declared block is not removed"
    );
}

#[test]
fn q120_trample_siege_rhino_drains_each_opponent_and_gains_three() {
    let mut e = three_player_engine(120_011_001, &["siege_rhino"]);
    move_ready_to_battlefield(&mut e, 0, "siege_rhino");
    for _ in 0..8 {
        if e.state.stack.is_empty() {
            break;
        }
        pass_priority_round(&mut e);
    }
    assert_eq!(e.state.players[1].life, 17, "opponent one loses exactly 3");
    assert_eq!(e.state.players[2].life, 17, "opponent two loses exactly 3");
    assert_eq!(
        e.state.players[0].life, 23,
        "the controller gains exactly 3"
    );
}

#[test]
fn q120_trample_munitions_enthusiast_deals_one_on_death_to_a_creature() {
    let mut e = main1_engine(120_012_001, &["munitions_enthusiast"], &[]);
    let enthusiast = move_ready_to_battlefield(&mut e, 0, "munitions_enthusiast");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    kill_with_murder(&mut e, enthusiast);
    assert_eq!(e.state.objects[&enthusiast].zone, Zone::Graveyard);
    e.apply_scenario_command(0, &choose_target(victim))
        .expect("choose the opposing creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].damage, 1, "exactly one damage");
}

#[test]
fn q120_trample_munitions_enthusiast_ignores_a_target_that_left() {
    let mut e = main1_engine(120_012_002, &["munitions_enthusiast"], &[]);
    let enthusiast = move_ready_to_battlefield(&mut e, 0, "munitions_enthusiast");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    kill_with_murder(&mut e, enthusiast);
    e.apply_scenario_command(0, &choose_target(victim))
        .expect("choose the opposing creature");
    kill_with_murder(&mut e, victim);
    assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].damage, 0,
        "CR 608.2b: the departed target is not damaged"
    );
}

#[test]
fn q120_trample_grizzly_ghoul_counts_this_turns_deaths() {
    let mut e = main1_engine(120_013_001, &["grizzly_ghoul"], &[]);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
    kill_with_murder(&mut e, first);
    kill_with_murder(&mut e, second);
    assert_eq!(e.state.turn_history.current.creatures_died, 2);
    let ghoul = move_ready_to_battlefield(&mut e, 0, "grizzly_ghoul");
    assert_eq!(
        e.state.objects[&ghoul].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "one counter for each creature that died this turn"
    );
    assert_eq!(
        (e.effective_power(ghoul), e.effective_toughness(ghoul)),
        (Some(6), Some(5)),
        "4/3 plus two +1/+1 counters"
    );

    let mut quiet = main1_engine(120_013_002, &["grizzly_ghoul"], &[]);
    let plain = move_ready_to_battlefield(&mut quiet, 0, "grizzly_ghoul");
    assert_eq!(
        quiet.state.objects[&plain].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "no death this turn means no counter"
    );
    assert_eq!(
        (
            quiet.effective_power(plain),
            quiet.effective_toughness(plain)
        ),
        (Some(4), Some(3))
    );
}

#[test]
fn q120_trample_mounted_dreadknight_gets_a_counter_after_opponent_life_loss() {
    let mut e = main1_engine(120_014_001, &["mounted_dreadknight"], &[]);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let bolt = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(bolt, target_player(1)))
        .expect("damage the opponent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
    let knight = move_ready_to_battlefield(&mut e, 0, "mounted_dreadknight");
    assert_eq!(
        e.state.objects[&knight].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "an opponent lost life this turn"
    );
    assert_eq!(
        (e.effective_power(knight), e.effective_toughness(knight)),
        (Some(6), Some(5))
    );

    let mut mixed = main1_engine(120_014_003, &["mounted_dreadknight"], &[]);
    inject_card_into_hand(&mut mixed, 0, "heroes_reunion");
    give_mana(
        &mut mixed,
        0,
        ManaGift {
            w: 1,
            g: 1,
            ..Default::default()
        },
    );
    let reunion = hand_index_for_card(&mixed, 0, "heroes_reunion");
    mixed
        .apply_scenario_command(0, &cast_spell(reunion, target_player(1)))
        .expect("the opponent gains life");
    resolve_entire_stack_two_player(&mut mixed);
    assert_eq!(mixed.state.players[1].life, 27);
    inject_card_into_hand(&mut mixed, 0, "lightning_bolt");
    give_mana(
        &mut mixed,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let bolt = hand_index_for_card(&mixed, 0, "lightning_bolt");
    mixed
        .apply_scenario_command(0, &cast_spell(bolt, target_player(1)))
        .expect("the opponent still loses life after gaining");
    resolve_entire_stack_two_player(&mut mixed);
    assert_eq!(mixed.state.players[1].life, 24);
    let after_gain = move_ready_to_battlefield(&mut mixed, 0, "mounted_dreadknight");
    assert_eq!(
        mixed.state.objects[&after_gain].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the pinned ruling: a net life gain with an intervening loss still qualifies"
    );

    let mut quiet = main1_engine(120_014_002, &["mounted_dreadknight"], &[]);
    let plain = move_ready_to_battlefield(&mut quiet, 0, "mounted_dreadknight");
    assert_eq!(
        quiet.state.objects[&plain].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "no opponent life loss this turn means no counter"
    );
    assert_eq!(
        (
            quiet.effective_power(plain),
            quiet.effective_toughness(plain)
        ),
        (Some(5), Some(4))
    );
}

// ============================================================================
// Family 02: flying riders
// ============================================================================

#[test]
fn q120_flying_canary_simplest_advanced_hoverguard_grants_shroud() {
    let mut e = main1_engine(120_020_001, &["advanced_hoverguard"], &[]);
    let source = inject_creature_on_battlefield(&mut e, 0, "advanced_hoverguard");
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(e.effective_has_keyword(source, tricerules_cards::Keyword::Flying));
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate the shroud grant");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{U}} activation cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(source, tricerules_cards::Keyword::Shroud),
        "the source gains shroud"
    );
    assert!(
        !e.effective_has_keyword(other, tricerules_cards::Keyword::Shroud),
        "another creature is unaffected"
    );
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(source, tricerules_cards::Keyword::Shroud),
        "the grant ends at cleanup"
    );
}

#[test]
fn q120_flying_canary_hardest_windborn_muse_taxes_each_attacker() {
    let mut e = main1_engine(120_020_002, &["windborn_muse"], &[]);
    inject_permanent_on_battlefield(&mut e, 1, "windborn_muse");
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
    to_declare_attackers(&mut e);
    let batch = e
        .apply_scenario_command(0, &declare_attackers(vec![first, second]))
        .expect("both creatures may be chosen before the combined tax is paid");
    let pending = batch.legal_by_player[&0]
        .pending_attack_declaration
        .as_ref()
        .expect("the attack tax is due");
    assert_eq!(
        pending.generic_mana_cost, 4,
        "{{2}} for each of two attackers"
    );
    assert!(e.state.objects[&first].tapped);
    assert!(e.state.objects[&second].tapped);
    assert!(
        !e.state.combat.as_ref().expect("combat").attackers_declared,
        "the attack is not declared until the tax is paid"
    );
    let pending = e
        .state
        .pending_attack_declaration
        .as_ref()
        .expect("pending tax")
        .clone();
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CommitAttackDeclaration(
                tricerules_proto::ruled::v1::CommitAttackDeclaration {
                    transaction_id: pending.transaction_id,
                    expected_revision: pending.revision,
                    payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
                        expected_state_revision: e.state.command_index,
                        mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                            c: 4,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )),
        },
    )
    .expect("pay the locked four-mana attack tax");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "the four mana was consumed");
    assert!(e.state.pending_attack_declaration.is_none());
    assert!(e.state.combat.as_ref().expect("combat").attackers_declared);
}

#[test]
fn q120_flying_bloodied_ghost_enters_with_a_minus_counter() {
    let mut e = main1_engine(120_021_001, &["bloodied_ghost"], &[]);
    let ghost = move_ready_to_battlefield(&mut e, 0, "bloodied_ghost");
    assert!(e.effective_has_keyword(ghost, tricerules_cards::Keyword::Flying));
    assert_eq!(
        e.state.objects[&ghost].counter_count(CounterKind::MinusOneMinusOne),
        1,
        "the entry replacement adds exactly one -1/-1 counter"
    );
    assert_eq!(
        (e.effective_power(ghost), e.effective_toughness(ghost)),
        (Some(2), Some(2)),
        "3/3 with one -1/-1 counter"
    );
}

#[test]
fn q120_flying_foundry_screecher_pumps_while_controlling_an_artifact() {
    let mut e = main1_engine(120_022_001, &["foundry_screecher"], &[]);
    let screecher = move_ready_to_battlefield(&mut e, 0, "foundry_screecher");
    assert!(e.effective_has_keyword(screecher, tricerules_cards::Keyword::Flying));
    assert_eq!(
        (
            e.effective_power(screecher),
            e.effective_toughness(screecher)
        ),
        (Some(2), Some(1)),
        "no artifact yet"
    );
    let _opponent_artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    assert_eq!(
        (
            e.effective_power(screecher),
            e.effective_toughness(screecher)
        ),
        (Some(2), Some(1)),
        "an opponent's artifact does not satisfy the controller condition"
    );
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
    assert_eq!(
        (
            e.effective_power(screecher),
            e.effective_toughness(screecher)
        ),
        (Some(3), Some(1)),
        "a controlled artifact turns on the printed +1/+0"
    );
    inject_card_into_hand(&mut e, 0, "shatter");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let shatter = hand_index_for_card(&e, 0, "shatter");
    e.apply_scenario_command(0, &cast_spell(shatter, target_object(artifact)))
        .expect("destroy the artifact");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(
        (
            e.effective_power(screecher),
            e.effective_toughness(screecher)
        ),
        (Some(2), Some(1)),
        "the live condition turns off when the artifact leaves"
    );
}

#[test]
fn q120_flying_oneirophage_counts_the_controllers_draws() {
    let mut e = main1_engine(120_023_001, &["oneirophage"], &[]);
    let phage = inject_creature_on_battlefield(&mut e, 0, "oneirophage");
    assert!(e.effective_has_keyword(phage, tricerules_cards::Keyword::Flying));
    inject_card_into_hand(&mut e, 0, "divination");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let divination = hand_index_for_card(&e, 0, "divination");
    e.apply_scenario_command(0, &cast_spell(divination, vec![]))
        .expect("draw two cards");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&phage].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "one counter for each card drawn"
    );

    let mut other = main1_engine(120_023_002, &["oneirophage"], &[]);
    let untouched = inject_creature_on_battlefield(&mut other, 0, "oneirophage");
    end_active_turn(&mut other, 0);
    advance_after_end_turn_to_main1(&mut other, 1);
    inject_card_into_hand(&mut other, 1, "divination");
    give_mana(
        &mut other,
        1,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&other, 1, "divination");
    other
        .apply_scenario_command(1, &cast_spell(slot, vec![]))
        .expect("the opponent draws two cards");
    resolve_entire_stack_two_player(&mut other);
    assert_eq!(
        other.state.objects[&untouched].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "an opponent's draw does not trigger the controller's ability"
    );
}

#[test]
fn q120_flying_helionaut_taps_for_one_mana_of_any_color() {
    for option in 0u32..5 {
        let mut e = main1_engine(120_024_100 + u64::from(option), &["helionaut"], &[]);
        let source = inject_permanent_on_battlefield(&mut e, 0, "helionaut");
        assert!(e.effective_has_keyword(source, tricerules_cards::Keyword::Flying));
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 1,
                ..Default::default()
            },
        );
        let mut command = activate_ability_for(&e, source, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
            unreachable!("activate_ability_for builds an ActivateAbility command")
        };
        ability.mana_option_index = option;
        e.apply_scenario_command(0, &command)
            .expect("activate the any-color mana ability");
        let mut expected = [0u32; 6];
        expected[option as usize] = 1;
        assert_eq!(
            pool(&e),
            (
                expected[0],
                expected[1],
                expected[2],
                expected[3],
                expected[4],
                expected[5]
            ),
            "option {option} produces exactly one mana of its color"
        );
        assert!(e.state.objects[&source].tapped, "the tap cost was paid");
        assert!(
            e.state.stack.is_empty(),
            "mana abilities do not use the stack"
        );
    }

    let mut sick = main1_engine(120_024_200, &["helionaut"], &[]);
    inject_card_into_hand(&mut sick, 0, "helionaut");
    give_mana(
        &mut sick,
        0,
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&sick, 0, "helionaut");
    sick.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Helionaut");
    resolve_entire_stack_two_player(&mut sick);
    let summoning_sick = battlefield_object_for_card(&sick, 0, "helionaut");
    give_mana(
        &mut sick,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        apply_ability(&mut sick, 0, summoning_sick, 0, vec![]).is_err(),
        "a summoning-sick creature cannot pay the tap cost"
    );

    let mut foreign = main1_engine(120_024_300, &["helionaut"], &[]);
    let controlled = inject_permanent_on_battlefield(&mut foreign, 0, "helionaut");
    give_mana(
        &mut foreign,
        1,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    foreign
        .apply_scenario_command(0, &pass())
        .expect("controller passes");
    assert!(
        apply_ability(&mut foreign, 1, controlled, 0, vec![]).is_err(),
        "only the controller may activate the mana ability"
    );
}

#[test]
fn q120_flying_bloodied_ghost_is_castable_with_either_hybrid_half() {
    for (index, payment) in [
        ManaGift {
            w: 1,
            b: 1,
            c: 1,
            ..Default::default()
        },
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = main1_engine(120_021_100 + index as u64, &["bloodied_ghost"], &[]);
        inject_card_into_hand(&mut e, 0, "bloodied_ghost");
        give_mana(&mut e, 0, payment);
        let slot = hand_index_for_card(&e, 0, "bloodied_ghost");
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("hybrid payment {index}: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        let ghost = battlefield_object_for_card(&e, 0, "bloodied_ghost");
        assert_eq!(
            e.state.objects[&ghost].counter_count(CounterKind::MinusOneMinusOne),
            1,
            "hybrid payment {index} enters with the printed -1/-1 counter"
        );
    }

    let mut wrong = main1_engine(120_021_200, &["bloodied_ghost"], &[]);
    inject_card_into_hand(&mut wrong, 0, "bloodied_ghost");
    give_mana(
        &mut wrong,
        0,
        ManaGift {
            g: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&wrong, 0, "bloodied_ghost");
    assert!(
        wrong
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "green mana cannot pay a white/black hybrid symbol"
    );
}

// ============================================================================
// Family 03: entry discard
// ============================================================================

#[test]
fn q120_discard_canary_simplest_fugitive_listener_makes_each_opponent_discard() {
    let mut e = three_player_engine(120_030_001, &["fugitive_listener"]);
    let first_card = inject_card_into_hand(&mut e, 1, "forest");
    let second_card = inject_card_into_hand(&mut e, 2, "island");
    let first_hand = e.state.players[1].hand.len();
    let second_hand = e.state.players[2].hand.len();
    move_ready_to_battlefield(&mut e, 0, "fugitive_listener");
    let controller_hand = e.state.players[0].hand.len();
    let batch = resolve_to_first_choice(&mut e);
    let first = find_resolution_choice(&batch).expect("first opponent's discard choice");
    assert_eq!(first.deciding_player_id, 1);
    assert!(first.candidate_object_ids.contains(&first_card));
    assert!(!first.candidate_object_ids.contains(&second_card));
    assert!(
        first
            .candidate_object_ids
            .iter()
            .all(|oid| e.state.objects[oid].zone == Zone::Hand
                && e.state.objects[oid].controller == 1),
        "the first chooser sees only their own hand"
    );
    let next = e
        .apply_scenario_command(1, &submit_resolution_choice(vec![first_card]))
        .expect("first opponent discards");
    let second = find_resolution_choice(&next).expect("second opponent's discard choice");
    assert_eq!(second.deciding_player_id, 2);
    assert!(second.candidate_object_ids.contains(&second_card));
    assert!(!second.candidate_object_ids.contains(&first_card));
    assert!(
        second
            .candidate_object_ids
            .iter()
            .all(|oid| e.state.objects[oid].zone == Zone::Hand
                && e.state.objects[oid].controller == 2),
        "the second chooser sees only their own hand"
    );
    e.apply_scenario_command(2, &submit_resolution_choice(vec![second_card]))
        .expect("second opponent discards");
    assert_eq!(e.state.objects[&first_card].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second_card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), first_hand - 1);
    assert_eq!(e.state.players[2].hand.len(), second_hand - 1);
    assert_eq!(
        e.state.players[0].hand.len(),
        controller_hand,
        "the controller does not discard"
    );
}

#[test]
fn q120_discard_rank_rat_makes_each_opponent_discard() {
    let mut e = main1_engine(120_031_001, &["rank_rat"], &[]);
    let card = inject_card_into_hand(&mut e, 1, "island");
    let hand_before = e.state.players[1].hand.len();
    move_ready_to_battlefield(&mut e, 0, "rank_rat");
    let batch = resolve_to_first_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("opponent discard choice");
    assert_eq!(choice.deciding_player_id, 1);
    assert!(choice.candidate_object_ids.contains(&card));
    e.apply_scenario_command(1, &submit_resolution_choice(vec![card]))
        .expect("the opponent discards");
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), hand_before - 1);
}

#[test]
fn q120_discard_ravenous_rats_targets_one_opponent() {
    let mut e = main1_engine(120_032_001, &["ravenous_rats"], &[]);
    let card = inject_card_into_hand(&mut e, 1, "island");
    let hand_before = e.state.players[1].hand.len();
    move_ready_to_battlefield(&mut e, 0, "ravenous_rats");
    assert!(
        e.apply_scenario_command(0, &choose_player_target(0))
            .is_err(),
        "the controller is not an opponent target"
    );
    e.apply_scenario_command(0, &choose_player_target(1))
        .expect("choose the opposing player");
    let batch = resolve_to_first_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("opponent discard choice");
    assert_eq!(choice.deciding_player_id, 1);
    assert!(choice.candidate_object_ids.contains(&card));
    e.apply_scenario_command(1, &submit_resolution_choice(vec![card]))
        .expect("the opponent discards");
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), hand_before - 1);
}

#[test]
fn q120_discard_mardu_skullhunter_enters_tapped_and_requires_raid() {
    let mut e = main1_engine(120_033_001, &["mardu_skullhunter"], &[]);
    inject_card_into_hand(&mut e, 0, "mardu_skullhunter");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    let opponent_hand = e.state.players[1].hand.len();
    let slot = hand_index_for_card(&e, 0, "mardu_skullhunter");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mardu Skullhunter");
    pass_both_players(&mut e);
    let skullhunter = battlefield_object_for_card(&e, 0, "mardu_skullhunter");
    assert!(e.state.objects[&skullhunter].tapped, "it enters tapped");
    assert!(
        e.state.pending_triggers.is_empty(),
        "without an attack this turn, raid does not trigger"
    );
    assert!(e.state.stack.is_empty(), "no raid trigger is on the stack");
    assert_eq!(
        e.state.players[1].hand.len(),
        opponent_hand,
        "the opponent never discards without an attack"
    );

    let mut raid = main1_engine(120_033_002, &["mardu_skullhunter"], &[]);
    inject_creature_on_battlefield(&mut raid, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut raid, 1, "island");
    let hand_before = raid.state.players[1].hand.len();
    to_raid_main2(&mut raid);
    move_ready_to_battlefield(&mut raid, 0, "mardu_skullhunter");
    raid.apply_scenario_command(0, &choose_player_target(1))
        .expect("choose the opposing player");
    let batch = resolve_to_first_choice(&mut raid);
    let choice = find_resolution_choice(&batch).expect("raid discard choice");
    assert_eq!(choice.deciding_player_id, 1);
    assert!(choice.candidate_object_ids.contains(&card));
    raid.apply_scenario_command(1, &submit_resolution_choice(vec![card]))
        .expect("the opponent discards");
    assert_eq!(raid.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(raid.state.players[1].hand.len(), hand_before - 1);
}

#[test]
fn q120_discard_canary_hardest_mardu_skullhunter_raids_and_discards() {
    let mut e = main1_engine(120_030_002, &["mardu_skullhunter"], &[]);
    inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 1, "island");
    let hand_before = e.state.players[1].hand.len();
    to_raid_main2(&mut e);
    move_ready_to_battlefield(&mut e, 0, "mardu_skullhunter");
    e.apply_scenario_command(0, &choose_player_target(1))
        .expect("choose the opposing player");
    let batch = resolve_to_first_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("raid discard choice");
    assert_eq!(choice.deciding_player_id, 1);
    assert!(choice.candidate_object_ids.contains(&card));
    e.apply_scenario_command(1, &submit_resolution_choice(vec![card]))
        .expect("the opponent discards");
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), hand_before - 1);
}

#[test]
fn q120_discard_ravenous_rats_affects_only_the_chosen_opponent_in_multiplayer() {
    let mut e = three_player_engine(120_032_100, &["ravenous_rats"]);
    let first_card = inject_card_into_hand(&mut e, 1, "forest");
    let second_card = inject_card_into_hand(&mut e, 2, "island");
    let first_hand = e.state.players[1].hand.len();
    let second_hand = e.state.players[2].hand.len();
    move_ready_to_battlefield(&mut e, 0, "ravenous_rats");
    e.apply_scenario_command(0, &choose_player_target(2))
        .expect("choose the second opponent");
    let batch = resolve_to_first_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("chosen opponent's discard choice");
    assert_eq!(choice.deciding_player_id, 2);
    assert!(choice.candidate_object_ids.contains(&second_card));
    assert!(!choice.candidate_object_ids.contains(&first_card));
    e.apply_scenario_command(2, &submit_resolution_choice(vec![second_card]))
        .expect("the chosen opponent discards");
    assert_eq!(e.state.objects[&second_card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[2].hand.len(), second_hand - 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        first_hand,
        "the unchosen opponent does not discard"
    );
    assert_eq!(e.state.objects[&first_card].zone, Zone::Hand);
    assert!(
        e.state.pending_resolution.is_none() && e.state.stack.is_empty(),
        "only the chosen opponent's discard finished"
    );
}

#[test]
fn q120_discard_mardu_skullhunter_raids_after_the_attacker_left() {
    let mut e = main1_engine(120_033_100, &["mardu_skullhunter"], &[]);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 1, "island");
    let hand_before = e.state.players[1].hand.len();
    to_raid_main2(&mut e);
    kill_with_murder(&mut e, attacker);
    assert_eq!(e.state.objects[&attacker].zone, Zone::Graveyard);
    move_ready_to_battlefield(&mut e, 0, "mardu_skullhunter");
    e.apply_scenario_command(0, &choose_player_target(1))
        .expect("choose the opposing player");
    let batch = resolve_to_first_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("raid discard choice");
    assert_eq!(choice.deciding_player_id, 1);
    assert!(choice.candidate_object_ids.contains(&card));
    e.apply_scenario_command(1, &submit_resolution_choice(vec![card]))
        .expect("the opponent discards");
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), hand_before - 1);
}
