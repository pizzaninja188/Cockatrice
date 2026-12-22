//! Actual-card scenarios for the queue-v133 three-family batch.
//!
//! * `q133-01-nonmana-self-pump`: Devouring Swarm, Fallen Angel, Tireless Tribe;
//! * `q133-02-sacrifice-self-value`: Brindle Boar, Sunbeam Spellbomb, Witching Well;
//! * `q133-03-conditional-self-pump`: Backwoods Survivalists, Inquisitor's Ox,
//!   Vedalken Infiltrator.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/115.3 (targets), 118.3/701.21a (sacrifice and discard costs), 119.3 (life gain),
//! 121.1 (draw), 122.1a (counters), 509.1b (blocking restrictions), 514.2 (cleanup expiry),
//! 601.2/602.1/602.2 (cast and activation), 603.6a (enters trigger), 611.2a (until-end-of-turn
//! effects), 611.3a/613.4c (live static conditions and layer-7c P/T), 701.22a-b (scry) and
//! 702.9a-b (flying).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::{TurnStep, Zone};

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

/// Build a cost-paying activation with the source's current zone-change generation, matching the
/// engine's stale-source guard.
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

/// Answer the Witching Well enters-the-battlefield Scry 2, putting `bottom` on the bottom and
/// keeping the other revealed card on top.
fn resolve_scry_put_on_bottom(e: &mut GameEngine, revealed: &[u32], bottom: u32) {
    semantic::complete(e, 32, |engine| {
        let pending = engine.state.pending_resolution.as_ref()?;
        let chosen = match &pending.continuation {
            ResolutionContinuation::LibraryPartition {
                stage: PendingLibraryPartitionStage::ChooseDestination,
                kind: PendingLibraryPartitionKind::Scry,
                ..
            } => {
                assert_eq!(
                    pending.presentation.candidates.len(),
                    revealed.len(),
                    "the entry trigger reveals exactly two cards"
                );
                for object in revealed {
                    assert!(
                        pending.presentation.candidates.contains(object),
                        "the scry 2 candidates include both placed cards"
                    );
                }
                vec![bottom]
            }
            ResolutionContinuation::LibraryPartition {
                stage: PendingLibraryPartitionStage::OrderTop,
                kind: PendingLibraryPartitionKind::Scry,
                ..
            } => pending.presentation.candidates.clone(),
            _ => return None,
        };
        Some((pending.deciding_player, submit_resolution_choice(chosen)))
    })
    .require_exercised();
}

// ── 01 non-mana cost self-pump ────────────────────────────────────────────

#[test]
fn q133_nonmana_self_pump_devouring_swarm_exact_sacrifice_and_pump() {
    let mut e = engine(
        133_010_001,
        &["devouring_swarm", "grizzly_bears"],
        &["grizzly_bears"],
    );
    let swarm = move_ready_to_battlefield(&mut e, 0, "devouring_swarm");
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert!(
        e.effective_has_keyword(swarm, Keyword::Flying),
        "the printed Flying keyword is independent of the activation"
    );
    assert_eq!(
        (e.effective_power(swarm), e.effective_toughness(swarm)),
        (Some(2), Some(1)),
        "printed 2/1"
    );
    e.apply_scenario_command(
        0,
        &activate_with_costs(
            &e,
            swarm,
            0,
            vec![],
            vec![permanent_cost_selection(0, enemy)],
        ),
    )
    .expect_err("an opponent's creature cannot pay the sacrifice cost");
    assert_eq!(e.state.objects[&enemy].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&swarm].zone,
        Zone::Battlefield,
        "a rejected cost leaves the source on the battlefield"
    );
    assert!(e.state.stack.is_empty());

    e.apply_scenario_command(
        0,
        &activate_with_costs(
            &e,
            swarm,
            0,
            vec![],
            vec![permanent_cost_selection(0, fodder)],
        ),
    )
    .expect("sacrifice a controlled creature as the cost");
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "CR 701.21a: the sacrificed creature is in the graveyard before resolution"
    );
    assert_eq!(e.state.stack.len(), 1, "the ability remains on the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(swarm), e.effective_toughness(swarm)),
        (Some(3), Some(2)),
        "the printed +1/+1 applies to the source"
    );
    assert_eq!(
        (e.effective_power(enemy), e.effective_toughness(enemy)),
        (Some(2), Some(2)),
        "only the source is pumped"
    );
    advance_to_main1_for(&mut e, 0);
    assert_eq!(
        (e.effective_power(swarm), e.effective_toughness(swarm)),
        (Some(2), Some(1)),
        "CR 514.2: the pump expires during cleanup"
    );

    // The shared sacrifice filter does not exclude the source for Devouring Swarm either.
    let mut self_sacrifice = engine(133_010_002, &["devouring_swarm"], &[]);
    let swarm = move_ready_to_battlefield(&mut self_sacrifice, 0, "devouring_swarm");
    self_sacrifice
        .apply_scenario_command(
            0,
            &activate_with_costs(
                &self_sacrifice,
                swarm,
                0,
                vec![],
                vec![permanent_cost_selection(0, swarm)],
            ),
        )
        .expect("Devouring Swarm may sacrifice itself as the cost");
    assert_eq!(self_sacrifice.state.objects[&swarm].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut self_sacrifice);
    assert!(self_sacrifice.state.stack.is_empty());
}

#[test]
fn q133_nonmana_self_pump_fallen_angel_self_sacrifice_and_bonus() {
    let mut e = engine(
        133_011_001,
        &["fallen_angel", "grizzly_bears"],
        &["grizzly_bears"],
    );
    let angel = move_ready_to_battlefield(&mut e, 0, "fallen_angel");
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(e.effective_has_keyword(angel, Keyword::Flying));
    e.apply_scenario_command(
        0,
        &activate_with_costs(
            &e,
            angel,
            0,
            vec![],
            vec![permanent_cost_selection(0, fodder)],
        ),
    )
    .expect("sacrifice another controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(angel), e.effective_toughness(angel)),
        (Some(5), Some(4)),
        "printed +2/+1 on a 3/3"
    );
    advance_to_main1_for(&mut e, 0);
    assert_eq!(
        (e.effective_power(angel), e.effective_toughness(angel)),
        (Some(3), Some(3)),
        "CR 514.2: the pump expires"
    );

    // Pinned 2004-10-04 ruling: Fallen Angel can sacrifice itself. It is then no longer on the
    // battlefield to receive the bonus, but the activation is legal and resolves.
    let mut self_sacrifice = engine(133_011_002, &["fallen_angel"], &[]);
    let angel = move_ready_to_battlefield(&mut self_sacrifice, 0, "fallen_angel");
    self_sacrifice
        .apply_scenario_command(
            0,
            &activate_with_costs(
                &self_sacrifice,
                angel,
                0,
                vec![],
                vec![permanent_cost_selection(0, angel)],
            ),
        )
        .expect("the source may sacrifice itself");
    assert_eq!(self_sacrifice.state.objects[&angel].zone, Zone::Graveyard);
    assert_eq!(self_sacrifice.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut self_sacrifice);
    assert!(self_sacrifice.state.stack.is_empty());
}

#[test]
fn q133_nonmana_self_pump_tireless_tribe_discard_and_exact_pump() {
    let mut e = engine(133_012_001, &["tireless_tribe"], &[]);
    let tribe = move_ready_to_battlefield(&mut e, 0, "tireless_tribe");
    let discarded = inject_card_into_hand(&mut e, 0, "forest");
    let slot = e.state.players[0]
        .hand
        .iter()
        .position(|object| *object == discarded)
        .expect("injected card in hand");
    assert_eq!(
        (e.effective_power(tribe), e.effective_toughness(tribe)),
        (Some(1), Some(1)),
        "printed 1/1"
    );
    e.apply_scenario_command(
        0,
        &activate_with_costs(
            &e,
            tribe,
            0,
            vec![],
            vec![hand_cost_selection(0, slot as u32)],
        ),
    )
    .expect("discard a card as the cost");
    assert_eq!(
        e.state.objects[&discarded].zone,
        Zone::Graveyard,
        "CR 701.9: the discarded card moves to the graveyard as the cost is paid"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(tribe), e.effective_toughness(tribe)),
        (Some(1), Some(5)),
        "the printed +0/+4 applies to the source"
    );
    advance_to_main1_for(&mut e, 0);
    assert_eq!(
        (e.effective_power(tribe), e.effective_toughness(tribe)),
        (Some(1), Some(1)),
        "CR 514.2: the pump expires"
    );

    let mut no_choice = engine(133_012_002, &["tireless_tribe"], &[]);
    let tribe = move_ready_to_battlefield(&mut no_choice, 0, "tireless_tribe");
    apply_ability(&mut no_choice, 0, tribe, 0, vec![])
        .expect_err("the discard cost needs a selected physical card");
    assert_eq!(no_choice.state.objects[&tribe].zone, Zone::Battlefield);
    assert_eq!(
        (
            no_choice.effective_power(tribe),
            no_choice.effective_toughness(tribe)
        ),
        (Some(1), Some(1)),
        "no pump occurs without the cost"
    );
    assert!(no_choice.state.stack.is_empty());
}

// ── 02 sacrifice-self value ──────────────────────────────────────────────

#[test]
fn q133_sacrifice_self_value_brindle_boar_gains_four_and_no_combat_damage() {
    let mut e = game_start_engine(133_020_001, &["brindle_boar"], &["grizzly_bears"]);
    advance_to_declare_attackers(&mut e);
    let boar = inject_creature_on_battlefield(&mut e, 0, "brindle_boar");
    e.apply_scenario_command(0, &declare_attackers(vec![boar]))
        .expect("attack with Brindle Boar");
    e.apply_scenario_command(0, &pass())
        .expect("active player pass in declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass reaches declare blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    let life_before = e.state.players[0].life;
    e.apply_scenario_command(0, &activate_with_costs(&e, boar, 0, vec![], vec![]))
        .expect("sacrifice Brindle Boar at instant timing");
    assert_eq!(e.state.objects[&boar].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].life, life_before,
        "life gain waits for resolution"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        life_before + 4,
        "the printed 4 life"
    );
    for _ in 0..4 {
        if e.state.turn_step == TurnStep::Main2 {
            break;
        }
        pass_both_players(&mut e);
    }
    assert_eq!(
        e.state.turn_step,
        TurnStep::Main2,
        "the combat damage step was reached before the life total is read"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "pinned 2010-08-15 ruling: the sacrificed attacker deals no combat damage"
    );
}

#[test]
fn q133_sacrifice_self_value_sunbeam_spellbomb_two_modes() {
    let mut life_engine = engine(133_021_001, &["sunbeam_spellbomb"], &[]);
    give_mana(
        &mut life_engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut life_engine, 0, "sunbeam_spellbomb");
    let slot = hand_index_for_card(&life_engine, 0, "sunbeam_spellbomb");
    life_engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Sunbeam Spellbomb for {1}");
    resolve_entire_stack_two_player(&mut life_engine);
    let bomb = battlefield_object_for_card(&life_engine, 0, "sunbeam_spellbomb");
    let life_before = life_engine.state.players[0].life;
    give_mana(
        &mut life_engine,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut life_engine, 0, bomb, 0, vec![])
        .expect("activate {W}, Sacrifice: gain 5 life");
    assert_eq!(life_engine.state.objects[&bomb].zone, Zone::Graveyard);
    assert_eq!(
        life_engine.state.players[0].life, life_before,
        "life gain waits for resolution"
    );
    assert_eq!(life_engine.state.players[0].mana_pool, Default::default());
    resolve_entire_stack_two_player(&mut life_engine);
    assert_eq!(
        life_engine.state.players[0].life,
        life_before + 5,
        "the printed 5 life"
    );

    let mut draw_engine = engine(133_021_002, &["sunbeam_spellbomb"], &[]);
    give_mana(
        &mut draw_engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut draw_engine, 0, "sunbeam_spellbomb");
    let slot = hand_index_for_card(&draw_engine, 0, "sunbeam_spellbomb");
    draw_engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Sunbeam Spellbomb for {1}");
    resolve_entire_stack_two_player(&mut draw_engine);
    let bomb = battlefield_object_for_card(&draw_engine, 0, "sunbeam_spellbomb");
    let hand_before = draw_engine.state.players[0].hand.len();
    give_mana(
        &mut draw_engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut draw_engine, 0, bomb, 1, vec![])
        .expect("activate {1}, Sacrifice: draw a card");
    assert_eq!(draw_engine.state.objects[&bomb].zone, Zone::Graveyard);
    assert_eq!(draw_engine.state.players[0].mana_pool, Default::default());
    resolve_entire_stack_two_player(&mut draw_engine);
    assert_eq!(
        draw_engine.state.players[0].hand.len(),
        hand_before + 1,
        "the printed one-card draw"
    );

    let mut unpaid = engine(133_021_003, &["sunbeam_spellbomb"], &[]);
    let bomb = move_ready_to_battlefield(&mut unpaid, 0, "sunbeam_spellbomb");
    let life_before = unpaid.state.players[0].life;
    apply_ability(&mut unpaid, 0, bomb, 0, vec![]).expect_err("the {W} cost is required");
    assert_eq!(unpaid.state.objects[&bomb].zone, Zone::Battlefield);
    assert_eq!(unpaid.state.players[0].life, life_before);
    assert!(unpaid.state.stack.is_empty());
}

#[test]
fn q133_sacrifice_self_value_witching_well_scrys_then_draws_two() {
    let mut e = engine(133_022_001, &["witching_well"], &[]);
    let top = place_top(&mut e, 0, &["forest", "mountain"]);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "witching_well");
    let slot = hand_index_for_card(&e, 0, "witching_well");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Witching Well for {U}");
    resolve_scry_put_on_bottom(&mut e, &top, top[0]);
    assert_eq!(
        e.state.players[0].library.front(),
        Some(&top[1]),
        "the kept scry card stays on top"
    );
    assert_eq!(
        e.state.players[0].library.back(),
        Some(&top[0]),
        "the chosen scry card goes to the bottom"
    );
    let well = battlefield_object_for_card(&e, 0, "witching_well");
    let hand_before = e.state.players[0].hand.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, well, 0, vec![]).expect("activate {3}{U}, Sacrifice: draw two cards");
    assert_eq!(e.state.objects[&well].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].mana_pool, Default::default());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 2,
        "the printed two-card draw"
    );
    assert!(
        e.state.players[0].hand.contains(&top[1]),
        "the kept scry card is the first card drawn"
    );
}

// ── 03 conditional static self-pump ──────────────────────────────────────

#[test]
fn q133_conditional_self_pump_backwoods_survivalists_counts_types() {
    let mut e = engine(133_030_001, &["backwoods_survivalists"], &[]);
    let card = move_ready_to_battlefield(&mut e, 0, "backwoods_survivalists");
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(3)),
        "printed 4/3 while delirium is off"
    );
    assert!(!e.effective_has_keyword(card, Keyword::Trample));
    inject_graveyard_card(&mut e, 0, "ornithopter"); // artifact and creature
    inject_graveyard_card(&mut e, 0, "catalog"); // instant
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(3)),
        "three card types are not enough"
    );
    assert!(!e.effective_has_keyword(card, Keyword::Trample));
    // Pinned 2016-04-08 ruling (Inquisitor's Ox cycle): three cards with four card types enable
    // delirium. Ornithopter is an artifact creature, Catalog an instant, Divination a sorcery.
    inject_graveyard_card(&mut e, 0, "divination");
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(4)),
        "four card types enable the printed +1/+1"
    );
    assert!(
        e.effective_has_keyword(card, Keyword::Trample),
        "the same condition grants trample"
    );
}

#[test]
fn q133_conditional_self_pump_inquisitors_ox_vigilance_after_attackers() {
    let mut e = engine(133_031_001, &["inquisitors_ox"], &["grizzly_bears"]);
    inject_graveyard_card(&mut e, 0, "ornithopter"); // artifact and creature
    inject_graveyard_card(&mut e, 0, "catalog"); // instant
    let ox = move_ready_to_battlefield(&mut e, 0, "inquisitors_ox");
    assert_eq!(
        (e.effective_power(ox), e.effective_toughness(ox)),
        (Some(2), Some(5)),
        "printed 2/5 while delirium is off"
    );
    assert!(!e.effective_has_keyword(ox, Keyword::Vigilance));
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![ox]))
        .expect("attack with Inquisitor's Ox");
    assert!(
        e.state.objects[&ox].tapped,
        "declaring the attack taps the non-vigilant Ox"
    );
    // Pinned 2016-04-08 ruling: gaining vigilance after attackers are declared does not untap.
    inject_graveyard_card(&mut e, 0, "divination");
    assert_eq!(
        (e.effective_power(ox), e.effective_toughness(ox)),
        (Some(3), Some(5)),
        "four card types enable the printed +1/+0"
    );
    assert!(
        e.effective_has_keyword(ox, Keyword::Vigilance),
        "the same condition grants vigilance"
    );
    assert!(
        e.state.objects[&ox].tapped,
        "the Ox remains tapped; vigilance does not rewind the attack"
    );

    // With delirium already on, the printed vigilance keeps the Ox untapped as it attacks.
    let mut vigilant = engine(133_031_002, &["inquisitors_ox"], &["grizzly_bears"]);
    inject_graveyard_card(&mut vigilant, 0, "ornithopter");
    inject_graveyard_card(&mut vigilant, 0, "catalog");
    inject_graveyard_card(&mut vigilant, 0, "divination");
    let ox = move_ready_to_battlefield(&mut vigilant, 0, "inquisitors_ox");
    assert!(vigilant.effective_has_keyword(ox, Keyword::Vigilance));
    vigilant
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut vigilant);
    vigilant
        .apply_scenario_command(0, &declare_attackers(vec![ox]))
        .expect("attack with a vigilant Inquisitor's Ox");
    assert!(
        !vigilant.state.objects[&ox].tapped,
        "the printed vigilance keeps the attacker untapped"
    );
}

#[test]
fn q133_conditional_self_pump_vedalken_infiltrator_evasion_and_metalcraft() {
    let mut combat = engine(133_032_001, &["vedalken_infiltrator"], &["grizzly_bears"]);
    let infiltrator = move_ready_to_battlefield(&mut combat, 0, "vedalken_infiltrator");
    let blocker = inject_creature_on_battlefield(&mut combat, 1, "grizzly_bears");
    combat
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut combat);
    combat
        .apply_scenario_command(0, &declare_attackers(vec![infiltrator]))
        .expect("attack with Vedalken Infiltrator");
    pass_both_players(&mut combat);
    let legal = &combat.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == infiltrator && pair.blocker_id == blocker),
        "CR 509.1b: the printed restriction leaves no legal block"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut combat, 0, infiltrator),
        vec!["Can't be blocked"],
        "the blocking restriction is published"
    );

    let mut e = engine(133_032_002, &["vedalken_infiltrator"], &[]);
    let infiltrator = move_ready_to_battlefield(&mut e, 0, "vedalken_infiltrator");
    assert_eq!(
        (
            e.effective_power(infiltrator),
            e.effective_toughness(infiltrator)
        ),
        (Some(1), Some(3)),
        "printed 1/3 with fewer than three artifacts"
    );
    let first = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let second = inject_permanent_on_battlefield(&mut e, 0, "darksteel_relic");
    assert_eq!(
        e.effective_power(infiltrator),
        Some(1),
        "two artifacts do not enable metalcraft"
    );
    let third = inject_permanent_on_battlefield(&mut e, 0, "mind_stone");
    assert_eq!(
        (
            e.effective_power(infiltrator),
            e.effective_toughness(infiltrator)
        ),
        (Some(2), Some(3)),
        "three artifacts enable the printed +1/+0"
    );
    move_permanent_to_graveyard(&mut e, 0, third);
    assert_eq!(
        e.effective_power(infiltrator),
        Some(1),
        "the condition is reevaluated continuously"
    );
    assert_eq!(
        (e.state.objects[&first].zone, e.state.objects[&second].zone),
        (Zone::Battlefield, Zone::Battlefield)
    );
}
