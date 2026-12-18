//! Issue #319: Saddle and the saddled designation, the CR 603.2 trigger-event "while" condition,
//! and the first complete Mount cards. Issue #468: Brazen Blademaster's "while you control two or
//! more artifacts" uses the same event-time condition.
//!
//! Governing rules (CR 2026-11-06): 702.171a (saddle N is a sorcery-speed activated ability whose
//! cost taps any number of other untapped creatures you control with total power N or greater),
//! 702.171b (saddled lasts until end of turn or until the permanent leaves the battlefield and is
//! not copiable), 514.2 (cleanup), 400.7 (a new object), 508.1m/603.2 (attack triggers) and 603.4
//! (the contrasting intervening-if). Rulings 2024-04-12: an "attacks while saddled" ability
//! triggers only if the creature was saddled when declared as an attacker; a saddled Mount may be
//! saddled again; a copy of a saddled Mount is not saddled. Brazen Blademaster ruling 2023-11-10:
//! the artifact count does not matter as the ability resolves.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::PermanentDesignation;
use tricerules_cards::Keyword;
use tricerules_core::TurnStep;
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, dev_command, ruled_command::Cmd, ChoiceKind, ChooseTriggerTarget,
    CostChoiceKind, CostObjectRef, CostObjectRefs, CostSelection, DevCommand, DevMoveCard, DevZone,
    RuledCommand, TargetRef, TargetRefKind,
};

const SADDLED: PermanentDesignation = PermanentDesignation::Saddled;

fn new_engine(seed: u64, cards: &[&str]) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("plains", cards), deck_with("forest", &[])]),
        true,
    )
    .expect("the Saddle cohort is registered");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn generation(engine: &GameEngine, object_id: u32) -> u64 {
    engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

fn saddled(engine: &GameEngine, object_id: u32) -> bool {
    engine.state.has_designation(object_id, SADDLED)
}

fn tap_selection(engine: &GameEngine, objects: &[u32]) -> CostSelection {
    CostSelection {
        cost_index: 0,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: objects
                .iter()
                .map(|object_id| CostObjectRef {
                    object_id: *object_id,
                    zone_change_generation: generation(engine, *object_id),
                })
                .collect(),
        })),
    }
}

/// Activate `mount`'s saddle ability (its only or last activated ability) by tapping `saddlers`.
fn activate_saddle(engine: &GameEngine, mount: u32, saddlers: &[u32]) -> RuledCommand {
    let index = u32::try_from(
        tricerules_cards::registry::global()
            .get(&engine.state.objects[&mount].card_id)
            .expect("registered mount")
            .primary_face()
            .activated_abilities
            .iter()
            .position(|ability| ability.ability_id.as_str() == "saddle")
            .expect("a saddle ability"),
    )
    .unwrap();
    let mut command =
        activate_ability_with_costs(mount, index, vec![], vec![tap_selection(engine, saddlers)]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(engine, mount);
    command
}

/// Activate Guidelight Matrix's ability `index` with one target and its mana already floating.
fn activate_matrix(engine: &GameEngine, matrix: u32, index: u32, target: u32) -> RuledCommand {
    let mut command = activate_ability_with_costs(matrix, index, target_object(target), vec![]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(engine, matrix);
    command
}

fn bears(engine: &mut GameEngine, count: usize) -> Vec<u32> {
    (0..count)
        .map(|_| inject_permanent_on_battlefield(engine, 0, "grizzly_bears"))
        .collect()
}

/// Saddle `mount` with enough 2/2 Grizzly Bears and resolve the ability.
fn saddle_with_bears(engine: &mut GameEngine, mount: u32, total_power: u32) -> Vec<u32> {
    let saddlers = bears(engine, total_power.div_ceil(2) as usize);
    engine
        .apply_scenario_command(0, &activate_saddle(engine, mount, &saddlers))
        .expect("pay the saddle cost");
    resolve_entire_stack_two_player(engine);
    assert!(saddled(engine, mount), "the saddle ability resolved");
    saddlers
}

fn advance_to_declare_attackers(engine: &mut GameEngine) {
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    for _ in 0..engine.state.players.len() {
        if engine.state.turn_step == TurnStep::DeclareAttackers {
            return;
        }
        let player = engine.state.priority_player_id();
        engine
            .apply_scenario_command(player, &pass())
            .expect("pass in beginning of combat");
    }
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
}

/// Put `card` onto P0's battlefield, saddle it when `saddle_power` is given, and declare it as the
/// lone attacker. Its attack trigger, if any, is pending or on the stack afterward.
fn attack_with(seed: u64, card: &str, saddle_power: Option<u32>) -> (GameEngine, u32) {
    let mut engine = new_engine(seed, &[card]);
    let mount = relocate_to_battlefield(&mut engine, 0, card, false);
    if let Some(power) = saddle_power {
        saddle_with_bears(&mut engine, mount, power);
    }
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![mount]))
        .expect("declare the attacker");
    answer_trigger_order_in_engine_order(&mut engine);
    (engine, mount)
}

fn attack_triggers_on_stack(engine: &GameEngine, source: u32) -> usize {
    engine
        .state
        .stack
        .iter()
        .filter(|item| item.is_triggered && item.source_permanent_id == Some(source))
        .count()
        + engine
            .state
            .pending_triggers
            .iter()
            .filter(|pending| pending.source_permanent_id == source)
            .count()
}

fn choose_trigger_target(target: TargetRef) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![target],
        })),
    }
}

fn move_to_graveyard(engine: &mut GameEngine, card_name: &str) {
    engine.enable_dev_commands();
    engine
        .apply_scenario_command(
            engine.state.priority_player_id(),
            &RuledCommand {
                cmd: Some(Cmd::DevCommand(DevCommand {
                    target_player_id: 0,
                    dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                        card_name: card_name.into(),
                        zone: DevZone::Graveyard as i32,
                        ready: false,
                    })),
                })),
            },
        )
        .expect("move the permanent to its owner's graveyard");
}

fn pt(engine: &GameEngine, object_id: u32) -> (Option<u32>, Option<u32>) {
    (
        engine.effective_power(object_id),
        engine.effective_toughness(object_id),
    )
}

fn has_keyword(engine: &GameEngine, object_id: u32, keyword: Keyword) -> bool {
    engine
        .characteristics(object_id)
        .is_some_and(|characteristics| characteristics.has_keyword(keyword))
}

// ---------------------------------------------------------------------------
// The saddle ability and the saddled designation
// ---------------------------------------------------------------------------

#[test]
fn issue_319_saddle_taps_other_creatures_with_enough_total_power_and_saddles_on_resolution() {
    let mut engine = new_engine(319_001, &["brightfield_glider"]);
    let glider = relocate_to_battlefield(&mut engine, 0, "brightfield_glider", false);
    let saddlers = bears(&mut engine, 2);
    for &bear in &saddlers {
        engine.state.objects.get_mut(&bear).unwrap().summoning_sick = true;
    }

    let legal = engine.initial_response_batch();
    // The cost-choice key packs (source id << 32) | ability index; saddle is ability 0.
    let key = u64::from(glider) << 32;
    let choices = &legal.legal_by_player[&0].cost_choices_by_ability[&key];
    let tap = &choices.choices[0];
    assert_eq!(tap.kind(), CostChoiceKind::Tap);
    assert_eq!(tap.aggregate_minimum.as_ref().unwrap().minimum, 3);
    assert!(
        !tap.candidate_ids.contains(&glider),
        "a Mount never saddles itself"
    );

    // One 2/2 has total power 2, short of Saddle 3: nothing is paid.
    assert!(engine
        .apply_scenario_command(0, &activate_saddle(&engine, glider, &saddlers[..1]))
        .is_err());
    assert!(!engine.state.objects[&saddlers[0]].tapped);
    assert!(engine.state.stack.is_empty());

    // Summoning-sick creatures may pay: the cost has no {T} symbol (CR 302.6).
    engine
        .apply_scenario_command(0, &activate_saddle(&engine, glider, &saddlers))
        .expect("two 2/2s pay Saddle 3");
    assert!(saddlers
        .iter()
        .all(|bear| engine.state.objects[bear].tapped));
    assert!(!engine.state.objects[&glider].tapped);
    assert!(
        !saddled(&engine, glider),
        "the Mount becomes saddled only as the ability resolves"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(saddled(&engine, glider));

    // A saddled Mount may be saddled again (2024-04-12 ruling); it simply stays saddled.
    let more = bears(&mut engine, 2);
    engine
        .apply_scenario_command(0, &activate_saddle(&engine, glider, &more))
        .expect("saddle an already saddled Mount");
    resolve_entire_stack_two_player(&mut engine);
    assert!(saddled(&engine, glider));

    // CR 702.171b / 514.2: the designation ends with the turn.
    end_active_turn(&mut engine, 0);
    assert!(!saddled(&engine, glider));
}

#[test]
fn issue_319_saddle_is_activated_only_as_a_sorcery() {
    let mut engine = new_engine(319_002, &["gilded_ghoda", "lightning_bolt"]);
    let ghoda = relocate_to_battlefield(&mut engine, 0, "gilded_ghoda", false);
    let saddlers = bears(&mut engine, 1);

    // Not while a spell is on the stack.
    relocate_to_hand(&mut engine, 0, "lightning_bolt");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "lightning_bolt");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Lightning Bolt");
    assert!(engine
        .apply_scenario_command(0, &activate_saddle(&engine, ghoda, &saddlers))
        .is_err());
    assert!(!engine.state.objects[&saddlers[0]].tapped);
    resolve_entire_stack_two_player(&mut engine);

    // Not during combat.
    advance_to_declare_attackers(&mut engine);
    assert!(engine
        .apply_scenario_command(0, &activate_saddle(&engine, ghoda, &saddlers))
        .is_err());
    assert!(!engine.state.objects[&saddlers[0]].tapped);
    assert!(!saddled(&engine, ghoda));
}

#[test]
fn issue_319_a_saddle_ability_does_not_saddle_a_new_object_and_leaving_ends_saddled() {
    let mut engine = new_engine(319_003, &["gilded_ghoda"]);
    let ghoda = relocate_to_battlefield(&mut engine, 0, "gilded_ghoda", false);
    let saddlers = bears(&mut engine, 1);
    engine
        .apply_scenario_command(0, &activate_saddle(&engine, ghoda, &saddlers))
        .expect("saddle before the Mount changes zones");
    move_to_graveyard(&mut engine, "Gilded Ghoda");
    resolve_entire_stack_two_player(&mut engine);
    let returned = move_ready_to_battlefield(&mut engine, 0, "gilded_ghoda");
    assert_eq!(returned, ghoda);
    assert!(
        !saddled(&engine, returned),
        "CR 400.7: the returned permanent is a new object"
    );

    // A saddled permanent that leaves the battlefield returns unsaddled.
    saddle_with_bears(&mut engine, returned, 1);
    move_to_graveyard(&mut engine, "Gilded Ghoda");
    let again = move_ready_to_battlefield(&mut engine, 0, "gilded_ghoda");
    assert!(!saddled(&engine, again));
}

#[test]
fn issue_319_a_copy_of_a_saddled_mount_is_not_saddled() {
    let mut engine = new_engine(319_004, &["alacrian_jaguar", "cackling_counterpart"]);
    let jaguar = relocate_to_battlefield(&mut engine, 0, "alacrian_jaguar", false);
    saddle_with_bears(&mut engine, jaguar, 1);
    relocate_to_hand(&mut engine, 0, "cackling_counterpart");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "cackling_counterpart");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(jaguar)))
        .expect("copy the saddled Jaguar");
    engine.apply_scenario_command(0, &pass()).unwrap();
    let copied = engine.apply_scenario_command(1, &pass()).unwrap();
    let token = token_created_events(&copied)[0].object_id;
    assert!(saddled(&engine, jaguar));
    assert!(
        !saddled(&engine, token),
        "CR 702.171b: being saddled is not a copiable value"
    );
}

// ---------------------------------------------------------------------------
// "Attacks while ..." is checked once, as the attacker is declared
// ---------------------------------------------------------------------------

#[test]
fn issue_319_attacks_while_saddled_triggers_only_for_a_saddled_attacker() {
    let (unsaddled, jaguar) = attack_with(319_010, "alacrian_jaguar", None);
    assert_eq!(attack_triggers_on_stack(&unsaddled, jaguar), 0);
    assert_eq!(pt(&unsaddled, jaguar), (Some(4), Some(4)));

    let (mut engine, jaguar) = attack_with(319_011, "alacrian_jaguar", Some(1));
    assert_eq!(attack_triggers_on_stack(&engine, jaguar), 1);
    assert!(
        has_keyword(&engine, jaguar, Keyword::Vigilance) && !engine.state.objects[&jaguar].tapped
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(pt(&engine, jaguar), (Some(6), Some(6)));
    end_active_turn_from_combat(&mut engine);
    assert_eq!(pt(&engine, jaguar), (Some(4), Some(4)));
    assert!(!saddled(&engine, jaguar));
}

#[test]
fn issue_468_brazen_blademaster_checks_its_artifacts_only_as_it_attacks() {
    // Two artifacts at declaration: the trigger resolves even after one is gone (2023-11-10).
    let mut engine = new_engine(468_001, &["brazen_blademaster", "ornithopter", "sol_ring"]);
    let blademaster = relocate_to_battlefield(&mut engine, 0, "brazen_blademaster", false);
    relocate_to_battlefield(&mut engine, 0, "ornithopter", false);
    relocate_to_battlefield(&mut engine, 0, "sol_ring", false);
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![blademaster]))
        .expect("declare Brazen Blademaster");
    answer_trigger_order_in_engine_order(&mut engine);
    assert_eq!(attack_triggers_on_stack(&engine, blademaster), 1);
    move_to_graveyard(&mut engine, "Sol Ring");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        pt(&engine, blademaster),
        (Some(4), Some(4)),
        "the while condition is not rechecked as the ability resolves"
    );

    // One artifact at declaration: it never triggers.
    let mut engine = new_engine(468_002, &["brazen_blademaster", "ornithopter"]);
    let blademaster = relocate_to_battlefield(&mut engine, 0, "brazen_blademaster", false);
    relocate_to_battlefield(&mut engine, 0, "ornithopter", false);
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![blademaster]))
        .expect("declare Brazen Blademaster");
    assert_eq!(attack_triggers_on_stack(&engine, blademaster), 0);
    assert_eq!(pt(&engine, blademaster), (Some(2), Some(3)));
}

/// From the declare-attackers step with no blockers, finish the turn through cleanup.
fn end_active_turn_from_combat(engine: &mut GameEngine) {
    while engine.state.turn_step != TurnStep::Main2 {
        resolve_entire_stack_two_player(engine);
        if engine.state.turn_step == TurnStep::Main2 {
            break;
        }
        pass_priority_round(engine);
    }
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main2 to end step");
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("end step to cleanup");
    resolve_cleanup_discards_if_any(engine);
    assert_eq!(engine.state.active_player_id(), 1);
}

// ---------------------------------------------------------------------------
// Actual cards
// ---------------------------------------------------------------------------

#[test]
fn issue_319_saddled_pump_cards_apply_their_printed_bonus_until_end_of_turn() {
    for (index, (card, saddle, base, pumped, keyword)) in [
        ("venomsac_lagac", 2, (2, 1), (2, 4), None),
        (
            "brightfield_glider",
            3,
            (1, 1),
            (2, 3),
            Some(Keyword::Flying),
        ),
        ("quilled_charger", 2, (4, 3), (5, 5), Some(Keyword::Menace)),
    ]
    .into_iter()
    .enumerate()
    {
        let (mut engine, mount) = attack_with(319_100 + index as u64, card, Some(saddle));
        assert_eq!(pt(&engine, mount), (Some(base.0), Some(base.1)), "{card}");
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            pt(&engine, mount),
            (Some(pumped.0), Some(pumped.1)),
            "{card}"
        );
        if let Some(keyword) = keyword {
            assert!(has_keyword(&engine, mount, keyword), "{card}");
        }
        end_active_turn_from_combat(&mut engine);
        assert_eq!(pt(&engine, mount), (Some(base.0), Some(base.1)), "{card}");
        if let Some(keyword) = keyword {
            assert!(!has_keyword(&engine, mount, keyword), "{card}");
        }
    }
}

#[test]
fn issue_319_saddled_token_cards_create_their_printed_token() {
    for (index, (card, saddle, token)) in [
        ("seraphic_steed", 4, "angel_w_3_3_flying"),
        ("bridled_bighorn", 2, "sheep_w_1_1"),
        ("gilded_ghoda", 1, "treasure"),
        ("autarch_mammoth", 5, "elephant_g_3_3"),
    ]
    .into_iter()
    .enumerate()
    {
        let (unsaddled, _) = attack_with(319_200 + index as u64, card, None);
        assert_eq!(
            battlefield_token_oids(&unsaddled, 0, token).len(),
            0,
            "{card}"
        );
        let (mut engine, _) = attack_with(319_210 + index as u64, card, Some(saddle));
        resolve_entire_stack_two_player(&mut engine);
        let created = battlefield_token_oids(&engine, 0, token);
        assert_eq!(created.len(), 1, "{card}");
        if token == "angel_w_3_3_flying" {
            assert_eq!(pt(&engine, created[0]), (Some(3), Some(3)));
            assert!(has_keyword(&engine, created[0], Keyword::Flying));
        }
        if token == "sheep_w_1_1" {
            assert_eq!(pt(&engine, created[0]), (Some(1), Some(1)));
        }
    }
}

#[test]
fn issue_319_autarch_mammoth_also_creates_an_elephant_as_it_enters() {
    let mut engine = new_engine(319_220, &["autarch_mammoth"]);
    move_ready_to_battlefield(&mut engine, 0, "autarch_mammoth");
    resolve_entire_stack_two_player(&mut engine);
    let elephants = battlefield_token_oids(&engine, 0, "elephant_g_3_3");
    assert_eq!(elephants.len(), 1);
    assert_eq!(pt(&engine, elephants[0]), (Some(3), Some(3)));
}

#[test]
fn issue_319_trained_arynx_gains_first_strike_then_scries_one() {
    let (mut engine, arynx) = attack_with(319_300, "trained_arynx", Some(2));
    let top = engine.state.players[0].library[0];
    let parked = pass_both_players_with_batch(&mut engine);
    assert!(has_keyword(&engine, arynx, Keyword::FirstStrike));
    let choice = find_resolution_choice(&parked).expect("scry 1 parks a choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, [top]);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![top]))
        .expect("bottom the scried card");
    assert_eq!(engine.state.players[0].library.back().copied(), Some(top));
}

#[test]
fn issue_319_drover_grizzly_gives_creatures_you_control_trample() {
    let mut engine = new_engine(319_310, &["drover_grizzly"]);
    let grizzly = relocate_to_battlefield(&mut engine, 0, "drover_grizzly", false);
    let saddlers = saddle_with_bears(&mut engine, grizzly, 1);
    let opposing = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![grizzly]))
        .expect("declare Drover Grizzly");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(has_keyword(&engine, grizzly, Keyword::Trample));
    assert!(has_keyword(&engine, saddlers[0], Keyword::Trample));
    assert!(!has_keyword(&engine, opposing, Keyword::Trample));
}

#[test]
fn issue_319_dracosaur_auxiliary_deals_two_damage_to_any_target() {
    let mut engine = new_engine(319_320, &["dracosaur_auxiliary"]);
    let dracosaur = relocate_to_battlefield(&mut engine, 0, "dracosaur_auxiliary", false);
    saddle_with_bears(&mut engine, dracosaur, 3);
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![dracosaur]))
        .expect("declare Dracosaur Auxiliary");
    assert_eq!(engine.state.pending_triggers.len(), 1);
    engine
        .apply_scenario_command(
            0,
            &choose_trigger_target(TargetRef {
                object_id: 1,
                kind: TargetRefKind::Player as i32,
                ..Default::default()
            }),
        )
        .expect("target the defending player");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].life, 18);
}

#[test]
fn issue_319_brightfield_mustang_untaps_and_gets_a_counter_while_still_attacking() {
    let (mut engine, mustang) = attack_with(319_330, "brightfield_mustang", Some(1));
    assert!(engine.state.objects[&mustang].tapped);
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.objects[&mustang].tapped);
    assert_eq!(pt(&engine, mustang), (Some(4), Some(4)));
    assert!(engine
        .state
        .combat
        .as_ref()
        .is_some_and(|combat| combat.attacking.contains(&mustang)));
}

#[test]
fn issue_319_unswerving_sloth_gains_indestructible_and_untaps_your_creatures() {
    let mut engine = new_engine(319_340, &["unswerving_sloth"]);
    let sloth = relocate_to_battlefield(&mut engine, 0, "unswerving_sloth", false);
    let saddlers = saddle_with_bears(&mut engine, sloth, 4);
    let opposing = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.state.objects.get_mut(&opposing).unwrap().tapped = true;
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![sloth]))
        .expect("declare Unswerving Sloth");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert!(has_keyword(&engine, sloth, Keyword::Indestructible));
    assert!(!engine.state.objects[&sloth].tapped);
    assert!(saddlers
        .iter()
        .all(|bear| !engine.state.objects[bear].tapped));
    assert!(
        engine.state.objects[&opposing].tapped,
        "only creatures you control untap"
    );
}

#[test]
fn issue_319_guidelight_matrix_saddles_a_target_mount_you_control_at_sorcery_speed() {
    let mut engine = new_engine(
        319_400,
        &["guidelight_matrix", "gilded_ghoda", "brute_suit"],
    );
    let matrix = move_ready_to_battlefield(&mut engine, 0, "guidelight_matrix");
    let library_before = engine.state.players[0].library.len();
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[0].library.len(),
        library_before - 1,
        "the entry trigger draws a card"
    );
    let ghoda = relocate_to_battlefield(&mut engine, 0, "gilded_ghoda", false);
    let opposing_bear = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    let own_bear = inject_permanent_on_battlefield(&mut engine, 0, "grizzly_bears");

    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    for illegal in [own_bear, opposing_bear] {
        assert!(
            engine
                .apply_scenario_command(0, &activate_matrix(&engine, matrix, 0, illegal))
                .is_err(),
            "only a Mount you control is a legal target"
        );
    }
    engine
        .apply_scenario_command(0, &activate_matrix(&engine, matrix, 0, ghoda))
        .expect("target Gilded Ghoda");
    assert!(engine.state.objects[&matrix].tapped);
    assert!(
        !engine.state.objects[&own_bear].tapped,
        "no saddle cost is paid"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(saddled(&engine, ghoda));

    // The saddled Ghoda's attack trigger sees the designation.
    advance_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![ghoda]))
        .expect("declare Gilded Ghoda");
    answer_trigger_order_in_engine_order(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(battlefield_token_oids(&engine, 0, "treasure").len(), 1);
}

#[test]
fn issue_319_guidelight_matrix_makes_a_target_vehicle_an_artifact_creature() {
    let mut engine = new_engine(319_401, &["guidelight_matrix", "brute_suit"]);
    let matrix = relocate_to_battlefield(&mut engine, 0, "guidelight_matrix", false);
    let suit = relocate_to_battlefield(&mut engine, 0, "brute_suit", false);
    assert!(!engine.characteristics(suit).unwrap().is_creature());
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &activate_matrix(&engine, matrix, 1, suit))
        .expect("target Brute Suit");
    resolve_entire_stack_two_player(&mut engine);
    let animated = engine.characteristics(suit).unwrap();
    assert!(animated.is_creature() && animated.has_type("Artifact"));
    assert_eq!(pt(&engine, suit), (Some(4), Some(3)));
    assert!(!saddled(&engine, suit));
    end_active_turn(&mut engine, 0);
    assert!(!engine.characteristics(suit).unwrap().is_creature());
}
