//! Actual-card scenarios for the queue-v167 cohorts.
//!
//! * `q167-01-discard-cost-spells`: Mardu Outrider, Honor the God-Pharaoh, Quarrel's End.
//! * `q167-02-mass-damage-sweeps`: Inferno, Bloodfire Colossus, Pestilence Demon, Thrashing Wumpus.
//! * `q167-03-top-of-library-spells`: Uproot, Temporal Spring, Aura Extraction, Disempower.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use super::helpers::{first_player_mana, mana_gift};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::cost_selection::Selection;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, ChoiceKind, CostSelection, RuledCommand,
};

fn game(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("island", &[])]),
    )
}

/// Move both opening hands to the bottom of their owners' libraries so injected cards give exact
/// hand and library counts in the printed draw tests.
fn clear_hands(engine: &mut GameEngine) {
    for player in [0usize, 1] {
        let cards: Vec<u32> = engine.state.players[player].hand.drain(..).collect();
        for oid in cards {
            engine.state.objects.get_mut(&oid).expect("hand card").zone = Zone::Library;
            engine.state.players[player].library.push_back(oid);
        }
    }
}

/// Clear `player`'s library and seat `cards` with the first entry on top.
fn seed_library(engine: &mut GameEngine, player: usize, cards: &[&str]) -> Vec<u32> {
    engine.state.players[player].library.clear();
    cards
        .iter()
        .map(|card| inject_library_card(engine, player, card))
        .collect()
}

fn discard_hand_slot(slot: u32) -> Vec<CostSelection> {
    vec![CostSelection {
        cost_index: 0,
        selection: Some(Selection::HandIndex(slot)),
    }]
}

fn hand_zone_object_ability(engine: &GameEngine, object: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: object,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: engine
                .state
                .zone_change_generation
                .get(&object)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

fn activate_hand_ability(
    engine: &GameEngine,
    hand_index: usize,
    ability_index: u32,
) -> RuledCommand {
    let object = engine.state.players[0].hand[hand_index];
    hand_zone_object_ability(engine, object, ability_index)
}

fn inject_army(engine: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let army = inject_creature_on_battlefield(engine, player, card_id);
    let object = engine.state.objects.get_mut(&army).expect("Army object");
    object.power = None;
    object.toughness = None;
    object.set_counter(CounterKind::PlusOnePlusOne, 1);
    army
}

// ---------------------------------------------------------------------------
// Simplest canaries of each family.

#[test]
fn q167_canary_simplest_mardu_outrider_discards_to_cast_five_five() {
    let mut engine = game(167_001_001);
    clear_hands(&mut engine);
    let spell = inject_card_into_hand(&mut engine, 0, "mardu_outrider");
    let fodder = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(&mut engine, 0, mana_gift(0, 0, 2, 0, 0, 1));
    let card_slot = hand_index_for_card(&engine, 0, "mardu_outrider");
    let fodder_slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(card_slot, vec![], discard_hand_slot(fodder_slot as u32)),
        )
        .expect("cast Mardu Outrider discarding a card");
    assert_eq!(
        engine.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the discarded card is a cost paid before resolution"
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{1}}{{B}}{{B}} is consumed exactly"
    );
    assert_eq!(
        engine.state.stack.len(),
        1,
        "the creature spell is on the stack"
    );
    assert_eq!(engine.state.objects[&spell].zone, Zone::Stack);
    assert!(
        !engine.state.players[0].battlefield.contains(&spell),
        "the creature is not on the battlefield before resolution"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&spell].controller,
        engine.state.players[0].id
    );
    let characteristics = engine
        .characteristics(spell)
        .expect("Mardu Outrider characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Orc"));
    assert!(characteristics.has_type("Warrior"));
    assert_eq!(characteristics.colors, [Color::Black]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(5), Some(5)),
        "printed 5/5 body"
    );
    assert_eq!(
        engine.state.objects[&spell].damage, 0,
        "resolving a creature spell is not casting damage"
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "grizzly_bears"),
        1,
        "the discarded card remains in the graveyard"
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "mardu_outrider"),
        0,
        "the resolved creature spell did not go to the graveyard"
    );
}

#[test]
fn q167_canary_simplest_inferno_deals_six_to_each_creature_and_player() {
    let mut engine = game(167_002_001);
    clear_hands(&mut engine);
    let own_big = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 7, 7);
    let own_small = inject_creature_with_stats(&mut engine, 0, "savannah_lions", 5, 5);
    let opp_big = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 7, 7);
    let opp_small = inject_creature_with_stats(&mut engine, 1, "savannah_lions", 6, 6);
    let spell = inject_card_into_hand(&mut engine, 0, "inferno");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 2, 0, 5));
    let slot = hand_index_for_card(&engine, 0, "inferno");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Inferno without targets");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{5}}{{R}}{{R}} is consumed exactly"
    );
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&spell].zone,
        Zone::Graveyard,
        "the instant resolves into its owner's graveyard"
    );
    assert_eq!(
        engine.state.objects[&own_big].zone,
        Zone::Battlefield,
        "a 7/7 survives 6 damage"
    );
    assert_eq!(
        engine.state.objects[&own_big].damage, 6,
        "own surviving creature has exactly 6 marked damage"
    );
    assert_eq!(engine.state.objects[&opp_big].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&opp_big].damage, 6);
    assert_eq!(
        engine.state.objects[&own_small].zone,
        Zone::Graveyard,
        "a 5/5 dies to 6 damage"
    );
    assert_eq!(
        engine.state.objects[&opp_small].zone,
        Zone::Graveyard,
        "a 6/6 dies to lethal 6 damage"
    );
    assert_eq!(engine.state.players[0].life, 14, "controller loses 6 life");
    assert_eq!(engine.state.players[1].life, 14, "opponent loses 6 life");
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "inferno"),
        1,
        "one Inferno in the graveyard"
    );
    end_active_turn(&mut engine, 0);
    assert_eq!(
        engine.state.objects[&own_big].damage, 0,
        "marked damage clears during cleanup"
    );
    assert_eq!(engine.state.objects[&opp_big].damage, 0);
    assert_eq!(engine.state.players[0].life, 14);
    assert_eq!(engine.state.players[1].life, 14);
}

#[test]
fn q167_canary_simplest_uproot_puts_target_land_on_top() {
    let mut engine = game(167_003_001);
    clear_hands(&mut engine);
    let target = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let spell = inject_card_into_hand(&mut engine, 0, "uproot");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 1, 3));
    let slot = hand_index_for_card(&engine, 0, "uproot");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Uproot at a land");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{3}}{{G}} is consumed exactly"
    );
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&target].zone,
        Zone::Library,
        "the targeted land leaves the battlefield for its owner's library"
    );
    assert_eq!(
        engine.state.objects[&target].owner, engine.state.players[1].id,
        "the land remains owned by player 1"
    );
    assert_eq!(
        engine.state.players[1].library.front().copied(),
        Some(target),
        "the land is on top of its owner's library"
    );
    assert!(
        !engine.state.players[1].battlefield.contains(&target),
        "the land is no longer on the battlefield"
    );
    assert_eq!(
        engine.state.objects[&spell].zone,
        Zone::Graveyard,
        "the sorcery resolves into its owner's graveyard"
    );
    assert_eq!(count_card_id_in_graveyard(&engine, 0, "uproot"), 1);
}

// ---------------------------------------------------------------------------
// Hardest canaries of each family.

#[test]
fn q167_canary_hardest_honor_the_god_pharaoh_discards_draws_two_and_amasses() {
    let mut engine = game(167_011_001);
    clear_hands(&mut engine);
    let drawn = seed_library(&mut engine, 0, &["island", "mountain", "forest"]);
    let spell = inject_card_into_hand(&mut engine, 0, "honor_the_god-pharaoh");
    let fodder = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 1, 0, 2));
    let card_slot = hand_index_for_card(&engine, 0, "honor_the_god-pharaoh");
    let fodder_slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(card_slot, vec![], discard_hand_slot(fodder_slot as u32)),
        )
        .expect("cast Honor the God-Pharaoh discarding a card");
    assert_eq!(
        engine.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the discarded card is a cost paid before resolution"
    );
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}}{{R}} is consumed exactly"
    );
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&spell].zone,
        Zone::Graveyard,
        "the sorcery resolves into its owner's graveyard"
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "honor_the_god-pharaoh"),
        1
    );
    assert_eq!(
        engine.state.players[0].hand.len(),
        2,
        "exactly two cards drawn"
    );
    assert!(engine.state.players[0].hand.contains(&drawn[0]));
    assert!(engine.state.players[0].hand.contains(&drawn[1]));
    assert_eq!(
        engine.state.players[0].library.front().copied(),
        Some(drawn[2]),
        "the third seeded library card remains on top"
    );
    let armies = battlefield_token_oids(&engine, 0, "zombie_army_b_0_0");
    let [army] = armies.as_slice() else {
        panic!("Honor the God-Pharaoh must create exactly one Zombie Army token");
    };
    let object = &engine.state.objects[army];
    assert_eq!(object.owner, engine.state.players[0].id);
    assert_eq!(object.controller, engine.state.players[0].id);
    assert_eq!(
        object.counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        1,
        "amass Zombies 1 places exactly one +1/+1 counter"
    );
    let characteristics = engine.characteristics(*army).expect("Army characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Army"));
    assert!(characteristics.has_type("Zombie"));
    assert_eq!(characteristics.colors, [Color::Black]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(1), Some(1)),
        "base 0/0 plus one +1/+1 counter"
    );
    assert!(
        battlefield_token_oids(&engine, 1, "zombie_army_b_0_0").is_empty(),
        "only the spell's controller controls the new Army"
    );
}

#[test]
fn q167_canary_hardest_bloodfire_colossus_sacrifices_and_deals_six_to_all() {
    let mut engine = game(167_012_001);
    clear_hands(&mut engine);
    let own_big = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 7, 7);
    let own_small = inject_creature_with_stats(&mut engine, 0, "savannah_lions", 5, 5);
    let opp_big = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 7, 7);
    let opp_small = inject_creature_with_stats(&mut engine, 1, "savannah_lions", 6, 6);
    let spell = inject_card_into_hand(&mut engine, 0, "bloodfire_colossus");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 2, 0, 6));
    let slot = hand_index_for_card(&engine, 0, "bloodfire_colossus");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Bloodfire Colossus");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{6}}{{R}}{{R}} is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut engine);
    let colossus = battlefield_object_for_card(&engine, 0, "bloodfire_colossus");
    assert_eq!(colossus, spell);
    let characteristics = engine
        .characteristics(colossus)
        .expect("Bloodfire Colossus characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Giant"));
    assert_eq!(characteristics.colors, [Color::Red]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(6), Some(6)),
        "printed 6/6 body"
    );

    assert!(
        apply_ability(&mut engine, 0, colossus, 0, vec![]).is_err(),
        "without the {{R}} activation cost the ability is illegal"
    );
    assert_eq!(
        engine.state.objects[&colossus].zone,
        Zone::Battlefield,
        "a rejected activation does not sacrifice the creature"
    );
    assert!(engine.state.stack.is_empty());

    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 1, 0, 0));
    apply_ability(&mut engine, 0, colossus, 0, vec![]).expect("activate the sacrifice sweep");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "one red mana is consumed"
    );
    assert_eq!(
        engine.state.objects[&colossus].zone,
        Zone::Graveyard,
        "Sacrifice this creature is a cost paid immediately"
    );
    assert!(engine.state.players[0].graveyard.contains(&colossus));
    assert!(!engine.state.players[0].battlefield.contains(&colossus));
    assert_eq!(engine.state.stack.len(), 1, "the ability is on the stack");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&own_big].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&own_big].damage, 6);
    assert_eq!(engine.state.objects[&opp_big].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&opp_big].damage, 6);
    assert_eq!(engine.state.objects[&own_small].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&opp_small].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[0].life, 14, "controller loses 6 life");
    assert_eq!(engine.state.players[1].life, 14, "opponent loses 6 life");
    assert_eq!(
        engine.state.objects[&colossus].zone,
        Zone::Graveyard,
        "the sacrificed source remains in the graveyard after its ability resolves"
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "bloodfire_colossus"),
        1
    );
    assert!(engine.state.stack.is_empty());
}

#[test]
fn q167_canary_hardest_aura_extraction_cycles_and_puts_enchantment_on_top() {
    let mut engine = game(167_013_001);
    clear_hands(&mut engine);
    let target = inject_permanent_on_battlefield(&mut engine, 1, "crusade");
    let spell = inject_card_into_hand(&mut engine, 0, "aura_extraction");
    give_mana(&mut engine, 0, mana_gift(1, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&engine, 0, "aura_extraction");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Aura Extraction at an enchantment");
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{1}}{{W}} is consumed exactly"
    );
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&target].zone,
        Zone::Library,
        "the targeted enchantment moves to its owner's library"
    );
    assert_eq!(
        engine.state.players[1].library.front().copied(),
        Some(target),
        "the enchantment is on top of its owner's library"
    );
    assert_eq!(count_card_id_in_graveyard(&engine, 0, "aura_extraction"), 1);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);

    let mut cycling = game(167_013_002);
    clear_hands(&mut cycling);
    let drawn = seed_library(&mut cycling, 0, &["island", "mountain"]);
    let card = inject_card_into_hand(&mut cycling, 0, "aura_extraction");
    let hand_before = cycling.state.players[0].hand.len();
    let library_before = cycling.state.players[0].library.len();
    let spells_before = cycling.state.turn_history.current.spells_cast;
    give_mana(&mut cycling, 0, mana_gift(0, 0, 0, 0, 0, 2));
    let hand = hand_index_for_card(&cycling, 0, "aura_extraction");
    cycling
        .apply_scenario_command(0, &activate_hand_ability(&cycling, hand, 0))
        .expect("activate the printed cycling ability");
    assert_eq!(
        cycling.state.turn_history.current.spells_cast, spells_before,
        "the pinned 2008-10-01 ruling: cycling is an activated ability, not a spell cast"
    );
    assert_eq!(
        cycling.state.stack.len(),
        1,
        "exactly one ability on the stack"
    );
    assert_eq!(
        first_player_mana(&cycling),
        (0, 0, 0, 0, 0, 0),
        "cycling costs exactly {{2}}"
    );
    assert_eq!(
        cycling.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling discards the card as a cost before the ability resolves"
    );
    assert!(!cycling.state.players[0].hand.contains(&card));
    resolve_entire_stack_two_player(&mut cycling);
    assert_eq!(
        cycling.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling resolves with the card still in the graveyard"
    );
    assert_eq!(
        cycling.state.players[0].hand.len(),
        hand_before,
        "the discarded card is replaced by exactly one drawn card"
    );
    assert!(cycling.state.players[0].hand.contains(&drawn[0]));
    assert_eq!(cycling.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        cycling.state.players[0].library.front().copied(),
        Some(drawn[1])
    );
}

// ---------------------------------------------------------------------------
// Family 1: additional discard cost.

#[test]
fn q167_discard_cost_cards_require_exactly_one_other_card() {
    for (index, (id, gift)) in [
        ("mardu_outrider", mana_gift(0, 0, 2, 0, 0, 1)),
        ("honor_the_god-pharaoh", mana_gift(0, 0, 0, 1, 0, 2)),
        ("quarrels_end", mana_gift(0, 0, 0, 1, 0, 2)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut engine = game(167_020_000 + index as u64);
        clear_hands(&mut engine);
        give_mana(&mut engine, 0, gift);
        let spell = inject_card_into_hand(&mut engine, 0, id);
        let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
        let lion = inject_card_into_hand(&mut engine, 0, "savannah_lions");
        let card_slot = hand_index_for_card(&engine, 0, id);
        let bear_slot = hand_index_for_card(&engine, 0, "grizzly_bears");
        let lion_slot = hand_index_for_card(&engine, 0, "savannah_lions");
        let before_pool = first_player_mana(&engine);
        let before_hand = engine.state.players[0].hand.len();
        let before_command = engine.state.command_index;

        assert!(
            engine
                .apply_scenario_command(0, &cast_spell_with_costs(card_slot, vec![], vec![]))
                .is_err(),
            "{id}: the printed discard cost is mandatory"
        );
        let duplicate = vec![
            CostSelection {
                cost_index: 0,
                selection: Some(Selection::HandIndex(bear_slot as u32)),
            },
            CostSelection {
                cost_index: 0,
                selection: Some(Selection::HandIndex(lion_slot as u32)),
            },
        ];
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell_with_costs(card_slot, vec![], duplicate),)
                .is_err(),
            "{id}: exactly one card pays the single printed discard cost"
        );
        assert_eq!(
            first_player_mana(&engine),
            before_pool,
            "{id}: no mana is spent"
        );
        assert_eq!(
            engine.state.players[0].hand.len(),
            before_hand,
            "{id}: rejected casts change no hand size"
        );
        assert_eq!(
            engine.state.command_index, before_command,
            "{id}: rejected casts commit nothing"
        );
        assert_eq!(engine.state.objects[&spell].zone, Zone::Hand, "{id}");
        assert_eq!(engine.state.objects[&bear].zone, Zone::Hand, "{id}");
        assert_eq!(engine.state.objects[&lion].zone, Zone::Hand, "{id}");
        assert!(engine.state.stack.is_empty(), "{id}");

        // A card cannot discard itself to pay the spell's own additional cost.
        let mut lone = game(167_021_000 + index as u64);
        clear_hands(&mut lone);
        give_mana(&mut lone, 0, gift);
        let only = inject_card_into_hand(&mut lone, 0, id);
        let slot = hand_index_for_card(&lone, 0, id);
        assert!(
            lone.apply_scenario_command(
                0,
                &cast_spell_with_costs(slot, vec![], discard_hand_slot(slot as u32)),
            )
            .is_err(),
            "{id}: the spell cannot discard itself"
        );
        assert_eq!(lone.state.objects[&only].zone, Zone::Hand);
        assert_eq!(first_player_mana(&lone), before_pool);
        assert!(lone.state.stack.is_empty());
    }
}

#[test]
fn q167_honor_the_god_pharaoh_amasses_existing_and_multiple_armies() {
    let mut engine = game(167_022_001);
    clear_hands(&mut engine);
    seed_library(&mut engine, 0, &["island", "mountain", "forest"]);
    let goblin_army = inject_army(&mut engine, 0, "goblin_army_b_0_0");
    let zombie_army = inject_army(&mut engine, 0, "zombie_army_b_0_0");
    let opposing_army = inject_army(&mut engine, 1, "zombie_army_b_0_0");
    inject_card_into_hand(&mut engine, 0, "honor_the_god-pharaoh");
    inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 1, 0, 2));
    let card_slot = hand_index_for_card(&engine, 0, "honor_the_god-pharaoh");
    let fodder_slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(card_slot, vec![], discard_hand_slot(fodder_slot as u32)),
        )
        .expect("cast Honor the God-Pharaoh");
    let mut batch = pass_both_players_with_batch(&mut engine);
    let choice = loop {
        if let Some(choice) = find_resolution_choice(&batch) {
            break choice;
        }
        batch = pass_both_players_with_batch(&mut engine);
    };
    assert_eq!(
        choice.deciding_player_id, 0,
        "the spell's controller chooses"
    );
    assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
    assert_eq!(
        choice.candidate_object_ids.len(),
        2,
        "only the controller's two Armies are candidates"
    );
    assert!(choice.candidate_object_ids.contains(&goblin_army));
    assert!(choice.candidate_object_ids.contains(&zombie_army));
    assert!(!choice.candidate_object_ids.contains(&opposing_army));
    *engine
        .state
        .zone_change_generation
        .entry(zombie_army)
        .or_insert(0) += 1;
    assert!(
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![zombie_army]))
            .is_err(),
        "a stale Army choice is rejected"
    );
    assert!(engine.state.pending_resolution.is_some());
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![goblin_army]))
        .expect("choose the Goblin Army");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&goblin_army].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "the chosen non-Zombie Army gets the printed one +1/+1 counter"
    );
    let chosen = engine
        .characteristics(goblin_army)
        .expect("chosen Army characteristics");
    assert!(chosen.has_type("Zombie"));
    assert!(chosen.has_type("Goblin"));
    assert!(chosen.has_type("Army"));
    assert_eq!(
        engine.state.objects[&zombie_army].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the unchosen Army is untouched"
    );
    assert_eq!(
        engine.state.objects[&opposing_army].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "an opponent's Army is never chosen or modified"
    );
    assert_eq!(
        battlefield_token_oids(&engine, 0, "zombie_army_b_0_0"),
        vec![zombie_army],
        "no new Army token is created when an Army is already controlled"
    );
}

#[test]
fn q167_quarrels_end_draws_two_and_creates_one_soldier() {
    let mut engine = game(167_023_001);
    clear_hands(&mut engine);
    let drawn = seed_library(&mut engine, 0, &["island", "mountain", "forest"]);
    let spell = inject_card_into_hand(&mut engine, 0, "quarrels_end");
    let fodder = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 1, 0, 2));
    let card_slot = hand_index_for_card(&engine, 0, "quarrels_end");
    let fodder_slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_costs(card_slot, vec![], discard_hand_slot(fodder_slot as u32)),
        )
        .expect("cast Quarrel's End discarding a card");
    assert_eq!(engine.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(count_card_id_in_graveyard(&engine, 0, "quarrels_end"), 1);
    assert_eq!(
        engine.state.players[0].hand.len(),
        2,
        "exactly two cards drawn"
    );
    assert!(engine.state.players[0].hand.contains(&drawn[0]));
    assert!(engine.state.players[0].hand.contains(&drawn[1]));
    assert_eq!(
        engine.state.players[0].library.front().copied(),
        Some(drawn[2])
    );
    let soldiers = battlefield_token_oids(&engine, 0, "human_soldier_w_1_1");
    let [soldier] = soldiers.as_slice() else {
        panic!("Quarrel's End must create exactly one Human Soldier token");
    };
    assert_eq!(
        engine.state.objects[soldier].controller,
        engine.state.players[0].id
    );
    let characteristics = engine
        .characteristics(*soldier)
        .expect("Human Soldier characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Human"));
    assert!(characteristics.has_type("Soldier"));
    assert_eq!(characteristics.colors, [Color::White]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(1), Some(1)),
        "the token is exactly 1/1"
    );
    assert!(
        battlefield_token_oids(&engine, 1, "human_soldier_w_1_1").is_empty(),
        "only the spell's controller creates the token"
    );
    assert!(
        battlefield_token_oids(&engine, 0, "zombie_army_b_0_0").is_empty(),
        "no unrelated token is created"
    );
}

// ---------------------------------------------------------------------------
// Family 2: mass damage sweeps.

#[test]
fn q167_inferno_casts_at_instant_timing() {
    let mut engine = game(167_030_001);
    clear_hands(&mut engine);
    let victim = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    end_active_turn(&mut engine, 0);
    pass_both_players(&mut engine);
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.priority_player_id(),
        engine.state.players[1].id,
        "the opponent has priority on their own turn"
    );
    engine
        .apply_scenario_command(engine.state.players[1].id, &pass())
        .expect("opponent passes priority");
    inject_card_into_hand(&mut engine, 0, "inferno");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 2, 0, 5));
    let slot = hand_index_for_card(&engine, 0, "inferno");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("Inferno is an Instant and castable during the opponent's turn");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&victim].zone,
        Zone::Graveyard,
        "the 2/2 dies to the printed 6 damage"
    );
    assert_eq!(engine.state.players[0].life, 14);
    assert_eq!(engine.state.players[1].life, 14);
}

#[test]
fn q167_pestilence_demon_flies_and_damages_every_creature_and_player() {
    let mut engine = game(167_031_001);
    clear_hands(&mut engine);
    let own = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 1, 1);
    let theirs = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 1, 1);
    inject_card_into_hand(&mut engine, 0, "pestilence_demon");
    give_mana(&mut engine, 0, mana_gift(0, 0, 3, 0, 0, 5));
    let slot = hand_index_for_card(&engine, 0, "pestilence_demon");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Pestilence Demon");
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut engine);
    let demon = battlefield_object_for_card(&engine, 0, "pestilence_demon");
    assert!(
        engine.effective_has_keyword(demon, Keyword::Flying),
        "printed Flying"
    );
    let characteristics = engine
        .characteristics(demon)
        .expect("Pestilence Demon characteristics");
    assert!(characteristics.has_type("Demon"));
    assert_eq!(characteristics.colors, [Color::Black]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(7), Some(6)),
        "printed 7/6 body"
    );

    assert!(
        apply_ability(&mut engine, 0, demon, 0, vec![]).is_err(),
        "without the {{B}} activation cost the ability is illegal"
    );
    assert_eq!(engine.state.objects[&demon].damage, 0);
    assert!(engine.state.stack.is_empty());
    give_mana(&mut engine, 0, mana_gift(0, 0, 1, 0, 0, 0));
    apply_ability(&mut engine, 0, demon, 0, vec![]).expect("activate Pestilence Demon");
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
    assert!(!engine.state.objects[&demon].tapped, "there is no tap cost");
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&demon].damage, 1,
        "the pinned 2010-06-15 ruling: it deals 1 damage to itself"
    );
    assert_eq!(engine.state.objects[&demon].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&own].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&theirs].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[0].life, 19);
    assert_eq!(engine.state.players[1].life, 19);
    assert!(engine.state.stack.is_empty());
}

#[test]
fn q167_thrashing_wumpus_activates_without_tap_and_damages_everything() {
    let mut engine = game(167_032_001);
    clear_hands(&mut engine);
    let own = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 1, 1);
    let theirs = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 1, 1);
    inject_card_into_hand(&mut engine, 0, "thrashing_wumpus");
    give_mana(&mut engine, 0, mana_gift(0, 0, 2, 0, 0, 3));
    let slot = hand_index_for_card(&engine, 0, "thrashing_wumpus");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Thrashing Wumpus");
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut engine);
    let wumpus = battlefield_object_for_card(&engine, 0, "thrashing_wumpus");
    let characteristics = engine
        .characteristics(wumpus)
        .expect("Thrashing Wumpus characteristics");
    assert!(characteristics.has_type("Beast"));
    assert_eq!(characteristics.colors, [Color::Black]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert!(
        engine.state.objects[&wumpus].summoning_sick,
        "the creature just entered this turn"
    );
    assert!(
        apply_ability(&mut engine, 0, wumpus, 0, vec![]).is_err(),
        "there is no mana in the pool"
    );
    assert_eq!(engine.state.objects[&wumpus].damage, 0);
    assert_eq!(engine.state.players[0].life, 20);
    assert_eq!(engine.state.players[1].life, 20);

    give_mana(&mut engine, 0, mana_gift(0, 0, 3, 0, 0, 0));
    for activation in 1..=3u32 {
        apply_ability(&mut engine, 0, wumpus, 0, vec![].into_iter().collect())
            .expect("activate the no-tap damage ability");
        assert!(
            !engine.state.objects[&wumpus].tapped,
            "the ability has no tap cost"
        );
        assert_eq!(engine.state.stack.len(), 1);
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.players[0].life,
            20 - activation as i32,
            "each player loses 1 life per activation"
        );
        assert_eq!(engine.state.players[1].life, 20 - activation as i32);
        if activation == 1 {
            assert_eq!(engine.state.objects[&own].zone, Zone::Graveyard);
            assert_eq!(engine.state.objects[&theirs].zone, Zone::Graveyard);
        }
        if activation < 3 {
            assert_eq!(
                engine.state.objects[&wumpus].damage, activation,
                "the Wumpus damages itself once per activation"
            );
            assert_eq!(engine.state.objects[&wumpus].zone, Zone::Battlefield);
        } else {
            assert_eq!(
                engine.state.objects[&wumpus].zone,
                Zone::Graveyard,
                "the third point of self-damage is lethal to the 3/3"
            );
            assert_eq!(
                count_card_id_in_graveyard(&engine, 0, "thrashing_wumpus"),
                1
            );
        }
    }
    assert!(engine.state.stack.is_empty());
}

// ---------------------------------------------------------------------------
// Family 3: top-of-library spells.

#[test]
fn q167_temporal_spring_puts_any_permanent_on_top_and_rejects_nonpermanents() {
    for (index, target_card) in ["bonesplitter", "grizzly_bears", "crusade", "forest"]
        .into_iter()
        .enumerate()
    {
        let mut engine = game(167_040_000 + index as u64);
        clear_hands(&mut engine);
        let target = inject_permanent_on_battlefield(&mut engine, 1, target_card);
        let spell = inject_card_into_hand(&mut engine, 0, "temporal_spring");
        give_mana(&mut engine, 0, mana_gift(0, 1, 0, 0, 1, 1));
        let slot = hand_index_for_card(&engine, 0, "temporal_spring");
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
            .unwrap_or_else(|error| panic!("Temporal Spring at {target_card}: {error:?}"));
        assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&target].zone,
            Zone::Library,
            "{target_card}: any permanent is a legal target"
        );
        assert_eq!(
            engine.state.players[1].library.front().copied(),
            Some(target),
            "{target_card}: placed on top of its owner's library"
        );
        assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    }

    let mut engine = game(167_041_001);
    clear_hands(&mut engine);
    let card = inject_card_into_hand(&mut engine, 0, "temporal_spring");
    give_mana(&mut engine, 0, mana_gift(0, 1, 0, 0, 1, 1));
    let before_pool = first_player_mana(&engine);
    let slot = hand_index_for_card(&engine, 0, "temporal_spring");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_player(1)))
            .is_err(),
        "a player is not a permanent target"
    );
    assert_eq!(first_player_mana(&engine), before_pool);
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
    assert!(engine.state.stack.is_empty());
}

#[test]
fn q167_disempower_puts_artifact_or_enchantment_on_top_and_rejects_others() {
    for (index, target_card) in ["bonesplitter", "crusade"].into_iter().enumerate() {
        let mut engine = game(167_042_000 + index as u64);
        clear_hands(&mut engine);
        let target = inject_permanent_on_battlefield(&mut engine, 1, target_card);
        let spell = inject_card_into_hand(&mut engine, 0, "disempower");
        give_mana(&mut engine, 0, mana_gift(1, 0, 0, 0, 0, 1));
        let slot = hand_index_for_card(&engine, 0, "disempower");
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
            .unwrap_or_else(|error| panic!("Disempower at {target_card}: {error:?}"));
        assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&target].zone, Zone::Library);
        assert_eq!(
            engine.state.players[1].library.front().copied(),
            Some(target),
            "{target_card}: placed on top of its owner's library"
        );
        assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    }

    for (index, target_card) in ["grizzly_bears", "forest"].into_iter().enumerate() {
        let mut engine = game(167_043_000 + index as u64);
        clear_hands(&mut engine);
        let target = inject_permanent_on_battlefield(&mut engine, 1, target_card);
        let spell = inject_card_into_hand(&mut engine, 0, "disempower");
        give_mana(&mut engine, 0, mana_gift(1, 0, 0, 0, 0, 1));
        let before_pool = first_player_mana(&engine);
        let slot = hand_index_for_card(&engine, 0, "disempower");
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
                .is_err(),
            "{target_card}: not an artifact or enchantment"
        );
        assert_eq!(first_player_mana(&engine), before_pool);
        assert_eq!(engine.state.objects[&spell].zone, Zone::Hand);
        assert_eq!(engine.state.objects[&target].zone, Zone::Battlefield);
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn q167_top_library_spells_use_owner_library_and_fizzle_departed_targets() {
    struct Case {
        id: &'static str,
        gift: ManaGift,
        target: &'static str,
        owner: usize,
    }
    let cases = [
        Case {
            id: "uproot",
            gift: mana_gift(0, 0, 0, 0, 1, 3),
            target: "forest",
            owner: 0,
        },
        Case {
            id: "uproot",
            gift: mana_gift(0, 0, 0, 0, 1, 3),
            target: "forest",
            owner: 1,
        },
        Case {
            id: "temporal_spring",
            gift: mana_gift(0, 1, 0, 0, 1, 1),
            target: "bonesplitter",
            owner: 1,
        },
        Case {
            id: "aura_extraction",
            gift: mana_gift(1, 0, 0, 0, 0, 1),
            target: "crusade",
            owner: 1,
        },
        Case {
            id: "disempower",
            gift: mana_gift(1, 0, 0, 0, 0, 1),
            target: "bonesplitter",
            owner: 1,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut engine = game(167_044_000 + index as u64);
        clear_hands(&mut engine);
        let target = inject_permanent_on_battlefield(&mut engine, case.owner, case.target);
        let spell = inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.gift);
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
            .unwrap_or_else(|error| panic!("{} at {}: {error:?}", case.id, case.target));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&target].zone, Zone::Library);
        assert_eq!(
            engine.state.players[case.owner].library.front().copied(),
            Some(target),
            "{}: the owner's library receives the card",
            case.id
        );
        let other = 1 - case.owner;
        assert!(
            !engine.state.players[other].library.contains(&target),
            "{}: the other player's library is not used",
            case.id
        );
        assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);

        let mut stale = game(167_045_000 + index as u64);
        clear_hands(&mut stale);
        let stale_target = inject_permanent_on_battlefield(&mut stale, case.owner, case.target);
        inject_card_into_hand(&mut stale, 0, case.id);
        give_mana(&mut stale, 0, case.gift);
        let stale_slot = hand_index_for_card(&stale, 0, case.id);
        stale
            .apply_scenario_command(0, &cast_spell(stale_slot, target_object(stale_target)))
            .unwrap_or_else(|error| panic!("{} stale setup: {error:?}", case.id));
        move_permanent_to_graveyard(&mut stale, case.owner, stale_target);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            stale.state.objects[&stale_target].zone,
            Zone::Graveyard,
            "{}: a departed target stays in its new zone",
            case.id
        );
        assert!(
            !stale.state.players[case.owner]
                .library
                .contains(&stale_target),
            "{}: a stale target is not put on the library",
            case.id
        );
        assert!(stale.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q167_uproot_rejects_nonlands_and_aura_extraction_handles_its_paths() {
    let mut engine = game(167_046_001);
    clear_hands(&mut engine);
    let creature = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let uproot = inject_card_into_hand(&mut engine, 0, "uproot");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 1, 3));
    let before_pool = first_player_mana(&engine);
    let slot = hand_index_for_card(&engine, 0, "uproot");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(creature)))
            .is_err(),
        "Uproot targets only a land"
    );
    assert_eq!(first_player_mana(&engine), before_pool);
    assert_eq!(engine.state.objects[&uproot].zone, Zone::Hand);
    assert_eq!(engine.state.objects[&creature].zone, Zone::Battlefield);
    assert!(engine.state.stack.is_empty());

    for (index, target_card) in ["bonesplitter", "grizzly_bears", "forest"]
        .into_iter()
        .enumerate()
    {
        let mut illegal = game(167_047_000 + index as u64);
        clear_hands(&mut illegal);
        let target = inject_permanent_on_battlefield(&mut illegal, 1, target_card);
        let card = inject_card_into_hand(&mut illegal, 0, "aura_extraction");
        give_mana(&mut illegal, 0, mana_gift(1, 0, 0, 0, 0, 1));
        let before_pool = first_player_mana(&illegal);
        let slot = hand_index_for_card(&illegal, 0, "aura_extraction");
        assert!(
            illegal
                .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
                .is_err(),
            "{target_card}: Aura Extraction targets only an enchantment"
        );
        assert_eq!(first_player_mana(&illegal), before_pool);
        assert_eq!(illegal.state.objects[&card].zone, Zone::Hand);
        assert_eq!(illegal.state.objects[&target].zone, Zone::Battlefield);
        assert!(illegal.state.stack.is_empty());
    }

    // Cycling is only available from the hand and needs its printed {2}.
    let mut unpaid = game(167_048_001);
    clear_hands(&mut unpaid);
    let card = inject_card_into_hand(&mut unpaid, 0, "aura_extraction");
    let hand = hand_index_for_card(&unpaid, 0, "aura_extraction");
    assert!(
        unpaid
            .apply_scenario_command(0, &activate_hand_ability(&unpaid, hand, 0))
            .is_err(),
        "cycling cannot be paid without the printed {{2}}"
    );
    assert_eq!(unpaid.state.objects[&card].zone, Zone::Hand);
    assert!(unpaid.state.stack.is_empty());

    let mut cycled = game(167_049_001);
    clear_hands(&mut cycled);
    seed_library(&mut cycled, 0, &["island", "mountain"]);
    let card = inject_card_into_hand(&mut cycled, 0, "aura_extraction");
    give_mana(&mut cycled, 0, mana_gift(0, 0, 0, 0, 0, 2));
    let hand = hand_index_for_card(&cycled, 0, "aura_extraction");
    cycled
        .apply_scenario_command(0, &activate_hand_ability(&cycled, hand, 0))
        .expect("cycle from hand");
    resolve_entire_stack_two_player(&mut cycled);
    assert_eq!(cycled.state.objects[&card].zone, Zone::Graveyard);
    let library_before = cycled.state.players[0].library.len();
    let hand_before = cycled.state.players[0].hand.len();
    // Fund the printed cycling cost again so the rejected activation proves the source-zone
    // restriction rather than an unpaid cost.
    give_mana(&mut cycled, 0, mana_gift(0, 0, 0, 0, 0, 2));
    let funded_pool = first_player_mana(&cycled);
    assert!(
        cycled
            .apply_scenario_command(0, &hand_zone_object_ability(&cycled, card, 0))
            .is_err(),
        "cycling is not available from the graveyard even when its cost is payable"
    );
    assert_eq!(
        first_player_mana(&cycled),
        funded_pool,
        "the rejected graveyard activation spends no mana"
    );
    assert_eq!(cycled.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(cycled.state.players[0].library.len(), library_before);
    assert_eq!(cycled.state.players[0].hand.len(), hand_before);
    assert!(cycled.state.stack.is_empty());
}
