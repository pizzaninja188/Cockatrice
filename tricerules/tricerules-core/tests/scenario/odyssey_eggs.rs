//! Actual-card scenarios for the Odyssey Egg cycle (#521).
//!
//! Expectations are printed Oracle values: "{2}, {T}, Sacrifice this artifact: Add <two colors>.
//! Draw a card." Under CR 605.1a (November 6, 2026) an ability whose effect moves a card from a
//! library is not a mana ability, so it uses the stack (CR 602.2, 608.2). Its costs are paid on
//! activation (CR 118.3, 701.21a); on resolution it adds exactly the printed mana (CR 106.4) and
//! draws one card (CR 121.1). Unused mana empties at the end of the step (CR 500.4).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

type Pool = (u32, u32, u32, u32, u32, u32);

const CASES: [(&str, Pool); 5] = [
    ("darkwater_egg", (0, 1, 1, 0, 0, 0)),
    ("mossfire_egg", (0, 0, 0, 1, 1, 0)),
    ("shadowblood_egg", (0, 0, 1, 1, 0, 0)),
    ("skycloud_egg", (1, 1, 0, 0, 0, 0)),
    ("sungrass_egg", (1, 0, 0, 0, 1, 0)),
];

fn engine(seed: u64) -> GameEngine {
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

fn pool(e: &GameEngine) -> Pool {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn colorless(c: u32) -> ManaGift {
    ManaGift {
        c,
        ..ManaGift::default()
    }
}

#[test]
fn odyssey_eggs_use_the_stack_then_add_their_two_colors_and_draw() {
    for (index, (id, expected)) in CASES.into_iter().enumerate() {
        let mut e = engine(52_100_000 + index as u64);
        let egg = inject_permanent_on_battlefield(&mut e, 0, id);
        give_mana(&mut e, 0, colorless(2));
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();

        e.apply_scenario_command(0, &activate_ability_for(&e, egg, 0, vec![]))
            .unwrap_or_else(|error| panic!("{id}: activate: {error:?}"));
        assert_eq!(e.state.stack.len(), 1, "{id}: the ability uses the stack");
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{id}: {{2}} paid, no mana yet"
        );
        assert_eq!(
            e.state.objects[&egg].zone,
            Zone::Graveyard,
            "{id}: sacrificed as a cost"
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{id}: no draw before resolution"
        );

        resolve_entire_stack_two_player(&mut e);
        assert!(e.state.stack.is_empty(), "{id}");
        assert_eq!(pool(&e), expected, "{id}: exactly the printed two colors");
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before + 1,
            "{id}: one card drawn"
        );
        assert_eq!(e.state.players[0].library.len(), library_before - 1, "{id}");
    }
}

#[test]
fn odyssey_eggs_reject_activation_without_two_mana_or_while_tapped() {
    for (index, (id, _)) in CASES.into_iter().enumerate() {
        let mut e = engine(52_101_000 + index as u64);
        let egg = inject_permanent_on_battlefield(&mut e, 0, id);
        give_mana(&mut e, 0, colorless(1));
        let hand_before = e.state.players[0].hand.len();
        let before = e.state.command_index;
        e.apply_scenario_command(0, &activate_ability_for(&e, egg, 0, vec![]))
            .expect_err("one mana cannot pay {2}");
        assert_eq!(e.state.command_index, before, "{id}");
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 1), "{id}: no mana spent");
        assert_eq!(e.state.objects[&egg].zone, Zone::Battlefield, "{id}");
        assert!(!e.state.objects[&egg].tapped, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{id}");

        let mut tapped = engine(52_102_000 + index as u64);
        let egg = inject_permanent_on_battlefield(&mut tapped, 0, id);
        tapped.state.objects.get_mut(&egg).unwrap().tapped = true;
        give_mana(&mut tapped, 0, colorless(2));
        let before = tapped.state.command_index;
        tapped
            .apply_scenario_command(0, &activate_ability_for(&tapped, egg, 0, vec![]))
            .expect_err("a tapped Egg cannot pay {T}");
        assert_eq!(tapped.state.command_index, before, "{id}");
        assert_eq!(pool(&tapped), (0, 0, 0, 0, 0, 2), "{id}: no mana spent");
        assert_eq!(tapped.state.objects[&egg].zone, Zone::Battlefield, "{id}");
    }
}

#[test]
fn odyssey_egg_mana_empties_at_the_end_of_the_step() {
    let (id, expected) = CASES[0];
    let mut e = engine(52_103_000);
    let egg = inject_permanent_on_battlefield(&mut e, 0, id);
    give_mana(&mut e, 0, colorless(2));
    e.apply_scenario_command(0, &activate_ability_for(&e, egg, 0, vec![]))
        .expect("activate");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e), expected, "mana is in the pool after resolution");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "CR 500.4 empties unused mana when the step ends"
    );
}
