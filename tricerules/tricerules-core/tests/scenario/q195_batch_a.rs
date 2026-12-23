//! Actual-card scenarios for the queue-v195 three-family batch.
//!
//! * `q195-01-targeted-utility-lands`: Rogue's Passage, Smoldering Spires, Sunscorched Desert.
//! * `q195-02-mana-utility-artifacts`: Commander's Sphere, Murmuring Volume, Snapping Voidcraw,
//!   Savvy Profiteer.
//! * `q195-03-sacrifice-activated-utility`: Cephalid Scout, Dawntreader Elk, Dedicated Martyr,
//!   Font of Fortunes, Gibbering Barricade.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
//!
//! CR 106.1 (mana types), 107.4j ({C}), 115.1/601.2c (target selection), 118.3 (costs),
//! 119.4 (paying life), 121.1 (draw), 302.6/602.5a (summoning sickness with {T} costs),
//! 400.7/400.3 (zone changes), 509.1b (blocking restrictions), 601.2f (spells),
//! 602.1/602.2 (activated abilities), 603.6a (entry triggers), 605.1a/605.3b (mana abilities
//! resolve immediately), 608.2b (stale targets), 611.2a/514.2 (cleanup expiry),
//! 611.2c/613.4c (until-end-of-turn modifiers), 701.7a/701.21a (sacrifice and cost payment),
//! 701.23/701.24 (search, shuffle), 702.3 (defender), 702.9a-b (flying), 702.114a (devoid),
//! 903.4 (Commander color identity) and 704.5f (lethal damage).
use super::helpers::{
    choose_trigger_targets, mana_gift, permanent_target, player_mana, stack_library_top,
};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::{EngineDeck, GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{
    BlockPair, ResolutionChoiceRequired, RuledCommand, TargetRef, TargetRefKind,
};

fn pid(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].id
}

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("forest", &[])]),
    )
}

pub(crate) fn commander_engine(seed: u64, commanders: &[&str]) -> GameEngine {
    let mainboard = [
        "arcane_signet",
        "command_tower",
        "forest",
        "forest",
        "forest",
        "forest",
        "forest",
        "forest",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let decks = Some(vec![
        EngineDeck {
            mainboard,
            commanders: commanders.iter().map(|name| (*name).to_owned()).collect(),
        },
        EngineDeck {
            mainboard: vec!["island".to_owned(); 8],
            commanders: vec!["kami_of_the_crescent_moon".to_owned()],
        },
    ]);
    let mut e = GameEngine::new_with_commander_decks(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("commander engine");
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
    } else if m.c > 0 {
        m.c -= 1;
    }
    m
}

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn mana_command(e: &GameEngine, source: u32, ability_index: u32, option: u32) -> RuledCommand {
    let mut command = activate_ability_for(e, source, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!();
    };
    activation.mana_option_index = option;
    command
}

fn activate_mana(
    e: &mut GameEngine,
    player: usize,
    source: u32,
    ability_index: u32,
    option: u32,
) -> Result<(), tricerules_core::EngineError> {
    let p = pid(e, player);
    let command = mana_command(e, source, ability_index, option);
    e.apply_scenario_command(p, &command).map(|_| ())
}

fn with_costs(
    e: &GameEngine,
    source: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
    cost_selections: Vec<tricerules_proto::ruled::v1::CostSelection>,
) -> RuledCommand {
    let mut command = activate_ability_for(e, source, ability_index, targets);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!();
    };
    activation.cost_selections = cost_selections;
    command
}

fn cast_to_battlefield(e: &mut GameEngine, player: usize, card: &str, payment: ManaGift) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    let p = pid(e, player);
    give_mana(e, p, payment);
    let slot = hand_index_for_card(e, player, card);
    e.apply_scenario_command(p, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("{card}: cast rejected: {error:?}"));
    assert_eq!(
        player_mana(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card}: exact printed cast cost"
    );
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "{card}: resolves onto the battlefield"
    );
    oid
}

fn play_land_card(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    let p = pid(e, player);
    let slot = hand_index_for_card(e, player, card);
    e.apply_scenario_command(p, &play_land(slot))
        .unwrap_or_else(|error| panic!("{card}: land play rejected: {error:?}"));
    assert_eq!(e.state.objects[&oid].zone, Zone::Battlefield);
    oid
}

fn ready_creature(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    power: u32,
    toughness: u32,
) -> u32 {
    inject_creature_with_stats(e, player, card_id, power, toughness)
}

fn advance_to_next_own_turn(e: &mut GameEngine) {
    let p0 = pid(e, 0);
    let p1 = pid(e, 1);
    end_active_turn(e, p0);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p1, "opponent turn");
    end_active_turn(e, p1);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p0, "own next turn");
}

fn declare_attacker(e: &mut GameEngine, active: usize, attacker: u32) {
    let ap = pid(e, active);
    let dp = pid(e, 1 - active);
    e.apply_scenario_command(ap, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(ap, &pass())
        .expect("active pass in beginning of combat");
    e.apply_scenario_command(dp, &pass())
        .expect("defender pass in beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(ap, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
}

fn reach_blockers(e: &mut GameEngine, active: usize, attacker: u32) {
    declare_attacker(e, active, attacker);
    let ap = pid(e, active);
    let dp = pid(e, 1 - active);
    e.apply_scenario_command(ap, &pass())
        .expect("active pass after attackers");
    e.apply_scenario_command(dp, &pass())
        .expect("defender pass to blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
}

fn shuffle_log_count(batch: &tricerules_proto::ruled::v1::RuledEventBatch) -> usize {
    batch
        .events
        .iter()
        .filter(|event| {
            matches!(
                &event.ev,
                Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
            )
        })
        .count()
}

fn find_resolution_choice(
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
) -> Option<ResolutionChoiceRequired> {
    batch.events.iter().find_map(|event| match &event.ev {
        Some(Ev::ResolutionChoiceRequired(choice)) => Some(choice.clone()),
        _ => None,
    })
}

fn hand_slot(e: &GameEngine, player: usize, oid: u32) -> u32 {
    e.state.players[player]
        .hand
        .iter()
        .position(|candidate| *candidate == oid)
        .expect("card in hand") as u32
}

// ============================================================================
// Family 01: targeted utility lands
// ============================================================================

#[test]
fn q195_canary_lands_simplest_sunscorched_desert() {
    let mut e = engine(195_010_001);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    inject_card_into_hand(&mut e, 0, "sunscorched_desert");
    let slot = hand_index_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Sunscorched Desert");
    let land = battlefield_object_for_card(&e, 0, "sunscorched_desert");
    assert!(!e.state.objects[&land].tapped, "enters untapped");
    assert_eq!(e.state.pending_triggers.len(), 1, "entry trigger waits");
    e.apply_scenario_command(p0, &choose_trigger_targets(player_target(p1)))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 19, "exactly 1 damage");
    assert_eq!(e.state.players[0].life, 20, "controller unaffected");

    e.apply_scenario_command(p0, &activate_ability_for(&e, land, 0, vec![]))
        .expect("tap for {C}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.objects[&land].tapped);
    assert!(
        e.state.stack.is_empty(),
        "mana ability does not use the stack"
    );
}

#[test]
fn q195_canary_lands_hardest_rogues_passage() {
    let mut e = engine(195_011_001);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let land = play_land_card(&mut e, 0, "rogues_passage");
    assert!(!e.state.objects[&land].tapped);
    let attacker = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    let blocker = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    e.apply_scenario_command(
        p0,
        &activate_ability_for(&e, land, 1, permanent_target(attacker)),
    )
    .expect("activate {4}, {T}: target creature can't be blocked");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{4}} cost");
    assert!(e.state.objects[&land].tapped, "tap cost paid");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert!(zone_view_rules_annotation_labels(&mut e, 0, attacker)
        .contains(&"Can't be blocked".to_string()));

    reach_blockers(&mut e, 0, attacker);
    let legal = e.initial_response_batch().legal_by_player[&1]
        .legal_block_pairs
        .clone();
    assert!(legal.iter().all(|pair| pair.attacker_id != attacker));
    assert!(e
        .apply_scenario_command(
            p1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .is_err());
}

#[test]
fn q195_land_cards_cast_or_play_with_exact_characteristics_and_mana() {
    struct Case {
        id: &'static str,
        types: &'static [&'static str],
        enters_tapped: bool,
        mana: (u32, u32, u32, u32, u32, u32),
    }
    let cases = [
        Case {
            id: "rogues_passage",
            types: &["Land"],
            enters_tapped: false,
            mana: (0, 0, 0, 0, 0, 1),
        },
        Case {
            id: "smoldering_spires",
            types: &["Land"],
            enters_tapped: true,
            mana: (0, 0, 0, 1, 0, 0),
        },
        Case {
            id: "sunscorched_desert",
            types: &["Land", "Desert"],
            enters_tapped: false,
            mana: (0, 0, 0, 0, 0, 1),
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(195_012_000 + index as u64);
        let land = play_land_card(&mut e, 0, case.id);
        let characteristics = e.characteristics(land).expect("land characteristics");
        assert_eq!(
            characteristics
                .types
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            case.types,
            "{}: printed types",
            case.id
        );
        assert!(characteristics.colors.is_empty(), "{}", case.id);
        assert!(characteristics.keywords.is_empty(), "{}", case.id);
        assert_eq!(
            e.state.objects[&land].tapped, case.enters_tapped,
            "{}: printed entry state",
            case.id
        );
        assert_eq!(
            tricerules_cards::registry::global()
                .get(case.id)
                .expect("registered")
                .color_identity()
                .into_iter()
                .map(|color| match color {
                    Color::White => 'W',
                    Color::Blue => 'U',
                    Color::Black => 'B',
                    Color::Red => 'R',
                    Color::Green => 'G',
                })
                .collect::<String>(),
            if case.id == "smoldering_spires" {
                "R"
            } else {
                ""
            },
            "{}: printed color identity",
            case.id
        );

        let mut mana_land = engine(195_013_000 + index as u64);
        let mana_source = inject_permanent_on_battlefield(&mut mana_land, 0, case.id);
        mana_land
            .apply_scenario_command(0, &activate_ability_for(&mana_land, mana_source, 0, vec![]))
            .unwrap_or_else(|error| panic!("{}: mana ability: {error:?}", case.id));
        assert_eq!(
            player_mana(&mana_land, 0),
            case.mana,
            "{}: printed mana",
            case.id
        );
        assert!(mana_land.state.objects[&mana_source].tapped, "{}", case.id);
        assert!(mana_land.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q195_sunscorched_desert_targets_player_or_planeswalker_and_fizzles_stale_target() {
    // A planeswalker target loses exactly one loyalty; a bystander is unaffected.
    let mut e = engine(195_014_001);
    let p0 = pid(&e, 0);
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);
    inject_card_into_hand(&mut e, 0, "sunscorched_desert");
    let slot = hand_index_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Sunscorched Desert");
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(jace)))
        .expect("target the planeswalker");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&jace].counters.get(&CounterKind::Loyalty),
        Some(&2),
        "one damage removes one loyalty counter"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "planeswalker was the only target"
    );
    assert!(e.state.objects[&jace].zone == Zone::Battlefield);

    // A creature is outside the printed "player or planeswalker" scope.
    let mut e = engine(195_014_002);
    let p0 = pid(&e, 0);
    let bear = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "sunscorched_desert");
    let slot = hand_index_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Sunscorched Desert");
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(bear)))
            .is_err(),
        "a creature is not a legal target"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "rejected target leaves trigger waiting"
    );
    assert_eq!(e.state.players[1].life, 20);

    // A target that leaves before resolution fizzles; no player is damaged.
    let mut e = engine(195_014_003);
    let p0 = pid(&e, 0);
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);
    inject_card_into_hand(&mut e, 0, "sunscorched_desert");
    let slot = hand_index_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Sunscorched Desert");
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(jace)))
        .expect("target the planeswalker");
    move_permanent_to_graveyard(&mut e, 1, jace);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&jace].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q195_smoldering_spires_enters_tapped_and_restricts_the_chosen_creature() {
    let mut e = engine(195_015_001);
    let p0 = pid(&e, 0);
    let attacker = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    let target = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    let other_blocker = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "smoldering_spires");
    let slot = hand_index_for_card(&e, 0, "smoldering_spires");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Smoldering Spires");
    let land = battlefield_object_for_card(&e, 0, "smoldering_spires");
    assert!(e.state.objects[&land].tapped, "enters tapped");
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(target)))
        .expect("target the blocking creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, target).contains(&"Can't block".to_string())
    );

    reach_blockers(&mut e, 0, attacker);
    let legal = e.initial_response_batch().legal_by_player[&1]
        .legal_block_pairs
        .clone();
    assert!(
        !legal.iter().any(|pair| pair.blocker_id == target),
        "the restricted creature is not offered as a blocker"
    );
    assert!(
        legal.iter().any(|pair| pair.blocker_id == other_blocker),
        "an unrestricted creature remains a legal blocker"
    );
    assert!(e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: target,
            }]),
        )
        .is_err());

    // The restriction expires at cleanup.
    let mut expiry = engine(195_015_002);
    let expiry_target = ready_creature(&mut expiry, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut expiry, 0, "smoldering_spires");
    let expiry_slot = hand_index_for_card(&expiry, 0, "smoldering_spires");
    expiry
        .apply_scenario_command(0, &play_land(expiry_slot))
        .expect("play Smoldering Spires");
    expiry
        .apply_scenario_command(0, &choose_trigger_targets(permanent_target(expiry_target)))
        .expect("target the creature");
    resolve_entire_stack_two_player(&mut expiry);
    assert!(
        zone_view_rules_annotation_labels(&mut expiry, 1, expiry_target)
            .contains(&"Can't block".to_string())
    );
    let expiry_p0 = pid(&expiry, 0);
    end_active_turn(&mut expiry, expiry_p0);
    assert!(
        !zone_view_rules_annotation_labels(&mut expiry, 1, expiry_target)
            .contains(&"Can't block".to_string())
    );
}

#[test]
fn q195_smoldering_spires_has_no_trigger_without_a_creature_and_fizzles_stale_target() {
    let mut e = engine(195_016_001);
    inject_card_into_hand(&mut e, 0, "smoldering_spires");
    let slot = hand_index_for_card(&e, 0, "smoldering_spires");
    e.apply_scenario_command(0, &play_land(slot))
        .expect("play Smoldering Spires");
    assert!(
        e.state.pending_triggers.is_empty(),
        "no legal creature target"
    );
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_016_002);
    let p0 = pid(&e, 0);
    let target = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "smoldering_spires");
    let slot = hand_index_for_card(&e, 0, "smoldering_spires");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Smoldering Spires");
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(target)))
        .expect("target the creature");
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q195_rogues_passage_restriction_expires_fizzles_after_block_and_rejects_bad_activation() {
    // The restriction expires at cleanup.
    let mut e = engine(195_017_001);
    let p0 = pid(&e, 0);
    let creature = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 0, "rogues_passage");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    e.apply_scenario_command(
        p0,
        &activate_ability_for(&e, land, 1, permanent_target(creature)),
    )
    .expect("activate unblockable");
    resolve_entire_stack_two_player(&mut e);
    assert!(zone_view_rules_annotation_labels(&mut e, 0, creature)
        .contains(&"Can't be blocked".to_string()));
    end_active_turn(&mut e, p0);
    assert!(!zone_view_rules_annotation_labels(&mut e, 0, creature)
        .contains(&"Can't be blocked".to_string()));

    // Activating after the creature has become blocked does not unblock it.
    let mut e = engine(195_017_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "rogues_passage");
    let attacker = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    let blocker = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    declare_attacker(&mut e, 0, attacker);
    e.apply_scenario_command(p0, &pass()).expect("active pass");
    e.apply_scenario_command(p1, &pass())
        .expect("defender pass");
    e.apply_scenario_command(
        p1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the block");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    e.apply_scenario_command(
        p0,
        &activate_ability_for(&e, land, 1, permanent_target(attacker)),
    )
    .expect("activate after blockers");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker],
        vec![blocker],
        "the already-declared block remains"
    );

    // A stale target fizzles with no restriction.
    let mut e = engine(195_017_003);
    let p0 = pid(&e, 0);
    let land = inject_permanent_on_battlefield(&mut e, 0, "rogues_passage");
    let target = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    e.apply_scenario_command(
        p0,
        &activate_ability_for(&e, land, 1, permanent_target(target)),
    )
    .expect("activate targeting the creature");
    move_permanent_to_graveyard(&mut e, 0, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    // Exact costs, tapped source, underfunded mana and foreign control reject atomically.
    let mut e = engine(195_017_004);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "rogues_passage");
    let target = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 3));
    assert!(
        e.apply_scenario_command(
            p0,
            &activate_ability_for(&e, land, 1, permanent_target(target)),
        )
        .is_err(),
        "three mana cannot pay {{4}}"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 3));
    assert!(!e.state.objects[&land].tapped);
    assert!(e.state.stack.is_empty());

    e.state.objects.get_mut(&land).unwrap().tapped = true;
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    let tapped_before = player_mana(&e, 0);
    assert!(
        e.apply_scenario_command(
            p0,
            &activate_ability_for(&e, land, 1, permanent_target(target)),
        )
        .is_err(),
        "a tapped source cannot pay {{T}}"
    );
    assert_eq!(player_mana(&e, 0), tapped_before);
    assert!(e.state.stack.is_empty());

    e.state.objects.get_mut(&land).unwrap().tapped = false;
    give_mana(&mut e, p1, mana_gift(0, 0, 0, 0, 0, 4));
    e.apply_scenario_command(p0, &pass())
        .expect("p0 passes priority");
    assert!(
        e.apply_scenario_command(
            p1,
            &activate_ability_for(&e, land, 1, permanent_target(target)),
        )
        .is_err(),
        "foreign player cannot activate"
    );
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 0, 0, 4));
    assert!(!e.state.objects[&land].tapped);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q195_land_cards_source_left_scope_and_mana_rejections() {
    // Rogue's Passage: source leaving after activation does not stop the restriction.
    let mut e = engine(195_018_001);
    let p0 = pid(&e, 0);
    let land = inject_permanent_on_battlefield(&mut e, 0, "rogues_passage");
    let target = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    e.apply_scenario_command(
        p0,
        &activate_ability_for(&e, land, 1, permanent_target(target)),
    )
    .expect("activate unblockable");
    move_permanent_to_graveyard(&mut e, 0, land);
    resolve_entire_stack_two_player(&mut e);
    assert!(zone_view_rules_annotation_labels(&mut e, 0, target)
        .contains(&"Can't be blocked".to_string()));
    assert!(!zone_view_rules_annotation_labels(&mut e, 1, bystander)
        .contains(&"Can't be blocked".to_string()));
    assert!(e.state.stack.is_empty());

    // Rogue's Passage: illegal creature target scope and its tapped/foreign mana paths.
    let mut e = engine(195_018_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "rogues_passage");
    let forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let target = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 4));
    for (label, targets) in [
        ("empty", vec![]),
        ("player", player_target(p1)),
        ("noncreature", permanent_target(forest)),
    ] {
        assert!(
            e.apply_scenario_command(p0, &activate_ability_for(&e, land, 1, targets))
                .is_err(),
            "Rogue's Passage rejects {label} target"
        );
        assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 4));
        assert!(!e.state.objects[&land].tapped);
        assert!(e.state.stack.is_empty());
    }
    assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);

    e.state.objects.get_mut(&land).unwrap().tapped = true;
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, land, 0, vec![]))
            .is_err(),
        "Rogue's Passage tapped mana ability rejects"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 4));
    assert!(e.state.stack.is_empty());
    e.state.objects.get_mut(&land).unwrap().tapped = false;
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(
        e.apply_scenario_command(p1, &activate_ability_for(&e, land, 0, vec![]))
            .is_err(),
        "Rogue's Passage foreign mana ability rejects"
    );
    assert!(!e.state.objects[&land].tapped);
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // Smoldering Spires: ETB restriction persists if the land leaves; own creature is legal;
    // illegal target rejected; tapped/foreign mana rejected.
    let mut e = engine(195_018_010);
    let p0 = pid(&e, 0);
    let target = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = ready_creature(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "smoldering_spires");
    let slot = hand_index_for_card(&e, 0, "smoldering_spires");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Smoldering Spires");
    let land = battlefield_object_for_card(&e, 0, "smoldering_spires");
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(target)))
        .expect("choose target");
    move_permanent_to_graveyard(&mut e, 0, land);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, target).contains(&"Can't block".to_string())
    );
    assert!(!zone_view_rules_annotation_labels(&mut e, 1, bystander)
        .contains(&"Can't block".to_string()));
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_018_011);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let own_creature = ready_creature(&mut e, 0, "grizzly_bears", 2, 2);
    let forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    inject_card_into_hand(&mut e, 0, "smoldering_spires");
    let slot = hand_index_for_card(&e, 0, "smoldering_spires");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Smoldering Spires");
    let land = battlefield_object_for_card(&e, 0, "smoldering_spires");
    assert_eq!(e.state.pending_triggers.len(), 1);
    for (label, targets) in [
        ("noncreature", permanent_target(forest)),
        ("player", player_target(p1)),
        ("empty", vec![]),
    ] {
        assert!(
            e.apply_scenario_command(p0, &choose_trigger_targets(targets))
                .is_err(),
            "Smoldering Spires rejects {label} target"
        );
        assert_eq!(e.state.pending_triggers.len(), 1);
        assert_eq!(e.state.stack.len(), 0);
    }
    assert!(
        e.state.objects[&land].tapped,
        "Smoldering Spires enters tapped"
    );
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(own_creature)))
        .expect("own creature is legal");
    resolve_entire_stack_two_player(&mut e);
    assert!(zone_view_rules_annotation_labels(&mut e, 0, own_creature)
        .contains(&"Can't block".to_string()));
    assert!(e.state.objects[&land].tapped);
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, land, 0, vec![]))
            .is_err(),
        "tapped Smoldering Spires mana ability rejects"
    );
    assert!(e.state.objects[&land].tapped);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_018_012);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "smoldering_spires");
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(
        e.apply_scenario_command(p1, &activate_ability_for(&e, land, 0, vec![]))
            .is_err(),
        "foreign Smoldering Spires mana ability rejects"
    );
    assert!(!e.state.objects[&land].tapped);
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // Sunscorched Desert: ETB damage and planeswalker loyalty loss persist if the land leaves.
    let mut e = engine(195_018_020);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    inject_card_into_hand(&mut e, 0, "sunscorched_desert");
    let slot = hand_index_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Sunscorched Desert");
    let land = battlefield_object_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &choose_trigger_targets(player_target(p1)))
        .expect("choose player");
    move_permanent_to_graveyard(&mut e, 0, land);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 19);
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_018_021);
    let p0 = pid(&e, 0);
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);
    inject_card_into_hand(&mut e, 0, "sunscorched_desert");
    let slot = hand_index_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &play_land(slot))
        .expect("play Sunscorched Desert");
    let land = battlefield_object_for_card(&e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &choose_trigger_targets(permanent_target(jace)))
        .expect("choose planeswalker");
    move_permanent_to_graveyard(&mut e, 0, land);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&jace].counters.get(&CounterKind::Loyalty),
        Some(&2)
    );
    assert!(e.state.stack.is_empty());

    // Sunscorched Desert: tapped and foreign mana ability rejections.
    let mut e = engine(195_018_022);
    let p0 = pid(&e, 0);
    let land = inject_permanent_on_battlefield(&mut e, 0, "sunscorched_desert");
    e.state.objects.get_mut(&land).unwrap().tapped = true;
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, land, 0, vec![]))
            .is_err(),
        "tapped Sunscorched Desert mana ability rejects"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
    let mut e = engine(195_018_023);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "sunscorched_desert");
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(
        e.apply_scenario_command(p1, &activate_ability_for(&e, land, 0, vec![]))
            .is_err(),
        "foreign Sunscorched Desert mana ability rejects"
    );
    assert!(!e.state.objects[&land].tapped);
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Family 02: mana/artifact utility compositions
// ============================================================================

#[test]
fn q195_canary_artifacts_simplest_murmuring_volume() {
    let mut e = engine(195_020_001);
    let p0 = pid(&e, 0);
    let volume = cast_to_battlefield(&mut e, 0, "murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3));
    let characteristics = e.characteristics(volume).expect("characteristics");
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Artifact", "Book"]
    );
    assert!(characteristics.colors.is_empty());
    e.apply_scenario_command(p0, &activate_ability_for(&e, volume, 0, vec![]))
        .expect("tap for one mana");
    assert_eq!(player_mana(&e, 0), (1, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&volume].tapped);

    let mut e = engine(195_020_002);
    let p0 = pid(&e, 0);
    let volume = cast_to_battlefield(&mut e, 0, "murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3));
    let fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let p1_hand_before = e.state.players[1].hand.len();
    let p1_library_before = e.state.players[1].library.len();
    let command = with_costs(
        &e,
        volume,
        1,
        vec![],
        vec![hand_cost_selection(2, hand_slot(&e, 0, fodder))],
    );
    e.apply_scenario_command(p0, &command)
        .expect("pay {2}, tap and discard to draw");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert!(e.state.objects[&volume].tapped);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before,
        "opponent hand unaffected"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        p1_library_before,
        "opponent library unaffected"
    );
}

#[test]
fn q195_canary_artifacts_hardest_commanders_sphere() {
    let mut e = commander_engine(195_021_001, &["atraxa,_praetors_voice"]);
    let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
    activate_mana(&mut e, 0, sphere, 0, 2).expect("choose black from WUBG identity");
    assert_eq!(player_mana(&e, 0), (0, 0, 1, 0, 0, 0));
    assert!(e.state.objects[&sphere].tapped);
    assert!(
        e.state.stack.is_empty(),
        "mana ability resolves immediately"
    );

    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    let hand_before = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &activate_ability_for(&e, sphere, 1, vec![]))
        .expect("sacrifice the artifact to draw");
    assert_eq!(e.state.objects[&sphere].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
}

#[test]
fn q195_artifact_cards_cast_with_exact_characteristics_and_identity() {
    struct Case {
        id: &'static str,
        cost: ManaGift,
        types: &'static [&'static str],
        colors: &'static [Color],
        body: Option<(u32, u32)>,
        keywords: &'static [Keyword],
    }
    let cases = [
        Case {
            id: "commanders_sphere",
            cost: mana_gift(0, 0, 0, 0, 0, 3),
            types: &["Artifact"],
            colors: &[],
            body: None,
            keywords: &[],
        },
        Case {
            id: "murmuring_volume",
            cost: mana_gift(0, 0, 0, 0, 0, 3),
            types: &["Artifact", "Book"],
            colors: &[],
            body: None,
            keywords: &[],
        },
        Case {
            id: "snapping_voidcraw",
            cost: mana_gift(0, 1, 0, 0, 1, 1),
            types: &["Creature", "Eldrazi", "Turtle"],
            colors: &[],
            body: Some((1, 3)),
            keywords: &[],
        },
        Case {
            id: "savvy_profiteer",
            cost: mana_gift(0, 0, 0, 1, 0, 1),
            types: &["Creature", "Ferengi", "Rogue"],
            colors: &[Color::Red],
            body: Some((2, 1)),
            keywords: &[],
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(195_022_000 + index as u64);
        let oid = cast_to_battlefield(&mut e, 0, case.id, case.cost);
        let characteristics = e.characteristics(oid).expect("characteristics");
        assert_eq!(
            characteristics
                .types
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            case.types,
            "{}: printed types",
            case.id
        );
        assert_eq!(characteristics.colors, case.colors, "{}", case.id);
        assert_eq!(characteristics.keywords, case.keywords, "{}", case.id);
        if let Some((power, toughness)) = case.body {
            assert_eq!(
                (e.effective_power(oid), e.effective_toughness(oid)),
                (Some(power), Some(toughness)),
                "{}: printed body",
                case.id
            );
        } else {
            assert_eq!(
                (e.effective_power(oid), e.effective_toughness(oid)),
                (None, None),
                "{}: noncreature",
                case.id
            );
        }
    }
}

#[test]
fn q195_murmuring_volume_offers_each_color_and_rejects_invalid_costs() {
    let colors = [
        (1, 0, 0, 0, 0, 0),
        (0, 1, 0, 0, 0, 0),
        (0, 0, 1, 0, 0, 0),
        (0, 0, 0, 1, 0, 0),
        (0, 0, 0, 0, 1, 0),
    ];
    for (index, expected) in colors.into_iter().enumerate() {
        let mut e = engine(195_023_000 + index as u64);
        let volume =
            cast_to_battlefield(&mut e, 0, "murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3));
        activate_mana(&mut e, 0, volume, 0, index as u32)
            .unwrap_or_else(|error| panic!("option {index}: {error:?}"));
        assert_eq!(player_mana(&e, 0), expected, "option {index}");
        assert!(e.state.objects[&volume].tapped);
        assert!(e.state.stack.is_empty());
    }

    // An extra printed option is rejected atomically.
    let mut e = engine(195_023_010);
    let volume = cast_to_battlefield(&mut e, 0, "murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3));
    assert!(activate_mana(&mut e, 0, volume, 0, 5).is_err());
    assert!(!e.state.objects[&volume].tapped);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // The discard-and-draw ability requires a card in hand and exact {2} plus tap.
    let mut e = engine(195_023_020);
    let p0 = pid(&e, 0);
    let volume = cast_to_battlefield(&mut e, 0, "murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, volume, 1, vec![]))
            .is_err(),
        "no discard card and no mana"
    );
    assert!(!e.state.objects[&volume].tapped);
    assert!(e.state.stack.is_empty());

    // Empty hand cannot pay the discard cost even with exact mana.
    let mut e = engine(195_023_021);
    let p0 = pid(&e, 0);
    let volume = cast_to_battlefield(&mut e, 0, "murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3));
    e.state.players[0].hand.clear();
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    assert!(
        e.apply_scenario_command(
            p0,
            &with_costs(&e, volume, 1, vec![], vec![hand_cost_selection(2, 0)]),
        )
        .is_err(),
        "empty hand"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(!e.state.objects[&volume].tapped);
    assert!(e.state.stack.is_empty());

    // Underfunded mana preserves hand and source.
    let mut e = engine(195_023_022);
    let p0 = pid(&e, 0);
    let volume = cast_to_battlefield(&mut e, 0, "murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3));
    let fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    let command = with_costs(
        &e,
        volume,
        1,
        vec![],
        vec![hand_cost_selection(2, hand_slot(&e, 0, fodder))],
    );
    assert!(e.apply_scenario_command(p0, &command).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));
    assert_eq!(e.state.objects[&fodder].zone, Zone::Hand);
    assert!(!e.state.objects[&volume].tapped);
    assert!(e.state.stack.is_empty());

    // Tapped source and foreign control reject atomically.
    let mut e = engine(195_023_023);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let volume = inject_permanent_on_battlefield(&mut e, 0, "murmuring_volume");
    let fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&volume).unwrap().tapped = true;
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    let command = with_costs(
        &e,
        volume,
        1,
        vec![],
        vec![hand_cost_selection(2, hand_slot(&e, 0, fodder))],
    );
    assert!(e.apply_scenario_command(p0, &command).is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 2));
    assert_eq!(e.state.objects[&fodder].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());

    e.state.objects.get_mut(&volume).unwrap().tapped = false;
    let p1_fodder = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, p1, mana_gift(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, volume, 0, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(
            p1,
            &with_costs(
                &e,
                volume,
                1,
                vec![],
                vec![hand_cost_selection(2, hand_slot(&e, 1, p1_fodder))],
            ),
        )
        .is_err());
    assert!(!e.state.objects[&volume].tapped);
    assert_eq!(e.state.objects[&fodder].zone, Zone::Hand);
    assert_eq!(e.state.objects[&p1_fodder].zone, Zone::Hand);
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());

    // The draw still resolves if the Volume leaves before resolution.
    let mut e = engine(195_023_030);
    let p0 = pid(&e, 0);
    let volume = inject_permanent_on_battlefield(&mut e, 0, "murmuring_volume");
    let fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    let command = with_costs(
        &e,
        volume,
        1,
        vec![],
        vec![hand_cost_selection(2, hand_slot(&e, 0, fodder))],
    );
    e.apply_scenario_command(p0, &command)
        .expect("activate discard draw");
    move_permanent_to_graveyard(&mut e, 0, volume);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.objects[&volume].zone, Zone::Graveyard);
}

#[test]
fn q195_commanders_sphere_commander_identity_rulings_and_activation_paths() {
    // Atraxa has WUBG identity: options are W, U, B, G in that order; option 4 is illegal.
    let expected_atraxa = [
        (0u32, (1, 0, 0, 0, 0, 0)),
        (1, (0, 1, 0, 0, 0, 0)),
        (2, (0, 0, 1, 0, 0, 0)),
        (3, (0, 0, 0, 0, 1, 0)),
    ];
    for (index, (option, expected)) in expected_atraxa.into_iter().enumerate() {
        let mut e = commander_engine(195_024_000 + index as u64, &["atraxa,_praetors_voice"]);
        let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
        activate_mana(&mut e, 0, sphere, 0, option).expect("activate legal identity option");
        assert_eq!(player_mana(&e, 0), expected, "Atraxa option {option}");
        assert!(e.state.objects[&sphere].tapped);
        assert!(e.state.stack.is_empty());
    }
    let mut e = commander_engine(195_024_010, &["atraxa,_praetors_voice"]);
    let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
    assert!(
        activate_mana(&mut e, 0, sphere, 0, 4).is_err(),
        "WUBG has four options"
    );
    assert!(!e.state.objects[&sphere].tapped);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // Two commanders union their color identities: WUBRG offers all five choices.
    let expected_pair = [
        (0u32, (1, 0, 0, 0, 0, 0)),
        (1, (0, 1, 0, 0, 0, 0)),
        (2, (0, 0, 1, 0, 0, 0)),
        (3, (0, 0, 0, 1, 0, 0)),
        (4, (0, 0, 0, 0, 1, 0)),
    ];
    for (index, (option, expected)) in expected_pair.into_iter().enumerate() {
        let mut e = commander_engine(
            195_024_020 + index as u64,
            &["atraxa,_praetors_voice", "daretti,_scrap_savant"],
        );
        let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
        activate_mana(&mut e, 0, sphere, 0, option).expect("activate combined-color option");
        assert_eq!(
            player_mana(&e, 0),
            expected,
            "two-commander option {option}"
        );
        assert!(e.state.objects[&sphere].tapped);
        assert!(e.state.stack.is_empty());
    }
    let mut e = commander_engine(
        195_024_029,
        &["atraxa,_praetors_voice", "daretti,_scrap_savant"],
    );
    let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
    assert!(
        activate_mana(&mut e, 0, sphere, 0, 5).is_err(),
        "two commanders still offer only five colors"
    );
    assert!(!e.state.objects[&sphere].tapped);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // No commander and a colorless commander produce no mana and do not produce {C}.
    for (index, commanders) in [vec![], vec!["eldrazi_devastator"]].into_iter().enumerate() {
        let mut e = commander_engine(195_024_030 + index as u64, &commanders);
        assert!(e.state.players[0].color_identity.is_empty());
        let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
        assert!(activate_mana(&mut e, 0, sphere, 0, 0).is_ok());
        assert!(e.state.objects[&sphere].tapped);
        assert_eq!(
            player_mana(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "produces no mana at all"
        );
        assert!(e.state.stack.is_empty());
    }

    // Tapped source, underfunded cast, foreign control and the draw ability.
    let mut e = commander_engine(195_024_040, &["atraxa,_praetors_voice"]);
    let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
    activate_mana(&mut e, 0, sphere, 0, 0).expect("tap for white");
    assert!(
        activate_mana(&mut e, 0, sphere, 0, 0).is_err(),
        "already tapped"
    );
    assert_eq!(
        player_mana(&e, 0),
        (1, 0, 0, 0, 0, 0),
        "rejected activation adds nothing"
    );
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    let hand_before = e.state.players[0].hand.len();
    let p1_hand_before = e.state.players[1].hand.len();
    e.apply_scenario_command(0, &activate_ability_for(&e, sphere, 1, vec![]))
        .expect("sacrifice the tapped artifact to draw");
    assert_eq!(e.state.objects[&sphere].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before,
        "opponent does not draw"
    );

    let mut e = engine(195_024_050);
    let sphere = inject_card_into_hand(&mut e, 0, "commanders_sphere");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "commanders_sphere");
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 2));
    assert_eq!(e.state.objects[&sphere].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_024_051);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let sphere = inject_permanent_on_battlefield(&mut e, 0, "commanders_sphere");
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, sphere, 0, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, sphere, 1, vec![]))
        .is_err());
    assert_eq!(e.state.objects[&sphere].zone, Zone::Battlefield);
    assert!(!e.state.objects[&sphere].tapped);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q195_snapping_voidcraw_is_colorless_in_all_zones_and_requires_colorless_mana() {
    let mut e = engine(195_025_001);
    let p0 = pid(&e, 0);
    let in_hand = inject_card_into_hand(&mut e, 0, "snapping_voidcraw");
    assert!(
        e.characteristics(in_hand)
            .expect("hand characteristics")
            .colors
            .is_empty(),
        "Devoid is colorless in hand"
    );
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "snapping_voidcraw");
    e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
        .expect("cast Snapping Voidcraw");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&in_hand].zone, Zone::Stack);
    assert!(
        e.characteristics(in_hand)
            .expect("stack characteristics")
            .colors
            .is_empty(),
        "Devoid is colorless on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    let craw = in_hand;
    assert_eq!(e.state.objects[&craw].zone, Zone::Battlefield);
    let characteristics = e
        .characteristics(craw)
        .expect("battlefield characteristics");
    assert!(
        characteristics.colors.is_empty(),
        "Devoid is colorless on the battlefield"
    );
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Eldrazi", "Turtle"]
    );
    assert_eq!(
        (e.effective_power(craw), e.effective_toughness(craw)),
        (Some(1), Some(3))
    );
    move_permanent_to_graveyard(&mut e, 0, craw);
    assert!(
        e.characteristics(craw)
            .expect("graveyard characteristics")
            .colors
            .is_empty(),
        "Devoid is colorless in the graveyard"
    );

    // Summoning sickness blocks the {T} abilities on the casting turn.
    let mut e = engine(195_025_002);
    let p0 = pid(&e, 0);
    let craw = cast_to_battlefield(&mut e, 0, "snapping_voidcraw", mana_gift(0, 1, 0, 0, 1, 1));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 0, vec![]))
            .is_err(),
        "summoning sick cannot tap for mana"
    );
    assert!(!e.state.objects[&craw].tapped);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    advance_to_next_own_turn(&mut e);
    e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 0, vec![]))
        .expect("tap for {C}{C}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(e.state.objects[&craw].tapped);
    assert!(e.state.stack.is_empty());
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 0, vec![]))
            .is_err(),
        "already tapped"
    );

    // {3}{C}, {T}: Draw a card; colored mana cannot pay the {C} symbol.
    let mut e = engine(195_025_003);
    let p0 = pid(&e, 0);
    let craw = cast_to_battlefield(&mut e, 0, "snapping_voidcraw", mana_gift(0, 1, 0, 0, 1, 1));
    advance_to_next_own_turn(&mut e);
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 3, 0, 1));
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let p1_hand_before = e.state.players[1].hand.len();
    e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 1, vec![]))
        .expect("activate {3}{C}, {T}: draw");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}}{{C}} cost"
    );
    assert!(e.state.objects[&craw].tapped);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before,
        "opponent does not draw"
    );

    // Four colored mana cannot pay {3}{C}; underfunded and tapped sources reject atomically.
    let mut e = engine(195_025_004);
    let p0 = pid(&e, 0);
    let craw = inject_creature_with_stats(&mut e, 0, "snapping_voidcraw", 1, 3);
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 4, 0, 0));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 1, vec![]))
            .is_err(),
        "four red mana cannot pay {{C}}"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 4, 0, 0));
    assert!(!e.state.objects[&craw].tapped);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&top].zone, Zone::Library);

    let mut e = engine(195_025_005);
    let p0 = pid(&e, 0);
    let craw = inject_creature_with_stats(&mut e, 0, "snapping_voidcraw", 1, 3);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 2, 0, 1));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 1, vec![]))
            .is_err(),
        "underfunded generic component"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 2, 0, 1));
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_025_006);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let craw = inject_creature_with_stats(&mut e, 0, "snapping_voidcraw", 1, 3);
    e.state.objects.get_mut(&craw).unwrap().tapped = true;
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 3, 0, 1));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 1, vec![]))
            .is_err(),
        "tapped source"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 3, 0, 1));
    assert!(e.state.stack.is_empty());

    e.state.objects.get_mut(&craw).unwrap().tapped = false;
    give_mana(&mut e, p1, mana_gift(0, 0, 0, 3, 0, 1));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, craw, 0, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, craw, 1, vec![]))
        .is_err());
    assert_eq!(e.state.objects[&craw].zone, Zone::Battlefield);
    assert!(!e.state.objects[&craw].tapped);
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 3, 0, 1));
    assert!(e.state.stack.is_empty());

    // The draw still resolves if the source leaves the battlefield before resolution.
    let mut e = engine(195_025_007);
    let p0 = pid(&e, 0);
    let craw = inject_creature_with_stats(&mut e, 0, "snapping_voidcraw", 1, 3);
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 3, 0, 1));
    e.apply_scenario_command(p0, &activate_ability_for(&e, craw, 1, vec![]))
        .expect("activate the draw");
    move_permanent_to_graveyard(&mut e, 0, craw);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.objects[&craw].zone, Zone::Graveyard);
}

#[test]
fn q195_savvy_profiteer_respects_summoning_sickness_and_creates_one_treasure() {
    // Cast this turn: both {T} abilities are blocked by summoning sickness.
    let mut e = engine(195_026_001);
    let p0 = pid(&e, 0);
    let profiteer = cast_to_battlefield(&mut e, 0, "savvy_profiteer", mana_gift(0, 0, 0, 1, 0, 1));
    assert!(!e.state.objects[&profiteer].tapped);
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, profiteer, 0, vec![]))
            .is_err(),
        "summoning sick mana ability"
    );
    assert!(!e.state.objects[&profiteer].tapped);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 3));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, profiteer, 1, vec![]))
            .is_err(),
        "summoning sick treasure ability"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 3));
    assert!(battlefield_token_oids(&e, 0, "treasure").is_empty());
    assert!(e.state.stack.is_empty());

    // Next turn: {T} adds exactly {R}.
    advance_to_next_own_turn(&mut e);
    e.apply_scenario_command(p0, &activate_ability_for(&e, profiteer, 0, vec![]))
        .expect("tap for red");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(e.state.objects[&profiteer].tapped);
    assert!(e.state.stack.is_empty());

    // Next turn: {3}, {T} creates exactly one Treasure token for the controller.
    let mut e = engine(195_026_002);
    let p0 = pid(&e, 0);
    let profiteer = cast_to_battlefield(&mut e, 0, "savvy_profiteer", mana_gift(0, 0, 0, 1, 0, 1));
    advance_to_next_own_turn(&mut e);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(p0, &activate_ability_for(&e, profiteer, 1, vec![]))
        .expect("activate treasure creation");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&profiteer].tapped);
    assert_eq!(e.state.stack.len(), 1);
    assert!(battlefield_token_oids(&e, 0, "treasure").is_empty());
    resolve_entire_stack_two_player(&mut e);
    let treasures = battlefield_token_oids(&e, 0, "treasure");
    assert_eq!(treasures.len(), 1);
    let token = e
        .characteristics(treasures[0])
        .expect("treasure characteristics");
    assert!(token.is_artifact(), "Treasure is an artifact token");
    assert!(token.has_type("Treasure"));
    assert!(battlefield_token_oids(&e, 1, "treasure").is_empty());
    assert!(e.state.stack.is_empty());

    // Underfunded, tapped and foreign activations reject atomically.
    let mut e = engine(195_026_003);
    let p0 = pid(&e, 0);
    let profiteer = inject_creature_with_stats(&mut e, 0, "savvy_profiteer", 2, 1);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 2));
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, profiteer, 1, vec![]))
        .is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());
    assert!(battlefield_token_oids(&e, 0, "treasure").is_empty());

    let mut e = engine(195_026_004);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let profiteer = inject_creature_with_stats(&mut e, 0, "savvy_profiteer", 2, 1);
    e.state.objects.get_mut(&profiteer).unwrap().tapped = true;
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 3));
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, profiteer, 1, vec![]))
        .is_err());
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 3));
    assert!(battlefield_token_oids(&e, 0, "treasure").is_empty());

    e.state.objects.get_mut(&profiteer).unwrap().tapped = false;
    give_mana(&mut e, p1, mana_gift(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, profiteer, 0, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, profiteer, 1, vec![]))
        .is_err());
    assert!(!e.state.objects[&profiteer].tapped);
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 0, 0, 3));
    assert!(e.state.stack.is_empty());

    // If the source leaves before resolution, the Treasure is still created.
    let mut e = engine(195_026_005);
    let p0 = pid(&e, 0);
    let profiteer = inject_creature_with_stats(&mut e, 0, "savvy_profiteer", 2, 1);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(p0, &activate_ability_for(&e, profiteer, 1, vec![]))
        .expect("activate treasure creation");
    move_permanent_to_graveyard(&mut e, 0, profiteer);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(battlefield_token_oids(&e, 0, "treasure").len(), 1);
    assert_eq!(e.state.objects[&profiteer].zone, Zone::Graveyard);
}

// ============================================================================
// Family 03: sacrifice-activated utility permanents
// ============================================================================

#[test]
fn q195_canary_sacrifice_simplest_dedicated_martyr() {
    let mut e = engine(195_030_001);
    let p0 = pid(&e, 0);
    let martyr = cast_to_battlefield(&mut e, 0, "dedicated_martyr", mana_gift(1, 0, 0, 0, 0, 0));
    let characteristics = e.characteristics(martyr).expect("characteristics");
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Human", "Cleric"]
    );
    assert_eq!(characteristics.colors, vec![Color::White]);
    give_mana(&mut e, p0, mana_gift(1, 0, 0, 0, 0, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, martyr, 0, vec![]))
        .expect("sacrifice for 3 life");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&martyr].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20, "life is gained on resolution");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 23);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q195_canary_sacrifice_hardest_dawntreader_elk() {
    let mut e = engine(195_031_001);
    let p0 = pid(&e, 0);
    let elk = cast_to_battlefield(&mut e, 0, "dawntreader_elk", mana_gift(0, 0, 0, 0, 1, 1));
    assert_eq!(
        (e.effective_power(elk), e.effective_toughness(elk)),
        (Some(2), Some(2))
    );
    let forest = inject_library_card(&mut e, 0, "island");
    let taiga = inject_library_card(&mut e, 0, "taiga");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, elk, 0, vec![]))
        .expect("sacrifice Elk for a basic land");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&elk].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);

    e.apply_scenario_command(p0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("ability resolves");
    let choice = find_resolution_choice(&search).expect("basic-land search choice");
    assert_eq!(
        choice.choice_kind(),
        tricerules_proto::ruled::v1::ChoiceKind::LibrarySearch
    );
    assert_eq!((choice.min, choice.max), (0, 1));
    assert!(choice.candidate_object_ids.contains(&forest));
    assert!(
        !choice.candidate_object_ids.contains(&taiga),
        "Taiga is a land but not a basic land"
    );
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![forest]))
        .expect("choose the basic land");
    let island = &e.state.objects[&forest];
    assert_eq!(island.zone, Zone::Battlefield);
    assert!(island.tapped, "the found basic enters tapped");
    assert_eq!(island.owner, 0);
    assert!(!e.state.players[0].library.contains(&forest));
    assert!(e.state.players[0].library.contains(&taiga));
    assert!(shuffle_log_count(&completion) >= 1, "the library shuffles");
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q195_sacrifice_cards_cast_with_exact_characteristics_and_identity() {
    struct Case {
        id: &'static str,
        cost: ManaGift,
        types: &'static [&'static str],
        colors: &'static [Color],
        body: Option<(u32, u32)>,
        keywords: &'static [Keyword],
    }
    let cases = [
        Case {
            id: "cephalid_scout",
            cost: mana_gift(0, 1, 0, 0, 0, 1),
            types: &["Creature", "Octopus", "Wizard", "Scout"],
            colors: &[Color::Blue],
            body: Some((1, 1)),
            keywords: &[Keyword::Flying],
        },
        Case {
            id: "dawntreader_elk",
            cost: mana_gift(0, 0, 0, 0, 1, 1),
            types: &["Creature", "Elk"],
            colors: &[Color::Green],
            body: Some((2, 2)),
            keywords: &[],
        },
        Case {
            id: "dedicated_martyr",
            cost: mana_gift(1, 0, 0, 0, 0, 0),
            types: &["Creature", "Human", "Cleric"],
            colors: &[Color::White],
            body: Some((1, 1)),
            keywords: &[],
        },
        Case {
            id: "font_of_fortunes",
            cost: mana_gift(0, 1, 0, 0, 0, 1),
            types: &["Enchantment"],
            colors: &[Color::Blue],
            body: None,
            keywords: &[],
        },
        Case {
            id: "gibbering_barricade",
            cost: mana_gift(0, 0, 1, 0, 0, 2),
            types: &["Creature", "Nightmare", "Wall"],
            colors: &[Color::Black],
            body: Some((2, 4)),
            keywords: &[Keyword::Defender],
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(195_032_000 + index as u64);
        let oid = cast_to_battlefield(&mut e, 0, case.id, case.cost);
        let characteristics = e.characteristics(oid).expect("characteristics");
        assert_eq!(
            characteristics
                .types
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            case.types,
            "{}: printed types",
            case.id
        );
        assert_eq!(characteristics.colors, case.colors, "{}", case.id);
        assert_eq!(characteristics.keywords, case.keywords, "{}", case.id);
        if let Some((power, toughness)) = case.body {
            assert_eq!(
                (e.effective_power(oid), e.effective_toughness(oid)),
                (Some(power), Some(toughness)),
                "{}: printed body",
                case.id
            );
        } else {
            assert_eq!(
                (e.effective_power(oid), e.effective_toughness(oid)),
                (None, None),
                "{}: noncreature",
                case.id
            );
        }
    }
}

#[test]
fn q195_cephalid_scout_sacrifices_only_a_controlled_land_and_draws_one() {
    let mut e = engine(195_033_001);
    let p0 = pid(&e, 0);
    let scout = cast_to_battlefield(&mut e, 0, "cephalid_scout", mana_gift(0, 1, 0, 0, 0, 1));
    assert!(e.effective_has_keyword(scout, Keyword::Flying));
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let p1_hand_before = e.state.players[1].hand.len();
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 2));
    let command = with_costs(
        &e,
        scout,
        0,
        vec![],
        vec![permanent_cost_selection(1, land)],
    );
    e.apply_scenario_command(p0, &command)
        .expect("pay {2}{U} and sacrifice a land");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{U}} cost"
    );
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&scout].zone, Zone::Battlefield);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before,
        "opponent does not draw"
    );

    // Nonland, opponent-controlled land, underfunded, missing blue and foreign activations
    // reject atomically.
    let mut e = engine(195_033_002);
    let p0 = pid(&e, 0);
    let scout = inject_creature_with_stats(&mut e, 0, "cephalid_scout", 1, 1);
    let own_bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opponent_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 2));
    for (index, invalid) in [own_bear, opponent_land].into_iter().enumerate() {
        let command = with_costs(
            &e,
            scout,
            0,
            vec![],
            vec![permanent_cost_selection(1, invalid)],
        );
        assert!(
            e.apply_scenario_command(p0, &command).is_err(),
            "invalid sacrifice {index}"
        );
        assert_eq!(player_mana(&e, 0), (0, 1, 0, 0, 0, 2));
        assert_eq!(e.state.objects[&invalid].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&scout].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }

    let mut e = engine(195_033_003);
    let p0 = pid(&e, 0);
    let scout = inject_creature_with_stats(&mut e, 0, "cephalid_scout", 1, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 1));
    let command = with_costs(
        &e,
        scout,
        0,
        vec![],
        vec![permanent_cost_selection(1, land)],
    );
    assert!(
        e.apply_scenario_command(p0, &command).is_err(),
        "underfunded"
    );
    assert_eq!(player_mana(&e, 0), (0, 1, 0, 0, 0, 1));
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_033_006);
    let p0 = pid(&e, 0);
    let scout = inject_creature_with_stats(&mut e, 0, "cephalid_scout", 1, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 3));
    let command = with_costs(
        &e,
        scout,
        0,
        vec![],
        vec![permanent_cost_selection(1, land)],
    );
    assert!(
        e.apply_scenario_command(p0, &command).is_err(),
        "three colorless cannot pay the blue pip"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 3));
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_033_004);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let scout = inject_creature_with_stats(&mut e, 0, "cephalid_scout", 1, 1);
    let p1_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    give_mana(&mut e, p1, mana_gift(0, 1, 0, 0, 0, 2));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    let command = with_costs(
        &e,
        scout,
        0,
        vec![],
        vec![permanent_cost_selection(1, p1_land)],
    );
    assert!(
        e.apply_scenario_command(p1, &command).is_err(),
        "foreign activation"
    );
    assert_eq!(player_mana(&e, 1), (0, 1, 0, 0, 0, 2));
    assert_eq!(e.state.objects[&p1_land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&scout].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    // The draw still resolves if the Scout leaves before resolution.
    let mut e = engine(195_033_005);
    let p0 = pid(&e, 0);
    let scout = inject_creature_with_stats(&mut e, 0, "cephalid_scout", 1, 1);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 2));
    let command = with_costs(
        &e,
        scout,
        0,
        vec![],
        vec![permanent_cost_selection(1, land)],
    );
    e.apply_scenario_command(p0, &command).expect("activate");
    move_permanent_to_graveyard(&mut e, 0, scout);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
}

#[test]
fn q195_dawntreader_elk_requires_exact_cost_and_can_fail_to_find_and_still_shuffle() {
    // Failing to find finds nothing and still shuffles once.
    let mut e = engine(195_034_001);
    let p0 = pid(&e, 0);
    let elk = cast_to_battlefield(&mut e, 0, "dawntreader_elk", mana_gift(0, 0, 0, 0, 1, 1));
    let available = inject_library_card(&mut e, 0, "forest");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, elk, 0, vec![]))
        .expect("activate search");
    e.apply_scenario_command(p0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("resolve search");
    let choice = find_resolution_choice(&search).expect("search choice");
    assert!(choice.candidate_object_ids.contains(&available));
    assert_eq!((choice.min, choice.max), (0, 1));
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("choose to find nothing");
    assert!(
        shuffle_log_count(&completion) >= 1,
        "failed search still shuffles"
    );
    assert_eq!(e.state.objects[&available].zone, Zone::Library);
    assert!(e.state.players[0]
        .battlefield
        .iter()
        .all(|oid| *oid != available));
    assert_eq!(e.state.objects[&elk].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none());

    // Zero-mana underfunded, wrong-color and foreign activations reject atomically.
    let mut e = engine(195_034_004);
    let p0 = pid(&e, 0);
    let elk = inject_creature_with_stats(&mut e, 0, "dawntreader_elk", 2, 2);
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, elk, 0, vec![]))
            .is_err(),
        "no mana cannot pay {{G}}"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&elk].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_034_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let elk = inject_creature_with_stats(&mut e, 0, "dawntreader_elk", 2, 2);
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, elk, 0, vec![]))
            .is_err(),
        "one colorless cannot pay {{G}}"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));
    assert_eq!(e.state.objects[&elk].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    give_mana(&mut e, p1, mana_gift(0, 0, 0, 0, 1, 0));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, elk, 0, vec![]))
        .is_err());
    assert_eq!(player_mana(&e, 1), (0, 0, 0, 0, 1, 0));
    assert_eq!(e.state.objects[&elk].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    // A sacrificed source cannot activate from the graveyard.
    let mut e = engine(195_034_003);
    let p0 = pid(&e, 0);
    let elk = cast_to_battlefield(&mut e, 0, "dawntreader_elk", mana_gift(0, 0, 0, 0, 1, 1));
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, elk, 0, vec![]))
        .expect("activate");
    assert_eq!(e.state.objects[&elk].zone, Zone::Graveyard);
    e.apply_scenario_command(p0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("ability resolves");
    let choice = find_resolution_choice(&search).expect("search choice");
    e.apply_scenario_command(
        0,
        &submit_resolution_choice(vec![choice.candidate_object_ids[0]]),
    )
    .expect("choose a basic land");
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 1, 0));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, elk, 0, vec![]))
            .is_err(),
        "source is in the graveyard"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 1, 0));
    assert_eq!(e.state.objects[&elk].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q195_dedicated_martyr_and_font_of_fortunes_exact_costs_and_effects() {
    // Dedicated Martyr: {W} + sacrifice self => exactly 3 life to controller.
    let mut e = engine(195_035_001);
    let p0 = pid(&e, 0);
    let martyr = cast_to_battlefield(&mut e, 0, "dedicated_martyr", mana_gift(1, 0, 0, 0, 0, 0));
    give_mana(&mut e, p0, mana_gift(0, 0, 0, 0, 0, 1));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, martyr, 0, vec![]))
            .is_err(),
        "colorless cannot pay {{W}}"
    );
    assert_eq!(e.state.objects[&martyr].zone, Zone::Battlefield);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));

    give_mana(&mut e, p0, mana_gift(1, 0, 0, 0, 0, 0));
    e.apply_scenario_command(p0, &activate_ability_for(&e, martyr, 0, vec![]))
        .expect("pay {W} and sacrifice");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 1),
        "only the printed white mana spent"
    );
    assert_eq!(e.state.objects[&martyr].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 23);
    assert_eq!(e.state.players[1].life, 20);

    // No-mana underfunded and foreign rejections preserve the creature.
    let mut e = engine(195_035_006);
    let p0 = pid(&e, 0);
    let martyr = inject_creature_with_stats(&mut e, 0, "dedicated_martyr", 1, 1);
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, martyr, 0, vec![]))
            .is_err(),
        "zero mana cannot pay {{W}}"
    );
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&martyr].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_035_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let martyr = inject_creature_with_stats(&mut e, 0, "dedicated_martyr", 1, 1);
    give_mana(&mut e, p1, mana_gift(1, 0, 0, 0, 0, 0));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, martyr, 0, vec![]))
        .is_err());
    assert_eq!(player_mana(&e, 1), (1, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&martyr].zone, Zone::Battlefield);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());

    // Font of Fortunes: {1}{U} + sacrifice self => exactly two cards to controller.
    let mut e = engine(195_035_003);
    let p0 = pid(&e, 0);
    let font = cast_to_battlefield(&mut e, 0, "font_of_fortunes", mana_gift(0, 1, 0, 0, 0, 1));
    let top = stack_library_top(&mut e, 0, &["storm_crow", "hill_giant"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let p1_hand_before = e.state.players[1].hand.len();
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 1));
    e.apply_scenario_command(p0, &activate_ability_for(&e, font, 0, vec![]))
        .expect("pay {1}{U} and sacrifice Font");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&font].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 2);
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before,
        "opponent unaffected"
    );

    // Font underfunded and foreign rejections.
    let mut e = engine(195_035_004);
    let p0 = pid(&e, 0);
    let font = inject_permanent_on_battlefield(&mut e, 0, "font_of_fortunes");
    give_mana(&mut e, p0, mana_gift(0, 1, 0, 0, 0, 0));
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, font, 0, vec![]))
        .is_err());
    assert_eq!(e.state.objects[&font].zone, Zone::Battlefield);
    assert_eq!(player_mana(&e, 0), (0, 1, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    let mut e = engine(195_035_005);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let font = inject_permanent_on_battlefield(&mut e, 0, "font_of_fortunes");
    give_mana(&mut e, p1, mana_gift(0, 1, 0, 0, 0, 1));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, font, 0, vec![]))
        .is_err());
    assert_eq!(player_mana(&e, 1), (0, 1, 0, 0, 0, 1));
    assert_eq!(e.state.objects[&font].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q195_gibbering_barricade_sacrifices_any_controlled_creature_including_itself() {
    // Another creature: gain 1 life and draw 1 on resolution.
    let mut e = engine(195_036_001);
    let p0 = pid(&e, 0);
    let barricade = cast_to_battlefield(
        &mut e,
        0,
        "gibbering_barricade",
        mana_gift(0, 0, 1, 0, 0, 2),
    );
    assert!(e.effective_has_keyword(barricade, Keyword::Defender));
    let victim = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    let hand_before = e.state.players[0].hand.len();
    let p1_hand_before = e.state.players[1].hand.len();
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 2));
    let command = with_costs(
        &e,
        barricade,
        0,
        vec![],
        vec![permanent_cost_selection(1, victim)],
    );
    e.apply_scenario_command(p0, &command)
        .expect("sacrifice another creature");
    assert_eq!(
        player_mana(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{B}} cost"
    );
    assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&barricade].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].life, 20, "life is gained on resolution");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 21);
    assert_eq!(e.state.players[1].life, 20, "opponent does not gain life");
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[1].hand.len(), p1_hand_before);

    // Pinned 2022-09-09 ruling: Barricade may sacrifice itself to its own ability.
    let mut e = engine(195_036_002);
    let p0 = pid(&e, 0);
    let barricade = cast_to_battlefield(
        &mut e,
        0,
        "gibbering_barricade",
        mana_gift(0, 0, 1, 0, 0, 2),
    );
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 2));
    let command = with_costs(
        &e,
        barricade,
        0,
        vec![],
        vec![permanent_cost_selection(1, barricade)],
    );
    e.apply_scenario_command(p0, &command)
        .expect("sacrifice the Barricade itself");
    assert_eq!(e.state.objects[&barricade].zone, Zone::Graveyard);
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 21);
    assert_eq!(e.state.players[1].life, 20, "opponent does not gain life");
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);

    // Noncreature, opponent-controlled creature, underfunded and foreign activations reject.
    let mut e = engine(195_036_003);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let barricade = inject_creature_with_stats(&mut e, 0, "gibbering_barricade", 2, 4);
    let own_land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let opponent_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 2));
    for invalid in [own_land, opponent_bear] {
        let command = with_costs(
            &e,
            barricade,
            0,
            vec![],
            vec![permanent_cost_selection(1, invalid)],
        );
        assert!(e.apply_scenario_command(p0, &command).is_err());
        assert_eq!(player_mana(&e, 0), (0, 0, 1, 0, 0, 2));
        assert_eq!(e.state.objects[&invalid].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&barricade].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }

    let p1_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let mut under = engine(195_036_004);
    let barricade = inject_creature_with_stats(&mut under, 0, "gibbering_barricade", 2, 4);
    let victim = inject_creature_on_battlefield(&mut under, 0, "grizzly_bears");
    give_mana(&mut under, 0, mana_gift(0, 0, 1, 0, 0, 1));
    let command = with_costs(
        &under,
        barricade,
        0,
        vec![],
        vec![permanent_cost_selection(1, victim)],
    );
    assert!(under.apply_scenario_command(0, &command).is_err());
    assert_eq!(player_mana(&under, 0), (0, 0, 1, 0, 0, 1));
    assert_eq!(under.state.objects[&victim].zone, Zone::Battlefield);
    assert!(under.state.stack.is_empty());

    give_mana(&mut e, p1, mana_gift(0, 0, 1, 0, 0, 2));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    let command = with_costs(
        &e,
        barricade,
        0,
        vec![],
        vec![permanent_cost_selection(1, p1_bear)],
    );
    assert!(
        e.apply_scenario_command(p1, &command).is_err(),
        "foreign activation"
    );
    assert_eq!(player_mana(&e, 1), (0, 0, 1, 0, 0, 2));
    assert_eq!(e.state.objects[&p1_bear].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&barricade].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    // The effect still resolves if the source leaves after activation.
    let mut e = engine(195_036_005);
    let p0 = pid(&e, 0);
    let barricade = inject_creature_with_stats(&mut e, 0, "gibbering_barricade", 2, 4);
    let victim = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let top = stack_library_top(&mut e, 0, &["storm_crow"])[0];
    give_mana(&mut e, p0, mana_gift(0, 0, 1, 0, 0, 2));
    let command = with_costs(
        &e,
        barricade,
        0,
        vec![],
        vec![permanent_cost_selection(1, victim)],
    );
    e.apply_scenario_command(p0, &command).expect("activate");
    move_permanent_to_graveyard(&mut e, 0, barricade);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 21);
    assert_eq!(e.state.players[1].life, 20, "opponent does not gain life");
    assert_eq!(e.state.objects[&top].zone, Zone::Hand);
}

#[test]
fn q195_all_cards_reject_underfunded_casts_atomically() {
    let casts: [(&str, ManaGift); 9] = [
        ("commanders_sphere", mana_gift(0, 0, 0, 0, 0, 3)),
        ("murmuring_volume", mana_gift(0, 0, 0, 0, 0, 3)),
        ("snapping_voidcraw", mana_gift(0, 1, 0, 0, 1, 1)),
        ("savvy_profiteer", mana_gift(0, 0, 0, 1, 0, 1)),
        ("cephalid_scout", mana_gift(0, 1, 0, 0, 0, 1)),
        ("dawntreader_elk", mana_gift(0, 0, 0, 0, 1, 1)),
        ("dedicated_martyr", mana_gift(1, 0, 0, 0, 0, 0)),
        ("font_of_fortunes", mana_gift(0, 1, 0, 0, 0, 1)),
        ("gibbering_barricade", mana_gift(0, 0, 1, 0, 0, 2)),
    ];
    for (index, (card, cost)) in casts.into_iter().enumerate() {
        let mut e = engine(195_037_000 + index as u64);
        let p0 = pid(&e, 0);
        let oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, p0, underfunded(cost));
        let before = player_mana(&e, 0);
        let hand_before = e.state.players[0].hand.len();
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
                .is_err(),
            "{card}: underfunded cast rejected atomically"
        );
        assert_eq!(player_mana(&e, 0), before, "{card}: mana preserved");
        assert_eq!(
            e.state.objects[&oid].zone,
            Zone::Hand,
            "{card}: stays in hand"
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before);
        assert!(e.state.stack.is_empty());
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    }
}
