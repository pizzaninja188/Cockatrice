//! Actual-card scenarios for the queue-v192 three-family batch.
//!
//! * `q192-01-damage-activated-permanents`: Aladdin's Ring, Rod of Ruin, Stinging Barrier,
//!   Lightning-Core Excavator.
//! * `q192-02-snow-activated-creatures`: Boreal Griffin, Frostpeak Yeti, Grim Draugr,
//!   Hailstorm Valkyrie, Pilfering Hawk.
//! * `q192-03-etb-exile-until-leaves`: Stasis Snare, Thopter Arrest, Vault Guardsman.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 107.4h (snow mana), 115.1/601.2c (targets), 118.3 (costs), 119.4 (life payment),
//! 120.3 (damage), 121.1 (draw), 205.4g (snow supertype), 301.5/702.6 (Equipment), 400.7 (new
//! object), 509.1b/611.2a/514.2 (combat restrictions and cleanup expiry), 602.1/602.2 (activated
//! abilities), 603.6a (entry triggers), 608.2b (stale targets), 608.2c (printed order), 610.3
//! (linked exile), 701.9 (discard), 701.21a (sacrifice as cost), 701.26 (tap cost), 702.3b-c
//! (Defender), 702.7 (first strike), 702.8a (Flash), 702.9 (flying), 702.19 (trample),
//! 702.51a-c (convoke) and 702.111 (menace).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_cards::{Color, Keyword};
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    dev_command, CastMethod, CastSpell, ChooseTriggerTarget, DevCommand, DevMoveCard, DevZone,
    ObjectPaymentContribution, ObjectPaymentKind, PaymentMana, PaymentSelection, RuledCommand,
    TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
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

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else {
        m.c -= 1;
    }
    m
}

fn permanent_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn player_target(pid: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: pid as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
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

fn cast_to_battlefield(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto the battlefield"
    );
    card_oid
}

fn cast_to_parked_etb(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto the battlefield"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card}: entry trigger parked"
    );
    card_oid
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn move_card_with_dev(e: &mut GameEngine, owner: i32, card: &str, zone: DevZone) {
    e.enable_dev_commands();
    e.apply_scenario_command(
        owner,
        &RuledCommand {
            cmd: Some(Cmd::DevCommand(DevCommand {
                target_player_id: owner,
                dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                    card_name: tricerules_cards::registry::global()
                        .get(card)
                        .expect("known card")
                        .name
                        .clone(),
                    zone: zone as i32,
                    ready: false,
                })),
            })),
        },
    )
    .expect("dev move");
}

fn object_ref(e: &GameEngine, oid: u32) -> rv1::CostObjectRef {
    rv1::CostObjectRef {
        object_id: oid,
        zone_change_generation: e
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
    }
}

fn convoke_cast(
    e: &GameEngine,
    card: &str,
    contributions: &[(u32, ObjectPaymentKind)],
    mana: &ManaGift,
) -> RuledCommand {
    let hand = hand_index_for_card(e, 0, card);
    let hand_object = e.state.players[0].hand[hand];
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand)),
            payment: Some(PaymentSelection {
                waterbend: vec![],
                source: Some(object_ref(e, hand_object)),
                expected_state_revision: e.state.command_index,
                convoke: contributions
                    .iter()
                    .map(|&(oid, kind)| ObjectPaymentContribution {
                        object: Some(object_ref(e, oid)),
                        kind: kind as i32,
                    })
                    .collect(),
                mana: Some(PaymentMana {
                    w: mana.w,
                    u: mana.u,
                    b: mana.b,
                    r: mana.r,
                    g: mana.g,
                    c: mana.c,
                }),
            }),
            ..Default::default()
        })),
    }
}

// ============================================================================
// Family 01: fixed-damage activated permanents
// ============================================================================

struct DamageCase {
    id: &'static str,
    cast: fn() -> ManaGift,
    activation: fn() -> ManaGift,
    amount: u32,
    creature: bool,
    body: Option<(u32, u32)>,
    defender: bool,
    sacrifices: bool,
    colors: &'static [Color],
    artifact: bool,
    typeline_subtype: &'static str,
}

fn damage_cases() -> [DamageCase; 4] {
    [
        DamageCase {
            id: "aladdins_ring",
            cast: || mana(0, 0, 0, 0, 0, 8),
            activation: || mana(0, 0, 0, 0, 0, 8),
            amount: 4,
            creature: false,
            body: None,
            defender: false,
            sacrifices: false,
            colors: &[],
            artifact: true,
            typeline_subtype: "",
        },
        DamageCase {
            id: "rod_of_ruin",
            cast: || mana(0, 0, 0, 0, 0, 4),
            activation: || mana(0, 0, 0, 0, 0, 3),
            amount: 1,
            creature: false,
            body: None,
            defender: false,
            sacrifices: false,
            colors: &[],
            artifact: true,
            typeline_subtype: "",
        },
        DamageCase {
            id: "stinging_barrier",
            cast: || mana(0, 2, 0, 0, 0, 2),
            activation: || mana(0, 1, 0, 0, 0, 0),
            amount: 1,
            creature: true,
            body: Some((0, 4)),
            defender: true,
            sacrifices: false,
            colors: &[Color::Blue],
            artifact: false,
            typeline_subtype: "Wall",
        },
        DamageCase {
            id: "lightning-core_excavator",
            cast: || mana(0, 0, 0, 0, 0, 1),
            activation: || mana(0, 0, 0, 0, 0, 5),
            amount: 3,
            creature: true,
            body: Some((0, 3)),
            defender: false,
            sacrifices: true,
            colors: &[],
            artifact: true,
            typeline_subtype: "Golem",
        },
    ]
}

#[test]
fn q192_canary_damage_simplest_rod_of_ruin() {
    let mut e = engine(192_010_001);
    let artifact = cast_to_battlefield(&mut e, "rod_of_ruin", mana(0, 0, 0, 0, 0, 4));
    assert_eq!(
        e.effective_power(artifact),
        None,
        "Rod of Ruin is not a creature"
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, artifact, 0, player_target(1)).expect("ping the opponent");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}} activation cost"
    );
    assert!(e.state.objects[&artifact].tapped, "{{T}} is paid");
    assert_eq!(e.state.stack.len(), 1, "the ability uses the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 19),
        "exactly 1 damage to the chosen player"
    );
    assert!(e.state.stack.is_empty());

    // Tapped source cannot be activated again even with mana.
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    let before = pool(&e, 0);
    assert!(
        apply_ability(&mut e, 0, artifact, 0, player_target(1)).is_err(),
        "a tapped source cannot pay {{T}} again"
    );
    assert_eq!(pool(&e, 0), before, "rejected activation spends no mana");
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 19));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q192_canary_damage_hardest_lightning_core_excavator() {
    // Cast: exact {1}, artifact creature 0/3; summoning sickness blocks a same-turn {T} cost.
    let mut e = engine(192_011_001);
    let excavator = cast_to_battlefield(&mut e, "lightning-core_excavator", mana(0, 0, 0, 0, 0, 1));
    assert_eq!(
        (
            e.effective_power(excavator),
            e.effective_toughness(excavator)
        ),
        (Some(0), Some(3))
    );
    let characteristics = e.characteristics(excavator).expect("characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.is_creature());
    assert!(characteristics.colors.is_empty());
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 5));
    let before = pool(&e, 0);
    assert!(
        apply_ability(&mut e, 0, excavator, 0, player_target(1)).is_err(),
        "a summoning-sick creature cannot pay the tap activation cost"
    );
    assert_eq!(pool(&e, 0), before, "rejected activation spends no mana");
    assert!(!e.state.objects[&excavator].tapped);
    assert_eq!(
        e.state.objects[&excavator].zone,
        Zone::Battlefield,
        "the sacrifice cost is not paid on rejection"
    );
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.stack.is_empty());

    // Activation on a ready creature: {5}, {T}, sacrifice-self deals exactly 3 damage.
    let mut e = engine(192_011_002);
    let excavator = inject_permanent_on_battlefield(&mut e, 0, "lightning-core_excavator");
    let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 5, 5);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 5));
    apply_ability(&mut e, 0, excavator, 0, permanent_target(target)).expect("deal 3 damage");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{5}} activation cost"
    );
    assert_eq!(
        e.state.objects[&excavator].zone,
        Zone::Graveyard,
        "the source is sacrificed as a cost"
    );
    assert_eq!(e.state.stack.len(), 1, "the ability waits on the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 3,
        "exactly 3 damage is dealt"
    );
    assert!(e.state.stack.is_empty(), "the ability resolved");
}

#[test]
fn q192_damage_cards_cast_with_exact_characteristics() {
    for (index, case) in damage_cases().into_iter().enumerate() {
        let mut e = engine(192_012_000 + index as u64);
        let source = cast_to_battlefield(&mut e, case.id, (case.cast)());
        assert_eq!(
            e.state.objects[&source].controller, e.state.players[0].id,
            "{}: controller",
            case.id
        );
        let characteristics = e.characteristics(source).expect("characteristics");
        assert_eq!(
            characteristics.has_type("Artifact"),
            case.artifact,
            "{}",
            case.id
        );
        assert_eq!(characteristics.is_creature(), case.creature, "{}", case.id);
        assert_eq!(characteristics.colors, case.colors, "{}", case.id);
        if !case.typeline_subtype.is_empty() {
            assert!(
                characteristics.has_type(case.typeline_subtype),
                "{}",
                case.id
            );
        }
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            case.body
                .map(|(p, t)| (Some(p), Some(t)))
                .unwrap_or((None, None)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Defender),
            case.defender,
            "{}: Defender keyword",
            case.id
        );
    }
}

#[test]
fn q192_damage_cards_activate_for_printed_damage_and_tap() {
    for (index, case) in damage_cases().into_iter().enumerate() {
        // Player target: exact damage to the chosen opponent and no other life change.
        let mut e = engine(192_013_000 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        give_mana(&mut e, 0, (case.activation)());
        apply_ability(&mut e, 0, source, 0, player_target(1))
            .unwrap_or_else(|error| panic!("{}: activate at player: {error:?}", case.id));
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(e.state.stack.len(), 1, "{}: ability on stack", case.id);
        if case.sacrifices {
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Graveyard,
                "{}: sacrifice cost paid immediately",
                case.id
            );
        } else {
            assert!(
                e.state.objects[&source].tapped,
                "{}: tapped as cost",
                case.id
            );
        }
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            (20, 20 - case.amount as i32),
            "{}: exact damage to the opponent",
            case.id
        );
        assert!(e.state.stack.is_empty());
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Defender),
            case.defender,
            "{}: printed Defender after activation",
            case.id
        );

        // Creature target: exact marked damage on a 5/5 that survives the printed amount.
        let mut e = engine(192_013_001 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 5, 5);
        give_mana(&mut e, 0, (case.activation)());
        apply_ability(&mut e, 0, source, 0, permanent_target(target))
            .unwrap_or_else(|error| panic!("{}: activate at creature: {error:?}", case.id));
        assert_eq!(e.state.stack.len(), 1);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&target].damage, case.amount,
            "{}: exact damage to the creature",
            case.id
        );
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{}: the 5/5 survives",
            case.id
        );
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            (20, 20),
            "{}: a creature target deals no player damage",
            case.id
        );
    }
}

#[test]
fn q192_damage_cards_reject_underfunded_illegal_foreign_and_sick_activations() {
    for (index, case) in damage_cases().into_iter().enumerate() {
        // Underfunded activation is rejected atomically.
        let mut e = engine(192_014_000 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        give_mana(&mut e, 0, underfunded((case.activation)()));
        let before = pool(&e, 0);
        assert!(
            apply_ability(&mut e, 0, source, 0, permanent_target(target)).is_err(),
            "{}: underfunded activation is rejected",
            case.id
        );
        assert_eq!(pool(&e, 0), before, "{}: mana is preserved", case.id);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.objects[&source].tapped);
        assert_eq!(e.state.objects[&target].damage, 0);
        assert!(e.state.stack.is_empty());

        // Missing and non-any-target permanent targets are rejected atomically.
        let mut e = engine(192_014_001 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        give_mana(&mut e, 0, (case.activation)());
        let before = pool(&e, 0);
        for targets in [vec![], permanent_target(artifact)] {
            assert!(
                apply_ability(&mut e, 0, source, 0, targets).is_err(),
                "{}: illegal any-target selection is rejected",
                case.id
            );
            assert_eq!(pool(&e, 0), before);
            assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
            assert!(!e.state.objects[&source].tapped);
            assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
            assert!(e.state.stack.is_empty());
        }
    }

    // Colored activation costs reject colorless mana specifically.
    let mut e = engine(192_014_050);
    let barrier = inject_permanent_on_battlefield(&mut e, 0, "stinging_barrier");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let before = pool(&e, 0);
    assert!(apply_ability(&mut e, 0, barrier, 0, player_target(1)).is_err());
    assert_eq!(pool(&e, 0), before);
    assert!(!e.state.objects[&barrier].tapped);
    assert!(e.state.stack.is_empty());

    // A noncontroller with priority and ample mana cannot activate any family card.
    let mut e = engine(192_014_060);
    let sources: Vec<(&str, u32)> = damage_cases()
        .iter()
        .map(|case| (case.id, inject_permanent_on_battlefield(&mut e, 0, case.id)))
        .collect();
    let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, 1, mana(2, 2, 2, 2, 2, 8));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to the foreign player");
    assert_eq!(e.state.priority_player_id(), e.state.players[1].id);
    let foreign_pool = pool(&e, 1);
    for (id, source) in &sources {
        assert!(
            apply_ability(&mut e, 1, *source, 0, player_target(0)).is_err(),
            "{id}: only the controller may activate the ability"
        );
        assert_eq!(pool(&e, 1), foreign_pool, "{id}: foreign mana preserved");
        assert_eq!(e.state.objects[source].zone, Zone::Battlefield);
        assert!(!e.state.objects[source].tapped);
        assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
        assert!(e.state.stack.is_empty());
    }

    // Freshly cast creature cards cannot pay {T} while summoning sick.
    for (index, (id, payment, activation)) in [
        (
            "stinging_barrier",
            mana(0, 2, 0, 0, 0, 2),
            mana(0, 1, 0, 0, 0, 0),
        ),
        (
            "lightning-core_excavator",
            mana(0, 0, 0, 0, 0, 1),
            mana(0, 0, 0, 0, 0, 5),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(192_014_070 + index as u64);
        let source = cast_to_battlefield(&mut e, id, payment);
        give_mana(&mut e, 0, activation);
        let before = pool(&e, 0);
        assert!(
            apply_ability(&mut e, 0, source, 0, player_target(1)).is_err(),
            "{id}: a summoning-sick creature cannot activate {{T}}"
        );
        assert_eq!(pool(&e, 0), before);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.objects[&source].tapped);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q192_damage_cards_fizzle_on_stale_targets_preserving_costs_and_bystanders() {
    for (index, case) in damage_cases().into_iter().enumerate() {
        let mut e = engine(192_015_000 + index as u64);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 5, 5);
        give_mana(&mut e, 0, (case.activation)());
        apply_ability(&mut e, 0, source, 0, permanent_target(target))
            .unwrap_or_else(|error| panic!("{}: activate: {error:?}", case.id));
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact activation cost is paid",
            case.id
        );
        assert_eq!(e.state.stack.len(), 1, "{}: ability on stack", case.id);
        if case.sacrifices {
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Graveyard,
                "{}: sacrifice cost is paid before resolution",
                case.id
            );
        } else {
            assert!(
                e.state.objects[&source].tapped,
                "{}: tap cost is paid before resolution",
                case.id
            );
        }
        move_permanent_to_graveyard(&mut e, 1, target);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
        assert_eq!(
            e.state.objects[&bystander].damage, 0,
            "{}: stale target fizzles without damaging a bystander",
            case.id
        );
        assert_eq!(
            e.state.objects[&bystander].zone,
            Zone::Battlefield,
            "{}: bystander remains on the battlefield",
            case.id
        );
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            (20, 20),
            "{}: stale target deals no player damage",
            case.id
        );
        if !case.sacrifices {
            assert!(
                e.state.objects[&source].tapped,
                "{}: paid costs are not refunded after fizzling",
                case.id
            );
        }
        assert!(e.state.stack.is_empty());
    }
}

// ============================================================================
// Family 02: snow creatures with {S} activated abilities
// ============================================================================

struct SnowCase {
    id: &'static str,
    cast: fn() -> ManaGift,
    body: (u32, u32),
    keywords: &'static [Keyword],
    color: Color,
}

fn snow_cases() -> [SnowCase; 5] {
    [
        SnowCase {
            id: "boreal_griffin",
            cast: || mana(2, 0, 0, 0, 0, 3),
            body: (3, 2),
            keywords: &[Keyword::Flying],
            color: Color::White,
        },
        SnowCase {
            id: "frostpeak_yeti",
            cast: || mana(0, 1, 0, 0, 0, 3),
            body: (3, 3),
            keywords: &[],
            color: Color::Blue,
        },
        SnowCase {
            id: "grim_draugr",
            cast: || mana(0, 0, 1, 0, 0, 2),
            body: (3, 2),
            keywords: &[],
            color: Color::Black,
        },
        SnowCase {
            id: "hailstorm_valkyrie",
            cast: || mana(0, 0, 1, 0, 0, 3),
            body: (2, 2),
            keywords: &[Keyword::Flying, Keyword::Trample],
            color: Color::Black,
        },
        SnowCase {
            id: "pilfering_hawk",
            cast: || mana(0, 1, 0, 0, 0, 1),
            body: (1, 2),
            keywords: &[Keyword::Flying],
            color: Color::Blue,
        },
    ]
}

fn tap_land(e: &mut GameEngine, land: u32) {
    apply_ability(e, 0, land, 0, vec![]).expect("tap the mana source");
}

#[test]
fn q192_canary_snow_simplest_boreal_griffin() {
    let mut e = engine(192_020_001);
    let griffin = cast_to_battlefield(&mut e, "boreal_griffin", mana(2, 0, 0, 0, 0, 3));
    let characteristics = e.characteristics(griffin).expect("characteristics");
    assert_eq!(characteristics.supertypes, vec!["Snow"]);
    assert_eq!(characteristics.colors, vec![Color::White]);
    assert_eq!(
        (e.effective_power(griffin), e.effective_toughness(griffin)),
        (Some(3), Some(2))
    );
    assert!(e.effective_has_keyword(griffin, Keyword::Flying));
    assert!(!e.effective_has_keyword(griffin, Keyword::FirstStrike));

    // Snow-Covered Plains produces snow-provenance white mana that pays {S}.
    let snow_plains = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_plains");
    tap_land(&mut e, snow_plains);
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 0));
    apply_ability(&mut e, 0, griffin, 0, vec![]).expect("pay {S} with snow mana");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(griffin, Keyword::FirstStrike));
    assert_eq!(
        (e.effective_power(griffin), e.effective_toughness(griffin)),
        (Some(3), Some(2)),
        "the first-strike grant does not alter the body"
    );
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(griffin, Keyword::FirstStrike),
        "the grant expires during cleanup"
    );

    // Ordinary white mana carries no snow provenance and cannot pay {S}.
    let mut e = engine(192_020_002);
    let griffin = inject_permanent_on_battlefield(&mut e, 0, "boreal_griffin");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let before = format!("{:?}", e.state.players[0].mana_pool);
    assert!(
        apply_ability(&mut e, 0, griffin, 0, vec![]).is_err(),
        "nonsnow mana cannot pay {{S}}"
    );
    assert_eq!(format!("{:?}", e.state.players[0].mana_pool), before);
    assert!(!e.effective_has_keyword(griffin, Keyword::FirstStrike));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q192_canary_snow_hardest_hailstorm_valkyrie() {
    let mut e = engine(192_021_001);
    let valkyrie = cast_to_battlefield(&mut e, "hailstorm_valkyrie", mana(0, 0, 1, 0, 0, 3));
    let characteristics = e.characteristics(valkyrie).expect("characteristics");
    assert_eq!(characteristics.supertypes, vec!["Snow"]);
    assert_eq!(characteristics.colors, vec![Color::Black]);
    assert_eq!(
        (e.effective_power(valkyrie), e.effective_toughness(valkyrie)),
        (Some(2), Some(2))
    );
    assert!(e.effective_has_keyword(valkyrie, Keyword::Flying));
    assert!(e.effective_has_keyword(valkyrie, Keyword::Trample));

    let first = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_swamp");
    let second = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_swamp");
    tap_land(&mut e, first);
    tap_land(&mut e, second);
    assert_eq!(pool(&e, 0), (0, 0, 2, 0, 0, 0));
    apply_ability(&mut e, 0, valkyrie, 0, vec![]).expect("pay {S}{S} with snow mana");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(valkyrie), e.effective_toughness(valkyrie)),
        (Some(4), Some(4)),
        "gets exactly +2/+2 until end of turn"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(valkyrie), e.effective_toughness(valkyrie)),
        (Some(2), Some(2)),
        "the pump expires during cleanup"
    );
}

#[test]
fn q192_snow_cards_cast_with_exact_characteristics_and_snow_supertype() {
    for (index, case) in snow_cases().into_iter().enumerate() {
        let mut e = engine(192_022_000 + index as u64);
        let source = cast_to_battlefield(&mut e, case.id, (case.cast)());
        let characteristics = e.characteristics(source).expect("characteristics");
        assert_eq!(
            characteristics.supertypes,
            vec!["Snow"],
            "{}: Snow is a supertype",
            case.id
        );
        assert_eq!(
            characteristics.colors,
            vec![case.color],
            "{}: color",
            case.id
        );
        assert!(characteristics.has_type("Creature"), "{}", case.id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        for keyword in [
            Keyword::Flying,
            Keyword::Trample,
            Keyword::FirstStrike,
            Keyword::Menace,
        ] {
            assert_eq!(
                e.effective_has_keyword(source, keyword),
                case.keywords.contains(&keyword),
                "{}: printed {:?}",
                case.id,
                keyword
            );
        }
    }
}

#[test]
fn q192_snow_cards_activate_printed_snow_abilities() {
    // Frostpeak Yeti: {1}{S}, can't be blocked this turn.
    let mut e = engine(192_023_001);
    let yeti = inject_permanent_on_battlefield(&mut e, 0, "frostpeak_yeti");
    let snow_island = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_island");
    tap_land(&mut e, snow_island);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, yeti, 0, vec![]).expect("pay {1}{S}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 0, yeti)
            .iter()
            .any(|label| label == "Can't be blocked"),
        "the source-only blocking restriction is published"
    );
    end_active_turn(&mut e, 0);
    assert!(
        !zone_view_rules_annotation_labels(&mut e, 0, yeti)
            .iter()
            .any(|label| label == "Can't be blocked"),
        "the restriction expires during cleanup"
    );

    // Grim Draugr: {1}{S}, +1/+0 and menace until end of turn, self-only.
    let mut e = engine(192_023_002);
    let draugr = inject_permanent_on_battlefield(&mut e, 0, "grim_draugr");
    let other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let snow_swamp = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_swamp");
    tap_land(&mut e, snow_swamp);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, draugr, 0, vec![]).expect("pay {1}{S}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(draugr), e.effective_toughness(draugr)),
        (Some(4), Some(2)),
        "+1/+0 only"
    );
    assert!(e.effective_has_keyword(draugr, Keyword::Menace));
    assert_eq!(
        (e.effective_power(other), e.effective_toughness(other)),
        (Some(2), Some(2)),
        "the pump is self-only"
    );
    assert!(!e.effective_has_keyword(other, Keyword::Menace));
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(draugr), e.effective_toughness(draugr)),
        (Some(3), Some(2))
    );
    assert!(!e.effective_has_keyword(draugr, Keyword::Menace));

    // Pilfering Hawk: {S}, {T}: draw a card, then discard a card privately.
    let mut e = engine(192_023_003);
    let hawk = inject_permanent_on_battlefield(&mut e, 0, "pilfering_hawk");
    let snow_island = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_island");
    let top = seat_on_top(&mut e, 0, &["forest"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let other_hand = e.state.players[1].hand.clone();
    tap_land(&mut e, snow_island);
    apply_ability(&mut e, 0, hawk, 0, vec![]).expect("pay {S}, {T}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&hawk].tapped, "tap cost paid");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&top[0]].zone,
        Zone::Hand,
        "the top card is drawn before the discard"
    );
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the mandatory discard choice is pending");
    assert_eq!(
        pending.deciding_player, e.state.players[0].id,
        "the ability controller chooses their own discard"
    );
    let discarded = pending.presentation.candidates[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![discarded]))
        .expect("discard one card");
    assert_eq!(e.state.objects[&discarded].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand, other_hand);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q192_snow_cards_reject_nonsnow_mana_tapped_and_foreign_activations() {
    for (index, (id, payment)) in [
        ("boreal_griffin", mana(1, 0, 0, 0, 0, 0)),
        ("frostpeak_yeti", mana(0, 1, 0, 0, 0, 1)),
        ("grim_draugr", mana(0, 0, 1, 0, 0, 1)),
        ("hailstorm_valkyrie", mana(0, 0, 2, 0, 0, 0)),
        ("pilfering_hawk", mana(0, 1, 0, 0, 0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(192_024_000 + index as u64);
        let source = inject_permanent_on_battlefield(&mut e, 0, id);
        let hand_before = (e.state.players[0].hand.len(), e.state.players[1].hand.len());
        let library_before = (
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
        );
        give_mana(&mut e, 0, payment);
        let before_pool = format!("{:?}", e.state.players[0].mana_pool);
        assert!(
            apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
            "{id}: nonsnow mana cannot pay {{S}}"
        );
        assert_eq!(format!("{:?}", e.state.players[0].mana_pool), before_pool);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.objects[&source].tapped);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            match id {
                "boreal_griffin" => (Some(3), Some(2)),
                "frostpeak_yeti" => (Some(3), Some(3)),
                "grim_draugr" => (Some(3), Some(2)),
                "hailstorm_valkyrie" => (Some(2), Some(2)),
                "pilfering_hawk" => (Some(1), Some(2)),
                other => panic!("unexpected snow card {other}"),
            },
            "{id}: printed body unchanged"
        );
        assert!(!e.effective_has_keyword(source, Keyword::FirstStrike));
        assert!(!e.effective_has_keyword(source, Keyword::Menace));
        assert_eq!(
            (e.state.players[0].hand.len(), e.state.players[1].hand.len()),
            hand_before
        );
        assert_eq!(
            (
                e.state.players[0].library.len(),
                e.state.players[1].library.len()
            ),
            library_before
        );
        assert!(e.state.stack.is_empty());
    }

    // Pilfering Hawk with snow mana but a tapped source still rejects without looting.
    let mut e = engine(192_024_050);
    let hawk = inject_permanent_on_battlefield(&mut e, 0, "pilfering_hawk");
    e.state.objects.get_mut(&hawk).expect("hawk").tapped = true;
    let snow_island = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_island");
    tap_land(&mut e, snow_island);
    let before_pool = format!("{:?}", e.state.players[0].mana_pool);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    assert!(apply_ability(&mut e, 0, hawk, 0, vec![]).is_err());
    assert_eq!(format!("{:?}", e.state.players[0].mana_pool), before_pool);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before);
    assert!(e.state.stack.is_empty());

    // Another player with priority cannot activate any snow creature's ability.
    let ids = [
        "boreal_griffin",
        "frostpeak_yeti",
        "grim_draugr",
        "hailstorm_valkyrie",
        "pilfering_hawk",
    ];
    let mut e = engine(192_024_060);
    let sources: Vec<u32> = ids
        .iter()
        .map(|id| inject_permanent_on_battlefield(&mut e, 0, id))
        .collect();
    give_mana(&mut e, 1, mana(2, 2, 2, 2, 2, 8));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    assert_eq!(e.state.priority_player_id(), e.state.players[1].id);
    let foreign_pool = format!("{:?}", e.state.players[1].mana_pool);
    for (id, source) in ids.iter().zip(sources.iter()) {
        assert!(
            apply_ability(&mut e, 1, *source, 0, vec![]).is_err(),
            "{id}: only the controller may activate the ability"
        );
        assert_eq!(format!("{:?}", e.state.players[1].mana_pool), foreign_pool);
        assert_eq!(e.state.objects[source].zone, Zone::Battlefield);
        assert!(!e.state.objects[source].tapped);
        assert!(e.state.stack.is_empty());
    }
}

// ============================================================================
// Family 03: entry exile until source leaves
// ============================================================================

fn exile_cast_payment(id: &str) -> ManaGift {
    match id {
        "stasis_snare" => mana(2, 0, 0, 0, 0, 1),
        "thopter_arrest" => mana(1, 0, 0, 0, 0, 2),
        "vault_guardsman" => mana(1, 0, 0, 0, 0, 5),
        other => panic!("unexpected exile card {other}"),
    }
}

fn choose_and_resolve_exile(e: &mut GameEngine, target: u32) {
    e.apply_scenario_command(0, &choose_trigger_target(permanent_target(target)))
        .expect("choose the printed legal target");
    pass_priority_round(e);
}

fn leave_source(e: &mut GameEngine, source_card: &str) {
    move_card_with_dev(e, 0, source_card, DevZone::Graveyard);
    pass_priority_round(e);
}

#[test]
fn q192_canary_exile_simplest_thopter_arrest() {
    let mut e = engine(192_030_001);
    let target = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let bystander = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let generation = e
        .state
        .zone_change_generation
        .get(&target)
        .copied()
        .unwrap_or(0);
    let source = cast_to_parked_etb(
        &mut e,
        "thopter_arrest",
        exile_cast_payment("thopter_arrest"),
    );
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Battlefield,
        "the enchantment enters"
    );
    choose_and_resolve_exile(&mut e, target);
    assert_eq!(e.state.objects[&target].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&target));
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

    leave_source(&mut e, "thopter_arrest");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the source left the battlefield"
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "the exiled artifact returns when the source leaves"
    );
    assert_eq!(e.state.objects[&target].controller, e.state.players[1].id);
    assert!(e.state.players[1].battlefield.contains(&target));
    assert!(!e.state.players[1].exile.contains(&target));
    assert!(
        e.state.zone_change_generation[&target] > generation,
        "the returned card is a new object"
    );
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
}

#[test]
fn q192_canary_exile_hardest_vault_guardsman_convoke() {
    let mut e = engine(192_031_001);
    let guardsman_oid = inject_card_into_hand(&mut e, 0, "vault_guardsman");
    let mut outlets = Vec::new();
    for _ in 0..2 {
        let oid = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        e.state
            .objects
            .get_mut(&oid)
            .expect("outlet")
            .summoning_sick = true;
        outlets.push((oid, ObjectPaymentKind::Generic));
    }
    let target = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let payment = mana(1, 0, 0, 0, 0, 3);
    give_mana(&mut e, 0, payment);
    let cast = convoke_cast(&e, "vault_guardsman", &outlets, &payment);
    semantic::accepted(&mut e, 0, &cast);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "{{5}}{{W}} is paid with two generic convoke taps plus {{3}}{{W}}"
    );
    assert!(
        outlets.iter().all(|(oid, _)| e.state.objects[oid].tapped),
        "both convoke outlets are tapped, including summoning-sick creatures"
    );
    assert_eq!(e.state.objects[&guardsman_oid].zone, Zone::Stack);
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&guardsman_oid].zone, Zone::Battlefield);
    assert_eq!(e.state.pending_triggers.len(), 1);
    let characteristics = e.characteristics(guardsman_oid).expect("characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Human"));
    assert!(characteristics.has_type("Advisor"));
    assert_eq!(
        (
            e.effective_power(guardsman_oid),
            e.effective_toughness(guardsman_oid)
        ),
        (Some(3), Some(4))
    );
    assert!(e.effective_has_keyword(guardsman_oid, Keyword::Convoke));

    choose_and_resolve_exile(&mut e, target);
    assert_eq!(e.state.objects[&target].zone, Zone::Exile);
    leave_source(&mut e, "vault_guardsman");
    assert_eq!(e.state.objects[&guardsman_oid].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&target].controller, e.state.players[1].id);
    assert!(e.state.players[1].battlefield.contains(&target));
}

#[test]
fn q192_exile_cards_cast_flash_convoke_and_exact_costs() {
    for (index, (id, flash, creature, body, convoke)) in [
        ("stasis_snare", true, false, None, false),
        ("thopter_arrest", false, false, None, false),
        ("vault_guardsman", false, true, Some((3, 4)), true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(192_032_000 + index as u64);
        let _legal = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
        let source = cast_to_parked_etb(&mut e, id, exile_cast_payment(id));
        let characteristics = e.characteristics(source).expect("characteristics");
        assert_eq!(
            characteristics.has_type("Enchantment"),
            id == "stasis_snare" || id == "thopter_arrest"
        );
        assert_eq!(characteristics.is_creature(), creature, "{id}");
        assert_eq!(characteristics.colors, vec![Color::White], "{id}");
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            body.map(|(p, t)| (Some(p), Some(t)))
                .unwrap_or((None, None)),
            "{id}: printed body"
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Flash),
            flash,
            "{id}: printed Flash"
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Convoke),
            convoke,
            "{id}: printed Convoke"
        );
        assert_eq!(e.state.pending_triggers.len(), 1, "{id}: entry trigger");
    }

    // Flash Stasis Snare may be cast during the opponent's main phase.
    let mut e = engine(192_032_010);
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), e.state.players[1].id);
    e.apply_scenario_command(1, &pass())
        .expect("active player passes priority");
    assert_eq!(e.state.priority_player_id(), e.state.players[0].id);
    let card = inject_card_into_hand(&mut e, 0, "stasis_snare");
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "stasis_snare");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&card].zone, Zone::Stack);

    // A sorcery-speed Thopter Arrest cannot be cast in that same opponent main phase; the
    // rejection preserves mana, hand and stack.
    let mut e = engine(192_032_011);
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    e.apply_scenario_command(1, &pass())
        .expect("active player passes priority");
    let card = inject_card_into_hand(&mut e, 0, "thopter_arrest");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "thopter_arrest");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "sorcery-speed enchantment cannot be cast in the opponent's main phase"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());

    // Vault Guardsman convoke is mandatory to pay the shortfall: {3}{W} without convoke fails.
    let mut e = engine(192_032_012);
    inject_card_into_hand(&mut e, 0, "vault_guardsman");
    let mut outlets = Vec::new();
    for _ in 0..2 {
        let oid = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        outlets.push((oid, ObjectPaymentKind::Generic));
    }
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 3));
    let short = convoke_cast(&e, "vault_guardsman", &[], &mana(1, 0, 0, 0, 0, 3));
    assert!(
        e.apply_scenario_command(0, &short).is_err(),
        "without convoke, {{3}}{{W}} cannot pay {{5}}{{W}}"
    );
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 3));
    for (oid, _) in &outlets {
        assert!(
            !e.state.objects[oid].tapped,
            "rejected convoke taps nothing"
        );
    }
    assert!(e.state.stack.is_empty());
}

#[test]
fn q192_exile_cards_target_filters_reject_illegal_targets() {
    for (index, id) in ["stasis_snare", "thopter_arrest", "vault_guardsman"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(192_033_000 + index as u64);
        let own_creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
        let opp_creature = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
        let opp_artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        let opp_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
        let _source = cast_to_parked_etb(&mut e, id, exile_cast_payment(id));
        let mut illegal: Vec<Vec<TargetRef>> = vec![
            permanent_target(own_creature),
            permanent_target(own_artifact),
            permanent_target(opp_land),
            player_target(1),
        ];
        if id == "stasis_snare" {
            illegal.push(permanent_target(opp_artifact));
        }
        for targets in illegal {
            assert!(
                e.apply_scenario_command(0, &choose_trigger_target(targets.clone()))
                    .is_err(),
                "{id}: rejects illegal trigger target {targets:?}"
            );
            assert_eq!(
                e.state.pending_triggers.len(),
                1,
                "{id}: the trigger remains pending after a rejected target"
            );
        }
        for untouched in [
            own_creature,
            own_artifact,
            opp_creature,
            opp_artifact,
            opp_land,
        ] {
            assert_eq!(
                e.state.objects[&untouched].zone,
                Zone::Battlefield,
                "{id}: no rejected target changes zones"
            );
        }
        let legal = match id {
            "stasis_snare" | "thopter_arrest" => opp_creature,
            "vault_guardsman" => opp_artifact,
            other => panic!("unexpected card {other}"),
        };
        choose_and_resolve_exile(&mut e, legal);
        assert_eq!(
            e.state.objects[&legal].zone,
            Zone::Exile,
            "{id}: the printed legal permanent type is exiled"
        );
    }
}

#[test]
fn q192_exile_cards_source_left_first_stale_target_and_return() {
    for (index, id) in ["stasis_snare", "thopter_arrest", "vault_guardsman"]
        .into_iter()
        .enumerate()
    {
        // A source that left before its trigger resolves never exiles (pinned ruling).
        let mut e = engine(192_034_000 + index as u64 * 10);
        let target = if id == "stasis_snare" {
            inject_creature_on_battlefield(&mut e, 1, "hill_giant")
        } else {
            inject_permanent_on_battlefield(&mut e, 1, "short_sword")
        };
        let generation = e
            .state
            .zone_change_generation
            .get(&target)
            .copied()
            .unwrap_or(0);
        let _source = cast_to_parked_etb(&mut e, id, exile_cast_payment(id));
        e.apply_scenario_command(0, &choose_trigger_target(permanent_target(target)))
            .expect("target is legal while the trigger is pending");
        move_card_with_dev(&mut e, 0, id, DevZone::Graveyard);
        pass_priority_round(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{id}: a source that left first never exiles"
        );
        assert_eq!(
            e.state
                .zone_change_generation
                .get(&target)
                .copied()
                .unwrap_or(0),
            generation,
            "{id}: the target never changes zones"
        );

        // A stale target similarly does nothing, and the source remains on the battlefield.
        let mut e = engine(192_034_001 + index as u64 * 10);
        let target = if id == "stasis_snare" {
            inject_creature_on_battlefield(&mut e, 1, "hill_giant")
        } else {
            inject_permanent_on_battlefield(&mut e, 1, "short_sword")
        };
        let _source = cast_to_parked_etb(&mut e, id, exile_cast_payment(id));
        e.apply_scenario_command(0, &choose_trigger_target(permanent_target(target)))
            .expect("target is legal while the trigger is pending");
        move_card_with_dev(
            &mut e,
            1,
            if id == "stasis_snare" {
                "hill_giant"
            } else {
                "short_sword"
            },
            DevZone::Graveyard,
        );
        pass_priority_round(&mut e);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Graveyard,
            "{id}: a stale target is not exiled"
        );

        // Exile then return: immediate return on source leaving, new object, counters gone.
        let mut e = engine(192_034_002 + index as u64 * 10);
        let target = if id == "stasis_snare" {
            inject_creature_on_battlefield(&mut e, 1, "hill_giant")
        } else {
            inject_permanent_on_battlefield(&mut e, 1, "short_sword")
        };
        e.state
            .objects
            .get_mut(&target)
            .expect("target")
            .counters
            .insert(CounterKind::PlusOnePlusOne, 2);
        let generation = e
            .state
            .zone_change_generation
            .get(&target)
            .copied()
            .unwrap_or(0);
        let _source = cast_to_parked_etb(&mut e, id, exile_cast_payment(id));
        choose_and_resolve_exile(&mut e, target);
        assert_eq!(e.state.objects[&target].zone, Zone::Exile);
        assert!(!e.state.players[1].battlefield.contains(&target));
        leave_source(&mut e, id);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{id}: returned after source left"
        );
        assert_eq!(
            e.state.objects[&target].controller, e.state.players[1].id,
            "{id}: owner retains control"
        );
        assert!(e.state.players[1].battlefield.contains(&target));
        assert!(!e.state.players[1].exile.contains(&target));
        assert!(
            e.state
                .zone_change_generation
                .get(&target)
                .copied()
                .unwrap_or(0)
                > generation,
            "{id}: returned card is a new object (pinned ruling)"
        );
        assert_eq!(
            e.state.objects[&target].counter_count(CounterKind::PlusOnePlusOne),
            0,
            "{id}: counters cease to exist when the permanent leaves"
        );
    }
}

#[test]
fn q192_exile_cards_exiled_tokens_cease_to_exist() {
    let mut e = engine(192_035_001);
    let token = inject_permanent_on_battlefield(&mut e, 1, "treasure");
    assert!(e.state.players[1].battlefield.contains(&token));
    let _source = cast_to_parked_etb(
        &mut e,
        "thopter_arrest",
        exile_cast_payment("thopter_arrest"),
    );
    choose_and_resolve_exile(&mut e, token);
    assert!(
        !e.state.players[1].battlefield.contains(&token),
        "the exiled token leaves the battlefield"
    );
    assert!(
        !e.state.players[1].exile.contains(&token),
        "an exiled token ceases to exist rather than waiting in exile"
    );
    assert!(battlefield_token_oids(&e, 1, "treasure").is_empty());
    leave_source(&mut e, "thopter_arrest");
    assert!(
        battlefield_token_oids(&e, 1, "treasure").is_empty(),
        "the ceased token never returns when the source leaves"
    );
}

#[test]
fn q192_exile_cards_reject_foreign_trigger_target_choice_and_convoke_contributors() {
    for (index, id) in ["stasis_snare", "thopter_arrest", "vault_guardsman"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(192_037_000 + index as u64);
        let target = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
        let source = cast_to_parked_etb(&mut e, id, exile_cast_payment(id));
        assert_eq!(e.state.pending_triggers.len(), 1);
        assert!(
            e.apply_scenario_command(1, &choose_trigger_target(permanent_target(target)))
                .is_err(),
            "{id}: only the trigger controller may choose its entry target"
        );
        assert_eq!(
            e.state.pending_triggers.len(),
            1,
            "{id}: a rejected foreign choice leaves the trigger pending"
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
        choose_and_resolve_exile(&mut e, target);
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Exile,
            "{id}: the controller's legal choice still resolves"
        );
    }

    // Convoke cannot be paid with an opponent-controlled creature, even where the foreign
    // contribution is what would make the payment sufficient.
    let mut e = engine(192_037_010);
    let guardsman = inject_card_into_hand(&mut e, 0, "vault_guardsman");
    let own_outlet = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let foreign_outlet = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let payment = mana(1, 0, 0, 0, 0, 3);
    give_mana(&mut e, 0, payment);
    let before_pool = format!("{:?}", e.state.players[0].mana_pool);
    let attempt = convoke_cast(
        &e,
        "vault_guardsman",
        &[
            (own_outlet, ObjectPaymentKind::Generic),
            (foreign_outlet, ObjectPaymentKind::Generic),
        ],
        &payment,
    );
    assert!(
        e.apply_scenario_command(0, &attempt).is_err(),
        "an opponent-controlled creature cannot pay Convoke"
    );
    assert_eq!(format!("{:?}", e.state.players[0].mana_pool), before_pool);
    assert_eq!(e.state.objects[&guardsman].zone, Zone::Hand);
    assert!(!e.state.objects[&own_outlet].tapped);
    assert!(!e.state.objects[&foreign_outlet].tapped);
    assert!(e.state.stack.is_empty());
}

type CostFn = fn() -> ManaGift;

#[test]
fn q192_all_cards_reject_underfunded_casts_atomically() {
    let cases: [(&str, CostFn); 12] = [
        ("aladdins_ring", || mana(0, 0, 0, 0, 0, 8)),
        ("rod_of_ruin", || mana(0, 0, 0, 0, 0, 4)),
        ("stinging_barrier", || mana(0, 2, 0, 0, 0, 2)),
        ("lightning-core_excavator", || mana(0, 0, 0, 0, 0, 1)),
        ("boreal_griffin", || mana(2, 0, 0, 0, 0, 3)),
        ("frostpeak_yeti", || mana(0, 1, 0, 0, 0, 3)),
        ("grim_draugr", || mana(0, 0, 1, 0, 0, 2)),
        ("hailstorm_valkyrie", || mana(0, 0, 1, 0, 0, 3)),
        ("pilfering_hawk", || mana(0, 1, 0, 0, 0, 1)),
        ("stasis_snare", || mana(2, 0, 0, 0, 0, 1)),
        ("thopter_arrest", || mana(1, 0, 0, 0, 0, 2)),
        ("vault_guardsman", || mana(1, 0, 0, 0, 0, 5)),
    ];
    for (index, (id, cost)) in cases.into_iter().enumerate() {
        let mut e = engine(192_036_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, id);
        give_mana(&mut e, 0, underfunded(cost()));
        let before_pool = format!("{:?}", e.state.players[0].mana_pool);
        let hand_before = (e.state.players[0].hand.len(), e.state.players[1].hand.len());
        let library_before = (
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
        );
        let graveyard_before = (
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len(),
        );
        let slot = hand_index_for_card(&e, 0, id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{id}: underfunded cast is rejected"
        );
        assert_eq!(format!("{:?}", e.state.players[0].mana_pool), before_pool);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(
            (e.state.players[0].hand.len(), e.state.players[1].hand.len()),
            hand_before
        );
        assert_eq!(
            (
                e.state.players[0].library.len(),
                e.state.players[1].library.len()
            ),
            library_before
        );
        assert_eq!(
            (
                e.state.players[0].graveyard.len(),
                e.state.players[1].graveyard.len()
            ),
            graveyard_before
        );
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
        assert!(e.state.stack.is_empty());
    }
}
