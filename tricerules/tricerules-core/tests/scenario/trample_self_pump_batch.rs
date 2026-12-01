//! Actual-card scenarios for the queue-v23 trample self-pump cohort.
//!
//! Expectations are printed Oracle values. CR 602.2 governs the activated pump,
//! CR 611.2c/613.4c apply the source-only modifier, CR 514.2 ends it, and
//! CR 702.19 grants trample.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_proto::ruled::v1::BlockPair;

struct Case {
    id: &'static str,
    mana: ManaGift,
    activation: ManaGift,
    body: (u32, u32),
    pump: (i32, i32),
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "almighty_brushwagg",
            mana: ManaGift {
                g: 1,
                ..Default::default()
            },
            activation: ManaGift {
                g: 1,
                c: 3,
                ..Default::default()
            },
            body: (1, 1),
            pump: (3, 3),
        },
        Case {
            id: "feral_ridgewolf",
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            activation: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            body: (1, 2),
            pump: (2, 0),
        },
        Case {
            id: "sun-collared_raptor",
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            activation: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            body: (1, 2),
            pump: (3, 0),
        },
    ]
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

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("mountain", &[])]);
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn cast_source(e: &mut GameEngine, case: &Case) -> u32 {
    give_mana(e, 0, gift(&case.mana));
    let _slot = inject_card_into_hand(e, 0, case.id);
    let hand_slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    assert_eq!(
        pool(e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cost",
        case.id
    );
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, case.id)
}

#[test]
fn trample_self_pump_batch_canary_cards_cast_and_apply_the_printed_keyword() {
    for case in cases()
        .into_iter()
        .filter(|case| matches!(case.id, "almighty_brushwagg" | "sun-collared_raptor"))
    {
        let mut e = engine(12_600_000);
        let source = cast_source(&mut e, &case);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert!(
            e.effective_has_keyword(source, Keyword::Trample),
            "{}: printed keyword",
            case.id
        );
        assert!(
            e.state.objects[&source].summoning_sick,
            "{}: freshly cast",
            case.id
        );
    }
}

#[test]
fn trample_self_pump_batch_cards_cast_with_exact_characteristics() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(12_610_000 + index as u64);
        let source = cast_source(&mut e, &case);
        assert_eq!(e.state.objects[&source].controller, 0, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
    }
}

#[test]
fn trample_self_pump_batch_cards_activate_only_the_source_with_the_printed_pump() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(12_620_000 + index as u64);
        let source = cast_source(&mut e, &case);
        let bystander = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
        give_mana(&mut e, 0, gift(&case.activation));
        apply_ability(&mut e, 0, source, 0, vec![])
            .unwrap_or_else(|error| panic!("{}: activate: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (
                Some((case.body.0 as i32 + case.pump.0) as u32),
                Some((case.body.1 as i32 + case.pump.1) as u32)
            ),
            "{}: printed pump",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(bystander),
                e.effective_toughness(bystander)
            ),
            (Some(3), Some(3)),
            "{}: source only",
            case.id
        );
    }
}

#[test]
fn trample_self_pump_batch_cards_stack_repeated_activations() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(12_630_000 + index as u64);
        let source = cast_source(&mut e, &case);
        give_mana(&mut e, 0, gift(&case.activation));
        apply_ability(&mut e, 0, source, 0, vec![])
            .unwrap_or_else(|error| panic!("{}: first activation: {error:?}", case.id));
        assert_eq!(
            e.state.stack.len(),
            1,
            "{}: first activation on the stack",
            case.id
        );
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: first payment", case.id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: no pump before resolution",
            case.id
        );
        give_mana(&mut e, 0, gift(&case.activation));
        apply_ability(&mut e, 0, source, 0, vec![])
            .unwrap_or_else(|error| panic!("{}: second activation: {error:?}", case.id));
        assert_eq!(
            e.state.stack.len(),
            2,
            "{}: both activations are pending",
            case.id
        );
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: second payment", case.id);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.effective_power(source),
            Some((case.body.0 as i32 + 2 * case.pump.0) as u32),
            "{}",
            case.id
        );
        assert_eq!(
            e.effective_toughness(source),
            Some((case.body.1 as i32 + 2 * case.pump.1) as u32),
            "{}",
            case.id
        );
    }
}

#[test]
fn trample_self_pump_batch_cards_reject_activation_without_the_exact_cost() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(12_640_000 + index as u64);
        let source = cast_source(&mut e, &case);
        let before = (e.effective_power(source), e.effective_toughness(source));
        assert!(
            apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
            "{}: no mana means no activation",
            case.id
        );
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            before,
            "{}: rejected activation leaves the body unchanged",
            case.id
        );
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn trample_self_pump_batch_cards_expire_the_pump_at_cleanup() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(12_650_000 + index as u64);
        let source = cast_source(&mut e, &case);
        give_mana(&mut e, 0, gift(&case.activation));
        apply_ability(&mut e, 0, source, 0, vec![]).expect("activate");
        resolve_entire_stack_two_player(&mut e);
        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: CR 514.2 restores the printed body",
            case.id
        );
    }
}

#[test]
fn trample_self_pump_batch_cards_trample_excess_after_the_printed_pump() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(12_640_000 + index as u64);
        let attacker = inject_creature_with_stats(&mut e, 0, case.id, case.body.0, case.body.1);
        give_mana(&mut e, 0, gift(&case.activation));
        apply_ability(&mut e, 0, attacker, 0, vec![])
            .unwrap_or_else(|error| panic!("{}: activate the pump: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        let pumped = (case.body.0 as i32 + case.pump.0) as u32;
        assert_eq!(e.effective_power(attacker), Some(pumped), "{}", case.id);
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the pumped trampler");
        e.apply_scenario_command(0, &pass())
            .expect("active pass attackers");
        e.apply_scenario_command(1, &pass())
            .expect("defender pass attackers");
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("declare the blocker");
        e.apply_scenario_command(0, &pass())
            .expect("active pass blockers");
        e.apply_scenario_command(1, &pass())
            .expect("defender pass blockers");
        let excess = pumped - 2;
        let life_before = e.state.players[1].life;
        e.apply_scenario_command(
            0,
            &assign_combat_damage_cmd_with_player(attacker, vec![(blocker, 2)], excess),
        )
        .expect("assign lethal and trample the excess");
        assert_eq!(
            e.state.players[1].life,
            life_before - i32::try_from(excess).expect("excess fits"),
            "{}: excess damage reaches the player",
            case.id
        );
        assert_eq!(
            e.state.objects[&blocker].zone,
            tricerules_core::Zone::Graveyard,
            "{}: the blocker dies",
            case.id
        );
    }
}
