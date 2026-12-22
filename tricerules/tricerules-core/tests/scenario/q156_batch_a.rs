//! Actual-card scenarios for the queue-v156 reuse cohort.
//!
//! Equipment entry-attach, upkeep self-life/damage, and tap-or-untap cards. Expectations are
//! printed Oracle values or Comprehensive Rules consequences, never values read back from the
//! definitions under test.
//!
//! CR 301.5/702.6 (Equipment and equip), 603.6a (entry trigger), 701.3 (attach), 613.4c
//! (attached P/T), 613.1f/702.7/702.9/702.20 (keyword grants), 702.8a (flash), 503.1 (upkeep),
//! 603.2 (triggered abilities), 119.3 (life loss), 120.3 (damage), 121.1 (draw), 701.26
//! (tap/untap), 115.1/601.2c (targets), 602.2b/601.2h (activation costs) and 608.2b (stale sole
//! target).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand, TargetRef,
};

fn target(object_id: u32) -> Vec<TargetRef> {
    target_object(object_id)
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target(object_id),
        })),
    }
}

fn main1_engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", own),
        deck_with("island", opposing),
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

fn three_player_engine(seed: u64, own: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", &[]),
        deck_with("forest", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn cast_equipment_and_attach(e: &mut GameEngine, card: &str, mana: ManaGift, creature: u32) -> u32 {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the Equipment");
    pass_both_players(e);
    e.apply_scenario_command(0, &choose_trigger_target(creature))
        .expect("choose the entry attachment target");
    pass_both_players(e);
    assert!(e.state.stack.is_empty(), "{card}: entry trigger resolved");
    battlefield_object_for_card(e, 0, card)
}

// ── Equipment entry attach ────────────────────────────────────────────────

#[test]
fn q156_equipment_canary_simplest_scavenged_blade_attaches_and_pumps() {
    let mut e = main1_engine(156_010_001, &[], &[]);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blade = cast_equipment_and_attach(
        &mut e,
        "scavenged_blade",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        bears,
    );

    assert_eq!(
        e.state.objects[&blade].attached_to,
        Some(AttachmentRecipient::Object(bears)),
        "the entry trigger attaches to the chosen creature"
    );
    assert_eq!(e.effective_power(bears), Some(4), "+2/+0");
    assert_eq!(e.effective_toughness(bears), Some(2), "+2/+0");
    assert!(!e.effective_has_keyword(bears, Keyword::Flying));
    assert_eq!(e.state.objects[&blade].zone, Zone::Battlefield);
}

#[test]
fn q156_equipment_canary_hardest_shining_armor_requires_a_knight_and_grants_vigilance() {
    let mut e = main1_engine(156_010_002, &[], &[]);
    let knight = inject_creature_on_battlefield(&mut e, 0, "white_knight");
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "shining_armor");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "shining_armor");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Shining Armor");
    pass_both_players(&mut e);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(bears))
            .is_err(),
        "a non-Knight is not a legal entry-attach target"
    );
    e.apply_scenario_command(0, &choose_trigger_target(knight))
        .expect("choose the Knight");
    pass_both_players(&mut e);

    let armor = battlefield_object_for_card(&e, 0, "shining_armor");
    assert_eq!(
        e.state.objects[&armor].attached_to,
        Some(AttachmentRecipient::Object(knight))
    );
    assert_eq!(e.effective_power(knight), Some(2), "no power bonus");
    assert_eq!(e.effective_toughness(knight), Some(4), "+0/+2");
    assert!(e.effective_has_keyword(knight, Keyword::Vigilance));
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().white,
        0,
        "the printed {{1}}{{W}} was spent"
    );
}

#[test]
fn q156_equipment_cards_apply_the_exact_printed_modifier_then_move_on_equip() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
        equip: ManaGift,
        creature: &'static str,
        delta_power: i32,
        delta_toughness: i32,
        keywords: &'static [Keyword],
    }
    let cases = [
        Case {
            id: "scavenged_blade",
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            equip: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            creature: "grizzly_bears",
            delta_power: 2,
            delta_toughness: 0,
            keywords: &[],
        },
        Case {
            id: "pirates_cutlass",
            mana: ManaGift {
                c: 3,
                ..Default::default()
            },
            equip: ManaGift {
                c: 2,
                ..Default::default()
            },
            creature: "brazen_freebooter",
            delta_power: 2,
            delta_toughness: 1,
            keywords: &[],
        },
        Case {
            id: "rosethorn_halberd",
            mana: ManaGift {
                g: 1,
                ..Default::default()
            },
            equip: ManaGift {
                c: 5,
                ..Default::default()
            },
            creature: "grizzly_bears",
            delta_power: 2,
            delta_toughness: 1,
            keywords: &[],
        },
        Case {
            id: "maul_of_the_skyclaves",
            mana: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            equip: ManaGift {
                w: 2,
                c: 2,
                ..Default::default()
            },
            creature: "grizzly_bears",
            delta_power: 2,
            delta_toughness: 2,
            keywords: &[Keyword::Flying, Keyword::FirstStrike],
        },
        Case {
            id: "shining_armor",
            mana: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            equip: ManaGift {
                c: 3,
                ..Default::default()
            },
            creature: "white_knight",
            delta_power: 0,
            delta_toughness: 2,
            keywords: &[Keyword::Vigilance],
        },
    ];

    for (index, case) in cases.iter().enumerate() {
        let mut e = main1_engine(156_011_000 + index as u64, &[], &[]);
        let creature = inject_creature_on_battlefield(&mut e, 0, case.creature);
        let base_power = e.effective_power(creature).expect("printed power");
        let base_toughness = e.effective_toughness(creature).expect("printed toughness");
        let equipment = cast_equipment_and_attach(&mut e, case.id, case.mana, creature);
        assert_eq!(
            e.effective_power(creature),
            Some((base_power as i32 + case.delta_power) as u32),
            "{}: printed power modifier",
            case.id
        );
        assert_eq!(
            e.effective_toughness(creature),
            Some((base_toughness as i32 + case.delta_toughness) as u32),
            "{}: printed toughness modifier",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(creature, *keyword),
                "{}: {keyword:?}",
                case.id
            );
        }

        let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        give_mana(&mut e, 0, case.equip);
        apply_ability(&mut e, 0, equipment, 0, target(second))
            .unwrap_or_else(|error| panic!("{}: equip: {error}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&equipment].attached_to,
            Some(AttachmentRecipient::Object(second)),
            "{}: equip moved the Equipment",
            case.id
        );
        assert_eq!(
            e.effective_power(creature),
            Some(base_power),
            "{}: the first creature loses the modifier",
            case.id
        );
        assert_eq!(
            e.effective_toughness(creature),
            Some(base_toughness),
            "{}: the first creature loses the modifier",
            case.id
        );
        assert_eq!(
            e.effective_power(second),
            Some(2 + case.delta_power as u32),
            "{}: the new creature gains the modifier",
            case.id
        );
        assert_eq!(
            e.effective_toughness(second),
            Some(2 + case.delta_toughness as u32),
            "{}: the new creature gains the modifier",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(second, *keyword),
                "{}: the new creature gains {keyword:?}",
                case.id
            );
        }
    }
}

#[test]
fn q156_equipment_cards_fizzle_the_entry_attach_when_the_target_leaves() {
    for (index, (card, target_card)) in [
        ("scavenged_blade", "grizzly_bears"),
        ("pirates_cutlass", "brazen_freebooter"),
        ("rosethorn_halberd", "grizzly_bears"),
        ("maul_of_the_skyclaves", "grizzly_bears"),
        ("shining_armor", "white_knight"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = main1_engine(156_012_100 + index as u64, &[], &[]);
        let creature = inject_creature_on_battlefield(&mut e, 0, target_card);
        let mana = ManaGift {
            w: if matches!(card, "shining_armor" | "maul_of_the_skyclaves") {
                1
            } else {
                0
            },
            r: if matches!(card, "scavenged_blade") {
                1
            } else {
                0
            },
            g: if matches!(card, "rosethorn_halberd") {
                1
            } else {
                0
            },
            c: match card {
                "scavenged_blade" | "shining_armor" => 1,
                "maul_of_the_skyclaves" => 2,
                "pirates_cutlass" => 3,
                _ => 0,
            },
            ..Default::default()
        };
        inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, mana);
        let slot = hand_index_for_card(&e, 0, card);
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast the Equipment");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &choose_trigger_target(creature))
            .expect("choose the entry attachment target");
        e.state.players[0]
            .battlefield
            .retain(|oid| *oid != creature);
        e.state.players[0].graveyard.push(creature);
        e.state.objects.get_mut(&creature).expect("creature").zone = Zone::Graveyard;
        *e.state.zone_change_generation.entry(creature).or_default() += 1;
        pass_both_players(&mut e);
        let equipment = battlefield_object_for_card(&e, 0, card);
        assert_eq!(
            e.state.objects[&equipment].attached_to, None,
            "{card}: a stale entry target leaves the Equipment unattached"
        );
        assert_eq!(e.state.objects[&equipment].zone, Zone::Battlefield);
    }
}

#[test]
fn q156_equipment_shining_armor_flashes_on_the_opponents_turn() {
    let mut e = main1_engine(156_013_001, &[], &[]);
    let knight = inject_creature_on_battlefield(&mut e, 0, "white_knight");
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    e.apply_scenario_command(1, &pass())
        .expect("opponent passes in upkeep");
    inject_card_into_hand(&mut e, 0, "shining_armor");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "shining_armor");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Shining Armor at flash timing");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(knight))
        .expect("choose the Knight");
    pass_both_players(&mut e);
    let armor = battlefield_object_for_card(&e, 0, "shining_armor");
    assert_eq!(
        e.state.objects[&armor].attached_to,
        Some(AttachmentRecipient::Object(knight))
    );
    assert_eq!(e.effective_toughness(knight), Some(4));
}

#[test]
fn q156_equipment_pirates_cutlass_enters_unattached_without_a_pirate() {
    let mut e = main1_engine(156_012_001, &[], &[]);
    inject_card_into_hand(&mut e, 0, "pirates_cutlass");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "pirates_cutlass");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Pirate's Cutlass with no Pirates");
    pass_both_players(&mut e);
    let cutlass = battlefield_object_for_card(&e, 0, "pirates_cutlass");
    assert_eq!(
        e.state.objects[&cutlass].attached_to, None,
        "the entry trigger has no legal target and leaves it unattached"
    );
}

// ── Upkeep self-damage/life loss ──────────────────────────────────────────

fn pass_to_main1(e: &mut GameEngine) {
    while e.state.turn_step != TurnStep::Main1 {
        pass_priority_round(e);
    }
}

fn advance_to_next_upkeep_for(e: &mut GameEngine, player: i32) {
    end_active_turn(e, e.state.active_player_id());
    while e.state.active_player_id() != player || e.state.turn_step != TurnStep::Upkeep {
        if e.state.turn_step == TurnStep::Upkeep {
            pass_to_main1(e);
            continue;
        }
        pass_to_main1(e);
        end_active_turn(e, e.state.active_player_id());
    }
}

fn resolve_upkeep_trigger(e: &mut GameEngine) {
    pass_priority_round(e);
    resolve_entire_stack_two_player(e);
}

#[test]
fn q156_upkeep_canary_simplest_moroii_loses_one_life_only_on_its_controllers_upkeep() {
    let mut e = main1_engine(156_020_001, &[], &[]);
    let moroii = inject_permanent_on_battlefield(&mut e, 0, "moroii");
    assert!(e.effective_has_keyword(moroii, Keyword::Flying));

    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert_eq!(
        e.state.players[0].life, 20,
        "opponent's upkeep does not trigger it"
    );
    pass_to_main1(&mut e);
    end_active_turn(&mut e, 1);
    assert_eq!(e.state.active_player_id(), 0);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    resolve_upkeep_trigger(&mut e);

    assert_eq!(e.state.players[0].life, 19, "the printed one life");
    assert_eq!(e.state.players[1].life, 20, "the opponent is unaffected");
}

#[test]
fn q156_upkeep_canary_hardest_juzam_djinn_deals_preventable_damage() {
    let mut e = main1_engine(156_020_002, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "juzam_djinn");

    advance_to_next_upkeep_for(&mut e, 0);
    e.state.add_damage_prevention_shield(0, 1);
    resolve_upkeep_trigger(&mut e);

    assert_eq!(
        e.state.players[0].life, 20,
        "the one damage is prevented by the shield"
    );
    assert_eq!(
        e.state.remaining_damage_prevention(0),
        0,
        "the shield consumed the damage instead of the card causing life loss"
    );
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q156_upkeep_cards_apply_the_printed_recipient_and_amount() {
    for (index, (card, expected_life, each_player)) in [
        ("juzam_djinn", 19i32, false),
        ("moroii", 19i32, false),
        ("benthic_djinn", 18i32, false),
        ("rumbling_slum", 19i32, true),
    ]
    .into_iter()
    .enumerate()
    {
        if each_player {
            let mut e = three_player_engine(156_021_100 + index as u64, &[]);
            inject_permanent_on_battlefield(&mut e, 0, card);
            advance_to_next_upkeep_for(&mut e, 0);
            resolve_upkeep_trigger(&mut e);
            for player in 0..3 {
                assert_eq!(
                    e.state.players[player].life, expected_life,
                    "{card}: player {player} is damaged"
                );
            }
        } else {
            let mut e = main1_engine(156_021_000 + index as u64, &[], &[]);
            inject_permanent_on_battlefield(&mut e, 0, card);
            advance_to_next_upkeep_for(&mut e, 0);
            resolve_upkeep_trigger(&mut e);
            assert_eq!(e.state.players[0].life, expected_life, "{card}");
            assert_eq!(e.state.players[1].life, 20, "{card}: opponent unaffected");
        }
    }
}

// ── Tap or untap ──────────────────────────────────────────────────────────

fn cast_spell_and_park(
    e: &mut GameEngine,
    card: &str,
    mana: ManaGift,
    object: u32,
) -> tricerules_proto::ruled::v1::RuledEventBatch {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, target(object)))
        .expect("cast the spell");
    e.apply_scenario_command(0, &pass()).expect("caster pass");
    e.apply_scenario_command(1, &pass()).expect("opponent pass")
}

fn answer_branch(
    e: &mut GameEngine,
    batch: &tricerules_proto::ruled::v1::RuledEventBatch,
    branch: u32,
) {
    let choice = find_resolution_choice(batch).expect("tap-or-untap branch choice");
    assert_eq!(choice.deciding_player_id, 0);
    let mut command = submit_resolution_decision(ResolutionChoiceDecision::SelectBranch);
    let Some(Cmd::SubmitResolutionChoice(answer)) = command.cmd.as_mut() else {
        unreachable!()
    };
    answer.resolution_prompt_id = choice.resolution_prompt_id;
    answer.selected_branch_index = branch;
    e.apply_scenario_command(0, &command)
        .expect("choose the tap-or-untap branch");
    resolve_entire_stack_two_player(e);
}

fn decline_branch(e: &mut GameEngine, batch: &tricerules_proto::ruled::v1::RuledEventBatch) {
    let choice = find_resolution_choice(batch).expect("tap-or-untap branch choice");
    let mut command = submit_resolution_decision(ResolutionChoiceDecision::Decline);
    let Some(Cmd::SubmitResolutionChoice(answer)) = command.cmd.as_mut() else {
        unreachable!()
    };
    answer.resolution_prompt_id = choice.resolution_prompt_id;
    e.apply_scenario_command(0, &command)
        .expect("decline the state change");
    resolve_entire_stack_two_player(e);
}

fn is_tapped(e: &GameEngine, object: u32) -> bool {
    e.state.objects[&object].tapped
}

#[test]
fn q156_tap_or_untap_canary_simplest_twiddle_changes_each_printed_class() {
    for (index, (card, starts_tapped)) in [
        ("bonesplitter", false),
        ("grizzly_bears", false),
        ("forest", true),
    ]
    .into_iter()
    .enumerate()
    {
        for (branch, expected_tapped) in [(0u32, true), (1u32, false)] {
            let mut e = main1_engine(156_030_000 + (index as u64 * 2) + branch as u64, &[], &[]);
            let permanent = inject_permanent_on_battlefield(&mut e, 0, card);
            e.state
                .objects
                .get_mut(&permanent)
                .expect("permanent")
                .tapped = starts_tapped;
            let slot = inject_card_into_hand(&mut e, 0, "twiddle");
            give_mana(
                &mut e,
                0,
                ManaGift {
                    u: 1,
                    ..Default::default()
                },
            );
            let hand_slot = hand_index_for_card(&e, 0, "twiddle");
            e.apply_scenario_command(0, &cast_spell(hand_slot, target(permanent)))
                .expect("cast Twiddle");
            let _ = e.apply_scenario_command(0, &pass()).expect("caster pass");
            let parked = e.apply_scenario_command(1, &pass()).expect("opponent pass");
            answer_branch(&mut e, &parked, branch);
            assert_eq!(
                is_tapped(&e, permanent),
                expected_tapped,
                "{card} branch {branch}"
            );
            assert!(
                e.state.players[0].graveyard.contains(&slot),
                "{card}: the spell resolved to the graveyard"
            );
        }
    }
}

#[test]
fn q156_tap_or_untap_twiddle_can_be_declined() {
    let mut e = main1_engine(156_030_010, &[], &[]);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let parked = cast_spell_and_park(
        &mut e,
        "twiddle",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        bears,
    );
    decline_branch(&mut e, &parked);
    assert!(!is_tapped(&e, bears), "declining makes no state change");
}

#[test]
fn q156_tap_or_untap_canary_hardest_mind_over_matter_discards_and_repeats() {
    let mut e = main1_engine(156_030_020, &[], &["grizzly_bears"]);
    let enchantment = inject_permanent_on_battlefield(&mut e, 0, "mind_over_matter");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let first_discard = inject_card_into_hand(&mut e, 0, "island");
    let first_index = hand_index_for_card(&e, 0, "island");
    give_mana(&mut e, 0, ManaGift::default());
    let command = activate_ability_with_costs(
        enchantment,
        0,
        target(bears),
        vec![hand_cost_selection(0, first_index as u32)],
    );
    e.apply_scenario_command(0, &command)
        .expect("activate Mind Over Matter");
    assert_eq!(
        e.state.objects[&first_discard].zone,
        Zone::Graveyard,
        "the discard is paid on activation"
    );
    assert!(
        !is_tapped(&e, enchantment),
        "Mind Over Matter has no tap cost"
    );
    let _ = e.apply_scenario_command(0, &pass()).expect("caster pass");
    let parked = e.apply_scenario_command(1, &pass()).expect("opponent pass");
    answer_branch(&mut e, &parked, 0);
    assert!(is_tapped(&e, bears), "the first activation taps the target");

    let second_discard = inject_card_into_hand(&mut e, 0, "mountain");
    let second_index = hand_index_for_card(&e, 0, "mountain");
    let command = activate_ability_with_costs(
        enchantment,
        0,
        target(bears),
        vec![hand_cost_selection(0, second_index as u32)],
    );
    e.apply_scenario_command(0, &command)
        .expect("activate Mind Over Matter a second time");
    assert_eq!(
        e.state.objects[&second_discard].zone,
        Zone::Graveyard,
        "the second discard is paid"
    );
    let _ = e.apply_scenario_command(0, &pass()).expect("caster pass");
    let parked = e.apply_scenario_command(1, &pass()).expect("opponent pass");
    answer_branch(&mut e, &parked, 1);
    assert!(
        !is_tapped(&e, bears),
        "the second activation untaps the target"
    );
}

#[test]
fn q156_tap_or_untap_activated_cards_pay_their_printed_costs() {
    // Elder Druid: {3}{G}, {T}.
    let mut e = main1_engine(156_031_001, &[], &[]);
    let druid = inject_permanent_on_battlefield(&mut e, 0, "elder_druid");
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&bears).expect("bears").tapped = true;
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, druid, 0, target(bears)).expect("activate Elder Druid");
    assert!(is_tapped(&e, druid), "the {{T}} cost taps the Druid");
    assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 0);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
    let _ = e.apply_scenario_command(0, &pass()).expect("caster pass");
    let parked = e.apply_scenario_command(1, &pass()).expect("opponent pass");
    answer_branch(&mut e, &parked, 1);
    assert!(
        !is_tapped(&e, bears),
        "the Druid's ability untaps its target"
    );

    // Trickster Mage: {U}, {T}, discard a card.
    let mut e = main1_engine(156_031_002, &[], &[]);
    let mage = inject_permanent_on_battlefield(&mut e, 0, "trickster_mage");
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&bears).expect("bears").tapped = true;
    let discard = inject_card_into_hand(&mut e, 0, "island");
    let discard_index = hand_index_for_card(&e, 0, "island");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let command = activate_ability_with_costs(
        mage,
        0,
        target(bears),
        vec![hand_cost_selection(2, discard_index as u32)],
    );
    e.apply_scenario_command(0, &command)
        .expect("activate Trickster Mage");
    assert!(is_tapped(&e, mage), "the {{T}} cost taps the Mage");
    assert_eq!(e.state.objects[&discard].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().blue, 0);
    let _ = e.apply_scenario_command(0, &pass()).expect("caster pass");
    let parked = e.apply_scenario_command(1, &pass()).expect("opponent pass");
    answer_branch(&mut e, &parked, 1);
    assert!(!is_tapped(&e, bears), "Trickster Mage untaps its target");
}

#[test]
fn q156_tap_or_untap_jolt_draws_at_the_next_upkeep_after_its_state_change() {
    let mut e = main1_engine(156_032_001, &[], &[]);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    e.state.objects.get_mut(&land).expect("land").tapped = true;
    let library_before = e.state.players[0].library.len();
    let hand_before = e.state.players[0].hand.len();
    let parked = cast_spell_and_park(
        &mut e,
        "jolt",
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
        land,
    );
    answer_branch(&mut e, &parked, 1);
    assert!(!is_tapped(&e, land), "Jolt untaps the land");
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "Jolt itself left the hand and no card was drawn yet"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "the draw is delayed"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    resolve_upkeep_trigger(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the delayed draw happens at the next upkeep"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        7,
        "the opponent does not draw"
    );
}

#[test]
fn q156_tap_or_untap_rejects_illegal_targets_and_fizzles_stale_ones() {
    let mut e = main1_engine(156_033_001, &[], &[]);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "abundance");
    let slot = inject_card_into_hand(&mut e, 0, "twiddle");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&e, 0, "twiddle");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand_slot, target(enchantment)))
            .is_err(),
        "Twiddle cannot target an enchantment"
    );
    assert_eq!(e.state.objects[&slot].zone, Zone::Hand);

    let mut e = main1_engine(156_033_002, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let slot = inject_card_into_hand(&mut e, 0, "twiddle");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&e, 0, "twiddle");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target(creature)))
        .expect("cast Twiddle");
    e.state.players[1]
        .battlefield
        .retain(|oid| *oid != creature);
    e.state.players[1].graveyard.push(creature);
    e.state.objects.get_mut(&creature).expect("creature").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(creature).or_default() += 1;
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&slot),
        "the stale spell fizzles"
    );
    assert!(
        e.state.pending_resolution.is_none(),
        "a stale sole target does not park a tap-or-untap choice"
    );
}
