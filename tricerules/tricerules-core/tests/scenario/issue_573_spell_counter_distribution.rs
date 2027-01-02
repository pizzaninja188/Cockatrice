//! #573: a spell, or one mode of a modal spell, distributes counters among its targets (CR 601.2d).
//! Card rows cover the plain results and the rejected divisions.
//!
//! Expected totals come from the printed cards: Hardened Scales adds 1 and Doubling Season doubles
//! each placement on a creature its controller controls, and Biogenic Upgrade's doubling is a
//! second placement (CR 701.10e).
use super::helpers::ScenarioCommandExt;
use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;

const UPGRADE: &str = "biogenic_upgrade";
const PLUS: CounterKind = CounterKind::PlusOnePlusOne;
/// Abzan Charm's counter mode after a mode that targets too, so each mode has its own group 0.
const CHARM: &str = r#"(
    id: "modal_distribution_fixture", name: "Modal Distribution Fixture",
    face_id: "modal_distribution_fixture", mana_cost: "{0}", types: ["Instant"],
    modal_spell: Some((min_modes: 1, max_modes: 2, modes: [
        (mode_id: "mode_01", presentation: Fallback,
            effects: [GrantKeywords(subject: Chosen((kind: Creature)), keywords: [Flying])]),
        (mode_id: "mode_02", presentation: Fallback,
            effects: [
                DistributeCounters(counter: PlusOnePlusOne, count: 2, subject: Chosen((kind: Creature))),
                GainLife(amount: 7, who: Controller),
            ],
            targeting: Some((groups: [(min: 1, max: 2, effect_indices: [0])]))),
    ])),
)"#;
const BOARD: [(usize, &str); 4] = [
    (1, "grizzly_bears"),
    (2, "grizzly_bears"),
    (1, "hardened_scales"),
    (1, "doubling_season"),
];

/// Three players in player 0's main phase, with `board` in play.
fn game(
    registry: &'static tricerules_cards::CardRegistry,
    board: &[(usize, &str)],
) -> (GameEngine, Vec<u32>) {
    let mut e = GameEngine::new(
        registry,
        573_001,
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
    (e, board)
}

fn shares(amounts: &[(u32, u32)]) -> Vec<TargetRef> {
    amounts
        .iter()
        .map(|&(object_id, counter_amount)| TargetRef {
            object_id,
            counter_amount,
            kind: rv1::TargetRefKind::Permanent as i32,
            expected_zone_change_generation: Some(0),
            ..Default::default()
        })
        .collect()
}

/// Player 0 casts `card` from hand with the given command edit.
fn cast(e: &mut GameEngine, card: &str, edit: impl FnOnce(&mut rv1::CastSpell)) -> u32 {
    let oid = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let mut command = cast_spell(hand_index_for_card(e, 0, card), vec![]);
    let Some(Cmd::CastSpell(spell)) = &mut command.cmd else {
        unreachable!()
    };
    edit(spell);
    e.apply_scenario_command(0, &command).unwrap();
    oid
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

fn answer(e: &mut GameEngine, batch: &RuledEventBatch, chosen: Vec<u32>) -> RuledEventBatch {
    let choice = find_resolution_choice(batch).expect("a resolution prompt");
    e.apply_command(
        choice.deciding_player_id,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: choice.resolution_prompt_id,
                chosen_object_ids: chosen,
                ..Default::default()
            })),
        },
    )
    .unwrap()
}

fn choose(e: &mut GameEngine, batch: &RuledEventBatch, source: &str) -> RuledEventBatch {
    let application = find_resolution_choice(batch)
        .expect("a replacement prompt")
        .replacement_options
        .iter()
        .find(|option| option.source_card_name == source)
        .unwrap_or_else(|| panic!("no {source} option"))
        .application_id;
    answer(e, batch, vec![application])
}

fn plus(e: &GameEngine, board: &[u32]) -> (u32, u32) {
    let count = |oid| {
        e.state
            .objects
            .get(&oid)
            .map_or(0, |object| object.counter_count(PLUS))
    };
    (count(board[0]), count(board[1]))
}

#[test]
fn both_placements_of_a_spell_wait_for_the_replacement_order() {
    let (mut e, board) = game(tricerules_cards::registry::global(), &BOARD);
    let upgrade = cast(&mut e, UPGRADE, |spell| {
        spell.targets = shares(&[(board[0], 1), (board[1], 2)]);
    });
    let asked = resolve(&mut e);
    assert_eq!(plus(&e, &board), (0, 0));
    let asked = choose(&mut e, &asked, "Hardened Scales");
    // (1 + 1) * 2, then the doubling proposes four more: 4 * 2 + 1.
    assert_eq!(plus(&e, &board), (4, 2));
    let done = choose(&mut e, &asked, "Doubling Season");
    assert!(find_resolution_choice(&done).is_none());
    assert_eq!(plus(&e, &board), (13, 4));
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&upgrade].zone, Zone::Graveyard);
}

/// CR 608.2m / 800.4a: a spell that began to resolve finishes for the creatures that remain,
/// whether its caster or a target's controller leaves, and during either placement.
#[test]
fn a_player_leaving_during_either_placement_does_not_stop_the_spell() {
    for leaver in [0, 1] {
        for during_doubling in [false, true] {
            let (mut e, board) = game(tricerules_cards::registry::global(), &BOARD);
            cast(&mut e, UPGRADE, |spell| {
                spell.targets = shares(&[(board[0], 1), (board[1], 2)]);
            });
            let mut asked = resolve(&mut e);
            if during_doubling {
                asked = choose(&mut e, &asked, "Hardened Scales");
            }
            e.apply_command(leaver, &concede()).unwrap();
            let case = format!("leaver {leaver}, doubling {during_doubling}");
            if leaver == 0 {
                if !during_doubling {
                    asked = choose(&mut e, &asked, "Hardened Scales");
                }
                choose(&mut e, &asked, "Doubling Season");
                assert_eq!(plus(&e, &board), (13, 4), "{case}");
            } else {
                assert_eq!(plus(&e, &board).1, 4, "{case}");
            }
            assert!(e.state.pending_resolution.is_none(), "{case}");
            assert!(e.state.stack.is_empty(), "{case}");
        }
    }
}

/// CR 707.10c: a copy keeps each target's share, whether or not that target changes.
#[test]
fn a_copied_spell_keeps_each_share() {
    let (mut e, board) = game(
        tricerules_cards::registry::global(),
        &[
            (1, "grizzly_bears"),
            (2, "grizzly_bears"),
            (0, "hill_giant"),
        ],
    );
    let upgrade = cast(&mut e, UPGRADE, |spell| {
        spell.targets = shares(&[(board[0], 1), (board[1], 2)]);
    });
    cast(&mut e, "twincast", |spell| {
        spell.targets = vec![TargetRef {
            object_id: upgrade,
            kind: rv1::TargetRefKind::Stack as i32,
            ..Default::default()
        }];
    });
    let asked = resolve(&mut e);
    let asked = answer(&mut e, &asked, vec![]);
    answer(&mut e, &asked, vec![board[2]]);
    let copy = e.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(
        copy.targets
            .iter()
            .map(|target| (target.object_id, target.counter_amount))
            .collect::<Vec<_>>(),
        [(board[0], 1), (board[2], 2)]
    );
    resolve(&mut e);
    // The copy: 1 doubled and 2 doubled. The original then: (2 + 1) doubled and 2 doubled.
    assert_eq!(plus(&e, &board), (6, 4));
    assert_eq!(e.state.objects[&board[2]].counter_count(PLUS), 4);
}

#[test]
fn a_mode_publishes_and_resolves_its_own_division() {
    let registry = Box::leak(Box::new(
        tricerules_cards::CardRegistry::from_chunks_and_tokens(
            &[
                CHARM,
                include_str!("../../../tricerules-cards/data/forest.ron"),
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
                include_str!("../../../tricerules-cards/data/hardened_scales.ron"),
                include_str!("../../../tricerules-cards/data/doubling_season.ron"),
            ],
            &[],
        )
        .unwrap(),
    ));
    let (mut e, board) = game(registry, &BOARD);
    let card = "modal_distribution_fixture";
    let modes = |flying: u32, divided: Vec<TargetRef>| {
        vec![
            rv1::SelectedSpellMode {
                mode_index: 0,
                targets: shares(&[(flying, 0)]),
            },
            rv1::SelectedSpellMode {
                mode_index: 1,
                targets: divided,
            },
        ]
    };
    inject_card_into_hand(&mut e, 0, card);
    let slot = hand_index_for_card(&e, 0, card);
    let before = ron::to_string(&e.state).unwrap();
    for (flying, divided) in [
        (0, shares(&[(board[0], 1)])),
        (0, shares(&[(board[0], 2), (board[1], 0)])),
        // A share on the mode that divides nothing.
        (1, shares(&[(board[0], 1), (board[1], 1)])),
    ] {
        let mut command = cast_spell(slot, vec![]);
        let Some(Cmd::CastSpell(spell)) = &mut command.cmd else {
            unreachable!()
        };
        spell.selected_modes = modes(board[1], divided);
        spell.selected_modes[0].targets[0].counter_amount = flying;
        assert!(e.apply_command(0, &command).is_err());
        assert_eq!(ron::to_string(&e.state).unwrap(), before);
    }
    cast(&mut e, card, |spell| {
        spell.selected_modes = modes(board[1], shares(&[(board[0], 1), (board[1], 1)]));
    });
    let asked = resolve(&mut e);
    let done = choose(&mut e, &asked, "Doubling Season");
    assert!(find_resolution_choice(&done).is_none());
    // Player 1's bear gets 1 * 2 + 1; player 2's gets its own share, flies, and the tail runs once.
    assert_eq!(plus(&e, &board), (3, 1));
    assert!(e.effective_has_keyword(board[1], Keyword::Flying));
    assert!(!e.effective_has_keyword(board[0], Keyword::Flying));
    assert_eq!(e.state.players[0].life, 27);
}

#[test]
fn the_cast_offer_publishes_the_division_and_harmonize_exiles_the_card() {
    let (mut e, board) = game(
        tricerules_cards::registry::global(),
        &[(0, "grizzly_bears"), (1, "grizzly_bears")],
    );
    let charge = inject_graveyard_card(&mut e, 0, "synchronized_charge");
    let forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    grant_pool(&mut e, 0);
    let batch = e
        .apply_scenario_command(0, &activate_ability(forest, 0, vec![]))
        .unwrap();
    let offer = &batch.legal_by_player[&0].valid_targets_by_zone_object[&(u64::from(charge) << 8)];
    let allocation = offer
        .counter_allocation
        .as_ref()
        .expect("a counter division");
    assert_eq!((allocation.fixed_total, allocation.group_index), (2, 0));
    assert_eq!(offer.groups[0].valid_permanent_ids, [board[0]]);
    assert_eq!(offer.groups[0].valid_permanent_targets.len(), 1);

    let mut command = cast_spell(0, shares(&[(board[0], 2)]));
    let Some(Cmd::CastSpell(spell)) = &mut command.cmd else {
        unreachable!()
    };
    spell.source = Some(graveyard_cast_source(charge, 0));
    spell.cast_method = rv1::CastMethod::Harmonize as i32;
    e.apply_scenario_command(0, &command).unwrap();
    resolve(&mut e);
    assert_eq!(plus(&e, &board), (2, 0));
    assert!(e.effective_has_keyword(board[0], Keyword::Trample));
    assert_eq!(e.state.objects[&charge].zone, Zone::Exile);
}
