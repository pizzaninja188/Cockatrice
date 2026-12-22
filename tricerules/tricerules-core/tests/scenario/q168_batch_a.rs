//! Actual-card scenarios for the queue-v168 cohorts.
//!
//! * `q168-01-graveyard-creature-reduction`: Ghoultree, Writhing Necromass, Overwhelming Remorse.
//! * `q168-02-threshold-mystics`: Mystic Zealot, Mystic Crusader, Mystic Enforcer, Mystic Penitent.
//! * `q168-03-team-pump-trample`: Overcome, Spectral Hunt-Caller, Earthshaker Giant.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::ProtectionQuality;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::{GameEngine, Zone};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(engine: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let plain = engine.state.players[0].mana_pool.unrestricted();
    (
        plain.white,
        plain.blue,
        plain.black,
        plain.red,
        plain.green,
        plain.colorless,
    )
}

fn game(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn clear_hands(engine: &mut GameEngine) {
    for player in [0usize, 1] {
        let cards: Vec<u32> = engine.state.players[player].hand.drain(..).collect();
        for oid in cards {
            engine.state.objects.get_mut(&oid).expect("hand card").zone = Zone::Library;
            engine.state.players[player].library.push_back(oid);
        }
    }
}

fn mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

// ---------------------------------------------------------------------------
// Simplest canaries of each family.

#[test]
fn q168_canary_simplest_ghoultree_reduces_cost_by_creature_cards_in_your_graveyard() {
    let mut engine = game(168_001_001);
    clear_hands(&mut engine);
    for _ in 0..4 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    let spell = inject_card_into_hand(&mut engine, 0, "ghoultree");
    // Four creature cards reduce {7}{G} to {3}{G}.
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 3));
    let slot = hand_index_for_card(&engine, 0, "ghoultree");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Ghoultree with four creature cards in the graveyard");
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the reduced {{3}}{{G}} total cost is consumed exactly"
    );
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(spell)
        .expect("Ghoultree characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Zombie"));
    assert!(characteristics.has_type("Treefolk"));
    assert_eq!(characteristics.colors, [Color::Green]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(10), Some(10)),
        "printed 10/10 body"
    );
    assert_eq!(
        mana_value("ghoultree"),
        8,
        "the reduction does not change the printed mana value"
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 0, "grizzly_bears"),
        4,
        "the reducing cards stay in the graveyard"
    );
    assert_eq!(count_card_id_in_graveyard(&engine, 0, "ghoultree"), 0);
}

#[test]
fn q168_canary_simplest_mystic_zealot_turns_on_threshold_at_seven() {
    let mut engine = game(168_002_001);
    clear_hands(&mut engine);
    let spell = inject_card_into_hand(&mut engine, 0, "mystic_zealot");
    give_mana(&mut engine, 0, mana(1, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&engine, 0, "mystic_zealot");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mystic Zealot");
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{3}}{{W}} is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(spell)
        .expect("Mystic Zealot characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Human"));
    assert!(characteristics.has_type("Nomad"));
    assert!(characteristics.has_type("Mystic"));
    assert_eq!(characteristics.colors, [Color::White]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(4)),
        "printed 2/4 body"
    );
    for _ in 0..6 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    assert_eq!(
        (
            engine.effective_power(spell),
            engine.effective_toughness(spell)
        ),
        (Some(2), Some(4)),
        "threshold is off at six graveyard cards"
    );
    assert!(!engine.effective_has_keyword(spell, Keyword::Flying));
    inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    assert_eq!(
        (
            engine.effective_power(spell),
            engine.effective_toughness(spell)
        ),
        (Some(3), Some(5)),
        "the printed +1/+1 turns on at seven cards"
    );
    assert!(
        engine.effective_has_keyword(spell, Keyword::Flying),
        "the printed flying turns on at seven cards"
    );
}

#[test]
fn q168_canary_simplest_overcome_pumps_team_and_grants_trample() {
    let mut engine = game(168_003_001);
    clear_hands(&mut engine);
    let own_bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let own_lion = inject_creature_with_stats(&mut engine, 0, "savannah_lions", 2, 1);
    let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let spell = inject_card_into_hand(&mut engine, 0, "overcome");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 2, 3));
    let slot = hand_index_for_card(&engine, 0, "overcome");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Overcome");
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{3}}{{G}}{{G}} is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        (
            engine.effective_power(own_bear),
            engine.effective_toughness(own_bear)
        ),
        (Some(4), Some(4)),
        "the controller's 2/2 gets +2/+2"
    );
    assert_eq!(
        (
            engine.effective_power(own_lion),
            engine.effective_toughness(own_lion)
        ),
        (Some(4), Some(3)),
        "the controller's 2/1 gets +2/+2"
    );
    assert!(engine.effective_has_keyword(own_bear, Keyword::Trample));
    assert!(engine.effective_has_keyword(own_lion, Keyword::Trample));
    assert_eq!(
        (
            engine.effective_power(opposing),
            engine.effective_toughness(opposing)
        ),
        (Some(2), Some(2)),
        "an opponent's creature is unaffected"
    );
    assert!(!engine.effective_has_keyword(opposing, Keyword::Trample));

    let late = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    assert_eq!(
        (
            engine.effective_power(late),
            engine.effective_toughness(late)
        ),
        (Some(2), Some(2)),
        "the pinned 2019-07-12 ruling: a creature controlled later is unaffected"
    );
    assert!(!engine.effective_has_keyword(late, Keyword::Trample));

    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(own_bear),
            engine.effective_toughness(own_bear)
        ),
        (Some(2), Some(2)),
        "the +2/+2 ends at cleanup"
    );
    assert_eq!(
        (
            engine.effective_power(own_lion),
            engine.effective_toughness(own_lion)
        ),
        (Some(2), Some(1)),
        "the printed 2/1 body returns at cleanup"
    );
    assert!(!engine.effective_has_keyword(own_bear, Keyword::Trample));
    assert!(!engine.effective_has_keyword(own_lion, Keyword::Trample));
}

// ---------------------------------------------------------------------------
// Hardest canaries of each family.

#[test]
fn q168_canary_hardest_overwhelming_remorse_reduces_and_exiles_creature_or_planeswalker() {
    let mut creature_engine = game(168_011_001);
    clear_hands(&mut creature_engine);
    for _ in 0..3 {
        inject_graveyard_card(&mut creature_engine, 0, "grizzly_bears");
    }
    inject_graveyard_card(&mut creature_engine, 0, "lightning_bolt");
    inject_graveyard_card(&mut creature_engine, 0, "forest");
    let victim = inject_creature_on_battlefield(&mut creature_engine, 1, "grizzly_bears");
    let spell = inject_card_into_hand(&mut creature_engine, 0, "overwhelming_remorse");
    // Three creature cards reduce {4}{B} to {1}{B}; only creature cards count.
    give_mana(&mut creature_engine, 0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&creature_engine, 0, "overwhelming_remorse");
    creature_engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(victim)))
        .expect("cast Overwhelming Remorse at a creature");
    assert_eq!(
        pool(&creature_engine),
        (0, 0, 0, 0, 0, 0),
        "the reduced {{1}}{{B}} total cost is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut creature_engine);
    assert_eq!(creature_engine.state.objects[&victim].zone, Zone::Exile);
    assert!(creature_engine.state.players[1].exile.contains(&victim));
    assert_eq!(creature_engine.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        mana_value("overwhelming_remorse"),
        5,
        "the reduction does not change the printed mana value"
    );

    let mut planeswalker_engine = game(168_011_002);
    clear_hands(&mut planeswalker_engine);
    for _ in 0..4 {
        inject_graveyard_card(&mut planeswalker_engine, 0, "grizzly_bears");
    }
    let walker = inject_permanent_on_battlefield(&mut planeswalker_engine, 1, "jace_beleren");
    planeswalker_engine
        .state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, 3);
    let spell = inject_card_into_hand(&mut planeswalker_engine, 0, "overwhelming_remorse");
    // Four creature cards reduce the printed {4} generic fully; {B} is the floor.
    give_mana(&mut planeswalker_engine, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&planeswalker_engine, 0, "overwhelming_remorse");
    planeswalker_engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(walker)))
        .expect("cast Overwhelming Remorse at a planeswalker");
    assert_eq!(
        pool(&planeswalker_engine),
        (0, 0, 0, 0, 0, 0),
        "the colored {{B}} is never reduced"
    );
    resolve_entire_stack_two_player(&mut planeswalker_engine);
    assert_eq!(planeswalker_engine.state.objects[&walker].zone, Zone::Exile);
    assert!(planeswalker_engine.state.players[1].exile.contains(&walker));
    assert_eq!(
        planeswalker_engine.state.objects[&spell].zone,
        Zone::Graveyard
    );
}

#[test]
fn q168_canary_hardest_mystic_crusader_has_two_protections_and_threshold() {
    let mut engine = game(168_012_001);
    clear_hands(&mut engine);
    let spell = inject_card_into_hand(&mut engine, 0, "mystic_crusader");
    give_mana(&mut engine, 0, mana(2, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&engine, 0, "mystic_crusader");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mystic Crusader");
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{1}}{{W}}{{W}} is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(spell)
        .expect("Mystic Crusader characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Human"));
    assert!(characteristics.has_type("Nomad"));
    assert!(characteristics.has_type("Mystic"));
    assert_eq!(characteristics.colors, [Color::White]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    assert_eq!(
        characteristics.protections,
        [
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Red),
        ],
        "printed protection from black and from red"
    );
    assert!(!engine.effective_has_keyword(spell, Keyword::Flying));
    for _ in 0..7 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    assert_eq!(
        (
            engine.effective_power(spell),
            engine.effective_toughness(spell)
        ),
        (Some(3), Some(2)),
        "threshold gives the printed +1/+1"
    );
    assert!(engine.effective_has_keyword(spell, Keyword::Flying));

    for (target_spell, gift) in [
        ("murder", mana(0, 0, 2, 0, 0, 1)),
        ("lightning_bolt", mana(0, 0, 0, 1, 0, 0)),
    ] {
        let card = inject_card_into_hand(&mut engine, 0, target_spell);
        give_mana(&mut engine, 0, gift);
        let before = pool(&engine);
        let slot = hand_index_for_card(&engine, 0, target_spell);
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell(slot, target_object(spell)))
                .is_err(),
            "{target_spell}: a protected color cannot target Mystic Crusader"
        );
        assert_eq!(
            pool(&engine),
            before,
            "a rejected protection cast spends no mana"
        );
        assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
        assert!(engine.state.stack.is_empty());
    }

    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let pyroclasm = inject_card_into_hand(&mut engine, 0, "pyroclasm");
    give_mana(&mut engine, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&engine, 0, "pyroclasm");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Pyroclasm");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&spell].zone,
        Zone::Battlefield,
        "protection from red prevents damage from Pyroclasm"
    );
    assert_eq!(
        engine.state.objects[&spell].damage, 0,
        "the red damage source deals no damage to Mystic Crusader"
    );
    assert_eq!(
        engine.state.objects[&bear].zone,
        Zone::Graveyard,
        "Pyroclasm still deals 2 damage to unprotected 2/2 creatures"
    );
    assert_eq!(engine.state.objects[&pyroclasm].zone, Zone::Graveyard);
}

#[test]
fn q168_canary_hardest_earthshaker_giant_pumps_other_creatures_only() {
    let mut engine = game(168_013_001);
    clear_hands(&mut engine);
    let giant = inject_card_into_hand(&mut engine, 0, "earthshaker_giant");
    let own = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let opposing = inject_creature_with_stats(&mut engine, 1, "savannah_lions", 2, 1);
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 2, 4));
    let slot = hand_index_for_card(&engine, 0, "earthshaker_giant");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Earthshaker Giant");
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{4}}{{G}}{{G}} is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&giant].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(giant)
        .expect("Earthshaker Giant characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Giant"));
    assert!(characteristics.has_type("Druid"));
    assert_eq!(characteristics.colors, [Color::Green]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(6), Some(6)),
        "printed 6/6 body"
    );
    assert!(engine.effective_has_keyword(giant, Keyword::Trample));
    assert_eq!(
        (engine.effective_power(own), engine.effective_toughness(own)),
        (Some(5), Some(5)),
        "another controlled 2/2 gets +3/+3"
    );
    assert!(engine.effective_has_keyword(own, Keyword::Trample));
    assert_eq!(
        (
            engine.effective_power(opposing),
            engine.effective_toughness(opposing)
        ),
        (Some(2), Some(1)),
        "an opponent's creature is unaffected"
    );
    assert!(!engine.effective_has_keyword(opposing, Keyword::Trample));
    assert_eq!(
        (
            engine.effective_power(giant),
            engine.effective_toughness(giant)
        ),
        (Some(6), Some(6)),
        "the Giant's trigger affects only other creatures"
    );

    end_active_turn(&mut engine, 0);
    assert_eq!(
        (engine.effective_power(own), engine.effective_toughness(own)),
        (Some(2), Some(2)),
        "the +3/+3 ends at cleanup"
    );
    assert!(!engine.effective_has_keyword(own, Keyword::Trample));
    assert!(engine.effective_has_keyword(giant, Keyword::Trample));
}

// ---------------------------------------------------------------------------
// Family 1: graveyard creature-card cost reduction.

#[test]
fn q168_graveyard_creature_reduction_counts_only_owned_creature_cards_and_floors_colored_mana() {
    // Ghoultree {7}{G}: eight noncreature cards do not reduce the cost.
    let mut engine = game(168_020_001);
    clear_hands(&mut engine);
    for _ in 0..8 {
        inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    }
    let card = inject_card_into_hand(&mut engine, 0, "ghoultree");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 0));
    let before = pool(&engine);
    let slot = hand_index_for_card(&engine, 0, "ghoultree");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "noncreature cards in your graveyard do not reduce Ghoultree"
    );
    assert_eq!(pool(&engine), before);
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);

    // Opponents' creature cards do not reduce the cost.
    let mut engine = game(168_020_002);
    clear_hands(&mut engine);
    for _ in 0..8 {
        inject_graveyard_card(&mut engine, 1, "grizzly_bears");
    }
    let card = inject_card_into_hand(&mut engine, 0, "ghoultree");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 0));
    let slot = hand_index_for_card(&engine, 0, "ghoultree");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "creature cards in an opponent's graveyard do not reduce Ghoultree"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);

    // Eight controlled creature cards reach the {G} floor.
    let mut engine = game(168_020_003);
    clear_hands(&mut engine);
    for _ in 0..8 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    inject_card_into_hand(&mut engine, 0, "ghoultree");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 0));
    let slot = hand_index_for_card(&engine, 0, "ghoultree");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("eight creature cards reduce Ghoultree to {G}");
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&battlefield_object_for_card(&engine, 0, "ghoultree")].zone,
        Zone::Battlefield
    );

    // Writhing Necromass {6}{B}: noncreature cards, opponents' cards, and the {B} floor.
    let mut engine = game(168_020_004);
    clear_hands(&mut engine);
    for _ in 0..8 {
        inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    }
    let card = inject_card_into_hand(&mut engine, 0, "writhing_necromass");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "writhing_necromass");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "noncreature cards do not reduce Writhing Necromass"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);

    let mut engine = game(168_020_005);
    clear_hands(&mut engine);
    for _ in 0..8 {
        inject_graveyard_card(&mut engine, 1, "grizzly_bears");
    }
    inject_card_into_hand(&mut engine, 0, "writhing_necromass");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "writhing_necromass");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "opponents' creature cards do not reduce Writhing Necromass"
    );

    let mut engine = game(168_020_006);
    clear_hands(&mut engine);
    for _ in 0..7 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    inject_card_into_hand(&mut engine, 0, "writhing_necromass");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "writhing_necromass");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("seven creature cards reduce Writhing Necromass to {B}");
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&battlefield_object_for_card(&engine, 0, "writhing_necromass")].zone,
        Zone::Battlefield
    );

    // Overwhelming Remorse {4}{B}: noncreature cards, opponents' cards, and the {B} floor.
    let mut engine = game(168_020_007);
    clear_hands(&mut engine);
    for _ in 0..5 {
        inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    }
    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let card = inject_card_into_hand(&mut engine, 0, "overwhelming_remorse");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 0));
    let before = pool(&engine);
    let slot = hand_index_for_card(&engine, 0, "overwhelming_remorse");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(victim)))
            .is_err(),
        "noncreature cards do not reduce Overwhelming Remorse"
    );
    assert_eq!(pool(&engine), before);
    assert_eq!(engine.state.objects[&card].zone, Zone::Hand);

    let mut engine = game(168_020_008);
    clear_hands(&mut engine);
    for _ in 0..5 {
        inject_graveyard_card(&mut engine, 1, "grizzly_bears");
    }
    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "overwhelming_remorse");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "overwhelming_remorse");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(victim)))
            .is_err(),
        "opponents' creature cards do not reduce Overwhelming Remorse"
    );

    let mut engine = game(168_020_009);
    clear_hands(&mut engine);
    for _ in 0..5 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "overwhelming_remorse");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "overwhelming_remorse");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(victim)))
        .expect("five creature cards reduce Overwhelming Remorse to {B}");
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&victim].zone, Zone::Exile);
}

#[test]
fn q168_writhing_necromass_has_deathtouch_and_printed_body_after_reduction() {
    let mut engine = game(168_021_001);
    clear_hands(&mut engine);
    for _ in 0..2 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    let spell = inject_card_into_hand(&mut engine, 0, "writhing_necromass");
    // Two creature cards reduce {6}{B} to {4}{B}.
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&engine, 0, "writhing_necromass");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Writhing Necromass");
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the reduced {{4}}{{B}} total cost is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(spell)
        .expect("Writhing Necromass characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Zombie"));
    assert!(characteristics.has_type("Giant"));
    assert_eq!(characteristics.colors, [Color::Black]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(5), Some(5)),
        "printed 5/5 body"
    );
    assert!(
        engine.effective_has_keyword(spell, Keyword::Deathtouch),
        "printed Deathtouch"
    );
    assert_eq!(mana_value("writhing_necromass"), 7);
}

#[test]
fn q168_overwhelming_remorse_exiles_only_creature_or_planeswalker_and_fizzles_stale_targets() {
    for (index, target_card) in ["forest", "bonesplitter", "crusade"]
        .into_iter()
        .enumerate()
    {
        let mut engine = game(168_022_000 + index as u64);
        clear_hands(&mut engine);
        let target = inject_permanent_on_battlefield(&mut engine, 1, target_card);
        let spell = inject_card_into_hand(&mut engine, 0, "overwhelming_remorse");
        give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 4));
        let before = pool(&engine);
        let slot = hand_index_for_card(&engine, 0, "overwhelming_remorse");
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
                .is_err(),
            "{target_card}: not a creature or planeswalker"
        );
        assert_eq!(pool(&engine), before);
        assert_eq!(engine.state.objects[&spell].zone, Zone::Hand);
        assert_eq!(engine.state.objects[&target].zone, Zone::Battlefield);
        assert!(engine.state.stack.is_empty());
    }

    let mut engine = game(168_022_010);
    clear_hands(&mut engine);
    for _ in 0..3 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    let target = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let spell = inject_card_into_hand(&mut engine, 0, "overwhelming_remorse");
    give_mana(&mut engine, 0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&engine, 0, "overwhelming_remorse");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Overwhelming Remorse at a creature");
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0));
    move_permanent_to_graveyard(&mut engine, 1, target);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&target].zone,
        Zone::Graveyard,
        "a stale target is not exiled from its new zone"
    );
    assert!(!engine.state.players[1].exile.contains(&target));
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    assert!(engine.state.stack.is_empty());
}

// ---------------------------------------------------------------------------
// Family 2: threshold mystics.

#[test]
fn q168_threshold_mystics_apply_printed_bonus_and_keywords() {
    const BLACK: ProtectionQuality = ProtectionQuality::Color(Color::Black);
    const RED: ProtectionQuality = ProtectionQuality::Color(Color::Red);
    struct Case {
        id: &'static str,
        gift: ManaGift,
        base: (u32, u32),
        bonus: u32,
        colors: &'static [Color],
        protections: &'static [ProtectionQuality],
        vigilance: bool,
    }
    let cases = [
        Case {
            id: "mystic_zealot",
            gift: mana(1, 0, 0, 0, 0, 3),
            base: (2, 4),
            bonus: 1,
            colors: &[Color::White],
            protections: &[],
            vigilance: false,
        },
        Case {
            id: "mystic_crusader",
            gift: mana(2, 0, 0, 0, 0, 1),
            base: (2, 1),
            bonus: 1,
            colors: &[Color::White],
            protections: &[BLACK, RED],
            vigilance: false,
        },
        Case {
            id: "mystic_enforcer",
            gift: mana(1, 0, 0, 0, 1, 2),
            base: (3, 3),
            bonus: 3,
            colors: &[Color::Green, Color::White],
            protections: &[BLACK],
            vigilance: false,
        },
        Case {
            id: "mystic_penitent",
            gift: mana(1, 0, 0, 0, 0, 0),
            base: (1, 1),
            bonus: 1,
            colors: &[Color::White],
            protections: &[],
            vigilance: true,
        },
    ];
    for (index, case) in cases.iter().enumerate() {
        let mut engine = game(168_030_000 + index as u64);
        clear_hands(&mut engine);
        let spell = inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.gift);
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast failed: {error:?}", case.id));
        assert_eq!(
            pool(&engine),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed mana cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&spell].zone, Zone::Battlefield);
        let characteristics = engine
            .characteristics(spell)
            .unwrap_or_else(|| panic!("{}: characteristics", case.id));
        assert!(characteristics.is_creature(), "{}", case.id);
        assert_eq!(
            characteristics.colors.as_slice(),
            case.colors,
            "{}: printed colors",
            case.id
        );
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (Some(case.base.0), Some(case.base.1)),
            "{}: printed base body",
            case.id
        );
        assert_eq!(
            characteristics.protections, case.protections,
            "{}: printed protections",
            case.id
        );
        assert_eq!(
            engine.effective_has_keyword(spell, Keyword::Vigilance),
            case.vigilance,
            "{}: printed Vigilance",
            case.id
        );
        assert!(
            !engine.effective_has_keyword(spell, Keyword::Flying),
            "{}: no printed flying",
            case.id
        );

        for _ in 0..10 {
            inject_graveyard_card(&mut engine, 1, "grizzly_bears");
        }
        for _ in 0..6 {
            inject_graveyard_card(&mut engine, 0, "grizzly_bears");
        }
        assert_eq!(
            (
                engine.effective_power(spell),
                engine.effective_toughness(spell)
            ),
            (Some(case.base.0), Some(case.base.1)),
            "{}: threshold ignores opponents' graveyards and is off at six",
            case.id
        );
        assert!(!engine.effective_has_keyword(spell, Keyword::Flying));
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
        assert_eq!(
            (
                engine.effective_power(spell),
                engine.effective_toughness(spell)
            ),
            (
                Some(case.base.0 + case.bonus),
                Some(case.base.1 + case.bonus)
            ),
            "{}: printed threshold bonus at seven own cards",
            case.id
        );
        assert!(
            engine.effective_has_keyword(spell, Keyword::Flying),
            "{}: threshold grants flying",
            case.id
        );
        assert_eq!(
            engine
                .characteristics(spell)
                .expect("characteristics")
                .protections,
            case.protections,
            "{}: protection is independent of threshold",
            case.id
        );
        engine.state.players[0].graveyard.pop();
        assert_eq!(
            (
                engine.effective_power(spell),
                engine.effective_toughness(spell)
            ),
            (Some(case.base.0), Some(case.base.1)),
            "{}: threshold turns off below seven",
            case.id
        );
        assert!(!engine.effective_has_keyword(spell, Keyword::Flying));
    }
}

#[test]
fn q168_mystic_enforcer_protects_only_from_black_with_threshold() {
    let mut engine = game(168_031_001);
    clear_hands(&mut engine);
    let enforcer = inject_card_into_hand(&mut engine, 0, "mystic_enforcer");
    give_mana(&mut engine, 0, mana(1, 0, 0, 0, 1, 2));
    let slot = hand_index_for_card(&engine, 0, "mystic_enforcer");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mystic Enforcer");
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&enforcer].zone, Zone::Battlefield);
    assert_eq!(
        engine
            .characteristics(enforcer)
            .expect("characteristics")
            .colors
            .as_slice(),
        [Color::Green, Color::White],
        "printed colors in mana-cost order"
    );
    assert_eq!(
        engine
            .characteristics(enforcer)
            .expect("characteristics")
            .protections,
        [ProtectionQuality::Color(Color::Black)]
    );
    for _ in 0..7 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    assert_eq!(
        (
            engine.effective_power(enforcer),
            engine.effective_toughness(enforcer)
        ),
        (Some(6), Some(6)),
        "printed +3/+3 at threshold on the 3/3 body"
    );
    assert!(engine.effective_has_keyword(enforcer, Keyword::Flying));

    let murder = inject_card_into_hand(&mut engine, 0, "murder");
    give_mana(&mut engine, 0, mana(0, 0, 2, 0, 0, 1));
    let before = pool(&engine);
    let slot = hand_index_for_card(&engine, 0, "murder");
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(enforcer)))
            .is_err(),
        "a black spell cannot target protection from black"
    );
    assert_eq!(pool(&engine), before);
    assert_eq!(engine.state.objects[&murder].zone, Zone::Hand);
    assert!(engine.state.stack.is_empty());

    let bolt = inject_card_into_hand(&mut engine, 0, "lightning_bolt");
    give_mana(&mut engine, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "lightning_bolt");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(enforcer)))
        .expect("a red spell is not protected from");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&enforcer].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&enforcer].damage, 3,
        "non-protected red damage lands and the 6/6 survives"
    );
}

#[test]
fn q168_threshold_mystics_marked_damage_becomes_lethal_below_seven() {
    for (index, (id, gift, threshold_power, threshold_toughness, base_power, base_toughness)) in [
        (
            "mystic_zealot",
            mana(1, 0, 0, 0, 0, 3),
            3u32,
            5u32,
            2u32,
            4u32,
        ),
        ("mystic_enforcer", mana(1, 0, 0, 0, 1, 2), 6, 6, 3, 3),
    ]
    .into_iter()
    .enumerate()
    {
        let mut engine = game(168_032_000 + index as u64);
        clear_hands(&mut engine);
        let creature = inject_card_into_hand(&mut engine, 0, id);
        give_mana(&mut engine, 0, gift);
        let slot = hand_index_for_card(&engine, 0, id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{id}: cast failed: {error:?}"));
        resolve_entire_stack_two_player(&mut engine);
        for _ in 0..7 {
            inject_graveyard_card(&mut engine, 0, "grizzly_bears");
        }
        assert_eq!(
            (
                engine.effective_power(creature),
                engine.effective_toughness(creature)
            ),
            (Some(threshold_power), Some(threshold_toughness)),
            "{id}: threshold body"
        );
        engine
            .state
            .objects
            .get_mut(&creature)
            .expect("creature")
            .damage = 4;
        pass_both_players(&mut engine);
        assert_eq!(
            engine.state.objects[&creature].zone,
            Zone::Battlefield,
            "{id}: 4 damage is nonlethal at threshold toughness"
        );
        engine.state.players[0].graveyard.pop();
        assert_eq!(
            (
                engine.effective_power(creature),
                engine.effective_toughness(creature)
            ),
            (Some(base_power), Some(base_toughness)),
            "{id}: threshold turns off below seven"
        );
        pass_both_players(&mut engine);
        assert_eq!(
            engine.state.objects[&creature].zone,
            Zone::Graveyard,
            "{id}: pinned 2022-12-08 ruling - damage stays marked and becomes lethal below seven"
        );
    }
}

// ---------------------------------------------------------------------------
// Family 3: team pump plus trample.

#[test]
fn q168_spectral_hunt_caller_activates_repeatedly_for_printed_cost_and_pump() {
    let mut engine = game(168_040_001);
    clear_hands(&mut engine);
    let caller = inject_card_into_hand(&mut engine, 0, "spectral_hunt-caller");
    let own = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 4));
    let slot = hand_index_for_card(&engine, 0, "spectral_hunt-caller");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Spectral Hunt-Caller");
    assert_eq!(
        pool(&engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{4}}{{G}} is consumed exactly"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&caller].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(caller)
        .expect("Spectral Hunt-Caller characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Wolf"));
    assert!(characteristics.has_type("Spirit"));
    assert_eq!(characteristics.colors, [Color::Green]);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );
    assert!(engine.state.objects[&caller].summoning_sick);
    assert!(
        apply_ability(&mut engine, 0, caller, 0, vec![]).is_err(),
        "the {{5}}{{G}} activation requires payment"
    );
    assert!(engine.state.stack.is_empty());

    for activation in 1..=2u32 {
        give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 5));
        apply_ability(&mut engine, 0, caller, 0, vec![]).expect("activate the team pump");
        assert_eq!(
            pool(&engine),
            (0, 0, 0, 0, 0, 0),
            "activation {activation} costs exactly {{5}}{{G}}"
        );
        assert!(
            !engine.state.objects[&caller].tapped,
            "the ability has no tap cost and works while summoning sick"
        );
        assert_eq!(engine.state.stack.len(), 1);
        resolve_entire_stack_two_player(&mut engine);
        let bonus = activation;
        assert_eq!(
            (
                engine.effective_power(caller),
                engine.effective_toughness(caller)
            ),
            (Some(4 + bonus), Some(4 + bonus)),
            "activation {activation}: the caller pumps itself"
        );
        assert_eq!(
            (engine.effective_power(own), engine.effective_toughness(own)),
            (Some(2 + bonus), Some(2 + bonus)),
            "activation {activation}: another controlled creature is pumped"
        );
        assert!(engine.effective_has_keyword(caller, Keyword::Trample));
        assert!(engine.effective_has_keyword(own, Keyword::Trample));
        assert_eq!(
            (
                engine.effective_power(opposing),
                engine.effective_toughness(opposing)
            ),
            (Some(2), Some(2)),
            "an opponent's creature is unaffected"
        );
        assert!(!engine.effective_has_keyword(opposing, Keyword::Trample));
    }
    end_active_turn(&mut engine, 0);
    assert_eq!(
        (
            engine.effective_power(caller),
            engine.effective_toughness(caller)
        ),
        (Some(4), Some(4)),
        "the accumulated pump ends at cleanup"
    );
    assert_eq!(
        (engine.effective_power(own), engine.effective_toughness(own)),
        (Some(2), Some(2))
    );
    assert!(!engine.effective_has_keyword(caller, Keyword::Trample));
    assert!(!engine.effective_has_keyword(own, Keyword::Trample));
}

#[test]
fn q168_team_pump_trample_cards_apply_exact_printed_bonus_to_controlled_creatures() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
        pump: u32,
        affects_self: bool,
    }
    let cases = [
        Case {
            id: "overcome",
            mana: mana(0, 0, 0, 0, 2, 3),
            pump: 2,
            affects_self: true,
        },
        Case {
            id: "earthshaker_giant",
            mana: mana(0, 0, 0, 0, 2, 4),
            pump: 3,
            affects_self: false,
        },
        Case {
            id: "spectral_hunt-caller",
            mana: mana(0, 0, 0, 0, 1, 4),
            pump: 1,
            affects_self: true,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut engine = game(168_041_000 + index as u64);
        clear_hands(&mut engine);
        let other = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        let spell = inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.mana);
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast failed: {error:?}", case.id));
        assert_eq!(
            pool(&engine),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        let source = if case.id == "overcome" {
            spell
        } else {
            battlefield_object_for_card(&engine, 0, case.id)
        };
        if case.id == "spectral_hunt-caller" {
            assert!(
                apply_ability(&mut engine, 0, source, 0, vec![]).is_err(),
                "the activated reference is unpaid"
            );
            give_mana(&mut engine, 0, mana(0, 0, 0, 0, 1, 5));
            apply_ability(&mut engine, 0, source, 0, vec![])
                .expect("activate Spectral Hunt-Caller");
            resolve_entire_stack_two_player(&mut engine);
        }
        if case.id == "spectral_hunt-caller" {
            assert_eq!(
                pool(&engine),
                (0, 0, 0, 0, 0, 0),
                "the activated cost is consumed"
            );
        }
        assert_eq!(
            (
                engine.effective_power(other),
                engine.effective_toughness(other)
            ),
            (Some(2 + case.pump), Some(2 + case.pump)),
            "{}: another controlled creature gets the printed bonus",
            case.id
        );
        assert!(
            engine.effective_has_keyword(other, Keyword::Trample),
            "{}: another controlled creature gains trample",
            case.id
        );
        let source_body = match case.id {
            "overcome" => None,
            "earthshaker_giant" => Some((6, 6)),
            _ => Some((4, 4)),
        };
        if let Some((power, toughness)) = source_body {
            let bonus = if case.affects_self { case.pump } else { 0 };
            assert_eq!(
                (
                    engine.effective_power(source),
                    engine.effective_toughness(source)
                ),
                (Some(power + bonus), Some(toughness + bonus)),
                "{}: source creature bonus",
                case.id
            );
            assert!(
                engine.effective_has_keyword(source, Keyword::Trample),
                "{}: source has trample",
                case.id
            );
        }
        assert_eq!(
            (
                engine.effective_power(opposing),
                engine.effective_toughness(opposing)
            ),
            (Some(2), Some(2)),
            "{}: opponent creature unaffected",
            case.id
        );
        assert!(!engine.effective_has_keyword(opposing, Keyword::Trample));
    }
}

#[test]
fn q168_overcome_trample_deals_excess_combat_damage_through_a_blocker() {
    let mut engine = game(168_042_001);
    clear_hands(&mut engine);
    let attacker = inject_creature_with_stats(&mut engine, 0, "savannah_lions", 2, 1);
    let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let spell = inject_card_into_hand(&mut engine, 0, "overcome");
    give_mana(&mut engine, 0, mana(0, 0, 0, 0, 2, 3));
    let slot = hand_index_for_card(&engine, 0, "overcome");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Overcome");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        (
            engine.effective_power(attacker),
            engine.effective_toughness(attacker)
        ),
        (Some(4), Some(3)),
        "the 2/1 attacker becomes 4/3 with trample"
    );
    assert!(engine.effective_has_keyword(attacker, Keyword::Trample));

    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the trampling attacker");
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("block with a 2/2");
    pass_both_players(&mut engine);
    let life_before = engine.state.players[1].life;
    engine
        .apply_scenario_command(
            0,
            &assign_combat_damage_cmd_with_player(attacker, vec![(blocker, 2)], 2),
        )
        .expect("assign lethal 2 to the blocker and 2 trample damage to the player");
    assert_eq!(
        engine.state.players[1].life,
        life_before - 2,
        "excess combat damage goes to the defending player"
    );
    assert_eq!(
        engine.state.objects[&blocker].zone,
        Zone::Graveyard,
        "the 2/2 blocker dies to lethal damage"
    );
}
