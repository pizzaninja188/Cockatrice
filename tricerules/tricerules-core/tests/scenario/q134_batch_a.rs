//! Actual-card scenarios for the queue-v134 three-family batch.
//!
//! * `q134-01-etb-triggers`: Maggot Carrier, Prosperous Pirates, Jewel Thief, Interceptor Mechan;
//! * `q134-02-draw-discard`: Daily Bugle Newspaper, Dangerous Wager, Mystic Meditation,
//!   Rummaging Goblin;
//! * `q134-03-flying-riders`: Ambush Paratrooper, Shatterwing Pegasus, Skyreach Manta,
//!   Sphinx of New Prahv.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 111.1/111.10 (Treasure tokens), 118.3 (costs), 119.3 (life loss), 121.1 (draw),
//! 122.1a (counters), 400.7/608.2b (zone changes and stale targets), 601.2/602.1/602.2 (cast and
//! activation), 603.4/603.6a (intervening-if and enters triggers), 608.2c (instruction order),
//! 701.9 (discard), 702.9a-b (flying), 702.10 (flash), 702.19 (trample), 702.20 (vigilance),
//! 702.44a-b (sunburst) and 704.5f (zero toughness).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChoiceKind, ChooseTriggerTarget, CostSelection, ResolutionChoiceRequired,
    RuledCommand, TargetRef, TargetRefKind,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let mut e = game_start_engine(seed, own, opposing);
    advance_to_main1_from_game_start(&mut e);
    e
}

fn game_start_engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
    ]);
    GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine")
}

fn plus_one_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object].counter_count(CounterKind::PlusOnePlusOne)
}

/// Pass through the rest of the active turn and the opponent's turn until `player` is back in
/// their first main phase on a later turn instance. Used to prove until-end-of-turn effects have
/// expired.
fn advance_to_main1_for(e: &mut GameEngine, player: i32) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..200 {
        if e.state.turn_instance > starting_turn
            && e.state.turn_step == TurnStep::Main1
            && e.state.active_player_id() == player
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority_player = e.state.priority_player_id();
        e.apply_scenario_command(priority_player, &pass())
            .expect("pass toward the requested main phase");
    }
    panic!("game did not reach player {player}'s next main phase");
}

fn advance_to_end_step(e: &mut GameEngine, active: i32) {
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main 1 to beginning of combat");
    e.apply_scenario_command(active, &primitive_yield())
        .expect("beginning of combat advance");
    if e.state.turn_step == TurnStep::DeclareAttackers {
        e.apply_scenario_command(active, &primitive_yield())
            .expect("declare no attackers");
    }
    e.apply_scenario_command(active, &primitive_yield())
        .expect("end combat to main 2");
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main 2 to end step");
    assert_eq!(e.state.turn_step, TurnStep::EndStep);
}

fn resolve_stack_collecting(e: &mut GameEngine) {
    while !e.state.stack.is_empty() {
        answer_trigger_order_in_engine_order(e);
        pass_both_players(e);
    }
}

fn choose_graveyard_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Graveyard as i32,
                ..Default::default()
            }],
            ..Default::default()
        })),
    }
}

fn place_top(e: &mut GameEngine, player: usize, ids: &[&str]) -> Vec<u32> {
    let objects: Vec<_> = ids
        .iter()
        .map(|id| inject_library_card(e, player, id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object| !objects.contains(object));
    for &object in objects.iter().rev() {
        e.state.players[player].library.push_front(object);
    }
    objects
}

fn activate_with_costs(
    e: &GameEngine,
    permanent_id: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
    costs: Vec<CostSelection>,
) -> RuledCommand {
    let mut command = activate_ability_with_costs(permanent_id, ability_index, targets, costs);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = e
        .state
        .zone_change_generation
        .get(&permanent_id)
        .copied()
        .unwrap_or(0);
    command
}

fn put_ready(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    move_ready_to_battlefield(e, player, card_id)
}

fn drive_to_choice(e: &mut GameEngine) -> ResolutionChoiceRequired {
    for _ in 0..40 {
        answer_trigger_order_in_engine_order(e);
        let player = e.state.priority_player_id();
        let batch = semantic::accepted(e, player, &pass());
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
    }
    panic!("resolution never parked on a choice");
}

// ── 01 enters-the-battlefield triggers ───────────────────────────────────

#[test]
fn q134_etb_triggers_maggot_carrier_drains_each_player_once() {
    let mut e = engine(134_010_001, &[], &["grizzly_bears"]);
    let carrier = put_ready(&mut e, 0, "maggot_carrier");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 19, "the controller loses 1 life");
    assert_eq!(e.state.players[1].life, 19, "the opponent loses 1 life");
    assert_eq!(
        (e.effective_power(carrier), e.effective_toughness(carrier)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    assert!(e.state.pending_resolution.is_none(), "no target is needed");

    // The trigger is an entry event, not a repeating drain.
    let mut later = engine(134_010_002, &[], &["grizzly_bears"]);
    put_ready(&mut later, 0, "maggot_carrier");
    resolve_entire_stack_two_player(&mut later);
    advance_to_main1_for(&mut later, 0);
    assert_eq!(later.state.players[0].life, 19);
    assert_eq!(later.state.players[1].life, 19);
}

#[test]
fn q134_etb_triggers_prosperous_pirates_creates_two_treasures() {
    let mut e = engine(134_011_001, &[], &["grizzly_bears"]);
    let pirates = put_ready(&mut e, 0, "prosperous_pirates");
    resolve_entire_stack_two_player(&mut e);
    let treasures = battlefield_token_oids(&e, 0, "treasure");
    assert_eq!(treasures.len(), 2, "exactly the printed two Treasures");
    assert!(
        battlefield_token_oids(&e, 1, "treasure").is_empty(),
        "the opponent receives no Treasure"
    );
    for treasure in treasures {
        assert_eq!(e.state.objects[&treasure].controller, 0);
        assert_eq!(e.state.objects[&treasure].zone, Zone::Battlefield);
    }
    assert_eq!(
        (e.effective_power(pirates), e.effective_toughness(pirates)),
        (Some(3), Some(4)),
        "printed 3/4 body"
    );
}

#[test]
fn q134_etb_triggers_jewel_thief_creates_one_treasure_and_keeps_keywords() {
    let mut e = engine(134_012_001, &[], &["grizzly_bears"]);
    let thief = put_ready(&mut e, 0, "jewel_thief");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        battlefield_token_oids(&e, 0, "treasure").len(),
        1,
        "exactly the printed one Treasure"
    );
    assert!(
        e.effective_has_keyword(thief, Keyword::Vigilance),
        "printed vigilance is effective"
    );
    assert!(
        e.effective_has_keyword(thief, Keyword::Trample),
        "printed trample is effective"
    );
    assert_eq!(
        (e.effective_power(thief), e.effective_toughness(thief)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert!(
        battlefield_token_oids(&e, 1, "treasure").is_empty(),
        "the opponent receives no Treasure"
    );
}

#[test]
fn q134_etb_triggers_interceptor_mechan_recovers_a_card_and_counts_void() {
    let mut e = engine(134_013_001, &[], &["grizzly_bears"]);
    let artifact = inject_graveyard_card(&mut e, 0, "sol_ring");
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let foreign = inject_graveyard_card(&mut e, 1, "chromatic_star");
    let mechan = put_ready(&mut e, 0, "interceptor_mechan");
    assert_eq!(e.state.pending_triggers.len(), 1);
    let key = u64::from(mechan) << 32;
    let candidates = &e.initial_response_batch().legal_by_player[&0].valid_targets_by_ability[&key]
        .groups[0]
        .valid_graveyard_ids;
    assert!(candidates.contains(&artifact), "own artifact is legal");
    assert!(candidates.contains(&creature), "own creature is legal");
    assert!(
        !candidates.contains(&foreign),
        "an opponent's graveyard is not"
    );
    assert!(
        e.apply_scenario_command(0, &choose_graveyard_target(foreign))
            .is_err(),
        "the opponent's artifact card cannot be chosen"
    );
    e.apply_scenario_command(0, &choose_graveyard_target(artifact))
        .expect("return the chosen own artifact card");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Hand,
        "the chosen card returns to its owner's hand"
    );
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Graveyard,
        "the unchosen own card stays in the graveyard"
    );
    assert_eq!(
        e.state.objects[&foreign].zone,
        Zone::Graveyard,
        "the opponent's card stays in its graveyard"
    );
    assert_eq!(plus_one_counters(&e, mechan), 0, "the ETB is not Void");
    assert!(
        e.effective_has_keyword(mechan, Keyword::Flying),
        "printed flying is effective"
    );

    // Void is an intervening-if on the end-step trigger. A real removal spell records the
    // battlefield departure in turn history; a direct fixture move would not.
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let murder = inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(fodder)))
        .expect("cast Murder");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&murder].zone, Zone::Graveyard);
    advance_to_end_step(&mut e, 0);
    resolve_stack_collecting(&mut e);
    assert_eq!(
        plus_one_counters(&e, mechan),
        1,
        "a nonland permanent left this turn"
    );

    // A stale graveyard target is not returned (CR 608.2b).
    let mut stale = engine(134_013_002, &[], &["grizzly_bears"]);
    let target = inject_graveyard_card(&mut stale, 0, "sol_ring");
    let mechan = put_ready(&mut stale, 0, "interceptor_mechan");
    stale
        .apply_scenario_command(0, &choose_graveyard_target(target))
        .expect("choose the card before it leaves the graveyard");
    stale.state.players[0]
        .graveyard
        .retain(|oid| *oid != target);
    stale.state.objects.get_mut(&target).unwrap().zone = Zone::Exile;
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&target].zone, Zone::Exile);
    assert_eq!(plus_one_counters(&stale, mechan), 0);

    // With nothing leaving the battlefield, Void is false.
    let mut none = engine(134_013_003, &[], &["grizzly_bears"]);
    let target = inject_graveyard_card(&mut none, 0, "grizzly_bears");
    put_ready(&mut none, 0, "interceptor_mechan");
    none.apply_scenario_command(0, &choose_graveyard_target(target))
        .expect("choose a graveyard card");
    resolve_entire_stack_two_player(&mut none);
    advance_to_end_step(&mut none, 0);
    resolve_stack_collecting(&mut none);
    let mechan = battlefield_object_for_card(&none, 0, "interceptor_mechan");
    assert_eq!(
        plus_one_counters(&none, mechan),
        0,
        "no permanent left and no spell was warped"
    );
}

// ── 02 draw / discard ────────────────────────────────────────────────────

#[test]
fn q134_draw_discard_daily_bugle_loots_and_creates_a_treasure() {
    let mut e = engine(134_020_001, &[], &["grizzly_bears"]);
    let bugle = put_ready(&mut e, 0, "daily_bugle_newspaper");
    let drawn = place_top(&mut e, 0, &["storm_crow"])[0];
    let discarded = inject_card_into_hand(&mut e, 0, "forest");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, bugle, 0, vec![]).expect("activate {2}, {T}");
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!(choice.deciding_player_id, 0, "only the controller chooses");
    assert_eq!(
        e.state.objects[&drawn].zone,
        Zone::Hand,
        "the draw resolved first"
    );
    assert!(
        battlefield_token_oids(&e, 0, "treasure").is_empty(),
        "the Treasure waits until after the discard instruction"
    );
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![discarded]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand, "drew one card");
    assert_eq!(
        e.state.objects[&discarded].zone,
        Zone::Graveyard,
        "discarded the chosen card"
    );
    assert_eq!(
        battlefield_token_oids(&e, 0, "treasure").len(),
        1,
        "created exactly one Treasure"
    );
    assert!(e.state.objects[&bugle].tapped, "the tap cost was paid");
    assert_eq!(e.state.players[0].mana_pool, Default::default());
    assert!(e.state.pending_resolution.is_none());

    // The {2} cost is mandatory.
    let mut unpaid = engine(134_020_002, &[], &[]);
    let bugle = put_ready(&mut unpaid, 0, "daily_bugle_newspaper");
    let hand_before = unpaid.state.players[0].hand.len();
    let library_before = unpaid.state.players[0].library.len();
    apply_ability(&mut unpaid, 0, bugle, 0, vec![]).expect_err("the {2} cost is required");
    assert!(!unpaid.state.objects[&bugle].tapped);
    assert!(unpaid.state.stack.is_empty());
    assert_eq!(unpaid.state.players[0].hand.len(), hand_before);
    assert_eq!(unpaid.state.players[0].library.len(), library_before);
    assert!(battlefield_token_oids(&unpaid, 0, "treasure").is_empty());
}

#[test]
fn q134_draw_discard_dangerous_wager_discards_the_hand_then_draws_two() {
    let mut e = engine(134_021_001, &[], &["grizzly_bears"]);
    let first = inject_card_into_hand(&mut e, 0, "forest");
    let second = inject_card_into_hand(&mut e, 0, "mountain");
    inject_card_into_hand(&mut e, 0, "dangerous_wager");
    let top = place_top(&mut e, 0, &["storm_crow", "island"]);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "dangerous_wager");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Dangerous Wager");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.pending_resolution.is_none(),
        "discarding the whole hand needs no choice"
    );
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand,
        top.to_vec(),
        "the two drawn cards are exactly the known top cards"
    );

    // Pinned 2012-05-01 ruling: an empty hand simply draws two.
    let mut empty = engine(134_021_002, &[], &["grizzly_bears"]);
    empty.state.players[0].hand.clear();
    inject_card_into_hand(&mut empty, 0, "dangerous_wager");
    let top = place_top(&mut empty, 0, &["storm_crow", "island"]);
    give_mana(
        &mut empty,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&empty, 0, "dangerous_wager");
    empty
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Dangerous Wager with an empty hand");
    resolve_entire_stack_two_player(&mut empty);
    assert_eq!(empty.state.players[0].hand, top.to_vec());
}

#[test]
fn q134_draw_discard_mystic_meditation_keeps_a_creature_choice() {
    let mut e = engine(134_022_001, &[], &["grizzly_bears"]);
    let creature = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let land = inject_card_into_hand(&mut e, 0, "island");
    inject_card_into_hand(&mut e, 0, "mystic_meditation");
    let drawn = place_top(&mut e, 0, &["storm_crow", "mountain", "forest"]);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "mystic_meditation");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mystic Meditation");
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![creature]));
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Graveyard,
        "one creature card satisfies the exception"
    );
    assert_eq!(
        e.state.objects[&land].zone,
        Zone::Hand,
        "the noncreature card is not discarded"
    );
    assert!(drawn
        .iter()
        .all(|oid| e.state.objects[oid].zone == Zone::Hand));

    // The 2015-02-25 ruling allows a creature card plus another card.
    let mut pair = engine(134_022_002, &[], &["grizzly_bears"]);
    let creature = inject_card_into_hand(&mut pair, 0, "grizzly_bears");
    let land = inject_card_into_hand(&mut pair, 0, "island");
    inject_card_into_hand(&mut pair, 0, "mystic_meditation");
    place_top(&mut pair, 0, &["storm_crow", "mountain", "forest"]);
    give_mana(
        &mut pair,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&pair, 0, "mystic_meditation");
    pair.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mystic Meditation");
    drive_to_choice(&mut pair);
    semantic::accepted(
        &mut pair,
        0,
        &submit_resolution_choice(vec![creature, land]),
    );
    assert_eq!(pair.state.objects[&creature].zone, Zone::Graveyard);
    assert_eq!(pair.state.objects[&land].zone, Zone::Graveyard);

    // Without a creature, two cards must be discarded.
    let mut two = engine(134_022_003, &[], &["grizzly_bears"]);
    let first = inject_card_into_hand(&mut two, 0, "island");
    let second = inject_card_into_hand(&mut two, 0, "mountain");
    inject_card_into_hand(&mut two, 0, "mystic_meditation");
    let drawn = place_top(&mut two, 0, &["island", "forest", "swamp"]);
    give_mana(
        &mut two,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&two, 0, "mystic_meditation");
    two.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mystic Meditation");
    let choice = drive_to_choice(&mut two);
    assert_eq!(choice.deciding_player_id, 0, "only the controller chooses");
    assert!(
        drawn
            .iter()
            .all(|oid| two.state.objects[oid].zone == Zone::Hand),
        "the three draws resolve before the discard choice"
    );
    assert!(
        two.apply_scenario_command(0, &submit_resolution_choice(vec![first]))
            .is_err(),
        "one noncreature card does not satisfy the two-card alternative"
    );
    semantic::accepted(&mut two, 0, &submit_resolution_choice(vec![first, second]));
    assert_eq!(two.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(two.state.objects[&second].zone, Zone::Graveyard);
}

#[test]
fn q134_draw_discard_rummaging_goblin_taps_and_discards_to_draw() {
    let mut e = engine(134_023_001, &[], &[]);
    let goblin = put_ready(&mut e, 0, "rummaging_goblin");
    let discarded = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let drawn = place_top(&mut e, 0, &["storm_crow"])[0];
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let slot = e.state.players[0]
        .hand
        .iter()
        .position(|object| *object == discarded)
        .expect("injected card in hand");
    e.apply_scenario_command(
        0,
        &activate_with_costs(
            &e,
            goblin,
            0,
            vec![],
            vec![hand_cost_selection(1, slot as u32)],
        ),
    )
    .expect("activate {T}, Discard: draw a card");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&goblin].tapped, "the tap cost was paid");
    assert_eq!(e.state.objects[&discarded].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the discarded cost is replaced by the drawn card"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert!(e.state.pending_resolution.is_none());

    // CR 118.3: an empty hand cannot pay the discard cost.
    let mut empty = engine(134_023_002, &[], &[]);
    let goblin = put_ready(&mut empty, 0, "rummaging_goblin");
    empty.state.players[0].hand.clear();
    let key = u64::from(goblin) << 32;
    let choices = &empty.initial_response_batch().legal_by_player[&0].cost_choices_by_ability[&key];
    assert!(
        !choices.non_mana_costs_payable,
        "the discard cost is not payable with an empty hand"
    );
    assert!(empty
        .apply_scenario_command(
            0,
            &activate_ability_with_costs(goblin, 0, vec![], vec![hand_cost_selection(1, 0)]),
        )
        .is_err());
    assert!(!empty.state.objects[&goblin].tapped);
    assert!(empty.state.stack.is_empty());
}

// ── 03 flying riders ─────────────────────────────────────────────────────

#[test]
fn q134_flying_riders_ambush_paratrooper_pumps_team_for_five() {
    let mut e = engine(134_030_001, &[], &["grizzly_bears"]);
    let paratrooper = put_ready(&mut e, 0, "ambush_paratrooper");
    let ally = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert!(e.effective_has_keyword(paratrooper, Keyword::Flash));
    assert!(e.effective_has_keyword(paratrooper, Keyword::Flying));
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 5,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, paratrooper, 0, vec![]).expect("activate {5}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(paratrooper),
            e.effective_toughness(paratrooper)
        ),
        (Some(2), Some(3)),
        "the source receives +1/+1"
    );
    assert_eq!(
        (e.effective_power(ally), e.effective_toughness(ally)),
        (Some(3), Some(3)),
        "another controlled creature receives +1/+1"
    );
    assert_eq!(
        (e.effective_power(enemy), e.effective_toughness(enemy)),
        (Some(2), Some(2)),
        "the opponent's creature is unaffected"
    );
    assert_eq!(e.state.players[0].mana_pool, Default::default());
    advance_to_main1_for(&mut e, 0);
    assert_eq!(
        (
            e.effective_power(paratrooper),
            e.effective_toughness(paratrooper)
        ),
        (Some(1), Some(2)),
        "CR 514.2: the pump expires"
    );

    let mut unpaid = engine(134_030_002, &[], &[]);
    let paratrooper = put_ready(&mut unpaid, 0, "ambush_paratrooper");
    apply_ability(&mut unpaid, 0, paratrooper, 0, vec![]).expect_err("the {5} cost is required");
    assert_eq!(
        (
            unpaid.effective_power(paratrooper),
            unpaid.effective_toughness(paratrooper)
        ),
        (Some(1), Some(2)),
        "a rejected activation does not pump"
    );
    assert!(unpaid.state.stack.is_empty());
}

#[test]
fn q134_flying_riders_shatterwing_pegasus_pumps_team_for_four_and_white() {
    let mut e = engine(134_031_001, &[], &["grizzly_bears"]);
    let pegasus = put_ready(&mut e, 0, "shatterwing_pegasus");
    let ally = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert!(e.effective_has_keyword(pegasus, Keyword::Flying));
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, pegasus, 0, vec![]).expect("activate {4}{W}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(pegasus), e.effective_toughness(pegasus)),
        (Some(3), Some(4)),
        "the source receives +1/+1"
    );
    assert_eq!(
        (e.effective_power(ally), e.effective_toughness(ally)),
        (Some(3), Some(3)),
        "another controlled creature receives +1/+1"
    );
    assert_eq!(
        (e.effective_power(enemy), e.effective_toughness(enemy)),
        (Some(2), Some(2)),
        "the opponent's creature is unaffected"
    );
    assert_eq!(e.state.players[0].mana_pool, Default::default());
    advance_to_main1_for(&mut e, 0);
    assert_eq!(
        (e.effective_power(pegasus), e.effective_toughness(pegasus)),
        (Some(2), Some(3)),
        "CR 514.2: the pump expires"
    );

    // The printed {W} is required; five generic mana is not the same cost.
    let mut wrong = engine(134_031_002, &[], &[]);
    let pegasus = put_ready(&mut wrong, 0, "shatterwing_pegasus");
    give_mana(
        &mut wrong,
        0,
        ManaGift {
            c: 5,
            ..Default::default()
        },
    );
    apply_ability(&mut wrong, 0, pegasus, 0, vec![]).expect_err("the {W} cost is required");
    assert_eq!(
        (
            wrong.effective_power(pegasus),
            wrong.effective_toughness(pegasus)
        ),
        (Some(2), Some(3))
    );
    assert!(wrong.state.stack.is_empty());
}

#[test]
fn q134_flying_riders_skyreach_manta_counts_colors_and_dies_at_zero() {
    let mut two = engine(134_032_001, &[], &[]);
    let manta = inject_card_into_hand(&mut two, 0, "skyreach_manta");
    give_mana(
        &mut two,
        0,
        ManaGift {
            w: 1,
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&two, 0, "skyreach_manta");
    two.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Skyreach Manta with two colors");
    resolve_entire_stack_two_player(&mut two);
    assert_eq!(two.state.objects[&manta].zone, Zone::Battlefield);
    assert_eq!(plus_one_counters(&two, manta), 2, "two colors spent");
    assert_eq!(
        (two.effective_power(manta), two.effective_toughness(manta)),
        (Some(2), Some(2)),
        "the counters raise the printed 0/0"
    );
    assert!(two.effective_has_keyword(manta, Keyword::Flying));

    let mut one = engine(134_032_002, &[], &[]);
    let manta = inject_card_into_hand(&mut one, 0, "skyreach_manta");
    give_mana(
        &mut one,
        0,
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&one, 0, "skyreach_manta");
    one.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Skyreach Manta with one color");
    resolve_entire_stack_two_player(&mut one);
    assert_eq!(plus_one_counters(&one, manta), 1, "one color spent");
    assert_eq!(
        (one.effective_power(manta), one.effective_toughness(manta)),
        (Some(1), Some(1))
    );

    let mut zero = engine(134_032_003, &[], &[]);
    let manta = inject_card_into_hand(&mut zero, 0, "skyreach_manta");
    give_mana(
        &mut zero,
        0,
        ManaGift {
            c: 5,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&zero, 0, "skyreach_manta");
    zero.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Skyreach Manta with colorless mana");
    resolve_entire_stack_two_player(&mut zero);
    assert_eq!(
        zero.state.objects[&manta].zone,
        Zone::Graveyard,
        "CR 704.5f: a 0/0 with no counters dies"
    );
}

#[test]
fn q134_flying_riders_sphinx_taxes_only_opponents() {
    let mut e = engine(134_033_001, &["unsummon"], &[]);
    let sphinx = put_ready(&mut e, 1, "sphinx_of_new_prahv");
    assert!(e.effective_has_keyword(sphinx, Keyword::Flying));
    assert!(e.effective_has_keyword(sphinx, Keyword::Vigilance));
    assert_eq!(
        (e.effective_power(sphinx), e.effective_toughness(sphinx)),
        (Some(4), Some(3)),
        "printed 4/3 body"
    );
    ensure_in_hand(&mut e, 0, "unsummon");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "unsummon");
    let error = e
        .apply_scenario_command(0, &cast_spell(slot, target_object(sphinx)))
        .expect_err("the opponent must pay {2} more");
    assert!(
        error.to_string().contains("mana"),
        "unexpected error: {error}"
    );
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.players[0].mana_pool.unrestricted().blue, 1);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &cast_spell(slot, target_object(sphinx)))
        .expect("paying the tax casts Unsummon");
    assert_eq!(e.state.stack.len(), 1);

    // The controller's own spell is not taxed (actors: Opponents).
    let mut own = engine(134_033_002, &["unsummon"], &[]);
    let sphinx = put_ready(&mut own, 0, "sphinx_of_new_prahv");
    ensure_in_hand(&mut own, 0, "unsummon");
    give_mana(
        &mut own,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&own, 0, "unsummon");
    own.apply_scenario_command(0, &cast_spell(slot, target_object(sphinx)))
        .expect("the controller pays no tax");
    assert_eq!(own.state.stack.len(), 1);
}
