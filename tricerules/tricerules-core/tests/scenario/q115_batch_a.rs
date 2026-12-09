//! Actual-card scenarios for the queue-v115 three-family batch.
//!
//! * `q115-01-attack-trigger-riders`: Aerial Guide, Niblis of the Urn, Nightveil Sprite,
//!   Vicious Conquistador;
//! * `q115-02-landfall-riders`: Brushfire Elemental, Geyserfield Stalker, Jaddi Offshoot;
//! * `q115-03-keyword-only-remnant`: Macetail Hystrodon, Winged Shepherd, Vestige of Emrakul,
//!   Wind Spirit, Waterfall Aerialist.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 102.1 (opponents), 115.1/601.2c (targets), 119.3 (life loss/gain), 508.3a/603.2c (attack
//! triggers), 509.1b/613.1g/613.4 (block restrictions), 603.5 (optional trigger), 603.6a (entry
//! triggers), 611.2a-c/514.2 (until-end-of-turn effects), 701.25a-b (surveil), 701.26 (tap),
//! 702.3a-b (defender), 702.7a-b (first strike), 702.9a-b (flying), 702.10a-b (haste),
//! 702.111a-b (menace), 702.114a (devoid), 702.19a-b (trample), 702.20a-b (vigilance),
//! 702.21a-c (ward) and 702.29a-b (cycling).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, Keyword};
use tricerules_core::state::PlayerState;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, ChooseTriggerTarget,
    ResolutionChoiceDecision, RuledCommand, TargetRef, TargetRefKind,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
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

fn hand_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].hand.len()
}

fn library_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].library.len()
}

fn keywords(e: &GameEngine, object: u32) -> Vec<Keyword> {
    e.characteristics(object)
        .expect("characteristics")
        .keywords
        .clone()
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

fn resolve_top_stack(e: &mut GameEngine) -> tricerules_proto::ruled::v1::RuledEventBatch {
    let first = e.state.priority_player_id();
    let second = 1 - first;
    e.apply_scenario_command(first, &pass())
        .expect("first pass on stack item");
    e.apply_scenario_command(second, &pass())
        .expect("second pass resolves stack item")
}

fn cast_creature(e: &mut GameEngine, card: &str, mana: ManaGift) -> u32 {
    let id = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, Vec::new()));
    resolve_entire_stack_two_player(e);
    let permanent = battlefield_object_for_card(e, 0, card);
    assert_eq!(e.state.objects[&permanent].zone, Zone::Battlefield);
    id
}

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let id = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != id);
    e.state.players[player].library.push_front(id);
    id
}

fn advance_from_main1_to_declare_attackers(e: &mut GameEngine) {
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

fn hand_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

fn opponent_casts_at(e: &mut GameEngine, card: &str, mana: ManaGift, target: u32) -> u32 {
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    let id = inject_card_into_hand(e, 1, card);
    give_mana(e, 1, mana);
    let slot = hand_index_for_card(e, 1, card);
    semantic::accepted(e, 1, &cast_spell(slot, target_object(target)));
    id
}

fn pay_ward(e: &mut GameEngine, player: i32, mana: ManaGift) {
    pass_both_players(e);
    assert!(
        e.state.pending_resolution.is_some(),
        "Ward payment is offered"
    );
    give_mana(e, player, mana);
    submit_mana_resolution_decision(e, player, ResolutionChoiceDecision::PayMana)
        .expect("pay Ward");
}

// ============================================================================
// Family 01: attack trigger riders
// ============================================================================

#[test]
fn q115_attack_canary_vicious_conquistador_drains_each_opponent_not_its_controller() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        115_010_001,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    e.state.players.push(PlayerState::new(2, 20));
    let source = inject_creature_with_stats(&mut e, 0, "vicious_conquistador", 1, 2);
    let generation = e
        .state
        .zone_change_generation
        .get(&source)
        .copied()
        .unwrap_or(0);
    let mut attack = declare_attackers(vec![source]);
    let Some(Cmd::DeclareAttackers(declare)) = attack.cmd.as_mut() else {
        unreachable!("declare_attackers builds a DeclareAttackers command");
    };
    let assignment = declare.assignments.first_mut().expect("one attacker");
    assignment.attacker_zone_change_generation = generation;
    assignment.defending_player_id = 1;
    assignment.defender = Some(TargetRef {
        object_id: 1,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    });
    e.apply_scenario_command(0, &attack)
        .expect("attack player 1 with Vicious Conquistador");
    assert_eq!(e.state.stack.len(), 1, "the attack trigger is on the stack");
    loop {
        answer_trigger_order_in_engine_order(&mut e);
        if e.state.stack.is_empty() {
            break;
        }
        for _ in 0..e.state.players.len() {
            if e.state.stack.is_empty() {
                break;
            }
            let player = e.state.priority_player_id();
            e.apply_scenario_command(player, &pass())
                .expect("three-player priority pass");
        }
    }
    assert_eq!(
        e.state.players[0].life, 20,
        "CR 102.1: the controller is not an opponent of itself"
    );
    assert_eq!(
        e.state.players[1].life, 19,
        "the defending opponent loses 1"
    );
    assert_eq!(e.state.players[2].life, 19, "the other opponent loses 1");
}

#[test]
fn q115_attack_aerial_guide_grants_flying_only_to_another_attacker() {
    let mut e = engine(115_011_001, &[], &[]);
    let guide = inject_creature_with_stats(&mut e, 0, "aerial_guide", 2, 2);
    let other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
    advance_from_main1_to_declare_attackers(&mut e);
    let batch = e
        .apply_scenario_command(0, &declare_attackers(vec![guide, other]))
        .expect("declare both attackers");
    let key = (guide as u64) << 32;
    let targets = batch
        .legal_by_player
        .get(&0)
        .expect("active player legal actions")
        .valid_targets_by_ability
        .get(&key)
        .expect("Aerial Guide trigger target set");
    assert_eq!(
        targets.groups[0].valid_permanent_ids,
        vec![other],
        "the target pool is the other attacker, not the source or a bystander"
    );
    assert!(
        !targets.groups[0].valid_permanent_ids.contains(&bystander),
        "CR 508.3a/115.1: a nonattacking creature is not a legal target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(guide))
            .is_err(),
        "CR 109.5/115.1: Aerial Guide cannot target itself"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the rejected self-target leaves the trigger pending"
    );
    e.apply_scenario_command(0, &choose_trigger_target(other))
        .expect("choose the other attacker");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        keywords(&e, other).contains(&Keyword::Flying),
        "the chosen other attacker gains flying"
    );
    assert!(
        keywords(&e, guide).contains(&Keyword::Flying),
        "the printed flier keeps its own flying"
    );
}

#[test]
fn q115_attack_niblis_optional_tap_taps_only_when_accepted() {
    for (index, accept) in [true, false].into_iter().enumerate() {
        let mut e = engine(115_012_000 + index as u64, &[], &[]);
        let niblis = inject_creature_with_stats(&mut e, 0, "niblis_of_the_urn", 1, 1);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        advance_from_main1_to_declare_attackers(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![niblis]))
            .expect("declare Niblis");
        e.apply_scenario_command(0, &choose_trigger_target(target))
            .expect("choose target creature");
        resolve_entire_stack_two_player(&mut e);
        if e.state.pending_resolution.is_some() {
            answer_optional_triggered_ability_choice(
                &mut e,
                if accept {
                    ResolutionChoiceDecision::SelectBranch
                } else {
                    ResolutionChoiceDecision::Decline
                },
            );
        }
        assert_eq!(
            e.state.objects[&target].tapped, accept,
            "CR 603.5: the controller may decline the printed tap"
        );
    }
}

#[test]
fn q115_attack_nightveil_sprite_surveils_exactly_one() {
    let mut e = engine(115_013_001, &[], &[]);
    let sprite = inject_creature_with_stats(&mut e, 0, "nightveil_sprite", 1, 2);
    let top = put_on_top(&mut e, 0, "grizzly_bears");
    advance_from_main1_to_declare_attackers(&mut e);
    let library_before = library_size(&e, 0);
    e.apply_scenario_command(0, &declare_attackers(vec![sprite]))
        .expect("declare Nightveil Sprite");
    let resolution = resolve_top_stack(&mut e);
    let choice = find_resolution_choice(&resolution).expect("attack surveil choice");
    assert_eq!(
        choice.candidate_object_ids,
        vec![top],
        "CR 701.25a: surveil looks only at the top card"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top]))
        .expect("put the surveilled card into the graveyard");
    assert!(
        e.state.players[0].graveyard.contains(&top),
        "the chosen top card moved to the graveyard"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "surveil moved exactly one card"
    );
}

// ============================================================================
// Family 02: landfall riders
// ============================================================================

#[test]
fn q115_landfall_canary_jaddi_offshoot_gains_one_life() {
    let mut e = engine(115_020_001, &["jaddi_offshoot", "forest"], &[]);
    let source = move_ready_to_battlefield(&mut e, 0, "jaddi_offshoot");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(0), Some(3)),
        "printed 0/3 body"
    );
    move_ready_to_battlefield(&mut e, 0, "forest");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 21,
        "CR 603.6a/119.3: the landfall trigger gains exactly 1 life"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "the gain is controller-only and does not touch the opponent"
    );
}

#[test]
fn q115_landfall_each_member_applies_its_printed_effect() {
    for (index, (id, power, toughness)) in [
        ("brushfire_elemental", 1, 1),
        ("geyserfield_stalker", 3, 2),
        ("jaddi_offshoot", 0, 3),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(115_021_000 + index as u64, &[id, "forest"], &[]);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        let life_before = e.state.players[0].life;
        move_ready_to_battlefield(&mut e, 0, "forest");
        resolve_entire_stack_two_player(&mut e);
        if id == "jaddi_offshoot" {
            assert_eq!(e.state.players[0].life, life_before + 1, "{id}: gains one");
        } else {
            assert_eq!(
                (e.effective_power(source), e.effective_toughness(source)),
                (Some(power + 2), Some(toughness + 2)),
                "{id}: landfall self pump"
            );
        }
    }
}

#[test]
fn q115_landfall_scopes_to_controller_and_expires_pumps() {
    for (index, (id, power, toughness)) in
        [("brushfire_elemental", 1, 1), ("geyserfield_stalker", 3, 2)]
            .into_iter()
            .enumerate()
    {
        let mut e = engine(115_022_000 + index as u64, &[id, "forest"], &["forest"]);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        move_ready_to_battlefield(&mut e, 0, "forest");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power + 2), Some(toughness + 2)),
            "{id}: own land triggers"
        );
        move_ready_to_battlefield(&mut e, 1, "forest");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power + 2), Some(toughness + 2)),
            "{id}: an opponent's land does not trigger this landfall"
        );
        end_active_turn(&mut e, 0);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power), Some(toughness)),
            "{id}: CR 514.2 restores the printed body"
        );
    }
}

#[test]
fn q115_landfall_brushfire_rejects_power_two_blockers_but_not_power_three() {
    let mut e = engine(115_023_001, &["brushfire_elemental", "forest"], &[]);
    let source = move_ready_to_battlefield(&mut e, 0, "brushfire_elemental");
    move_ready_to_battlefield(&mut e, 0, "forest");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3)),
        "the landfall pump makes the printed 1/1 a 3/3"
    );
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let boosted = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state
        .objects
        .get_mut(&boosted)
        .expect("boosted blocker")
        .counters
        .insert(tricerules_cards::CounterKind::PlusOnePlusOne, 1);
    assert_eq!(
        e.effective_power(boosted),
        Some(3),
        "the +1/+1 counter makes the current power three"
    );
    let large = inject_creature_with_stats(&mut e, 1, "savannah_lions", 3, 3);
    advance_from_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("declare Brushfire Elemental");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == source && pair.blocker_id == small),
        "CR 509.1b: a power-2 creature is not a legal blocker"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == source && pair.blocker_id == boosted),
        "a 2/2 with a +1/+1 counter is a power-3 legal blocker"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == source && pair.blocker_id == large),
        "a printed power-3 creature is a legal blocker"
    );
}

// ============================================================================
// Family 03: keyword-only remnant
// ============================================================================

#[test]
fn q115_keyword_canary_wind_spirit_has_printed_body_and_keywords() {
    let mut e = engine(115_030_001, &[], &[]);
    let _ = cast_creature(
        &mut e,
        "wind_spirit",
        ManaGift {
            u: 1,
            c: 4,
            ..Default::default()
        },
    );
    let source = battlefield_object_for_card(&e, 0, "wind_spirit");
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(2)),
        "printed 3/2 body"
    );
    let actual = keywords(&e, source);
    assert!(actual.contains(&Keyword::Flying));
    assert!(actual.contains(&Keyword::Menace));
}

#[test]
fn q115_keyword_each_member_casts_with_exact_cost_and_printed_keywords() {
    for (index, (id, mana, power, toughness, expected)) in [
        (
            "macetail_hystrodon",
            ManaGift {
                r: 1,
                c: 6,
                ..Default::default()
            },
            4,
            4,
            vec![Keyword::FirstStrike, Keyword::Haste],
        ),
        (
            "winged_shepherd",
            ManaGift {
                w: 1,
                c: 5,
                ..Default::default()
            },
            3,
            3,
            vec![Keyword::Flying, Keyword::Vigilance],
        ),
        (
            "vestige_of_emrakul",
            ManaGift {
                r: 1,
                c: 3,
                ..Default::default()
            },
            3,
            4,
            vec![Keyword::Trample],
        ),
        (
            "wind_spirit",
            ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            3,
            2,
            vec![Keyword::Flying, Keyword::Menace],
        ),
        (
            "waterfall_aerialist",
            ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            3,
            1,
            vec![Keyword::Flying],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(115_031_000 + index as u64, &[], &[]);
        cast_creature(&mut e, id, mana);
        let source = battlefield_object_for_card(&e, 0, id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        let actual = keywords(&e, source);
        for keyword in expected {
            assert!(actual.contains(&keyword), "{id}: printed {keyword:?}");
        }
    }
}

#[test]
fn q115_keyword_cycle_macetail_and_winged_pay_exact_cost_and_draw() {
    for (index, (id, mana)) in [
        (
            "macetail_hystrodon",
            ManaGift {
                c: 3,
                ..Default::default()
            },
        ),
        (
            "winged_shepherd",
            ManaGift {
                w: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(115_032_000 + index as u64, &[], &[]);
        let source = inject_card_into_hand(&mut e, 0, id);
        let hand_before = hand_size(&e, 0);
        let library_before = library_size(&e, 0);
        give_mana(&mut e, 0, mana);
        e.apply_scenario_command(0, &hand_ability(&e, source, 0))
            .expect("activate cycling from hand");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{id}: cycling discards this exact card"
        );
        assert_eq!(
            hand_size(&e, 0),
            hand_before,
            "{id}: the discarded card is replaced by one draw"
        );
        assert_eq!(
            library_size(&e, 0),
            library_before - 1,
            "{id}: exactly one card is drawn"
        );
    }
}

#[test]
fn q115_keyword_vestige_is_colorless_but_keeps_red_color_identity() {
    let definition = tricerules_cards::registry::global()
        .get("vestige_of_emrakul")
        .expect("definition");
    assert!(
        definition.primary_face().colors().is_empty(),
        "CR 702.114a: devoid is colorless in every zone"
    );
    assert_eq!(
        definition.color_identity(),
        vec![Color::Red],
        "CR 903.4: the printed red pip still defines color identity"
    );
}

#[test]
fn q115_keyword_ward_declining_counters_the_spell() {
    let mut e = engine(115_033_001, &["waterfall_aerialist"], &["doom_blade"]);
    let aerialist = move_ready_to_battlefield(&mut e, 0, "waterfall_aerialist");
    assert_eq!(
        (
            e.effective_power(aerialist),
            e.effective_toughness(aerialist)
        ),
        (Some(3), Some(1)),
        "printed 3/1 body"
    );
    opponent_casts_at(
        &mut e,
        "doom_blade",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
        aerialist,
    );
    pass_both_players(&mut e);
    assert!(
        e.state.pending_resolution.is_some(),
        "Ward payment is offered"
    );
    semantic::accepted(
        &mut e,
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&aerialist].zone,
        Zone::Battlefield,
        "CR 702.21a: declining counters the spell"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "declining Ward pays no life or mana"
    );
}

#[test]
fn q115_keyword_ward_paying_two_lets_the_spell_resolve() {
    let mut e = engine(115_034_001, &["waterfall_aerialist"], &["doom_blade"]);
    let aerialist = move_ready_to_battlefield(&mut e, 0, "waterfall_aerialist");
    assert_eq!(
        (
            e.effective_power(aerialist),
            e.effective_toughness(aerialist)
        ),
        (Some(3), Some(1)),
        "printed 3/1 body"
    );
    opponent_casts_at(
        &mut e,
        "doom_blade",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
        aerialist,
    );
    pay_ward(
        &mut e,
        1,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&aerialist].zone,
        Zone::Graveyard,
        "after the exact Ward payment, Doom Blade destroys the printed 3/1"
    );
}
