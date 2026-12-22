//! Actual-card scenarios for the queue-v152 prototype cohort.
//!
//! Each card is one normal face with a printed prototype inset. A normal cast uses the colorless
//! main characteristics; a prototyped cast uses the inset cost, color, power and toughness while
//! keeping the printed abilities and types. Expectations are the pinned Oracle values, not the
//! definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_cards::Color;
use tricerules_proto::ruled::v1::ruled_command::Cmd;

fn game(seed: u64) -> GameEngine {
    let deck = deck_with("mountain", &[]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck.clone(), deck]),
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cast_prototype(
    engine: &mut GameEngine,
    card: &str,
    prototyped: bool,
    mana: ManaGift,
    artifacts: usize,
) -> u32 {
    for _ in 0..artifacts {
        inject_creature_on_battlefield(engine, 0, "ornithopter");
    }
    let source = inject_card_into_hand(engine, 0, card);
    give_mana(engine, 0, mana);
    let slot = hand_index_for_card(engine, 0, card);
    let mut command = cast_spell(slot, vec![]);
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        unreachable!("cast helper creates a CastSpell command")
    };
    cast.prototyped = prototyped;
    engine
        .apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_entire_stack_two_player(engine);
    source
}

#[test]
fn q152_prototype_canary_simplest_goring_warplow_uses_the_selected_characteristics() {
    for (prototyped, power, toughness, colors, mana_value) in [
        (false, 5, 4, vec![], 6),
        (true, 1, 1, vec![Color::Black], 2),
    ] {
        let mut engine = game(152_001_000 + prototyped as u64);
        let mana = if prototyped {
            gift(0, 0, 1, 0, 0, 1)
        } else {
            gift(0, 0, 0, 0, 0, 6)
        };
        let source = cast_prototype(&mut engine, "goring_warplow", prototyped, mana, 0);
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Battlefield
        );
        assert_eq!(engine.state.objects[&source].prototyped, prototyped);
        assert_eq!(engine.effective_power(source), Some(power));
        assert_eq!(engine.effective_toughness(source), Some(toughness));
        let characteristics = engine.characteristics(source).unwrap();
        assert_eq!(characteristics.colors, colors);
        assert_eq!(characteristics.mana_value, mana_value);
        assert_eq!(characteristics.keywords, vec![Keyword::Deathtouch]);
    }
}

#[test]
fn q152_prototype_canary_hardest_frogmyr_enforcer_keeps_affinity_in_both_modes() {
    for (prototyped, power, toughness, colors, mana_value) in
        [(false, 4, 4, vec![], 7), (true, 2, 2, vec![Color::Red], 4)]
    {
        let mut engine = game(152_002_000 + prototyped as u64);
        let mana = if prototyped {
            gift(0, 0, 0, 1, 0, 1)
        } else {
            gift(0, 0, 0, 0, 0, 5)
        };
        let source = cast_prototype(&mut engine, "frogmyr_enforcer", prototyped, mana, 2);
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Battlefield
        );
        assert_eq!(engine.state.objects[&source].prototyped, prototyped);
        assert_eq!(engine.effective_power(source), Some(power));
        assert_eq!(engine.effective_toughness(source), Some(toughness));
        let characteristics = engine.characteristics(source).unwrap();
        assert_eq!(characteristics.colors, colors);
        assert_eq!(characteristics.mana_value, mana_value);
    }
}

#[test]
fn q152_prototype_cards_use_their_exact_printed_bodies_in_both_modes() {
    struct Case {
        id: &'static str,
        normal_mana: ManaGift,
        normal: (u32, u32, u32, Vec<Color>, Vec<Keyword>),
        proto_mana: ManaGift,
        proto: (u32, u32, u32, Vec<Color>, Vec<Keyword>),
    }
    let cases = [
        Case {
            id: "blitz_automaton",
            normal_mana: gift(0, 0, 0, 0, 0, 7),
            normal: (6, 4, 7, vec![], vec![Keyword::Haste]),
            proto_mana: gift(0, 0, 0, 1, 0, 2),
            proto: (3, 2, 3, vec![Color::Red], vec![Keyword::Haste]),
        },
        Case {
            id: "combat_thresher",
            normal_mana: gift(0, 0, 0, 0, 0, 7),
            normal: (3, 3, 7, vec![], vec![Keyword::DoubleStrike]),
            proto_mana: gift(1, 0, 0, 0, 0, 2),
            proto: (1, 1, 3, vec![Color::White], vec![Keyword::DoubleStrike]),
        },
        Case {
            id: "rust_goliath",
            normal_mana: gift(0, 0, 0, 0, 0, 10),
            normal: (10, 10, 10, vec![], vec![Keyword::Reach, Keyword::Trample]),
            proto_mana: gift(0, 0, 0, 0, 2, 3),
            proto: (
                3,
                5,
                5,
                vec![Color::Green],
                vec![Keyword::Reach, Keyword::Trample],
            ),
        },
        Case {
            id: "fallaji_dragon_engine",
            normal_mana: gift(0, 0, 0, 0, 0, 8),
            normal: (5, 5, 8, vec![], vec![Keyword::Flying]),
            proto_mana: gift(0, 0, 0, 1, 0, 2),
            proto: (1, 3, 3, vec![Color::Red], vec![Keyword::Flying]),
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        for (prototyped, mana, (power, toughness, mana_value, colors, keywords)) in [
            (false, case.normal_mana, case.normal.clone()),
            (true, case.proto_mana, case.proto.clone()),
        ] {
            let mut engine = game(152_003_000 + index as u64 * 2 + prototyped as u64);
            let source = cast_prototype(&mut engine, case.id, prototyped, mana, 0);
            assert_eq!(
                engine.state.objects[&source].zone,
                tricerules_core::Zone::Battlefield,
                "{}",
                case.id
            );
            assert_eq!(engine.effective_power(source), Some(power), "{}", case.id);
            assert_eq!(
                engine.effective_toughness(source),
                Some(toughness),
                "{}",
                case.id
            );
            let characteristics = engine.characteristics(source).unwrap();
            assert_eq!(characteristics.colors, colors, "{}", case.id);
            assert_eq!(characteristics.mana_value, mana_value, "{}", case.id);
            assert_eq!(characteristics.keywords, keywords, "{}", case.id);
        }
    }
}

#[test]
fn q152_prototype_combat_thresher_draws_on_entry_in_both_modes() {
    for prototyped in [false, true] {
        let mut engine = game(152_004_000 + prototyped as u64);
        let mana = if prototyped {
            gift(1, 0, 0, 0, 0, 2)
        } else {
            gift(0, 0, 0, 0, 0, 7)
        };
        let before = engine.state.players[0].library.len();
        cast_prototype(&mut engine, "combat_thresher", prototyped, mana, 0);
        assert_eq!(
            engine.state.players[0].library.len(),
            before - 1,
            "the entry trigger draws one card"
        );
    }
}

#[test]
fn q152_prototype_fallaji_dragon_engine_keeps_its_self_pump_in_both_modes() {
    for (prototyped, base_power) in [(false, 5), (true, 1)] {
        let mut engine = game(152_005_000 + prototyped as u64);
        let mana = if prototyped {
            gift(0, 0, 0, 1, 0, 2)
        } else {
            gift(0, 0, 0, 0, 0, 8)
        };
        let source = cast_prototype(&mut engine, "fallaji_dragon_engine", prototyped, mana, 0);
        give_mana(&mut engine, 0, gift(0, 0, 0, 0, 0, 2));
        engine
            .apply_scenario_command(0, &activate_ability_for(&engine, source, 0, vec![]))
            .expect("activate the printed self-pump");
        pass_priority_round(&mut engine);
        assert_eq!(engine.effective_power(source), Some(base_power + 1));
        assert_eq!(
            engine.effective_toughness(source),
            Some(if prototyped { 3 } else { 5 })
        );
    }
}
