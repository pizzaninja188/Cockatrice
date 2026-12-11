//! Actual-card scenarios for the queue-v128 three-family batch.
//!
//! * `q128-01-mana-ability-cohort`: Heart Warden, Maraleaf Pixie, Salvaged Manaworker,
//!   Worn Powerstone;
//! * `q128-02-flying-pump`: Battlefield Percher, Mistwalker, Thunder Wall;
//! * `q128-03-menace-riders`: Insolent Neonate, The Mary Janes, Unwilling Ingredient.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 106.1a/106.4, 107.4, 118.3, 121.1, 302.6, 508.1, 509.1a-b, 601.2f, 602.1/602.2, 602.5b,
//! 605.1a/605.3a-b, 608.2b, 611.2a/611.2c, 613.4c, 614.1d, 702.9a-b, 702.73a and 702.111.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{EngineError, GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, RuledCommand, RuledEventBatch,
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

fn activate_mana_option(
    e: &mut GameEngine,
    player: i32,
    source: u32,
    ability_index: u32,
    option: u32,
) -> Result<RuledEventBatch, EngineError> {
    let mut command = activate_ability_for(e, source, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.mana_option_index = option;
    e.apply_scenario_command(player, &command)
}

fn activate_with_discard(
    e: &mut GameEngine,
    player: i32,
    source: u32,
    ability_index: u32,
    hand_index: usize,
) -> Result<RuledEventBatch, EngineError> {
    let mut command = activate_ability_for(e, source, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.cost_selections = vec![hand_cost_selection(0, hand_index as u32)];
    e.apply_scenario_command(player, &command)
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

fn attack_to_blockers(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
}

// ============================================================================
// q128-01-mana-ability-cohort
// ============================================================================

#[test]
fn q128_mana_cohort_cards_cast_with_exact_printed_characteristics() {
    struct ManaCase {
        card: &'static str,
        mana: ManaGift,
        body: Option<(u32, u32)>,
    }
    let cases = [
        ManaCase {
            card: "heart_warden",
            mana: ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            body: Some((1, 1)),
        },
        ManaCase {
            card: "maraleaf_pixie",
            mana: ManaGift {
                g: 1,
                u: 1,
                ..Default::default()
            },
            body: Some((2, 2)),
        },
        ManaCase {
            card: "salvaged_manaworker",
            mana: ManaGift {
                c: 2,
                ..Default::default()
            },
            body: Some((1, 3)),
        },
        ManaCase {
            card: "worn_powerstone",
            mana: ManaGift {
                c: 3,
                ..Default::default()
            },
            body: None,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(1_128_000 + index as u64, &[], &[]);
        let object = cast_card(&mut e, case.card, case.mana);
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            case.body.map_or((None, None), |(power, toughness)| (
                Some(power),
                Some(toughness)
            )),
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
fn q128_mana_cohort_canary_simplest_worn_powerstone_enters_tapped_and_adds_two_colorless() {
    let mut e = engine(1_128_100, &[], &[]);
    let stone = cast_card(
        &mut e,
        "worn_powerstone",
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    assert!(
        e.state.objects[&stone].tapped,
        "CR 614.1d: Worn Powerstone enters tapped"
    );
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::Main1);

    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, stone, 0, vec![]))
            .is_err(),
        "a tapped artifact cannot pay {{T}}"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));

    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    end_active_turn(&mut e, 1);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 0);
    assert!(
        !e.state.objects[&stone].tapped,
        "CR 502.3: it untaps during its controller's untap step"
    );

    e.apply_scenario_command(0, &activate_ability_for(&e, stone, 0, vec![]))
        .expect("tap for {C}{C}");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 2),
        "CR 106.1b: exactly two colorless mana"
    );
    assert!(e.state.objects[&stone].tapped, "the tap is the cost");
    assert!(
        e.state.stack.is_empty(),
        "CR 605.3b: a mana ability does not use the stack"
    );
}

#[test]
fn q128_mana_cohort_heart_warden_adds_green_and_sacrifices_for_a_card() {
    let mut e = engine(1_128_200, &[], &[]);
    let warden = inject_permanent_on_battlefield(&mut e, 0, "heart_warden");
    e.state
        .objects
        .get_mut(&warden)
        .expect("warden")
        .summoning_sick = false;

    e.apply_scenario_command(0, &activate_ability_for(&e, warden, 0, vec![]))
        .expect("tap for {G}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 0));
    assert!(e.state.objects[&warden].tapped);
    assert!(
        e.state.stack.is_empty(),
        "mana ability does not use the stack"
    );
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, warden, 0, vec![]))
            .is_err(),
        "the same tapped Elf cannot produce a second green"
    );

    let rejected = e.apply_scenario_command(0, &activate_ability_for(&e, warden, 1, vec![]));
    assert!(
        rejected.is_err(),
        "without two mana the sacrifice ability cannot be activated"
    );
    assert_eq!(
        e.state.objects[&warden].zone,
        Zone::Battlefield,
        "a rejected activation does not sacrifice the source"
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    e.apply_scenario_command(0, &activate_ability_for(&e, warden, 1, vec![]))
        .expect("{{2}}, sacrifice: draw a card");
    assert_eq!(
        e.state.objects[&warden].zone,
        Zone::Graveyard,
        "CR 701.21a: the source is sacrificed as the cost"
    );
    let (w, u, b, r, g, c) = pool(&e, 0);
    assert_eq!(
        (w, u, b, r),
        (0, 0, 0, 0),
        "only green/colorless may remain"
    );
    assert_eq!(g + c, 1, "exactly two generic mana were paid");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "CR 121.1: the controller draws one card"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "the draw comes from the controller's library"
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        opponent_hand_before,
        "the draw is controller-scoped"
    );
}

#[test]
fn q128_mana_cohort_maraleaf_pixie_offers_green_or_blue_and_flies() {
    for (option, expected) in [(0u32, (0, 0, 0, 0, 1, 0)), (1u32, (0, 1, 0, 0, 0, 0))] {
        let mut e = engine(1_128_300 + u64::from(option), &[], &[]);
        let pixie = inject_permanent_on_battlefield(&mut e, 0, "maraleaf_pixie");
        assert!(
            e.effective_has_keyword(pixie, Keyword::Flying),
            "printed flying"
        );
        assert_eq!(
            (e.effective_power(pixie), e.effective_toughness(pixie)),
            (Some(2), Some(2))
        );
        if option == 0 {
            e.state
                .objects
                .get_mut(&pixie)
                .expect("pixie")
                .summoning_sick = true;
            assert!(
                activate_mana_option(&mut e, 0, pixie, 0, option).is_err(),
                "CR 302.6: a summoning-sick creature cannot pay {{T}}"
            );
            e.state
                .objects
                .get_mut(&pixie)
                .expect("pixie")
                .summoning_sick = false;
        }
        activate_mana_option(&mut e, 0, pixie, 0, option).expect("tap for the chosen color");
        assert_eq!(pool(&e, 0), expected, "option {option}");
        assert!(e.state.objects[&pixie].tapped);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q128_mana_cohort_salvaged_manaworker_any_color_once_each_turn() {
    let mut e = engine(1_128_400, &[], &[]);
    let worker = inject_permanent_on_battlefield(&mut e, 0, "salvaged_manaworker");
    assert!(
        activate_mana_option(&mut e, 0, worker, 0, 2).is_err(),
        "without {{1}} the mana ability cannot be activated"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    activate_mana_option(&mut e, 0, worker, 0, 2).expect("one black mana");
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 0));
    assert!(
        !e.state.objects[&worker].tapped,
        "the printed ability has no tap cost"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        activate_mana_option(&mut e, 0, worker, 0, 4).is_err(),
        "CR 602.5b: activate only once each turn"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 1, 0, 0, 1),
        "the rejected second activation spends no mana"
    );

    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(
        e.state.active_player_id(),
        1,
        "opponent's turn resets the limit"
    );
    // Give player zero priority during the opponent's main phase.
    e.apply_scenario_command(1, &pass()).expect("active pass");
    assert_eq!(e.state.priority_player_id(), 0);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    activate_mana_option(&mut e, 0, worker, 0, 4).expect("one green mana on the next turn");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 0));
}

// ============================================================================
// q128-02-flying-pump
// ============================================================================

#[test]
fn q128_flying_pump_cards_cast_with_exact_printed_characteristics() {
    let cases = [
        (
            "battlefield_percher",
            ManaGift {
                b: 2,
                c: 3,
                ..Default::default()
            },
            2,
            2,
        ),
        (
            "mistwalker",
            ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            1,
            4,
        ),
        (
            "thunder_wall",
            ManaGift {
                u: 2,
                c: 1,
                ..Default::default()
            },
            0,
            2,
        ),
    ];
    for (index, (card, mana, power, toughness)) in cases.into_iter().enumerate() {
        let mut e = engine(1_128_500 + index as u64, &[], &[]);
        let object = cast_card(&mut e, card, mana);
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            (Some(power), Some(toughness)),
            "{card}: printed body"
        );
        assert!(
            e.effective_has_keyword(object, Keyword::Flying),
            "{card}: printed flying"
        );
    }
}

#[test]
fn q128_flying_pump_canary_simplest_thunder_wall_defends_and_pumps() {
    let mut e = engine(1_128_600, &[], &[]);
    let wall = cast_card(
        &mut e,
        "thunder_wall",
        ManaGift {
            u: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        e.effective_has_keyword(wall, Keyword::Defender),
        "printed defender"
    );
    assert!(
        e.effective_has_keyword(wall, Keyword::Flying),
        "printed flying"
    );
    // A second, non-defender creature keeps the declare-attackers step available.
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&wall).expect("wall").summoning_sick = false;
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    match e
        .apply_scenario_command(0, &declare_attackers(vec![wall]))
        .expect_err("CR 702.3b: a defender cannot attack")
    {
        EngineError::Illegal(reason) => assert!(
            reason.contains("defender"),
            "the rejection must be the Defender prohibition, not summoning sickness: {reason}"
        ),
        other => panic!("unexpected defender rejection: {other:?}"),
    }
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![bear]))
            .is_ok(),
        "the step still accepts a non-defender attacker"
    );

    let mut pump = engine(1_128_601, &[], &[]);
    let wall = inject_permanent_on_battlefield(&mut pump, 0, "thunder_wall");
    give_mana(
        &mut pump,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut pump, 0, wall, 0, vec![]).expect("activate {{U}}");
    assert_eq!(pool(&pump, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut pump);
    assert_eq!(
        (pump.effective_power(wall), pump.effective_toughness(wall)),
        (Some(1), Some(3)),
        "printed +1/+1"
    );
    end_active_turn(&mut pump, 0);
    assert_eq!(
        (pump.effective_power(wall), pump.effective_toughness(wall)),
        (Some(0), Some(2)),
        "CR 514.2: the pump expires at cleanup"
    );
}

#[test]
fn q128_flying_pump_battlefield_percher_blocks_only_flyers_and_pumps() {
    // A ground attacker cannot be blocked by the Percher.
    let mut ground = engine(1_128_700, &[], &["battlefield_percher"]);
    let percher = move_ready_to_battlefield(&mut ground, 1, "battlefield_percher");
    let bear = inject_creature_on_battlefield(&mut ground, 0, "grizzly_bears");
    attack_to_blockers(&mut ground, bear);
    assert!(
        ground
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: bear,
                    blocker_id: percher,
                }]),
            )
            .is_err(),
        "CR 509.1b: the Percher may block only creatures with flying"
    );

    // A flying attacker can be blocked.
    let mut flying = engine(1_128_701, &[], &["battlefield_percher"]);
    let percher = move_ready_to_battlefield(&mut flying, 1, "battlefield_percher");
    let crow = inject_creature_on_battlefield(&mut flying, 0, "storm_crow");
    attack_to_blockers(&mut flying, crow);
    flying
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: crow,
                blocker_id: percher,
            }]),
        )
        .expect("a flying creature is a legal attacker for the restriction");

    // The activation is the printed {1}{B} +1/+1 pump.
    let mut pump = engine(1_128_702, &["battlefield_percher"], &[]);
    let percher = move_ready_to_battlefield(&mut pump, 0, "battlefield_percher");
    give_mana(
        &mut pump,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut pump, 0, percher, 0, vec![]).expect("activate {{1}}{{B}}");
    assert_eq!(pool(&pump, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut pump);
    assert_eq!(
        (
            pump.effective_power(percher),
            pump.effective_toughness(percher)
        ),
        (Some(3), Some(3))
    );
}

#[test]
fn q128_flying_pump_mistwalker_changes_every_creature_type_and_pumps() {
    let mut e = engine(1_128_800, &["mistwalker"], &[]);
    let in_hand = inject_card_into_hand(&mut e, 0, "mistwalker");
    let in_hand_characteristics = e.characteristics(in_hand).expect("hand characteristics");
    assert!(
        in_hand_characteristics.has_type("Elf"),
        "CR 702.73a: changeling works in every zone"
    );
    assert!(in_hand_characteristics.has_type("Sliver"));
    assert_eq!(
        (
            in_hand_characteristics.power,
            in_hand_characteristics.toughness
        ),
        (Some(1), Some(4)),
        "the printed body is unchanged"
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&e, 0, "mistwalker");
    semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    let walker = battlefield_object_for_card(&e, 0, "mistwalker");
    let live = e
        .characteristics(walker)
        .expect("battlefield characteristics");
    assert!(live.has_type("Elf"));
    assert!(live.has_type("Sliver"));
    assert!(live.has_type("Dwarf"));
    assert!(e.effective_has_keyword(walker, Keyword::Flying));

    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, walker, 0, vec![]).expect("activate {{1}}{{U}}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(walker), e.effective_toughness(walker)),
        (Some(2), Some(3)),
        "printed +1/-1"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(walker), e.effective_toughness(walker)),
        (Some(1), Some(4)),
        "CR 514.2: both changes expire"
    );
}

#[test]
fn q128_flying_pump_cards_reject_the_wrong_mana_without_partial_effects() {
    let cases = [
        (
            "battlefield_percher",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "mistwalker",
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "thunder_wall",
            ManaGift {
                b: 1,
                ..Default::default()
            },
        ),
    ];
    for (index, (card, wrong_mana)) in cases.into_iter().enumerate() {
        let mut e = engine(1_128_900 + index as u64, &[], &[]);
        let object = inject_permanent_on_battlefield(&mut e, 0, card);
        give_mana(&mut e, 0, wrong_mana);
        let before = pool(&e, 0);
        assert!(
            apply_ability(&mut e, 0, object, 0, vec![]).is_err(),
            "{card}: the printed colored atom is mandatory"
        );
        assert_eq!(
            pool(&e, 0),
            before,
            "{card}: a rejected activation spends no mana"
        );
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            match card {
                "battlefield_percher" => (Some(2), Some(2)),
                "mistwalker" => (Some(1), Some(4)),
                "thunder_wall" => (Some(0), Some(2)),
                _ => unreachable!(),
            },
            "{card}: no partial pump"
        );
    }
}

// ============================================================================
// q128-03-menace-riders
// ============================================================================

#[test]
fn q128_menace_riders_cards_cast_with_exact_printed_characteristics() {
    let cases = [
        (
            "insolent_neonate",
            ManaGift {
                r: 1,
                ..Default::default()
            },
            1,
            1,
        ),
        (
            "the_mary_janes",
            ManaGift {
                r: 1,
                c: 3,
                ..Default::default()
            },
            3,
            3,
        ),
        (
            "unwilling_ingredient",
            ManaGift {
                b: 1,
                ..Default::default()
            },
            1,
            1,
        ),
    ];
    for (index, (card, mana, power, toughness)) in cases.into_iter().enumerate() {
        let mut e = engine(1_128_950 + index as u64, &[], &[]);
        let object = cast_card(&mut e, card, mana);
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            (Some(power), Some(toughness)),
            "{card}: printed body"
        );
        assert!(
            e.effective_has_keyword(object, Keyword::Menace),
            "{card}: printed menace"
        );
    }
}

#[test]
fn q128_menace_riders_canary_simplest_insolent_neonate_discards_sacrifices_and_draws() {
    let mut e = engine(1_129_000, &[], &[]);
    let neonate = cast_card(
        &mut e,
        "insolent_neonate",
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    e.state.players[0].hand.clear();
    assert!(
        e.apply_scenario_command(0, &activate_ability_for(&e, neonate, 0, vec![]))
            .is_err(),
        "the discard is a mandatory activation cost"
    );
    assert_eq!(e.state.objects[&neonate].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].graveyard.len(), 0);

    let spare = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    let spare_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    activate_with_discard(&mut e, 0, neonate, 0, spare_slot)
        .expect("discard a card, sacrifice the Neonate: draw");
    assert_eq!(
        e.state.objects[&neonate].zone,
        Zone::Graveyard,
        "the Neonate is sacrificed as the cost"
    );
    assert_eq!(
        e.state.objects[&spare].zone,
        Zone::Graveyard,
        "the discarded card is in the graveyard before resolution"
    );
    assert_eq!(e.state.players[0].hand.len(), hand_before - 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "draw one after discarding one"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "the draw comes from the controller's library"
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        opponent_hand_before,
        "the opponent's hand is unchanged"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library_before,
        "the opponent's library is unchanged"
    );
}

#[test]
fn q128_menace_riders_the_mary_janes_reduces_by_declared_attackers() {
    // Zero attackers: the full {3}{R}.
    let mut none = engine(1_129_100, &[], &[]);
    inject_card_into_hand(&mut none, 0, "the_mary_janes");
    assert_eq!(
        hand_action_reduction(&mut none, 0, "the_mary_janes"),
        0,
        "no creature attacked this turn"
    );

    // Three attackers: the generic three falls to zero, leaving {R}.
    let mut three = engine(1_129_101, &[], &[]);
    let attackers: Vec<u32> = (0..3)
        .map(|_| inject_creature_on_battlefield(&mut three, 0, "grizzly_bears"))
        .collect();
    three
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut three);
    assert_eq!(
        three.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    three
        .apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare three attackers");
    advance_to_main2(&mut three);
    inject_card_into_hand(&mut three, 0, "the_mary_janes");
    assert_eq!(
        hand_action_reduction(&mut three, 0, "the_mary_janes"),
        3,
        "CR 601.2f: one generic per declared attacker"
    );
    give_mana(
        &mut three,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&three, 0, "the_mary_janes");
    semantic::accepted(&mut three, 0, &cast_spell(slot, vec![]));
    assert_eq!(
        pool(&three, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed red pip is not reduced"
    );
    resolve_entire_stack_two_player(&mut three);
    battlefield_object_for_card(&three, 0, "the_mary_janes");

    // Five attackers cannot reduce the generic cost below zero.
    let mut five = engine(1_129_102, &[], &[]);
    let attackers: Vec<u32> = (0..5)
        .map(|_| inject_creature_on_battlefield(&mut five, 0, "grizzly_bears"))
        .collect();
    five.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut five);
    assert_eq!(
        five.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    five.apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare five attackers");
    advance_to_main2(&mut five);
    inject_card_into_hand(&mut five, 0, "the_mary_janes");
    assert_eq!(
        hand_action_reduction(&mut five, 0, "the_mary_janes"),
        5,
        "the announced reduction counts every declared attacker"
    );
    give_mana(
        &mut five,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&five, 0, "the_mary_janes");
    semantic::accepted(&mut five, 0, &cast_spell(slot, vec![]));
    assert_eq!(
        pool(&five, 0),
        (0, 0, 0, 0, 0, 0),
        "the generic floor is zero and the red pip remains"
    );
}

#[test]
fn q128_menace_riders_unwilling_ingredient_activates_from_the_graveyard() {
    let mut e = engine(1_129_200, &[], &[]);
    let ingredient = inject_graveyard_card(&mut e, 0, "unwilling_ingredient");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand = e.state.players[1].hand.len();
    let opponent_library = e.state.players[1].library.len();

    e.apply_scenario_command(
        0,
        &zone_ability(&e, ingredient, AbilitySourceZone::Graveyard, 0),
    )
    .expect("activate the graveyard ability");
    assert_eq!(
        e.state.objects[&ingredient].zone,
        Zone::Exile,
        "CR 701.13: exile-self is paid on activation"
    );
    assert!(!e.state.players[0].graveyard.contains(&ingredient));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    pass_both_players(&mut e);
    assert_eq!(e.state.players[0].life, 19, "CR 119.3: lose one life");
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        opponent_hand,
        "the draw is controller-scoped"
    );
    assert_eq!(e.state.players[1].library.len(), opponent_library);
    assert_eq!(e.state.players[1].life, 20);

    // The ability is not available from the battlefield.
    let mut on_battlefield = engine(1_129_201, &["unwilling_ingredient"], &[]);
    let live = move_ready_to_battlefield(&mut on_battlefield, 0, "unwilling_ingredient");
    assert!(
        on_battlefield
            .apply_scenario_command(
                0,
                &zone_ability(&on_battlefield, live, AbilitySourceZone::Battlefield, 0),
            )
            .is_err(),
        "the printed source zone is the graveyard"
    );
    assert_eq!(
        on_battlefield.state.objects[&live].zone,
        Zone::Battlefield,
        "a rejected activation preserves the permanent"
    );
}

#[test]
fn q128_menace_riders_each_card_requires_two_blockers() {
    for (index, card) in ["insolent_neonate", "the_mary_janes", "unwilling_ingredient"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(1_129_300 + index as u64, &[card], &[]);
        let menace = move_ready_to_battlefield(&mut e, 0, card);
        let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        attack_to_blockers(&mut e, menace);
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: menace,
                    blocker_id: first,
                }]),
            )
            .is_err(),
            "{card}: CR 702.111b requires two or more blockers"
        );
        assert!(
            !e.state.combat.as_ref().expect("combat").blockers_declared,
            "{card}: the rejected block leaves blockers undeclared"
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![
                BlockPair {
                    attacker_id: menace,
                    blocker_id: first,
                },
                BlockPair {
                    attacker_id: menace,
                    blocker_id: second,
                },
            ]),
        )
        .expect("two blockers satisfy menace");
    }
}
