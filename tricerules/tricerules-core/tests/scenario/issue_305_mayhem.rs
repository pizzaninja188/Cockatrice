//! Issue #305: Electro's Bolt and Spider-Islanders, cast from the graveyard with mayhem.
//!
//! CR 702.187b: as long as its owner discarded the card this turn, they may cast it from their
//! graveyard for the mayhem cost. CR 701.9a says what a discard is, CR 400.7 ends the permission
//! when the card changes zones, and the 2025-09-19 rulings keep normal timing and extra costs.
//! Expected values are the printed Oracle values.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::state::SpellCastMethod;
use tricerules_core::{EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, ruled_command::Cmd, CastMethod, CastSource, CostSelection,
    LegalZoneCastAction,
};

const BOLT: &str = "electros_bolt";
const ISLANDERS: &str = "spider-islanders";

fn engine_for(seed: u64, players: &[i32]) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(vec![vec!["island".into(); 40]; players.len()]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn engine(seed: u64) -> GameEngine {
    engine_for(seed, &[0, 1])
}

fn red(r: u32, c: u32) -> ManaGift {
    ManaGift {
        r,
        c,
        ..Default::default()
    }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32) {
    let pool = e.state.players[player].mana_pool.unrestricted();
    (pool.red, pool.colorless)
}

fn generation(e: &GameEngine, oid: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&oid)
        .copied()
        .unwrap_or(0)
}

/// The public-zone casts the engine offers `player` for `oid`.
fn offers(e: &mut GameEngine, player: i32, oid: u32) -> Vec<LegalZoneCastAction> {
    e.initial_response_batch().legal_by_player[&player]
        .zone_cast_actions
        .iter()
        .filter(|action| action.object_id == oid)
        .cloned()
        .collect()
}

fn mayhem(e: &GameEngine, oid: u32, targets: Vec<TargetRef>) -> CastSpell {
    CastSpell {
        source: Some(graveyard_cast_source(oid, generation(e, oid))),
        cast_method: CastMethod::Mayhem as i32,
        targets,
        ..Default::default()
    }
}

fn cast(e: &mut GameEngine, player: i32, spell: CastSpell) -> Result<RuledEventBatch, EngineError> {
    e.apply_scenario_command(
        player,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(spell)),
        },
    )
}

/// The engine neither offers the cast nor accepts it, even with the mana, and nothing changes.
fn assert_no_mayhem(e: &mut GameEngine, player: i32, oid: u32, targets: Vec<TargetRef>, why: &str) {
    assert_eq!(offers(e, player, oid), [], "{why}: no offer");
    let index = e.state.player_idx(player).unwrap();
    give_mana(e, player, red(1, 1));
    let before = (pool(e, index), generation(e, oid), e.state.stack.len());
    let zone = e.state.objects[&oid].zone;
    let command = mayhem(e, oid, targets);
    assert!(cast(e, player, command).is_err(), "{why}: rejected");
    assert_eq!(e.state.objects[&oid].zone, zone, "{why}");
    assert_eq!(
        (pool(e, index), generation(e, oid), e.state.stack.len()),
        before,
        "{why}: nothing was spent"
    );
}

/// Player 0 pays Tormenting Voice's additional cost with `oid` and resolves it.
fn discard_as_cost(e: &mut GameEngine, oid: u32) {
    inject_card_into_hand(e, 0, "tormenting_voice");
    give_mana(e, 0, red(1, 1));
    let slot = hand_index_for_card(e, 0, "tormenting_voice");
    let discarded = e.state.players[0].hand.iter().position(|&id| id == oid);
    let spell = CastSpell {
        source: Some(hand_cast_source(slot)),
        cast_method: CastMethod::Normal as i32,
        cost_selections: vec![CostSelection {
            cost_index: 0,
            selection: Some(Selection::HandIndex(discarded.expect("in hand") as u32)),
        }],
        ..Default::default()
    };
    cast(e, 0, spell).expect("cast Tormenting Voice");
    assert_eq!(e.state.stack.len(), 1, "the discard paid a cost");
}

/// Player 0's Mind Rot makes player 1 discard `oids`.
fn mind_rot(e: &mut GameEngine, oids: Vec<u32>) {
    inject_card_into_hand(e, 0, "mind_rot");
    give_mana(
        e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "mind_rot");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Mind Rot");
    pass_priority_round(e);
    e.apply_scenario_command(1, &submit_resolution_choice(oids))
        .expect("choose the discards");
}

/// Pass until `player`'s next main phase, discarding extra cards along the way.
fn advance_to_main1_of(e: &mut GameEngine, player: i32) {
    let start = e.state.turn_instance;
    for _ in 0..80 {
        resolve_cleanup_discards_if_any(e);
        if e.state.turn_instance != start
            && e.state.active_player_id() == player
            && e.state.turn_step == TurnStep::Main1
        {
            return;
        }
        pass_priority_round(e);
    }
    panic!("never reached the main phase of player {player}");
}

#[test]
fn a_card_discarded_as_a_cost_can_be_cast_for_its_mayhem_cost() {
    let mut e = engine(305_001);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    discard_as_cost(&mut e, bolt);
    assert_eq!(
        offers(&mut e, 0, bolt),
        [],
        "sorcery: the stack isn't empty"
    );
    resolve_entire_stack_two_player(&mut e);

    let offer = offers(&mut e, 0, bolt);
    assert_eq!(offer.len(), 1);
    assert_eq!(offer[0].cast_method, CastMethod::Mayhem as i32);
    assert_eq!(offer[0].cost, "{1}{R}");
    assert_eq!(offer[0].casting_permission_id, None);
    assert!(offer[0].needs_target);
    assert_eq!(offers(&mut e, 1, bolt), [], "only its owner discarded it");

    // One mana short, then a player as the target of a creature-only spell.
    give_mana(&mut e, 0, red(1, 0));
    let command = mayhem(&e, bolt, target_object(target));
    assert!(cast(&mut e, 0, command).is_err(), "the full cost is owed");
    assert_eq!(pool(&e, 0), (1, 0));
    give_mana(&mut e, 0, red(0, 1));
    let command = mayhem(&e, bolt, target_player(1));
    assert!(cast(&mut e, 0, command).is_err(), "target creature only");
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);

    let command = mayhem(&e, bolt, target_object(target));
    cast(&mut e, 0, command).expect("mayhem");
    assert_eq!(pool(&e, 0), (0, 0), "exactly {{1}}{{R}}, not {{2}}{{R}}");
    assert_eq!(
        e.state.stack.last().unwrap().cast_method,
        SpellCastMethod::Mayhem
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].damage, 4);
    // Unlike flashback, mayhem leaves the spell in the graveyard, as a new object (CR 400.7).
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
    assert_no_mayhem(&mut e, 0, bolt, target_object(target), "after resolving");
}

#[test]
fn a_card_discarded_by_an_effect_can_be_cast_and_becomes_a_permanent() {
    let mut e = engine(305_002);
    let islanders = inject_card_into_hand(&mut e, 0, ISLANDERS);
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    inject_card_into_hand(&mut e, 0, "faithless_looting");
    give_mana(&mut e, 0, red(1, 0));
    let slot = hand_index_for_card(&e, 0, "faithless_looting");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Faithless Looting");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![islanders, bolt]))
        .expect("discard both");

    assert_eq!(offers(&mut e, 0, islanders)[0].cost, "{1}{R}");
    assert!(offers(&mut e, 0, bolt)[0].needs_target);
    give_mana(&mut e, 0, red(1, 1));
    let untargeted = mayhem(&e, bolt, vec![]);
    assert!(cast(&mut e, 0, untargeted).is_err(), "it needs a target");
    let command = mayhem(&e, islanders, vec![]);
    cast(&mut e, 0, command).expect("mayhem");
    assert_eq!(pool(&e, 0), (0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&islanders].zone, Zone::Battlefield);
    assert_eq!(e.effective_power(islanders), Some(4));
    assert_eq!(e.effective_toughness(islanders), Some(3));
    assert!(e.state.objects[&islanders].summoning_sick);
}

#[test]
fn both_cards_are_ordinary_spells_from_hand_at_their_mana_cost() {
    let mut e = engine(305_003);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    let islanders = inject_card_into_hand(&mut e, 0, ISLANDERS);
    for (id, oid, targets) in [
        (BOLT, bolt, target_object(target)),
        (ISLANDERS, islanders, vec![]),
    ] {
        let slot = hand_index_for_card(&e, 0, id);
        e.state.players[0].mana_pool = Default::default();
        give_mana(&mut e, 0, red(1, 1));
        let from_hand = CastSpell {
            source: Some(hand_cast_source(slot)),
            cast_method: CastMethod::Mayhem as i32,
            targets: targets.clone(),
            ..Default::default()
        };
        assert!(
            cast(&mut e, 0, from_hand).is_err(),
            "{id}: mayhem casts only from a graveyard"
        );
        let normal = cast_spell(slot, targets);
        assert!(
            e.apply_scenario_command(0, &normal).is_err(),
            "{id}: the mana cost is owed from hand"
        );
        give_mana(&mut e, 0, red(0, if id == BOLT { 1 } else { 2 }));
        e.apply_scenario_command(0, &normal)
            .unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(pool(&e, 0), (0, 0), "{id}: exact mana cost");
        resolve_entire_stack_two_player(&mut e);
        // A resolved or destroyed card was never discarded.
        if id == BOLT {
            assert_eq!(e.state.objects[&target].damage, 4);
            assert_no_mayhem(&mut e, 0, oid, target_object(target), "resolved from hand");
        }
    }
    assert_eq!(e.state.objects[&islanders].zone, Zone::Battlefield);
}

#[test]
fn cards_put_into_the_graveyard_without_a_discard_have_no_mayhem() {
    let mut e = engine(305_004);
    // Destroyed: Electro's Bolt deals lethal damage to its owner's own Spider-Islanders.
    let destroyed = inject_permanent_on_battlefield(&mut e, 0, ISLANDERS);
    inject_card_into_hand(&mut e, 0, BOLT);
    give_mana(&mut e, 0, red(1, 2));
    let slot = hand_index_for_card(&e, 0, BOLT);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(destroyed)))
        .expect("cast Electro's Bolt");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&destroyed].zone, Zone::Graveyard);
    assert_no_mayhem(&mut e, 0, destroyed, vec![], "destroyed");

    // Sacrificed as Altar's Reap's additional cost.
    e.state.players[0].mana_pool = Default::default();
    let sacrificed = inject_permanent_on_battlefield(&mut e, 0, ISLANDERS);
    inject_card_into_hand(&mut e, 0, "altars_reap");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "altars_reap");
    let reap = CastSpell {
        source: Some(hand_cast_source(slot)),
        cast_method: CastMethod::Normal as i32,
        cost_selections: vec![CostSelection {
            cost_index: 0,
            selection: Some(Selection::PermanentId(sacrificed)),
        }],
        ..Default::default()
    };
    cast(&mut e, 0, reap).expect("cast Altar's Reap");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&sacrificed].zone, Zone::Graveyard);
    assert_no_mayhem(&mut e, 0, sacrificed, vec![], "sacrificed");

    // Milled: Thought Scour mills the top two cards of player 0's library.
    let milled = *e.state.players[0].library.front().unwrap();
    e.state.objects.get_mut(&milled).unwrap().card_id = ISLANDERS.into();
    inject_card_into_hand(&mut e, 0, "thought_scour");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "thought_scour");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(0)))
        .expect("cast Thought Scour");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&milled].zone, Zone::Graveyard);
    assert_no_mayhem(&mut e, 0, milled, vec![], "milled");
}

#[test]
fn a_discarded_card_that_changes_zones_loses_mayhem() {
    let mut e = engine(305_005);
    let islanders = inject_card_into_hand(&mut e, 0, ISLANDERS);
    discard_as_cost(&mut e, islanders);
    resolve_entire_stack_two_player(&mut e);
    let stale = mayhem(&e, islanders, vec![]);
    assert_eq!(offers(&mut e, 0, islanders).len(), 1);

    // Raise Dead returns it to hand; casting it and losing it puts a new object in the graveyard.
    inject_card_into_hand(&mut e, 0, "raise_dead");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "raise_dead");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(islanders)))
        .expect("cast Raise Dead");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&islanders].zone, Zone::Hand);
    assert_eq!(offers(&mut e, 0, islanders), []);
    give_mana(&mut e, 0, red(1, 3));
    let slot = hand_index_for_card(&e, 0, ISLANDERS);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast it from hand");
    resolve_entire_stack_two_player(&mut e);
    inject_card_into_hand(&mut e, 0, BOLT);
    give_mana(&mut e, 0, red(1, 2));
    let slot = hand_index_for_card(&e, 0, BOLT);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(islanders)))
        .expect("cast Electro's Bolt");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&islanders].zone, Zone::Graveyard);
    assert_no_mayhem(&mut e, 0, islanders, vec![], "left and came back");
    assert!(
        cast(&mut e, 0, stale).is_err(),
        "the old generation is stale"
    );

    // Discarding the new object is a new permission.
    inject_card_into_hand(&mut e, 0, "raise_dead");
    e.state.players[0].mana_pool = Default::default();
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "raise_dead");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(islanders)))
        .expect("cast Raise Dead again");
    resolve_entire_stack_two_player(&mut e);
    discard_as_cost(&mut e, islanders);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(offers(&mut e, 0, islanders).len(), 1);
}

#[test]
fn a_discard_replaced_with_exile_or_the_library_gives_no_graveyard_cast() {
    // Rest in Peace exiles the discarded card instead.
    let mut e = engine(305_006);
    inject_permanent_on_battlefield(&mut e, 1, "rest_in_peace");
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    discard_as_cost(&mut e, bolt);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Exile);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    assert_no_mayhem(&mut e, 0, bolt, target_object(target), "exiled");
    let from_exile = CastSpell {
        source: Some(CastSource {
            ..exile_cast_source(bolt, generation(&e, bolt))
        }),
        ..mayhem(&e, bolt, target_object(target))
    };
    assert!(cast(&mut e, 0, from_exile).is_err());

    // Library of Leng puts it on top of the library; milling it later is not a discard.
    let mut e = engine(305_007);
    inject_permanent_on_battlefield(&mut e, 1, "library_of_leng");
    let islanders = inject_card_into_hand(&mut e, 1, ISLANDERS);
    let island = *e.state.players[1].hand.first().unwrap();
    mind_rot(&mut e, vec![islanders, island]);
    while let Some(pending) = e.state.pending_resolution.as_ref() {
        let candidates = pending.presentation.candidates.clone();
        // Two yes/no destination choices, then the order of the cards on top of the library.
        let answer = if candidates.contains(&islanders) && candidates.len() == 2 {
            vec![islanders, island]
        } else {
            vec![1]
        };
        e.apply_scenario_command(1, &submit_resolution_choice(answer))
            .expect("Library of Leng");
    }
    assert_eq!(e.state.objects[&islanders].zone, Zone::Library);
    inject_card_into_hand(&mut e, 0, "thought_scour");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "thought_scour");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Thought Scour");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&islanders].zone, Zone::Graveyard);
    assert!(
        !e.state
            .turn_history
            .current
            .discarded_cards
            .contains(&(islanders, generation(&e, islanders))),
        "the milled card is not the discarded object"
    );
}

#[test]
fn cards_discarded_on_another_players_turn_wait_for_timing_they_never_get() {
    // Three players: player 0 makes player 1 discard, then the turn passes to player 1.
    let mut e = engine_for(305_008, &[0, 1, 2]);
    let target = inject_creature_with_stats(&mut e, 2, "grizzly_bears", 5, 5);
    let bolt = inject_card_into_hand(&mut e, 1, BOLT);
    let islanders = inject_card_into_hand(&mut e, 1, ISLANDERS);
    mind_rot(&mut e, vec![bolt, islanders]);
    e.apply_scenario_command(0, &pass()).expect("pass");
    assert_eq!(e.state.priority_player_id(), 1);
    assert_no_mayhem(&mut e, 1, bolt, target_object(target), "sorcery timing");
    assert_no_mayhem(&mut e, 1, islanders, vec![], "creature timing");

    advance_to_main1_of(&mut e, 1);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
    assert_no_mayhem(&mut e, 1, bolt, target_object(target), "a previous turn");
    assert_no_mayhem(&mut e, 1, islanders, vec![], "a previous turn");
}

#[test]
fn a_discard_from_your_own_previous_turn_or_cleanup_has_expired() {
    let mut e = engine(305_009);
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    discard_as_cost(&mut e, bolt);
    resolve_entire_stack_two_player(&mut e);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    assert_eq!(offers(&mut e, 0, bolt).len(), 1);

    // Discard Spider-Islanders to hand size in the cleanup step of the same turn.
    let islanders = inject_card_into_hand(&mut e, 0, ISLANDERS);
    while e.state.cleanup_discard_player.is_none() {
        pass_priority_round(&mut e);
    }
    let hand = &e.state.players[0].hand;
    let slot = hand.iter().position(|&id| id == islanders).unwrap();
    let excess = hand.len() - 7;
    let mut slots = vec![slot as u32];
    slots.extend((0..hand.len() as u32).filter(|&other| other != slot as u32));
    slots.truncate(excess);
    e.apply_scenario_command(0, &discard_cleanup_batch(slots))
        .expect("discard to hand size");
    assert_eq!(e.state.objects[&islanders].zone, Zone::Graveyard);
    assert_eq!(e.state.active_player_id(), 1, "no priority in cleanup");
    assert_eq!(offers(&mut e, 0, bolt), []);

    advance_to_main1_of(&mut e, 0);
    assert_no_mayhem(&mut e, 0, bolt, target_object(target), "last turn");
    assert_no_mayhem(&mut e, 0, islanders, vec![], "last turn's cleanup");
}

#[test]
fn cost_changes_apply_to_the_mayhem_cost() {
    // Goblin Electromancer: instant and sorcery spells you cast cost {1} less.
    let mut e = engine(305_010);
    inject_permanent_on_battlefield(&mut e, 0, "goblin_electromancer");
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    let islanders = inject_card_into_hand(&mut e, 0, ISLANDERS);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let sphinx = inject_permanent_on_battlefield(&mut e, 1, "sphinx_of_new_prahv");
    discard_as_cost(&mut e, bolt);
    resolve_entire_stack_two_player(&mut e);
    e.state.players[0].mana_pool = Default::default();
    discard_as_cost(&mut e, islanders);
    resolve_entire_stack_two_player(&mut e);
    e.state.players[0].mana_pool = Default::default();

    assert_eq!(offers(&mut e, 0, bolt)[0].generic_cost_reduction, 1);
    assert_eq!(offers(&mut e, 0, islanders)[0].generic_cost_reduction, 0);
    give_mana(&mut e, 0, red(1, 0));
    let command = mayhem(&e, islanders, vec![]);
    assert!(
        cast(&mut e, 0, command).is_err(),
        "a creature costs {{1}}{{R}}"
    );
    // Sphinx of New Prahv: your opponents' spells that target it cost {2} more.
    let command = mayhem(&e, bolt, target_object(sphinx));
    assert!(cast(&mut e, 0, command.clone()).is_err());
    assert_eq!(pool(&e, 0), (1, 0));
    give_mana(&mut e, 0, red(0, 2));
    cast(&mut e, 0, command).expect("{1}{R} plus {2} minus {1}");
    assert_eq!(pool(&e, 0), (0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&sphinx].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bear].damage, 0);

    // With the increase gone, a fresh discard costs only {R}.
    let second = inject_card_into_hand(&mut e, 0, BOLT);
    discard_as_cost(&mut e, second);
    resolve_entire_stack_two_player(&mut e);
    e.state.players[0].mana_pool = Default::default();
    give_mana(&mut e, 0, red(1, 0));
    let command = mayhem(&e, second, target_object(bear));
    cast(&mut e, 0, command).expect("reduced to {R}");
    assert_eq!(pool(&e, 0), (0, 0));
}

#[test]
fn a_countered_mayhem_spell_stays_in_the_graveyard_without_mayhem() {
    let mut e = engine(305_011);
    let islanders = inject_card_into_hand(&mut e, 0, ISLANDERS);
    discard_as_cost(&mut e, islanders);
    resolve_entire_stack_two_player(&mut e);
    give_mana(&mut e, 0, red(1, 1));
    let command = mayhem(&e, islanders, vec![]);
    cast(&mut e, 0, command).expect("mayhem");
    inject_card_into_hand(&mut e, 1, "counterspell");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &pass()).expect("pass");
    let slot = hand_index_for_card(&e, 1, "counterspell");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(islanders)))
        .expect("counter it");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&islanders].zone, Zone::Graveyard);
    assert_no_mayhem(&mut e, 0, islanders, vec![], "countered");
}

#[test]
fn a_copy_of_a_mayhem_spell_resolves_and_leaves_the_card_alone() {
    let mut e = engine(305_012);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    discard_as_cost(&mut e, bolt);
    resolve_entire_stack_two_player(&mut e);
    give_mana(&mut e, 0, red(1, 1));
    let command = mayhem(&e, bolt, target_object(target));
    cast(&mut e, 0, command).expect("mayhem");
    inject_card_into_hand(&mut e, 0, "twincast");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "twincast");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(bolt)))
        .expect("cast Twincast");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![target]))
        .expect("keep the copy's target");
    let copy = e.state.stack.last().unwrap();
    assert!(copy.is_copy);
    // CR 707.10: the copy has the choice to pay the mayhem cost, though it was never cast.
    assert_eq!(copy.cast_method, SpellCastMethod::Mayhem);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].damage, 8);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
}

#[test]
fn electros_bolt_does_nothing_when_its_target_is_gone() {
    let mut e = engine(305_013);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let bolt = inject_card_into_hand(&mut e, 0, BOLT);
    discard_as_cost(&mut e, bolt);
    resolve_entire_stack_two_player(&mut e);
    give_mana(&mut e, 0, red(1, 1));
    let command = mayhem(&e, bolt, target_object(target));
    cast(&mut e, 0, command).expect("mayhem");
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, red(1, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("kill the target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
}

#[test]
fn mayhem_replays_deterministically() {
    let play = || {
        let mut e = engine(305_014);
        let islanders = inject_card_into_hand(&mut e, 0, ISLANDERS);
        discard_as_cost(&mut e, islanders);
        resolve_entire_stack_two_player(&mut e);
        give_mana(&mut e, 0, red(1, 1));
        let command = mayhem(&e, islanders, vec![]);
        let batch = cast(&mut e, 0, command).expect("mayhem");
        resolve_entire_stack_two_player(&mut e);
        (
            batch.events,
            e.state.turn_history.clone(),
            e.state.players[0].hand.clone(),
            e.state.players[0].battlefield.clone(),
        )
    };
    assert_eq!(play(), play());
}
