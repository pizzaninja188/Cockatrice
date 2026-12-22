//! Actual-card scenarios for the queue-v184 three-family batch.
//!
//! * `q184-01-attack-flying-grant`: Trained Condor, Heavenly Qilin, Trusted Pegasus,
//!   Roc Charger.
//! * `q184-02-dies-simple-effects`: Tattered Mummy, Blistergrub, Sell-Sword Brute,
//!   Smoldering Efreet, Youthful Scholar, Bogardan Firefiend, Infectious Host.
//! * `q184-03-etb-team-pump-and-keywords`: Viashino Firstblade, Minotaur Skullcleaver,
//!   Dawnfeather Eagle, Angel of the Dawn, Drogskol Shieldmate, Loxodon Sergeant,
//!   Thundering Ceratok.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Evasion, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, RuledCommand, TargetRef, TargetRefKind};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("island", &[])]);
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

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn choose_permanent_target(object_id: u32) -> RuledCommand {
    choose_trigger_target(vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }])
}

fn put_ready(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    move_ready_to_battlefield(e, player, card)
}

fn assert_battlefield(e: &GameEngine, ids: &[u32], label: &str) {
    for id in ids {
        assert_eq!(
            e.state.objects[id].zone,
            Zone::Battlefield,
            "{label}: object {id} remains on the battlefield"
        );
    }
}

fn zone_counts(e: &GameEngine, player: usize) -> (usize, usize, usize) {
    let p = &e.state.players[player];
    (p.hand.len(), p.library.len(), p.graveyard.len())
}

fn cast_creature_at_cost(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolves onto the battlefield"
    );
    card_oid
}

fn kill_with_murder(e: &mut GameEngine, caster: usize, source: u32) {
    inject_card_into_hand(e, caster, "murder");
    give_mana(e, caster as i32, mana(0, 0, 2, 0, 0, 1));
    let murder = hand_index_for_card(e, caster, "murder");
    e.apply_scenario_command(caster as i32, &cast_spell(murder, target_object(source)))
        .expect("destroy the source");
    resolve_entire_stack_two_player(e);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
}

fn advance_to_declare_attackers_without_injection(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    for _ in 0..e.state.players.len() {
        if e.state.turn_step == tricerules_core::TurnStep::DeclareAttackers {
            return;
        }
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass())
            .expect("pass in beginning of combat");
    }
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
}

fn advance_to_postcombat_main(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..160 {
        if e.state.turn_instance == starting_turn
            && e.state.active_player_id() == 0
            && e.state.turn_step == TurnStep::Main2
            && e.state.priority_player_id() == 0
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        e.apply_scenario_command(priority, &pass())
            .expect("advance to the postcombat main");
    }
    panic!("turn advancement stalled before the postcombat main");
}

fn advance_to_next_upkeep(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..240 {
        if e.state.turn_instance > starting_turn && e.state.turn_step == TurnStep::Upkeep {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        e.apply_scenario_command(priority, &pass())
            .expect("advance to the next upkeep");
    }
    panic!("turn advancement stalled before the next upkeep");
}

fn choose_player_target(player_index: usize) -> RuledCommand {
    choose_trigger_target(vec![TargetRef {
        object_id: player_index as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }])
}

fn resolve_entire_stack_all(e: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        pass_priority_round(e);
    }
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else {
        m.g -= 1;
    }
    m
}

// ============================================================================
// Family 1: attack triggers that grant flying
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum FlyingTargetScope {
    AnotherControlled,
    AttackingWithoutFlying,
}

struct AttackFlyingCase {
    id: &'static str,
    cost: ManaGift,
    body: (u32, u32),
    scope: FlyingTargetScope,
}

fn attack_flying_cases() -> [AttackFlyingCase; 4] {
    [
        AttackFlyingCase {
            id: "trained_condor",
            cost: mana(0, 1, 0, 0, 0, 2),
            body: (2, 1),
            scope: FlyingTargetScope::AnotherControlled,
        },
        AttackFlyingCase {
            id: "heavenly_qilin",
            cost: mana(1, 0, 0, 0, 0, 2),
            body: (2, 2),
            scope: FlyingTargetScope::AnotherControlled,
        },
        AttackFlyingCase {
            id: "trusted_pegasus",
            cost: mana(1, 0, 0, 0, 0, 2),
            body: (2, 2),
            scope: FlyingTargetScope::AttackingWithoutFlying,
        },
        AttackFlyingCase {
            id: "roc_charger",
            cost: mana(1, 0, 0, 0, 0, 2),
            body: (1, 3),
            scope: FlyingTargetScope::AttackingWithoutFlying,
        },
    ]
}

#[test]
fn q184_attack_flying_cards_cast_at_exact_costs_and_printed_bodies() {
    for (index, case) in attack_flying_cases().into_iter().enumerate() {
        let mut e = engine(184_020_000 + index as u64);
        let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let p1_before = zone_counts(&e, 1);
        let card = cast_creature_at_cost(&mut e, case.id, case.cost);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert!(
            e.effective_has_keyword(card, Keyword::Flying),
            "{}: printed flying",
            case.id
        );
        assert_battlefield(&e, &[card, bystander], case.id);
        assert_eq!(zone_counts(&e, 1), p1_before, "{}: opponent zones", case.id);
        assert_eq!(
            (
                e.effective_power(bystander),
                e.effective_toughness(bystander)
            ),
            (Some(2), Some(2)),
            "{}: bystander body",
            case.id
        );
        assert!(!e.effective_has_keyword(bystander, Keyword::Flying));
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
}

#[test]
fn q184_attack_flying_cards_enforce_printed_target_scopes() {
    for (index, case) in attack_flying_cases().into_iter().enumerate() {
        let mut e = engine(184_021_000 + index as u64);
        let source = put_ready(&mut e, 0, case.id);
        let own_a = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let own_b = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let p0_zones = zone_counts(&e, 0);
        let p1_zones = zone_counts(&e, 1);
        advance_to_declare_attackers_without_injection(&mut e);
        let attackers = match case.scope {
            FlyingTargetScope::AnotherControlled => vec![source],
            FlyingTargetScope::AttackingWithoutFlying => vec![source, own_a],
        };
        let batch = e
            .apply_scenario_command(0, &declare_attackers(attackers))
            .expect("declare attackers");
        assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
        let key = (source as u64) << 32;
        let targets = &batch
            .legal_by_player
            .get(&0)
            .expect("active player legal actions")
            .valid_targets_by_ability
            .get(&key)
            .expect("attack trigger target set");
        let ids = &targets.groups[0].valid_permanent_ids;
        match case.scope {
            FlyingTargetScope::AnotherControlled => {
                assert_eq!(ids.len(), 2, "{}: both other controlled creatures", case.id);
                assert!(ids.contains(&own_a), "{}: {own_a}", case.id);
                assert!(ids.contains(&own_b), "{}: {own_b}", case.id);
                assert!(
                    !ids.contains(&source),
                    "{}: another excludes itself",
                    case.id
                );
                assert!(
                    !ids.contains(&opponent),
                    "{}: not an opponent creature",
                    case.id
                );
            }
            FlyingTargetScope::AttackingWithoutFlying => {
                assert_eq!(
                    ids,
                    &vec![own_a],
                    "{}: only the other attacking creature without flying",
                    case.id
                );
            }
        }
        assert!(
            e.apply_scenario_command(0, &choose_permanent_target(source))
                .is_err(),
            "{}: source is not a legal target",
            case.id
        );
        assert!(
            e.apply_scenario_command(0, &choose_permanent_target(opponent))
                .is_err(),
            "{}: opponent creature is not a legal target",
            case.id
        );
        assert!(
            e.apply_scenario_command(0, &choose_player_target(1))
                .is_err(),
            "{}: a player is not a legal target",
            case.id
        );
        assert_eq!(
            e.state.pending_triggers.len(),
            1,
            "{}: rejected targets leave the trigger pending",
            case.id
        );
        let chosen = match case.scope {
            FlyingTargetScope::AnotherControlled => own_a,
            FlyingTargetScope::AttackingWithoutFlying => own_a,
        };
        e.apply_scenario_command(0, &choose_permanent_target(chosen))
            .expect("choose a legal target");
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.effective_has_keyword(chosen, Keyword::Flying),
            "{}: chosen target gains flying",
            case.id
        );
        match case.scope {
            FlyingTargetScope::AnotherControlled => {
                assert!(
                    !e.effective_has_keyword(own_b, Keyword::Flying),
                    "{}: unchosen friendly creature is unaffected",
                    case.id
                );
                assert_eq!(
                    (e.effective_power(own_a), e.effective_toughness(own_a)),
                    (Some(2), Some(2)),
                    "{}: no P/T modification",
                    case.id
                );
            }
            FlyingTargetScope::AttackingWithoutFlying => {
                assert!(
                    !e.effective_has_keyword(own_b, Keyword::Flying),
                    "{}: nonattacking friendly creature is unaffected",
                    case.id
                );
            }
        }
        assert!(
            !e.effective_has_keyword(opponent, Keyword::Flying),
            "{}: opponent's creature is unaffected",
            case.id
        );
        assert!(e.effective_has_keyword(source, Keyword::Flying));
        assert_battlefield(&e, &[source, own_a, own_b, opponent], case.id);
        assert_eq!(zone_counts(&e, 0), p0_zones, "{}: player 0 zones", case.id);
        assert_eq!(zone_counts(&e, 1), p1_zones, "{}: player 1 zones", case.id);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
}

#[test]
fn q184_attack_flying_cards_offer_no_target_when_none_is_legal() {
    for (index, case) in attack_flying_cases().into_iter().enumerate() {
        let mut e = engine(184_022_000 + index as u64);
        let source = put_ready(&mut e, 0, case.id);
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let p0_zones = zone_counts(&e, 0);
        let p1_zones = zone_counts(&e, 1);
        advance_to_declare_attackers_without_injection(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![source]))
            .expect("declare the sole attacker");
        assert!(
            e.state.pending_triggers.is_empty(),
            "{}: a mandatory-target trigger with no legal target is not put on the stack",
            case.id
        );
        assert!(
            !e.effective_has_keyword(opponent, Keyword::Flying),
            "{}",
            case.id
        );
        assert_battlefield(&e, &[source, opponent], case.id);
        assert_eq!(zone_counts(&e, 0), p0_zones, "{}: player 0 zones", case.id);
        assert_eq!(zone_counts(&e, 1), p1_zones, "{}: player 1 zones", case.id);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
}

#[test]
fn q184_attack_flying_cards_expire_at_cleanup() {
    for (index, case) in attack_flying_cases().into_iter().enumerate() {
        let mut e = engine(184_023_000 + index as u64);
        let source = put_ready(&mut e, 0, case.id);
        let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let p0_zones = zone_counts(&e, 0);
        let p1_zones = zone_counts(&e, 1);
        advance_to_declare_attackers_without_injection(&mut e);
        let attackers = match case.scope {
            FlyingTargetScope::AnotherControlled => vec![source],
            FlyingTargetScope::AttackingWithoutFlying => vec![source, target],
        };
        e.apply_scenario_command(0, &declare_attackers(attackers))
            .expect("declare attackers");
        e.apply_scenario_command(0, &choose_permanent_target(target))
            .expect("choose the target");
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.effective_has_keyword(target, Keyword::Flying),
            "{}",
            case.id
        );
        advance_to_postcombat_main(&mut e);
        assert!(
            e.effective_has_keyword(target, Keyword::Flying),
            "{}: grant survives end of combat",
            case.id
        );
        assert_battlefield(&e, &[source, target, opponent], case.id);
        advance_to_next_upkeep(&mut e);
        assert!(
            !e.effective_has_keyword(target, Keyword::Flying),
            "{}: cleanup ends the flying grant",
            case.id
        );
        assert!(
            e.effective_has_keyword(source, Keyword::Flying),
            "{}: printed flying remains",
            case.id
        );
        assert!(
            !e.effective_has_keyword(opponent, Keyword::Flying),
            "{}: bystander creature was never granted flying",
            case.id
        );
        assert_battlefield(&e, &[source, target, opponent], case.id);
        assert_eq!(zone_counts(&e, 0), p0_zones, "{}: player 0 zones", case.id);
        assert_eq!(zone_counts(&e, 1), p1_zones, "{}: player 1 zones", case.id);
    }
}

#[test]
fn q184_attack_flying_cards_fizzle_on_a_stale_target() {
    for (index, case) in attack_flying_cases().into_iter().enumerate() {
        let mut e = engine(184_024_000 + index as u64);
        let source = put_ready(&mut e, 0, case.id);
        let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let p0_zones = zone_counts(&e, 0);
        let p1_zones = zone_counts(&e, 1);
        advance_to_declare_attackers_without_injection(&mut e);
        let attackers = match case.scope {
            FlyingTargetScope::AnotherControlled => vec![source],
            FlyingTargetScope::AttackingWithoutFlying => vec![source, target],
        };
        e.apply_scenario_command(0, &declare_attackers(attackers))
            .expect("declare attackers");
        assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
        e.apply_scenario_command(0, &choose_permanent_target(target))
            .expect("choose the target");
        move_permanent_to_graveyard(&mut e, 0, target);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        assert!(
            !e.effective_has_keyword(bystander, Keyword::Flying),
            "{}: stale target grants nothing and other creatures are unaffected",
            case.id
        );
        assert_battlefield(&e, &[source, bystander, opponent], case.id);
        assert!(e.effective_has_keyword(source, Keyword::Flying));
        let p0_after = zone_counts(&e, 0);
        assert_eq!(
            (p0_after.0, p0_after.1),
            (p0_zones.0, p0_zones.1),
            "{}: player 0 hand and library preserved",
            case.id
        );
        assert_eq!(
            p0_after.2,
            p0_zones.2 + 1,
            "{}: only the stale target moved to the graveyard",
            case.id
        );
        assert_eq!(zone_counts(&e, 1), p1_zones, "{}: player 1 zones", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
}

// ============================================================================
// Family 2: dies triggers with simple one-effect instructions
// ============================================================================

struct DiesSimpleCase {
    id: &'static str,
    cost: ManaGift,
    body: (u32, u32),
}

fn dies_simple_cases() -> [DiesSimpleCase; 7] {
    [
        DiesSimpleCase {
            id: "tattered_mummy",
            cost: mana(0, 0, 1, 0, 0, 1),
            body: (1, 2),
        },
        DiesSimpleCase {
            id: "blistergrub",
            cost: mana(0, 0, 1, 0, 0, 2),
            body: (2, 2),
        },
        DiesSimpleCase {
            id: "sell-sword_brute",
            cost: mana(0, 0, 0, 1, 0, 1),
            body: (2, 2),
        },
        DiesSimpleCase {
            id: "smoldering_efreet",
            cost: mana(0, 0, 0, 1, 0, 1),
            body: (2, 2),
        },
        DiesSimpleCase {
            id: "youthful_scholar",
            cost: mana(0, 1, 0, 0, 0, 3),
            body: (2, 2),
        },
        DiesSimpleCase {
            id: "bogardan_firefiend",
            cost: mana(0, 0, 0, 1, 0, 2),
            body: (2, 1),
        },
        DiesSimpleCase {
            id: "infectious_host",
            cost: mana(0, 0, 1, 0, 0, 2),
            body: (1, 1),
        },
    ]
}

#[test]
fn q184_dies_simple_cards_cast_at_exact_costs_and_printed_bodies() {
    for (index, case) in dies_simple_cases().into_iter().enumerate() {
        let mut e = engine(184_030_000 + index as u64);
        let source = cast_creature_at_cost(&mut e, case.id, case.cost);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        if case.id == "blistergrub" {
            assert_eq!(
                e.characteristics(source).expect("characteristics").evasions,
                vec![Evasion::Landwalk {
                    land_subtype: "Swamp".into()
                }],
                "Blistergrub has printed Swampwalk"
            );
        }
    }
}

#[test]
fn q184_dies_simple_untargeted_cards_apply_printed_effects() {
    for (index, case) in [
        ("tattered_mummy", mana(0, 0, 1, 0, 0, 1)),
        ("blistergrub", mana(0, 0, 1, 0, 0, 2)),
        ("sell-sword_brute", mana(0, 0, 0, 1, 0, 1)),
        ("smoldering_efreet", mana(0, 0, 0, 1, 0, 1)),
        ("youthful_scholar", mana(0, 1, 0, 0, 0, 3)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(184_031_000 + index as u64);
        let source = cast_creature_at_cost(&mut e, case.0, case.1);
        let p0_hand = e.state.players[0].hand.len();
        let p1_hand = e.state.players[1].hand.len();
        let p0_library = e.state.players[0].library.len();
        let p1_library = e.state.players[1].library.len();
        kill_with_murder(&mut e, 0, source);
        resolve_entire_stack_two_player(&mut e);
        match case.0 {
            "tattered_mummy" | "blistergrub" => {
                assert_eq!(e.state.players[0].life, 20, "{}: controller", case.0);
                assert_eq!(e.state.players[1].life, 18, "{}: opponent loses 2", case.0);
                assert_eq!(e.state.players[0].hand.len(), p0_hand, "{}", case.0);
                assert_eq!(e.state.players[1].hand.len(), p1_hand, "{}", case.0);
            }
            "sell-sword_brute" | "smoldering_efreet" => {
                assert_eq!(
                    e.state.players[0].life, 18,
                    "{}: controller takes 2",
                    case.0
                );
                assert_eq!(e.state.players[1].life, 20, "{}: opponent", case.0);
            }
            "youthful_scholar" => {
                assert_eq!(
                    e.state.players[0].hand.len(),
                    p0_hand + 2,
                    "youthful_scholar: controller draws two"
                );
                assert_eq!(
                    e.state.players[0].library.len(),
                    p0_library - 2,
                    "youthful_scholar: library shrinks by two"
                );
                assert_eq!(e.state.players[1].hand.len(), p1_hand);
                assert_eq!(e.state.players[1].library.len(), p1_library);
                assert_eq!(e.state.players[0].life, 20);
                assert_eq!(e.state.players[1].life, 20);
            }
            _ => unreachable!(),
        }
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard, "{}", case.0);
        assert!(e.state.stack.is_empty(), "{}", case.0);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.0);
    }
}

#[test]
fn q184_dies_simple_effects_use_controller_scope_in_three_players() {
    for (index, card) in ["tattered_mummy", "blistergrub"].into_iter().enumerate() {
        // The source is controlled by player 0: both opponents lose 2, the controller is untouched.
        let decks = Some(vec![
            deck_with("island", &[]),
            deck_with("island", &[]),
            deck_with("island", &[]),
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            184_032_000 + index as u64,
            &[0, 1, 2],
            20,
            decks,
            true,
        )
        .expect("three-player engine");
        advance_to_main1_from_game_start(&mut e);
        let source = put_ready(&mut e, 0, card);
        inject_card_into_hand(&mut e, 0, "murder");
        give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 1));
        let murder = hand_index_for_card(&e, 0, "murder");
        e.apply_scenario_command(0, &cast_spell(murder, target_object(source)))
            .expect("destroy the source");
        resolve_entire_stack_all(&mut e);
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard, "{}", card);
        assert_eq!(e.state.players[0].life, 20, "{}: controller", card);
        assert_eq!(e.state.players[1].life, 18, "{}: first opponent", card);
        assert_eq!(e.state.players[2].life, 18, "{}: second opponent", card);

        // The source is controlled by player 1 and destroyed by player 0: "each opponent" is
        // relative to the source's controller (players 0 and 2), not the destroying player.
        let decks = Some(vec![
            deck_with("island", &[]),
            deck_with("island", &[]),
            deck_with("island", &[]),
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            184_032_500 + index as u64,
            &[0, 1, 2],
            20,
            decks,
            true,
        )
        .expect("three-player engine");
        advance_to_main1_from_game_start(&mut e);
        let source = put_ready(&mut e, 1, card);
        inject_card_into_hand(&mut e, 0, "murder");
        give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 1));
        let murder = hand_index_for_card(&e, 0, "murder");
        e.apply_scenario_command(0, &cast_spell(murder, target_object(source)))
            .expect("destroy the other player's source");
        resolve_entire_stack_all(&mut e);
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard, "{}", card);
        assert_eq!(e.state.players[1].life, 20, "{}: source controller", card);
        assert_eq!(e.state.players[0].life, 18, "{}: destroying opponent", card);
        assert_eq!(e.state.players[2].life, 18, "{}: other opponent", card);
    }
}

#[test]
fn q184_dies_simple_controller_scoped_effects_follow_the_source_controller() {
    // The source's controller is player 1, its destroyer is player 0.
    for (index, (card, cost)) in [
        ("sell-sword_brute", mana(0, 0, 0, 1, 0, 1)),
        ("smoldering_efreet", mana(0, 0, 0, 1, 0, 1)),
        ("youthful_scholar", mana(0, 1, 0, 0, 0, 3)),
    ]
    .into_iter()
    .enumerate()
    {
        let decks = Some(vec![deck_with("island", &[card]), deck_with("island", &[])]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            184_033_000 + index as u64,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("two-player engine");
        advance_to_main1_from_game_start(&mut e);
        let _ = cost;
        let source = put_ready(&mut e, 1, card);
        let p0_hand_before = e.state.players[0].hand.len();
        let p1_hand_before = e.state.players[1].hand.len();
        kill_with_murder(&mut e, 0, source);
        resolve_entire_stack_two_player(&mut e);
        match card {
            "sell-sword_brute" | "smoldering_efreet" => {
                assert_eq!(e.state.players[1].life, 18, "{card}: controller takes 2");
                assert_eq!(e.state.players[0].life, 20, "{card}: destroyer unaffected");
            }
            "youthful_scholar" => {
                assert_eq!(
                    e.state.players[1].hand.len(),
                    p1_hand_before + 2,
                    "youthful_scholar: controller draws two"
                );
                assert_eq!(
                    e.state.players[0].hand.len(),
                    p0_hand_before,
                    "youthful_scholar: destroyer does not draw"
                );
                assert_eq!(e.state.players[0].life, 20);
                assert_eq!(e.state.players[1].life, 20);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn q184_dies_simple_targeted_cards_choose_printed_targets() {
    // Bogardan Firefiend: target creature.
    let mut e = engine(184_034_001);
    let firefiend = cast_creature_at_cost(&mut e, "bogardan_firefiend", mana(0, 0, 0, 1, 0, 2));
    let opposing_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    kill_with_murder(&mut e, 0, firefiend);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_player_target(1))
            .is_err(),
        "Bogardan Firefiend cannot target a player"
    );
    assert!(
        e.apply_scenario_command(0, &choose_permanent_target(99_999))
            .is_err(),
        "Bogardan Firefiend rejects a nonexistent object"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_permanent_target(opposing_bear))
        .expect("choose the opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opposing_bear].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Ruling 2004-10-04: a target creature is required even when its controller is the only
    // player with creatures; targeting one's own creature is legal.
    let mut e = engine(184_034_002);
    let firefiend = cast_creature_at_cost(&mut e, "bogardan_firefiend", mana(0, 0, 0, 1, 0, 2));
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    kill_with_murder(&mut e, 0, firefiend);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_permanent_target(own_bear))
        .expect("target own creature when it is the only creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_bear].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // No legal creature target: the mandatory-target trigger is not put on the stack.
    let mut e = engine(184_034_003);
    let firefiend = cast_creature_at_cost(&mut e, "bogardan_firefiend", mana(0, 0, 0, 1, 0, 2));
    kill_with_murder(&mut e, 0, firefiend);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.pending_triggers.is_empty(),
        "Bogardan Firefiend's trigger has no legal target and is not stacked"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // Infectious Host: target player, including any player.
    let mut e = engine(184_034_004);
    let host = cast_creature_at_cost(&mut e, "infectious_host", mana(0, 0, 1, 0, 0, 2));
    let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    kill_with_murder(&mut e, 0, host);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_permanent_target(bystander))
            .is_err(),
        "Infectious Host cannot target a creature"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_player_target(1))
        .expect("choose the opponent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);

    let mut e = engine(184_034_005);
    let host = cast_creature_at_cost(&mut e, "infectious_host", mana(0, 0, 1, 0, 0, 2));
    kill_with_murder(&mut e, 0, host);
    e.apply_scenario_command(0, &choose_player_target(0))
        .expect("choose the source's own controller");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 18);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q184_dies_simple_stale_target_fizzles() {
    let mut e = engine(184_035_001);
    let firefiend = cast_creature_at_cost(&mut e, "bogardan_firefiend", mana(0, 0, 0, 1, 0, 2));
    let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    kill_with_murder(&mut e, 0, firefiend);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_permanent_target(chosen))
        .expect("choose target creature");
    move_permanent_to_graveyard(&mut e, 1, chosen);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&chosen].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&other].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&other].damage, 0);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q184_dies_simple_exile_is_not_dying() {
    for (index, case) in dies_simple_cases().into_iter().enumerate() {
        let mut e = engine(184_036_000 + index as u64);
        let source = put_ready(&mut e, 0, case.id);
        let p0_life = e.state.players[0].life;
        let p1_life = e.state.players[1].life;
        let p0_hand = e.state.players[0].hand.len();
        let p1_hand = e.state.players[1].hand.len();
        inject_card_into_hand(&mut e, 0, "unmake");
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 2,
                b: 1,
                ..Default::default()
            },
        );
        let unmake = hand_index_for_card(&e, 0, "unmake");
        semantic::accepted(&mut e, 0, &cast_spell(unmake, target_object(source)));
        let p0_hand_after_cast = e.state.players[0].hand.len();
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Exile,
            "{}: exiled rather than destroyed",
            case.id
        );
        assert_eq!(e.state.players[0].life, p0_life, "{}", case.id);
        assert_eq!(e.state.players[1].life, p1_life, "{}", case.id);
        assert_eq!(
            e.state.players[0].hand.len(),
            p0_hand_after_cast,
            "{}",
            case.id
        );
        assert_eq!(e.state.players[1].hand.len(), p1_hand, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        let _ = (case.cost, p0_hand);
    }
}

// ============================================================================
// Family 3: ETB self/team pump and keyword grants
// ============================================================================

struct EtbModifierCase {
    id: &'static str,
    cost: ManaGift,
    body: (u32, u32),
    printed_keyword: Keyword,
    self_power_delta: u32,
    self_toughness_delta: u32,
    other_power_delta: u32,
    other_toughness_delta: u32,
    grant: Option<Keyword>,
    grants_self: bool,
}

fn etb_modifier_cases() -> [EtbModifierCase; 7] {
    [
        EtbModifierCase {
            id: "viashino_firstblade",
            cost: mana(1, 0, 0, 1, 0, 1),
            body: (2, 2),
            printed_keyword: Keyword::Haste,
            self_power_delta: 2,
            self_toughness_delta: 2,
            other_power_delta: 0,
            other_toughness_delta: 0,
            grant: None,
            grants_self: false,
        },
        EtbModifierCase {
            id: "minotaur_skullcleaver",
            cost: mana(0, 0, 0, 1, 0, 2),
            body: (2, 2),
            printed_keyword: Keyword::Haste,
            self_power_delta: 2,
            self_toughness_delta: 0,
            other_power_delta: 0,
            other_toughness_delta: 0,
            grant: None,
            grants_self: false,
        },
        EtbModifierCase {
            id: "dawnfeather_eagle",
            cost: mana(1, 0, 0, 0, 0, 4),
            body: (3, 3),
            printed_keyword: Keyword::Flying,
            self_power_delta: 1,
            self_toughness_delta: 1,
            other_power_delta: 1,
            other_toughness_delta: 1,
            grant: Some(Keyword::Vigilance),
            grants_self: true,
        },
        EtbModifierCase {
            id: "angel_of_the_dawn",
            cost: mana(1, 0, 0, 0, 0, 4),
            body: (3, 3),
            printed_keyword: Keyword::Flying,
            self_power_delta: 1,
            self_toughness_delta: 1,
            other_power_delta: 1,
            other_toughness_delta: 1,
            grant: Some(Keyword::Vigilance),
            grants_self: true,
        },
        EtbModifierCase {
            id: "drogskol_shieldmate",
            cost: mana(1, 0, 0, 0, 0, 2),
            body: (2, 3),
            printed_keyword: Keyword::Flash,
            self_power_delta: 0,
            self_toughness_delta: 0,
            other_power_delta: 0,
            other_toughness_delta: 1,
            grant: None,
            grants_self: false,
        },
        EtbModifierCase {
            id: "loxodon_sergeant",
            cost: mana(1, 0, 0, 0, 0, 3),
            body: (3, 3),
            printed_keyword: Keyword::Vigilance,
            self_power_delta: 0,
            self_toughness_delta: 0,
            other_power_delta: 0,
            other_toughness_delta: 0,
            grant: Some(Keyword::Vigilance),
            grants_self: false,
        },
        EtbModifierCase {
            id: "thundering_ceratok",
            cost: mana(0, 0, 0, 0, 1, 4),
            body: (4, 5),
            printed_keyword: Keyword::Trample,
            self_power_delta: 0,
            self_toughness_delta: 0,
            other_power_delta: 0,
            other_toughness_delta: 0,
            grant: Some(Keyword::Trample),
            grants_self: false,
        },
    ]
}

#[test]
fn q184_etb_team_cards_apply_printed_modifiers_and_scope() {
    for (index, case) in etb_modifier_cases().into_iter().enumerate() {
        let mut e = engine(184_040_000 + index as u64);
        let own_a = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let own_b = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let source = cast_creature_at_cost(&mut e, case.id, case.cost);
        assert!(
            e.effective_has_keyword(source, case.printed_keyword),
            "{}: printed keyword",
            case.id
        );
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (
                Some(case.body.0 + case.self_power_delta),
                Some(case.body.1 + case.self_toughness_delta)
            ),
            "{}: source after its entry trigger",
            case.id
        );
        for (label, other) in [("own_a", own_a), ("own_b", own_b)] {
            assert_eq!(
                (e.effective_power(other), e.effective_toughness(other)),
                (
                    Some(2 + case.other_power_delta),
                    Some(2 + case.other_toughness_delta)
                ),
                "{}: {label}",
                case.id
            );
        }
        assert_eq!(
            (e.effective_power(opponent), e.effective_toughness(opponent)),
            (Some(2), Some(2)),
            "{}: opponent unaffected",
            case.id
        );
        if let Some(keyword) = case.grant {
            assert!(
                e.effective_has_keyword(source, keyword),
                "{}: source has the granted printed keyword",
                case.id
            );
            assert!(
                e.effective_has_keyword(own_a, keyword),
                "{}: own_a gains {keyword:?}",
                case.id
            );
            assert!(
                e.effective_has_keyword(own_b, keyword),
                "{}: own_b gains {keyword:?}",
                case.id
            );
            assert!(
                !e.effective_has_keyword(opponent, keyword),
                "{}: opponent does not gain {keyword:?}",
                case.id
            );
        }
        // A creature that enters after the trigger resolves is not affected.
        let late = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        assert_eq!(
            (e.effective_power(late), e.effective_toughness(late)),
            (Some(2), Some(2)),
            "{}: later entrant is not pumped",
            case.id
        );
        if let Some(keyword) = case.grant {
            assert!(
                !e.effective_has_keyword(late, keyword),
                "{}: later entrant does not gain {keyword:?}",
                case.id
            );
        }
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);

        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: source returns to printed body at cleanup",
            case.id
        );
        for (label, other) in [("own_a", own_a), ("own_b", own_b), ("late", late)] {
            assert_eq!(
                (e.effective_power(other), e.effective_toughness(other)),
                (Some(2), Some(2)),
                "{}: {label} returns to printed body at cleanup",
                case.id
            );
            if let Some(keyword) = case.grant {
                assert!(
                    !e.effective_has_keyword(other, keyword),
                    "{}: {label} loses the until-end-of-turn {keyword:?}",
                    case.id
                );
            }
        }
        assert!(
            e.effective_has_keyword(source, case.printed_keyword),
            "{}: printed keyword remains",
            case.id
        );
        if let Some(keyword) = case.grant {
            if keyword != case.printed_keyword {
                assert!(
                    !e.effective_has_keyword(source, keyword),
                    "{}: the granted {keyword:?} expires on the source",
                    case.id
                );
            }
        }
        let _ = case.grants_self;
    }
}

#[test]
fn q184_loxodon_sergeant_vigilance_after_attack_does_not_untap() {
    let mut e = engine(184_041_001);
    let bear = put_ready(&mut e, 0, "grizzly_bears");
    advance_to_declare_attackers_without_injection(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![bear]))
        .expect("attack with Grizzly Bears");
    assert!(e.state.objects[&bear].tapped, "attacking taps the Bear");
    advance_to_postcombat_main(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::Main2);
    assert!(e.state.objects[&bear].tapped, "the Bear is still tapped");
    let sergeant_oid = inject_card_into_hand(&mut e, 0, "loxodon_sergeant");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "loxodon_sergeant");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&sergeant_oid].zone, Zone::Battlefield);
    assert!(
        e.effective_has_keyword(bear, Keyword::Vigilance),
        "Loxodon Sergeant grants vigilance to the attacking Bear"
    );
    assert!(
        e.state.objects[&bear].tapped,
        "gaining vigilance after attackers were declared does not untap the Bear"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2))
    );
}

// ============================================================================
// Shared cost/atomic-rejection check across all 18 admitted cards
// ============================================================================

#[test]
fn q184_all_cards_reject_underfunded_casts_atomically() {
    for (index, (card, payment)) in [
        ("trained_condor", mana(0, 1, 0, 0, 0, 2)),
        ("heavenly_qilin", mana(1, 0, 0, 0, 0, 2)),
        ("trusted_pegasus", mana(1, 0, 0, 0, 0, 2)),
        ("roc_charger", mana(1, 0, 0, 0, 0, 2)),
        ("tattered_mummy", mana(0, 0, 1, 0, 0, 1)),
        ("blistergrub", mana(0, 0, 1, 0, 0, 2)),
        ("sell-sword_brute", mana(0, 0, 0, 1, 0, 1)),
        ("smoldering_efreet", mana(0, 0, 0, 1, 0, 1)),
        ("youthful_scholar", mana(0, 1, 0, 0, 0, 3)),
        ("bogardan_firefiend", mana(0, 0, 0, 1, 0, 2)),
        ("infectious_host", mana(0, 0, 1, 0, 0, 2)),
        ("viashino_firstblade", mana(1, 0, 0, 1, 0, 1)),
        ("minotaur_skullcleaver", mana(0, 0, 0, 1, 0, 2)),
        ("dawnfeather_eagle", mana(1, 0, 0, 0, 0, 4)),
        ("angel_of_the_dawn", mana(1, 0, 0, 0, 0, 4)),
        ("drogskol_shieldmate", mana(1, 0, 0, 0, 0, 2)),
        ("loxodon_sergeant", mana(1, 0, 0, 0, 0, 3)),
        ("thundering_ceratok", mana(0, 0, 0, 0, 1, 4)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(184_050_000 + index as u64);
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, underfunded(payment));
        let before = pool(&e);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{card}: underfunded cast rejected"
        );
        assert_eq!(pool(&e), before, "{card}: no mana spent");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert!(e.state.stack.is_empty(), "{card}");
        assert_eq!(e.state.players[0].life, 20, "{card}");
        assert_eq!(e.state.players[1].life, 20, "{card}");
        assert!(
            !e.state.players[0].battlefield.iter().any(|oid| e
                .state
                .objects
                .get(oid)
                .is_some_and(|obj| obj.card_id == card)),
            "{card}: not on battlefield"
        );
    }
}

// ============================================================================
// Canaries: simplest and hardest card per family
// ============================================================================

#[test]
fn q184_canary_attack_flying_simplest_roc_charger() {
    let mut e = engine(184_010_001);
    let charger = cast_creature_at_cost(&mut e, "roc_charger", mana(1, 0, 0, 0, 0, 2));
    assert_eq!(
        (e.effective_power(charger), e.effective_toughness(charger)),
        (Some(1), Some(3)),
        "Roc Charger printed 1/3 body"
    );
    assert!(e.effective_has_keyword(charger, Keyword::Flying));
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(!e.effective_has_keyword(bears, Keyword::Flying));
    // Fixture setup: the creature was cast this turn; make it ready so the attack trigger can be
    // exercised without skipping a whole turn.
    e.state
        .objects
        .get_mut(&charger)
        .expect("charger")
        .summoning_sick = false;
    advance_to_declare_attackers_without_injection(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![charger, bears]))
        .expect("declare Roc Charger and Grizzly Bears");
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_permanent_target(bears))
        .expect("choose the other attacking creature without flying");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(bears, Keyword::Flying),
        "Roc Charger grants flying to the chosen attacking creature"
    );
    assert!(e.effective_has_keyword(charger, Keyword::Flying));
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q184_canary_attack_flying_hardest_trained_condor() {
    let mut e = engine(184_010_002);
    let condor = cast_creature_at_cost(&mut e, "trained_condor", mana(0, 1, 0, 0, 0, 2));
    assert_eq!(
        (e.effective_power(condor), e.effective_toughness(condor)),
        (Some(2), Some(1)),
        "Trained Condor printed 2/1 body"
    );
    assert!(e.effective_has_keyword(condor, Keyword::Flying));
    let own_nonattacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&condor)
        .expect("condor")
        .summoning_sick = false;
    advance_to_declare_attackers_without_injection(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![condor]))
        .expect("declare Trained Condor");
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_permanent_target(own_nonattacker))
        .expect("choose another creature you control, attacking or not");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(own_nonattacker, Keyword::Flying),
        "Trained Condor grants flying to another controlled creature"
    );
}

#[test]
fn q184_canary_dies_simple_simplest_sell_sword_brute() {
    let mut e = engine(184_010_003);
    let brute = cast_creature_at_cost(&mut e, "sell-sword_brute", mana(0, 0, 0, 1, 0, 1));
    assert_eq!(
        (e.effective_power(brute), e.effective_toughness(brute)),
        (Some(2), Some(2)),
        "Sell-Sword Brute printed 2/2 body"
    );
    kill_with_murder(&mut e, 0, brute);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 18,
        "the creature's controller is dealt 2 damage"
    );
    assert_eq!(e.state.players[1].life, 20, "the opponent is unaffected");
    assert_eq!(e.state.objects[&brute].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 0);
    assert!(e.state.pending_triggers.is_empty());
}

#[test]
fn q184_canary_dies_simple_hardest_bogardan_firefiend() {
    let mut e = engine(184_010_004);
    let firefiend = cast_creature_at_cost(&mut e, "bogardan_firefiend", mana(0, 0, 0, 1, 0, 2));
    assert_eq!(
        (
            e.effective_power(firefiend),
            e.effective_toughness(firefiend)
        ),
        (Some(2), Some(1)),
        "Bogardan Firefiend printed 2/1 body"
    );
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    kill_with_murder(&mut e, 0, firefiend);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the dies trigger requires a target creature"
    );
    e.apply_scenario_command(0, &choose_permanent_target(bear))
        .expect("choose target creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Graveyard,
        "2 damage is lethal to the 2/2 target"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&firefiend].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q184_canary_etb_pump_simplest_minotaur_skullcleaver() {
    let mut e = engine(184_010_005);
    let minotaur = cast_creature_at_cost(&mut e, "minotaur_skullcleaver", mana(0, 0, 0, 1, 0, 2));
    assert!(e.effective_has_keyword(minotaur, Keyword::Haste));
    assert_eq!(
        (e.effective_power(minotaur), e.effective_toughness(minotaur)),
        (Some(4), Some(2)),
        "the entry trigger adds +2/+0 until end of turn"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(minotaur), e.effective_toughness(minotaur)),
        (Some(2), Some(2)),
        "the pump expires at cleanup"
    );
    assert!(e.effective_has_keyword(minotaur, Keyword::Haste));
}

#[test]
fn q184_canary_etb_pump_hardest_dawnfeather_eagle() {
    let mut e = engine(184_010_006);
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let eagle = cast_creature_at_cost(&mut e, "dawnfeather_eagle", mana(1, 0, 0, 0, 0, 4));
    assert!(e.effective_has_keyword(eagle, Keyword::Flying));
    assert_eq!(
        (e.effective_power(eagle), e.effective_toughness(eagle)),
        (Some(4), Some(4)),
        "Dawnfeather Eagle's entry trigger includes itself"
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(3), Some(3)),
        "another friendly creature gets +1/+1"
    );
    assert_eq!(
        (
            e.effective_power(opposing_bear),
            e.effective_toughness(opposing_bear)
        ),
        (Some(2), Some(2)),
        "an opponent's creature is unaffected"
    );
    assert!(e.effective_has_keyword(eagle, Keyword::Vigilance));
    assert!(e.effective_has_keyword(own_bear, Keyword::Vigilance));
    assert!(!e.effective_has_keyword(opposing_bear, Keyword::Vigilance));
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(eagle), e.effective_toughness(eagle)),
        (Some(3), Some(3))
    );
    assert_eq!(
        (e.effective_power(own_bear), e.effective_toughness(own_bear)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(eagle, Keyword::Vigilance));
    assert!(!e.effective_has_keyword(own_bear, Keyword::Vigilance));
    assert!(e.effective_has_keyword(eagle, Keyword::Flying));
}
