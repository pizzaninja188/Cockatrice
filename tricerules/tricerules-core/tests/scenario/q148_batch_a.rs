//! Actual-card scenarios for the queue-v148 activation-limited self-pump cohort.
//!
//! Boreal Centaur, Frostwalla, Stalking Drone, Roterothopter, Wild Aesthir and Fire-Belly
//! Changeling each print one activated ability that pumps only the source and a printed per-turn
//! activation limit. Expectations are printed Oracle values. CR 107.4h ({S} from a snow source),
//! 107.4j ({C} is colorless mana), 602.1a/602.2 (activated ability and printed cost), 602.5b
//! (printed activation limit), 611.2c/613.4c (self pump), 702.9a (flying), 702.7 (first strike),
//! 702.73 (changeling CDA), 702.114a (devoid CDA) and 514.2 (cleanup).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CharacteristicDefiningAbility, Color, Keyword};
use tricerules_core::{TurnStep, Zone};

struct Case {
    id: &'static str,
    power: u32,
    toughness: u32,
    pump_power: u32,
    pump_toughness: u32,
    max_activations: u32,
}

fn cases() -> [Case; 6] {
    [
        Case {
            id: "boreal_centaur",
            power: 2,
            toughness: 2,
            pump_power: 1,
            pump_toughness: 1,
            max_activations: 1,
        },
        Case {
            id: "frostwalla",
            power: 2,
            toughness: 2,
            pump_power: 2,
            pump_toughness: 2,
            max_activations: 1,
        },
        Case {
            id: "stalking_drone",
            power: 2,
            toughness: 2,
            pump_power: 1,
            pump_toughness: 2,
            max_activations: 1,
        },
        Case {
            id: "roterothopter",
            power: 0,
            toughness: 2,
            pump_power: 1,
            pump_toughness: 0,
            max_activations: 2,
        },
        Case {
            id: "wild_aesthir",
            power: 1,
            toughness: 1,
            pump_power: 2,
            pump_toughness: 0,
            max_activations: 1,
        },
        Case {
            id: "fire-belly_changeling",
            power: 1,
            toughness: 1,
            pump_power: 1,
            pump_toughness: 0,
            max_activations: 2,
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with(
            "snow-covered_forest",
            &[
                "boreal_centaur",
                "frostwalla",
                "stalking_drone",
                "roterothopter",
                "wild_aesthir",
                "fire-belly_changeling",
                "grizzly_bears",
            ],
        ),
        deck_with("snow-covered_forest", &["grizzly_bears"]),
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

fn advance_to_next_own_main1(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..320 {
        if e.state.turn_instance > starting_turn
            && e.state.active_player_id() == 0
            && e.state.turn_step == TurnStep::Main1
            && e.state.priority_player_id() == 0
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        e.apply_scenario_command(priority, &pass())
            .expect("advance to the next own main phase");
    }
    panic!("turn advancement stalled before the next own main phase");
}

/// Tap a snow-covered Forest for one green mana with snow provenance.
fn tap_snow_green(e: &mut GameEngine) -> u32 {
    let land = inject_permanent_on_battlefield(e, 0, "snow-covered_forest");
    let before = e.state.players[0].mana_pool.unrestricted().green;
    apply_ability(e, 0, land, 0, vec![]).expect("tap the snow-covered forest for green mana");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().green,
        before + 1,
        "the snow-covered forest adds one green mana"
    );
    land
}

fn pump(e: &mut GameEngine, case: &Case, source: u32) {
    apply_ability(e, 0, source, 0, vec![])
        .unwrap_or_else(|error| panic!("{}: activate: {error}", case.id));
    resolve_entire_stack_two_player(e);
}

#[test]
fn q148_pump_canary_simplest_frostwalla_pays_snow_mana_and_pumps() {
    let mut e = engine(148_010_001);
    let source = move_ready_to_battlefield(&mut e, 0, "frostwalla");
    let case = &cases()[1];
    tap_snow_green(&mut e);
    pump(&mut e, case, source);

    assert_eq!(
        e.effective_power(source),
        Some(case.power + case.pump_power),
        "+2/+2 until end of turn"
    );
    assert_eq!(
        e.effective_toughness(source),
        Some(case.toughness + case.pump_toughness)
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().green,
        0,
        "the snow mana paid {{S}}"
    );
    assert!(e.state.stack.is_empty(), "the pump resolves");
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
}

#[test]
fn q148_pump_canary_hardest_fire_belly_changeling_two_activations() {
    let mut e = engine(148_010_002);
    let source = move_ready_to_battlefield(&mut e, 0, "fire-belly_changeling");
    let other = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            ..Default::default()
        },
    );

    let case = &cases()[5];
    pump(&mut e, case, source);
    pump(&mut e, case, source);
    assert_eq!(
        e.effective_power(source),
        Some(case.power + 2 * case.pump_power),
        "two printed activations pump twice"
    );
    assert_eq!(
        e.effective_toughness(source),
        Some(case.toughness + 2 * case.pump_toughness),
        "the printed pump leaves toughness unchanged"
    );
    assert_eq!(e.effective_power(other), Some(2), "only the source pumps");

    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let before = e.state.command_index;
    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect_err("the printed limit allows only two activations each turn");
    assert_eq!(
        e.state.command_index, before,
        "the rejected activation changes nothing"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "the rejected activation keeps its mana"
    );
    assert_eq!(
        e.effective_power(source),
        Some(case.power + 2 * case.pump_power)
    );
}

#[test]
fn q148_pump_snow_cards_reject_nonsnow_mana_without_changing_state() {
    for (index, id) in ["boreal_centaur", "frostwalla"].into_iter().enumerate() {
        let mut e = engine(148_011_000 + index as u64);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        let plain = inject_permanent_on_battlefield(&mut e, 0, "forest");
        apply_ability(&mut e, 0, plain, 0, vec![]).expect("tap the ordinary forest");
        let pool_before = format!("{:?}", e.state.players[0].mana_pool);

        assert!(
            apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
            "{id}: ordinary green mana cannot pay {{S}}"
        );
        assert_eq!(format!("{:?}", e.state.players[0].mana_pool), pool_before);
        assert_eq!(e.effective_power(source), Some(2), "{id}: no pump");

        // The same object and controller succeed once a snow source supplies the difference.
        tap_snow_green(&mut e);
        apply_ability(&mut e, 0, source, 0, vec![])
            .unwrap_or_else(|error| panic!("{id}: snow activation: {error}"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.effective_power(source),
            Some(2 + cases()[index].pump_power),
            "{id}: snow activation applies the printed pump"
        );
    }
}

#[test]
fn q148_pump_stalking_drone_pays_colorless_and_stays_colorless() {
    let mut e = engine(148_012_001);
    let source = move_ready_to_battlefield(&mut e, 0, "stalking_drone");
    assert_eq!(e.effective_power(source), Some(2));
    assert_eq!(e.effective_toughness(source), Some(2));
    assert!(
        e.characteristics(source)
            .expect("drone characteristics")
            .colors
            .is_empty(),
        "CR 702.114a: the drone is colorless on the battlefield"
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let case = &cases()[2];
    pump(&mut e, case, source);
    assert_eq!(
        e.effective_power(source),
        Some(case.power + case.pump_power),
        "+1/+2"
    );
    assert_eq!(
        e.effective_toughness(source),
        Some(case.toughness + case.pump_toughness)
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "the printed {{C}} cost is paid"
    );

    advance_to_next_own_main1(&mut e);
    assert_eq!(e.effective_power(source), Some(2), "the +1 power ended");
    assert_eq!(
        e.effective_toughness(source),
        Some(2),
        "the +2 toughness ended"
    );
}

#[test]
fn q148_pump_roterothopter_is_flying_and_activates_twice() {
    let mut e = engine(148_013_001);
    let source = move_ready_to_battlefield(&mut e, 0, "roterothopter");
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    // Six colorless: four for the printed two activations and two left for the rejected third.
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 6,
            ..Default::default()
        },
    );

    let case = &cases()[3];
    for activation in 1..=case.max_activations {
        pump(&mut e, case, source);
        assert_eq!(
            e.effective_power(source),
            Some(case.power + activation * case.pump_power)
        );
        assert_eq!(
            e.state.players[0].mana_pool.unrestricted().colorless,
            6 - 2 * activation,
            "each activation pays the printed {{2}}"
        );
    }
    assert_eq!(
        e.effective_toughness(source),
        Some(case.toughness),
        "the printed +1/+0 leaves toughness unchanged"
    );

    // The limit, not mana, rejects the third activation: two mana is still floating.
    let before = e.state.command_index;
    e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
        .expect_err("no more than twice each turn");
    assert_eq!(e.state.command_index, before);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        2,
        "the rejected activation keeps its mana"
    );
    assert_eq!(
        e.effective_power(source),
        Some(case.power + case.max_activations * case.pump_power)
    );

    // The printed per-turn count resets with the turn and the pump ends during cleanup.
    advance_to_next_own_main1(&mut e);
    assert_eq!(
        e.effective_power(source),
        Some(0),
        "the pump ended during cleanup"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    pump(&mut e, case, source);
    assert_eq!(e.effective_power(source), Some(1), "first activation");
    pump(&mut e, case, source);
    assert_eq!(
        e.effective_power(source),
        Some(2),
        "the next turn has the full two activations again"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "two more {{2}} activations paid from the four granted mana"
    );
}

#[test]
fn q148_pump_once_per_turn_cards_reject_a_second_activation_with_mana_available() {
    // Each PerTurn(1) card succeeds once, then rejects a second activation while the mana for it
    // is still floating, so the rejection cannot be an affordability failure.
    for (index, id) in [
        "boreal_centaur",
        "frostwalla",
        "stalking_drone",
        "wild_aesthir",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(148_016_000 + index as u64);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        match id {
            "boreal_centaur" | "frostwalla" => {
                inject_permanent_on_battlefield(&mut e, 0, "snow-covered_forest");
                inject_permanent_on_battlefield(&mut e, 0, "snow-covered_forest");
                for _ in 0..2 {
                    let land = e.state.players[0]
                        .battlefield
                        .iter()
                        .copied()
                        .find(|oid| {
                            e.state.objects[oid].card_id == "snow-covered_forest"
                                && !e.state.objects[oid].tapped
                        })
                        .expect("an untapped snow-covered forest");
                    apply_ability(&mut e, 0, land, 0, vec![]).expect("tap for snow green");
                }
                assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 2);
            }
            "stalking_drone" => give_mana(
                &mut e,
                0,
                ManaGift {
                    c: 2,
                    ..Default::default()
                },
            ),
            "wild_aesthir" => give_mana(
                &mut e,
                0,
                ManaGift {
                    w: 4,
                    ..Default::default()
                },
            ),
            other => panic!("unknown card {other}"),
        }
        let case = cases()
            .into_iter()
            .find(|case| case.id == id)
            .expect("case");
        pump(&mut e, &case, source);
        assert_eq!(
            e.effective_power(source),
            Some(case.power + case.pump_power),
            "{id}: the first activation pumps"
        );
        let pool_before = format!("{:?}", e.state.players[0].mana_pool);
        let before = e.state.command_index;
        e.apply_scenario_command(0, &activate_ability_for(&e, source, 0, vec![]))
            .expect_err("the printed once-each-turn limit rejects the second activation");
        assert_eq!(e.state.command_index, before, "{id}: no state change");
        assert_eq!(
            format!("{:?}", e.state.players[0].mana_pool),
            pool_before,
            "{id}: the second activation costs nothing because it is rejected"
        );
        let leftover = &e.state.players[0].mana_pool.unrestricted();
        let (green, colorless, white) = (leftover.green, leftover.colorless, leftover.white);
        assert_eq!(
            (green, colorless, white),
            match id {
                "boreal_centaur" | "frostwalla" => (1, 0, 0),
                "stalking_drone" => (0, 1, 0),
                _ => (0, 0, 2),
            },
            "{id}: the exact printed cost left one activation's mana in the pool"
        );
        assert_eq!(
            e.effective_power(source),
            Some(case.power + case.pump_power),
            "{id}: still one pump"
        );
    }
}

#[test]
fn q148_pump_wild_aesthir_prints_flying_first_strike_and_two_symbol_cost() {
    let mut e = engine(148_014_001);
    let source = move_ready_to_battlefield(&mut e, 0, "wild_aesthir");
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    assert!(e.effective_has_keyword(source, Keyword::FirstStrike));
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 2,
            ..Default::default()
        },
    );

    pump(&mut e, &cases()[4], source);
    assert_eq!(e.effective_power(source), Some(3), "+2/+0");
    assert_eq!(e.effective_toughness(source), Some(1));
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().white,
        0,
        "both printed white symbols are paid"
    );
}

#[test]
fn q148_pump_changeling_and_devoid_are_characteristic_defining_abilities() {
    let mut e = engine(148_015_001);
    let changeling = move_ready_to_battlefield(&mut e, 0, "fire-belly_changeling");
    assert!(
        e.characteristics(changeling)
            .expect("changeling characteristics")
            .has_type("Dragon"),
        "CR 702.73: a changeling is every creature type"
    );
    let drone = move_ready_to_battlefield(&mut e, 0, "stalking_drone");
    assert_eq!(
        e.characteristics(drone)
            .expect("drone characteristics")
            .colors,
        Vec::<Color>::new(),
        "CR 702.114a: devoid is colorless on the battlefield"
    );

    let registry = tricerules_cards::registry::global();
    assert_eq!(
        registry
            .get("fire-belly_changeling")
            .expect("registered")
            .primary_face()
            .characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Changeling]
    );
    assert_eq!(
        registry
            .get("stalking_drone")
            .expect("registered")
            .primary_face()
            .characteristic_defining_abilities,
        [CharacteristicDefiningAbility::Devoid]
    );
}
