//! Actual-card scenarios for the queue-v104 "pump riders" cohort: Stone Kavu, Pygmy Pyrosaur,
//! Chartooth Cougar, Tyrant of Kher Ridges and Viashivan Dragon.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 602.1/602.2: the `{R}: This creature gets +1/+0 until end of turn.` line is an activated
//! ability paid with its exact printed mana. CR 611.2a applies the pump until end of turn and
//! CR 514.2 removes it at cleanup. CR 509.1b rejects a blocker that disobeys a blocking
//! restriction. CR 702.29a-c and 702.29e-f make Mountaincycling a hand-zone activated ability
//! that discards the card and searches the library for a Mountain card. CR 702.9a-b makes flying an evasion
//! ability, CR 603.6a makes the entry damage a triggered ability, and CR 120.3 fixes the printed
//! damage amount.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, BlockPair, RuledCommand,
};

/// One card's exact printed pump activations, in printed order.
struct Case {
    id: &'static str,
    /// Printed mana value and printed body.
    power: u32,
    toughness: u32,
    /// (cost, power delta, toughness delta) per printed activated pump.
    pumps: &'static [(&'static str, i32, i32)],
}

const STONE_KAVU: Case = Case {
    id: "stone_kavu",
    // {4}{G} 3/3
    power: 3,
    toughness: 3,
    pumps: &[("{R}", 1, 0), ("{W}", 0, 1)],
};
const PYGMY_PYROSAUR: Case = Case {
    id: "pygmy_pyrosaur",
    // {1}{R} 1/1
    power: 1,
    toughness: 1,
    pumps: &[("{R}", 1, 0)],
};
const CHARTOOTH_COUGAR: Case = Case {
    id: "chartooth_cougar",
    // {5}{R} 4/4
    power: 4,
    toughness: 4,
    pumps: &[("{R}", 1, 0)],
};
const TYRANT_OF_KHER_RIDGES: Case = Case {
    id: "tyrant_of_kher_ridges",
    // {4}{R}{R} 4/5
    power: 4,
    toughness: 5,
    pumps: &[("{R}", 1, 0)],
};
const VIASHIVAN_DRAGON: Case = Case {
    id: "viashivan_dragon",
    // {2}{R}{R}{G}{G} 4/4
    power: 4,
    toughness: 4,
    pumps: &[("{R}", 1, 0), ("{G}", 0, 1)],
};

fn cases() -> [Case; 5] {
    [
        STONE_KAVU,
        PYGMY_PYROSAUR,
        CHARTOOTH_COUGAR,
        TYRANT_OF_KHER_RIDGES,
        VIASHIVAN_DRAGON,
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    engine_with(seed, &[deck_card], &[])
}

fn engine_with(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let pool = &e.state.players[0].mana_pool.unrestricted();
    (
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    )
}

/// Printed mana for the card's own cost, as an exact pool gift.
fn cast_gift(id: &str) -> ManaGift {
    match id {
        "stone_kavu" => ManaGift {
            g: 1,
            c: 4,
            ..Default::default()
        },
        "pygmy_pyrosaur" => ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        "chartooth_cougar" => ManaGift {
            r: 1,
            c: 5,
            ..Default::default()
        },
        "tyrant_of_kher_ridges" => ManaGift {
            r: 2,
            c: 4,
            ..Default::default()
        },
        "viashivan_dragon" => ManaGift {
            r: 2,
            g: 2,
            c: 2,
            ..Default::default()
        },
        other => panic!("{other}: no printed cost recorded"),
    }
}

fn cost_gift(cost: &str) -> ManaGift {
    match cost {
        "{R}" => ManaGift {
            r: 1,
            ..Default::default()
        },
        "{W}" => ManaGift {
            w: 1,
            ..Default::default()
        },
        "{G}" => ManaGift {
            g: 1,
            ..Default::default()
        },
        other => panic!("{other}: unexpected printed activation cost"),
    }
}

/// Put the card onto the battlefield through the printed permanent cast.
fn cast_card(e: &mut GameEngine, id: &str) -> u32 {
    give_mana(e, 0, cast_gift(id));
    let slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    semantic::accepted(e, 0, &cast_spell(hand_slot, vec![]));
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{id}: resolves onto the battlefield"
    );
    slot
}

/// Put the card onto the battlefield with its real printed characteristics without casting it, so
/// an entry trigger cannot interfere with a pump-only assertion. The printed cast is exercised by
/// the canaries instead.
fn place_card(e: &mut GameEngine, id: &str) -> u32 {
    inject_card_into_hand(e, 0, id);
    relocate_to_battlefield(e, 0, id, false)
}

/// Put a deck copy onto the battlefield through the engine entry point, which publishes the
/// real characteristics and rules annotations (including the block restriction).
fn place_ready(e: &mut GameEngine, player: usize, id: &str) -> u32 {
    move_ready_to_battlefield(e, player, id)
}

fn activate(e: &mut GameEngine, source: u32, ability_index: u32) {
    let command = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Battlefield as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command)
        .expect("activate the printed pump");
    assert_eq!(e.state.stack.len(), 1, "one ability is on the stack");
    resolve_entire_stack_two_player(e);
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(
            tricerules_proto::ruled::v1::ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: target_object(object_id),
            },
        )),
    }
}

#[test]
fn q104_pump_riders_canary_pygmy_pyrosaur_pumps_itself_by_the_printed_amount() {
    // The simplest member: one body, one printed `{R}: +1/+0`. A 1/1 becomes a 2/1, an exact
    // printed delta that a `+0/+1` or a no-op implementation cannot produce.
    let case = case("pygmy_pyrosaur");
    let mut e = engine(104_010_001, case.id);
    let body = cast_card(&mut e, case.id);
    assert_eq!(
        (e.effective_power(body), e.effective_toughness(body)),
        (Some(case.power), Some(case.toughness)),
        "printed 1/1"
    );
    give_mana(&mut e, 0, cost_gift("{R}"));
    activate(&mut e, body, 0);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cost consumed");
    assert_eq!(
        (e.effective_power(body), e.effective_toughness(body)),
        (Some(2), Some(1)),
        "the printed +1/+0 pump is visible on the effective characteristics"
    );
}

#[test]
fn q104_pump_riders_canary_tyrant_of_kher_ridges_damages_any_target_on_entry() {
    // The hardest member's payload: the entry trigger deals exactly the printed 4 damage to any
    // target, and the same body still has its printed `{R}: +1/+0` pump afterwards.
    let case = case("tyrant_of_kher_ridges");
    let mut e = engine(104_010_002, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 5, 5);
    give_mana(&mut e, 0, cast_gift(case.id));
    let slot = inject_card_into_hand(&mut e, 0, case.id);
    let hand_slot = hand_index_for_card(&e, 0, case.id);
    semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    // The entry trigger asks for its any-target; supply the opposing creature.
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the printed entry trigger waits for its any-target"
    );
    semantic::accepted(&mut e, 0, &choose_trigger_target(victim));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Battlefield,
        "5 toughness survives the printed 4 damage"
    );
    assert_eq!(
        e.state.objects[&victim].damage, 4,
        "exactly the printed 4 damage is marked (CR 120.3)"
    );
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "the Dragon is on the battlefield"
    );
    give_mana(&mut e, 0, cost_gift("{R}"));
    activate(&mut e, slot, 0);
    assert_eq!(
        (e.effective_power(slot), e.effective_toughness(slot)),
        (Some(5), Some(5)),
        "the printed red pump still applies to the 4/5 body"
    );
}

#[test]
fn q104_pump_riders_each_card_has_exactly_its_printed_pump_activations() {
    let registry = tricerules_cards::registry::global();
    for case in cases() {
        let face = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id))
            .primary_face();
        assert_eq!(
            face.power,
            Some(case.power as i32),
            "{}: printed power",
            case.id
        );
        assert_eq!(
            face.toughness,
            Some(case.toughness as i32),
            "{}: printed toughness",
            case.id
        );
        // Every printed pump is a separate activated ability in printed order; Mountaincycling is
        // a separate hand-zone ability and is checked by its own test.
        let pumps: Vec<_> = face
            .activated_abilities
            .iter()
            .filter(|ability| {
                ability.source_zone == tricerules_cards::AbilitySourceZone::Battlefield
            })
            .collect();
        assert_eq!(
            pumps.len(),
            case.pumps.len(),
            "{}: printed pump count",
            case.id
        );
        for (index, (cost, power, toughness)) in case.pumps.iter().enumerate() {
            let ability = pumps[index];
            assert_eq!(
                ability.costs,
                [tricerules_cards::primitives::AbilityCost::Mana(
                    tricerules_cards::ManaCost::parse(cost).expect("printed cost")
                )],
                "{}: pump {index} printed cost",
                case.id
            );
            assert_eq!(
                ability.effect,
                [tricerules_cards::primitives::SpellEffectKind::PumpTarget {
                    power: *power,
                    toughness: *toughness,
                    scale: None,
                    subject: tricerules_cards::primitives::EffectSubject::Source,
                }],
                "{}: pump {index} is the printed self-only pump",
                case.id
            );
            assert!(
                ability.targeting.is_none(),
                "{}: pump {index} is untargeted",
                case.id
            );
        }
    }
}

#[test]
fn q104_pump_riders_each_printed_pump_applies_and_expires_at_cleanup() {
    // CR 611.2a/514.2: each pump is until end of turn and every printed activation is reachable.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(104_011_000 + index as u64, case.id);
        let body = place_card(&mut e, case.id);
        let mut expected_power = case.power as i32;
        let mut expected_toughness = case.toughness as i32;
        for (pump_index, (cost, power, toughness)) in case.pumps.iter().enumerate() {
            give_mana(&mut e, 0, cost_gift(cost));
            activate(&mut e, body, pump_index as u32);
            expected_power += power;
            expected_toughness += toughness;
            assert_eq!(
                (e.effective_power(body), e.effective_toughness(body)),
                (Some(expected_power as u32), Some(expected_toughness as u32)),
                "{}: pump {pump_index} accumulates on the effective body",
                case.id
            );
        }
        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(body), e.effective_toughness(body)),
            (Some(case.power), Some(case.toughness)),
            "{}: CR 514.2 restores the printed body",
            case.id
        );
    }
}

#[test]
fn q104_pump_riders_pumps_are_source_only_and_never_target() {
    // The printed pumps say "This creature gets ...", not "target creature". A bystander on either
    // side must be untouched, and the activation must never ask for a target.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(104_012_000 + index as u64, case.id);
        let body = place_card(&mut e, case.id);
        let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let own_other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        for (pump_index, (cost, _, _)) in case.pumps.iter().enumerate() {
            give_mana(&mut e, 0, cost_gift(cost));
            let command = RuledCommand {
                cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                    source_object_id: body,
                    source_zone: AbilitySourceZone::Battlefield as i32,
                    expected_zone_change_generation: e
                        .state
                        .zone_change_generation
                        .get(&body)
                        .copied()
                        .unwrap_or(0),
                    ability_index: pump_index as u32,
                    targets: vec![],
                    ..Default::default()
                })),
            };
            e.apply_scenario_command(0, &command)
                .unwrap_or_else(|error| {
                    panic!(
                        "{}: untargeted pump {pump_index} activation: {error:?}",
                        case.id
                    )
                });
            assert!(
                e.state.pending_triggers.is_empty(),
                "{}: untargeted pump {pump_index} asks for no target",
                case.id
            );
            resolve_entire_stack_two_player(&mut e);
        }
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: the opposing creature is untouched",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(own_other),
                e.effective_toughness(own_other)
            ),
            (Some(2), Some(2)),
            "{}: another creature you control is untouched",
            case.id
        );
    }
}

#[test]
fn q104_pump_riders_each_pump_requires_its_exact_printed_mana() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(104_013_000 + index as u64, case.id);
        let body = place_card(&mut e, case.id);
        let before_pool = pool(&e);
        let before_command_index = e.state.command_index;
        for pump_index in 0..case.pumps.len() {
            assert!(
                e.apply_scenario_command(
                    0,
                    &RuledCommand {
                        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                            source_object_id: body,
                            source_zone: AbilitySourceZone::Battlefield as i32,
                            expected_zone_change_generation: e
                                .state
                                .zone_change_generation
                                .get(&body)
                                .copied()
                                .unwrap_or(0),
                            ability_index: pump_index as u32,
                            ..Default::default()
                        })),
                    },
                )
                .is_err(),
                "{}: pump {pump_index} needs its exact printed mana",
                case.id
            );
        }
        assert_eq!(
            pool(&e),
            before_pool,
            "{}: a rejected activation spends no mana",
            case.id
        );
        assert_eq!(
            e.state.command_index, before_command_index,
            "{}: a rejected activation does not advance the command position",
            case.id
        );
        assert_eq!(
            (e.effective_power(body), e.effective_toughness(body)),
            (Some(case.power), Some(case.toughness)),
            "{}: a rejected activation changes no characteristics",
            case.id
        );
    }
}

#[test]
fn q104_pump_riders_cannot_block_restriction_is_source_only() {
    // CR 509.1b plus the printed "This creature can't block." The restriction is published, the
    // engine rejects the forbidden block, and an ordinary creature may still block.
    let mut e = engine_with(104_014_001, &[], &["pygmy_pyrosaur"]);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let restricted = place_ready(&mut e, 1, "pygmy_pyrosaur");
    let ordinary = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 1, restricted),
        vec!["Can't block"],
        "the printed block restriction is published"
    );
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == restricted),
        "the restricted creature is never offered as a blocker"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == ordinary),
        "an unrestricted creature may still block"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: restricted,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden block"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: ordinary,
        }]),
    )
    .expect("the ordinary blocker is accepted");
}

#[test]
fn q104_pump_riders_canary_chartooth_cougar_cycles_for_a_mountain_without_drawing() {
    // CR 702.29a-c and 702.29e-f plus the four pinned 2009-02-01 rulings: Mountaincycling is an
    // ability used from hand, it discards the card, it searches for a card with the Mountain land
    // type, and it never draws a card.
    let case = case("chartooth_cougar");
    let mut e = engine(104_015_001, case.id);
    let source = inject_card_into_hand(&mut e, 0, case.id);
    let mountain = inject_library_card(&mut e, 0, "mountain");
    let forest = inject_library_card(&mut e, 0, "forest");
    e.state.players[0].library.retain(|oid| *oid != mountain);
    e.state.players[0].library.push_front(mountain);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let command = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            // The printed pump is ability 0; Mountaincycling is the second printed ability.
            ability_index: 1,
            ..Default::default()
        })),
    };
    let hand_before = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &command)
        .expect("activate Mountaincycling from hand");
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the cycled card is discarded, not cast"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the printed two generic mana cycling cost is consumed"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1,
        "only the cycled card leaves hand before the search resolves"
    );
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("Mountaincycling resolves");
    let choice = find_resolution_choice(&batch).expect("private library search");
    assert_eq!(
        choice.deciding_player_id, 0,
        "the searcher chooses privately"
    );
    assert_eq!(
        choice.candidate_object_ids,
        [mountain],
        "only the Mountain land type is offered"
    );
    assert!(
        !choice.candidate_object_ids.contains(&forest),
        "a Forest is never offered"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![mountain]))
        .expect("choose the Mountain");
    assert_eq!(
        e.state.objects[&mountain].zone,
        Zone::Hand,
        "the found Mountain goes to hand"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the searched card replaces the cycled one and nothing is drawn"
    );
}

#[test]
fn q104_pump_riders_chartooth_cougar_may_decline_an_available_mountain() {
    // Pinned 2009-02-01: "You can also choose not to find a card, even if there is a Mountain card
    // in your library." The search must complete with an empty selection.
    let case = case("chartooth_cougar");
    let mut e = engine(104_015_002, case.id);
    let source = inject_card_into_hand(&mut e, 0, case.id);
    let mountain = inject_library_card(&mut e, 0, "mountain");
    e.state.players[0].library.retain(|oid| *oid != mountain);
    e.state.players[0].library.push_front(mountain);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                source_object_id: source,
                source_zone: AbilitySourceZone::Hand as i32,
                expected_zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&source)
                    .copied()
                    .unwrap_or(0),
                ability_index: 1,
                ..Default::default()
            })),
        },
    )
    .expect("activate Mountaincycling from hand");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("Mountaincycling resolves");
    let choice = find_resolution_choice(&batch).expect("private library search");
    assert!(
        choice.candidate_object_ids.contains(&mountain),
        "the Mountain is available to find"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("declining an optional search is legal");
    assert_eq!(
        e.state.objects[&mountain].zone,
        Zone::Library,
        "a declined search leaves the Mountain in the library"
    );
}

#[test]
fn q104_pump_riders_chartooth_cougar_finds_a_nonbasic_mountain() {
    // Pinned 2009-02-01: "You can choose to find any card with the Mountain land type, including
    // nonbasic lands."
    let case = case("chartooth_cougar");
    let mut e = engine(104_015_003, case.id);
    let source = inject_card_into_hand(&mut e, 0, case.id);
    // "Mountain Valley" is a nonbasic land that does not have the Mountain subtype, so use a real
    // nonbasic Mountain-type land instead: "Arid Mesa" is not one, but "Sacred Foundry" is.
    let nonbasic_mountain = inject_library_card(&mut e, 0, "sacred_foundry");
    e.state.players[0]
        .library
        .retain(|oid| *oid != nonbasic_mountain);
    e.state.players[0].library.push_front(nonbasic_mountain);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                source_object_id: source,
                source_zone: AbilitySourceZone::Hand as i32,
                expected_zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&source)
                    .copied()
                    .unwrap_or(0),
                ability_index: 1,
                ..Default::default()
            })),
        },
    )
    .expect("activate Mountaincycling from hand");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("Mountaincycling resolves");
    let choice = find_resolution_choice(&batch).expect("private library search");
    assert_eq!(
        choice.candidate_object_ids,
        [nonbasic_mountain],
        "a nonbasic land with the Mountain type is a legal find"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![nonbasic_mountain]))
        .expect("choose the nonbasic Mountain");
    assert_eq!(
        e.state.objects[&nonbasic_mountain].zone,
        Zone::Hand,
        "the nonbasic Mountain goes to hand"
    );
}

#[test]
fn q104_pump_riders_flying_bodies_are_evasive_and_still_pump() {
    // CR 702.9a-b: the two Dragons print Flying. A ground creature cannot block them, and the
    // printed pumps still apply to the same source.
    for (index, id) in ["tyrant_of_kher_ridges", "viashivan_dragon"]
        .into_iter()
        .enumerate()
    {
        let case = case(id);
        let mut e = engine_with(104_016_000 + index as u64, &[id], &[]);
        // The dev entry still fires the printed entry trigger for Tyrant, so resolve it against an
        // expendable opposing creature before the combat step.
        let survivor = inject_creature_with_stats(&mut e, 1, "hill_giant", 6, 6);
        let dragon = place_ready(&mut e, 0, id);
        if e.state.pending_triggers.len() == 1 {
            semantic::accepted(&mut e, 0, &choose_trigger_target(survivor));
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(
                e.state.objects[&survivor].damage, 4,
                "{id}: the printed entry damage uses its own target"
            );
        }
        let ground = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        assert!(
            e.effective_has_keyword(dragon, tricerules_cards::Keyword::Flying),
            "{id}: printed flying is published"
        );
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![dragon]))
            .expect("declare the flying attacker");
        pass_both_players(&mut e);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.blocker_id == ground),
            "{id}: a creature without flying or reach cannot block"
        );
        let (cost, power, toughness) = case.pumps[0];
        give_mana(&mut e, 0, cost_gift(cost));
        activate(&mut e, dragon, 0);
        assert_eq!(
            (e.effective_power(dragon), e.effective_toughness(dragon)),
            (
                Some(case.power + power as u32),
                Some(case.toughness + toughness as u32)
            ),
            "{id}: the printed pump still applies"
        );
    }
}

#[test]
fn q104_pump_riders_mountaincycling_is_not_a_spell_cast() {
    // Pinned 2009-02-01: "Effects that interact with spells ... will not [interact with
    // Mountaincycling]." The activation never becomes a spell on the stack and never asks for a
    // cast-time mode or target.
    let case = case("chartooth_cougar");
    let mut e = engine(104_017_001, case.id);
    let source = inject_card_into_hand(&mut e, 0, case.id);
    let mountain = inject_library_card(&mut e, 0, "mountain");
    e.state.players[0].library.retain(|oid| *oid != mountain);
    e.state.players[0].library.push_front(mountain);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let spells_cast_before = e.state.turn_history.current.spells_cast;
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                source_object_id: source,
                source_zone: AbilitySourceZone::Hand as i32,
                expected_zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&source)
                    .copied()
                    .unwrap_or(0),
                ability_index: 1,
                ..Default::default()
            })),
        },
    )
    .expect("activate Mountaincycling from hand");
    assert_eq!(
        e.state.turn_history.current.spells_cast, spells_cast_before,
        "Mountaincycling is an ability, not a spell"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "exactly one activated ability is on the stack"
    );
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("Mountaincycling resolves");
    let choice = find_resolution_choice(&batch).expect("private library search");
    let mountain = choice.candidate_object_ids[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![mountain]))
        .expect("choose a Mountain");
}

#[test]
fn q104_pump_riders_the_dragons_are_printed_as_two_separate_pumps() {
    // Viashivan Dragon prints `{R}: +1/+0` and `{G}: +0/+1` as two distinct abilities. A future
    // collapse into one parameterized pump would drop a printed activation, so pin both.
    let registry = tricerules_cards::registry::global();
    let face = registry
        .get("viashivan_dragon")
        .expect("viashivan_dragon")
        .primary_face();
    assert_eq!(
        face.activated_abilities.len(),
        2,
        "two printed activated abilities"
    );
    assert_eq!(
        face.activated_abilities[0].costs,
        [tricerules_cards::primitives::AbilityCost::Mana(
            tricerules_cards::ManaCost::parse("{R}").expect("printed cost")
        )]
    );
    assert_eq!(
        face.activated_abilities[1].costs,
        [tricerules_cards::primitives::AbilityCost::Mana(
            tricerules_cards::ManaCost::parse("{G}").expect("printed cost")
        )]
    );
    let stone = registry
        .get("stone_kavu")
        .expect("stone_kavu")
        .primary_face();
    assert_eq!(
        stone.activated_abilities.len(),
        2,
        "Stone Kavu also prints two different pumps"
    );
    assert_eq!(
        stone.activated_abilities[0].costs,
        [tricerules_cards::primitives::AbilityCost::Mana(
            tricerules_cards::ManaCost::parse("{R}").expect("printed cost")
        )],
        "the red pump is first"
    );
    assert_eq!(
        stone.activated_abilities[1].costs,
        [tricerules_cards::primitives::AbilityCost::Mana(
            tricerules_cards::ManaCost::parse("{W}").expect("printed cost")
        )],
        "the white pump is second"
    );
}
