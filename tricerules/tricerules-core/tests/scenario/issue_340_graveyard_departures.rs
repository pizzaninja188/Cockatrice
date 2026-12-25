//! The #340 cards in `card_rows/graveyard_departures.ron`, where a row cannot say it: a random
//! choice, granted types and abilities, the haste of a token, simultaneous departures and a player
//! who left the game.
use super::helpers::ScenarioCommandExt;
use super::helpers::*;
use std::collections::BTreeSet;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::cost_selection::Selection;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::ResolutionChoiceDecision;

fn game(seed: u64) -> GameEngine {
    let deck = deck_with("forest", &[]);
    engine_at_main1(seed, Some([deck.clone(), deck]))
}

fn cast(e: &mut GameEngine, player: usize, card: &str, targets: Vec<TargetRef>) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    grant_pool(e, player);
    let slot = hand_index_for_card(e, player, card);
    let id = e.state.players[player].id;
    e.apply_scenario_command(id, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    oid
}

/// Resolves until the stack is empty or a player must choose. Returns every event.
fn resolve(e: &mut GameEngine) -> RuledEventBatch {
    let mut all = RuledEventBatch::default();
    loop {
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() || e.state.blocking_choice().is_some() {
            return all;
        }
        let actor = e.state.priority_player_id();
        let batch = e.apply_scenario_command(actor, &pass()).unwrap();
        all.events.extend(batch.events);
    }
}

fn zone(e: &GameEngine, oid: u32) -> Zone {
    e.state.objects[&oid].zone
}

fn counters(e: &GameEngine, oid: u32) -> u32 {
    e.state.objects[&oid].counter_count(CounterKind::PlusOnePlusOne)
}

/// Shatters a Getaway Barrel over `top`, listed from the top card down.
fn open_barrel(seed: u64, top: &[&str]) -> (GameEngine, Vec<u32>, RuledEventBatch) {
    let mut e = game(seed);
    let barrel = inject_permanent_on_battlefield(&mut e, 0, "getaway_barrel");
    let mut cards: Vec<u32> = top
        .iter()
        .rev()
        .map(|card| put_on_library_top(&mut e, 0, card))
        .collect();
    cards.reverse();
    cast(&mut e, 0, "shatter", target_object(barrel));
    let events = resolve(&mut e);
    assert!(e.state.stack.is_empty() && e.state.blocking_choice().is_none());
    assert_eq!(zone(&e, barrel), Zone::Graveyard);
    (e, cards, events)
}

#[test]
fn getaway_barrel_puts_a_random_creature_of_the_top_thirteen_onto_the_battlefield() {
    let mut top = vec!["sol_ring"; 14];
    for creature in [0, 6, 12, 13] {
        top[creature] = "grizzly_bears";
    }
    let mut found = BTreeSet::new();
    let mut orders = BTreeSet::new();
    for seed in 340_100..340_124 {
        let (e, cards, events) = open_barrel(seed, &top);
        let revealed: Vec<u32> = events
            .events
            .iter()
            .filter_map(|event| match &event.ev {
                Some(Ev::CardsRevealed(reveal)) => Some(reveal),
                _ => None,
            })
            .flat_map(|reveal| reveal.cards.iter().map(|card| card.object_id))
            .collect();
        assert_eq!(
            revealed.iter().collect::<BTreeSet<_>>(),
            cards[..13].iter().collect::<BTreeSet<_>>()
        );
        let entered: Vec<usize> = (0..14)
            .filter(|index| zone(&e, cards[*index]) == Zone::Battlefield)
            .collect();
        assert_eq!(entered.len(), 1, "exactly one creature enters");
        assert!([0, 6, 12].contains(&entered[0]), "card {}", entered[0]);
        found.insert(entered[0]);
        let library = &e.state.players[0].library;
        assert_eq!(library[0], cards[13], "the fourteenth card is now on top");
        let bottom: Vec<usize> = library
            .range(library.len() - 12..)
            .map(|oid| cards.iter().position(|card| card == oid).unwrap())
            .collect();
        assert!(bottom.iter().all(|index| *index < 13), "{bottom:?}");
        orders.insert(bottom);
        // The same seed and commands give the same game.
        let (again, _, repeated) = open_barrel(seed, &top);
        assert_eq!(events, repeated);
        assert_eq!(*library, again.state.players[0].library);
    }
    assert_eq!(found, BTreeSet::from([0, 6, 12]), "each can be chosen");
    assert!(orders.len() > 1, "the rest goes to the bottom at random");
}

#[test]
fn getaway_barrel_waits_for_the_creatures_entry_choice_before_it_bottoms_the_rest() {
    let mut e = game(340_150);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let barrel = inject_permanent_on_battlefield(&mut e, 0, "getaway_barrel");
    let rest: BTreeSet<u32> = (0..12)
        .map(|_| put_on_library_top(&mut e, 0, "sol_ring"))
        .collect();
    let clone = put_on_library_top(&mut e, 0, "clone");
    cast(&mut e, 0, "shatter", target_object(barrel));
    resolve(&mut e);
    assert!(e.state.pending_resolution.is_some(), "what Clone copies");
    assert_eq!(zone(&e, clone), Zone::Library);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![bears]))
        .unwrap();
    resolve(&mut e);
    assert_eq!(zone(&e, clone), Zone::Battlefield);
    assert_eq!(e.characteristics(clone).unwrap().names, ["Grizzly Bears"]);
    let library = &e.state.players[0].library;
    let bottom: BTreeSet<u32> = library.range(library.len() - 12..).copied().collect();
    assert_eq!(bottom, rest);
}

#[test]
fn getaway_barrel_without_a_creature_bottoms_everything_it_revealed() {
    let mut top = vec!["sol_ring"; 14];
    top[13] = "grizzly_bears";
    let (e, cards, _) = open_barrel(340_200, &top);
    let library = &e.state.players[0].library;
    assert_eq!(library[0], cards[13]);
    let bottom: BTreeSet<u32> = library.range(library.len() - 13..).copied().collect();
    assert_eq!(bottom, cards[..13].iter().copied().collect());
    assert_eq!(e.state.players[0].battlefield.len(), 0);

    // A short library reveals what there is.
    let mut e = game(340_201);
    let barrel = inject_permanent_on_battlefield(&mut e, 0, "getaway_barrel");
    e.state.players[0].library.truncate(2);
    let bears = put_on_library_top(&mut e, 0, "grizzly_bears");
    cast(&mut e, 0, "shatter", target_object(barrel));
    resolve(&mut e);
    assert_eq!(zone(&e, bears), Zone::Battlefield);
    assert_eq!(e.state.players[0].library.len(), 2);
}

/// Activates the only ability the permanent offers, by the slot its player sees.
fn eat(e: &mut GameEngine, oid: u32) {
    let batch = e.initial_response_batch();
    let abilities = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view),
            _ => None,
        })
        .into_iter()
        .flat_map(|view| &view.per_player[0].battlefield_objects)
        .find(|object| object.object_id == oid)
        .map(|object| object.activated_abilities.clone())
        .unwrap();
    assert_eq!(abilities.len(), 1);
    grant_pool(e, 0);
    apply_ability(e, 0, oid, abilities[0].ability_index, vec![]).expect("eat it");
    resolve(e);
    assert_eq!(zone(e, oid), Zone::Graveyard);
}

#[test]
fn ygra_changes_other_creatures_even_after_losing_its_abilities() {
    let mut e = game(340_300);
    let first = inject_creature_with_stats(&mut e, 0, "raging_goblin", 1, 1);
    let second = inject_creature_with_stats(&mut e, 0, "raging_goblin", 1, 1);
    let bears = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let ygra = cast(&mut e, 0, "ygra,_eater_of_all", vec![]);
    resolve(&mut e);
    let has = |e: &GameEngine, oid, name| e.characteristics(oid).unwrap().has_type(name);
    for kept in ["Food", "Artifact", "Creature", "Bear"] {
        assert!(has(&e, bears, kept), "{kept}");
    }
    assert!(!has(&e, ygra, "Food") && !has(&e, ygra, "Artifact") && !has(&e, ring, "Food"));
    eat(&mut e, first);
    assert_eq!((e.state.players[0].life, counters(&e, ygra)), (23, 2));

    // CR 613.6: the effect starts to apply in layer 4, so it goes on in layer 6 although Ygra has
    // no abilities by then. Its last ability is gone.
    e.apply_scenario_command(0, &pass()).unwrap();
    cast(&mut e, 1, "merfolk_trickster", vec![]);
    resolve(&mut e);
    e.apply_scenario_command(1, &choose_trigger_targets(target_object(ygra)))
        .unwrap();
    resolve(&mut e);
    e.apply_scenario_command(1, &submit_resolution_choice(vec![bears]))
        .expect("Merfolk Trickster's controller sacrifices a Food for ward");
    resolve(&mut e);
    assert_eq!((zone(&e, bears), counters(&e, ygra)), (Zone::Graveyard, 4));
    assert!(e.state.objects[&ygra].tapped);
    assert!(has(&e, second, "Food") && !has(&e, ygra, "Food"));
    eat(&mut e, second);
    assert_eq!((e.state.players[0].life, counters(&e, ygra)), (26, 4));
}

#[test]
fn krenko_sacrifices_any_artifact_for_every_goblin_and_its_token_has_haste_this_turn() {
    let mut e = game(340_400);
    let krenko = inject_creature_with_stats(&mut e, 0, "krenko,_baron_of_tin_street", 3, 3);
    let goblin = inject_creature_with_stats(&mut e, 0, "raging_goblin", 1, 1);
    let bears = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let theirs = inject_creature_with_stats(&mut e, 1, "raging_goblin", 1, 1);
    let ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let their_ring = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let activate = |e: &GameEngine, artifact: u32| {
        let mut command = activate_ability_for(e, krenko, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = &mut command.cmd else {
            unreachable!()
        };
        ability.cost_selections = vec![CostSelection {
            cost_index: 1,
            selection: Some(Selection::PermanentId(artifact)),
        }];
        command
    };
    for wrong in [bears, their_ring] {
        let command = activate(&e, wrong);
        assert!(e.apply_scenario_command(0, &command).is_err());
    }
    let command = activate(&e, ring);
    e.apply_scenario_command(0, &command).unwrap();
    assert_eq!(zone(&e, ring), Zone::Graveyard);
    // The trigger resolves before the ability whose cost caused it.
    resolve(&mut e);
    e.apply_scenario_command(0, &select_resolution_branch(0))
        .unwrap();
    grant_pool(&mut e, 0);
    submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana).unwrap();
    let token = battlefield_token_oids(&e, 0, "goblin_r_1_1")[0];
    assert!(e.effective_has_keyword(token, Keyword::Haste));
    resolve(&mut e);
    let grown = [krenko, goblin, token, bears, theirs].map(|oid| counters(&e, oid));
    assert_eq!(grown, [1, 1, 1, 0, 0]);
    while e.state.active_player_id() == 0 {
        resolve_cleanup_discards_if_any(&mut e);
        if e.state.active_player_id() == 0 {
            pass_priority_round(&mut e);
        }
    }
    assert!(!e.effective_has_keyword(token, Keyword::Haste));
}

#[test]
fn krenko_sees_every_artifact_that_dies_with_it() {
    let mut e = game(340_500);
    // Ygra makes the other creatures artifacts, and they still are as they leave with it.
    for (player, card) in [
        (0, "krenko,_baron_of_tin_street"),
        (0, "grizzly_bears"),
        (1, "bog_wraith"),
    ] {
        inject_permanent_on_battlefield(&mut e, player, card);
    }
    cast(&mut e, 0, "ygra,_eater_of_all", vec![]);
    resolve(&mut e);
    cast(&mut e, 0, "wrath_of_god", vec![]);
    let mut offers = 0;
    loop {
        resolve(&mut e);
        if e.state.pending_resolution.is_none() {
            break;
        }
        offers += 1;
        e.apply_scenario_command(0, &select_resolution_branch(0))
            .unwrap();
        grant_pool(&mut e, 0);
        submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana).unwrap();
    }
    assert_eq!(offers, 3, "Krenko, Grizzly Bears and Bog Wraith, not Ygra");
    assert_eq!(battlefield_token_oids(&e, 0, "goblin_r_1_1").len(), 3);
}

#[test]
fn teysa_investigates_for_each_opponent_who_lost_life_even_if_they_left() {
    for (shocked, leaves, clues) in [
        (vec![1, 2], true, 2),
        (vec![1], true, 1),
        (vec![2], false, 1),
    ] {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            340_600,
            &[0, 1, 2],
            20,
            Some(vec![forest_only_deck(); 3]),
            true,
        )
        .unwrap();
        advance_to_main1_from_game_start(&mut e);
        inject_permanent_on_battlefield(&mut e, 0, "teysa,_opulent_oligarch");
        for player in shocked {
            cast(&mut e, 0, "shock", target_player(player));
            resolve(&mut e);
        }
        if leaves {
            e.apply_scenario_command(1, &concede()).unwrap();
        }
        while e.state.turn_step != TurnStep::EndStep {
            let actor = e.state.priority_player_id();
            e.apply_scenario_command(actor, &pass()).unwrap();
        }
        resolve(&mut e);
        assert_eq!(battlefield_token_oids(&e, 0, "clue").len(), clues);
    }
}
