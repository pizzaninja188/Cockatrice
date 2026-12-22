//! Actual-card scenarios for the queue-v155 repeated-chapter Saga cohort.
//!
//! Year of Hell, Summon: Choco/Mog and Summon: G.F. Ifrit repeat one instruction block across
//! several chapter numbers. Expectations are printed Oracle values.
//!
//! CR 715.1a (Saga creatures), 715.2b/715.2c (chapter abilities and combined chapter symbols),
//! 715.3a/715.3c (lore entry and precombat-main action), 715.4 (sacrifice after the final chapter),
//! 120.3 (damage), 121.1 (draw), 701.8 (discard), 106.3/106.4 (mana).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_core::{TurnStep, Zone};

fn engine(seed: u64, players: usize) -> GameEngine {
    let decks = Some(
        (0..players)
            .map(|_| deck_with("plains", &[]))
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

#[test]
fn q155_saga_repeated_canary_simplest_year_of_hell_draws_and_damages_every_player() {
    let mut e = engine(155_020_001, 3);
    inject_card_into_hand(&mut e, 0, "year_of_hell");
    let saga = move_ready_to_battlefield(&mut e, 0, "year_of_hell");
    let hands: Vec<usize> = e.state.players.iter().map(|p| p.hand.len()).collect();
    let libraries: Vec<usize> = e.state.players.iter().map(|p| p.library.len()).collect();
    resolve_stack(&mut e);

    for (player, (&hand, &library)) in hands.iter().zip(libraries.iter()).enumerate() {
        assert_eq!(e.state.players[player].hand.len(), hand + 1);
        assert_eq!(e.state.players[player].library.len(), library - 1);
        assert_eq!(e.state.players[player].life, 18, "chapter I damage");
    }

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 2);
    resolve_stack(&mut e);
    for (player, &hand) in hands.iter().enumerate() {
        assert_eq!(e.state.players[player].hand.len(), hand + 2);
        assert_eq!(e.state.players[player].life, 16, "chapter II damage");
    }

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 3);
    resolve_stack(&mut e);
    for (player, &hand) in hands.iter().enumerate() {
        assert_eq!(e.state.players[player].hand.len(), hand + 3);
        assert_eq!(e.state.players[player].life, 14, "chapter III damage");
    }
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}

#[test]
fn q155_saga_repeated_canary_hardest_summon_g_f_ifrit_optional_discard_and_repeated_red() {
    let mut e = engine(155_020_002, 2);
    e.state.players[0].library.clear();
    let drawn = inject_library_card(&mut e, 0, "island");
    e.state.players[0].library.retain(|id| *id != drawn);
    e.state.players[0].library.push_front(drawn);
    let discard = inject_card_into_hand(&mut e, 0, "mountain");
    inject_card_into_hand(&mut e, 0, "summon:_g.f._ifrit");
    let saga = move_ready_to_battlefield(&mut e, 0, "summon:_g.f._ifrit");
    let hand_before = e.state.players[0].hand.len();
    resolve_stack(&mut e);

    let choice = e
        .state
        .pending_resolution
        .as_ref()
        .expect("chapter I optional discard");
    assert_eq!((choice.presentation.min, choice.presentation.max), (0, 1));
    assert!(choice.presentation.candidates.contains(&discard));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![discard]))
        .expect("discard the chosen card");
    assert_eq!(e.state.objects[&discard].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1 + 1,
        "the accepted discard draws one"
    );
    assert!(e.state.players[0].hand.contains(&drawn));
    let hand_after_i = e.state.players[0].hand.len();
    let library_after_i = e.state.players[0].library.len();

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 2);
    resolve_stack(&mut e);
    let choice = e
        .state
        .pending_resolution
        .as_ref()
        .expect("chapter II optional discard");
    assert_eq!((choice.presentation.min, choice.presentation.max), (0, 1));
    e.apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
        .expect("decline the second discard");
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_after_i,
        "declining neither discards nor draws"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_after_i,
        "declining does not draw"
    );

    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 3);
    let red_before = e.state.players[0].mana_pool.unrestricted().red;
    resolve_stack(&mut e);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        red_before + 1,
        "chapter III adds one red mana"
    );

    e.state.players[0].mana_pool.ordinary_mut().red = 0;
    add_lore(&mut e);
    assert_eq!(e.state.objects[&saga].counter_count(CounterKind::Lore), 4);
    resolve_stack(&mut e);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "chapter IV adds one red mana"
    );
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}

#[test]
fn q155_saga_repeated_summon_choco_mog_pumps_other_creatures_only() {
    let mut e = engine(155_020_003, 2);
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent_bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "summon:_choco_mog");
    let saga = move_ready_to_battlefield(&mut e, 0, "summon:_choco_mog");
    let saga_characteristics = e.characteristics(saga).expect("Saga creature");
    assert_eq!(
        (saga_characteristics.power, saga_characteristics.toughness),
        (Some(3), Some(3))
    );
    assert!(saga_characteristics.types.iter().any(|t| t == "Saga"));
    resolve_stack(&mut e);
    assert_eq!(
        e.characteristics(bears).map(|c| (c.power, c.toughness)),
        Some((Some(3), Some(2))),
        "chapter I pumps the other creature"
    );
    assert_eq!(
        e.characteristics(saga).map(|c| (c.power, c.toughness)),
        Some((Some(3), Some(3))),
        "chapter I excludes the Saga creature itself"
    );

    add_lore(&mut e);
    resolve_stack(&mut e);
    assert_eq!(
        e.characteristics(bears).map(|c| (c.power, c.toughness)),
        Some((Some(4), Some(2))),
        "chapter II stacks the pump"
    );

    add_lore(&mut e);
    resolve_stack(&mut e);
    assert_eq!(
        e.characteristics(bears).map(|c| (c.power, c.toughness)),
        Some((Some(5), Some(2))),
        "chapter III stacks the pump"
    );

    add_lore(&mut e);
    resolve_stack(&mut e);
    assert_eq!(
        e.characteristics(bears).map(|c| (c.power, c.toughness)),
        Some((Some(6), Some(2))),
        "chapter IV stacks the pump"
    );
    assert_eq!(
        e.characteristics(saga).map(|c| (c.power, c.toughness)),
        Some((Some(3), Some(3))),
        "the Saga creature excludes itself"
    );
    assert_eq!(
        e.characteristics(opponent_bears)
            .map(|c| (c.power, c.toughness)),
        Some((Some(2), Some(2))),
        "an opponent's creature is unaffected"
    );
    assert_eq!(e.state.objects[&saga].zone, Zone::Graveyard);
}
