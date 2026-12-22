//! Actual-card scenarios for the queue-v150 player-damage cohort.
//!
//! Sizzle and Breath of Malfegor deal fixed damage to each opponent; Flame Rift deals fixed
//! damage to each player. Expectations are printed Oracle values. CR 120.2/120.3 (damage to
//! players), 119.2/120.3a (damage causes life loss), 608.2c (one resolution instruction),
//! 614.1a and 615.1 (prevention shields) govern. No card has a pinned ruling.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};

struct Case {
    id: &'static str,
    mana: ManaGift,
    amount: u32,
    each_player: bool,
}

const fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "sizzle",
            mana: mana(0, 0, 0, 1, 0, 2),
            amount: 3,
            each_player: false,
        },
        Case {
            id: "breath_of_malfegor",
            mana: mana(0, 0, 1, 1, 0, 3),
            amount: 5,
            each_player: false,
        },
        Case {
            id: "flame_rift",
            mana: mana(0, 0, 0, 1, 0, 1),
            amount: 4,
            each_player: true,
        },
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn three_player_main1(seed: u64) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("engine");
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

fn gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn cast(e: &mut GameEngine, case: &Case) {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    let pool = &e.state.players[0].mana_pool.unrestricted();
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
        "{}: exact printed cost",
        case.id
    );
}

fn resolve_three_player_stack(e: &mut GameEngine) {
    while !e.state.stack.is_empty() {
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass())
            .expect("three-player priority pass");
    }
}

#[test]
fn q150_player_damage_canary_simplest_sizzle_hits_each_opponent_only() {
    let case = case("sizzle");
    let mut e = three_player_main1(150_020_001);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let second = inject_creature_with_stats(&mut e, 2, "grizzly_bears", 2, 2);
    cast(&mut e, &case);
    assert_eq!(e.state.stack.len(), 1, "the spell waits on the stack");
    resolve_three_player_stack(&mut e);
    assert_eq!(
        e.state.players[0].life, 20,
        "the controller is not an opponent"
    );
    assert_eq!(e.state.players[1].life, 17);
    assert_eq!(e.state.players[2].life, 17);
    for creature in [own, first, second] {
        assert_eq!(
            e.state.objects[&creature].damage, 0,
            "the spell names only opponents, not creatures"
        );
        assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    }
    let spell = e
        .state
        .objects
        .values()
        .find(|object| object.card_id == "sizzle")
        .expect("spell object");
    assert_eq!(
        spell.zone,
        Zone::Graveyard,
        "the sorcery resolves to the graveyard"
    );
}

#[test]
fn q150_player_damage_canary_hardest_flame_rift_hits_every_player() {
    let case = case("flame_rift");
    let mut e = three_player_main1(150_020_002);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 8, 8);
    cast(&mut e, &case);
    resolve_three_player_stack(&mut e);
    assert_eq!(
        e.state.players[0].life, 16,
        "Flame Rift includes its controller"
    );
    assert_eq!(e.state.players[1].life, 16);
    assert_eq!(e.state.players[2].life, 16);
    assert_eq!(e.state.objects[&own].damage, 0, "no creature is damaged");
}

#[test]
fn q150_player_damage_cards_deal_exact_printed_amounts_to_their_scope() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = three_player_main1(150_021_000 + index as u64);
        cast(&mut e, case);
        resolve_three_player_stack(&mut e);
        let expected = if case.each_player {
            [20 - case.amount as i32; 3]
        } else {
            [20, 20 - case.amount as i32, 20 - case.amount as i32]
        };
        for (player, life) in expected.iter().enumerate() {
            assert_eq!(
                e.state.players[player].life, *life,
                "{}: player {player}",
                case.id
            );
        }
    }
}

#[test]
fn q150_player_damage_is_prevented_by_an_existing_shield() {
    let mut e = three_player_main1(150_022_001);
    inject_card_into_hand(&mut e, 0, "shieldmates_blessing");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "shieldmates_blessing");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast the prevention shield");
    resolve_three_player_stack(&mut e);
    assert_eq!(e.state.players[1].life, 20);

    cast(&mut e, &case("sizzle"));
    resolve_three_player_stack(&mut e);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20, "all three damage is prevented");
    assert_eq!(
        e.state.players[2].life, 17,
        "the other opponent still takes 3"
    );
}
