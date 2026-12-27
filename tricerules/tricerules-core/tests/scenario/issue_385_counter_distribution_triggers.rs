//! #385: a triggered ability distributes counters among its targets (CR 601.2d, 603.3d), then
//! doubles the counters on those creatures (CR 701.10e). Card rows cover the plain results.
//!
//! Expected totals come from the printed cards: Hardened Scales adds 1 and Doubling Season doubles
//! each placement on a creature its controller controls, and the doubling is a second placement.
use super::helpers::ScenarioCommandExt;
use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_proto::ruled::v1 as rv1;

const FLYTRAP: &str = "omnivorous_flytrap";
const PLUS: CounterKind = CounterKind::PlusOnePlusOne;
/// Land, creature, instant, sorcery, artifact, enchantment.
const SIX_TYPES: [&str; 6] = [
    "forest",
    "grizzly_bears",
    "lightning_bolt",
    "divination",
    "bonesplitter",
    "pacifism",
];

/// A three-player game with player 0's Flytrap spell resolved and its trigger awaiting targets,
/// after `types` cards went to that player's graveyard.
fn flytrap_entered(
    types: usize,
    board: &[(usize, &str)],
) -> (GameEngine, Vec<u32>, RuledEventBatch) {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        385_001,
        &[0, 1, 2],
        20,
        Some(vec![deck_with("forest", &[]); 3]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut e);
    let board = board
        .iter()
        .map(|&(player, card)| inject_permanent_on_battlefield(&mut e, player, card))
        .collect();
    for card in &SIX_TYPES[..types] {
        inject_graveyard_card(&mut e, 0, card);
    }
    inject_card_into_hand(&mut e, 0, FLYTRAP);
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, FLYTRAP);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap();
    let asked = resolve(&mut e);
    (e, board, asked)
}

/// Everyone passes until the stack is empty or a player must choose. Returns the last batch.
fn resolve(e: &mut GameEngine) -> RuledEventBatch {
    loop {
        let actor = e.state.priority_player_id();
        let batch = e.apply_scenario_command(actor, &pass()).unwrap();
        if e.state.stack.is_empty() || e.state.blocking_choice().is_some() {
            return batch;
        }
    }
}

fn announce(shares: &[(u32, u32)]) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(rv1::ChooseTriggerTarget {
            targets: shares
                .iter()
                .map(|&(object_id, counter_amount)| TargetRef {
                    object_id,
                    counter_amount,
                    kind: rv1::TargetRefKind::Permanent as i32,
                    expected_zone_change_generation: Some(0),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })),
    }
}

fn choose(e: &mut GameEngine, batch: &RuledEventBatch, source: &str) -> RuledEventBatch {
    let choice = find_resolution_choice(batch).expect("a replacement prompt");
    let option = choice
        .replacement_options
        .iter()
        .find(|option| option.source_card_name == source)
        .unwrap_or_else(|| panic!("{source} in {:?}", choice.replacement_options));
    e.apply_command(
        choice.deciding_player_id,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: choice.resolution_prompt_id,
                chosen_object_ids: vec![option.application_id],
                ..Default::default()
            })),
        },
    )
    .unwrap()
}

fn plus(e: &GameEngine, oid: u32) -> u32 {
    e.state.objects[&oid].counter_count(PLUS)
}

#[test]
fn the_offer_publishes_the_division_and_a_bad_division_leaves_the_trigger_waiting() {
    let (mut e, board, asked) = flytrap_entered(4, &[(1, "grizzly_bears"), (2, "grizzly_bears")]);
    let offer = asked
        .events
        .into_iter()
        .find_map(|event| match event.ev {
            Some(Ev::TriggerNeedsTarget(offer)) => offer.targets,
            _ => None,
        })
        .expect("the trigger's target offer");
    let allocation = offer.counter_allocation.expect("a counter division");
    assert_eq!((allocation.fixed_total, allocation.group_index), (2, 0));
    assert_eq!((offer.groups[0].min, offer.groups[0].max), (1, 2));
    assert!(offer.groups[0]
        .valid_permanent_targets
        .iter()
        .any(|candidate| candidate.object_id == board[0]));

    let (a, b) = (board[0], board[1]);
    let before = ron::to_string(&e.state).unwrap();
    for shares in [vec![(a, 1)], vec![(a, 2), (b, 1)], vec![(a, 2), (b, 0)]] {
        assert!(
            e.apply_command(0, &announce(&shares)).is_err(),
            "{shares:?}"
        );
        assert_eq!(ron::to_string(&e.state).unwrap(), before);
    }
    e.apply_command(0, &announce(&[(a, 1), (b, 1)])).unwrap();
    resolve(&mut e);
    assert_eq!((plus(&e, a), plus(&e, b)), (1, 1));
}

/// CR 603.4 and 608.2b/c: the four-type check repeats on resolution, the six-type check happens
/// only then, and an illegal target gets neither its share nor the doubling.
#[test]
fn resolution_rechecks_the_graveyard_and_the_targets() {
    for (types, removed, added, expected) in
        [(4, 1, 0, [0, 0]), (4, 0, 2, [2, 2]), (6, 1, 0, [1, 1])]
    {
        let (mut e, board, _) =
            flytrap_entered(types, &[(1, "grizzly_bears"), (2, "grizzly_bears")]);
        e.apply_command(0, &announce(&[(board[0], 1), (board[1], 1)]))
            .unwrap();
        for _ in 0..removed {
            e.state.players[0].graveyard.pop();
        }
        for card in &SIX_TYPES[types..types + added] {
            inject_graveyard_card(&mut e, 0, card);
        }
        resolve(&mut e);
        assert_eq!(
            board.iter().map(|&b| plus(&e, b)).collect::<Vec<_>>(),
            expected
        );
    }

    let (mut e, board, _) = flytrap_entered(6, &[(1, "grizzly_bears"), (2, "grizzly_bears")]);
    e.apply_command(0, &announce(&[(board[0], 1), (board[1], 1)]))
        .unwrap();
    e.state.zone_change_generation.insert(board[0], 1);
    resolve(&mut e);
    assert_eq!((plus(&e, board[0]), plus(&e, board[1])), (0, 2));
}

/// "Double the number of +1/+1 counters" counts those already there and no other kind.
#[test]
fn doubling_covers_older_plus_counters_and_no_other_kind() {
    let (mut e, board, _) = flytrap_entered(6, &[(1, "grizzly_bears")]);
    let bears = e.state.objects.get_mut(&board[0]).unwrap();
    bears.set_counter(PLUS, 3);
    bears.set_counter(CounterKind::Charge, 2);
    e.apply_command(0, &announce(&[(board[0], 2)])).unwrap();
    resolve(&mut e);
    assert_eq!(plus(&e, board[0]), 10);
    assert_eq!(
        e.state.objects[&board[0]].counter_count(CounterKind::Charge),
        2
    );
}

const REPLACED: [(usize, &str); 4] = [
    (1, "grizzly_bears"),
    (2, "grizzly_bears"),
    (1, "hardened_scales"),
    (1, "doubling_season"),
];

#[test]
fn both_placements_ask_for_the_replacement_order_and_doubling_reads_the_committed_counters() {
    let (mut e, board, _) = flytrap_entered(6, &REPLACED);
    e.apply_command(0, &announce(&[(board[0], 1), (board[1], 1)]))
        .unwrap();
    let asked = resolve(&mut e);
    assert_eq!((plus(&e, board[0]), plus(&e, board[1])), (0, 0));
    let asked = choose(&mut e, &asked, "Hardened Scales");
    // (1 + 1) * 2, then the doubling proposes four more: 4 * 2 + 1.
    assert_eq!((plus(&e, board[0]), plus(&e, board[1])), (4, 1));
    let done = choose(&mut e, &asked, "Doubling Season");
    assert!(find_resolution_choice(&done).is_none());
    assert_eq!((plus(&e, board[0]), plus(&e, board[1])), (13, 2));
    assert!(e.state.stack.is_empty());
}

/// CR 608.2m / 800.4a: a doubling that began finishes for the creatures that remain.
#[test]
fn a_player_leaving_during_the_doubling_keeps_it_for_the_remaining_creatures() {
    for leaver in [0, 1] {
        let (mut e, board, _) = flytrap_entered(6, &REPLACED);
        e.apply_command(0, &announce(&[(board[0], 1), (board[1], 1)]))
            .unwrap();
        let asked = resolve(&mut e);
        let asked = choose(&mut e, &asked, "Hardened Scales");
        assert_eq!((plus(&e, board[0]), plus(&e, board[1])), (4, 1));
        e.apply_command(leaver, &concede()).unwrap();
        if leaver == 0 {
            choose(&mut e, &asked, "Doubling Season");
            assert_eq!(plus(&e, board[0]), 13);
        }
        assert!(e.state.pending_resolution.is_none(), "leaver {leaver}");
        assert_eq!(plus(&e, board[1]), 2, "leaver {leaver}");
    }
}
