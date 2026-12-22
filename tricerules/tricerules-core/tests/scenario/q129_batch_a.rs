//! Actual-card scenarios for the queue-v129 three-family batch.
//!
//! * `q129-01-spell-cost-reduction`: Goblin Electromancer, Naiad of Hidden Coves, Storm Skreelix;
//! * `q129-02-anthem-scopes`: Azorius Skyguard, Elesh Norn, Grand Cenobite, Nobilis of War,
//!   Thunderclap Wyvern;
//! * `q129-03-haste-endstep`: Archwing Dragon, Spark Elemental, Viashino Sandsprinter.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 106.1a/106.4, 107.4, 117.1, 118.7a, 302.6, 400.7, 508.1, 509.1, 513.1, 601.2f, 603.2b,
//! 602.1/602.2, 604.2/611.3a-b, 608.2, 613.4c, 701.21a, 702.10a-b, 702.19a-b, 702.29a-b and 704.5f.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, AbilitySourceZone, RuledCommand};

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

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn cast_card(e: &mut GameEngine, card: &str, mana: ManaGift) -> u32 {
    give_mana(e, 0, mana);
    let slot = inject_card_into_hand(e, 0, card);
    let hand_slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(hand_slot, vec![]));
    assert_eq!(
        pool(e, 0),
        (0, 0, 0, 0, 0, 0),
        "{card}: exact printed cost consumed"
    );
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{card}: resolves onto the battlefield"
    );
    slot
}

#[track_caller]
fn hand_action_reduction(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let hand_index = hand_index_for_card(e, player, card_id) as u32;
    let batch = e.initial_response_batch();
    let actions = &batch.legal_by_player[&(player as i32)].hand_actions;
    actions
        .iter()
        .find(|action| action.hand_index == hand_index)
        .unwrap_or_else(|| {
            panic!(
                "missing cast action for {card_id}; published: {:?}",
                actions
                    .iter()
                    .map(|action| (action.hand_index, action.card_name.as_str()))
                    .collect::<Vec<_>>()
            )
        })
        .generic_cost_reduction
}

fn zone_ability(
    e: &GameEngine,
    source: u32,
    source_zone: AbilitySourceZone,
    ability_index: u32,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(rv1::ActivateAbility {
            source_object_id: source,
            source_zone: source_zone as i32,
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

fn advance_to_main2(e: &mut GameEngine) {
    for _ in 0..30 {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass through combat");
        if e.state.turn_step == tricerules_core::TurnStep::Main2 {
            return;
        }
    }
    panic!("combat did not reach main 2");
}

fn advance_to_end_step(e: &mut GameEngine, active: i32) {
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main 1 to beginning of combat");
    e.apply_scenario_command(active, &primitive_yield())
        .expect("beginning of combat advance");
    if e.state.turn_step == tricerules_core::TurnStep::DeclareAttackers {
        e.apply_scenario_command(active, &primitive_yield())
            .expect("declare no attackers");
    }
    e.apply_scenario_command(active, &primitive_yield())
        .expect("end combat to main 2");
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main 2 to end step");
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::EndStep);
}

fn end_turn_with_end_step_triggers(e: &mut GameEngine, player: i32) {
    e.apply_scenario_command(player, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(player, &primitive_yield())
        .expect("begin combat advance");
    if e.state.turn_step == tricerules_core::TurnStep::DeclareAttackers {
        e.apply_scenario_command(player, &primitive_yield())
            .expect("skip attackers to end combat");
    }
    e.apply_scenario_command(player, &primitive_yield())
        .expect("end combat to main2");
    e.apply_scenario_command(player, &primitive_yield())
        .expect("main2 to end step");
    resolve_entire_stack_two_player(e);
    e.apply_scenario_command(player, &primitive_yield())
        .expect("end step to cleanup or next upkeep");
    resolve_cleanup_discards_if_any(e);
}

// ============================================================================
// q129-01-spell-cost-reduction
// ============================================================================

#[test]
fn q129_batch_cards_cast_with_exact_printed_characteristics() {
    struct Case {
        card: &'static str,
        mana: ManaGift,
        body: (u32, u32),
    }
    let cases = [
        Case {
            card: "goblin_electromancer",
            mana: ManaGift {
                u: 1,
                r: 1,
                ..Default::default()
            },
            body: (2, 2),
        },
        Case {
            card: "naiad_of_hidden_coves",
            mana: ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 3),
        },
        Case {
            card: "storm_skreelix",
            mana: ManaGift {
                u: 1,
                r: 1,
                c: 3,
                ..Default::default()
            },
            body: (2, 4),
        },
        Case {
            card: "azorius_skyguard",
            mana: ManaGift {
                w: 1,
                u: 1,
                c: 4,
                ..Default::default()
            },
            body: (3, 3),
        },
        Case {
            card: "elesh_norn,_grand_cenobite",
            mana: ManaGift {
                w: 2,
                c: 5,
                ..Default::default()
            },
            body: (4, 7),
        },
        Case {
            card: "thunderclap_wyvern",
            mana: ManaGift {
                w: 1,
                u: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 3),
        },
        Case {
            card: "archwing_dragon",
            mana: ManaGift {
                r: 2,
                c: 2,
                ..Default::default()
            },
            body: (4, 4),
        },
        Case {
            card: "spark_elemental",
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
            body: (3, 1),
        },
        Case {
            card: "viashino_sandsprinter",
            mana: ManaGift {
                r: 2,
                c: 1,
                ..Default::default()
            },
            body: (4, 1),
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(1_129_000 + index as u64, &[], &[]);
        let object = cast_card(&mut e, case.card, case.mana);
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.card
        );
        assert_eq!(
            e.state.objects[&object].controller, e.state.players[0].id,
            "{}: controller",
            case.card
        );
    }
}

#[test]
fn q129_cost_reduction_canary_simplest_goblin_electromancer_reduces_spells_only() {
    let mut e = engine(
        1_129_100,
        &["goblin_electromancer", "divination", "grizzly_bears"],
        &[],
    );
    relocate_to_battlefield(&mut e, 0, "goblin_electromancer", false);
    ensure_in_hand(&mut e, 0, "divination");
    ensure_in_hand(&mut e, 0, "grizzly_bears");

    assert_eq!(
        hand_action_reduction(&mut e, 0, "divination"),
        1,
        "CR 601.2f: the instant/sorcery filter reduces the generic component by one"
    );
    assert_eq!(
        hand_action_reduction(&mut e, 0, "grizzly_bears"),
        0,
        "a creature spell is outside the printed filter"
    );

    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand = e.state.players[1].hand.len();
    let opponent_library = e.state.players[1].library.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "{{2}}{{U}} reduced to {{1}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(e.state.players[1].hand.len(), opponent_hand);
    assert_eq!(e.state.players[1].library.len(), opponent_library);
}

#[test]
fn q129_cost_reduction_two_electromancers_stack() {
    let mut e = engine(
        1_129_101,
        &["goblin_electromancer", "goblin_electromancer", "divination"],
        &[],
    );
    relocate_to_battlefield(&mut e, 0, "goblin_electromancer", false);
    relocate_to_battlefield(&mut e, 0, "goblin_electromancer", false);
    ensure_in_hand(&mut e, 0, "divination");
    assert_eq!(
        hand_action_reduction(&mut e, 0, "divination"),
        2,
        "CR 601.2f and the 2017-03-14 ruling: two independent reductions apply"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "{{2}}{{U}} reduced to {{U}}; the blue pip is never reduced"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "divination"),
        1,
        "the resolved sorcery leaves the stack for its owner's graveyard"
    );
}

#[test]
fn q129_cost_reduction_keeps_the_colored_pip_mandatory() {
    // Divination is {2}{U}. The reduction may remove only the generic component, so a payment
    // with no blue mana must be rejected. A regression that removed the blue pip instead would
    // accept these payments and fail these rejection assertions.
    let mut one = engine(1_129_110, &["goblin_electromancer", "divination"], &[]);
    relocate_to_battlefield(&mut one, 0, "goblin_electromancer", false);
    ensure_in_hand(&mut one, 0, "divination");
    assert_eq!(hand_action_reduction(&mut one, 0, "divination"), 1);
    give_mana(
        &mut one,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&one, 0, "divination");
    assert!(
        one.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "the reduced {{1}}{{U}} cost still requires one blue mana"
    );
    assert!(
        one.state.stack.is_empty(),
        "a rejected cast leaves no spell"
    );
    assert_eq!(
        one.state.objects[&one.state.players[0].hand[slot]].zone,
        Zone::Hand,
        "a rejected cast leaves the card in hand"
    );
    assert_eq!(
        pool(&one, 0),
        (0, 0, 0, 0, 0, 2),
        "a rejected cast spends no mana"
    );

    let mut two = engine(
        1_129_111,
        &["goblin_electromancer", "goblin_electromancer", "divination"],
        &[],
    );
    relocate_to_battlefield(&mut two, 0, "goblin_electromancer", false);
    relocate_to_battlefield(&mut two, 0, "goblin_electromancer", false);
    ensure_in_hand(&mut two, 0, "divination");
    assert_eq!(hand_action_reduction(&mut two, 0, "divination"), 2);
    give_mana(
        &mut two,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&two, 0, "divination");
    assert!(
        two.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "two reductions leave {{U}}; one colorless mana is not enough"
    );
    assert!(two.state.stack.is_empty());
    assert_eq!(
        two.state.objects[&two.state.players[0].hand[slot]].zone,
        Zone::Hand
    );
    assert_eq!(pool(&two, 0), (0, 0, 0, 0, 0, 1));

    let mut storm = engine(1_129_112, &["storm_skreelix", "divination"], &[]);
    move_ready_to_battlefield(&mut storm, 0, "storm_skreelix");
    ensure_in_hand(&mut storm, 0, "divination");
    assert_eq!(hand_action_reduction(&mut storm, 0, "divination"), 1);
    give_mana(
        &mut storm,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&storm, 0, "divination");
    assert!(
        storm
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "Storm Skreelix's reduction also leaves the blue pip mandatory"
    );
    assert!(storm.state.stack.is_empty());
    assert_eq!(pool(&storm, 0), (0, 0, 0, 0, 0, 2));
}

#[test]
fn q129_cost_reduction_naiad_of_hidden_coves_conditions_on_the_active_player() {
    let mut opponent_turn = engine(1_129_200, &["naiad_of_hidden_coves"], &[]);
    let naiad = relocate_to_battlefield(&mut opponent_turn, 0, "naiad_of_hidden_coves", false);
    assert_eq!(
        (
            opponent_turn.effective_power(naiad),
            opponent_turn.effective_toughness(naiad)
        ),
        (Some(2), Some(3)),
        "printed Enchantment Creature body"
    );
    end_active_turn(&mut opponent_turn, 0);
    advance_to_main1_from_game_start(&mut opponent_turn);
    assert_eq!(opponent_turn.state.active_player_id(), 1);
    opponent_turn
        .apply_scenario_command(1, &pass())
        .expect("active pass");
    assert_eq!(opponent_turn.state.priority_player_id(), 0);
    inject_card_into_hand(&mut opponent_turn, 0, "airbending_lesson");
    assert_eq!(
        hand_action_reduction(&mut opponent_turn, 0, "airbending_lesson"),
        1,
        "the printed condition: during an opponent's turn the controller's spells cost less"
    );

    let mut own_turn = engine(1_129_201, &["naiad_of_hidden_coves"], &[]);
    relocate_to_battlefield(&mut own_turn, 0, "naiad_of_hidden_coves", false);
    inject_card_into_hand(&mut own_turn, 0, "airbending_lesson");
    assert_eq!(
        hand_action_reduction(&mut own_turn, 0, "airbending_lesson"),
        0,
        "during the controller's own turn the condition is false"
    );
}

#[test]
fn q129_cost_reduction_storm_skreelix_reduces_and_pumps_on_cast() {
    let mut e = engine(1_129_300, &["storm_skreelix", "divination"], &[]);
    let drake = move_ready_to_battlefield(&mut e, 0, "storm_skreelix");
    assert!(e.effective_has_keyword(drake, Keyword::Flying));
    ensure_in_hand(&mut e, 0, "divination");
    assert_eq!(
        hand_action_reduction(&mut e, 0, "divination"),
        1,
        "the static reduction applies before the spell is cast"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "Divination's {{2}}{{U}} reduced to {{1}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(drake), e.effective_toughness(drake)),
        (Some(4), Some(4)),
        "CR 611.2c: the cast trigger pumps +2/+0 until end of turn"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(drake), e.effective_toughness(drake)),
        (Some(2), Some(4)),
        "CR 514.2: the pump expires at cleanup"
    );
}

// ============================================================================
// q129-02-anthem-scopes
// ============================================================================

#[test]
fn q129_anthem_nobilis_of_war_casts_with_hybrid_and_pumps_attackers() {
    let mut e = engine(1_129_400, &[], &[]);
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 5,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "nobilis_of_war");
    let hand_slot = hand_index_for_card(&e, 0, "nobilis_of_war");
    semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(slot), e.effective_toughness(slot)),
        (Some(3), Some(4)),
        "printed body"
    );
    assert!(e.effective_has_keyword(slot, Keyword::Flying));

    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "a nonattacking creature is outside the printed scope"
    );
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    e.apply_scenario_command(0, &declare_attackers(vec![bear]))
        .expect("declare the Bear");
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(2)),
        "the 2008-08-01 ruling: attacking creatures get +2/+0 from the declaration"
    );
    advance_to_main2(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "the bonus ends when the creature stops attacking"
    );
}

#[test]
fn q129_anthem_azorius_skyguard_shrinks_only_opponents_creatures() {
    let mut e = engine(1_129_500, &["azorius_skyguard"], &[]);
    let skyguard = move_ready_to_battlefield(&mut e, 0, "azorius_skyguard");
    assert_eq!(
        (e.effective_power(skyguard), e.effective_toughness(skyguard)),
        (Some(3), Some(3)),
        "the source is unaffected"
    );
    assert!(e.effective_has_keyword(skyguard, Keyword::Flying));
    assert!(e.effective_has_keyword(skyguard, Keyword::FirstStrike));
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "the controller's creature is unaffected"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(1), Some(2)),
        "CR 613.4c: opponents' creatures get -1/-0"
    );
}

#[test]
fn q129_anthem_thunderclap_wyvern_scopes_other_flyers_and_flashes() {
    // The printed Flash permission is exercised during the opponent's main phase.
    let mut e = engine(
        1_129_600,
        &["thunderclap_wyvern", "storm_crow"],
        &["storm_crow"],
    );
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    e.apply_scenario_command(1, &pass()).expect("active pass");
    assert_eq!(e.state.priority_player_id(), 0);
    let hand = inject_card_into_hand(&mut e, 0, "thunderclap_wyvern");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let hand_index = hand_index_for_card(&e, 0, "thunderclap_wyvern") as u32;
    let batch = e.initial_response_batch();
    assert!(
        batch.legal_by_player[&0]
            .hand_actions
            .iter()
            .any(|action| action.hand_index == hand_index),
        "CR 702.8a: Flash permits the cast during the opponent's main phase"
    );
    semantic::accepted(&mut e, 0, &cast_spell(hand_index as usize, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&hand].zone, Zone::Battlefield);

    let wyvern = battlefield_object_for_card(&e, 0, "thunderclap_wyvern");
    assert!(e.effective_has_keyword(wyvern, Keyword::Flash));
    assert!(e.effective_has_keyword(wyvern, Keyword::Flying));
    let own_flyer = move_ready_to_battlefield(&mut e, 0, "storm_crow");
    let own_ground = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing_flyer = move_ready_to_battlefield(&mut e, 1, "storm_crow");
    assert_eq!(
        (e.effective_power(wyvern), e.effective_toughness(wyvern)),
        (Some(2), Some(3)),
        "the printed 'other' excludes the source"
    );
    assert_eq!(
        (
            e.effective_power(own_flyer),
            e.effective_toughness(own_flyer)
        ),
        (Some(2), Some(3)),
        "another flying creature you control gets +1/+1"
    );
    assert_eq!(
        (
            e.effective_power(own_ground),
            e.effective_toughness(own_ground)
        ),
        (Some(2), Some(2)),
        "a non-flying creature is outside the printed scope"
    );
    assert_eq!(
        (
            e.effective_power(opposing_flyer),
            e.effective_toughness(opposing_flyer)
        ),
        (Some(1), Some(2)),
        "an opponent's flying creature is outside the controller scope"
    );
}

#[test]
fn q129_anthem_elesh_norn_pumps_own_creatures_and_kills_opposing_ones() {
    let mut e = engine(1_129_700, &[], &[]);
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let norn = cast_card(
        &mut e,
        "elesh_norn,_grand_cenobite",
        ManaGift {
            w: 2,
            c: 5,
            ..Default::default()
        },
    );
    assert!(e.effective_has_keyword(norn, Keyword::Vigilance));
    assert_eq!(
        (e.effective_power(norn), e.effective_toughness(norn)),
        (Some(4), Some(7)),
        "the printed 'other' excludes Elesh Norn herself"
    );
    assert_eq!(
        e.state.objects[&opposing].zone,
        Zone::Graveyard,
        "CR 704.5f: the 2/2 opponent becomes 0/0 and dies"
    );
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(4)),
        "other creatures you control get +2/+2"
    );
}

// ============================================================================
// q129-03-haste-endstep
// ============================================================================

#[test]
fn q129_haste_endstep_canary_simplest_spark_elemental_is_sacrificed() {
    let mut e = engine(1_129_800, &[], &[]);
    let spark = cast_card(
        &mut e,
        "spark_elemental",
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    assert!(e.effective_has_keyword(spark, Keyword::Trample));
    assert!(e.effective_has_keyword(spark, Keyword::Haste));
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");

    advance_to_end_step(&mut e, 0);
    assert_eq!(
        e.state.objects[&spark].zone,
        Zone::Battlefield,
        "the trigger is on the stack when the end step begins"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "CR 603.2b/513.1: the mandatory end-step trigger is put on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&spark].zone,
        Zone::Graveyard,
        "CR 608.2 and 701.21a: only the source is sacrificed"
    );
    assert!(e.state.players[0].graveyard.contains(&spark));
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
}

#[test]
fn q129_haste_endstep_archwing_dragon_returns_in_every_end_step() {
    let mut e = engine(1_129_900, &[], &[]);
    let dragon = cast_card(
        &mut e,
        "archwing_dragon",
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    assert!(e.effective_has_keyword(dragon, Keyword::Flying));
    assert!(e.effective_has_keyword(dragon, Keyword::Haste));
    end_turn_with_end_step_triggers(&mut e, 0);
    assert_eq!(
        e.state.objects[&dragon].zone,
        Zone::Hand,
        "the 2012-05-01 ruling: it returns only while on the battlefield"
    );
    assert!(e.state.players[0].hand.contains(&dragon));

    // The trigger is any player's end step, not only the controller's.
    let mut opposing = engine(1_129_901, &["archwing_dragon"], &[]);
    end_active_turn(&mut opposing, 0);
    advance_to_main1_from_game_start(&mut opposing);
    assert_eq!(opposing.state.active_player_id(), 1);
    let second = move_ready_to_battlefield(&mut opposing, 0, "archwing_dragon");
    end_turn_with_end_step_triggers(&mut opposing, 1);
    assert_eq!(
        opposing.state.objects[&second].zone,
        Zone::Hand,
        "the printed trigger is 'the beginning of the end step', not 'your end step'"
    );
}

#[test]
fn q129_haste_endstep_return_trigger_ignores_a_departed_source() {
    // The trigger goes on the stack at the beginning of the end step; removing the source before
    // resolution must make the return a no-op (Archwing's 2012-05-01 ruling and Viashino's
    // printed "return it only if it's on the battlefield" reminder).
    for (index, card) in ["archwing_dragon", "viashino_sandsprinter"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(1_129_910 + index as u64, &[], &[]);
        let creature = cast_card(
            &mut e,
            card,
            if card == "archwing_dragon" {
                ManaGift {
                    r: 2,
                    c: 2,
                    ..Default::default()
                }
            } else {
                ManaGift {
                    r: 2,
                    c: 1,
                    ..Default::default()
                }
            },
        );
        advance_to_end_step(&mut e, 0);
        assert_eq!(
            e.state.stack.len(),
            1,
            "{card}: the return trigger is on the stack"
        );
        move_permanent_to_graveyard(&mut e, 0, creature);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Graveyard,
            "{card}: a departed source is not returned"
        );
        assert!(
            !e.state.players[0].hand.contains(&creature),
            "{card}: the trigger does not move a source that already left"
        );
    }
}

#[test]
fn q129_haste_endstep_viashino_sandsprinter_cycles_and_returns() {
    // Cycling {R} is a hand-zone activated ability, paid before the draw resolves.
    let mut e = engine(1_129_950, &[], &[]);
    let cycled = inject_card_into_hand(&mut e, 0, "viashino_sandsprinter");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand = e.state.players[1].hand.len();
    let opponent_library = e.state.players[1].library.len();
    e.apply_scenario_command(0, &zone_ability(&e, cycled, AbilitySourceZone::Hand, 0))
        .expect("activate cycling from hand");
    assert_eq!(
        e.state.stack.len(),
        1,
        "the cycling ability is on the stack before the draw resolves"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1,
        "the discarded card leaves the hand but the draw has not resolved"
    );
    assert_eq!(
        e.state.objects[&cycled].zone,
        Zone::Graveyard,
        "CR 702.29a: discarding the card is part of the cost"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand.len(), opponent_hand);
    assert_eq!(e.state.players[1].library.len(), opponent_library);

    // A cast copy keeps trample, haste and the any-end-step return.
    let mut cast = engine(1_129_951, &[], &[]);
    let printer = cast_card(
        &mut cast,
        "viashino_sandsprinter",
        ManaGift {
            r: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert!(cast.effective_has_keyword(printer, Keyword::Trample));
    assert!(cast.effective_has_keyword(printer, Keyword::Haste));
    end_turn_with_end_step_triggers(&mut cast, 0);
    assert_eq!(cast.state.objects[&printer].zone, Zone::Hand);

    // The cycling ability is not available from the battlefield. Pay the {R} part of the cost
    // beforehand so the rejection can only come from the authored hand zone, not from payment.
    let mut live = engine(1_129_952, &[], &[]);
    let on_battlefield = cast_card(
        &mut live,
        "viashino_sandsprinter",
        ManaGift {
            r: 2,
            c: 1,
            ..Default::default()
        },
    );
    give_mana(
        &mut live,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    assert!(
        live.apply_scenario_command(
            0,
            &zone_ability(&live, on_battlefield, AbilitySourceZone::Battlefield, 0),
        )
        .is_err(),
        "the printed source zone is the hand"
    );
    assert_eq!(
        pool(&live, 0),
        (0, 0, 0, 1, 0, 0),
        "the rejected battlefield activation spends no red mana"
    );
    assert_eq!(
        live.state.objects[&on_battlefield].zone,
        Zone::Battlefield,
        "a rejected activation preserves the permanent"
    );
}
