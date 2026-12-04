//! Issue #545 / #548: one `Maximum(Power)` over a battlefield ∪ graveyard cohort, exercised through
//! Ambitious Dragonborn's entry replacement (CR 614.1c). X is the greatest power among creatures
//! its controller controls and creature cards in that player's graveyard; a negative or empty
//! greatest value is 0 (CR 107.1b). Ambitious Dragonborn is not yet on the battlefield when X is
//! read (ruling 2022-06-10).

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;

fn engine_with_dragonborn(seed: u64) -> GameEngine {
    let mut p0 = vec!["ambitious_dragonborn".to_string()];
    p0.resize(7, "forest".to_string());
    let decks = Some(vec![p0, vec!["mountain".to_string(); 7]]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

/// Cast and resolve Ambitious Dragonborn; return its object id, which keeps its identity when it
/// dies to state-based actions with no counters.
fn cast_dragonborn(engine: &mut GameEngine) -> u32 {
    give_mana(
        engine,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    let index = hand_index_for_card(engine, 0, "ambitious_dragonborn");
    let object_id = engine.state.players[0].hand[index];
    engine
        .apply_scenario_command(0, &cast_spell(index, vec![]))
        .expect("cast Ambitious Dragonborn");
    pass_both_players(engine);
    object_id
}

fn entered_counters(engine: &GameEngine, object_id: u32) -> u32 {
    let object = &engine.state.objects[&object_id];
    assert_eq!(object.zone, Zone::Battlefield, "it entered and survived");
    object
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

#[test]
fn issue_545_graveyard_creature_card_sets_x_when_it_is_the_greatest() {
    let mut engine = engine_with_dragonborn(545_001);
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_graveyard_card(&mut engine, 0, "colossal_dreadmaw");

    let dragonborn = cast_dragonborn(&mut engine);
    assert_eq!(entered_counters(&engine, dragonborn), 6);
    assert_eq!(engine.effective_power(dragonborn), Some(6));
    assert_eq!(engine.effective_toughness(dragonborn), Some(6));
}

#[test]
fn issue_545_battlefield_creature_sets_x_from_its_derived_power() {
    let mut engine = engine_with_dragonborn(545_002);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    // Layer 7: counters raise the battlefield power the cohort reads (2 + 3).
    engine
        .state
        .objects
        .get_mut(&bears)
        .expect("bears")
        .counters
        .insert(CounterKind::PlusOnePlusOne, 3);
    inject_graveyard_card(&mut engine, 0, "walking_corpse");

    let dragonborn = cast_dragonborn(&mut engine);
    assert_eq!(entered_counters(&engine, dragonborn), 5);
}

#[test]
fn issue_545_either_zone_alone_supplies_x() {
    let mut battlefield_only = engine_with_dragonborn(545_003);
    inject_creature_on_battlefield(&mut battlefield_only, 0, "walking_corpse");
    let dragonborn = cast_dragonborn(&mut battlefield_only);
    assert_eq!(entered_counters(&battlefield_only, dragonborn), 2);

    let mut graveyard_only = engine_with_dragonborn(545_004);
    inject_graveyard_card(&mut graveyard_only, 0, "colossal_dreadmaw");
    let dragonborn = cast_dragonborn(&mut graveyard_only);
    assert_eq!(entered_counters(&graveyard_only, dragonborn), 6);
}

#[test]
fn issue_545_opponents_creatures_and_graveyard_do_not_count() {
    let mut engine = engine_with_dragonborn(545_005);
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut engine, 1, "colossal_dreadmaw");
    inject_graveyard_card(&mut engine, 1, "colossal_dreadmaw");
    // A noncreature card in its controller's graveyard is outside the cohort.
    inject_graveyard_card(&mut engine, 0, "giant_growth");

    let dragonborn = cast_dragonborn(&mut engine);
    assert_eq!(entered_counters(&engine, dragonborn), 2);
}

#[test]
fn issue_545_empty_cohort_enters_with_no_counters_and_dies() {
    let mut engine = engine_with_dragonborn(545_006);

    let dragonborn = cast_dragonborn(&mut engine);
    // X = 0 (CR 107.1b); a 0/0 creature is put into its owner's graveyard (CR 704.5f).
    assert_eq!(engine.state.objects[&dragonborn].zone, Zone::Graveyard);
    assert_eq!(engine.state.turn_history.current.creatures_died, 1);
    assert!(engine.state.pending_resolution.is_none());
}
