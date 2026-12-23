//! Actual-card scenarios for the queue-v198 three-family batch.
//!
//! * `q198-01-station-spacecraft`: Class-F Shuttlecraft, Enterprise NX-01,
//!   Suurok-Class Science Vessel, Oberth-Class Starship.
//! * `q198-02-warp-creatures`: Nova Hellkite, Mechanozoa, Memorial Team Leader,
//!   Weftstalker Ardent.
//! * `q198-03-split-spells`: Spite // Malice, Dead // Gone, Status // Statue.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
use super::helpers::{choose_trigger_targets, mana_gift, player_mana, shuffle_log_count};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::cost_selection::Selection;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastMethod, CastSpell, CostObjectRef, CostObjectRefs, CostSelection, RuledCommand,
    RuledEventBatch, TargetRef, TargetRefKind,
};

fn pid(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].id
}

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", &[]), deck_with("forest", &[])]),
    )
}

fn permanent_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn spell_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(e, player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_face_from_hand(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    face_index: u32,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(e, player), &cast_spell_face(slot, targets, face_index))
        .unwrap_or_else(|error| panic!("cast {card_id} face {face_index}: {error:?}"));
    card
}

fn cast_with_method(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    method: CastMethod,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    let command = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: method as i32,
            source: Some(hand_cast_source(slot)),
            targets,
            ..Default::default()
        })),
    };
    e.apply_scenario_command(pid(e, player), &command)
        .unwrap_or_else(|error| panic!("cast {card_id} as {method:?}: {error:?}"));
    card
}

fn put_on_top(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_library_card(e, player, card_id);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

fn advance_to_next_upkeep(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..240 {
        if e.state.turn_instance > starting_turn && e.state.turn_step == TurnStep::Upkeep {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        let _ = e.apply_scenario_command(priority, &pass());
    }
    panic!("turn advancement stalled before the next upkeep");
}

fn generation(e: &GameEngine, object_id: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

fn tap_selection(e: &GameEngine, object_id: u32) -> CostSelection {
    CostSelection {
        cost_index: 0,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: vec![CostObjectRef {
                object_id,
                zone_change_generation: generation(e, object_id),
            }],
        })),
    }
}

fn activate_station(
    e: &mut GameEngine,
    player: usize,
    station: u32,
    ability_index: u32,
    crew: u32,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    let mut command =
        activate_ability_with_costs(station, ability_index, vec![], vec![tap_selection(e, crew)]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(e, station);
    e.apply_scenario_command(pid(e, player), &command)
}

fn station_ability_index(card_id: &str) -> u32 {
    if card_id == "class-f_shuttlecraft" {
        1
    } else {
        0
    }
}

fn charge_count(e: &GameEngine, station: u32) -> u32 {
    e.state.objects[&station].counter_count(CounterKind::Charge)
}

fn underfunded(mut m: ManaGift) -> ManaGift {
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
    }
    m
}

fn three_player_main1(seed: u64) -> GameEngine {
    let mut engine = engine_at_start(seed, None);
    engine
        .state
        .players
        .push(tricerules_core::state::PlayerState::new(2, 20));
    while engine.state.turn_step != TurnStep::Main1 {
        let player = engine.state.priority_player_id();
        engine
            .apply_scenario_command(player, &pass())
            .expect("advance three-player turn");
    }
    engine
}

fn resolve_three_player_stack(e: &mut GameEngine) {
    for _ in 0..200 {
        if e.state.stack.is_empty() && e.state.pending_triggers.is_empty() {
            return;
        }
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass())
            .expect("three-player priority pass");
    }
    panic!("three-player stack did not settle");
}

// ============================================================================
// Family 01 canaries: Station Spacecraft
// ============================================================================

#[test]
fn q198_canary_station_simplest_suurok() {
    let mut e = engine(198_010_001);
    let top = put_on_top(&mut e, 0, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let card = cast_from_hand(
        &mut e,
        0,
        "suurok-class_science_vessel",
        mana_gift(0, 1, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand, "ETB draws one card");
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand.len(), opponent_hand_before);
    let before = e.characteristics(card).unwrap();
    assert!(before.has_type("Artifact") && before.has_type("Spacecraft"));
    assert!(!before.has_type("Creature"));
    assert_eq!((before.power, before.toughness), (None, None));
    assert!(!before.has_keyword(Keyword::Flying));

    let crew = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
    e.state.objects.get_mut(&crew).unwrap().summoning_sick = true;
    activate_station(&mut e, 0, card, 0, crew).expect("tap a 5-power creature for Station");
    assert!(e.state.objects[&crew].tapped, "the crew creature is tapped");
    assert!(
        !e.state.objects[&card].tapped,
        "Station does not tap its source"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "Station is a non-mana activated ability"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        charge_count(&e, card),
        5,
        "Station adds charge counters equal to the tapped creature's power"
    );
    let animated = e.characteristics(card).unwrap();
    assert!(animated.has_type("Creature"));
    assert_eq!((animated.power, animated.toughness), (Some(3), Some(2)));
    assert!(animated.has_keyword(Keyword::Flying));

    // The threshold abilities track the current charge counter count.
    e.state
        .objects
        .get_mut(&card)
        .unwrap()
        .set_counter(CounterKind::Charge, 4);
    let faded = e.characteristics(card).unwrap();
    assert!(!faded.has_type("Creature"));
    assert_eq!((faded.power, faded.toughness), (None, None));
    assert!(!faded.has_keyword(Keyword::Flying));
    e.state
        .objects
        .get_mut(&card)
        .unwrap()
        .set_counter(CounterKind::Charge, 5);
    assert!(e.characteristics(card).unwrap().has_type("Creature"));

    // Station uses the tapped creature's power as it resolves, including last-known power
    // after that creature leaves (CR 702.184a; 2026-10-07 ruling).
    let doomed_crew = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 3, 3);
    activate_station(&mut e, 0, card, 0, doomed_crew).expect("third Station activation");
    assert_eq!(e.state.stack.len(), 1);
    cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        mana_gift(0, 0, 0, 1, 0, 0),
        permanent_target(doomed_crew),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&doomed_crew].zone, Zone::Graveyard);
    assert_eq!(
        charge_count(&e, card),
        8,
        "the departed creature contributes its last known 3 power"
    );

    // A copy retains the printed Station ability but not counters or threshold state; the copy
    // can itself activate Station to acquire charge counters.
    e.state
        .objects
        .get_mut(&card)
        .unwrap()
        .set_counter(CounterKind::Charge, 5);
    assert!(e.characteristics(card).unwrap().has_type("Creature"));
    inject_card_into_hand(&mut e, 0, "cackling_counterpart");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            c: 1,
            ..Default::default()
        },
    );
    let copy_slot = hand_index_for_card(&e, 0, "cackling_counterpart");
    let cast_batch = e
        .apply_scenario_command(0, &cast_spell(copy_slot, permanent_target(card)))
        .expect("copy the animated Spacecraft");
    let _ = cast_batch;
    e.apply_scenario_command(0, &pass()).expect("priority pass");
    let resolved = e
        .apply_scenario_command(1, &pass())
        .expect("resolve copy spell");
    let token = token_created_events(&resolved)
        .first()
        .expect("one copied Spacecraft token")
        .object_id;
    assert!(e.state.objects[&token].is_token());
    assert_eq!(charge_count(&e, token), 0, "counters are not copied");
    let copied = e.characteristics(token).unwrap();
    assert!(copied.has_type("Artifact") && copied.has_type("Spacecraft"));
    assert!(!copied.has_type("Creature"));
    assert_eq!((copied.power, copied.toughness), (None, None));
    assert!(!copied.has_keyword(Keyword::Flying));
    resolve_entire_stack_two_player(&mut e);
    let copy_crew = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    activate_station(&mut e, 0, token, 0, copy_crew).expect("copied Station ability activates");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(charge_count(&e, token), 2);
}

#[test]
fn q198_canary_station_hardest_oberth() {
    let mut e = engine(198_010_002);
    let plains = inject_library_card(&mut e, 0, "plains");
    let forest = inject_library_card(&mut e, 0, "forest");
    let nonbasic_plains = inject_library_card(&mut e, 0, "canopy_vista");
    let opponent_plains = inject_library_card(&mut e, 1, "plains");
    let card = cast_from_hand(
        &mut e,
        0,
        "oberth-class_starship",
        mana_gift(1, 0, 0, 0, 0, 1),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{W}}"
    );
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("basic Plains search parks");
    assert_eq!(pending.deciding_player, 0);
    let candidates = pending.presentation.candidates.clone();
    assert!(candidates.contains(&plains), "basic Plains is offered");
    assert!(
        !candidates.contains(&forest),
        "non-Plains basic is excluded"
    );
    assert!(
        !candidates.contains(&nonbasic_plains),
        "nonbasic land with Plains subtype is not a basic Plains card"
    );
    assert!(
        !candidates.contains(&opponent_plains),
        "opponent library is not searched"
    );
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![plains]))
        .expect("choose the basic Plains");
    assert_eq!(e.state.objects[&plains].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&plains));
    assert_eq!(shuffle_log_count(&completion, 0), 1, "one shuffle");
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&forest].zone, Zone::Library);
    assert_eq!(e.state.objects[&nonbasic_plains].zone, Zone::Library);
    assert!(e.state.players[1].library.contains(&opponent_plains));

    let crew4 = inject_creature_with_stats(&mut e, 0, "hill_giant", 4, 4);
    activate_station(&mut e, 0, card, 0, crew4).expect("first Station activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(charge_count(&e, card), 4);
    assert!(!e.characteristics(card).unwrap().has_type("Creature"));
    let crew2 = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    activate_station(&mut e, 0, card, 0, crew2).expect("second Station activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(charge_count(&e, card), 6);
    let animated = e.characteristics(card).unwrap();
    assert!(animated.has_type("Creature"));
    assert_eq!((animated.power, animated.toughness), (Some(2), Some(2)));
    assert!(animated.has_keyword(Keyword::Flying));
}

// ============================================================================
// Family 02 canaries: Warp creatures
// ============================================================================

#[test]
fn q198_canary_warp_simplest_nova_hellkite() {
    let mut e = engine(198_020_001);
    let p0 = pid(&e, 0);
    let enemy = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let card = cast_from_hand(
        &mut e,
        0,
        "nova_hellkite",
        mana_gift(0, 0, 0, 2, 0, 3),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{R}}{{R}}"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(own)))
            .is_err(),
        "the entry trigger cannot target the controller's creature"
    );
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(land)))
            .is_err(),
        "the entry trigger requires a creature"
    );
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_targets(target_player(1)))
            .is_err(),
        "the entry trigger cannot target a player"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(enemy)))
        .expect("target opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enemy].damage, 1, "exactly 1 damage");
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(5)),
        "printed 4/5 body"
    );
    assert!(e.effective_has_keyword(card, Keyword::Flying));
    assert!(e.effective_has_keyword(card, Keyword::Haste));

    // A stale entry target fizzles without dealing damage.
    let mut stale = engine(198_020_011);
    let stale_target = inject_creature_with_stats(&mut stale, 1, "hill_giant", 4, 4);
    let survivor = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let _stale_kite = cast_from_hand(
        &mut stale,
        0,
        "nova_hellkite",
        mana_gift(0, 0, 0, 2, 0, 3),
        vec![],
    );
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(stale_target)))
        .expect("target");
    move_permanent_to_graveyard(&mut stale, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&stale_target].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&survivor].damage, 0);
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q198_canary_warp_hardest_weftstalker_ardent() {
    let mut e = engine(198_020_002);
    let card = cast_from_hand(
        &mut e,
        0,
        "weftstalker_ardent",
        mana_gift(0, 0, 0, 1, 0, 2),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(3)),
        "printed 2/3 body"
    );
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 20),
        "the source's own entry is not another creature or artifact"
    );

    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 19),
        "another controlled creature entering deals 1 to the opponent"
    );
}

// ============================================================================
// Family 03 canaries: split spells
// ============================================================================

#[test]
fn q198_canary_split_simplest_dead_gone() {
    let mut e = engine(198_030_001);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let card = cast_face_from_hand(
        &mut e,
        0,
        "dead_gone",
        0,
        mana_gift(0, 0, 0, 1, 0, 0),
        permanent_target(victim),
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].damage, 2, "Dead deals 2 damage");
    assert_eq!(
        (e.effective_power(victim), e.effective_toughness(victim)),
        (Some(4), Some(4))
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let bounce_target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card2 = cast_face_from_hand(
        &mut e,
        0,
        "dead_gone",
        1,
        mana_gift(0, 0, 0, 1, 0, 2),
        permanent_target(bounce_target),
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bounce_target].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&bounce_target));
    assert_eq!(e.state.objects[&card2].zone, Zone::Graveyard);
}

#[test]
fn q198_canary_split_hardest_spite_malice() {
    let mut e = engine(198_030_002);
    let target_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(bolt_slot, permanent_target(target_creature)),
    );
    let bolt = e.state.stack.last().expect("Lightning Bolt on stack").id;
    semantic::accepted(&mut e, 0, &pass());
    let spite = inject_card_into_hand(&mut e, 1, "spite_malice");
    give_mana(&mut e, 1, mana_gift(0, 1, 0, 0, 0, 3));
    let spite_slot = hand_index_for_card(&e, 1, "spite_malice");
    semantic::accepted(
        &mut e,
        1,
        &cast_spell_face(spite_slot, spell_target(bolt), 0),
    );
    assert_eq!(
        player_mana(&e, 1),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&target_creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&target_creature].damage, 0);
    assert_eq!(e.state.objects[&spite].zone, Zone::Graveyard);

    let mut m = engine(198_030_012);
    let prey = inject_creature_with_stats(&mut m, 1, "ornithopter", 0, 1);
    let card = cast_face_from_hand(
        &mut m,
        0,
        "spite_malice",
        1,
        mana_gift(0, 0, 1, 0, 0, 3),
        permanent_target(prey),
    );
    assert_eq!(
        player_mana(&m, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{B}}"
    );
    resolve_entire_stack_two_player(&mut m);
    assert_eq!(m.state.objects[&prey].zone, Zone::Graveyard);
    assert_eq!(m.state.objects[&card].zone, Zone::Graveyard);
}

// ============================================================================
// Family 01 additional actual-card scenarios: Station Spacecraft
// ============================================================================

#[test]
fn q198_class_f_shuttlecraft_mana_station_and_threshold() {
    let mut e = engine(198_011_001);
    let p0 = pid(&e, 0);
    let card = cast_from_hand(
        &mut e,
        0,
        "class-f_shuttlecraft",
        mana_gift(0, 0, 0, 0, 0, 3),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    let before = e.characteristics(card).unwrap();
    assert!(before.has_type("Artifact") && before.has_type("Spacecraft"));
    assert!(!before.has_type("Creature"));
    assert_eq!((before.power, before.toughness), (None, None));

    // All five printed colors are payable by the {T} mana ability.
    let options = [
        (0u32, (1u32, 0u32, 0u32, 0u32, 0u32, 0u32)),
        (1, (0, 1, 0, 0, 0, 0)),
        (2, (0, 0, 1, 0, 0, 0)),
        (3, (0, 0, 0, 1, 0, 0)),
        (4, (0, 0, 0, 0, 1, 0)),
    ];
    for (index, (option, expected_pool)) in options.into_iter().enumerate() {
        let mut m = engine(198_011_010 + index as u64);
        let shuttle = inject_permanent_on_battlefield(&mut m, 0, "class-f_shuttlecraft");
        let mut command = activate_ability_for(&m, shuttle, 0, vec![]);
        let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
            unreachable!();
        };
        activation.mana_option_index = option;
        m.apply_scenario_command(0, &command)
            .expect("activate {T}: Add one mana of any color");
        assert_eq!(player_mana(&m, 0), expected_pool, "option {option}");
        assert!(m.state.objects[&shuttle].tapped);
        assert!(m.state.stack.is_empty(), "the mana ability does not stack");
    }
    let mut foreign = engine(198_011_020);
    let foreign_card = inject_permanent_on_battlefield(&mut foreign, 0, "class-f_shuttlecraft");
    let foreign_before = player_mana(&foreign, 1);
    assert!(
        apply_ability(&mut foreign, 1, foreign_card, 0, vec![]).is_err(),
        "a foreign player cannot activate the mana ability"
    );
    assert_eq!(player_mana(&foreign, 1), foreign_before);

    // Station {6+}: tap a 6-power creature, animate as a 2/4 artifact creature with Flying,
    // Vigilance, then confirm Station remains activatable above the threshold.
    let crew = inject_creature_with_stats(&mut e, 0, "hill_giant", 6, 6);
    activate_station(&mut e, 0, card, 1, crew).expect("Station activation");
    assert!(e.state.objects[&crew].tapped);
    assert!(!e.state.objects[&card].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(charge_count(&e, card), 6);
    let animated = e.characteristics(card).unwrap();
    assert!(animated.has_type("Artifact") && animated.has_type("Creature"));
    assert_eq!((animated.power, animated.toughness), (Some(2), Some(4)));
    assert!(animated.has_keyword(Keyword::Flying));
    assert!(animated.has_keyword(Keyword::Vigilance));

    // Above the threshold the Station ability still activates and adds counters.
    e.state.objects.get_mut(&crew).unwrap().tapped = false;
    activate_station(&mut e, 0, card, 1, crew).expect("Station remains activatable above 6");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(charge_count(&e, card), 12);

    // Once animated, the source itself is excluded from "another creature you control".
    e.state.objects.get_mut(&crew).unwrap().tapped = false;
    let source_tapped = e.state.objects[&card].tapped;
    assert!(
        activate_station(&mut e, 0, card, 1, card).is_err(),
        "the Station source cannot tap itself as the other creature"
    );
    assert_eq!(e.state.objects[&card].tapped, source_tapped);
    assert_eq!(charge_count(&e, card), 12);

    // A rejected foreign/timed activation does not tap the crew.
    let foreign_crewed = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert!(activate_station(&mut e, 1, card, 1, foreign_crewed).is_err());
    assert!(!e.state.objects[&foreign_crewed].tapped);
    e.state.turn_step = TurnStep::Upkeep;
    assert!(activate_station(&mut e, 0, card, 1, crew).is_err());
    assert_eq!(charge_count(&e, card), 12);
    let _ = p0;
}

#[test]
fn q198_enterprise_nx01_entry_tap_stun_and_threshold() {
    let mut e = engine(198_011_101);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    e.state.objects.get_mut(&target).unwrap().tapped = true;
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = cast_from_hand(
        &mut e,
        0,
        "enterprise_nx-01",
        mana_gift(0, 1, 0, 0, 0, 3),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{U}}"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(own)))
            .is_err(),
        "the entry trigger rejects the controller's creature"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(target)))
        .expect("target an opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&target].tapped);
    assert_eq!(e.state.objects[&target].counter_count(CounterKind::Stun), 1);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    let before = e.characteristics(card).unwrap();
    assert!(!before.has_type("Creature"));
    assert_eq!((before.power, before.toughness), (None, None));

    // Station threshold 6+: tap a 6-power creature to animate as a 4/3 with Flying, Vigilance.
    let crew = inject_creature_with_stats(&mut e, 0, "hill_giant", 6, 6);
    activate_station(&mut e, 0, card, 0, crew).expect("Station activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(charge_count(&e, card), 6);
    let animated = e.characteristics(card).unwrap();
    assert!(animated.has_type("Creature"));
    assert_eq!((animated.power, animated.toughness), (Some(4), Some(3)));
    assert!(animated.has_keyword(Keyword::Flying));
    assert!(animated.has_keyword(Keyword::Vigilance));

    // The stun counter replaces the next untap and is removed instead.
    advance_to_next_upkeep(&mut e);
    assert!(e.state.objects[&target].tapped);
    assert_eq!(e.state.objects[&target].counter_count(CounterKind::Stun), 0);

    // Stale entry target fizzles without tapping or adding a stun counter.
    let mut stale = engine(198_011_102);
    let stale_target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let _stale_enterprise = cast_from_hand(
        &mut stale,
        0,
        "enterprise_nx-01",
        mana_gift(0, 1, 0, 0, 0, 3),
        vec![],
    );
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(stale_target)))
        .expect("target");
    move_permanent_to_graveyard(&mut stale, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&stale_target].zone, Zone::Graveyard);
    assert_eq!(
        stale.state.objects[&stale_target].counter_count(CounterKind::Stun),
        0
    );
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q198_station_shared_activation_validation() {
    for (index, card_id) in [
        "class-f_shuttlecraft",
        "enterprise_nx-01",
        "suurok-class_science_vessel",
        "oberth-class_starship",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(198_012_000 + index as u64);
        let station = inject_permanent_on_battlefield(&mut e, 0, card_id);
        let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let ability = station_ability_index(card_id);

        // Opponent creature selection, source selection, foreign activation, and tapped crew
        // selection are rejected without tapping anything or adding counters.
        assert!(
            activate_station(&mut e, 0, station, ability, enemy).is_err(),
            "{card_id}: opponent creature cannot pay Station"
        );
        assert!(
            activate_station(&mut e, 0, station, ability, station).is_err(),
            "{card_id}: source cannot pay Station"
        );
        e.state.objects.get_mut(&own).unwrap().tapped = true;
        assert!(
            activate_station(&mut e, 0, station, ability, own).is_err(),
            "{card_id}: tapped creature cannot pay Station"
        );
        e.state.objects.get_mut(&own).unwrap().tapped = false;
        assert!(
            activate_station(&mut e, 1, station, ability, own).is_err(),
            "{card_id}: foreign player cannot activate Station"
        );
        assert_eq!(charge_count(&e, station), 0, "{card_id}: no counters yet");

        // Sorcery-speed only (CR 702.184a).
        e.state.turn_step = TurnStep::Upkeep;
        assert!(
            activate_station(&mut e, 0, station, ability, own).is_err(),
            "{card_id}: Station is sorcery-speed only"
        );
        e.state.turn_step = TurnStep::Main1;

        // A summoning-sick untapped creature still pays the separate tap cost.
        e.state.objects.get_mut(&own).unwrap().summoning_sick = true;
        activate_station(&mut e, 0, station, ability, own)
            .unwrap_or_else(|error| panic!("{card_id}: valid Station activation: {error:?}"));
        assert!(e.state.objects[&own].tapped);
        assert!(!e.state.objects[&station].tapped);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(charge_count(&e, station), 2, "{card_id}: power 2");
    }
}

// ============================================================================
// Family 02 additional actual-card scenarios: Warp creatures
// ============================================================================

#[test]
fn q198_mechanozoa_taps_stuns_artifact_or_creature() {
    let mut e = engine(198_021_001);
    let p0 = pid(&e, 0);
    let enemy_artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let enemy_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let card = cast_from_hand(&mut e, 0, "mechanozoa", mana_gift(0, 2, 0, 0, 0, 4), vec![]);
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{4}}{{U}}{{U}}"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    for rejected in [own_creature, own_artifact, enemy_land] {
        assert!(
            e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(rejected)))
                .is_err(),
            "only an opponent's artifact or creature is legal"
        );
    }
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_targets(target_player(1)))
            .is_err(),
        "a player is not an artifact or creature"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(
        p0,
        &choose_trigger_targets(permanent_target(enemy_artifact)),
    )
    .expect("target opponent's artifact");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&enemy_artifact].tapped);
    assert_eq!(
        e.state.objects[&enemy_artifact].counter_count(CounterKind::Stun),
        1,
        "an artifact is a legal target for the stun counter too"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(5))
    );

    // Creature target, already tapped, receives a stun counter and skips its next untap.
    let mut creature_case = engine(198_021_011);
    let tapped = inject_creature_with_stats(&mut creature_case, 1, "hill_giant", 3, 3);
    creature_case.state.objects.get_mut(&tapped).unwrap().tapped = true;
    let _m = cast_from_hand(
        &mut creature_case,
        0,
        "mechanozoa",
        mana_gift(0, 2, 0, 0, 0, 4),
        vec![],
    );
    pass_both_players(&mut creature_case);
    creature_case
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(tapped)))
        .expect("target opponent's creature");
    resolve_entire_stack_two_player(&mut creature_case);
    assert!(creature_case.state.objects[&tapped].tapped);
    assert_eq!(
        creature_case.state.objects[&tapped].counter_count(CounterKind::Stun),
        1
    );
    advance_to_next_upkeep(&mut creature_case);
    assert!(creature_case.state.objects[&tapped].tapped);
    assert_eq!(
        creature_case.state.objects[&tapped].counter_count(CounterKind::Stun),
        0
    );

    // Stale target fizzles.
    let mut stale = engine(198_021_012);
    let stale_target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let _stale_mech = cast_from_hand(
        &mut stale,
        0,
        "mechanozoa",
        mana_gift(0, 2, 0, 0, 0, 4),
        vec![],
    );
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(stale_target)))
        .expect("target");
    move_permanent_to_graveyard(&mut stale, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&stale_target].zone, Zone::Graveyard);
    assert_eq!(
        stale.state.objects[&stale_target].counter_count(CounterKind::Stun),
        0
    );
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q198_memorial_team_leader_during_turn_anthem_and_warp() {
    let mut e = engine(198_021_101);
    let p0 = pid(&e, 0);
    let card = cast_from_hand(
        &mut e,
        0,
        "memorial_team_leader",
        mana_gift(0, 0, 0, 1, 0, 3),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(3)),
        "printed 4/3 body"
    );
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(2)),
        "other controlled creatures get +1/+0 during your turn"
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(3)),
        "the source does not pump itself"
    );
    assert_eq!(
        (e.effective_power(enemy), e.effective_toughness(enemy)),
        (Some(2), Some(2)),
        "opponent creatures are unaffected"
    );

    let p1 = pid(&e, 1);
    end_active_turn(&mut e, p0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), p1);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "the anthem is off during the opponent's turn"
    );
    end_active_turn(&mut e, p1);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), p0);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(2)),
        "the anthem returns during the controller's next turn"
    );
    move_permanent_to_graveyard(&mut e, 0, card);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "the anthem ends when its source leaves the battlefield"
    );
}

#[test]
fn q198_weftstalker_ardent_entry_trigger_scope_and_warp() {
    let mut e = engine(198_021_201);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let card = cast_from_hand(
        &mut e,
        0,
        "weftstalker_ardent",
        mana_gift(0, 0, 0, 1, 0, 2),
        vec![],
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(2), Some(3))
    );
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 20),
        "the source's own entry does not trigger itself"
    );

    // A controlled land entering does not match creature or artifact.
    let island_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| e.state.objects[oid].card_id == "island")
        .expect("opening island");
    e.apply_scenario_command(0, &play_land(island_slot))
        .expect("play an island");
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Another controlled creature triggers the 1 damage to each opponent.
    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 19),
        "another controlled creature triggers"
    );

    // Another controlled artifact triggers the same ability.
    cast_from_hand(
        &mut e,
        0,
        "short_sword",
        mana_gift(0, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 18),
        "another controlled artifact triggers"
    );

    // An opponent's creature entering does not trigger the controller's Weftstalker.
    end_active_turn(&mut e, p0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), p1);
    cast_from_hand(
        &mut e,
        1,
        "grizzly_bears",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 18),
        "opponent permanents do not trigger this creature"
    );

    // Three-player scope: each opponent is dealt 1 damage.
    let mut multi = three_player_main1(198_021_211);
    let weft = cast_from_hand(
        &mut multi,
        0,
        "weftstalker_ardent",
        mana_gift(0, 0, 0, 1, 0, 2),
        vec![],
    );
    resolve_three_player_stack(&mut multi);
    assert_eq!(multi.state.objects[&weft].zone, Zone::Battlefield);
    inject_card_into_hand(&mut multi, 0, "grizzly_bears");
    give_mana(&mut multi, 0, mana_gift(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&multi, 0, "grizzly_bears");
    multi
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast another creature");
    resolve_three_player_stack(&mut multi);
    assert_eq!(multi.state.players[0].life, 20);
    assert_eq!(multi.state.players[1].life, 19, "first opponent loses 1");
    assert_eq!(multi.state.players[2].life, 19, "second opponent loses 1");
}

#[test]
fn q198_warp_costs_lifecycle_and_delayed_exile() {
    let cases = [
        (
            "nova_hellkite",
            mana_gift(0, 0, 0, 1, 0, 2),
            mana_gift(0, 0, 0, 2, 0, 3),
            true,
        ),
        (
            "mechanozoa",
            mana_gift(0, 1, 0, 0, 0, 2),
            mana_gift(0, 2, 0, 0, 0, 4),
            true,
        ),
        (
            "memorial_team_leader",
            mana_gift(0, 0, 0, 1, 0, 1),
            mana_gift(0, 0, 0, 1, 0, 3),
            false,
        ),
        (
            "weftstalker_ardent",
            mana_gift(0, 0, 0, 1, 0, 0),
            mana_gift(0, 0, 0, 1, 0, 2),
            false,
        ),
    ];
    for (index, (id, warp_cost, normal_cost, targeted)) in cases.into_iter().enumerate() {
        let mut e = engine(198_022_000 + index as u64);
        let target = targeted.then(|| inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4));
        let card = cast_with_method(&mut e, 0, id, warp_cost, CastMethod::Warp, vec![]);
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed Warp cost"
        );
        if let Some(target) = target {
            pass_both_players(&mut e);
            assert_eq!(e.state.pending_triggers.len(), 1, "{id}: entry trigger");
            e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
                .expect("choose the entry trigger target");
        }
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{id}: Warp cast resolves"
        );

        // CR 702.185: the delayed trigger exiles the creature at the beginning of the next end
        // step and grants its owner permission to cast it from exile on a later turn.
        e.state.turn_step = TurnStep::Main2;
        pass_both_players(&mut e);
        assert!(!e.state.stack.is_empty(), "{id}: end-step Warp trigger");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Exile,
            "{id}: warped permanent is exiled at the next end step"
        );
        let permission_id = e
            .state
            .active_exile_play_permissions
            .iter()
            .find(|permission| permission.object_id == card)
            .unwrap_or_else(|| panic!("{id}: later-turn cast permission"))
            .group_id;

        let p0 = pid(&e, 0);
        e.state.turn_instance += 1;
        e.state.turn_step = TurnStep::Main1;
        e.state.priority_idx = 0;
        give_mana(&mut e, p0, normal_cost);
        let generation = e.state.zone_change_generation[&card];
        let command = RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                source: Some(exile_cast_source(card, generation)),
                cast_method: CastMethod::Normal as i32,
                casting_permission_id: Some(permission_id),
                ..Default::default()
            })),
        };
        e.apply_scenario_command(p0, &command)
            .unwrap_or_else(|error| panic!("{id}: recast from exile: {error:?}"));
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{id}: normal printed cost paid on later-turn recast"
        );
        if let Some(target) = target {
            pass_both_players(&mut e);
            if !e.state.pending_triggers.is_empty() {
                e.apply_scenario_command(0, &choose_trigger_targets(permanent_target(target)))
                    .expect("choose the recast entry trigger target");
            }
        }
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.state.active_exile_play_permissions.is_empty(),
            "{id}: permission consumed"
        );
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{id}: recast from exile resolves onto the battlefield"
        );
    }
}

#[test]
fn q198_warp_cards_reject_underfunded_warp_costs_atomically() {
    let cases = [
        ("nova_hellkite", mana_gift(0, 0, 0, 1, 0, 2)),
        ("mechanozoa", mana_gift(0, 1, 0, 0, 0, 2)),
        ("memorial_team_leader", mana_gift(0, 0, 0, 1, 0, 1)),
        ("weftstalker_ardent", mana_gift(0, 0, 0, 1, 0, 0)),
    ];
    for (index, (id, warp_cost)) in cases.into_iter().enumerate() {
        let mut e = engine(198_022_100 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, id);
        let short = underfunded(warp_cost);
        give_mana(&mut e, 0, short);
        let before_pool = player_mana(&e, 0);
        let before_hand = e.state.players[0].hand.clone();
        let slot = hand_index_for_card(&e, 0, id);
        let command = RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Warp as i32,
                source: Some(hand_cast_source(slot)),
                ..Default::default()
            })),
        };
        let error = e
            .apply_scenario_command(0, &command)
            .expect_err("underfunded Warp cast must be rejected");
        assert!(
            matches!(error, tricerules_core::EngineError::Illegal(_)),
            "{id}: {error:?}"
        );
        assert_eq!(
            player_mana(&e, 0),
            before_pool,
            "{id}: rejected cast spends nothing"
        );
        assert_eq!(
            e.state.players[0].hand, before_hand,
            "{id}: card stays in hand"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }
}

// ============================================================================
// Family 03 additional actual-card scenarios: split spells
// ============================================================================

#[test]
fn q198_dead_gone_damage_bounce_and_rejections() {
    // Dead: any creature target, exact 2 damage, noncreature/player/land rejection, stale fizzle.
    let mut e = engine(198_031_001);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = cast_face_from_hand(
        &mut e,
        0,
        "dead_gone",
        0,
        mana_gift(0, 0, 0, 1, 0, 0),
        permanent_target(victim),
    );
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{R}} for Dead"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].damage, 2);
    assert_eq!(e.state.objects[&own].damage, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Target validation rejects a land, an artifact, and a player.
    for bad_kind in 0..3 {
        let mut m = engine(198_031_010 + bad_kind as u64);
        let land = inject_permanent_on_battlefield(&mut m, 1, "forest");
        let artifact = inject_permanent_on_battlefield(&mut m, 1, "short_sword");
        let bad = match bad_kind {
            0 => permanent_target(land),
            1 => permanent_target(artifact),
            _ => target_player(pid(&m, 1)),
        };
        inject_card_into_hand(&mut m, 0, "dead_gone");
        give_mana(&mut m, 0, mana_gift(0, 0, 0, 1, 0, 0));
        let slot = hand_index_for_card(&m, 0, "dead_gone");
        assert!(
            m.apply_scenario_command(0, &cast_spell_face(slot, bad, 0))
                .is_err(),
            "Dead requires a creature target"
        );
        assert_eq!(player_mana(&m, 0), (0, 0, 0, 1, 0, 0));
        assert_eq!(
            m.state.objects[&m.state.players[0].hand[slot]].zone,
            Zone::Hand
        );
    }

    // Stale target fizzles: the target is gone before resolution.
    let mut stale = engine(198_031_011);
    let doomed = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    cast_face_from_hand(
        &mut stale,
        0,
        "dead_gone",
        0,
        mana_gift(0, 0, 0, 1, 0, 0),
        permanent_target(doomed),
    );
    move_permanent_to_graveyard(&mut stale, 1, doomed);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&doomed].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&bystander].damage, 0);
    assert!(stale.state.stack.is_empty());

    // Gone: return target creature you don't control to its owner's hand.
    let mut bounce = engine(198_031_020);
    let own_creature = inject_creature_with_stats(&mut bounce, 0, "grizzly_bears", 2, 2);
    let enemy_creature = inject_creature_with_stats(&mut bounce, 1, "hill_giant", 4, 4);
    let card = cast_face_from_hand(
        &mut bounce,
        0,
        "dead_gone",
        1,
        mana_gift(0, 0, 0, 1, 0, 2),
        permanent_target(enemy_creature),
    );
    assert_eq!(
        player_mana(&bounce, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{R}} for Gone"
    );
    resolve_entire_stack_two_player(&mut bounce);
    assert_eq!(bounce.state.objects[&enemy_creature].zone, Zone::Hand);
    assert!(bounce.state.players[1].hand.contains(&enemy_creature));
    assert!(!bounce.state.players[0].hand.contains(&enemy_creature));
    assert_eq!(bounce.state.objects[&own_creature].zone, Zone::Battlefield);
    assert_eq!(bounce.state.objects[&card].zone, Zone::Graveyard);

    // Own creature, land, artifact, and player are not legal Gone targets.
    for bad_kind in 0..4 {
        let mut m = engine(198_031_030 + bad_kind as u64);
        let own = inject_creature_with_stats(&mut m, 0, "grizzly_bears", 2, 2);
        let land = inject_permanent_on_battlefield(&mut m, 1, "forest");
        let artifact = inject_permanent_on_battlefield(&mut m, 1, "short_sword");
        let target = match bad_kind {
            0 => permanent_target(own),
            1 => permanent_target(land),
            2 => permanent_target(artifact),
            _ => target_player(pid(&m, 1)),
        };
        inject_card_into_hand(&mut m, 0, "dead_gone");
        give_mana(&mut m, 0, mana_gift(0, 0, 0, 1, 0, 2));
        let slot = hand_index_for_card(&m, 0, "dead_gone");
        assert!(
            m.apply_scenario_command(0, &cast_spell_face(slot, target, 1))
                .is_err(),
            "Gone requires a creature you don't control"
        );
        assert_eq!(player_mana(&m, 0), (0, 0, 0, 1, 0, 2));
        assert_eq!(
            m.state.objects[&m.state.players[0].hand[slot]].zone,
            Zone::Hand
        );
    }

    // A foreign-owned creature controlled by the opponent returns to its owner's hand.
    let mut foreign = engine(198_031_040);
    let foreign_creature =
        inject_creature_under_foreign_control(&mut foreign, 0, 1, "grizzly_bears");
    cast_face_from_hand(
        &mut foreign,
        0,
        "dead_gone",
        1,
        mana_gift(0, 0, 0, 1, 0, 2),
        permanent_target(foreign_creature),
    );
    resolve_entire_stack_two_player(&mut foreign);
    assert_eq!(foreign.state.objects[&foreign_creature].zone, Zone::Hand);
    assert!(foreign.state.players[0].hand.contains(&foreign_creature));
    assert!(!foreign.state.players[1].hand.contains(&foreign_creature));

    // Stale target fizzle: the target leaves before resolution and is not returned.
    let mut stale_bounce = engine(198_031_041);
    let stale_target = inject_creature_with_stats(&mut stale_bounce, 1, "grizzly_bears", 2, 2);
    cast_face_from_hand(
        &mut stale_bounce,
        0,
        "dead_gone",
        1,
        mana_gift(0, 0, 0, 1, 0, 2),
        permanent_target(stale_target),
    );
    move_permanent_to_graveyard(&mut stale_bounce, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale_bounce);
    assert_eq!(
        stale_bounce.state.objects[&stale_target].zone,
        Zone::Graveyard
    );
    assert!(!stale_bounce.state.players[1].hand.contains(&stale_target));
    assert!(stale_bounce.state.stack.is_empty());
}

#[test]
fn q198_status_statue_pump_deathtouch_and_destroy_targets() {
    // Status: both hybrid payments, +1/+1 and deathtouch until cleanup.
    for (index, payment) in [mana_gift(0, 0, 1, 0, 0, 0), mana_gift(0, 0, 0, 0, 1, 0)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(198_031_101 + index as u64);
        let p0 = pid(&e, 0);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let card = cast_face_from_hand(
            &mut e,
            0,
            "status_statue",
            0,
            payment,
            permanent_target(target),
        );
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "exact hybrid {{B/G}} paid"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (Some(3), Some(3)),
            "target gets +1/+1"
        );
        assert!(e.effective_has_keyword(target, Keyword::Deathtouch));
        assert_eq!(
            (e.effective_power(other), e.effective_toughness(other)),
            (Some(2), Some(2)),
            "other creatures are unchanged"
        );
        assert!(!e.effective_has_keyword(other, Keyword::Deathtouch));
        end_active_turn(&mut e, p0);
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (Some(2), Some(2)),
            "+1/+1 expires during cleanup"
        );
        assert!(!e.effective_has_keyword(target, Keyword::Deathtouch));
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }

    // Status target validation and stale fizzle.
    for bad_kind in 0..3 {
        let mut m = engine(198_031_120 + bad_kind as u64);
        let land = inject_permanent_on_battlefield(&mut m, 1, "forest");
        let artifact = inject_permanent_on_battlefield(&mut m, 1, "short_sword");
        let target = match bad_kind {
            0 => permanent_target(land),
            1 => permanent_target(artifact),
            _ => target_player(pid(&m, 1)),
        };
        inject_card_into_hand(&mut m, 0, "status_statue");
        give_mana(&mut m, 0, mana_gift(0, 0, 1, 0, 0, 0));
        let slot = hand_index_for_card(&m, 0, "status_statue");
        assert!(
            m.apply_scenario_command(0, &cast_spell_face(slot, target, 0))
                .is_err(),
            "Status requires a creature target"
        );
        assert_eq!(player_mana(&m, 0), (0, 0, 1, 0, 0, 0));
        assert_eq!(
            m.state.objects[&m.state.players[0].hand[slot]].zone,
            Zone::Hand
        );
    }
    let mut stale = engine(198_031_122);
    let doomed = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    cast_face_from_hand(
        &mut stale,
        0,
        "status_statue",
        0,
        mana_gift(0, 0, 1, 0, 0, 0),
        permanent_target(doomed),
    );
    move_permanent_to_graveyard(&mut stale, 1, doomed);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&doomed].zone, Zone::Graveyard);
    assert!(stale.state.stack.is_empty());

    // Statue: destroy target artifact, creature, or enchantment for {2}{B}{G}.
    for (index, (card_id, card_type)) in [
        ("short_sword", "artifact"),
        ("grizzly_bears", "creature"),
        ("seal_of_fire", "enchantment"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(198_031_200 + index as u64);
        let victim = if card_type == "creature" {
            inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2)
        } else {
            inject_permanent_on_battlefield(&mut e, 1, card_id)
        };
        let bystander = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        let card = cast_face_from_hand(
            &mut e,
            0,
            "status_statue",
            1,
            mana_gift(0, 0, 1, 0, 1, 2),
            permanent_target(victim),
        );
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "exact {{2}}{{B}}{{G}}"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&victim].zone,
            Zone::Graveyard,
            "{card_type} is destroyed"
        );
        assert!(e.state.players[1].graveyard.contains(&victim));
        assert_eq!(
            e.state.objects[&bystander].zone,
            Zone::Battlefield,
            "bystander unaffected"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }

    // Statue rejects a land and a player, and a stale target fizzles.
    let mut land_case = engine(198_031_220);
    let land = inject_permanent_on_battlefield(&mut land_case, 1, "forest");
    inject_card_into_hand(&mut land_case, 0, "status_statue");
    give_mana(&mut land_case, 0, mana_gift(0, 0, 1, 0, 1, 2));
    let slot = hand_index_for_card(&land_case, 0, "status_statue");
    assert!(
        land_case
            .apply_scenario_command(0, &cast_spell_face(slot, permanent_target(land), 1))
            .is_err(),
        "a land is not artifact, creature, or enchantment"
    );
    assert_eq!(player_mana(&land_case, 0), (0, 0, 1, 0, 1, 2));
    let mut player_case = engine(198_031_221);
    inject_card_into_hand(&mut player_case, 0, "status_statue");
    give_mana(&mut player_case, 0, mana_gift(0, 0, 1, 0, 1, 2));
    let slot = hand_index_for_card(&player_case, 0, "status_statue");
    assert!(
        player_case
            .apply_scenario_command(0, &cast_spell_face(slot, target_player(1), 1))
            .is_err(),
        "a player is not a permanent target"
    );
    let mut stale_statue = engine(198_031_222);
    let doomed_artifact = inject_permanent_on_battlefield(&mut stale_statue, 1, "short_sword");
    let bystander = inject_permanent_on_battlefield(&mut stale_statue, 1, "seal_of_fire");
    cast_face_from_hand(
        &mut stale_statue,
        0,
        "status_statue",
        1,
        mana_gift(0, 0, 1, 0, 1, 2),
        permanent_target(doomed_artifact),
    );
    move_permanent_to_graveyard(&mut stale_statue, 1, doomed_artifact);
    resolve_entire_stack_two_player(&mut stale_statue);
    assert_eq!(
        stale_statue.state.objects[&doomed_artifact].zone,
        Zone::Graveyard
    );
    assert_eq!(
        stale_statue.state.objects[&bystander].zone,
        Zone::Battlefield
    );
    assert!(stale_statue.state.stack.is_empty());
}

#[test]
fn q198_spite_malice_counter_noncreature_and_unregenerable_nonblack() {
    // Spite rejects a creature spell target atomically.
    let mut creature_spell = engine(198_031_301);
    inject_card_into_hand(&mut creature_spell, 0, "grizzly_bears");
    give_mana(&mut creature_spell, 0, mana_gift(0, 0, 0, 0, 1, 1));
    let bears_slot = hand_index_for_card(&creature_spell, 0, "grizzly_bears");
    semantic::accepted(&mut creature_spell, 0, &cast_spell(bears_slot, vec![]));
    let bears_spell = creature_spell
        .state
        .stack
        .last()
        .expect("creature spell on stack")
        .id;
    semantic::accepted(&mut creature_spell, 0, &pass());
    let spite_card = inject_card_into_hand(&mut creature_spell, 1, "spite_malice");
    give_mana(&mut creature_spell, 1, mana_gift(0, 1, 0, 0, 0, 3));
    let spite_slot = hand_index_for_card(&creature_spell, 1, "spite_malice");
    assert!(
        creature_spell
            .apply_scenario_command(
                1,
                &cast_spell_face(spite_slot, spell_target(bears_spell), 0)
            )
            .is_err(),
        "Spite may only target a noncreature spell"
    );
    assert_eq!(player_mana(&creature_spell, 1), (0, 1, 0, 0, 0, 3));
    assert_eq!(creature_spell.state.objects[&spite_card].zone, Zone::Hand);

    // Stale counter target fizzles: Counterspell removes the Bolt first.
    let mut stale = engine(198_031_302);
    let bolt_target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut stale, 0, "lightning_bolt");
    give_mana(&mut stale, 0, mana_gift(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&stale, 0, "lightning_bolt");
    semantic::accepted(
        &mut stale,
        0,
        &cast_spell(bolt_slot, permanent_target(bolt_target)),
    );
    let bolt = stale.state.stack.last().expect("Bolt on stack").id;
    semantic::accepted(&mut stale, 0, &pass());
    let spite = inject_card_into_hand(&mut stale, 1, "spite_malice");
    give_mana(&mut stale, 1, mana_gift(0, 1, 0, 0, 0, 3));
    let spite_slot = hand_index_for_card(&stale, 1, "spite_malice");
    semantic::accepted(
        &mut stale,
        1,
        &cast_spell_face(spite_slot, spell_target(bolt), 0),
    );
    semantic::accepted(&mut stale, 1, &pass());
    inject_card_into_hand(&mut stale, 0, "counterspell");
    give_mana(&mut stale, 0, mana_gift(0, 2, 0, 0, 0, 0));
    let cs_slot = hand_index_for_card(&stale, 0, "counterspell");
    semantic::accepted(&mut stale, 0, &cast_spell(cs_slot, spell_target(bolt)));
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&spite].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&bolt_target].zone, Zone::Battlefield);
    assert_eq!(stale.state.objects[&bolt_target].damage, 0);
    assert_eq!(stale.state.players[1].life, 20);
    assert!(stale.state.stack.is_empty());

    // Malice: nonblack target, nonblack includes colorless, and regeneration cannot save it.
    let mut malice = engine(198_031_311);
    let green = inject_creature_with_stats(&mut malice, 1, "grizzly_bears", 2, 2);
    let card = cast_face_from_hand(
        &mut malice,
        0,
        "spite_malice",
        1,
        mana_gift(0, 0, 1, 0, 0, 3),
        permanent_target(green),
    );
    assert_eq!(
        player_mana(&malice, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}}{{B}}"
    );
    resolve_entire_stack_two_player(&mut malice);
    assert_eq!(malice.state.objects[&green].zone, Zone::Graveyard);
    assert_eq!(malice.state.objects[&card].zone, Zone::Graveyard);

    let mut color_scope = engine(198_031_312);
    let colorless = inject_creature_with_stats(&mut color_scope, 1, "ornithopter", 0, 1);
    let black_creature = inject_creature_with_stats(&mut color_scope, 1, "black_knight", 2, 2);
    for bad_kind in 0..4 {
        let mut m = engine(198_031_320 + bad_kind as u64);
        let black = inject_creature_with_stats(&mut m, 1, "black_knight", 2, 2);
        let land = inject_permanent_on_battlefield(&mut m, 1, "forest");
        let artifact = inject_permanent_on_battlefield(&mut m, 1, "short_sword");
        let target = match bad_kind {
            0 => permanent_target(black),
            1 => permanent_target(land),
            2 => permanent_target(artifact),
            _ => target_player(pid(&m, 1)),
        };
        inject_card_into_hand(&mut m, 0, "spite_malice");
        give_mana(&mut m, 0, mana_gift(0, 0, 1, 0, 0, 3));
        let slot = hand_index_for_card(&m, 0, "spite_malice");
        assert!(
            m.apply_scenario_command(0, &cast_spell_face(slot, target, 1))
                .is_err(),
            "Malice requires a nonblack creature target"
        );
        assert_eq!(player_mana(&m, 0), (0, 0, 1, 0, 0, 3));
        assert_eq!(
            m.state.objects[&m.state.players[0].hand[slot]].zone,
            Zone::Hand
        );
    }
    cast_face_from_hand(
        &mut color_scope,
        0,
        "spite_malice",
        1,
        mana_gift(0, 0, 1, 0, 0, 3),
        permanent_target(colorless),
    );
    resolve_entire_stack_two_player(&mut color_scope);
    assert_eq!(
        color_scope.state.objects[&colorless].zone,
        Zone::Graveyard,
        "colorless is nonblack"
    );
    assert_eq!(
        color_scope.state.objects[&black_creature].zone,
        Zone::Battlefield
    );

    // A regeneration shield does not save the creature from "can't be regenerated".
    let mut regen = engine(198_031_330);
    let troll = inject_creature_with_stats(&mut regen, 0, "cudgel_troll", 4, 3);
    give_mana(&mut regen, 0, mana_gift(0, 0, 0, 0, 1, 0));
    apply_ability(&mut regen, 0, troll, 0, vec![]).expect("activate Regenerate");
    resolve_entire_stack_two_player(&mut regen);
    assert_eq!(regen.state.objects[&troll].regeneration_shields, 1);
    cast_face_from_hand(
        &mut regen,
        0,
        "spite_malice",
        1,
        mana_gift(0, 0, 1, 0, 0, 3),
        permanent_target(troll),
    );
    resolve_entire_stack_two_player(&mut regen);
    assert_eq!(
        regen.state.objects[&troll].zone,
        Zone::Graveyard,
        "Malice's destruction cannot be regenerated"
    );

    // Stale Malice target fizzles.
    let mut stale_malice = engine(198_031_331);
    let doomed = inject_creature_with_stats(&mut stale_malice, 1, "grizzly_bears", 2, 2);
    cast_face_from_hand(
        &mut stale_malice,
        0,
        "spite_malice",
        1,
        mana_gift(0, 0, 1, 0, 0, 3),
        permanent_target(doomed),
    );
    move_permanent_to_graveyard(&mut stale_malice, 1, doomed);
    resolve_entire_stack_two_player(&mut stale_malice);
    assert_eq!(stale_malice.state.objects[&doomed].zone, Zone::Graveyard);
    assert!(stale_malice.state.stack.is_empty());
}

// ============================================================================
// Shared cast-cost rejection matrix
// ============================================================================

#[test]
fn q198_all_cards_reject_underfunded_casts_atomically() {
    let normal_cases = [
        ("class-f_shuttlecraft", mana_gift(0, 0, 0, 0, 0, 3)),
        ("enterprise_nx-01", mana_gift(0, 1, 0, 0, 0, 3)),
        ("suurok-class_science_vessel", mana_gift(0, 1, 0, 0, 0, 2)),
        ("oberth-class_starship", mana_gift(1, 0, 0, 0, 0, 1)),
        ("nova_hellkite", mana_gift(0, 0, 0, 2, 0, 3)),
        ("mechanozoa", mana_gift(0, 2, 0, 0, 0, 4)),
        ("memorial_team_leader", mana_gift(0, 0, 0, 1, 0, 3)),
        ("weftstalker_ardent", mana_gift(0, 0, 0, 1, 0, 2)),
    ];
    for (index, (id, cost)) in normal_cases.into_iter().enumerate() {
        let mut e = engine(198_040_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, id);
        let short = underfunded(cost);
        give_mana(&mut e, 0, short);
        let before_pool = player_mana(&e, 0);
        let before_hand = e.state.players[0].hand.clone();
        let slot = hand_index_for_card(&e, 0, id);
        let error = e
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect_err("the printed cost must be paid in full");
        assert!(
            matches!(error, tricerules_core::EngineError::Illegal(_)),
            "{id}: {error:?}"
        );
        assert_eq!(player_mana(&e, 0), before_pool, "{id}: no mana spent");
        assert_eq!(
            e.state.players[0].hand, before_hand,
            "{id}: card stays in hand"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }

    let split_cases: [(&str, u32, ManaGift); 6] = [
        ("dead_gone", 0, mana_gift(0, 0, 0, 1, 0, 0)),
        ("dead_gone", 1, mana_gift(0, 0, 0, 1, 0, 2)),
        ("status_statue", 0, mana_gift(0, 0, 1, 0, 0, 0)),
        ("status_statue", 1, mana_gift(0, 0, 1, 0, 1, 2)),
        ("spite_malice", 1, mana_gift(0, 0, 1, 0, 0, 3)),
        ("spite_malice", 0, mana_gift(0, 1, 0, 0, 0, 3)),
    ];
    for (index, (id, face_index, cost)) in split_cases.into_iter().enumerate() {
        if id == "spite_malice" && face_index == 0 {
            let mut e = engine(198_041_000 + index as u64);
            let bolt_target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
            inject_card_into_hand(&mut e, 0, "lightning_bolt");
            give_mana(&mut e, 0, mana_gift(0, 0, 0, 1, 0, 0));
            let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
            semantic::accepted(
                &mut e,
                0,
                &cast_spell(bolt_slot, permanent_target(bolt_target)),
            );
            let bolt = e.state.stack.last().expect("Bolt on stack").id;
            semantic::accepted(&mut e, 0, &pass());
            let card = inject_card_into_hand(&mut e, 1, "spite_malice");
            let short = underfunded(cost);
            give_mana(&mut e, 1, short);
            let before_pool = player_mana(&e, 1);
            let before_hand = e.state.players[1].hand.clone();
            let slot = hand_index_for_card(&e, 1, "spite_malice");
            let error = e
                .apply_scenario_command(1, &cast_spell_face(slot, spell_target(bolt), 0))
                .expect_err("underfunded Spite must be rejected");
            assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
            assert_eq!(player_mana(&e, 1), before_pool);
            assert_eq!(e.state.players[1].hand, before_hand);
            assert_eq!(e.state.objects[&card].zone, Zone::Hand);
            assert!(e.state.stack.iter().any(|item| item.id == bolt));
            continue;
        }
        let mut e = engine(198_041_010 + index as u64);
        let target = if id == "status_statue" && face_index == 1 {
            inject_permanent_on_battlefield(&mut e, 1, "short_sword")
        } else {
            inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2)
        };
        let card = inject_card_into_hand(&mut e, 0, id);
        let short = underfunded(cost);
        give_mana(&mut e, 0, short);
        let before_pool = player_mana(&e, 0);
        let before_hand = e.state.players[0].hand.clone();
        let slot = hand_index_for_card(&e, 0, id);
        let error = e
            .apply_scenario_command(
                0,
                &cast_spell_face(slot, permanent_target(target), face_index),
            )
            .expect_err("underfunded split face must be rejected");
        assert!(
            matches!(error, tricerules_core::EngineError::Illegal(_)),
            "{id} face {face_index}: {error:?}"
        );
        assert_eq!(player_mana(&e, 0), before_pool, "{id}: no mana spent");
        assert_eq!(
            e.state.players[0].hand, before_hand,
            "{id}: card stays in hand"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }
}
