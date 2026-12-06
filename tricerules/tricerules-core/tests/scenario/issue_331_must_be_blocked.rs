//! Issue #331 — "This creature must be blocked if able" on Fear of Being Hunted and Vinebred
//! Brawler, and the shared combat-requirement read path it introduced.
//!
//! Oracle checked 2026-12-06 against the pinned Scryfall bulk; neither card has a published
//! ruling, so the identical Gaea's Protector rulings (2018-04-27) govern: one blocker obeys the
//! requirement, the defending player chooses it, other creatures are free, and no blocker is
//! required when none can block. CR 509.1c: the number of requirements obeyed must be the
//! maximum possible without disobeying a restriction. CR 613.1f: losing all abilities removes a
//! printed requirement like any other static ability.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CombatRestriction;
use tricerules_cards::{ContinuousEffectKind, Keyword};
use tricerules_core::TurnStep;
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, TargetRef, TargetRefKind};

/// Every seat's deck holds the cards these scenarios move onto the battlefield.
fn engine(seed: u64, players: &[i32]) -> GameEngine {
    const CARDS: &[&str] = &[
        "fear_of_being_hunted",
        "vinebred_brawler",
        "crazed_goblin",
        "grizzly_bears",
        "grizzly_bears",
        "elvish_ranger",
    ];
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(players.iter().map(|_| deck_with("forest", CARDS)).collect()),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn to_declare_attackers(engine: &mut GameEngine) {
    let active = engine.state.active_player_id();
    engine
        .apply_scenario_command(active, &primitive_yield())
        .expect("main phase to beginning of combat");
    pass_priority_round(engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
}

/// Pass priority until a defending player must declare blockers.
fn to_declare_blockers(engine: &mut GameEngine) {
    pass_priority_round(engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareBlockers);
}

fn block(pairs: &[(u32, u32)]) -> RuledCommand {
    declare_blockers(
        pairs
            .iter()
            .map(|&(blocker_id, attacker_id)| BlockPair {
                blocker_id,
                attacker_id,
            })
            .collect(),
    )
}

fn rejected_unchanged(engine: &mut GameEngine, actor: i32, command: &RuledCommand) {
    let before = engine.diagnostic_snapshot().unwrap();
    assert!(engine.apply_scenario_command(actor, command).is_err());
    assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
}

fn lose_all_abilities(engine: &mut GameEngine, oid: u32) {
    engine
        .state
        .continuous_effects
        .push(tricerules_core::ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: tricerules_core::AffectedScope::Single(oid),
            kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
            condition: None,
            duration: tricerules_cards::EffectDuration::UntilEndOfTurn,
            timestamp: engine.state.command_index,
        });
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

#[test]
fn issue_331_actual_cards_print_the_requirement_and_their_bodies() {
    let mut engine = engine(331_001, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let brawler = move_ready_to_battlefield(&mut engine, 0, "vinebred_brawler");
    for (oid, power, toughness) in [(fear, 4, 2), (brawler, 4, 2)] {
        assert_eq!(engine.effective_power(oid), Some(power));
        assert_eq!(engine.effective_toughness(oid), Some(toughness));
        let restriction = engine.effective_combat_restriction(oid);
        assert_eq!(
            restriction,
            CombatRestriction {
                must_be_blocked: true,
                ..Default::default()
            }
        );
        assert_eq!(restriction.labels(), ["Must be blocked if able"]);
    }
    assert!(engine.effective_has_keyword(fear, Keyword::Haste));
    assert!(!engine.effective_has_keyword(brawler, Keyword::Haste));
    let characteristics = engine.characteristics(fear).unwrap();
    assert!(characteristics.has_type("Enchantment") && characteristics.is_creature());
}

/// Gaea's Protector rulings: either able creature obeys the requirement; blocking nothing, or
/// blocking only the other attacker, disobeys it. Rejections leave the game unchanged.
#[test]
fn issue_331_fear_of_being_hunted_must_be_blocked_by_one_of_the_able_blockers() {
    let mut engine = engine(331_002, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let bears = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let first = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    let second = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![fear, bears]))
        .expect("attack with Fear of Being Hunted and Grizzly Bears");
    to_declare_blockers(&mut engine);

    let legal = &engine.initial_response_batch().legal_by_player[&1];
    assert!(
        legal.required_blocker_ids.is_empty(),
        "either blocker may obey the requirement"
    );
    assert_eq!(
        legal.legal_block_pairs.len(),
        4,
        "each blocker can block either attacker in some maximal declaration"
    );
    rejected_unchanged(&mut engine, 1, &block(&[]));
    rejected_unchanged(&mut engine, 1, &block(&[(first, bears)]));
    rejected_unchanged(&mut engine, 1, &block(&[(first, bears), (second, bears)]));

    engine
        .apply_scenario_command(1, &block(&[(second, fear), (first, bears)]))
        .expect("one blocker obeys the requirement; the other is free");
    let combat = engine.state.combat.as_ref().unwrap();
    assert_eq!(combat.blockers[&fear], vec![second]);
    assert_eq!(combat.blockers[&bears], vec![first]);
}

/// Additional blockers are allowed: "Only one creature is required to block" it.
#[test]
fn issue_331_more_than_one_blocker_may_block_the_required_attacker() {
    let mut engine = engine(331_003, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let first = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    let second = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![fear]))
        .unwrap();
    to_declare_blockers(&mut engine);
    engine
        .apply_scenario_command(1, &block(&[(first, fear), (second, fear)]))
        .expect("both creatures may block it");
    assert_eq!(
        engine.state.combat.as_ref().unwrap().blockers[&fear],
        vec![first, second]
    );
}

/// The only able blocker is published as required. When no creature can legally block the
/// attacker, the requirement imposes nothing and blocks are declared empty.
#[test]
fn issue_331_requirement_publishes_the_only_able_blocker_and_relaxes_without_one() {
    let mut engine = engine(331_004, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let blocker = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![fear]))
        .unwrap();
    to_declare_blockers(&mut engine);
    let legal = &engine.initial_response_batch().legal_by_player[&1];
    assert_eq!(legal.required_blocker_ids, vec![blocker]);
    rejected_unchanged(&mut engine, 1, &block(&[]));

    let mut engine = engine_without_able_blocker();
    let combat = engine.state.combat.as_ref().unwrap();
    assert!(
        combat.blockers_declared,
        "no able blocker: nothing to declare"
    );
    assert!(combat.blockers.is_empty());
    assert_eq!(
        engine.state.turn_step,
        TurnStep::DeclareBlockers,
        "combat continues without a blocker"
    );
    pass_priority_round(&mut engine);
}

fn engine_without_able_blocker() -> GameEngine {
    let mut engine = engine(331_005, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let blocker = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    impose_combat_restriction(
        &mut engine,
        blocker,
        CombatRestriction {
            cant_block: true,
            ..Default::default()
        },
    );
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![fear]))
        .unwrap();
    to_declare_blockers(&mut engine);
    engine
}

/// CR 509.1c example: restrictions bound requirements. With menace and a single able blocker
/// the requirement cannot be obeyed, so that blocker is free to block another attacker.
#[test]
fn issue_331_menace_restriction_relaxes_the_requirement() {
    let mut engine = engine(331_006, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let bears = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let blocker = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    impose_combat_restriction(
        &mut engine,
        fear,
        CombatRestriction {
            minimum_blockers: Some(2),
            ..Default::default()
        },
    );
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![fear, bears]))
        .unwrap();
    to_declare_blockers(&mut engine);
    let legal = &engine.initial_response_batch().legal_by_player[&1];
    assert!(legal.required_blocker_ids.is_empty());
    assert!(legal
        .legal_block_pairs
        .iter()
        .all(|pair| pair.attacker_id == bears));
    engine
        .apply_scenario_command(1, &block(&[(blocker, bears)]))
        .expect("the requirement cannot be obeyed, so any other legal block is allowed");
}

/// A "blocks each combat if able" creature blocking the must-be-blocked attacker obeys both
/// requirements, so blocking the other attacker instead is illegal.
#[test]
fn issue_331_blocker_and_attacker_requirements_are_maximized_together() {
    let mut engine = engine(331_007, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let bears = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let blocker = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    require_block(&mut engine, blocker);
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![fear, bears]))
        .unwrap();
    to_declare_blockers(&mut engine);
    let legal = &engine.initial_response_batch().legal_by_player[&1];
    assert_eq!(legal.required_blocker_ids, vec![blocker]);
    assert_eq!(legal.legal_block_pairs.len(), 1);
    rejected_unchanged(&mut engine, 1, &block(&[(blocker, bears)]));
    engine
        .apply_scenario_command(1, &block(&[(blocker, fear)]))
        .expect("obeys two requirements");
}

/// CR 613.1f: a creature that loses all abilities loses its printed requirements. Before
/// requirements were static abilities, Crazed Goblin's face flag survived ability loss.
#[test]
fn issue_331_ability_loss_removes_printed_attack_and_block_requirements() {
    let mut engine = engine(331_008, &[0, 1]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let goblin = move_ready_to_battlefield(&mut engine, 0, "crazed_goblin");
    let blocker = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    lose_all_abilities(&mut engine, fear);
    lose_all_abilities(&mut engine, goblin);
    assert_eq!(
        engine.effective_combat_restriction(goblin),
        CombatRestriction::default()
    );
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![fear]))
        .expect("Crazed Goblin without abilities need not attack");
    to_declare_blockers(&mut engine);
    assert!(engine.initial_response_batch().legal_by_player[&1]
        .required_blocker_ids
        .is_empty());
    engine
        .apply_scenario_command(1, &block(&[]))
        .expect("Fear of Being Hunted without abilities need not be blocked");
    assert!(engine.state.combat.as_ref().unwrap().blockers.is_empty());
    let _ = blocker;
}

/// The requirement binds only the player Fear of Being Hunted attacks; another defending
/// player's blocks are unaffected.
#[test]
fn issue_331_requirement_binds_only_the_attacked_defender_in_multiplayer() {
    let mut engine = engine(331_009, &[0, 1, 2]);
    let fear = move_ready_to_battlefield(&mut engine, 0, "fear_of_being_hunted");
    let bears = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let first_defender = move_ready_to_battlefield(&mut engine, 1, "grizzly_bears");
    let second_defender = move_ready_to_battlefield(&mut engine, 2, "grizzly_bears");
    to_declare_attackers(&mut engine);
    let options = engine.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let edge = |attacker: u32, player: u32| {
        options
            .iter()
            .find(|edge| {
                edge.attacker_object_id == attacker
                    && edge.defender.as_ref().is_some_and(|defender| {
                        defender.kind == TargetRefKind::Player as i32
                            && defender.object_id == player
                    })
            })
            .cloned()
            .expect("engine-published attack edge")
    };
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
                    assignments: vec![edge(fear, 1), edge(bears, 2)],
                })),
            },
        )
        .expect("Fear attacks player 1, Grizzly Bears attacks player 2");
    to_declare_blockers(&mut engine);
    for _ in 0..2 {
        let defender = engine.state.priority_player_id();
        let legal = &engine.initial_response_batch().legal_by_player[&defender];
        if defender == 1 {
            assert_eq!(legal.required_blocker_ids, vec![first_defender]);
            rejected_unchanged(&mut engine, 1, &block(&[]));
            engine
                .apply_scenario_command(1, &block(&[(first_defender, fear)]))
                .expect("player 1 obeys the requirement");
        } else {
            assert_eq!(defender, 2);
            assert!(legal.required_blocker_ids.is_empty());
            assert!(legal
                .legal_block_pairs
                .iter()
                .all(|pair| pair.attacker_id == bears && pair.blocker_id == second_defender));
            engine
                .apply_scenario_command(2, &block(&[]))
                .expect("player 2 is not bound by Fear's requirement");
        }
    }
    assert!(engine.state.combat.as_ref().unwrap().blockers_declared);
}

/// Line 2: the attack trigger targets another Elf its controller controls.
#[test]
fn issue_331_vinebred_brawler_attack_trigger_pumps_another_elf_you_control() {
    let mut engine = engine(331_010, &[0, 1]);
    let brawler = move_ready_to_battlefield(&mut engine, 0, "vinebred_brawler");
    let elf = move_ready_to_battlefield(&mut engine, 0, "elvish_ranger");
    let non_elf = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let opposing_elf = move_ready_to_battlefield(&mut engine, 1, "elvish_ranger");
    to_declare_attackers(&mut engine);
    let declaration = engine
        .apply_scenario_command(0, &declare_attackers(vec![brawler]))
        .expect("Vinebred Brawler attacks");
    let key = u64::from(brawler) << 32;
    let published = &declaration.legal_by_player[&0].valid_targets_by_ability[&key];
    assert_eq!(published.groups[0].valid_permanent_ids, vec![elf]);
    for illegal in [brawler, non_elf, opposing_elf] {
        rejected_unchanged(&mut engine, 0, &choose_trigger_target(illegal));
    }
    engine
        .apply_scenario_command(0, &choose_trigger_target(elf))
        .expect("another Elf you control");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(elf), Some(6));
    assert_eq!(engine.effective_toughness(elf), Some(2));
    assert_eq!(engine.effective_power(brawler), Some(4));
    assert_eq!(engine.effective_power(opposing_elf), Some(4));
    assert_eq!(
        engine.state.combat.as_ref().unwrap().attacking,
        vec![brawler],
        "the Elf was pumped, not added to combat"
    );
}
