//! Issue #559: an activated or triggered ability puts its own source on top of its owner's
//! library, and the optional "any player may sacrifice" form of `ChooseAndSacrifice`.
//!
//! CR 400.7 and 608.2b: "this permanent" is the exact source incarnation; once it has left the
//! battlefield the ability cannot move it again. CR 101.4: Shivan Wumpus's choices are made in
//! APNAP order, then the chosen lands are sacrificed at once. Expectations come from the printed
//! Oracle text and the pinned rulings (Sensei's Divining Top 2016-06-08, Shivan Wumpus and
//! Argothian Wurm 2007-02-01), never from emitted effects.
use super::helpers::generation_of;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", &[]), deck_with("forest", &[])]),
    )
}

fn permanent(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    put_creature_on_battlefield(e, player, card_id)
}

fn library_top(e: &GameEngine, player: usize, count: usize) -> Vec<u32> {
    e.state.players[player]
        .library
        .iter()
        .take(count)
        .copied()
        .collect()
}

fn blue(e: &mut GameEngine, amount: u32) {
    give_mana(
        e,
        0,
        ManaGift {
            u: amount,
            ..ManaGift::default()
        },
    );
}

/// Wayward Soul, Fencer Clique and Thalakos Mistfolk: `{U}: Put this creature on top of its
/// owner's library.`
#[test]
fn issue_559_activated_self_top_puts_the_creature_on_top_of_its_owners_library() {
    for (seed, card) in [
        (559_001, "wayward_soul"),
        (559_002, "fencer_clique"),
        (559_009, "thalakos_mistfolk"),
    ] {
        let mut e = engine(seed);
        let creature = permanent(&mut e, 0, card);
        let before = generation_of(&e, creature);
        let library_len = e.state.players[0].library.len();
        blue(&mut e, 1);
        apply_ability(&mut e, 0, creature, 0, vec![]).expect("activate for {U}");
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Battlefield,
            "{card}: the move waits for resolution"
        );
        pass_both_players(&mut e);
        assert!(e.state.stack.is_empty(), "{card}");
        assert_eq!(e.state.objects[&creature].zone, Zone::Library, "{card}");
        assert_eq!(library_top(&e, 0, 1), [creature], "{card}: on top");
        assert_eq!(e.state.players[0].library.len(), library_len + 1, "{card}");
        assert!(
            !e.state.players[0].battlefield.contains(&creature),
            "{card}"
        );
        assert!(generation_of(&e, creature) > before, "{card}: a new object");
    }
}

#[test]
fn issue_559_activated_self_top_requires_its_mana_cost() {
    let mut e = engine(559_003);
    let soul = permanent(&mut e, 0, "wayward_soul");
    assert!(apply_ability(&mut e, 0, soul, 0, vec![]).is_err());
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&soul].zone, Zone::Battlefield);
}

#[test]
fn issue_559_self_top_goes_to_the_owners_library_when_another_player_controls_it() {
    let mut e = engine(559_004);
    let soul = permanent(&mut e, 0, "wayward_soul");
    // Player 0 controls a Wayward Soul that player 1 owns.
    e.state.objects.get_mut(&soul).expect("soul").owner = e.state.players[1].id;
    let library_len = [0, 1].map(|player: usize| e.state.players[player].library.len());
    blue(&mut e, 1);
    apply_ability(&mut e, 0, soul, 0, vec![]).expect("activate");
    pass_both_players(&mut e);
    assert_eq!(library_top(&e, 1, 1), [soul], "its owner's library");
    assert_eq!(e.state.players[0].library.len(), library_len[0]);
    assert_eq!(e.state.players[1].library.len(), library_len[1] + 1);
}

#[test]
fn issue_559_a_second_self_top_activation_does_nothing_after_the_first_resolves() {
    let mut e = engine(559_005);
    let soul = permanent(&mut e, 0, "wayward_soul");
    blue(&mut e, 2);
    apply_ability(&mut e, 0, soul, 0, vec![]).expect("first activation");
    apply_ability(&mut e, 0, soul, 0, vec![]).expect("second activation in response");
    let marker = inject_library_card(&mut e, 0, "island");
    pass_both_players(&mut e);
    assert_eq!(library_top(&e, 0, 1), [soul]);
    // Put another card above it; the remaining ability must not find the library card.
    e.state.players[0]
        .library
        .retain(|object| *object != marker);
    e.state.players[0].library.push_front(marker);
    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(
        library_top(&e, 0, 2),
        [marker, soul],
        "the stale ability does not move the new object"
    );
}

#[test]
fn issue_559_self_top_leaves_a_source_that_already_left_the_battlefield_in_its_new_zone() {
    let mut e = engine(559_006);
    let clique = permanent(&mut e, 0, "fencer_clique");
    let library_len = e.state.players[0].library.len();
    blue(&mut e, 1);
    apply_ability(&mut e, 0, clique, 0, vec![]).expect("activate");
    move_permanent_to_graveyard(&mut e, 0, clique);
    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&clique].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.len(), library_len);
}

/// Sensei's Divining Top: `{T}: Draw a card, then put this artifact on top of its owner's
/// library.` The draw comes first, so Top ends up above the rest of the library.
#[test]
fn issue_559_divining_top_draws_then_goes_on_top_of_the_library() {
    let mut e = engine(559_101);
    let top = permanent(&mut e, 0, "senseis_divining_top");
    let next = library_top(&e, 0, 2);
    let hand = e.state.players[0].hand.len();
    apply_ability(&mut e, 0, top, 1, vec![]).expect("activate {T}");
    assert!(e.state.objects[&top].tapped, "tapped as a cost");
    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.players[0].hand.len(), hand + 1);
    assert!(
        e.state.players[0].hand.contains(&next[0]),
        "drew the old top"
    );
    assert_eq!(library_top(&e, 0, 2), [top, next[1]], "then Top on top");
    assert!(
        !e.state.objects[&top].tapped,
        "a new untapped library object"
    );
}

#[test]
fn issue_559_divining_top_still_draws_when_it_left_the_battlefield() {
    let mut e = engine(559_102);
    let top = permanent(&mut e, 0, "senseis_divining_top");
    let next = library_top(&e, 0, 1)[0];
    let hand = e.state.players[0].hand.len();
    apply_ability(&mut e, 0, top, 1, vec![]).expect("activate {T}");
    move_permanent_to_graveyard(&mut e, 0, top);
    pass_both_players(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand + 1, "you still draw");
    assert!(e.state.players[0].hand.contains(&next));
    assert_eq!(e.state.objects[&top].zone, Zone::Graveyard, "Top stays put");
    assert!(!e.state.players[0].library.contains(&top));
}

/// `{1}: Look at the top three cards of your library, then put them back in any order.` Every
/// card returns to the top, so the only question is their order.
#[test]
fn issue_559_divining_top_look_reorders_the_top_three_without_a_graveyard_question() {
    let mut e = engine(559_103);
    let top = permanent(&mut e, 0, "senseis_divining_top");
    let looked = library_top(&e, 0, 4);
    let graveyard = e.state.players[0].graveyard.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..ManaGift::default()
        },
    );
    apply_ability(&mut e, 0, top, 0, vec![]).expect("activate {1}");
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("one ordering choice");
    assert_eq!(pending.deciding_player, e.state.players[0].id);
    assert!(pending.presentation.ordered);
    assert_eq!((pending.presentation.min, pending.presentation.max), (3, 3));
    let mut candidates = pending.presentation.candidates.clone();
    candidates.sort_unstable();
    let mut expected = looked[..3].to_vec();
    expected.sort_unstable();
    assert_eq!(candidates, expected, "exactly the top three");
    // The last card clicked becomes the top card.
    let order = vec![looked[0], looked[1], looked[2]];
    e.apply_scenario_command(0, &submit_resolution_choice(order))
        .expect("order the three cards");
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    assert_eq!(
        library_top(&e, 0, 4),
        [looked[2], looked[1], looked[0], looked[3]]
    );
    assert_eq!(e.state.players[0].graveyard.len(), graveyard);
    assert_eq!(e.state.objects[&top].zone, Zone::Battlefield);
}

#[test]
fn issue_559_divining_top_look_at_one_card_needs_no_answer() {
    let mut e = engine(559_104);
    let top = permanent(&mut e, 0, "senseis_divining_top");
    let library = std::mem::take(&mut e.state.players[0].library);
    let only = *library.front().expect("a library card");
    e.state.players[0].library.push_back(only);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..ManaGift::default()
        },
    );
    apply_ability(&mut e, 0, top, 0, vec![]).expect("activate {1}");
    pass_both_players(&mut e);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    assert_eq!(library_top(&e, 0, 2), [only]);
}

/// Ruling: activating the second ability in response to the first draws a card, puts Top on top
/// of the library, and then the first ability looks at the top three cards, Top included.
#[test]
fn issue_559_divining_top_in_response_to_its_own_look_is_among_the_three_cards() {
    let mut e = engine(559_105);
    let top = permanent(&mut e, 0, "senseis_divining_top");
    let library = library_top(&e, 0, 3);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..ManaGift::default()
        },
    );
    apply_ability(&mut e, 0, top, 0, vec![]).expect("look ability");
    apply_ability(&mut e, 0, top, 1, vec![]).expect("tap ability in response");
    pass_both_players(&mut e);
    assert!(e.state.players[0].hand.contains(&library[0]), "drew first");
    assert_eq!(library_top(&e, 0, 1), [top]);
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the look ability orders three cards");
    let mut candidates = pending.presentation.candidates.clone();
    candidates.sort_unstable();
    let mut expected = vec![top, library[1], library[2]];
    expected.sort_unstable();
    assert_eq!(candidates, expected);
    // Bury Top third from the top.
    e.apply_scenario_command(
        0,
        &submit_resolution_choice(vec![top, library[2], library[1]]),
    )
    .expect("order");
    assert_eq!(library_top(&e, 0, 3), [library[1], library[2], top]);
}

/// Shivan Wumpus/Argothian Wurm: enter, then answer each player's optional land sacrifice with
/// `answers[p]` lands (0 or 1). Returns the players asked, in order, each prompt's bounds, the
/// creature, and each player's remaining land count.
struct WumpusRun {
    asked: Vec<i32>,
    bounds: Vec<(u32, u32)>,
    creature: u32,
    lands: [usize; 2],
    engine: GameEngine,
}

fn wumpus(seed: u64, card: &str, lands: [usize; 2], answers: [usize; 2]) -> WumpusRun {
    let mut e = engine(seed);
    for (player, count) in lands.into_iter().enumerate() {
        for _ in 0..count {
            inject_permanent_on_battlefield(&mut e, player, "mountain");
        }
    }
    inject_card_into_hand(&mut e, 0, card);
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the creature");
    let mut asked = Vec::new();
    let mut bounds = Vec::new();
    for _ in 0..20 {
        if let Some(pending) = e.state.pending_resolution.as_ref() {
            let player = pending.deciding_player;
            asked.push(player);
            bounds.push((pending.presentation.min, pending.presentation.max));
            let index = e.state.player_idx(player).expect("player");
            let answer = pending.presentation.candidates[..answers[index]].to_vec();
            e.apply_scenario_command(player, &submit_resolution_choice(answer))
                .expect("answer the optional sacrifice");
        } else if e.state.stack.is_empty() {
            break;
        } else {
            pass_both_players(&mut e);
        }
    }
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    let creature = e
        .state
        .objects
        .values()
        .find(|object| object.card_id == card)
        .map(|object| object.id)
        .expect("the creature object");
    let remaining = [0, 1].map(|player: usize| {
        e.state.players[player]
            .battlefield
            .iter()
            .filter(|oid| e.state.objects[oid].card_id == "mountain")
            .count()
    });
    WumpusRun {
        asked,
        bounds,
        creature,
        lands: remaining,
        engine: e,
    }
}

#[test]
fn issue_559_wumpus_stays_when_every_player_declines() {
    for (seed, card) in [(559_201, "shivan_wumpus"), (559_202, "argothian_wurm")] {
        let run = wumpus(seed, card, [2, 1], [0, 0]);
        assert_eq!(run.asked, [0, 1], "{card}: active player first");
        assert_eq!(run.bounds, [(0, 1), (0, 1)], "{card}: up to one land each");
        assert_eq!(run.lands, [2, 1], "{card}");
        assert_eq!(
            run.engine.state.objects[&run.creature].zone,
            Zone::Battlefield,
            "{card}: nothing happens"
        );
    }
}

#[test]
fn issue_559_wumpus_goes_on_top_when_another_player_sacrifices_a_land() {
    let run = wumpus(559_203, "shivan_wumpus", [2, 1], [0, 1]);
    assert_eq!(run.asked, [0, 1]);
    assert_eq!(run.lands, [2, 0]);
    assert_eq!(run.engine.state.objects[&run.creature].zone, Zone::Library);
    assert_eq!(library_top(&run.engine, 0, 1), [run.creature]);
}

#[test]
fn issue_559_every_player_still_gets_the_option_after_one_sacrifices() {
    let run = wumpus(559_204, "argothian_wurm", [2, 2], [1, 1]);
    assert_eq!(run.asked, [0, 1], "the later player is still asked");
    assert_eq!(run.lands, [1, 1], "both chosen lands are sacrificed");
    assert_eq!(library_top(&run.engine, 0, 1), [run.creature]);
    let graveyard_mountains =
        [0, 1].map(|player| count_card_id_in_graveyard(&run.engine, player, "mountain"));
    assert_eq!(graveyard_mountains, [1, 1]);
}

#[test]
fn issue_559_wumpus_skips_a_player_without_lands() {
    let run = wumpus(559_205, "shivan_wumpus", [0, 1], [0, 0]);
    assert_eq!(run.asked, [1], "only a player with a land is asked");
    assert_eq!(
        run.engine.state.objects[&run.creature].zone,
        Zone::Battlefield
    );
    let run = wumpus(559_206, "argothian_wurm", [0, 0], [0, 0]);
    assert!(run.asked.is_empty());
    assert_eq!(
        run.engine.state.objects[&run.creature].zone,
        Zone::Battlefield
    );
}

#[test]
fn issue_559_wumpus_rejects_sacrificing_more_than_one_land() {
    let mut e = engine(559_207);
    for _ in 0..2 {
        inject_permanent_on_battlefield(&mut e, 0, "mountain");
    }
    inject_card_into_hand(&mut e, 0, "shivan_wumpus");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "shivan_wumpus");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast");
    for _ in 0..4 {
        if e.state.pending_resolution.is_some() {
            break;
        }
        pass_both_players(&mut e);
    }
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("sacrifice offer");
    let both = pending.presentation.candidates.clone();
    assert_eq!(both.len(), 2);
    assert!(e
        .apply_scenario_command(0, &submit_resolution_choice(both))
        .is_err());
    assert!(e.state.pending_resolution.is_some(), "the offer remains");
}

/// Issue #532, Nightscape and Sunscape Apprentice: `{U}, {T}: Put target creature you control on
/// top of its owner's library.` The library is the owner's, not the controller's (CR 400.3), and
/// the ability resolves without its source (CR 113.7a).
#[test]
fn issue_532_ability_puts_a_chosen_creature_on_top_of_its_owners_library() {
    for (seed, card, ability) in [
        (532_001, "nightscape_apprentice", 0),
        (532_002, "sunscape_apprentice", 1),
    ] {
        let mut e = engine(seed);
        let apprentice = permanent(&mut e, 0, card);
        let own = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
        let borrowed = inject_creature_under_foreign_control(&mut e, 1, 0, "hill_giant");
        let theirs = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
        let land = inject_permanent_on_battlefield(&mut e, 0, "island");
        blue(&mut e, 2);
        for illegal in [theirs, land] {
            assert!(
                apply_ability(&mut e, 0, apprentice, ability, target_object(illegal)).is_err(),
                "{card}: only a creature you control"
            );
        }
        assert!(!e.state.objects[&apprentice].tapped, "{card}: nothing paid");

        apply_ability(&mut e, 0, apprentice, ability, target_object(own)).expect("own creature");
        assert!(e.state.objects[&apprentice].tapped, "{card}: {{T}}");
        pass_both_players(&mut e);
        assert_eq!(library_top(&e, 0, 1), [own], "{card}");

        e.state.objects.get_mut(&apprentice).expect("source").tapped = false;
        let sizes = [0, 1].map(|player: usize| e.state.players[player].library.len());
        apply_ability(&mut e, 0, apprentice, ability, target_object(borrowed))
            .expect("a creature you control but do not own");
        move_permanent_to_graveyard(&mut e, 0, apprentice);
        pass_both_players(&mut e);
        assert!(e.state.stack.is_empty(), "{card}");
        assert_eq!(library_top(&e, 1, 1), [borrowed], "{card}: owner's library");
        assert_eq!(e.state.players[1].library.len(), sizes[1] + 1, "{card}");
        assert_eq!(e.state.players[0].library.len(), sizes[0], "{card}");
        assert!(!e.state.players[0].battlefield.contains(&borrowed));
    }
}

/// CR 400.7 / 608.2b: a target that left and returned is a new object.
#[test]
fn issue_532_ability_does_not_move_a_target_that_became_a_new_object() {
    let mut e = engine(532_003);
    let apprentice = permanent(&mut e, 0, "nightscape_apprentice");
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let size = e.state.players[0].library.len();
    blue(&mut e, 1);
    apply_ability(&mut e, 0, apprentice, 0, target_object(bears)).expect("activate");
    *e.state.zone_change_generation.entry(bears).or_default() += 2;
    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].library.len(), size);
}

/// CR 608.2b: "you control" is checked again on resolution.
#[test]
fn issue_532_ability_does_not_move_a_target_an_opponent_took_in_response() {
    let mut e = engine(532_004);
    let apprentice = permanent(&mut e, 0, "sunscape_apprentice");
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let size = e.state.players[0].library.len();
    blue(&mut e, 1);
    apply_ability(&mut e, 0, apprentice, 1, target_object(bears)).expect("activate");
    e.apply_scenario_command(0, &pass()).expect("pass priority");
    inject_card_into_hand(&mut e, 1, "ray_of_command");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            c: 3,
            ..ManaGift::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "ray_of_command");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(bears)))
        .expect("respond with Ray of Command");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bears].controller, 1);
    assert_eq!(e.state.players[0].library.len(), size);
}
