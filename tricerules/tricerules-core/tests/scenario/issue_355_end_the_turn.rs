//! Issue #355: "End the turn" (CR 725.1) through Time Stop, Ultima and Sundial of the Infinite.
//!
//! Each turn is driven through the authoritative command path. Expectations come from the
//! printed cards, their rulings and CR 725.1, not from emitted effects: every spell and ability
//! on the stack is exiled, the resolving one included; triggered abilities waiting to be put on
//! the stack when the process begins cease to exist; the game skips straight to the cleanup step,
//! so "at the beginning of the end step" abilities don't trigger and creatures leave combat; and
//! abilities that trigger during the process go on the stack in that cleanup step, after which
//! another cleanup step happens before the turn ends.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::PhaseId;

const TIME_STOP: &str = "time_stop";
const ULTIMA: &str = "ultima";
const SUNDIAL: &str = "sundial_of_the_infinite";
const BOLT: &str = "lightning_bolt";
const GIANT_GROWTH: &str = "giant_growth";
const WARDEN: &str = "warden_of_the_grove";
const SEIZE: &str = "seize_the_day";
const AVEN_FISHER: &str = "aven_fisher";
const REACH_FOR_THE_SKY: &str = "reach_for_the_sky";

fn engine(seed: u64, first: &[&str], second: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", first),
        deck_with("island", second),
    ]);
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

fn all_mana(engine: &mut GameEngine, player: i32) {
    give_mana(
        engine,
        player,
        ManaGift {
            w: 5,
            u: 5,
            b: 5,
            r: 5,
            g: 5,
            c: 5,
        },
    );
}

/// Cast `card` from `player`'s hand with `targets`, leaving it on the stack.
fn cast(engine: &mut GameEngine, player: usize, card: &str, targets: Vec<TargetRef>) -> u32 {
    let oid = relocate_to_hand(engine, player, card);
    all_mana(engine, player as i32);
    let index = hand_index_for_card(engine, player, card);
    engine
        .apply_scenario_command(player as i32, &cast_spell(index, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    oid
}

fn zone(engine: &GameEngine, oid: u32) -> Zone {
    engine.state.objects[&oid].zone
}

fn phases_in(batch: &RuledEventBatch) -> Vec<i32> {
    batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::PhaseChanged(changed)) => Some(changed.phase_id),
            _ => None,
        })
        .collect()
}

/// The turn has passed to player 1: its first turn, with nothing left over from player 0's.
fn assert_next_turn_is_player_1s(engine: &GameEngine, turn_instance_before: u64) {
    assert_eq!(engine.state.active_player_idx, 1, "the next turn begins");
    assert_eq!(
        engine.state.turn_instance,
        turn_instance_before + 1,
        "exactly one turn ended"
    );
    assert!(engine.state.stack.is_empty());
    assert!(engine.state.combat.is_none());
}

#[test]
fn issue_355_time_stop_exiles_the_stack_and_skips_to_cleanup() {
    let mut engine = engine(355_001, &[TIME_STOP, BOLT, GIANT_GROWTH, WARDEN], &[]);
    let turn_instance = engine.state.turn_instance;
    let warden = relocate_to_battlefield(&mut engine, 0, WARDEN, false);
    let warden_counters = engine.state.objects[&warden].counters.clone();
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast(&mut engine, 0, GIANT_GROWTH, target_object(bears));
    resolve_entire_stack_two_player(&mut engine);
    engine.state.objects.get_mut(&bears).expect("bears").damage = 1;
    assert_eq!(engine.characteristics(bears).unwrap().power, Some(5));

    // Bolt the opponent, then hold priority and end the turn in response.
    let bolt = cast(&mut engine, 0, BOLT, target_player(1));
    let time_stop = cast(&mut engine, 0, TIME_STOP, Vec::new());
    assert_eq!(engine.state.stack.len(), 2);
    let batch = pass_both_players_with_batch(&mut engine);

    assert_eq!(
        zone(&engine, time_stop),
        Zone::Exile,
        "Time Stop exiles itself"
    );
    assert_eq!(zone(&engine, bolt), Zone::Exile, "the Bolt never resolves");
    assert_eq!(engine.state.players[1].life, 20);
    assert_eq!(
        engine.state.objects[&warden].counters, warden_counters,
        "the end step is skipped, so Warden of the Grove's end-step ability never triggers"
    );
    assert_eq!(engine.state.objects[&bears].damage, 0, "damage wears off");
    assert_eq!(
        engine.characteristics(bears).unwrap().power,
        Some(2),
        "until-end-of-turn effects end in the cleanup step"
    );
    assert_next_turn_is_player_1s(&engine, turn_instance);
    let phases = phases_in(&batch);
    assert!(
        !phases.contains(&(PhaseId::EndStep as i32)),
        "no end step: {phases:?}"
    );
    let cleanup = phases
        .iter()
        .position(|phase| *phase == PhaseId::Cleanup as i32)
        .expect("the game announces that it skipped to the cleanup step");
    let untap = phases
        .iter()
        .position(|phase| *phase == PhaseId::Untap as i32)
        .expect("the next turn begins");
    assert!(cleanup < untap);
}

#[test]
fn issue_355_time_stop_during_combat_removes_the_attackers_from_combat() {
    let mut engine = engine(355_002, &[], &[TIME_STOP]);
    let turn_instance = engine.state.turn_instance;
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![bears]))
        .expect("attack with the bears");
    engine
        .apply_scenario_command(0, &pass())
        .expect("the attacker passes");

    // The defending player ends the attacker's turn before blockers are declared.
    let time_stop = cast(&mut engine, 1, TIME_STOP, Vec::new());
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(zone(&engine, time_stop), Zone::Exile);
    assert_eq!(
        engine.state.players[1].life, 20,
        "no combat damage is dealt"
    );
    assert_next_turn_is_player_1s(&engine, turn_instance);
}

#[test]
fn issue_355_the_active_player_discards_to_hand_size_in_the_skipped_to_cleanup() {
    let mut engine = engine(355_003, &[TIME_STOP], &[]);
    let turn_instance = engine.state.turn_instance;
    for _ in 0..2 {
        relocate_to_hand(&mut engine, 0, "island");
    }
    // Seven in hand, two more Islands, and Time Stop drawn then cast.
    cast(&mut engine, 0, TIME_STOP, Vec::new());
    assert_eq!(engine.state.players[0].hand.len(), 9);
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(engine.state.turn_step, TurnStep::Cleanup);
    assert_eq!(engine.state.active_player_idx, 0);
    assert_eq!(engine.state.cleanup_discard_player, Some(0));
    engine
        .apply_scenario_command(0, &discard_cleanup_batch(vec![0, 1]))
        .expect("discard down to seven");
    assert_eq!(engine.state.players[0].hand.len(), 7);
    assert_next_turn_is_player_1s(&engine, turn_instance);
}

#[test]
fn issue_355_ultima_triggers_from_its_destruction_cease_to_exist_but_later_ones_wait_for_cleanup() {
    let mut engine = engine(
        355_004,
        &[ULTIMA, SUNDIAL, AVEN_FISHER, REACH_FOR_THE_SKY],
        &[],
    );
    let turn_instance = engine.state.turn_instance;
    let sundial = relocate_to_battlefield(&mut engine, 0, SUNDIAL, false);
    let fisher = relocate_to_battlefield(&mut engine, 0, AVEN_FISHER, false);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let reach = relocate_to_battlefield(&mut engine, 0, REACH_FOR_THE_SKY, false);
    engine
        .state
        .objects
        .get_mut(&reach)
        .expect("aura")
        .attached_to = Some(AttachmentRecipient::Object(bears));
    let opposing_bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.initial_response_batch();

    let ultima = cast(&mut engine, 0, ULTIMA, Vec::new());
    let hand_after_cast = engine.state.players[0].hand.len();
    pass_both_players(&mut engine);

    for (name, oid) in [
        ("Sundial of the Infinite", sundial),
        ("Aven Fisher", fisher),
        ("Grizzly Bears", bears),
        ("the opponent's Grizzly Bears", opposing_bears),
        ("Reach for the Sky", reach),
    ] {
        assert_ne!(zone(&engine, oid), Zone::Battlefield, "{name} left");
    }
    assert_eq!(zone(&engine, ultima), Zone::Exile, "Ultima exiles itself");
    // Aven Fisher's "may draw" triggered on the destruction, before the turn began ending:
    // it ceases to exist (CR 725.1a). Reach for the Sky went to the graveyard only when
    // state-based actions were checked during the process (CR 704.5m, 725.1c), so its
    // ability waits for the cleanup step (CR 725.1f).
    assert_eq!(engine.state.turn_step, TurnStep::Cleanup);
    assert_eq!(engine.state.active_player_idx, 0);
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(
        engine.state.stack.len(),
        1,
        "only Reach for the Sky's ability is put on the stack"
    );
    assert_eq!(
        engine.state.priority_player_id(),
        0,
        "the active player gets priority"
    );

    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[0].hand.len(),
        hand_after_cast + 1,
        "Reach for the Sky draws one card; Aven Fisher draws none"
    );
    assert_eq!(
        (engine.state.turn_step, engine.state.active_player_idx),
        (TurnStep::Cleanup, 0),
        "players may still act in this cleanup step (CR 514.3a)"
    );
    pass_priority_round(&mut engine);
    // The second cleanup step is a full one (CR 514.1): discard down to hand size if needed.
    resolve_cleanup_discards_if_any(&mut engine);
    assert_next_turn_is_player_1s(&engine, turn_instance);
}

#[test]
fn issue_355_sundial_of_the_infinite_ends_only_its_controllers_turn() {
    let mut engine = engine(355_005, &[SUNDIAL, BOLT], &[]);
    let turn_instance = engine.state.turn_instance;
    let sundial = relocate_to_battlefield(&mut engine, 0, SUNDIAL, false);
    let bolt = cast(&mut engine, 0, BOLT, target_player(1));
    all_mana(&mut engine, 0);
    apply_ability(&mut engine, 0, sundial, 0, Vec::new()).expect("activate during your turn");
    assert_eq!(engine.state.stack.len(), 2);
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(zone(&engine, bolt), Zone::Exile);
    assert_eq!(engine.state.players[1].life, 20);
    assert_next_turn_is_player_1s(&engine, turn_instance);

    // "Activate only during your turn" (CR 602.5b): untap it and try on the opponent's turn.
    engine
        .state
        .objects
        .get_mut(&sundial)
        .expect("sundial")
        .tapped = false;
    pass_priority_round(&mut engine);
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.turn_step, TurnStep::Main1);
    engine
        .apply_scenario_command(1, &pass())
        .expect("the active player passes");
    all_mana(&mut engine, 0);
    let turn_before = engine.state.turn_instance;
    assert!(
        apply_ability(&mut engine, 0, sundial, 0, Vec::new()).is_err(),
        "not during an opponent's turn"
    );
    assert_eq!(engine.state.turn_instance, turn_before);
    assert!(engine.state.stack.is_empty());
}

#[test]
fn issue_355_ending_the_turn_skips_phases_added_this_turn() {
    let mut engine = engine(355_006, &[SEIZE, TIME_STOP], &[]);
    let turn_instance = engine.state.turn_instance;
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine.state.objects.get_mut(&bears).expect("bears").tapped = true;
    cast(&mut engine, 0, SEIZE, target_object(bears));
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.objects[&bears].tapped);

    cast(&mut engine, 0, TIME_STOP, Vec::new());
    resolve_entire_stack_two_player(&mut engine);
    assert_next_turn_is_player_1s(&engine, turn_instance);
}

#[test]
fn issue_355_ending_the_turn_during_cleanup_begins_a_new_cleanup_step() {
    let mut engine = engine(355_007, &[ULTIMA, REACH_FOR_THE_SKY, TIME_STOP], &[]);
    let turn_instance = engine.state.turn_instance;
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let reach = relocate_to_battlefield(&mut engine, 0, REACH_FOR_THE_SKY, false);
    engine
        .state
        .objects
        .get_mut(&reach)
        .expect("aura")
        .attached_to = Some(AttachmentRecipient::Object(bears));
    engine.initial_response_batch();
    cast(&mut engine, 0, ULTIMA, Vec::new());
    pass_both_players(&mut engine);
    assert_eq!(engine.state.turn_step, TurnStep::Cleanup);
    assert_eq!(engine.state.stack.len(), 1, "Reach for the Sky's ability");

    // With priority in the cleanup step, end the turn again in response to the ability.
    let time_stop = cast(&mut engine, 0, TIME_STOP, Vec::new());
    let hand_before = engine.state.players[0].hand.len();
    pass_both_players(&mut engine);
    assert_eq!(zone(&engine, time_stop), Zone::Exile);
    assert_eq!(
        engine.state.players[0].hand.len(),
        hand_before,
        "the exiled ability draws nothing"
    );
    resolve_cleanup_discards_if_any(&mut engine);
    assert_next_turn_is_player_1s(&engine, turn_instance);
}

#[test]
fn issue_355_a_third_player_ends_the_turn_and_the_next_seat_takes_its_turn() {
    let decks = Some(vec![
        deck_with("island", &[]),
        deck_with("island", &[]),
        deck_with("island", &[TIME_STOP]),
    ]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        355_008,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("new game");
    pass_priority_round(&mut engine);
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.turn_step, TurnStep::Main1);
    let turn_instance = engine.state.turn_instance;
    assert_eq!(engine.state.active_player_idx, 0);
    engine
        .apply_scenario_command(0, &pass())
        .expect("P0 passes");
    engine
        .apply_scenario_command(1, &pass())
        .expect("P1 passes");
    let time_stop = cast(&mut engine, 2, TIME_STOP, Vec::new());
    while !engine.state.stack.is_empty() {
        pass_priority_round(&mut engine);
    }
    assert_eq!(zone(&engine, time_stop), Zone::Exile);
    // The active player, not the player who ended the turn, discards in the cleanup step: with
    // three players the first player drew a card (CR 103.8a), so eight cards are in hand.
    assert_eq!(engine.state.cleanup_discard_player, Some(0));
    resolve_cleanup_discards_if_any(&mut engine);
    assert_next_turn_is_player_1s(&engine, turn_instance);
}
