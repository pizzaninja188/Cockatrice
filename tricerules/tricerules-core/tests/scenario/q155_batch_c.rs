//! Actual-card scenarios for the queue-v155 interaction Saga cohort.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, TargetRef};

fn engine(seed: u64, players: usize) -> GameEngine {
    let decks = Some(
        (0..players)
            .map(|_| deck_with("forest", &[]))
            .collect::<Vec<_>>(),
    );
    let seats: Vec<i32> = (0..players as i32).collect();
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &seats,
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn add_lore(e: &mut GameEngine) {
    e.state.turn_step = TurnStep::Draw;
    e.state.priority_idx = 0;
    e.state.passes_since_stack_change = 0;
    pass_priority_round(e);
}

fn resolve_stack(e: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        pass_priority_round(e);
    }
}

fn choose_trigger_targets(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

#[test]
fn q155_saga_interactions_binding_of_the_old_gods_excludes_lands_and_fetches_forest() {
    let mut e = engine(155_030_001, 2);
    e.state.players[0].library.clear();
    let forest = inject_library_card(&mut e, 0, "forest");
    let island = inject_library_card(&mut e, 0, "island");
    let bear = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let artifact_land = inject_permanent_on_battlefield(&mut e, 1, "seat_of_the_synod");
    let elf = inject_permanent_on_battlefield(&mut e, 0, "llanowar_elves");
    let opponent_elf = inject_permanent_on_battlefield(&mut e, 1, "llanowar_elves");
    inject_card_into_hand(&mut e, 0, "binding_the_old_gods");
    let saga = move_ready_to_battlefield(&mut e, 0, "binding_the_old_gods");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(target_object(artifact_land)))
            .is_err(),
        "an artifact land is not a nonland permanent"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(bear)))
        .expect("destroy the nonland permanent");
    resolve_stack(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard, "chapter I");
    assert_eq!(
        e.state.objects[&artifact_land].zone,
        Zone::Battlefield,
        "the artifact land survives"
    );

    add_lore(&mut e);
    resolve_stack(&mut e);
    let search = e
        .state
        .pending_resolution
        .as_ref()
        .expect("chapter II Forest search");
    let candidates = search.presentation.candidates.clone();
    assert!(candidates.contains(&forest));
    assert!(!candidates.contains(&island));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![forest]))
        .expect("fetch the Forest");
    assert_eq!(e.state.objects[&forest].zone, Zone::Battlefield);
    assert!(e.state.objects[&forest].tapped);

    add_lore(&mut e);
    resolve_stack(&mut e);
    assert!(e
        .characteristics(elf)
        .unwrap()
        .keywords
        .contains(&Keyword::Deathtouch));
    assert!(!e
        .characteristics(opponent_elf)
        .unwrap()
        .keywords
        .contains(&Keyword::Deathtouch));
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}
#[test]
fn q155_saga_interactions_summon_primal_garuda_hits_only_a_tapped_opponent_and_pumps_another() {
    let mut e = engine(155_030_003, 2);
    let own_bear = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let tapped_bear = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&tapped_bear).unwrap().tapped = true;
    let untapped_bear = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "summon:_primal_garuda");
    let saga = move_ready_to_battlefield(&mut e, 0, "summon:_primal_garuda");
    let saga_characteristics = e.characteristics(saga).expect("Saga creature");
    assert_eq!(
        (saga_characteristics.power, saga_characteristics.toughness),
        (Some(3), Some(3))
    );
    assert!(saga_characteristics.keywords.contains(&Keyword::Flying));
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(target_object(untapped_bear)))
            .is_err(),
        "an untapped creature is not a legal target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(target_object(own_bear)))
            .is_err(),
        "the controller's creature is not an opponent's"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(tapped_bear)))
        .expect("target the tapped opponent creature");
    resolve_stack(&mut e);
    assert_eq!(
        e.state.objects[&tapped_bear].zone,
        Zone::Graveyard,
        "chapter I deals 4 to the 2/2"
    );

    add_lore(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1, "chapter II");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(target_object(saga)))
            .is_err(),
        "the Saga itself is not 'another' creature"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(own_bear)))
        .expect("target another creature you control");
    resolve_stack(&mut e);
    let pumped = e.characteristics(own_bear).expect("pumped Bear");
    assert_eq!((pumped.power, pumped.toughness), (Some(3), Some(2)));
    assert!(pumped.keywords.contains(&Keyword::Flying));

    add_lore(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1, "chapter III");
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(own_bear)))
        .expect("target another creature you control");
    resolve_stack(&mut e);
    let pumped = e.characteristics(own_bear).expect("pumped Bear");
    assert_eq!((pumped.power, pumped.toughness), (Some(4), Some(2)));
    assert!(pumped.keywords.contains(&Keyword::Flying));
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}

#[test]
fn q155_saga_interactions_the_eldest_reborn_scopes_each_opponent_and_reanimates() {
    let mut e = engine(155_030_002, 3);
    let own_bear = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let p1_bear = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 1, "jace_beleren");
    let p1_walker = move_ready_to_battlefield(&mut e, 1, "jace_beleren");
    let p2_bear = inject_permanent_on_battlefield(&mut e, 2, "grizzly_bears");
    let p1_card = inject_card_into_hand(&mut e, 1, "island");
    let p2_card = inject_card_into_hand(&mut e, 2, "island");
    inject_card_into_hand(&mut e, 0, "the_eldest_reborn");
    let saga = move_ready_to_battlefield(&mut e, 0, "the_eldest_reborn");
    resolve_stack(&mut e);

    while e.state.pending_resolution.is_some() {
        let deciding = e.state.pending_resolution.as_ref().unwrap().deciding_player;
        let seat = e.state.player_idx(deciding).expect("known deciding player");
        let victim = if seat == 1 { p1_walker } else { p2_bear };
        e.apply_scenario_command(deciding, &submit_resolution_choice(vec![victim]))
            .expect("each opponent chooses its creature or planeswalker");
    }
    assert_eq!(e.state.objects[&p1_walker].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&p1_bear].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&p2_bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_bear].zone, Zone::Battlefield);

    add_lore(&mut e);
    resolve_stack(&mut e);
    while e.state.pending_resolution.is_some() {
        let deciding = e.state.pending_resolution.as_ref().unwrap().deciding_player;
        let seat = e.state.player_idx(deciding).expect("known deciding player");
        let card = if seat == 1 { p1_card } else { p2_card };
        e.apply_scenario_command(deciding, &submit_resolution_choice(vec![card]))
            .expect("each opponent discards its card");
    }
    assert_eq!(e.state.objects[&p1_card].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&p2_card].zone, Zone::Graveyard);

    add_lore(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1, "chapter III");
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(p1_walker)))
        .expect("target a planeswalker card in a graveyard");
    resolve_stack(&mut e);
    assert_eq!(e.state.objects[&p1_walker].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&p1_walker].controller, 0);
    assert!(e
        .characteristics(p1_walker)
        .expect("returned planeswalker")
        .types
        .iter()
        .any(|t| t == "Planeswalker"));
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}
