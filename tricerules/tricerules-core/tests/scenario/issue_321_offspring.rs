//! Issue #321 — Offspring is an optional announced additional cost whose payment is read by the
//! permanent's linked entry trigger.
//!
//! CR 702.175a: "You may pay an additional [cost] as you cast this spell" and "When this
//! permanent enters, if its offspring cost was paid, create a token that's a copy of it, except
//! it's 1/1." CR 702.175b keeps each instance's payment separate, CR 601.2b/f announce and pay
//! the cost, CR 603.4 rechecks the intervening condition, CR 707.9b makes 1/1 part of the copy's
//! copiable values and CR 707.10 lets a spell copy keep the announced cost. The 2024-07-26
//! rulings pin the countered-spell, source-left, token-not-cast and enters-trigger outcomes.
use super::helpers::{choose_trigger_object, select_resolution_branch};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, ChooseTriggerTarget, RuledCommand};

fn offspring_selection() -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index: 0,
        ..Default::default()
    }
}

fn new_game(seed: u64) -> GameEngine {
    engine_at_main1(seed, None)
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

fn choose_trigger_target_player(player: i32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_player(player),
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
            .apply_scenario_command(0, &choose_trigger_object(rabbit))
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
        .apply_scenario_command(0, &choose_trigger_object(*token))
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
            .apply_scenario_command(0, &choose_trigger_object(opposing))
            .is_err(),
        "only a creature you control is a legal target"
    );
    engine
        .apply_scenario_command(0, &choose_trigger_object(bears))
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
                .apply_scenario_command(0, &choose_trigger_object(bears))
                .is_err(),
            "a non-Mouse creature is not a legal target"
        );
        engine
            .apply_scenario_command(0, &choose_trigger_object(mouse))
            .expect("target the Mouse");
        pass_both_players(&mut engine);
        engine
            .apply_scenario_command(0, &select_resolution_branch(branch))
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
        .apply_scenario_command(0, &choose_trigger_object(opposing))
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

// ---------------------------------------------------------------------------
// Valiant: "for the first time each turn" reads committed targeting (CR 601.2c, 603.2).
// ---------------------------------------------------------------------------

/// Cast an instant at one permanent and report whether valiant went on the stack above it.
fn cast_at(engine: &mut GameEngine, player: i32, card_id: &str, target: u32) -> bool {
    inject_card_into_hand(engine, player as usize, card_id);
    grant_pool(engine, player as usize);
    let before = engine.state.stack.len();
    engine
        .apply_scenario_command(
            player,
            &cast_spell(
                hand_index_for_card(engine, player as usize, card_id),
                target_object(target),
            ),
        )
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    match engine.state.stack.len() - before {
        1 => false,
        2 => true,
        added => panic!("{card_id} added {added} stack objects"),
    }
}

#[test]
fn valiant_counts_only_your_own_targeting_of_the_same_permanent() {
    let mut engine = new_game(321_201);
    let mouse = inject_permanent_on_battlefield(&mut engine, 0, "flowerfoot_swordmaster");
    engine
        .apply_scenario_command(0, &pass())
        .expect("give the opponent priority");
    // An opponent's spell neither triggers valiant nor uses up the first time.
    assert!(!cast_at(&mut engine, 1, "giant_growth", mouse));
    resolve_entire_stack_two_player(&mut engine);
    assert!(cast_at(&mut engine, 0, "giant_growth", mouse));
    resolve_entire_stack_two_player(&mut engine);

    // Cloudshift is the second targeting; the returned creature is a new object (CR 400.7).
    assert!(!cast_at(&mut engine, 0, "cloudshift", mouse));
    resolve_entire_stack_two_player(&mut engine);
    let returned = battlefield_object_for_card(&engine, 0, "flowerfoot_swordmaster");
    assert_eq!(engine.effective_power(returned), Some(1));
    assert!(cast_at(&mut engine, 0, "giant_growth", returned));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(returned), Some(5));
}

#[test]
fn a_cancelled_cast_does_not_use_up_valiant() {
    use tricerules_proto::ruled::v1::{BeginSpellCast, CancelSpellCast, SpellCastAnnouncement};

    let mut engine = new_game(321_202);
    let mouse = inject_permanent_on_battlefield(&mut engine, 0, "flowerfoot_swordmaster");
    inject_card_into_hand(&mut engine, 0, "giant_growth");
    grant_pool(&mut engine, 0);
    let Some(Cmd::CastSpell(cast)) = cast_spell(
        hand_index_for_card(&engine, 0, "giant_growth"),
        target_object(mouse),
    )
    .cmd
    else {
        unreachable!()
    };
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::BeginSpellCast(BeginSpellCast {
                    announcement: Some(SpellCastAnnouncement {
                        source: cast.source,
                        targets: cast.targets,
                        cast_method: cast.cast_method,
                        ..Default::default()
                    }),
                })),
            },
        )
        .expect("begin the cast");
    let transaction_id = engine
        .state
        .pending_spell_cast
        .as_ref()
        .expect("the cast waits for payment")
        .transaction_id;
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
            },
        )
        .expect("cancel the cast");
    assert!(engine.state.stack.is_empty() && engine.state.pending_triggers.is_empty());

    assert!(cast_at(&mut engine, 0, "giant_growth", mouse));
}

#[test]
fn a_triggered_ability_you_control_is_the_first_targeting_for_valiant() {
    let mut engine = new_game(321_203);
    let swordmaster = inject_permanent_on_battlefield(&mut engine, 0, "flowerfoot_swordmaster");
    inject_permanent_on_battlefield(&mut engine, 0, "manifold_mouse");
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("move to beginning of combat");
    engine
        .apply_scenario_command(0, &choose_trigger_object(swordmaster))
        .expect("Manifold Mouse targets the Swordmaster");
    assert_eq!(
        engine.state.stack.len(),
        2,
        "valiant goes above the ability"
    );
    pass_both_players(&mut engine);
    assert_eq!(engine.effective_power(swordmaster), Some(2));
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(0, &select_resolution_branch(0))
        .expect("choose double strike");
    assert!(!cast_at(&mut engine, 0, "giant_growth", swordmaster));
}

#[test]
fn an_activated_ability_you_control_is_the_first_targeting_for_valiant() {
    let mut engine = new_game(321_204);
    let mouse = inject_permanent_on_battlefield(&mut engine, 0, "flowerfoot_swordmaster");
    let axe = inject_permanent_on_battlefield(&mut engine, 0, "bonesplitter");
    grant_pool(&mut engine, 0);
    let equip = activate_ability_for(&engine, axe, 0, target_object(mouse));
    engine
        .apply_scenario_command(0, &equip)
        .expect("equip the Swordmaster");
    assert_eq!(engine.state.stack.len(), 2, "valiant goes above equip");
    resolve_entire_stack_two_player(&mut engine);
    assert!(!cast_at(&mut engine, 0, "giant_growth", mouse));
}

/// Ruling (2024-07-26): a spell copy you create that targets the creature triggers valiant.
#[test]
fn a_spell_copy_you_control_is_the_first_targeting_for_valiant() {
    let mut engine = new_game(321_205);
    let mouse = inject_permanent_on_battlefield(&mut engine, 0, "flowerfoot_swordmaster");
    engine
        .apply_scenario_command(0, &pass())
        .expect("give the opponent priority");
    assert!(!cast_at(&mut engine, 1, "giant_growth", mouse));
    let growth = engine.state.stack.last().unwrap().id;
    engine
        .apply_scenario_command(1, &pass())
        .expect("give the controller priority");
    assert!(!cast_at(&mut engine, 0, "twincast", growth));
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![mouse]))
        .expect("the copy keeps its target");
    assert_eq!(
        engine.state.stack.len(),
        3,
        "Giant Growth, its copy and valiant"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(!cast_at(&mut engine, 0, "giant_growth", mouse));
}

// ---------------------------------------------------------------------------
// Pawpatch Recruit: "other than that creature" follows each trigger's own creature.
// ---------------------------------------------------------------------------

#[test]
fn pawpatch_recruit_triggers_for_each_creature_and_excludes_only_that_one() {
    let mut engine = new_game(321_301);
    let recruit = inject_permanent_on_battlefield(&mut engine, 0, "pawpatch_recruit");
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &pass())
        .expect("give the opponent priority");
    inject_card_into_hand(&mut engine, 1, "frost_breath");
    grant_pool(&mut engine, 1);
    let targets = [recruit, bears].map(|oid| target_object(oid).remove(0));
    engine
        .apply_scenario_command(
            1,
            &cast_spell(
                hand_index_for_card(&engine, 1, "frost_breath"),
                targets.to_vec(),
            ),
        )
        .expect("the opponent targets both creatures");
    let first = engine
        .state
        .pending_trigger_order
        .as_ref()
        .expect("one trigger for each targeted creature")
        .candidates[0]
        .object_id;
    engine
        .apply_scenario_command(0, &submit_trigger_order(first))
        .expect("order the triggers");
    // With two creatures, each trigger has exactly one legal target: the other creature.
    for _ in 0..2 {
        let accepted = [recruit, bears]
            .into_iter()
            .filter(|oid| {
                engine
                    .clone()
                    .apply_scenario_command(0, &choose_trigger_object(*oid))
                    .is_ok()
            })
            .collect::<Vec<_>>();
        let [only] = accepted.as_slice() else {
            panic!("expected one legal target, got {accepted:?}");
        };
        engine
            .apply_scenario_command(0, &choose_trigger_object(*only))
            .expect("target the other creature");
    }
    resolve_entire_stack_two_player(&mut engine);
    for oid in [recruit, bears] {
        assert_eq!(
            engine.state.objects[&oid]
                .counters
                .get(&CounterKind::PlusOnePlusOne),
            Some(&1)
        );
    }
}

// ---------------------------------------------------------------------------
// Thornplate Intimidator: the targeted opponent, not the controller, pays.
// ---------------------------------------------------------------------------

fn thornplate_in_three_player_game(seed: u64) -> (GameEngine, u32) {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        None,
        true,
    )
    .expect("three-player game");
    advance_to_main1_from_game_start(&mut engine);
    let ring = inject_permanent_on_battlefield(&mut engine, 2, "sol_ring");
    inject_card_into_hand(&mut engine, 0, "thornplate_intimidator");
    grant_pool(&mut engine, 0);
    let hand_index = hand_index_for_card(&engine, 0, "thornplate_intimidator");
    engine
        .apply_scenario_command(0, &cast_spell(hand_index, Vec::new()))
        .expect("cast Thornplate Intimidator");
    pass_priority_round(&mut engine);
    engine
        .apply_scenario_command(0, &choose_trigger_target_player(2))
        .expect("target the third player");
    pass_priority_round(&mut engine);
    let pending = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("the targeted opponent is asked");
    assert_eq!(pending.deciding_player, 2);
    (engine, ring)
}

#[test]
fn thornplate_intimidators_target_is_the_player_who_sacrifices() {
    let (mut engine, ring) = thornplate_in_three_player_game(321_401);
    for bystander in [0, 1] {
        assert!(engine
            .apply_scenario_command(bystander, &select_resolution_branch(0))
            .is_err());
    }
    engine
        .apply_scenario_command(2, &select_resolution_branch(0))
        .expect("choose to sacrifice");
    engine
        .apply_scenario_command(2, &submit_resolution_choice(vec![ring]))
        .expect("sacrifice Sol Ring");
    assert_eq!(engine.state.objects[&ring].zone, Zone::Graveyard);
    let [sacrificed] = engine
        .state
        .turn_history
        .current
        .permanents_sacrificed
        .as_slice()
    else {
        panic!("expected one sacrificed permanent");
    };
    assert_eq!((sacrificed.object_id, sacrificed.player), (ring, 2));
    assert!(engine.state.players.iter().all(|player| player.life == 20));
}

#[test]
fn thornplate_intimidators_choice_ends_when_its_target_leaves_the_game() {
    let (mut engine, _) = thornplate_in_three_player_game(321_402);
    engine
        .apply_scenario_command(2, &concede())
        .expect("the targeted player concedes while choosing");
    for _ in 0..4 {
        if engine.state.stack.is_empty() && engine.state.pending_resolution.is_none() {
            break;
        }
        // Nobody else may be asked to pay the departed player's cost (CR 800.4f).
        assert!(engine.state.pending_resolution.is_none());
        pass_priority_round(&mut engine);
    }
    assert!(engine.state.stack.is_empty() && engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.players[0].life, 20);
    assert_eq!(engine.state.players[1].life, 20);
}

// ---------------------------------------------------------------------------
// Warren Warleader: a modal "whenever you attack" ability.
// ---------------------------------------------------------------------------

fn choose_trigger_mode(mode_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: vec![SelectedSpellMode {
                mode_index,
                targets: Vec::new(),
            }],
            targets: Vec::new(),
        })),
    }
}

/// Grizzly Bears attack beside an unattacking Warleader and a planeswalker to defend.
fn attack_with_warleader_at_home(seed: u64) -> (GameEngine, u32, u32, u32) {
    let mut engine = engine_at_attack(seed, None);
    let warleader = inject_permanent_on_battlefield(&mut engine, 0, "warren_warleader");
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &declare_attackers(vec![bears]))
        .expect("attack with Grizzly Bears");
    let jace = inject_permanent_on_battlefield(&mut engine, 1, "jace_beleren");
    engine
        .state
        .objects
        .get_mut(&jace)
        .unwrap()
        .set_counter(CounterKind::Loyalty, 3);
    (engine, warleader, bears, jace)
}

#[test]
fn warren_warleader_puts_a_rabbit_onto_the_battlefield_attacking_a_chosen_defender() {
    let (mut engine, _, _, jace) = attack_with_warleader_at_home(321_501);
    engine
        .apply_scenario_command(0, &choose_trigger_mode(0))
        .expect("choose the Rabbit");
    engine.apply_scenario_command(0, &pass()).expect("pass");
    let batch = engine
        .apply_scenario_command(1, &pass())
        .expect("the ability resolves");
    let choice = find_resolution_choice(&batch).expect("the controller chooses what is attacked");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.combat_defender_options.len(), 2);
    let at_jace = choice
        .combat_defender_options
        .iter()
        .find(|option| {
            option
                .defender
                .as_ref()
                .is_some_and(|defender| defender.object_id == jace)
        })
        .cloned()
        .expect("Jace may be attacked");
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                    chosen_combat_defender: Some(at_jace),
                    ..Default::default()
                })),
            },
        )
        .expect("the Rabbit attacks Jace");
    let rabbits = battlefield_token_oids(&engine, 0, "rabbit_w_1_1");
    let [rabbit] = rabbits.as_slice() else {
        panic!("expected one Rabbit, got {rabbits:?}");
    };
    assert!(engine.state.objects[rabbit].tapped);
    let combat = engine.state.combat.as_ref().unwrap();
    assert!(combat.attacking.contains(rabbit));
    // The Rabbit was never declared as an attacker, so "whenever you attack" stays quiet.
    assert!(engine.state.stack.is_empty() && engine.state.pending_triggers.is_empty());
}

#[test]
fn warren_warleader_pumps_only_your_attacking_creatures_until_end_of_turn() {
    let (mut engine, warleader, bears, _) = attack_with_warleader_at_home(321_502);
    let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine
        .apply_scenario_command(0, &choose_trigger_mode(1))
        .expect("choose the pump");
    pass_both_players(&mut engine);
    let size =
        |engine: &GameEngine, oid| (engine.effective_power(oid), engine.effective_toughness(oid));
    assert_eq!(size(&engine, bears), (Some(3), Some(3)));
    assert_eq!(size(&engine, warleader), (Some(4), Some(4)));
    assert_eq!(size(&engine, opposing), (Some(2), Some(2)));
    assert!(battlefield_token_oids(&engine, 0, "rabbit_w_1_1").is_empty());
}
