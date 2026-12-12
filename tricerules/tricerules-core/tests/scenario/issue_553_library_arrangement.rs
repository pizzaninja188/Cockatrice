//! Issue #553: CR 401.4 owner-private arrangement of cards put on top of a library together.
//!
//! "If an effect puts two or more cards in a specific position in a library at the same time,
//! the owner of those cards may arrange them in any order. That library's owner doesn't reveal
//! the order" (CR 401.4). Bone Harvest's 2004-10-04 ruling: the cards put on top are shown, their
//! order is not. Expected library orders below are the order the owner submits, never the order
//! the engine happened to emit.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{RuledEventBatch, TargetRef};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("swamp", &["bone_harvest", "gravepurge"]),
        deck_with("forest", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index: 0,
        ..Default::default()
    }
}

/// Cast `card` ({2}{B}) at the given graveyard cards and pass priority until it starts resolving.
fn cast_and_resolve(e: &mut GameEngine, card: &str, targets: &[u32]) -> RuledEventBatch {
    ensure_card_in_hand(e, 0, card);
    give_mana(
        e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(
        0,
        &cast_spell(slot, targets.iter().copied().map(target).collect()),
    )
    .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_both_passes(e)
}

fn library_top(e: &GameEngine, player: usize, count: usize) -> Vec<u32> {
    e.state.players[player]
        .library
        .iter()
        .take(count)
        .copied()
        .collect()
}

/// What an opponent's relay copy may contain: owner-private logs, decider-private prompts and
/// other players' per-player zone views are routed only to their own player.
fn opponent_view(batch: &RuledEventBatch, opponent: i32) -> Vec<rv1::RuledEvent> {
    batch
        .events
        .iter()
        .filter(|event| match &event.ev {
            Some(Ev::Log(log)) => log.visible_to_player_id.is_none_or(|id| id == opponent),
            Some(Ev::ResolutionChoiceRequired(choice)) => {
                choice.choice_kind != rv1::ChoiceKind::PrivateReplacement as i32
            }
            _ => true,
        })
        .cloned()
        .map(|mut event| {
            if let Some(Ev::ZoneView(view)) = &mut event.ev {
                view.per_player
                    .retain(|player| player.player_id == opponent);
            }
            event
        })
        .collect()
}

fn three_bears(e: &mut GameEngine) -> [u32; 3] {
    [
        inject_graveyard_card(e, 0, "grizzly_bears"),
        inject_graveyard_card(e, 0, "grizzly_bears"),
        inject_graveyard_card(e, 0, "grizzly_bears"),
    ]
}

#[test]
fn issue_553_bone_harvest_owner_privately_arranges_its_cards_on_top() {
    let mut e = engine(553_001);
    let [a, b, c] = three_bears(&mut e);
    let hand_before = e.state.players[0].hand.len();
    let offer = cast_and_resolve(&mut e, "bone_harvest", &[a, b, c]);

    let choice = find_resolution_choice(&offer).expect("owner arranges the three cards");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(
        choice.choice_kind,
        rv1::ChoiceKind::PrivateReplacement as i32
    );
    assert!(choice.ordered);
    assert_eq!((choice.min, choice.max), (3, 3));
    let mut offered = choice.candidate_object_ids.clone();
    offered.sort_unstable();
    let mut expected = vec![a, b, c];
    expected.sort_unstable();
    assert_eq!(offered, expected);
    assert!(
        [a, b, c]
            .iter()
            .all(|id| e.state.objects[id].zone == Zone::Graveyard),
        "nothing moves before the arrangement is chosen"
    );

    // Neither the target order nor its reverse: the owner's own arrangement, top card first.
    e.apply_scenario_command(0, &submit_resolution_choice(vec![b, a, c]))
        .expect("submit arrangement");
    assert_eq!(library_top(&e, 0, 3), vec![b, a, c]);
    assert!(e.state.stack.is_empty());
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "Bone Harvest draws at the next upkeep, not on resolution"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    assert_eq!(e.state.stack.len(), 1, "the delayed draw triggers");
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].hand.contains(&b),
        "the chosen top card is drawn"
    );
    assert_eq!(library_top(&e, 0, 2), vec![a, c]);
}

#[test]
fn issue_553_the_arrangement_is_not_reconstructible_from_the_opponents_events() {
    let run = |order: fn([u32; 3]) -> Vec<u32>| {
        let mut e = engine(553_002);
        let cards = three_bears(&mut e);
        let offer = cast_and_resolve(&mut e, "bone_harvest", &cards);
        let answer = e
            .apply_scenario_command(0, &submit_resolution_choice(order(cards)))
            .expect("submit arrangement");
        (
            opponent_view(&offer, 1),
            opponent_view(&answer, 1),
            answer,
            library_top(&e, 0, 3),
            cards,
        )
    };
    let (offer_one, public_one, private_one, top_one, cards) = run(|[a, b, c]| vec![c, b, a]);
    let (offer_two, public_two, _, top_two, _) = run(|[a, b, c]| vec![a, b, c]);
    assert_ne!(top_one, top_two, "the two arrangements really differ");
    assert_eq!(offer_one, offer_two);
    assert_eq!(public_one, public_two, "the opponent sees the same events");

    // The opponent still learns which cards moved, as the ruling requires.
    let moved = public_one
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::PermanentMoved(moved))
                if moved.destination == rv1::permanent_moved::Destination::Library as i32 =>
            {
                Some(moved.object_id)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(moved, cards.to_vec());
    // Only the owner is told the arrangement.
    assert!(private_one.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::Log(log)) if log.visible_to_player_id == Some(0) && log.text.contains("top first")
    )));
}

#[test]
fn issue_553_a_single_card_needs_no_arrangement() {
    let mut e = engine(553_003);
    let a = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let batch = cast_and_resolve(&mut e, "bone_harvest", &[a]);
    assert!(find_resolution_choice(&batch).is_none());
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(library_top(&e, 0, 1), vec![a]);
}

#[test]
fn issue_553_invalid_arrangements_are_rejected_without_moving_anything() {
    let mut e = engine(553_004);
    let [a, b, c] = three_bears(&mut e);
    cast_and_resolve(&mut e, "bone_harvest", &[a, b, c]);
    let library_before = e.state.players[0].library.clone();
    for (answer, player) in [
        (vec![a, b], 0),
        (vec![a, a, b], 0),
        (vec![a, b, 999_999], 0),
        (vec![a, b, c], 1),
    ] {
        assert!(
            e.apply_scenario_command(player, &submit_resolution_choice(answer.clone()))
                .is_err(),
            "{answer:?} from P{player} is rejected"
        );
        assert!(e.state.pending_resolution.is_some());
        assert_eq!(e.state.players[0].library, library_before);
        assert!([a, b, c]
            .iter()
            .all(|id| e.state.objects[id].zone == Zone::Graveyard));
    }
    e.apply_scenario_command(0, &submit_resolution_choice(vec![c, a, b]))
        .expect("a complete arrangement is accepted after rejections");
    assert_eq!(library_top(&e, 0, 3), vec![c, a, b]);
}

#[test]
fn issue_553_a_stale_target_is_left_out_of_the_arrangement() {
    let mut e = engine(553_005);
    let [a, b, c] = three_bears(&mut e);
    ensure_card_in_hand(&mut e, 0, "bone_harvest");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "bone_harvest");
    e.apply_scenario_command(0, &cast_spell(slot, vec![target(a), target(b), target(c)]))
        .expect("cast");
    // `b` leaves the graveyard before resolution, so it is an illegal target (CR 608.2b).
    e.state.players[0].graveyard.retain(|oid| *oid != b);
    e.state.objects.get_mut(&b).expect("target").zone = Zone::Exile;
    e.state.players[0].exile.push(b);
    let offer = resolve_both_passes(&mut e);
    let choice = find_resolution_choice(&offer).expect("two cards still need an arrangement");
    let mut offered = choice.candidate_object_ids.clone();
    offered.sort_unstable();
    let mut expected = vec![a, c];
    expected.sort_unstable();
    assert_eq!(offered, expected);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![c, a]))
        .expect("arrange the two legal cards");
    assert_eq!(library_top(&e, 0, 2), vec![c, a]);
    assert_eq!(e.state.objects[&b].zone, Zone::Exile);
}

#[test]
fn issue_553_a_commander_sent_to_the_command_zone_leaves_the_arrangement() {
    let mut e = engine(553_006);
    let [a, b, commander] = three_bears(&mut e);
    // Designates the physical object for the CR 903.9b choice; it is not a deck-list test.
    e.state.players[0]
        .declared_commander_object_ids
        .push(commander);
    // Its owner already left it in the graveyard under CR 903.9a for this zone change.
    let generation = e
        .state
        .zone_change_generation
        .get(&commander)
        .copied()
        .unwrap_or(0);
    e.state
        .commander_sba_checked_generations
        .insert(commander, generation);
    let offer = cast_and_resolve(&mut e, "gravepurge", &[a, b, commander]);
    let commander_choice = find_resolution_choice(&offer).expect("commander replacement first");
    assert!(commander_choice.prompt_text.contains("903.9b"));
    assert_eq!(
        commander_choice.choice_kind,
        rv1::ChoiceKind::ResolutionBranch as i32
    );
    let mut command_zone = submit_resolution_choice(Vec::new());
    let Some(Cmd::SubmitResolutionChoice(answer)) = command_zone.cmd.as_mut() else {
        unreachable!()
    };
    answer.decision = rv1::ResolutionChoiceDecision::SelectBranch as i32;
    answer.selected_branch_index = 0;
    let arrangement = e
        .apply_scenario_command(0, &command_zone)
        .expect("choose the command zone");
    let choice = find_resolution_choice(&arrangement).expect("the two other cards are arranged");
    let mut offered = choice.candidate_object_ids.clone();
    offered.sort_unstable();
    let mut expected = vec![a, b];
    expected.sort_unstable();
    assert_eq!(offered, expected);
    let hand_before = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &submit_resolution_choice(vec![a, b]))
        .expect("arrange");
    assert_eq!(e.state.objects[&commander].zone, Zone::Command);
    // Gravepurge then draws the chosen top card.
    assert!(e.state.players[0].hand.contains(&a));
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(library_top(&e, 0, 1), vec![b]);
}

fn resolve_both_passes(e: &mut GameEngine) -> RuledEventBatch {
    let mut batch = RuledEventBatch::default();
    for _ in 0..2 {
        batch = e
            .apply_scenario_command(e.state.priority_player_id(), &pass())
            .expect("pass priority");
    }
    batch
}
