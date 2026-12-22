//! Actual-card scenarios for the queue-v119 three-family batch.
//!
//! * `q119-01-flash-riders`: Adaptive Shimmerer, Cloistered Telepath, Dictate of Heliod,
//!   Seal Away, Stunt Double;
//! * `q119-02-haste-riders`: Chandra's Emberling, Crocodile of the Crossing, Fervent Cathar,
//!   Iron-Barb Hellion, Mad Prophet, Voldaren Duelist;
//! * `q119-03-vigilance-riders`: Akroan Phalanx, Faithful Watchdog, Furtive Analyst, Gumato,
//!   Spock, Logical Choice.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 702.8a (flash), 702.10a-b (haste), 702.20a-b (vigilance), 603.6a (entry triggers),
//! 121.1 (draw), 701.9 (discard), 122.1 (counters), 613.4c/611.2c/514.2 (pump and expiry),
//! 509.1a-b (block restrictions), 611.2c/406.2 (linked exile and new-object return),
//! 706.2-706.4/704.5f (copy values and a 0/0), 605.1a/605.3a-b/106.1a-b (mana abilities) and
//! 601.2a/603.2 (casting a noncreature spell triggers).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChoiceKind, ChooseTriggerTarget, RuledCommand, TargetRef,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", own),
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

fn choose_trigger_target(target: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id: target,
                group_index: 0,
                kind: tricerules_proto::ruled::v1::TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

fn cast_at_end_step(e: &mut GameEngine, card: &str, mana: ManaGift) {
    e.state.turn_step = TurnStep::EndStep;
    ensure_in_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card} at instant timing: {error:?}"));
}

// ============================================================================
// Family 01: flash riders
// ============================================================================

#[test]
fn q119_flash_canary_dictate_of_heliod_casts_at_instant_timing_and_pumps_only_its_controller() {
    let mut e = engine(119_010_001, &["dictate_of_heliod"], &[]);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_at_end_step(
        &mut e,
        "dictate_of_heliod",
        ManaGift {
            w: 2,
            c: 3,
            ..Default::default()
        },
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(own),
        Some(4),
        "controller's 2/2 becomes 4/4"
    );
    assert_eq!(e.effective_toughness(own), Some(4));
    assert_eq!(
        e.effective_power(opposing),
        Some(2),
        "opponent is unaffected"
    );
    assert_eq!(e.effective_toughness(opposing), Some(2));
}

#[test]
fn q119_flash_adaptive_shimmerer_enters_with_three_counters_at_instant_timing() {
    let mut e = engine(119_011_001, &["adaptive_shimmerer"], &[]);
    cast_at_end_step(
        &mut e,
        "adaptive_shimmerer",
        ManaGift {
            c: 5,
            ..Default::default()
        },
    );
    resolve_entire_stack_two_player(&mut e);
    let shimmerer = battlefield_object_for_card(&e, 0, "adaptive_shimmerer");
    assert_eq!(
        e.state.objects[&shimmerer].counter_count(CounterKind::PlusOnePlusOne),
        3,
        "the entry replacement adds exactly three counters"
    );
    assert_eq!(e.effective_power(shimmerer), Some(3));
    assert_eq!(e.effective_toughness(shimmerer), Some(3));
}

#[test]
fn q119_flash_cloistered_telepath_draws_then_discards_privately_at_instant_timing() {
    let mut e = engine(119_012_001, &["cloistered_telepath"], &[]);
    let drawn = inject_library_card(&mut e, 0, "storm_crow");
    e.state.players[0].library.retain(|oid| *oid != drawn);
    e.state.players[0].library.push_front(drawn);
    ensure_in_hand(&mut e, 0, "cloistered_telepath");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    cast_at_end_step(
        &mut e,
        "cloistered_telepath",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    e.state.turn_step = TurnStep::Main1;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "casting consumes one card and the entry draw replaces it"
    );
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("mandatory private discard");
    assert_eq!(pending.deciding_player, e.state.players[0].id);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::HandCards);
    assert_eq!((pending.presentation.min, pending.presentation.max), (1, 1));
    assert!(pending.presentation.candidates.contains(&drawn));
    assert!(
        e.apply_scenario_command(1, &submit_resolution_choice(vec![drawn]))
            .is_err(),
        "only the controller may answer the private discard"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![drawn]))
        .expect("controller chooses the discarded card");
    assert_eq!(e.state.objects[&drawn].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before - 1);
}

#[test]
fn q119_flash_seal_away_linked_exile_returns_the_card_when_it_leaves() {
    let mut e = engine(119_013_001, &["seal_away"], &["broken_wings"]);
    let tapped = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&tapped).expect("bear").tapped = true;
    let untapped = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let own_tapped = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&own_tapped)
        .expect("own bear")
        .tapped = true;
    cast_at_end_step(
        &mut e,
        "seal_away",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(untapped))
            .is_err(),
        "an untapped creature is not a legal target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(own_tapped))
            .is_err(),
        "a tapped creature the caster controls is not a legal target"
    );
    e.apply_scenario_command(0, &choose_trigger_target(tapped))
        .expect("target the tapped opposing creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&tapped].zone, Zone::Exile);

    let seal = battlefield_object_for_card(&e, 0, "seal_away");
    ensure_in_hand(&mut e, 1, "broken_wings");
    give_mana(
        &mut e,
        1,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &pass()).expect("P0 passes");
    let slot = hand_index_for_card(&e, 1, "broken_wings");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(seal)))
        .expect("destroy Seal Away with Broken Wings");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&tapped].zone,
        Zone::Battlefield,
        "CR 610.3: the linked card returns when the source leaves"
    );
    assert!(e.state.players[0]
        .battlefield
        .iter()
        .all(|oid| e.state.objects[oid].card_id != "seal_away"));
}

#[test]
fn q119_flash_seal_away_does_not_exile_when_it_leaves_before_its_trigger_resolves() {
    let mut e = engine(119_013_002, &["seal_away"], &["broken_wings"]);
    let tapped = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&tapped).expect("bear").tapped = true;
    cast_at_end_step(
        &mut e,
        "seal_away",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(tapped))
        .expect("target the tapped creature");
    let seal = battlefield_object_for_card(&e, 0, "seal_away");

    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority");
    ensure_in_hand(&mut e, 1, "broken_wings");
    give_mana(
        &mut e,
        1,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "broken_wings");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(seal)))
        .expect("destroy Seal Away with its trigger on the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&tapped].zone,
        Zone::Battlefield,
        "CR 610.3 and the 2018-04-27 ruling: no exile if the source left first"
    );
    assert_eq!(
        e.state.objects[&seal].zone,
        Zone::Graveyard,
        "Seal Away was destroyed before the trigger resolved"
    );
}

#[test]
fn q119_flash_stunt_double_copies_a_chosen_creature_at_instant_timing() {
    let mut e = engine(119_014_001, &["stunt_double"], &[]);
    let angel = inject_creature_on_battlefield(&mut e, 1, "serra_angel");
    cast_at_end_step(
        &mut e,
        "stunt_double",
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    pass_both_players(&mut e);
    let pending = e.state.pending_resolution.as_ref().expect("copy choice");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::CopySource);
    assert_eq!((pending.presentation.min, pending.presentation.max), (0, 1));
    assert!(pending.presentation.candidates.contains(&angel));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![angel]))
        .expect("copy the Angel");
    let double = battlefield_object_for_card(&e, 0, "stunt_double");
    assert_eq!(e.effective_power(double), Some(4));
    assert_eq!(e.effective_toughness(double), Some(4));
    assert_eq!(
        zone_view_effective_display_name(&mut e, 0, double).as_deref(),
        Some("Serra Angel"),
        "the copied name is the chosen creature's"
    );
}

#[test]
fn q119_flash_stunt_double_declining_the_copy_puts_the_0_0_into_the_graveyard() {
    let mut e = engine(119_014_002, &["stunt_double"], &[]);
    inject_creature_on_battlefield(&mut e, 1, "serra_angel");
    cast_at_end_step(
        &mut e,
        "stunt_double",
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    pass_both_players(&mut e);
    let pending = e.state.pending_resolution.as_ref().expect("copy choice");
    assert_eq!((pending.presentation.min, pending.presentation.max), (0, 1));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("decline to copy");
    assert!(
        e.state.players[0]
            .battlefield
            .iter()
            .all(|oid| e.state.objects[oid].card_id != "stunt_double"),
        "a declined copy never stays on the battlefield as a 0/0"
    );
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "stunt_double"),
        "CR 704.5f: the 0/0 is put into its owner's graveyard"
    );
}

// ============================================================================
// Family 02: haste riders
// ============================================================================

#[test]
fn q119_haste_canary_iron_barb_hellion_cannot_block() {
    let mut e = engine(119_020_001, &["grizzly_bears"], &["iron-barb_hellion"]);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hellion = move_ready_to_battlefield(&mut e, 1, "iron-barb_hellion");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == hellion),
        "CR 509.1a: a creature with a can't-block restriction is not a legal blocker"
    );
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, hellion).contains(&"Can't block".to_string()),
        "the restriction is published"
    );
}

#[test]
fn q119_haste_chandras_emberling_grows_only_from_noncreature_spells() {
    let mut e = engine(
        119_021_001,
        &["chandras_emberling", "grizzly_bears", "bonesplitter"],
        &["dark_ritual"],
    );
    let emberling = inject_creature_on_battlefield(&mut e, 0, "chandras_emberling");
    ensure_in_hand(&mut e, 0, "grizzly_bears");
    ensure_in_hand(&mut e, 0, "bonesplitter");
    grant_pool(&mut e, 0);

    let creature = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(creature, vec![]))
        .expect("cast a creature spell");
    assert_eq!(
        e.state.stack.len(),
        1,
        "a creature spell does not add an Emberling trigger to the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&emberling].counter_count(CounterKind::PlusOnePlusOne),
        0
    );

    let artifact = hand_index_for_card(&e, 0, "bonesplitter");
    e.apply_scenario_command(0, &cast_spell(artifact, vec![]))
        .expect("cast a noncreature spell");
    assert_eq!(
        e.state.stack.len(),
        2,
        "the noncreature spell and its Emberling trigger are both on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&emberling].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(e.effective_power(emberling), Some(3));
    assert_eq!(e.effective_toughness(emberling), Some(3));

    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority");
    ensure_in_hand(&mut e, 1, "dark_ritual");
    give_mana(
        &mut e,
        1,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let opposing_instant = hand_index_for_card(&e, 1, "dark_ritual");
    e.apply_scenario_command(1, &cast_spell(opposing_instant, vec![]))
        .expect("opponent casts a noncreature instant");
    assert_eq!(
        e.state.stack.len(),
        1,
        "an opponent's noncreature spell must not add the controller's Emberling trigger"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&emberling].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the printed \"you cast\" scope leaves the counter unchanged"
    );
}

#[test]
fn q119_haste_crocodile_puts_a_minus_counter_on_target_creature_you_control() {
    let mut e = engine(119_022_001, &["crocodile_of_the_crossing"], &[]);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    ensure_in_hand(&mut e, 0, "crocodile_of_the_crossing");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "crocodile_of_the_crossing");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the Crocodile");
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opposing))
            .is_err(),
        "the printed target must be a creature you control"
    );
    e.apply_scenario_command(0, &choose_trigger_target(own))
        .expect("target your own creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&own].counter_count(CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!(e.effective_power(own), Some(1));
    assert_eq!(e.effective_toughness(own), Some(1));
    assert_eq!(
        e.effective_power(opposing),
        Some(2),
        "opponent is unaffected"
    );
}

#[test]
fn q119_haste_fervent_cathar_entry_prevents_the_target_from_blocking() {
    let mut e = engine(119_023_001, &["fervent_cathar"], &["grizzly_bears"]);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    ensure_in_hand(&mut e, 0, "fervent_cathar");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "fervent_cathar");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Fervent Cathar");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(bear))
        .expect("target the future blocker");
    resolve_entire_stack_two_player(&mut e);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == other),
        "the unrestricted creature keeps the block step open"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == bear),
        "the targeted creature can't block any creature this turn"
    );
}

#[test]
fn q119_haste_mad_prophet_taps_and_discards_to_draw() {
    let mut e = engine(119_024_001, &["mad_prophet", "grizzly_bears"], &[]);
    let prophet = inject_creature_on_battlefield(&mut e, 0, "mad_prophet");
    ensure_in_hand(&mut e, 0, "grizzly_bears");
    let drawn = inject_library_card(&mut e, 0, "storm_crow");
    e.state.players[0].library.retain(|oid| *oid != drawn);
    e.state.players[0].library.push_front(drawn);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let discard_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    let discarded = e.state.players[0].hand[discard_slot];
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(
            prophet,
            0,
            vec![],
            vec![hand_cost_selection(1, discard_slot as u32)],
        ),
    )
    .expect("activate the loot ability");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&prophet].tapped, "tap cost paid");
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the discarded cost is replaced by the drawn card"
    );
    assert_eq!(e.state.objects[&discarded].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q119_haste_mad_prophet_cannot_activate_with_an_empty_hand() {
    let mut e = engine(119_026_001, &["mad_prophet"], &[]);
    let prophet = inject_creature_on_battlefield(&mut e, 0, "mad_prophet");
    e.state.players[0].hand.clear();
    let key = u64::from(prophet) << 32;
    let choices = &e.initial_response_batch().legal_by_player[&0].cost_choices_by_ability[&key];
    assert!(
        !choices.non_mana_costs_payable,
        "CR 602.2/118.3: an empty hand cannot pay the discard cost"
    );
    let discard = choices
        .choices
        .iter()
        .find(|choice| choice.cost_index == 1)
        .expect("the discard cost is published");
    assert!(
        discard.candidate_ids.is_empty(),
        "no hand card is offered for the mandatory discard"
    );
    assert!(
        e.apply_scenario_command(
            0,
            &activate_ability_with_costs(prophet, 0, vec![], vec![hand_cost_selection(1, 0)]),
        )
        .is_err(),
        "the activation is rejected while the discard cost has no candidate"
    );
    assert!(!e.state.objects[&prophet].tapped);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q119_haste_voldaren_duelist_entry_prevents_the_target_from_blocking() {
    let mut e = engine(119_025_001, &["voldaren_duelist"], &["grizzly_bears"]);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    ensure_in_hand(&mut e, 0, "voldaren_duelist");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "voldaren_duelist");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Voldaren Duelist");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(bear))
        .expect("target the future blocker");
    resolve_entire_stack_two_player(&mut e);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(legal
        .legal_block_pairs
        .iter()
        .any(|pair| pair.blocker_id == other));
    assert!(!legal
        .legal_block_pairs
        .iter()
        .any(|pair| pair.blocker_id == bear));
}

// ============================================================================
// Family 03: vigilance riders
// ============================================================================

#[test]
fn q119_vigilance_canary_spock_taps_to_draw() {
    let mut e = engine(119_030_001, &["spock,_logical_choice"], &[]);
    let spock = inject_creature_on_battlefield(&mut e, 0, "spock,_logical_choice");
    let drawn = inject_library_card(&mut e, 0, "storm_crow");
    e.state.players[0].library.retain(|oid| *oid != drawn);
    e.state.players[0].library.push_front(drawn);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    e.apply_scenario_command(0, &activate_ability_for(&e, spock, 0, vec![]))
        .expect("activate Spock");
    assert!(
        e.state.objects[&spock].tapped,
        "tap cost paid at activation"
    );
    assert_eq!(e.state.stack.len(), 1, "the draw is on the stack");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&spock].tapped);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand);
}

#[test]
fn q119_vigilance_faithful_watchdog_enters_with_three_counters() {
    let mut e = engine(119_031_001, &["faithful_watchdog"], &[]);
    ensure_in_hand(&mut e, 0, "faithful_watchdog");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            w: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "faithful_watchdog");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Faithful Watchdog");
    resolve_entire_stack_two_player(&mut e);
    let dog = battlefield_object_for_card(&e, 0, "faithful_watchdog");
    assert_eq!(
        e.state.objects[&dog].counter_count(CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(e.effective_power(dog), Some(3));
    assert_eq!(e.effective_toughness(dog), Some(3));
}

#[test]
fn q119_vigilance_akroan_phalanx_pumps_the_team_for_its_printed_cost() {
    let mut e = engine(119_032_001, &["akroan_phalanx"], &[]);
    let phalanx = move_ready_to_battlefield(&mut e, 0, "akroan_phalanx");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let own_second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, phalanx, 0, vec![]))
        .expect("activate the team pump");
    assert_eq!(e.state.stack.len(), 1, "the pump is on the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(phalanx),
        Some(4),
        "the source is included"
    );
    assert_eq!(e.effective_toughness(phalanx), Some(3));
    assert_eq!(e.effective_power(own), Some(3));
    assert_eq!(e.effective_toughness(own), Some(2));
    assert_eq!(e.effective_power(own_second), Some(3));
    assert_eq!(e.effective_toughness(own_second), Some(2));
    assert_eq!(e.effective_power(opposing), Some(2));
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}}{{R}} cost is spent"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        e.effective_power(own),
        Some(2),
        "the pump expires at cleanup"
    );
    assert_eq!(e.effective_toughness(own), Some(2));
}

#[test]
fn q119_vigilance_furtive_analyst_taps_two_to_loot() {
    let mut e = engine(119_033_001, &["furtive_analyst", "grizzly_bears"], &[]);
    let analyst = inject_creature_on_battlefield(&mut e, 0, "furtive_analyst");
    ensure_in_hand(&mut e, 0, "grizzly_bears");
    let drawn = inject_library_card(&mut e, 0, "storm_crow");
    e.state.players[0].library.retain(|oid| *oid != drawn);
    e.state.players[0].library.push_front(drawn);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 0,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, analyst, 0, vec![]))
        .expect("activate the loot ability");
    assert!(
        e.state.objects[&analyst].tapped,
        "tap cost paid at activation"
    );
    assert_eq!(e.state.stack.len(), 1, "the loot is on the stack");
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the exact {{2}} activation cost is spent"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    let pending = e.state.pending_resolution.as_ref().expect("discard choice");
    assert_eq!(pending.deciding_player, e.state.players[0].id);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::HandCards);
    assert_eq!(
        (pending.presentation.min, pending.presentation.max),
        (1, 1),
        "the printed discard is mandatory and exact"
    );
    assert!(pending.presentation.candidates.contains(&drawn));
    assert!(
        e.apply_scenario_command(1, &submit_resolution_choice(vec![drawn]))
            .is_err(),
        "only the controller chooses the private discard"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![drawn]))
        .expect("discard the drawn card");
    assert_eq!(e.state.objects[&drawn].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
}

#[test]
fn q119_vigilance_gumato_taps_for_three_green_and_respects_summoning_sickness() {
    let mut e = engine(119_034_001, &["gumato"], &[]);
    let gumato = inject_creature_on_battlefield(&mut e, 0, "gumato");
    e.state
        .objects
        .get_mut(&gumato)
        .expect("Gumato")
        .summoning_sick = true;
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, gumato, 0, vec![]))
            .is_err(),
        "a summoning-sick creature cannot pay a tap cost"
    );
    assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 0);
    assert!(!e.state.objects[&gumato].tapped);

    e.state
        .objects
        .get_mut(&gumato)
        .expect("Gumato")
        .summoning_sick = false;
    e.apply_scenario_command(0, &activate_ability_for(&e, gumato, 0, vec![]))
        .expect("activate the mana ability");
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (0, 0, 0, 0, 3, 0),
        "the printed {{G}}{{G}}{{G}} is the entire production"
    );
    assert!(e.state.objects[&gumato].tapped);
    assert!(
        e.state.stack.is_empty(),
        "a targetless mana ability resolves immediately"
    );
}
