//! Actual-card scenarios for `PlayerRecipient::EachPlayerWho` with the `HasMost` predicate:
//! "each player who controls the most ..." selects every player still in the game whose count
//! no other player exceeds, fixed as the instruction begins to resolve. Expectations are printed
//! Oracle values and the Tectonic Hellion rulings (2019-08-23): tied players are all selected,
//! everyone is selected when all counts are equal, and choices are made in APNAP order before one
//! simultaneous sacrifice.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};

fn engine(seed: u64, players: &[i32]) -> GameEngine {
    let decks = Some(
        players
            .iter()
            .map(|_| deck_with("island", &["no_witnesses"]))
            .collect(),
    );
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn clues(e: &GameEngine, player: usize) -> usize {
    battlefield_token_oids(e, player, "clue").len()
}

/// Cast No Witnesses with `creatures[p]` Grizzly Bears under each player's control and resolve
/// it; returns each player's Clue count and asserts every creature was destroyed.
fn no_witnesses(seed: u64, creatures: &[usize]) -> Vec<usize> {
    let players = (0..creatures.len() as i32).collect::<Vec<_>>();
    let mut e = engine(seed, &players);
    let bears = creatures
        .iter()
        .enumerate()
        .flat_map(|(player, count)| {
            (0..*count)
                .map(|_| inject_creature_on_battlefield(&mut e, player, "grizzly_bears"))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    ensure_card_in_hand(&mut e, 0, "no_witnesses");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "no_witnesses");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast No Witnesses");
    while !e.state.stack.is_empty() {
        pass_priority_round(&mut e);
    }
    for bear in bears {
        assert_eq!(
            e.state.objects[&bear].zone,
            Zone::Graveyard,
            "then destroy all creatures"
        );
    }
    (0..creatures.len())
        .map(|player| clues(&e, player))
        .collect()
}

#[test]
fn no_witnesses_has_each_player_with_the_most_creatures_investigate() {
    assert_eq!(no_witnesses(561_101, &[1, 3, 2]), [0, 1, 0]);
    assert_eq!(
        no_witnesses(561_102, &[2, 2, 1]),
        [1, 1, 0],
        "every tied player controls the most"
    );
}

#[test]
fn no_witnesses_selects_everyone_when_creature_counts_are_equal() {
    assert_eq!(no_witnesses(561_103, &[1, 1]), [1, 1]);
    assert_eq!(
        no_witnesses(561_104, &[0, 0]),
        [1, 1],
        "with no creatures anywhere, every player is tied for the most"
    );
}

#[test]
fn no_witnesses_ignores_a_player_who_left_the_game() {
    let mut e = engine(561_105, &[0, 1, 2]);
    inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(2, &concede())
        .expect("player 2 concedes");
    ensure_card_in_hand(&mut e, 0, "no_witnesses");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "no_witnesses");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast No Witnesses");
    while !e.state.stack.is_empty() {
        pass_priority_round(&mut e);
    }
    assert_eq!((clues(&e, 0), clues(&e, 1)), (1, 1));
    assert_eq!(clues(&e, 2), 0);
}

/// Tectonic Hellion attacks with `lands[p]` Mountains under each player's control. Sacrifice
/// prompts are answered with each chooser's first legal lands; returns the players asked to
/// choose, in order, and each player's remaining land count.
fn tectonic_hellion(seed: u64, lands: [usize; 2]) -> (Vec<i32>, [usize; 2]) {
    let mut e = engine(seed, &[0, 1]);
    let hellion = inject_permanent_on_battlefield(&mut e, 0, "tectonic_hellion");
    for (player, count) in lands.into_iter().enumerate() {
        for _ in 0..count {
            inject_permanent_on_battlefield(&mut e, player, "mountain");
        }
    }
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![hellion]))
        .expect("Tectonic Hellion attacks");
    let mut choosers = Vec::new();
    for _ in 0..20 {
        if let Some(pending) = e.state.pending_resolution.as_ref() {
            let player = pending.deciding_player;
            let presentation = &pending.presentation;
            let answer = if presentation.ordered {
                presentation.candidates.clone()
            } else {
                choosers.push(player);
                presentation.candidates[..presentation.max as usize].to_vec()
            };
            e.apply_scenario_command(player, &submit_resolution_choice(answer))
                .expect("answer the resolution choice");
        } else if e.state.stack.is_empty() {
            break;
        } else {
            pass_both_players(&mut e);
        }
    }
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    let remaining = [0, 1].map(|player: usize| {
        e.state.players[player]
            .battlefield
            .iter()
            .filter(|oid| e.state.objects[oid].card_id == "mountain")
            .count()
    });
    (choosers, remaining)
}

#[test]
fn tectonic_hellion_makes_the_player_with_the_most_lands_sacrifice_two() {
    let (choosers, remaining) = tectonic_hellion(561_201, [2, 4]);
    assert_eq!(
        choosers,
        [1],
        "only the defending player controls the most lands"
    );
    assert_eq!(remaining, [2, 2]);
}

#[test]
fn tectonic_hellion_makes_every_tied_player_sacrifice_in_apnap_order() {
    let (choosers, remaining) = tectonic_hellion(561_202, [3, 3]);
    assert_eq!(choosers, [0, 1], "the active player chooses first");
    assert_eq!(remaining, [1, 1]);
}

#[test]
fn tectonic_hellion_sacrifices_what_a_player_has_when_they_lead_with_one_land() {
    let (_, remaining) = tectonic_hellion(561_203, [1, 0]);
    assert_eq!(remaining, [0, 0]);
}
