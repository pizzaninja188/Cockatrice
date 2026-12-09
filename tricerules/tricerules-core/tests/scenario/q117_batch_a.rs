//! Actual-card scenarios for the queue-v117 three-family batch.
//!
//! * `q117-01-two-mode-commands`: Command Decision, Healing Leaves, Professor's Warning,
//!   Rip Apart, Thunderbolt;
//! * `q117-02-entry-lifegain`: Essence Warden, Greenhouse Propagator, Kor Celebrant,
//!   Prosperous Innkeeper;
//! * `q117-03-becomes-tapped-riders`: Vampire Envoy, Wakandan Tusker, Reckless Racer.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 700.2 (a "Choose one" mode is chosen as the spell is cast), 601.2b/601.2c (mode and target
//! announcement), 115.1/115.1a (each mode owns its own target group), 608.2b (recheck on
//! resolution), 120.3 (damage), 121.1 (draw), 122.1 (counters), 603.6a (entry triggers),
//! 603.10a (leaves-the-battlefield look-back), 603.2 (becomes-tapped triggers), 701.8 (destroy),
//! 702.9a-b (flying), 702.2b-c (deathtouch), 119.3 (life gain), 701.22 (scry) and 701.21
//! (sacrifice).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ChoiceKind, TargetRef};

fn engine_from_start(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
    GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine")
}

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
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

fn cast_modal(e: &mut GameEngine, id: &str, mana: ManaGift, mode: u32, targets: Vec<TargetRef>) {
    give_mana(e, 0, mana);
    inject_card_into_hand(e, 0, id);
    let slot = hand_index_for_card(e, 0, id);
    let command = cast_modal_spell(slot, vec![(mode, targets)]);
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("cast {id} mode {mode}: {error:?}"));
}

fn enter(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    move_ready_to_battlefield(e, player, card)
}

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let id = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != id);
    e.state.players[player].library.push_front(id);
    id
}

fn cast_burn(e: &mut GameEngine, player: i32, card: &str, targets: Vec<TargetRef>) {
    inject_card_into_hand(e, player as usize, card);
    give_mana(
        e,
        player,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, player as usize, card);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

fn tap_with_terashis_cry(e: &mut GameEngine, source: u32) {
    inject_card_into_hand(e, 0, "terashis_cry");
    give_mana(
        e,
        0,
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "terashis_cry");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(source)))
        .expect("cast Terashi's Cry");
    e.apply_scenario_command(0, &pass()).expect("caster pass");
    e.apply_scenario_command(1, &pass())
        .expect("opponent pass resolves the tap");
}

/// Finish a becomes-tapped trigger, answering an optional scry or an optional discard one at a
/// time. Returns whether a scry choice was offered and which card, if any, was discarded.
fn resolve_tap_trigger(e: &mut GameEngine, discard: Option<bool>) -> (bool, Option<u32>) {
    let mut scry_seen = false;
    let mut discarded = None;
    for _ in 0..8 {
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            return (scry_seen, discarded);
        }
        let batch = pass_both_players_with_batch(e);
        if let Some(choice) = find_resolution_choice(&batch) {
            match choice.choice_kind() {
                ChoiceKind::LibraryTop => {
                    scry_seen = true;
                    assert_eq!(
                        choice.candidate_object_ids.len(),
                        1,
                        "the family's printed scry count is exactly 1"
                    );
                    let keep = choice
                        .candidate_object_ids
                        .first()
                        .copied()
                        .expect("scry candidate");
                    e.apply_scenario_command(0, &submit_resolution_choice(vec![keep]))
                        .expect("submit the scry choice");
                }
                ChoiceKind::HandCards => {
                    if discard.unwrap_or(false) {
                        let card = choice
                            .candidate_object_ids
                            .first()
                            .copied()
                            .expect("discard candidate");
                        e.apply_scenario_command(0, &submit_resolution_choice(vec![card]))
                            .expect("discard a card");
                        discarded = Some(card);
                    } else {
                        e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
                            .expect("decline the optional discard");
                    }
                }
                other => panic!("unexpected becomes-tapped choice {other:?}"),
            }
        }
    }
    panic!("becomes-tapped trigger did not finish");
}

// ============================================================================
// Family 01: two-mode commands
// ============================================================================

#[test]
fn q117_modal_canary_simplest_healing_leaves_life_mode_targets_a_player() {
    let mut e = engine(117_010_001, &[], &[]);
    let life_before = e.state.players[0].life;
    cast_modal(
        &mut e,
        "healing_leaves",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        0,
        target_player(0),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 3,
        "the printed life mode gains exactly 3 life"
    );
}

#[test]
fn q117_modal_healing_leaves_prevention_mode_absorbs_three_damage() {
    let mut e = engine(117_010_002, &[], &[]);
    cast_modal(
        &mut e,
        "healing_leaves",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        1,
        target_player(0),
    );
    resolve_entire_stack_two_player(&mut e);
    let life_before = e.state.players[0].life;
    cast_burn(&mut e, 0, "lightning_bolt", target_player(0));
    resolve_entire_stack_two_player(&mut e);
    cast_burn(&mut e, 0, "shock", target_player(0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before - 2,
        "the shield prevents exactly the printed 3 of 5 damage"
    );
}

#[test]
fn q117_modal_canary_hardest_thunderbolt_damages_a_player_or_planeswalker_target() {
    let mut e = engine(117_010_003, &[], &[]);
    let life_before = e.state.players[1].life;
    cast_modal(
        &mut e,
        "thunderbolt",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        0,
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life,
        life_before - 3,
        "mode 1 is the printed 3 damage to a player or planeswalker"
    );
}

#[test]
fn q117_modal_thunderbolt_flying_mode_requires_a_flying_creature() {
    let mut e = engine(117_010_004, &[], &[]);
    let flier = inject_permanent_on_battlefield(&mut e, 1, "air_elemental");
    let ground = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_modal(
        &mut e,
        "thunderbolt",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        1,
        target_object(flier),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&flier].zone,
        Zone::Graveyard,
        "4 damage destroys the printed 4/4 flier"
    );
    assert_eq!(
        e.state.objects[&ground].zone,
        Zone::Battlefield,
        "the unchosen mode never damages the ground creature"
    );

    let error = {
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        );
        inject_card_into_hand(&mut e, 0, "thunderbolt");
        let slot = hand_index_for_card(&e, 0, "thunderbolt");
        e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(ground))]))
            .expect_err("the flying mode must reject a non-flying creature")
    };
    assert!(format!("{error:?}").to_lowercase().contains("target"));
    assert_eq!(e.state.objects[&ground].zone, Zone::Battlefield);
}

#[test]
fn q117_modal_command_decision_destroys_only_power_four_or_greater() {
    let mut e = engine(117_010_005, &[], &[]);
    let large = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    cast_modal(
        &mut e,
        "command_decision",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        0,
        target_object(large),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&large].zone,
        Zone::Graveyard,
        "mode 1 destroys the printed power-4 creature"
    );
    assert_eq!(
        e.state.objects[&small].zone,
        Zone::Battlefield,
        "the unchosen draw mode does not touch the other creature"
    );

    let error = {
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
        );
        inject_card_into_hand(&mut e, 0, "command_decision");
        let slot = hand_index_for_card(&e, 0, "command_decision");
        e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(small))]))
            .expect_err("mode 1 must reject power 3")
    };
    assert!(format!("{error:?}").to_lowercase().contains("target"));
    assert_eq!(e.state.objects[&small].zone, Zone::Battlefield);
}

#[test]
fn q117_modal_command_decision_draw_mode_draws_exactly_one() {
    let mut e = engine(117_010_006, &[], &[]);
    let top = put_on_top(&mut e, 0, "forest");
    let hand_before = e.state.players[0].hand.len();
    cast_modal(
        &mut e,
        "command_decision",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        1,
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "mode 2 draws exactly one card"
    );
    assert!(e.state.players[0].hand.contains(&top));
}

#[test]
fn q117_modal_professors_warning_counter_mode_places_one_counter() {
    let mut e = engine(117_010_007, &[], &[]);
    let target = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_modal(
        &mut e,
        "professors_warning",
        ManaGift {
            b: 1,
            ..Default::default()
        },
        0,
        target_object(target),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target]
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied(),
        Some(1),
        "the printed +1/+1 counter is placed once"
    );
    assert_eq!(e.effective_power(target), Some(3));
    assert_eq!(e.effective_toughness(target), Some(3));
}

#[test]
fn q117_modal_professors_warning_indestructible_mode_survives_destruction() {
    let mut e = engine(117_010_008, &[], &[]);
    let target = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_modal(
        &mut e,
        "professors_warning",
        ManaGift {
            b: 1,
            ..Default::default()
        },
        1,
        target_object(target),
    );
    resolve_entire_stack_two_player(&mut e);
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "murder");
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Murder");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "indestructible prevents the destroy effect (CR 701.8b)"
    );
}

#[test]
fn q117_modal_rip_apart_damage_mode_hits_a_creature_and_destroy_mode_hits_an_enchantment() {
    let mut e = engine(117_010_009, &[], &[]);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    cast_modal(
        &mut e,
        "rip_apart",
        ManaGift {
            r: 1,
            w: 1,
            ..Default::default()
        },
        0,
        target_object(creature),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Graveyard,
        "the printed 3 damage kills the 3/3"
    );

    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    cast_modal(
        &mut e,
        "rip_apart",
        ManaGift {
            r: 1,
            w: 1,
            ..Default::default()
        },
        1,
        target_object(enchantment),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&enchantment].zone,
        Zone::Graveyard,
        "the destroy mode destroys the chosen enchantment"
    );
}

#[test]
fn q117_modal_stale_sole_target_does_not_resolve() {
    let mut e = engine(117_010_010, &[], &[]);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    let hand_before = e.state.players[0].hand.len();

    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "command_decision");
    let slot = hand_index_for_card(&e, 0, "command_decision");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(target))]))
        .expect("cast Command Decision at the 4/4");
    let spell = e.state.stack.last().expect("Command Decision on stack").id;

    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "murder");
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("destroy the sole target in response");

    let mut fizzled = false;
    while !e.state.stack.is_empty() {
        let first = e.state.priority_player_id();
        let second = if first == e.state.players[0].id {
            e.state.players[1].id
        } else {
            e.state.players[0].id
        };
        e.apply_scenario_command(first, &pass())
            .expect("first pass");
        let batch = e
            .apply_scenario_command(second, &pass())
            .expect("second pass resolves one spell");
        for event in &batch.events {
            if let Some(Ev::Log(log)) = &event.ev {
                if log.text.contains("Command Decision") && log.text.contains("fizzles") {
                    fizzled = true;
                }
            }
        }
    }

    assert!(
        fizzled,
        "CR 608.2b: the spell fizzles when its sole target is gone"
    );
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the fizzled Command Decision never draws its card"
    );
    assert!(e.state.stack.is_empty());
}

fn reject_modal(
    e: &mut GameEngine,
    id: &str,
    mana: ManaGift,
    mode: u32,
    targets: Vec<TargetRef>,
) -> String {
    give_mana(e, 0, mana);
    inject_card_into_hand(e, 0, id);
    let slot = hand_index_for_card(e, 0, id);
    let error = e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(mode, targets)]))
        .expect_err("the out-of-class target must be rejected");
    format!("{error:?}").to_lowercase()
}

#[test]
fn q117_modal_each_mode_rejects_an_out_of_class_target() {
    let mut e = engine(117_010_011, &[], &[]);
    let creature = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "spare_supplies");

    let error = reject_modal(
        &mut e,
        "healing_leaves",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        0,
        target_object(creature),
    );
    assert!(error.contains("target"));
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);

    let error = reject_modal(
        &mut e,
        "professors_warning",
        ManaGift {
            b: 1,
            ..Default::default()
        },
        0,
        target_object(artifact),
    );
    assert!(error.contains("target"));
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);

    let error = reject_modal(
        &mut e,
        "professors_warning",
        ManaGift {
            b: 1,
            ..Default::default()
        },
        1,
        target_object(artifact),
    );
    assert!(error.contains("target"));
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);

    let error = reject_modal(
        &mut e,
        "rip_apart",
        ManaGift {
            r: 1,
            w: 1,
            ..Default::default()
        },
        1,
        target_object(creature),
    );
    assert!(error.contains("target"));

    let error = reject_modal(
        &mut e,
        "thunderbolt",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        0,
        target_object(creature),
    );
    assert!(error.contains("target"));
}

fn finish_damage_to_planeswalker(e: &mut GameEngine) {
    let batch = e
        .apply_scenario_command(0, &pass())
        .expect("active player passes priority to resolve the damage");
    if let Some(choice) = find_resolution_choice(&batch) {
        assert_eq!(choice.choice_kind(), ChoiceKind::ReplacementEffect);
        e.apply_scenario_command(
            0,
            &submit_resolution_choice(vec![choice.candidate_object_ids[0]]),
        )
        .expect("submit the damage replacement choice");
    }
    resolve_entire_stack_two_player(e);
}

#[test]
fn q117_modal_thunderbolt_damages_a_planeswalker() {
    let mut e = engine(117_010_012, &[], &[]);
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 6);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "thunderbolt");
    let slot = hand_index_for_card(&e, 0, "thunderbolt");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(jace))]))
        .expect("cast Thunderbolt at Jace");
    finish_damage_to_planeswalker(&mut e);
    assert_eq!(
        e.state.objects[&jace].counter_count(CounterKind::Loyalty),
        3,
        "Thunderbolt's player-or-planeswalker mode removes 3 loyalty"
    );
}

#[test]
fn q117_modal_rip_apart_kills_a_planeswalker() {
    let mut e = engine(117_010_013, &[], &[]);
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            w: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "rip_apart");
    let slot = hand_index_for_card(&e, 0, "rip_apart");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(jace))]))
        .expect("cast Rip Apart at Jace");
    finish_damage_to_planeswalker(&mut e);
    assert_eq!(
        e.state.objects[&jace].zone,
        Zone::Graveyard,
        "Rip Apart's creature-or-planeswalker mode kills the 3-loyalty planeswalker"
    );
}

// ============================================================================
// Family 02: entry lifegain
// ============================================================================

#[test]
fn q117_lifegain_canary_simplest_essence_warden_triggers_for_each_simultaneous_other_creature() {
    let mut e = engine(117_020_001, &[], &[]);
    enter(&mut e, 0, "essence_warden");
    resolve_entire_stack_two_player(&mut e);
    let life_before = e.state.players[0].life;
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 2,
            c: 3,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "scatter_the_seeds");
    let slot = hand_index_for_card(&e, 0, "scatter_the_seeds");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Scatter the Seeds");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 3,
        "three simultaneous other creatures cause three separate triggers"
    );
}

#[test]
fn q117_lifegain_essence_warden_enters_with_other_creatures_in_one_event() {
    let mut e = engine(117_020_007, &[], &[]);
    let warden = inject_graveyard_card(&mut e, 0, "essence_warden");
    let first_bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let second_bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let life_before = e.state.players[0].life;
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 3,
            c: 2,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "ascend_from_avernus");
    let slot = hand_index_for_card(&e, 0, "ascend_from_avernus");
    e.apply_scenario_command(0, &cast_spell_x(slot, Vec::new(), 2))
        .expect("cast Ascend from Avernus for X=2");

    for _ in 0..8 {
        if e.state.pending_resolution.as_ref().is_some_and(|pending| {
            pending.presentation.choice_kind == ChoiceKind::SimultaneousEntryOrder
        }) {
            break;
        }
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass toward the simultaneous entry");
    }
    assert!(
        e.state.pending_resolution.as_ref().is_some_and(|pending| {
            pending.presentation.choice_kind == ChoiceKind::SimultaneousEntryOrder
        }),
        "three creatures return in one simultaneous entry event"
    );
    answer_simultaneous_entry_order_in_engine_order(&mut e);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.players[0].life,
        life_before + 2,
        "the Warden triggers once for each of the two other creatures, not for itself"
    );
    for object in [warden, first_bear, second_bear] {
        assert_eq!(
            e.state.objects[&object].zone,
            Zone::Battlefield,
            "the simultaneous cohort is on the battlefield"
        );
    }
}

#[test]
fn q117_lifegain_essence_warden_own_entry_does_not_trigger() {
    let mut e = engine(117_020_002, &[], &[]);
    let life_before = e.state.players[0].life;
    enter(&mut e, 0, "essence_warden");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, life_before,
        "the printed \"another creature\" excludes the Warden itself"
    );
}

#[test]
fn q117_lifegain_essence_warden_counts_opposing_creatures_too() {
    let mut e = engine(117_020_003, &[], &[]);
    enter(&mut e, 0, "essence_warden");
    resolve_entire_stack_two_player(&mut e);
    let life_before = e.state.players[0].life;
    enter(&mut e, 1, "grizzly_bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 1,
        "Essence Warden triggers for any player's creature"
    );
}

#[test]
fn q117_lifegain_canary_hardest_prosperous_innkeeper_treasure_then_controlled_entry() {
    let mut e = engine(117_020_004, &[], &[]);
    let life_before = e.state.players[0].life;
    enter(&mut e, 0, "prosperous_innkeeper");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        battlefield_token_oids(&e, 0, "treasure").len(),
        1,
        "the entry trigger creates exactly one Treasure"
    );
    assert_eq!(
        e.state.players[0].life, life_before,
        "the Innkeeper's own entry is excluded from its life trigger"
    );

    enter(&mut e, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 1,
        "a later creature you control gains exactly 1 life"
    );
}

#[test]
fn q117_lifegain_greenhouse_propagator_only_counts_your_creatures_and_taps_for_green() {
    let mut e = engine(117_020_005, &[], &[]);
    let source = enter(&mut e, 0, "greenhouse_propagator");
    resolve_entire_stack_two_player(&mut e);
    let life_before = e.state.players[0].life;
    enter(&mut e, 1, "grizzly_bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, life_before,
        "the printed \"you control\" excludes an opponent's creature"
    );
    enter(&mut e, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 1,
        "a creature you control gains exactly 1 life"
    );

    e.state.objects.get_mut(&source).expect("source").tapped = false;
    apply_ability(&mut e, 0, source, 0, vec![]).expect("tap for green");
    assert!(e.state.objects[&source].tapped);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 1);
}

#[test]
fn q117_lifegain_kor_celebrant_counts_itself_and_your_other_creatures() {
    let mut e = engine(117_020_006, &[], &[]);
    let life_before = e.state.players[0].life;
    enter(&mut e, 0, "kor_celebrant");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 1,
        "the printed \"this creature or another\" includes its own entry"
    );
    enter(&mut e, 1, "grizzly_bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 1,
        "an opponent's creature is excluded"
    );
    enter(&mut e, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 2,
        "another creature you control gains exactly 1 life"
    );
}

// ============================================================================
// Family 03: becomes-tapped riders
// ============================================================================

#[test]
fn q117_tapped_canary_simplest_vampire_envoy_attacks_and_gains_one_life() {
    let mut e = engine_from_start(117_030_001);
    advance_to_declare_attackers(&mut e);
    let envoy = inject_creature_on_battlefield(&mut e, 0, "vampire_envoy");
    let life_before = e.state.players[0].life;
    e.apply_scenario_command(0, &declare_attackers(vec![envoy]))
        .expect("attack with Vampire Envoy");
    assert!(e.state.objects[&envoy].tapped);
    assert!(e.effective_has_keyword(envoy, Keyword::Flying));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 1,
        "becoming tapped for attacking triggers the printed life gain"
    );
}

#[test]
fn q117_tapped_vampire_envoy_entering_tapped_does_not_trigger() {
    let mut e = engine(117_030_002, &[], &[]);
    inject_card_into_hand(&mut e, 0, "vampire_envoy");
    let life_before = e.state.players[0].life;
    relocate_to_battlefield(&mut e, 0, "vampire_envoy", true);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, life_before,
        "the pinned ruling says entering tapped does not trigger the ability"
    );
}

#[test]
fn q117_tapped_canary_hardest_reckless_racer_optional_discard_draws_one() {
    let mut e = engine(117_030_003, &[], &[]);
    let racer = enter(&mut e, 0, "reckless_racer");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(racer, Keyword::FirstStrike));
    let _discard = inject_card_into_hand(&mut e, 0, "forest");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    tap_with_terashis_cry(&mut e, racer);
    let (_, discarded) = resolve_tap_trigger(&mut e, Some(true));
    let discarded = discarded.expect("choosing to discard must discard one card");
    assert!(e.state.players[0].graveyard.contains(&discarded));
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "one card is discarded and one is drawn"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "the optional discard was followed by exactly one draw"
    );
}

#[test]
fn q117_tapped_reckless_racer_can_decline_the_optional_discard() {
    let mut e = engine(117_030_004, &[], &[]);
    let racer = enter(&mut e, 0, "reckless_racer");
    resolve_entire_stack_two_player(&mut e);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    tap_with_terashis_cry(&mut e, racer);
    assert!(e.state.objects[&racer].tapped);
    assert_eq!(
        e.state.stack.len(),
        1,
        "the real untapped-to-tapped transition put the trigger on the stack"
    );
    let (_, discarded) = resolve_tap_trigger(&mut e, Some(false));
    assert_eq!(discarded, None);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before);
}

#[test]
fn q117_tapped_reckless_racer_already_tapped_does_not_trigger_again() {
    let mut e = engine(117_030_006, &[], &[]);
    let racer = enter(&mut e, 0, "reckless_racer");
    resolve_entire_stack_two_player(&mut e);
    tap_with_terashis_cry(&mut e, racer);
    resolve_tap_trigger(&mut e, Some(false));
    assert!(e.state.objects[&racer].tapped);

    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    tap_with_terashis_cry(&mut e, racer);
    assert!(e.state.objects[&racer].tapped);
    assert!(
        e.state.stack.is_empty(),
        "a second tap instruction on an already tapped Racer creates no trigger"
    );
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before);
}

#[test]
fn q117_tapped_wakandan_tusker_gains_one_life_and_scries_one() {
    let mut e = engine(117_030_005, &[], &[]);
    let tusker = enter(&mut e, 0, "wakandan_tusker");
    resolve_entire_stack_two_player(&mut e);
    inject_library_card(&mut e, 0, "forest");
    inject_library_card(&mut e, 0, "mountain");
    let life_before = e.state.players[0].life;
    let library_before = e.state.players[0].library.len();
    tap_with_terashis_cry(&mut e, tusker);
    let (scry_seen, _) = resolve_tap_trigger(&mut e, None);
    assert!(scry_seen, "the printed scry 1 asks for a top/bottom choice");
    assert_eq!(e.state.players[0].life, life_before + 1);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "scry does not draw a card"
    );
}
