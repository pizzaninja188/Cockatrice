use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;

#[test]
fn opening_choose_first_london_mulligan_then_start() {
    use tricerules_proto::ruled::v1::ruled_command::Cmd;
    use tricerules_proto::ruled::v1::{
        ChooseStartingPlayer, MulliganDecision, PutOpeningHandOnBottom, RuledCommand,
    };
    // seed 100 → chooser is player_ids[0] == 5
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        100,
        &[5, 6],
        20,
        None,
        false,
    )
    .expect("new");
    let chooser = e.state.opening.as_ref().expect("opening").chooser;
    assert_eq!(chooser, 5);
    e.apply_scenario_command(
        chooser,
        &RuledCommand {
            cmd: Some(Cmd::ChooseStartingPlayer(ChooseStartingPlayer {
                starting_player_id: 5,
            })),
        },
    )
    .expect("choose first");
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.turn_history.current.player(5).cards_drawn, 0);
    assert_eq!(e.state.turn_history.current.player(6).cards_drawn, 0);
    e.apply_scenario_command(
        5,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: false })),
        },
    )
    .expect("mulligan");
    assert_eq!(e.state.turn_history.current.player(5).cards_drawn, 0);
    assert_eq!(e.state.opening.as_ref().unwrap().mulligans_taken[0], 1);
    assert_eq!(
        e.state.opening.as_ref().unwrap().mulligan_actor,
        Some(6),
        "after a mulligan, the other player is offered a decision while they have not kept"
    );
    e.apply_scenario_command(
        6,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: true })),
        },
    )
    .expect("p6 keep (opponent locked in first)");
    assert!(e.state.opening.as_ref().unwrap().resolved[1]);
    assert_eq!(
        e.state.opening.as_ref().unwrap().mulligan_actor,
        Some(5),
        "once the opponent has kept, the mulliganing player acts again"
    );
    e.apply_scenario_command(
        5,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: true })),
        },
    )
    .expect("keep to bottom");
    let hi = 0u32;
    e.apply_scenario_command(
        5,
        &RuledCommand {
            cmd: Some(Cmd::PutOpeningHandOnBottom(PutOpeningHandOnBottom {
                hand_card_index: hi,
            })),
        },
    )
    .expect("bottom one");
    assert!(e.state.opening.is_none());
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::Upkeep);
    assert_eq!(e.state.turn_history.current.player(5).cards_drawn, 0);
    assert_eq!(e.state.turn_history.current.player(6).cards_drawn, 0);
}

#[test]
fn opening_mulligan_to_zero_auto_keeps_and_enters_bottom_phase() {
    use tricerules_proto::ruled::v1::ruled_command::Cmd;
    use tricerules_proto::ruled::v1::{
        ChooseStartingPlayer, MulliganDecision, PutOpeningHandOnBottom, RuledCommand,
    };
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        100,
        &[5, 6],
        20,
        None,
        false,
    )
    .expect("new");
    let chooser = e.state.opening.as_ref().unwrap().chooser;
    e.apply_scenario_command(
        chooser,
        &RuledCommand {
            cmd: Some(Cmd::ChooseStartingPlayer(ChooseStartingPlayer {
                starting_player_id: 5,
            })),
        },
    )
    .expect("choose first");

    // P5 (starting player) mulligans first; P6 keeps on their turn; then P5 mulligans 6 more times.
    e.apply_scenario_command(
        5,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: false })),
        },
    )
    .expect("p5 first mulligan");
    e.apply_scenario_command(
        6,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: true })),
        },
    )
    .expect("p6 keep");
    // P5 mulligans 6 more times (7 total → auto-keep at 0).
    for _ in 0..6 {
        e.apply_scenario_command(
            5,
            &RuledCommand {
                cmd: Some(Cmd::Mulligan(MulliganDecision { keep: false })),
            },
        )
        .expect("mulligan");
    }

    // After the 7th mulligan the engine must auto-keep: bottom phase active, no more keep/mulligan.
    let op = e
        .state
        .opening
        .as_ref()
        .expect("opening still active for bottom");
    assert_eq!(op.mulligans_taken[0], 7, "7 mulligans taken");
    assert!(op.bottom.is_some(), "bottom phase must be active");
    assert_eq!(op.bottom.unwrap().1, 7, "must place 7 cards on bottom");
    // mulligan_actor still points to P5 (they are bottoming).
    assert_eq!(op.mulligan_actor, Some(5));

    // P5 places all 7 cards on the bottom one by one.
    for _ in 0..7 {
        e.apply_scenario_command(
            5,
            &RuledCommand {
                cmd: Some(Cmd::PutOpeningHandOnBottom(PutOpeningHandOnBottom {
                    hand_card_index: 0,
                })),
            },
        )
        .expect("place on bottom");
    }

    // Opening complete; P5 has 0 cards in hand.
    assert!(e.state.opening.is_none(), "opening should be finished");
    assert_eq!(e.state.players[0].hand.len(), 0);
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::Upkeep);
}

#[test]
fn opening_mulligan_to_zero_cannot_mulligan_further() {
    use tricerules_proto::ruled::v1::ruled_command::Cmd;
    use tricerules_proto::ruled::v1::{ChooseStartingPlayer, MulliganDecision, RuledCommand};
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        100,
        &[5, 6],
        20,
        None,
        false,
    )
    .expect("new");
    let chooser = e.state.opening.as_ref().unwrap().chooser;
    e.apply_scenario_command(
        chooser,
        &RuledCommand {
            cmd: Some(Cmd::ChooseStartingPlayer(ChooseStartingPlayer {
                starting_player_id: 5,
            })),
        },
    )
    .expect("choose first");

    // P5 mulligans first, then P6 keeps, then P5 mulligans 6 more (7 total → auto-keep).
    e.apply_scenario_command(
        5,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: false })),
        },
    )
    .expect("p5 first mulligan");
    e.apply_scenario_command(
        6,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: true })),
        },
    )
    .expect("p6 keep");
    for _ in 0..6 {
        e.apply_scenario_command(
            5,
            &RuledCommand {
                cmd: Some(Cmd::Mulligan(MulliganDecision { keep: false })),
            },
        )
        .expect("mulligan");
    }

    // An 8th Mulligan { keep: false } must be rejected (bottom phase is active, not mulligan phase).
    let err = e.apply_scenario_command(
        5,
        &RuledCommand {
            cmd: Some(Cmd::Mulligan(MulliganDecision { keep: false })),
        },
    );
    assert!(
        err.is_err(),
        "must reject further mulligan when bottom phase is active"
    );
}

// ── Concede availability ───────────────────────────────────────────────────────

#[test]
fn concede_is_legal_during_opening_sequence() {
    use prost::Message;

    // CR 104.3a: a player may concede at any time. Regression: during the choose-first / mulligan
    // opening sequence every non-opening command (including Concede) was rejected, so a player
    // could not bail out before the first turn.
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        11,
        &[0, 1],
        20,
        None,
        false,
    )
    .expect("new");
    assert!(
        e.state.opening.is_some(),
        "engine is still in the opening/mulligan sequence"
    );
    let command_index_before = e.state.command_index;
    let response = e.player_command_ipc(0, &concede().encode_to_vec());
    assert!(response.ok, "a player may concede during opening");
    assert_eq!(
        e.state.winner(),
        Some(1),
        "the opponent wins once the other player concedes"
    );
    assert_eq!(e.state.command_index, command_index_before + 1);

    let batch = response.batch.expect("successful concession batch");
    let logs: Vec<_> = batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::Log(log)) => Some(log.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(logs, ["P0 conceded", "Game over. Winner: 1"]);
    assert!(
        batch.legal_by_player.is_empty(),
        "a terminal batch must clear every legal action"
    );

    let rejected = e.player_command_ipc(1, &pass().encode_to_vec());
    assert!(!rejected.ok, "commands after game over are rejected");
    assert_eq!(rejected.error, "illegal command: game over");
    assert_eq!(
        e.state.command_index,
        command_index_before + 1,
        "a rejected post-game command is not replayed"
    );
}

/// The engine accepts only the player counts covered by free-for-all integration scenarios.
#[test]
fn engine_accepts_up_to_four_player_free_for_all() {
    for player_ids in [vec![], vec![5], vec![5, 6, 7, 8, 9]] {
        let err = GameEngine::new(
            tricerules_cards::registry::global(),
            1,
            &player_ids,
            20,
            None,
            true,
        )
        .err()
        .unwrap_or_else(|| panic!("{} players must be rejected", player_ids.len()));
        assert!(
            format!("{err:?}").contains("requires 2 to 4 players"),
            "unexpected error for {} players: {err:?}",
            player_ids.len()
        );
    }
    assert!(
        GameEngine::new(
            tricerules_cards::registry::global(),
            1,
            &[5, 6],
            20,
            None,
            true
        )
        .is_ok(),
        "two players is still accepted"
    );
    assert!(
        GameEngine::new(
            tricerules_cards::registry::global(),
            1,
            &[5, 6, 7],
            20,
            None,
            true
        )
        .is_ok(),
        "three-player free-for-all must construct normally"
    );
    assert!(
        GameEngine::new(
            tricerules_cards::registry::global(),
            1,
            &[5, 6, 7, 8],
            20,
            None,
            true
        )
        .is_ok(),
        "four-player free-for-all must construct normally"
    );
}

#[test]
fn structured_opening_actions_follow_authority_and_remaining_progress() {
    use tricerules_proto::ruled::v1::{
        ruled_command::Cmd, ChooseStartingPlayer, MulliganDecision, OpeningStage,
        PutOpeningHandOnBottom, RuledCommand,
    };
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        100,
        &[7, 19],
        20,
        None,
        false,
    )
    .unwrap();
    let chooser = e.state.opening.as_ref().unwrap().chooser;
    let other = if chooser == 7 { 19 } else { 7 };
    let initial = e.initial_response_batch();
    let offer = initial.legal_by_player[&chooser].opening.as_ref().unwrap();
    assert_eq!(offer.stage(), OpeningStage::ChooseStartingPlayer);
    assert_eq!(offer.eligible_starting_player_ids, [7, 19]);
    let waiting = initial.legal_by_player[&other].opening.as_ref().unwrap();
    assert_eq!(waiting.deciding_player_id, chooser);
    assert!(waiting.eligible_starting_player_ids.is_empty());
    let choose = RuledCommand {
        cmd: Some(Cmd::ChooseStartingPlayer(ChooseStartingPlayer {
            starting_player_id: 7,
        })),
    };
    let before = e.state.command_index;
    assert!(e.apply_scenario_command(other, &choose).is_err());
    assert_eq!(e.state.command_index, before);
    e.apply_scenario_command(chooser, &choose).unwrap();
    assert!(e.apply_scenario_command(chooser, &choose).is_err());
    let redraw = RuledCommand {
        cmd: Some(Cmd::Mulligan(MulliganDecision { keep: false })),
    };
    let keep = RuledCommand {
        cmd: Some(Cmd::Mulligan(MulliganDecision { keep: true })),
    };
    let first = e.apply_scenario_command(7, &redraw).unwrap();
    let waiting = first.legal_by_player[&7].opening.as_ref().unwrap();
    assert_eq!(waiting.mulligans_taken, 1);
    assert!(!waiting.can_keep && !waiting.can_redraw);
    assert!(
        first.legal_by_player[&19]
            .opening
            .as_ref()
            .unwrap()
            .can_keep
    );
    assert!(e.apply_scenario_command(7, &redraw).is_err());
    e.apply_scenario_command(19, &keep).unwrap();
    e.apply_scenario_command(7, &redraw).unwrap();
    let bottom = e.apply_scenario_command(7, &keep).unwrap();
    let offer = bottom.legal_by_player[&7].opening.as_ref().unwrap();
    assert_eq!(offer.stage(), OpeningStage::Bottom);
    assert_eq!(offer.bottom_cards_remaining, 2);
    assert!(!offer.can_keep && !offer.can_redraw);
    assert!(e.apply_scenario_command(7, &redraw).is_err());
    let put = RuledCommand {
        cmd: Some(Cmd::PutOpeningHandOnBottom(PutOpeningHandOnBottom {
            hand_card_index: 0,
        })),
    };
    assert!(e.apply_scenario_command(19, &put).is_err());
    let partial = e.apply_scenario_command(7, &put).unwrap();
    let refreshed = e.initial_response_batch();
    assert_eq!(
        partial.legal_by_player[&7].opening,
        refreshed.legal_by_player[&7].opening
    );
    let offer = refreshed.legal_by_player[&7].opening.as_ref().unwrap();
    assert_eq!(offer.mulligans_taken, 2);
    assert_eq!(offer.bottom_cards_remaining, 1);
    assert_eq!(
        refreshed.legal_by_player[&19]
            .opening
            .as_ref()
            .unwrap()
            .bottom_cards_remaining,
        0
    );
    let finished = e.apply_scenario_command(7, &put).unwrap();
    assert!(finished
        .legal_by_player
        .values()
        .all(|a| a.opening.is_none()));
    assert!(e.apply_scenario_command(7, &put).is_err());
}

/// CR 103.5 / 103.5c: the published sizes match the hand each choice really leaves, with the first
/// mulligan free only when more than two players started the game.
#[test]
fn opening_offers_publish_the_hand_sizes_of_keeping_and_mulliganing() {
    use tricerules_proto::ruled::v1::{
        ruled_command::Cmd, ChooseStartingPlayer, MulliganDecision, OpeningStage,
        PutOpeningHandOnBottom, RuledCommand,
    };
    let command = |cmd| RuledCommand { cmd: Some(cmd) };
    let two: &[(u32, u32)] = &[(7, 6), (6, 5), (5, 4), (4, 3), (3, 2), (2, 1), (1, 0)];
    let multiplayer: Vec<_> = std::iter::once((7, 7)).chain(two.iter().copied()).collect();
    for (seats, expected) in [
        (&[5, 6][..], two),
        (&[5, 6, 7][..], &multiplayer[..]),
        (&[5, 6, 7, 8][..], &multiplayer[..]),
    ] {
        for mulligans in 0..expected.len() {
            let mut e = GameEngine::new(
                tricerules_cards::registry::global(),
                0,
                seats,
                20,
                None,
                false,
            )
            .unwrap();
            let chooser = e.state.opening.as_ref().unwrap().chooser;
            let choose = Cmd::ChooseStartingPlayer(ChooseStartingPlayer {
                starting_player_id: 5,
            });
            let mut batch = e.apply_scenario_command(chooser, &command(choose)).unwrap();
            let mut taken = 0;
            while !e.state.opening.as_ref().is_none_or(|op| op.resolved[0]) {
                let actor = batch.legal_by_player[&5]
                    .opening
                    .as_ref()
                    .unwrap()
                    .deciding_player_id;
                for (id, legal) in &batch.legal_by_player {
                    let offer = legal.opening.as_ref().unwrap();
                    if *id != actor || offer.stage() != OpeningStage::Mulligan {
                        assert_eq!((offer.keep_hand_size, offer.redraw_hand_size), (0, 0));
                    }
                }
                let offer = batch.legal_by_player[&actor].opening.as_ref().unwrap();
                let next = if offer.stage() == OpeningStage::Bottom {
                    Cmd::PutOpeningHandOnBottom(PutOpeningHandOnBottom { hand_card_index: 0 })
                } else {
                    let depth = if actor == 5 { taken } else { 0 };
                    assert_eq!(
                        (offer.keep_hand_size, offer.redraw_hand_size),
                        expected[depth],
                        "{} players, P{actor} after {depth} mulligans",
                        seats.len()
                    );
                    let keep = actor != 5 || taken == mulligans;
                    taken += usize::from(!keep);
                    Cmd::Mulligan(MulliganDecision { keep })
                };
                batch = e.apply_scenario_command(actor, &command(next)).unwrap();
            }
            assert_eq!(
                e.state.players[0].hand.len() as u32,
                expected[mulligans].0,
                "{} players keeping after {mulligans} mulligans",
                seats.len()
            );
        }
    }
}
