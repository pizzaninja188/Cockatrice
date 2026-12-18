//! Issue #562: who saddled or crewed a permanent this turn, "becomes saddled" and "saddles a
//! Mount or crews a Vehicle" triggers, and the cards they unlock: Giant Beaver, Stubborn
//! Burrowfiend, Kolodin, Triumph Caster, Canyon Vaulter and Reckless Velocitaur.
//!
//! Governing rules (CR 2026-11-06): 702.171a-c (saddle; a creature "saddles" a permanent as it is
//! tapped to pay the cost of that permanent's saddle ability), 702.122a-c (crew; a creature
//! "crews" a Vehicle as it is tapped to pay its crew cost), 400.7 (a new object), 603.2 (trigger
//! events, including a "during your main phase" qualifier) and 608.2b (target legality on
//! resolution). Rulings 2024-04-12: a saddled Mount may be saddled again; Stubborn Burrowfiend's X
//! is determined as its ability resolves.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::PermanentDesignation;
use tricerules_cards::{ActivatedKeyword, CounterKind, Keyword};
use tricerules_core::TurnStep;
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, dev_command, ruled_command::Cmd, ChooseTriggerTarget, CostObjectRef,
    CostObjectRefs, CostSelection, DevCommand, DevMoveCard, DevZone, RuledCommand, TargetRef,
    TargetRefKind,
};

fn new_engine(seed: u64, cards: &[&str]) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("plains", cards), deck_with("forest", &[])]),
        true,
    )
    .expect("the #562 cohort is registered");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn generation(engine: &GameEngine, object_id: u32) -> u64 {
    engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

fn saddled(engine: &GameEngine, object_id: u32) -> bool {
    engine
        .state
        .has_designation(object_id, PermanentDesignation::Saddled)
}

fn has_keyword(engine: &GameEngine, object_id: u32, keyword: Keyword) -> bool {
    engine
        .characteristics(object_id)
        .is_some_and(|characteristics| characteristics.has_keyword(keyword))
}

fn pt(engine: &GameEngine, object_id: u32) -> (Option<u32>, Option<u32>) {
    (
        engine.effective_power(object_id),
        engine.effective_toughness(object_id),
    )
}

/// Activate the keyword ability (Saddle or Crew) of `permanent` by tapping `payers`.
fn activate_keyword(
    engine: &GameEngine,
    permanent: u32,
    keyword: ActivatedKeyword,
    payers: &[u32],
) -> RuledCommand {
    let index = u32::try_from(
        tricerules_cards::registry::global()
            .get(&engine.state.objects[&permanent].card_id)
            .expect("registered permanent")
            .primary_face()
            .activated_abilities
            .iter()
            .position(|ability| ability.keyword == Some(keyword))
            .expect("the keyword ability"),
    )
    .unwrap();
    let selection = CostSelection {
        cost_index: 0,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: payers
                .iter()
                .map(|object_id| CostObjectRef {
                    object_id: *object_id,
                    zone_change_generation: generation(engine, *object_id),
                })
                .collect(),
        })),
    };
    let mut command = activate_ability_with_costs(permanent, index, vec![], vec![selection]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(engine, permanent);
    command
}

fn bears(engine: &mut GameEngine, count: usize) -> Vec<u32> {
    (0..count)
        .map(|_| inject_permanent_on_battlefield(engine, 0, "grizzly_bears"))
        .collect()
}

fn saddle(engine: &mut GameEngine, mount: u32, saddlers: &[u32]) {
    engine
        .apply_scenario_command(
            0,
            &activate_keyword(engine, mount, ActivatedKeyword::Saddle, saddlers),
        )
        .expect("pay the saddle cost");
    answer_trigger_order_in_engine_order(engine);
    resolve_entire_stack_two_player(engine);
    assert!(saddled(engine, mount));
}

fn advance_to_declare_attackers(engine: &mut GameEngine) {
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    for _ in 0..engine.state.players.len() {
        if engine.state.turn_step == TurnStep::DeclareAttackers {
            return;
        }
        let player = engine.state.priority_player_id();
        engine
            .apply_scenario_command(player, &pass())
            .expect("pass in beginning of combat");
    }
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

fn move_to_graveyard(engine: &mut GameEngine, card_name: &str) {
    engine.enable_dev_commands();
    engine
        .apply_scenario_command(
            engine.state.priority_player_id(),
            &RuledCommand {
                cmd: Some(Cmd::DevCommand(DevCommand {
                    target_player_id: 0,
                    dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                        card_name: card_name.into(),
                        zone: DevZone::Graveyard as i32,
                        ready: false,
                    })),
                })),
            },
        )
        .expect("move the permanent to its owner's graveyard");
}

fn plus_one_counters(engine: &GameEngine, object_id: u32) -> u32 {
    engine.state.objects[&object_id].counter_count(CounterKind::PlusOnePlusOne)
}

// ---------------------------------------------------------------------------
// The saddle and crew record
// ---------------------------------------------------------------------------

#[test]
fn issue_562_paying_a_saddle_cost_records_each_saddler_before_the_ability_resolves() {
    let mut engine = new_engine(562_001, &["giant_beaver", "alacrian_jaguar"]);
    let beaver = relocate_to_battlefield(&mut engine, 0, "giant_beaver", false);
    let jaguar = relocate_to_battlefield(&mut engine, 0, "alacrian_jaguar", false);
    let saddlers = bears(&mut engine, 2);
    let other = bears(&mut engine, 1);
    engine
        .apply_scenario_command(
            0,
            &activate_keyword(&engine, beaver, ActivatedKeyword::Saddle, &saddlers),
        )
        .expect("two 2/2s pay Saddle 3");
    // CR 702.171c: the creatures saddle the Mount as the cost is paid, before resolution.
    assert!(!saddled(&engine, beaver));
    let record = &engine.state.turn_history.current;
    let beaver_identity = (beaver, generation(&engine, beaver));
    for &bear in &saddlers {
        assert!(record.tapped_for_keyword_cost(
            ActivatedKeyword::Saddle,
            beaver_identity,
            (bear, generation(&engine, bear)),
        ));
        assert!(!record.tapped_for_keyword_cost(
            ActivatedKeyword::Crew,
            beaver_identity,
            (bear, generation(&engine, bear)),
        ));
    }
    resolve_entire_stack_two_player(&mut engine);

    // Saddling another Mount is recorded for that Mount only.
    saddle(&mut engine, jaguar, &other);
    let record = &engine.state.turn_history.current;
    assert!(!record.tapped_for_keyword_cost(
        ActivatedKeyword::Saddle,
        beaver_identity,
        (other[0], generation(&engine, other[0])),
    ));
    assert_eq!(record.keyword_cost_taps.len(), 3);

    // The record belongs to the turn.
    end_active_turn(&mut engine, 0);
    assert!(engine
        .state
        .turn_history
        .current
        .keyword_cost_taps
        .is_empty());
}

#[test]
fn issue_562_becoming_saddled_without_paying_a_saddle_cost_records_no_saddler() {
    let mut engine = new_engine(562_002, &["kolodin,_triumph_caster", "giant_beaver"]);
    move_ready_to_battlefield(&mut engine, 0, "kolodin,_triumph_caster");
    let beaver = move_ready_to_battlefield(&mut engine, 0, "giant_beaver");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        saddled(&engine, beaver),
        "Kolodin saddles an entering Mount"
    );
    assert!(
        engine
            .state
            .turn_history
            .current
            .keyword_cost_taps
            .is_empty(),
        "no creature saddled it (CR 702.171c)"
    );
}

// ---------------------------------------------------------------------------
// Giant Beaver
// ---------------------------------------------------------------------------

#[test]
fn issue_562_giant_beaver_targets_only_a_creature_that_saddled_it_this_turn() {
    let mut engine = new_engine(562_010, &["giant_beaver", "alacrian_jaguar"]);
    let beaver = relocate_to_battlefield(&mut engine, 0, "giant_beaver", false);
    let jaguar = relocate_to_battlefield(&mut engine, 0, "alacrian_jaguar", false);
    let saddlers = bears(&mut engine, 2);
    let jaguar_saddler = bears(&mut engine, 1);
    let bystander = bears(&mut engine, 1)[0];
    let opposing = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    saddle(&mut engine, beaver, &saddlers);
    saddle(&mut engine, jaguar, &jaguar_saddler);
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![beaver]))
        .expect("declare Giant Beaver");
    assert_eq!(engine.state.pending_triggers.len(), 1);

    for illegal in [bystander, jaguar_saddler[0], opposing, beaver] {
        assert!(
            engine
                .apply_scenario_command(0, &choose_trigger_target(illegal))
                .is_err(),
            "{illegal} did not saddle Giant Beaver"
        );
    }
    engine
        .apply_scenario_command(0, &choose_trigger_target(saddlers[1]))
        .expect("a creature that saddled it");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(plus_one_counters(&engine, saddlers[1]), 1);
    assert_eq!(plus_one_counters(&engine, saddlers[0]), 0);
    assert_eq!(pt(&engine, saddlers[1]), (Some(3), Some(3)));
}

#[test]
fn issue_562_a_saddler_that_left_and_returned_is_a_new_object_that_did_not_saddle() {
    let mut engine = new_engine(562_011, &["giant_beaver", "savannah_lions"]);
    let beaver = relocate_to_battlefield(&mut engine, 0, "giant_beaver", false);
    let returning = relocate_to_battlefield(&mut engine, 0, "savannah_lions", false);
    let stays = bears(&mut engine, 1)[0];
    saddle(&mut engine, beaver, &[returning, stays]);
    move_to_graveyard(&mut engine, "Savannah Lions");
    let returned = move_ready_to_battlefield(&mut engine, 0, "savannah_lions");
    assert_eq!(returned, returning, "the same card, now a new object");
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![beaver]))
        .expect("declare Giant Beaver");
    assert!(engine
        .apply_scenario_command(0, &choose_trigger_target(returned))
        .is_err());
    engine
        .apply_scenario_command(0, &choose_trigger_target(stays))
        .expect("the saddler that stayed");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(plus_one_counters(&engine, stays), 1);
}

#[test]
fn issue_562_giant_beaver_has_no_legal_target_when_only_an_effect_saddled_it() {
    let mut engine = new_engine(562_012, &["kolodin,_triumph_caster", "giant_beaver"]);
    move_ready_to_battlefield(&mut engine, 0, "kolodin,_triumph_caster");
    let beaver = move_ready_to_battlefield(&mut engine, 0, "giant_beaver");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    let bystander = bears(&mut engine, 1)[0];
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![beaver]))
        .expect("Kolodin's haste lets the saddled Beaver attack");
    // CR 603.3d: the trigger has no legal target, so it is removed from the stack.
    assert!(engine.state.pending_triggers.is_empty());
    assert!(engine.state.stack.is_empty());
    assert_eq!(plus_one_counters(&engine, bystander), 0);
}

// ---------------------------------------------------------------------------
// Stubborn Burrowfiend
// ---------------------------------------------------------------------------

#[test]
fn issue_562_stubborn_burrowfiend_mills_and_grows_only_the_first_time_each_turn() {
    let mut engine = new_engine(562_020, &["stubborn_burrowfiend"]);
    let fiend = relocate_to_battlefield(&mut engine, 0, "stubborn_burrowfiend", false);
    inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let library_before = engine.state.players[0].library.len();
    let first = bears(&mut engine, 1);
    saddle(&mut engine, fiend, &first);
    assert_eq!(engine.state.players[0].library.len(), library_before - 2);
    // X counts creature cards in your graveyard after the mill: the Bears, not the milled Plains.
    assert_eq!(pt(&engine, fiend), (Some(3), Some(3)));

    // Saddled again this turn: still saddled, but not for the first time.
    let second = bears(&mut engine, 1);
    saddle(&mut engine, fiend, &second);
    assert_eq!(engine.state.players[0].library.len(), library_before - 2);
    assert_eq!(pt(&engine, fiend), (Some(3), Some(3)));
}

#[test]
fn issue_562_stubborn_burrowfiend_triggers_when_an_effect_saddles_it_and_not_again() {
    let mut engine = new_engine(
        562_021,
        &["kolodin,_triumph_caster", "stubborn_burrowfiend"],
    );
    move_ready_to_battlefield(&mut engine, 0, "kolodin,_triumph_caster");
    let library_before = engine.state.players[0].library.len();
    let fiend = move_ready_to_battlefield(&mut engine, 0, "stubborn_burrowfiend");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(saddled(&engine, fiend));
    assert_eq!(engine.state.players[0].library.len(), library_before - 2);
    assert_eq!(
        pt(&engine, fiend),
        (Some(2), Some(2)),
        "no creature cards milled"
    );

    // Its own saddle ability later this turn makes it become saddled a second time.
    let saddlers = bears(&mut engine, 1);
    saddle(&mut engine, fiend, &saddlers);
    assert_eq!(engine.state.players[0].library.len(), library_before - 2);
}

// ---------------------------------------------------------------------------
// Kolodin, Triumph Caster
// ---------------------------------------------------------------------------

#[test]
fn issue_562_kolodin_hastes_and_readies_entering_mounts_and_vehicles() {
    let mut engine = new_engine(
        562_030,
        &[
            "kolodin,_triumph_caster",
            "alacrian_jaguar",
            "sleek_schooner",
        ],
    );
    move_ready_to_battlefield(&mut engine, 0, "kolodin,_triumph_caster");
    let opposing_mount = inject_permanent_on_battlefield(&mut engine, 1, "alacrian_jaguar");
    let jaguar = move_ready_to_battlefield(&mut engine, 0, "alacrian_jaguar");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(saddled(&engine, jaguar));
    assert!(has_keyword(&engine, jaguar, Keyword::Haste));
    assert!(
        !has_keyword(&engine, opposing_mount, Keyword::Haste),
        "only Mounts you control"
    );

    let schooner = move_ready_to_battlefield(&mut engine, 0, "sleek_schooner");
    // A noncreature Vehicle already has haste (CR 611.3); it matters once it is a creature.
    assert!(has_keyword(&engine, schooner, Keyword::Haste));
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    let characteristics = engine.characteristics(schooner).unwrap();
    assert!(characteristics.is_creature() && characteristics.has_type("Artifact"));
    assert_eq!(pt(&engine, schooner), (Some(4), Some(3)));
    assert!(!saddled(&engine, schooner), "a Vehicle is not a Mount");

    end_active_turn(&mut engine, 0);
    assert!(!saddled(&engine, jaguar));
    assert!(!engine.characteristics(schooner).unwrap().is_creature());
}

// ---------------------------------------------------------------------------
// Canyon Vaulter and Reckless Velocitaur
// ---------------------------------------------------------------------------

#[test]
fn issue_562_canyon_vaulter_gives_the_mount_it_saddles_flying() {
    let mut engine = new_engine(562_040, &["canyon_vaulter", "alacrian_jaguar"]);
    let vaulter = relocate_to_battlefield(&mut engine, 0, "canyon_vaulter", false);
    let jaguar = relocate_to_battlefield(&mut engine, 0, "alacrian_jaguar", false);
    engine
        .apply_scenario_command(
            0,
            &activate_keyword(&engine, jaguar, ActivatedKeyword::Saddle, &[vaulter]),
        )
        .expect("Canyon Vaulter pays Saddle 1");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(saddled(&engine, jaguar));
    assert!(has_keyword(&engine, jaguar, Keyword::Flying));
    assert!(!has_keyword(&engine, vaulter, Keyword::Flying));
    end_active_turn(&mut engine, 0);
    assert!(!has_keyword(&engine, jaguar, Keyword::Flying));
}

#[test]
fn issue_562_reckless_velocitaur_pumps_the_vehicle_it_crews_during_your_main_phase() {
    let mut engine = new_engine(562_041, &["reckless_velocitaur", "sleek_schooner"]);
    let velocitaur = relocate_to_battlefield(&mut engine, 0, "reckless_velocitaur", false);
    let schooner = relocate_to_battlefield(&mut engine, 0, "sleek_schooner", false);
    engine
        .apply_scenario_command(
            0,
            &activate_keyword(&engine, schooner, ActivatedKeyword::Crew, &[velocitaur]),
        )
        .expect("Reckless Velocitaur pays Crew 1");
    assert_eq!(
        engine.state.stack.len() + engine.state.pending_triggers.len(),
        2,
        "the crew ability and the Velocitaur trigger"
    );
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.characteristics(schooner).unwrap().is_creature());
    assert_eq!(pt(&engine, schooner), (Some(6), Some(3)));
    assert!(has_keyword(&engine, schooner, Keyword::Trample));
    assert_eq!(pt(&engine, velocitaur), (Some(3), Some(3)));
}

#[test]
fn issue_562_crewing_outside_your_main_phase_does_not_trigger() {
    let mut engine = new_engine(562_042, &["reckless_velocitaur", "sleek_schooner"]);
    let velocitaur = relocate_to_battlefield(&mut engine, 0, "reckless_velocitaur", false);
    let schooner = relocate_to_battlefield(&mut engine, 0, "sleek_schooner", false);
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
    engine
        .apply_scenario_command(
            0,
            &activate_keyword(&engine, schooner, ActivatedKeyword::Crew, &[velocitaur]),
        )
        .expect("crew at instant speed in the beginning of combat step");
    assert!(engine.state.pending_triggers.is_empty());
    assert_eq!(engine.state.stack.len(), 1, "only the crew ability");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pt(&engine, schooner), (Some(4), Some(3)));
    assert!(!has_keyword(&engine, schooner, Keyword::Trample));
}

#[test]
fn issue_562_only_the_paying_creature_triggers() {
    let mut engine = new_engine(562_043, &["reckless_velocitaur", "sleek_schooner"]);
    let velocitaur = relocate_to_battlefield(&mut engine, 0, "reckless_velocitaur", false);
    let schooner = relocate_to_battlefield(&mut engine, 0, "sleek_schooner", false);
    let bear = bears(&mut engine, 1);
    engine
        .apply_scenario_command(
            0,
            &activate_keyword(&engine, schooner, ActivatedKeyword::Crew, &bear),
        )
        .expect("a Bear crews the Schooner");
    assert!(engine.state.pending_triggers.is_empty());
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pt(&engine, schooner), (Some(4), Some(3)));
    assert!(!engine.state.objects[&velocitaur].tapped);
}
