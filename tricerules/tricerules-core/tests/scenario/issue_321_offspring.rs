//! Issue #321 — Offspring is an optional announced additional cost whose payment is read by the
//! permanent's linked entry trigger.
//!
//! CR 702.175a: "You may pay an additional [cost] as you cast this spell" and "When this
//! permanent enters, if its offspring cost was paid, create a token that's a copy of it, except
//! it's 1/1." CR 702.175b keeps each instance's payment separate, CR 601.2b/f announce and pay
//! the cost, CR 603.4 rechecks the intervening condition, CR 707.9b makes 1/1 part of the copy's
//! copiable values and CR 707.10 lets a spell copy keep the announced cost. The 2024-07-26
//! rulings pin the countered-spell, source-left, token-not-cast and enters-trigger outcomes.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand,
    SubmitResolutionChoice,
};

fn offspring_selection() -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index: 0,
        ..Default::default()
    }
}

fn new_game(seed: u64) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn cast_from_hand(engine: &mut GameEngine, card_id: &str, offspring: bool) {
    inject_card_into_hand(engine, 0, card_id);
    let selections = if offspring {
        vec![offspring_selection()]
    } else {
        Vec::new()
    };
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                hand_index_for_card(engine, 0, card_id),
                Vec::new(),
                selections,
            ),
        )
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
}

fn battlefield_copies(engine: &GameEngine, player: usize, card_id: &str) -> (Vec<u32>, Vec<u32>) {
    engine.state.players[player]
        .battlefield
        .iter()
        .copied()
        .filter(|oid| {
            let object = &engine.state.objects[oid];
            object.card_id == card_id
                || object
                    .copiable_values
                    .as_ref()
                    .is_some_and(|values| values.source_card_id == card_id)
        })
        .partition(|oid| !engine.state.objects[oid].is_token())
}

fn choose_trigger_target(target: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(target),
        })),
    }
}

fn choose_trigger_target_player(player: i32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_player(player),
        })),
    }
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

#[test]
fn paid_offspring_creates_a_one_one_token_copy_with_the_printed_abilities() {
    let mut engine = new_game(321_001);
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 5;
    cast_from_hand(&mut engine, "rust-shield_rampager", true);
    let receipt = engine.state.stack.last().unwrap().cast_cost_receipts[0].clone();
    assert_eq!(receipt.label, "Offspring {2}");
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "the offspring cost is paid together with the mana cost"
    );

    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.stack.len(),
        1,
        "the offspring trigger waits on the stack"
    );
    pass_both_players(&mut engine);

    let (originals, tokens) = battlefield_copies(&engine, 0, "rust-shield_rampager");
    let ([original], [token]) = (originals.as_slice(), tokens.as_slice()) else {
        panic!("expected one Rampager and one token copy, got {originals:?} and {tokens:?}");
    };
    assert_eq!(engine.effective_power(*original), Some(4));
    assert_eq!(engine.effective_toughness(*original), Some(4));
    assert_eq!(engine.effective_power(*token), Some(1));
    assert_eq!(engine.effective_toughness(*token), Some(1));
    assert_eq!(
        zone_view_effective_display_name(&mut engine, 0, *token).as_deref(),
        Some("Rust-Shield Rampager")
    );
    assert!(
        engine
            .effective_combat_restriction(*token)
            .cant_be_blocked_by
            .len()
            == 1,
        "the copy keeps the printed blocking restriction"
    );
    assert!(
        engine.state.stack.is_empty() && engine.state.pending_triggers.is_empty(),
        "the token was not cast, so its own offspring ability does not trigger"
    );
}

#[test]
fn unpaid_offspring_creates_no_token() {
    let mut engine = new_game(321_002);
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 5;
    cast_from_hand(&mut engine, "rust-shield_rampager", false);
    assert!(engine
        .state
        .stack
        .last()
        .unwrap()
        .cast_cost_receipts
        .is_empty());
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        2,
        "only the mana cost was paid"
    );
    pass_both_players(&mut engine);

    assert!(engine.state.stack.is_empty() && engine.state.pending_triggers.is_empty());
    let (originals, tokens) = battlefield_copies(&engine, 0, "rust-shield_rampager");
    assert_eq!((originals.len(), tokens.len()), (1, 0));
}

#[test]
fn offspring_cost_that_cannot_be_paid_rejects_the_cast_atomically() {
    let mut engine = new_game(321_003);
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 4;
    let card = inject_card_into_hand(&mut engine, 0, "rust-shield_rampager");
    let hand_before = engine.state.players[0].hand.clone();
    assert!(engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                hand_index_for_card(&engine, 0, "rust-shield_rampager"),
                Vec::new(),
                vec![offspring_selection()],
            ),
        )
        .is_err());
    assert_eq!(engine.state.players[0].hand, hand_before);
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
    assert!(engine.state.stack.is_empty());
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        4
    );
}

#[test]
fn offspring_copies_its_source_after_it_leaves_before_the_trigger_resolves() {
    let mut engine = new_game(321_004);
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 5;
    cast_from_hand(&mut engine, "rust-shield_rampager", true);
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.stack.len(),
        1,
        "offspring trigger on the stack"
    );
    let source = battlefield_object_for_card(&engine, 0, "rust-shield_rampager");

    // Kill the Rampager in response; the trigger still copies its last-known copiable values.
    inject_card_into_hand(&mut engine, 0, "murder");
    engine.state.players[0].mana_pool.ordinary_mut().black = 3;
    engine
        .apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&engine, 0, "murder"),
                target_object(source),
            ),
        )
        .expect("Murder the Rampager in response");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&source].zone, Zone::Graveyard);
    pass_both_players(&mut engine);

    let (originals, tokens) = battlefield_copies(&engine, 0, "rust-shield_rampager");
    let ([], [token]) = (originals.as_slice(), tokens.as_slice()) else {
        panic!("expected only the token copy, got {originals:?} and {tokens:?}");
    };
    assert_eq!(engine.effective_power(*token), Some(1));
    assert_eq!(engine.effective_toughness(*token), Some(1));
    assert_eq!(
        zone_view_effective_display_name(&mut engine, 0, *token).as_deref(),
        Some("Rust-Shield Rampager")
    );
}

#[test]
fn copied_offspring_spell_keeps_the_payment_for_its_own_entry() {
    let mut engine = new_game(321_005);
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 5;
    cast_from_hand(&mut engine, "rust-shield_rampager", true);

    // Represent the CR 707.10 spell copy at its entry boundary, as the Bargain copy test does: it
    // was not cast, but its announced costs and receipts are copied.
    let mut copy = engine.state.stack.last().unwrap().clone();
    copy.id = engine.state.next_object_id;
    engine.state.next_object_id += 1;
    copy.is_copy = true;
    copy.cast_by = None;
    copy.cast_occurrence = None;
    engine.state.stack.push(copy);

    resolve_entire_stack_two_player(&mut engine);
    let (originals, tokens) = battlefield_copies(&engine, 0, "rust-shield_rampager");
    assert_eq!(
        (originals.len(), tokens.len()),
        (1, 3),
        "the copied spell becomes a token Rampager whose offspring payment makes a 1/1 copy"
    );
    let one_one = tokens
        .iter()
        .filter(|oid| engine.effective_power(**oid) == Some(1))
        .count();
    assert_eq!(one_one, 2);
}

#[test]
fn a_permanent_copy_of_a_paid_offspring_creature_does_not_trigger() {
    let mut engine = new_game(321_006);
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 5;
    cast_from_hand(&mut engine, "rust-shield_rampager", true);
    resolve_entire_stack_two_player(&mut engine);
    let source = battlefield_object_for_card(&engine, 0, "rust-shield_rampager");

    inject_card_into_hand(&mut engine, 0, "clone");
    engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 3;
    engine
        .apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(&engine, 0, "clone"), Vec::new()),
        )
        .expect("cast Clone");
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![source]))
        .expect("Clone enters as a copy of the Rampager");

    assert!(engine.state.stack.is_empty() && engine.state.pending_triggers.is_empty());
    assert_eq!(engine.state.players[0].battlefield.len(), 3);
}

#[test]
fn the_offspring_token_triggers_its_own_enters_ability() {
    let mut engine = new_game(321_007);
    engine.state.players[0].mana_pool.ordinary_mut().white = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 3;
    cast_from_hand(&mut engine, "intrepid_rabbit", true);
    pass_both_players(&mut engine);

    // The cast Rabbit's two entry triggers: offspring and the targeted pump.
    let rabbit = battlefield_object_for_card(&engine, 0, "intrepid_rabbit");
    let order = engine
        .state
        .pending_trigger_order
        .as_ref()
        .expect("both entry triggers wait for an order");
    assert_eq!(order.candidates.len(), 2);
    let first = order.candidates[0].object_id;
    engine
        .apply_scenario_command(0, &submit_trigger_order(first))
        .expect("order the entry triggers");
    while !engine.state.pending_triggers.is_empty() {
        engine
            .apply_scenario_command(0, &choose_trigger_target(rabbit))
            .expect("target the Rabbit with its own pump");
    }
    while !engine.state.stack.is_empty() && engine.state.pending_triggers.is_empty() {
        pass_both_players(&mut engine);
    }

    // The token copy's own pump triggers; its offspring ability does not (it was not cast).
    assert_eq!(engine.state.pending_triggers.len(), 1);
    let (_, tokens) = battlefield_copies(&engine, 0, "intrepid_rabbit");
    let [token] = tokens.as_slice() else {
        panic!("expected one token Rabbit, got {tokens:?}");
    };
    engine
        .apply_scenario_command(0, &choose_trigger_target(*token))
        .expect("target the token with its own pump");
    resolve_entire_stack_two_player(&mut engine);

    let (originals, tokens) = battlefield_copies(&engine, 0, "intrepid_rabbit");
    assert_eq!((originals.len(), tokens.len()), (1, 1));
    assert_eq!(engine.effective_power(rabbit), Some(4));
    assert_eq!(engine.effective_power(*token), Some(2));
    assert_eq!(engine.effective_toughness(*token), Some(2));
}

// ---------------------------------------------------------------------------
// The other printed abilities of the cohort, exercised on the actual cards.
// ---------------------------------------------------------------------------

fn cast_unpaid(engine: &mut GameEngine, card_id: &str) -> u32 {
    let card = inject_card_into_hand(engine, 0, card_id);
    grant_pool(engine, 0);
    engine
        .apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(engine, 0, card_id), Vec::new()),
        )
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    pass_both_players(engine);
    assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield);
    card
}

#[test]
fn coruscation_mage_pings_each_opponent_for_noncreature_spells_only() {
    let mut engine = new_game(321_101);
    inject_permanent_on_battlefield(&mut engine, 0, "coruscation_mage");
    grant_pool(&mut engine, 0);

    inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(&engine, 0, "grizzly_bears"), Vec::new()),
        )
        .expect("cast a creature spell");
    assert!(engine.state.pending_triggers.is_empty() && engine.state.stack.len() == 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[1].life, 20,
        "a creature spell does not trigger"
    );

    inject_card_into_hand(&mut engine, 0, "lightning_bolt");
    engine
        .apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&engine, 0, "lightning_bolt"),
                target_player(1),
            ),
        )
        .expect("cast a noncreature spell");
    assert_eq!(
        engine.state.stack.len(),
        2,
        "the trigger goes above the spell"
    );
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.players[1].life, 19,
        "the trigger resolves first, dealing 1 damage"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].life, 16);
    assert_eq!(engine.state.players[0].life, 20);
}

#[test]
fn finch_formation_flies_and_grants_flying_to_a_creature_you_control_until_end_of_turn() {
    let mut engine = new_game(321_102);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let finch = cast_unpaid(&mut engine, "finch_formation");
    assert!(engine.effective_has_keyword(finch, Keyword::Flying));
    assert!(
        engine
            .apply_scenario_command(0, &choose_trigger_target(opposing))
            .is_err(),
        "only a creature you control is a legal target"
    );
    engine
        .apply_scenario_command(0, &choose_trigger_target(bears))
        .expect("target Grizzly Bears");
    pass_both_players(&mut engine);
    assert!(engine.effective_has_keyword(bears, Keyword::Flying));
    end_active_turn(&mut engine, 0);
    assert!(!engine.effective_has_keyword(bears, Keyword::Flying));
    assert!(engine.effective_has_keyword(finch, Keyword::Flying));
}

#[test]
fn iridescent_vinelasher_landfall_deals_one_damage_to_target_opponent() {
    let mut engine = new_game(321_103);
    let vinelasher = inject_permanent_on_battlefield(&mut engine, 0, "iridescent_vinelasher");
    assert_eq!(
        (
            engine.effective_power(vinelasher),
            engine.effective_toughness(vinelasher)
        ),
        (Some(1), Some(2))
    );
    inject_card_into_hand(&mut engine, 1, "forest");
    inject_card_into_hand(&mut engine, 0, "forest");
    engine
        .apply_scenario_command(0, &play_land(hand_index_for_card(&engine, 0, "forest")))
        .expect("play a land");
    assert!(
        engine
            .apply_scenario_command(0, &choose_trigger_target_player(0))
            .is_err(),
        "the controller is not an opponent"
    );
    engine
        .apply_scenario_command(0, &choose_trigger_target_player(1))
        .expect("target the opponent");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.players[1].life, 19);
    assert_eq!(engine.state.players[0].life, 20);
}

#[test]
fn manifold_mouse_gives_a_target_mouse_double_strike_or_trample_at_your_combat() {
    for (branch, keyword, other) in [
        (0, Keyword::DoubleStrike, Keyword::Trample),
        (1, Keyword::Trample, Keyword::DoubleStrike),
    ] {
        let mut engine = new_game(321_104 + branch as u64);
        let mouse = inject_permanent_on_battlefield(&mut engine, 0, "manifold_mouse");
        let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        engine
            .apply_scenario_command(0, &primitive_yield())
            .expect("move to beginning of combat");
        assert_eq!(engine.state.pending_triggers.len(), 1);
        assert!(
            engine
                .apply_scenario_command(0, &choose_trigger_target(bears))
                .is_err(),
            "a non-Mouse creature is not a legal target"
        );
        engine
            .apply_scenario_command(0, &choose_trigger_target(mouse))
            .expect("target the Mouse");
        pass_both_players(&mut engine);
        engine
            .apply_scenario_command(0, &select_branch(branch))
            .expect("choose the keyword");
        assert!(engine.effective_has_keyword(mouse, keyword));
        assert!(!engine.effective_has_keyword(mouse, other));
        end_active_turn(&mut engine, 0);
        assert!(!engine.effective_has_keyword(mouse, keyword));
    }
}

#[test]
fn splash_lasher_taps_and_stuns_up_to_one_target_creature() {
    let mut engine = new_game(321_106);
    let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast_unpaid(&mut engine, "splash_lasher");
    engine
        .apply_scenario_command(0, &choose_trigger_target(opposing))
        .expect("target the opposing creature");
    pass_both_players(&mut engine);
    assert!(engine.state.objects[&opposing].tapped);
    assert_eq!(
        engine.state.objects[&opposing]
            .counters
            .get(&CounterKind::Stun)
            .copied(),
        Some(1)
    );

    let mut zero = new_game(321_107);
    let untouched = inject_creature_on_battlefield(&mut zero, 1, "grizzly_bears");
    let lasher = cast_unpaid(&mut zero, "splash_lasher");
    zero.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: Vec::new(),
            })),
        },
    )
    .expect("choose no target");
    resolve_entire_stack_two_player(&mut zero);
    assert!(!zero.state.objects[&untouched].tapped);
    assert!(zero.state.objects[&untouched].counters.is_empty());
    assert_eq!(
        (
            zero.effective_power(lasher),
            zero.effective_toughness(lasher)
        ),
        (Some(3), Some(3))
    );
}

#[test]
fn steampath_charger_deals_one_damage_to_target_player_when_it_dies() {
    let mut engine = new_game(321_109);
    let charger = inject_permanent_on_battlefield(&mut engine, 0, "steampath_charger");
    inject_card_into_hand(&mut engine, 0, "murder");
    grant_pool(&mut engine, 0);
    engine
        .apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&engine, 0, "murder"),
                target_object(charger),
            ),
        )
        .expect("Murder the Charger");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&charger].zone, Zone::Graveyard);
    engine
        .apply_scenario_command(0, &choose_trigger_target_player(1))
        .expect("target a player");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.players[1].life, 19);

    // Any player is a legal target, including its controller.
    let mut own = new_game(321_110);
    let charger = inject_permanent_on_battlefield(&mut own, 0, "steampath_charger");
    inject_card_into_hand(&mut own, 0, "murder");
    grant_pool(&mut own, 0);
    own.apply_scenario_command(
        0,
        &cast_spell(
            hand_index_for_card(&own, 0, "murder"),
            target_object(charger),
        ),
    )
    .expect("Murder the Charger");
    pass_both_players(&mut own);
    own.apply_scenario_command(0, &choose_trigger_target_player(0))
        .expect("target its controller");
    pass_both_players(&mut own);
    assert_eq!(own.state.players[0].life, 19);
}

#[test]
fn tender_wildguide_taps_for_any_color_or_for_a_counter_on_itself() {
    for option in 0u32..5 {
        let mut engine = new_game(321_111 + option as u64);
        let guide = inject_permanent_on_battlefield(&mut engine, 0, "tender_wildguide");
        let mut command = activate_ability_for(&engine, guide, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
            unreachable!()
        };
        ability.mana_option_index = option;
        engine
            .apply_scenario_command(0, &command)
            .expect("activate the mana ability");
        let pool = engine.state.players[0].mana_pool.unrestricted();
        assert_eq!(
            [pool.white, pool.blue, pool.black, pool.red, pool.green]
                .iter()
                .sum::<u32>(),
            1
        );
        assert!(engine.state.objects[&guide].tapped && engine.state.stack.is_empty());
    }

    let mut engine = new_game(321_116);
    let guide = inject_permanent_on_battlefield(&mut engine, 0, "tender_wildguide");
    engine
        .apply_scenario_command(0, &activate_ability_for(&engine, guide, 1, vec![]))
        .expect("activate the counter ability");
    assert!(engine.state.objects[&guide].tapped);
    pass_both_players(&mut engine);
    assert_eq!(
        (
            engine.effective_power(guide),
            engine.effective_toughness(guide)
        ),
        (Some(3), Some(3))
    );
    assert!(
        engine
            .apply_scenario_command(0, &activate_ability_for(&engine, guide, 1, vec![]))
            .is_err(),
        "both abilities need {{T}}"
    );
}

#[test]
fn thundertrap_trainer_may_take_a_noncreature_nonland_card_and_bottoms_the_rest() {
    let mut engine = new_game(321_117);
    let mut top = Vec::new();
    for card in ["grizzly_bears", "lightning_bolt", "forest", "giant_growth"] {
        let oid = inject_library_card(&mut engine, 0, card);
        engine.state.players[0]
            .library
            .retain(|candidate| *candidate != oid);
        top.push(oid);
    }
    for oid in top.iter().rev() {
        engine.state.players[0].library.push_front(*oid);
    }
    let (bears, bolt, forest, growth) = (top[0], top[1], top[2], top[3]);
    cast_unpaid(&mut engine, "thundertrap_trainer");
    pass_both_players(&mut engine);
    assert!(engine.state.pending_resolution.is_some());
    for illegal in [bears, forest] {
        assert!(
            engine
                .apply_scenario_command(0, &submit_resolution_choice(vec![illegal]))
                .is_err(),
            "creature and land cards cannot be taken"
        );
    }
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![bolt]))
        .expect("take Lightning Bolt");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Hand);
    let library = &engine.state.players[0].library;
    let bottom: Vec<u32> = library.iter().rev().take(3).copied().collect();
    for oid in [bears, forest, growth] {
        assert!(bottom.contains(&oid), "the rest go to the bottom");
    }
}
