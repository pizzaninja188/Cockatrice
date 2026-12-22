//! Actual-card scenarios for the queue-v181 three-family batch.
//!
//! * `q181-01-etb-target-player-mill`: Merrow Witsniper, Desperate Bloodseeker,
//!   Drownyard Amalgam.
//! * `q181-02-up-to-n-cant-block`: Panic Attack, Unearthly Blizzard, Markov Warlord.
//! * `q181-03-heroic-simple-effects`: Centaur Battlemaster, Setessan Battle Priest,
//!   Triton Fortune Hunter, Chorus of the Tides, Labyrinth Champion.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 603.6a (entry triggers), 603.2/115.9b (heroic cast-target triggers), 603.2c (one trigger
//! per spell), 115.1 (targets announced), 119.3 (life gain), 121.1 (draw), 701.17 (mill),
//! 701.22 (scry), 608.2b (stale targets), 509.1b (blocking restrictions), 611.2a/514.2
//! (until-end-of-turn expiry), 602.1/602.2 (activated abilities) and 601.2f-h (exact costs).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    BlockPair, ChoiceKind, ChooseTriggerTarget, RuledCommand, TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("island", &[])]);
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    }
    m
}

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn stack_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        ..Default::default()
    }]
}

fn cast_to_stack(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_to_parked_etb(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> u32 {
    let card = cast_to_stack(e, 0, card_id, payment, vec![]);
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "{card_id}: enters the battlefield"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card_id}: entry trigger parked"
    );
    card
}

fn cast_hero(e: &mut GameEngine, id: &str, payment: ManaGift) -> u32 {
    let card = cast_to_stack(e, 0, id, payment, vec![]);
    resolve_entire_stack_two_player(e);
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact cast cost");
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
    card
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect::<Vec<_>>();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn card_keywords(e: &GameEngine, card: u32) -> Vec<Keyword> {
    e.characteristics(card)
        .expect("card characteristics")
        .keywords
}

fn card_types(e: &GameEngine, card: u32) -> Vec<String> {
    e.characteristics(card)
        .expect("card characteristics")
        .types
        .to_vec()
}

fn counter_count(e: &GameEngine, card: u32) -> u32 {
    e.state.objects[&card]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: &[u32]) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare attackers");
    pass_both_players(e);
}

fn legal_block_pair(e: &mut GameEngine, player: i32, attacker: u32, blocker: u32) -> bool {
    e.initial_response_batch().legal_by_player[&player]
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker)
}

fn resolve_to_choice(
    e: &mut GameEngine,
    mut batch: tricerules_proto::ruled::v1::RuledEventBatch,
) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..12 {
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
        batch = pass_both_players_with_batch(e);
    }
    panic!("resolution choice never parked");
}

fn resolve_stack_with_scry(e: &mut GameEngine, put_top_on_bottom: bool) -> usize {
    let mut prompts = 0;
    loop {
        if e.state.stack.is_empty() {
            break;
        }
        let batch = pass_both_players_with_batch(e);
        if let Some(choice) = find_resolution_choice(&batch) {
            assert_eq!(
                choice.choice_kind(),
                ChoiceKind::LibraryTop,
                "the expected remaining choice is a scry prompt"
            );
            assert_eq!(choice.deciding_player_id, 0, "the controller scries");
            assert!(!choice.candidate_object_ids.is_empty());
            let selected = if put_top_on_bottom {
                vec![choice.candidate_object_ids[0]]
            } else {
                Vec::new()
            };
            e.apply_scenario_command(0, &submit_resolution_choice(selected))
                .expect("answer the scry choice");
            prompts += 1;
        }
    }
    prompts
}

// ============================================================================
// q181-01-etb-target-player-mill
// ============================================================================

struct MillCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    types: &'static [&'static str],
    mill: usize,
}

fn mill_cases() -> [MillCase; 3] {
    [
        MillCase {
            id: "merrow_witsniper",
            mana: mana(0, 1, 0, 0, 0, 0),
            power: 1,
            toughness: 1,
            keywords: &[],
            types: &["Creature", "Merfolk", "Rogue"],
            mill: 1,
        },
        MillCase {
            id: "desperate_bloodseeker",
            mana: mana(0, 0, 1, 0, 0, 1),
            power: 2,
            toughness: 2,
            keywords: &[Keyword::Lifelink],
            types: &["Creature", "Vampire"],
            mill: 2,
        },
        MillCase {
            id: "drownyard_amalgam",
            mana: mana(0, 1, 0, 0, 0, 4),
            power: 3,
            toughness: 6,
            keywords: &[],
            types: &["Creature", "Zombie", "Horror"],
            mill: 3,
        },
    ]
}

#[test]
fn q181_canary_etb_mill_simplest_merrow_witsniper_mills_one_card() {
    let mut e = engine(181_010_001);
    let top = seat_on_top(&mut e, 1, &["storm_crow", "grizzly_bears", "hill_giant"]);
    let hand0 = e.state.players[0].hand.len();
    let lib0 = e.state.players[0].library.len();
    let hand1 = e.state.players[1].hand.len();
    let lib1 = e.state.players[1].library.len();
    let grave0 = e.state.players[0].graveyard.len();
    let grave1 = e.state.players[1].graveyard.len();
    let card = cast_to_parked_etb(&mut e, "merrow_witsniper", mana(0, 1, 0, 0, 0, 0));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{U}} cost");
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    assert_eq!(card_keywords(&e, card), Vec::<Keyword>::new());
    assert_eq!(card_types(&e, card), vec!["Creature", "Merfolk", "Rogue"]);
    e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("target player may be the opponent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&top[0]].zone,
        Zone::Graveyard,
        "the top card of the chosen player's library is milled"
    );
    assert_eq!(
        e.state.players[1].library.front().copied(),
        Some(top[1]),
        "the next card remains on top"
    );
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(e.state.players[1].library.len(), lib1 - 1);
    assert_eq!(e.state.players[1].graveyard.len(), grave1 + 1);
    assert!(e.state.players[1].graveyard.contains(&top[0]));
    assert_eq!(
        e.state.players[0].library.len(),
        lib0,
        "own library untouched"
    );
    assert_eq!(e.state.players[0].graveyard.len(), grave0);
    assert_eq!(e.state.players[0].hand.len(), hand0);
    assert_eq!(e.state.players[1].hand.len(), hand1);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q181_canary_etb_mill_hardest_drownyard_amalgam_mills_three_and_becomes_unblockable() {
    let mut e = engine(181_010_002);
    let top = seat_on_top(
        &mut e,
        1,
        &[
            "storm_crow",
            "grizzly_bears",
            "hill_giant",
            "forest",
            "island",
        ],
    );
    let hand0 = e.state.players[0].hand.len();
    let lib0 = e.state.players[0].library.len();
    let grave0 = e.state.players[0].graveyard.len();
    let grave1 = e.state.players[1].graveyard.len();
    let lib1 = e.state.players[1].library.len();
    let hand1 = e.state.players[1].hand.len();
    let card = cast_to_parked_etb(&mut e, "drownyard_amalgam", mana(0, 1, 0, 0, 0, 4));
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{4}}{{U}} cost"
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(6)),
        "printed 3/6 body"
    );
    assert_eq!(card_keywords(&e, card), Vec::<Keyword>::new());
    assert_eq!(card_types(&e, card), vec!["Creature", "Zombie", "Horror"]);
    e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    for object in &top[..3] {
        assert_eq!(
            e.state.objects[object].zone,
            Zone::Graveyard,
            "the top three cards are milled"
        );
    }
    assert_eq!(
        e.state.players[1].library.front().copied(),
        Some(top[3]),
        "the fourth card becomes top"
    );
    assert_eq!(e.state.objects[&top[3]].zone, Zone::Library);
    assert_eq!(e.state.players[1].library.len(), lib1 - 3);
    assert_eq!(e.state.players[1].hand.len(), hand1);
    assert_eq!(e.state.players[1].graveyard.len(), grave1 + 3);
    assert_eq!(e.state.players[0].library.len(), lib0);
    assert_eq!(e.state.players[0].hand.len(), hand0);
    assert_eq!(e.state.players[0].graveyard.len(), grave0);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());

    // Printed activated ability: {2}{U}: This creature can't be blocked this turn.
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    apply_ability(&mut e, 0, card, 0, vec![]).expect("activate the unblockable ability");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed activation cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 0, card)
            .iter()
            .any(|label| label == "Can't be blocked"),
        "the activation publishes the restriction"
    );
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q181_etb_mill_cards_cast_at_exact_costs_and_mill_both_player_scopes() {
    for (index, case) in mill_cases().iter().enumerate() {
        for (target_index, target_is_own) in [(0_i32, true), (1_i32, false)] {
            let mut e = engine(181_011_000 + index as u64 * 10 + target_index as u64);
            let own_top = seat_on_top(
                &mut e,
                0,
                &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
            );
            let opp_top = seat_on_top(
                &mut e,
                1,
                &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
            );
            let hand0 = e.state.players[0].hand.len();
            let lib0 = e.state.players[0].library.len();
            let hand1 = e.state.players[1].hand.len();
            let lib1 = e.state.players[1].library.len();
            let card = cast_to_parked_etb(&mut e, case.id, case.mana);
            assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
            assert_eq!(
                (e.effective_power(card), e.effective_toughness(card)),
                (Some(case.power), Some(case.toughness)),
                "{}: printed body",
                case.id
            );
            assert_eq!(
                card_keywords(&e, card),
                case.keywords.to_vec(),
                "{}",
                case.id
            );
            assert_eq!(card_types(&e, card), case.types.to_vec(), "{}", case.id);
            assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
            assert!(
                e.apply_scenario_command(0, &choose_trigger_target(target_player(99)))
                    .is_err(),
                "{}: nonexistent target player rejected",
                case.id
            );
            assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
            e.apply_scenario_command(0, &choose_trigger_target(target_player(target_index)))
                .unwrap_or_else(|error| panic!("{}: choose target player: {error:?}", case.id));
            resolve_entire_stack_two_player(&mut e);
            let (
                milled_player,
                milled_top,
                untouched_top,
                milled_lib,
                milled_hand,
                untouched_lib,
                untouched_hand,
            ) = if target_is_own {
                (0usize, own_top, opp_top, lib0, hand0, lib1, hand1)
            } else {
                (1usize, opp_top, own_top, lib1, hand1, lib0, hand0)
            };
            for object in &milled_top[..case.mill] {
                assert_eq!(
                    e.state.objects[object].zone,
                    Zone::Graveyard,
                    "{}: chosen player's top {} cards milled",
                    case.id,
                    case.mill
                );
                assert!(
                    e.state.players[milled_player].graveyard.contains(object),
                    "{}",
                    case.id
                );
            }
            assert_eq!(
                e.state.players[milled_player].library.front().copied(),
                Some(milled_top[case.mill]),
                "{}: next card remains on top",
                case.id
            );
            assert_eq!(
                e.state.players[milled_player].library.len(),
                milled_lib - case.mill,
                "{}: exact milled count",
                case.id
            );
            assert_eq!(
                e.state.players[1 - milled_player].library.len(),
                untouched_lib,
                "{}: other player's library untouched",
                case.id
            );
            assert_eq!(
                e.state.players[milled_player].hand.len(),
                milled_hand,
                "{}: no hand change",
                case.id
            );
            assert_eq!(
                e.state.players[1 - milled_player].hand.len(),
                untouched_hand,
                "{}: other hand unchanged",
                case.id
            );
            assert_eq!(
                e.state.objects[&untouched_top[0]].zone,
                Zone::Library,
                "{}: other player's top card untouched",
                case.id
            );
            assert_eq!(e.state.players[0].life, 20, "{}", case.id);
            assert_eq!(e.state.players[1].life, 20, "{}", case.id);
            assert_eq!(
                e.state.objects[&card].zone,
                Zone::Battlefield,
                "{}",
                case.id
            );
            assert!(e.state.stack.is_empty(), "{}", case.id);
            assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
            assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        }
    }
}

#[test]
fn q181_etb_mill_cards_mill_short_libraries_without_losing() {
    // Merrow Witsniper: an empty opponent library mills no cards and does not change life.
    {
        let mut e = engine(181_012_001);
        e.state.players[1].library.clear();
        let card = cast_to_parked_etb(&mut e, "merrow_witsniper", mana(0, 1, 0, 0, 0, 0));
        e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
            .expect("target the opponent");
        resolve_entire_stack_two_player(&mut e);
        assert!(e.state.players[1].library.is_empty());
        assert_eq!(e.state.players[1].life, 20);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
    // Drownyard Amalgam: a two-card library is milled in full with no loss.
    {
        let mut e = engine(181_012_002);
        e.state.players[1].library.clear();
        let top = seat_on_top(&mut e, 1, &["storm_crow", "grizzly_bears"]);
        let card = cast_to_parked_etb(&mut e, "drownyard_amalgam", mana(0, 1, 0, 0, 0, 4));
        e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
            .expect("target the opponent");
        resolve_entire_stack_two_player(&mut e);
        for object in &top {
            assert_eq!(e.state.objects[object].zone, Zone::Graveyard);
        }
        assert!(e.state.players[1].library.is_empty());
        assert_eq!(e.state.players[1].life, 20);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q181_etb_mill_cards_reject_underfunded_casts_atomically() {
    for (index, case) in mill_cases().iter().enumerate() {
        let mut e = engine(181_013_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.mana));
        let before = pool(&e);
        let hand_before = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let lib1 = e.state.players[1].library.len();
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e), before, "{}: no mana spent", case.id);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(e.state.players[0].library.len(), lib0, "{}", case.id);
        assert_eq!(e.state.players[1].library.len(), lib1, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
    }
}

#[test]
fn q181_drownyard_amalgam_activated_ability_restricts_only_itself_and_expires() {
    // Activation cost is exact and the restriction is on the source only.
    {
        let mut e = engine(181_014_001);
        let source = inject_creature_on_battlefield(&mut e, 0, "drownyard_amalgam");
        let ordinary = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
        apply_ability(&mut e, 0, source, 0, vec![]).expect("activate the ability");
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{2}}{{U}} activation");
        resolve_entire_stack_two_player(&mut e);
        assert!(zone_view_rules_annotation_labels(&mut e, 0, source)
            .iter()
            .any(|label| label == "Can't be blocked"));
        assert!(!zone_view_rules_annotation_labels(&mut e, 0, ordinary)
            .iter()
            .any(|label| label == "Can't be blocked"));
        attack_and_reach_blockers(&mut e, &[source, ordinary]);
        assert!(
            !legal_block_pair(&mut e, 1, source, blocker),
            "the restricted source is not offered as blockable"
        );
        assert!(
            legal_block_pair(&mut e, 1, ordinary, blocker),
            "an ordinary attacker remains blockable"
        );
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: source,
                    blocker_id: blocker,
                }])
            )
            .is_err(),
            "the engine rejects a block against the restricted source"
        );
        assert!(
            e.state
                .combat
                .as_ref()
                .expect("combat")
                .attacking
                .contains(&source),
            "the rejected declaration leaves combat intact"
        );
    }
    // The source-only restriction expires at cleanup.
    {
        let mut e = engine(181_014_003);
        let source = inject_creature_on_battlefield(&mut e, 0, "drownyard_amalgam");
        give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
        apply_ability(&mut e, 0, source, 0, vec![]).expect("activate the ability");
        resolve_entire_stack_two_player(&mut e);
        assert!(zone_view_rules_annotation_labels(&mut e, 0, source)
            .iter()
            .any(|label| label == "Can't be blocked"));
        end_active_turn(&mut e, 0);
        assert!(
            !zone_view_rules_annotation_labels(&mut e, 0, source)
                .iter()
                .any(|label| label == "Can't be blocked"),
            "the until-end-of-turn restriction expires at cleanup"
        );
    }
    // Underfunded activation is rejected atomically.
    {
        let mut e = engine(181_014_002);
        let source = inject_creature_on_battlefield(&mut e, 0, "drownyard_amalgam");
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
        let before = pool(&e);
        assert!(
            apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
            "missing blue mana rejects the activation"
        );
        assert_eq!(pool(&e), before, "no mana spent on rejected activation");
        assert!(e.state.stack.is_empty());
        assert!(!zone_view_rules_annotation_labels(&mut e, 0, source)
            .iter()
            .any(|label| label == "Can't be blocked"));
    }
}

// ============================================================================
// q181-02-up-to-n-cant-block
// ============================================================================

struct CantBlockCase {
    id: &'static str,
    mana: ManaGift,
    max_targets: usize,
    is_spell: bool,
    power: Option<u32>,
    toughness: Option<u32>,
    keywords: &'static [Keyword],
    types: &'static [&'static str],
}

fn cant_block_cases() -> [CantBlockCase; 3] {
    [
        CantBlockCase {
            id: "panic_attack",
            mana: mana(0, 0, 0, 1, 0, 2),
            max_targets: 3,
            is_spell: true,
            power: None,
            toughness: None,
            keywords: &[],
            types: &["Sorcery"],
        },
        CantBlockCase {
            id: "unearthly_blizzard",
            mana: mana(0, 0, 0, 1, 0, 2),
            max_targets: 3,
            is_spell: true,
            power: None,
            toughness: None,
            keywords: &[],
            types: &["Sorcery", "Arcane"],
        },
        CantBlockCase {
            id: "markov_warlord",
            mana: mana(0, 0, 0, 1, 0, 5),
            max_targets: 2,
            is_spell: false,
            power: Some(4),
            toughness: Some(4),
            keywords: &[Keyword::Haste],
            types: &["Creature", "Vampire", "Warrior"],
        },
    ]
}

fn cast_cant_block(e: &mut GameEngine, case: &CantBlockCase, targets: Vec<TargetRef>) -> u32 {
    if case.is_spell {
        let spell = cast_to_stack(e, 0, case.id, case.mana, targets);
        resolve_entire_stack_two_player(e);
        spell
    } else {
        let card = cast_to_parked_etb(e, case.id, case.mana);
        e.apply_scenario_command(0, &choose_trigger_target(targets))
            .unwrap_or_else(|error| panic!("{}: choose entry trigger targets: {error:?}", case.id));
        resolve_entire_stack_two_player(e);
        card
    }
}

#[test]
fn q181_canary_cant_block_simplest_panic_attack_restricts_up_to_three_creatures() {
    let mut e = engine(181_020_001);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blockers: Vec<u32> = (0..4)
        .map(|_| inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"))
        .collect();
    let hand0 = e.state.players[0].hand.len();
    let lib0 = e.state.players[0].library.len();
    let hand1 = e.state.players[1].hand.len();
    let lib1 = e.state.players[1].library.len();
    let spell = cast_to_stack(
        &mut e,
        0,
        "panic_attack",
        mana(0, 0, 0, 1, 0, 2),
        [
            target_object(blockers[0]),
            target_object(blockers[1]),
            target_object(blockers[2]),
        ]
        .concat(),
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    attack_and_reach_blockers(&mut e, &[attacker]);
    for &blocker in &blockers[..3] {
        assert!(
            !legal_block_pair(&mut e, 1, attacker, blocker),
            "chosen creature is not offered as a blocker"
        );
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: blocker,
                }])
            )
            .is_err(),
            "engine rejects the restricted blocker"
        );
    }
    assert!(
        legal_block_pair(&mut e, 1, attacker, blockers[3]),
        "the unchosen creature remains a legal blocker"
    );
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert_eq!(e.state.players[0].hand.len(), hand0);
    assert_eq!(e.state.players[0].library.len(), lib0);
    assert_eq!(e.state.players[1].hand.len(), hand1);
    assert_eq!(e.state.players[1].library.len(), lib1);
    for &blocker in &blockers {
        assert_eq!(e.state.objects[&blocker].zone, Zone::Battlefield);
    }
}

#[test]
fn q181_canary_cant_block_hardest_markov_warlord_restricts_up_to_two_on_entry() {
    let mut e = engine(181_020_002);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blockers: Vec<u32> = (0..3)
        .map(|_| inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"))
        .collect();
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let card = cast_to_parked_etb(&mut e, "markov_warlord", mana(0, 0, 0, 1, 0, 5));
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{5}}{{R}} cost"
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );
    assert_eq!(card_keywords(&e, card), vec![Keyword::Haste]);
    assert_eq!(card_types(&e, card), vec!["Creature", "Vampire", "Warrior"]);
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(
            0,
            &choose_trigger_target(
                [
                    target_object(blockers[0]),
                    target_object(blockers[1]),
                    target_object(blockers[2]),
                ]
                .concat()
            )
        )
        .is_err(),
        "three targets exceed the printed up-to-two limit"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(artifact)))
            .is_err(),
        "a noncreature permanent is not a legal target"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(
        0,
        &choose_trigger_target([target_object(blockers[0]), target_object(blockers[1])].concat()),
    )
    .expect("choose two creatures");
    resolve_entire_stack_two_player(&mut e);
    // Haste lets Markov Warlord attack immediately; its restriction applies to blocking any attacker.
    attack_and_reach_blockers(&mut e, &[card, attacker]);
    for &chosen in &blockers[..2] {
        assert!(
            !legal_block_pair(&mut e, 1, card, chosen),
            "chosen creature cannot block Markov Warlord"
        );
        assert!(
            !legal_block_pair(&mut e, 1, attacker, chosen),
            "chosen creature cannot block any creature that turn"
        );
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: chosen,
                }])
            )
            .is_err(),
            "engine rejects the restricted blocker"
        );
    }
    assert!(
        legal_block_pair(&mut e, 1, card, blockers[2]),
        "unchosen creature can block Markov Warlord"
    );
    assert!(
        legal_block_pair(&mut e, 1, attacker, blockers[2]),
        "unchosen creature can block another attacker"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q181_up_to_n_cant_block_cards_cast_at_exact_costs_and_restrict_chosen_creatures() {
    for (index, case) in cant_block_cases().iter().enumerate() {
        let mut e = engine(181_021_000 + index as u64);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let blockers: Vec<u32> = (0..4)
            .map(|_| inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"))
            .collect();
        let source = cast_cant_block(
            &mut e,
            case,
            blockers[..case.max_targets]
                .iter()
                .flat_map(|blocker| target_object(*blocker))
                .collect(),
        );
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        if case.is_spell {
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Graveyard,
                "{}",
                case.id
            );
        } else {
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Battlefield,
                "{}",
                case.id
            );
            assert_eq!(
                (e.effective_power(source), e.effective_toughness(source)),
                (case.power, case.toughness),
                "{}: printed body",
                case.id
            );
        }
        if !case.is_spell {
            assert_eq!(card_keywords(&e, source), case.keywords.to_vec());
            assert_eq!(card_types(&e, source), case.types.to_vec());
        } else {
            assert_eq!(card_types(&e, source), case.types.to_vec());
        }
        let attacker_used = if case.is_spell { attacker } else { source };
        attack_and_reach_blockers(&mut e, &[attacker_used]);
        for &chosen in &blockers[..case.max_targets] {
            assert!(
                !legal_block_pair(&mut e, 1, attacker_used, chosen),
                "{}: chosen creature restricted",
                case.id
            );
            assert!(
                e.apply_scenario_command(
                    1,
                    &declare_blockers(vec![BlockPair {
                        attacker_id: attacker_used,
                        blocker_id: chosen,
                    }])
                )
                .is_err(),
                "{}: engine rejects the restricted blocker",
                case.id
            );
        }
        for &unchosen in &blockers[case.max_targets..] {
            assert!(
                legal_block_pair(&mut e, 1, attacker_used, unchosen),
                "{}: unchosen creature remains legal",
                case.id
            );
        }
    }
}

#[test]
fn q181_up_to_n_cant_block_cards_allow_zero_one_and_legal_target_counts() {
    for (index, case) in cant_block_cases().iter().enumerate() {
        // Zero targets is legal and restricts no creature.
        let mut e = engine(181_022_000 + index as u64 * 10);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let blockers: Vec<u32> = (0..2)
            .map(|_| inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"))
            .collect();
        cast_cant_block(&mut e, case, vec![]);
        attack_and_reach_blockers(&mut e, &[attacker]);
        for &blocker in &blockers {
            assert!(
                legal_block_pair(&mut e, 1, attacker, blocker),
                "{}: zero targets installs no restriction",
                case.id
            );
        }
        // One target is legal and restricts only that creature.
        let mut e = engine(181_022_001 + index as u64 * 10);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_cant_block(&mut e, case, target_object(chosen));
        attack_and_reach_blockers(&mut e, &[attacker]);
        assert!(
            !legal_block_pair(&mut e, 1, attacker, chosen),
            "{}",
            case.id
        );
        assert!(legal_block_pair(&mut e, 1, attacker, other), "{}", case.id);
        // Too many targets is rejected when the spell is cast.
        if case.is_spell {
            let mut e = engine(181_022_002 + index as u64 * 10);
            let blockers: Vec<u32> = (0..case.max_targets + 1)
                .map(|_| inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"))
                .collect();
            let card = inject_card_into_hand(&mut e, 0, case.id);
            give_mana(&mut e, 0, case.mana);
            let before = pool(&e);
            let slot = hand_index_for_card(&e, 0, case.id);
            let targets: Vec<TargetRef> = blockers
                .iter()
                .flat_map(|blocker| target_object(*blocker))
                .collect();
            assert!(
                e.apply_scenario_command(0, &cast_spell(slot, targets))
                    .is_err(),
                "{}: more than the printed maximum targets is rejected",
                case.id
            );
            assert_eq!(
                pool(&e),
                before,
                "{}: rejected cast spends no mana",
                case.id
            );
            assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
            assert!(e.state.stack.is_empty(), "{}", case.id);
        } else {
            let mut e = engine(181_022_002 + index as u64 * 10);
            let blockers: Vec<u32> = (0..case.max_targets + 1)
                .map(|_| inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"))
                .collect();
            let card = inject_card_into_hand(&mut e, 0, case.id);
            give_mana(&mut e, 0, case.mana);
            let slot = hand_index_for_card(&e, 0, case.id);
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .expect("cast Markov Warlord");
            pass_both_players(&mut e);
            assert_eq!(
                pool(&e),
                (0, 0, 0, 0, 0, 0),
                "{}: exact cast spent all given mana",
                case.id
            );
            assert_eq!(
                e.state.objects[&card].zone,
                Zone::Battlefield,
                "{}",
                case.id
            );
            assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
            let targets: Vec<TargetRef> = blockers
                .iter()
                .flat_map(|blocker| target_object(*blocker))
                .collect();
            assert!(
                e.apply_scenario_command(0, &choose_trigger_target(targets))
                    .is_err(),
                "{}: over-max trigger targets rejected",
                case.id
            );
            assert_eq!(
                pool(&e),
                (0, 0, 0, 0, 0, 0),
                "{}: rejection spends no further mana",
                case.id
            );
            assert_eq!(
                e.state.objects[&card].zone,
                Zone::Battlefield,
                "{}",
                case.id
            );
            assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
            assert_eq!(e.state.players[1].life, 20, "{}", case.id);
            e.apply_scenario_command(0, &choose_trigger_target(vec![]))
                .expect("zero targets remain legal after over-max rejection");
            resolve_entire_stack_two_player(&mut e);
            assert!(e.state.stack.is_empty(), "{}", case.id);
            assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        }
    }
}

#[test]
fn q181_up_to_n_cant_block_cards_restriction_blocks_any_attacker_and_expires() {
    for (index, case) in cant_block_cases().iter().enumerate() {
        let mut e = engine(181_023_000 + index as u64);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_cant_block(&mut e, case, target_object(chosen));
        assert!(
            zone_view_rules_annotation_labels(&mut e, 1, chosen)
                .contains(&"Can't block".to_string()),
            "{}: restriction is published",
            case.id
        );
        attack_and_reach_blockers(&mut e, &[attacker]);
        assert!(
            !legal_block_pair(&mut e, 1, attacker, chosen),
            "{}: the chosen creature cannot block another attacker",
            case.id
        );
        assert!(
            legal_block_pair(&mut e, 1, attacker, other),
            "{}: an unrestricted creature can block",
            case.id
        );

        let mut e = engine(181_023_100 + index as u64);
        let chosen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_cant_block(&mut e, case, target_object(chosen));
        assert!(
            zone_view_rules_annotation_labels(&mut e, 1, chosen)
                .contains(&"Can't block".to_string()),
            "{}: restriction is published before cleanup",
            case.id
        );
        end_active_turn(&mut e, 0);
        assert!(
            !zone_view_rules_annotation_labels(&mut e, 1, chosen)
                .contains(&"Can't block".to_string()),
            "{}: restriction expires at cleanup",
            case.id
        );
    }
}

#[test]
fn q181_up_to_n_cant_block_cards_keep_surviving_target_when_one_leaves() {
    for (index, case) in cant_block_cases().iter().enumerate() {
        let mut e = engine(181_024_000 + index as u64);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let kept = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let departed = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let unmodified = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        if case.is_spell {
            cast_to_stack(
                &mut e,
                0,
                case.id,
                case.mana,
                [target_object(kept), target_object(departed)].concat(),
            );
            move_permanent_to_graveyard(&mut e, 1, departed);
            resolve_entire_stack_two_player(&mut e);
        } else {
            cast_to_parked_etb(&mut e, case.id, case.mana);
            e.apply_scenario_command(
                0,
                &choose_trigger_target([target_object(kept), target_object(departed)].concat()),
            )
            .expect("choose two targets");
            move_permanent_to_graveyard(&mut e, 1, departed);
            resolve_entire_stack_two_player(&mut e);
        }
        assert_eq!(e.state.objects[&departed].zone, Zone::Graveyard);
        attack_and_reach_blockers(&mut e, &[attacker]);
        assert!(
            !legal_block_pair(&mut e, 1, attacker, kept),
            "{}: surviving target remains restricted",
            case.id
        );
        assert!(
            legal_block_pair(&mut e, 1, attacker, unmodified),
            "{}: unmodified creature remains legal",
            case.id
        );
    }
}

#[test]
fn q181_up_to_n_cant_block_cards_reject_underfunded_casts_and_noncreature_targets() {
    for (index, case) in cant_block_cases().iter().enumerate() {
        let mut e = engine(181_025_000 + index as u64 * 10);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.mana));
        let before = pool(&e);
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e), before, "{}: no mana spent", case.id);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);

        let mut e = engine(181_025_001 + index as u64 * 10);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
        if case.is_spell {
            let card = inject_card_into_hand(&mut e, 0, case.id);
            give_mana(&mut e, 0, case.mana);
            let before = pool(&e);
            let slot = hand_index_for_card(&e, 0, case.id);
            assert!(
                e.apply_scenario_command(0, &cast_spell(slot, target_object(artifact)))
                    .is_err(),
                "{}: noncreature permanent is not a legal target",
                case.id
            );
            assert_eq!(
                pool(&e),
                before,
                "{}: no mana spent on rejected target",
                case.id
            );
            assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        } else {
            cast_to_parked_etb(&mut e, case.id, case.mana);
            assert!(
                e.apply_scenario_command(0, &choose_trigger_target(target_object(artifact)))
                    .is_err(),
                "{}: noncreature permanent is not a legal trigger target",
                case.id
            );
            assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
            e.apply_scenario_command(0, &choose_trigger_target(vec![]))
                .expect("complete the trigger with zero targets");
            resolve_entire_stack_two_player(&mut e);
        }
        assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
}

// ============================================================================
// q181-03-heroic-simple-effects
// ============================================================================

struct HeroicCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    types: &'static [&'static str],
}

fn heroic_cases() -> [HeroicCase; 5] {
    [
        HeroicCase {
            id: "centaur_battlemaster",
            mana: mana(0, 0, 0, 0, 2, 3),
            power: 3,
            toughness: 3,
            keywords: &[],
            types: &["Creature", "Centaur", "Warrior"],
        },
        HeroicCase {
            id: "setessan_battle_priest",
            mana: mana(1, 0, 0, 0, 0, 1),
            power: 1,
            toughness: 3,
            keywords: &[],
            types: &["Creature", "Human", "Cleric"],
        },
        HeroicCase {
            id: "triton_fortune_hunter",
            mana: mana(0, 1, 0, 0, 0, 2),
            power: 2,
            toughness: 2,
            keywords: &[],
            types: &["Creature", "Merfolk", "Soldier"],
        },
        HeroicCase {
            id: "chorus_of_the_tides",
            mana: mana(0, 1, 0, 0, 0, 3),
            power: 3,
            toughness: 2,
            keywords: &[Keyword::Flying],
            types: &["Creature", "Siren"],
        },
        HeroicCase {
            id: "labyrinth_champion",
            mana: mana(0, 0, 0, 1, 0, 3),
            power: 2,
            toughness: 2,
            keywords: &[],
            types: &["Creature", "Human", "Warrior"],
        },
    ]
}

fn choose_heroic_damage_target_if_needed(e: &mut GameEngine, id: &str) {
    if id == "labyrinth_champion" {
        assert_eq!(
            e.state.pending_triggers.len(),
            1,
            "Labyrinth Champion's damage trigger requires a target"
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
            .expect("choose an any-target for the damage trigger");
    }
}

#[test]
fn q181_canary_heroic_simplest_centaur_battlemaster_puts_three_counters_before_spell() {
    let mut e = engine(181_030_001);
    let card = cast_to_stack(
        &mut e,
        0,
        "centaur_battlemaster",
        mana(0, 0, 0, 0, 2, 3),
        vec![],
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{G}}{{G}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert_eq!(card_types(&e, card), vec!["Creature", "Centaur", "Warrior"]);
    let hand0 = e.state.players[0].hand.len();
    let lib0 = e.state.players[0].library.len();
    let hand1 = e.state.players[1].hand.len();
    let lib1 = e.state.players[1].library.len();
    let growth = cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        0,
        "heroic trigger is on the stack"
    );
    pass_both_players(&mut e);
    assert_eq!(counter_count(&e, card), 3, "three +1/+1 counters");
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(6), Some(6)),
        "heroic counters resolve before Giant Growth"
    );
    assert_eq!(
        e.state.objects[&growth].zone,
        Zone::Stack,
        "Giant Growth is still on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(counter_count(&e, card), 3);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(9), Some(9)),
        "printed 3/3 plus three counters plus +3/+3"
    );
    assert_eq!(e.state.objects[&growth].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand0);
    assert_eq!(e.state.players[0].library.len(), lib0);
    assert_eq!(e.state.players[1].hand.len(), hand1);
    assert_eq!(e.state.players[1].library.len(), lib1);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q181_canary_heroic_hardest_chorus_of_the_tides_flies_and_scries_before_spell() {
    let mut e = engine(181_030_002);
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
    );
    let card = cast_to_stack(
        &mut e,
        0,
        "chorus_of_the_tides",
        mana(0, 1, 0, 0, 0, 3),
        vec![],
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{U}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(2)),
        "printed 3/2 body"
    );
    assert_eq!(card_keywords(&e, card), vec![Keyword::Flying]);
    assert_eq!(card_types(&e, card), vec!["Creature", "Siren"]);
    let hand0 = e.state.players[0].hand.len();
    let lib0 = e.state.players[0].library.len();
    cast_to_stack(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 0),
        target_object(card),
    );
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("the heroic scry choice parks");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert!(choice.public_reveal.is_none(), "scry is a private look");
    let library_before = e.state.players[0].library.clone();
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0], top[1]]))
            .is_err(),
        "more than the printed scry count is rejected"
    );
    assert_eq!(e.state.players[0].library, library_before);
    assert!(e.state.pending_resolution.is_some());
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the looked-at card on the bottom");
    assert_eq!(
        e.state.players[0].library.back().copied(),
        Some(top[0]),
        "the scried card is on the bottom"
    );
    assert_eq!(
        e.state.players[0].library.front().copied(),
        Some(top[1]),
        "the next card is now on top"
    );
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(2)),
        "Giant Growth has not resolved yet"
    );
    assert!(e
        .state
        .stack
        .iter()
        .any(|item| item.card_id == "giant_growth"));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(6), Some(5)),
        "Giant Growth resolves after the heroic scry"
    );
    assert_eq!(e.state.players[0].library.len(), lib0);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[1]));
    assert_eq!(e.state.players[0].library.back().copied(), Some(top[0]));
    assert_eq!(e.state.players[0].hand.len(), hand0);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q181_heroic_cards_cast_at_exact_costs_and_resolve_before_targeting_spell() {
    for (index, case) in heroic_cases().iter().enumerate() {
        let mut e = engine(181_031_000 + index as u64);
        let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
        let card = cast_to_stack(&mut e, 0, case.id, case.mana, vec![]);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            card_keywords(&e, card),
            case.keywords.to_vec(),
            "{}",
            case.id
        );
        assert_eq!(card_types(&e, card), case.types.to_vec(), "{}", case.id);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        let hand1 = e.state.players[1].hand.len();
        let lib1 = e.state.players[1].library.len();
        cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        choose_heroic_damage_target_if_needed(&mut e, case.id);
        // Resolve only the heroic trigger so its effect is observed before Giant Growth.
        pass_both_players_with_batch(&mut e);
        if case.id == "chorus_of_the_tides" {
            let pending = e.state.pending_resolution.as_ref().expect("scry parks");
            assert_eq!(pending.deciding_player, e.state.players[0].id);
            e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
                .expect("keep the looked-at card on top");
        }
        match case.id {
            "centaur_battlemaster" => {
                assert_eq!(counter_count(&e, card), 3);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(6), Some(6))
                );
            }
            "setessan_battle_priest" => {
                assert_eq!(e.state.players[0].life, 22);
                assert_eq!(e.state.players[0].life + e.state.players[1].life, 42);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(1), Some(3))
                );
            }
            "triton_fortune_hunter" => {
                assert_eq!(e.state.players[0].hand.len(), hand0 + 1);
                assert_eq!(e.state.players[0].library.len(), lib0 - 1);
                assert!(e.state.players[0].hand.contains(&top[0]), "top card drawn");
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(2), Some(2))
                );
            }
            "chorus_of_the_tides" => {
                assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(3), Some(2))
                );
            }
            "labyrinth_champion" => {
                assert_eq!(e.state.players[1].life, 18);
                assert_eq!(e.state.players[0].life, 20);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(2), Some(2))
                );
            }
            other => panic!("unknown heroic case {other}"),
        }
        assert!(e
            .state
            .stack
            .iter()
            .any(|item| item.card_id == "giant_growth"));
        resolve_entire_stack_two_player(&mut e);
        match case.id {
            "centaur_battlemaster" => {
                assert_eq!(counter_count(&e, card), 3);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(9), Some(9))
                );
            }
            "setessan_battle_priest" => {
                assert_eq!(e.state.players[0].life, 22);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(4), Some(6))
                );
            }
            "triton_fortune_hunter" => {
                assert_eq!(e.state.players[0].hand.len(), hand0 + 1);
                assert_eq!(e.state.players[0].library.len(), lib0 - 1);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(5), Some(5))
                );
            }
            "chorus_of_the_tides" => {
                assert_eq!(e.state.players[0].library.len(), lib0);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(6), Some(5))
                );
            }
            "labyrinth_champion" => {
                assert_eq!(e.state.players[1].life, 18);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(5), Some(5))
                );
            }
            _ => unreachable!(),
        }
        assert_eq!(
            e.state.players[0].life,
            if case.id == "setessan_battle_priest" {
                22
            } else {
                20
            },
            "{}: printed life total",
            case.id
        );
        assert_eq!(
            e.state.players[1].life,
            if case.id == "labyrinth_champion" {
                18
            } else {
                20
            },
            "{}: printed opposing life total",
            case.id
        );
        assert_eq!(e.state.players[1].hand.len(), hand1);
        assert_eq!(e.state.players[1].library.len(), lib1);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q181_heroic_cards_ignore_non_targeting_and_opponent_spells() {
    for (index, case) in heroic_cases().iter().enumerate() {
        // A spell aimed elsewhere does not trigger the heroic ability.
        let mut e = engine(181_032_000 + index as u64 * 10);
        let card = cast_hero(&mut e, case.id, case.mana);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        cast_to_stack(
            &mut e,
            0,
            "lightning_bolt",
            mana(0, 0, 0, 1, 0, 0),
            target_player(1),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: no heroic effect for a spell aimed elsewhere",
            case.id
        );
        assert_eq!(counter_count(&e, card), 0, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 17, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand0, "{}", case.id);
        assert_eq!(e.state.players[0].library.len(), lib0, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);

        // An opponent's targeting spell does not trigger "Whenever you cast...".
        let mut e = engine(181_032_001 + index as u64 * 10);
        let card = cast_hero(&mut e, case.id, case.mana);
        let hand0 = e.state.players[0].hand.len();
        let lib0 = e.state.players[0].library.len();
        e.apply_scenario_command(0, &pass())
            .expect("pass priority to the opponent");
        cast_to_stack(
            &mut e,
            1,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power + 3), Some(case.toughness + 3)),
            "{}: opponent's Giant Growth resolves without a heroic trigger",
            case.id
        );
        assert_eq!(counter_count(&e, card), 0, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand0, "{}", case.id);
        assert_eq!(e.state.players[0].library.len(), lib0, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q181_heroic_trigger_fires_once_for_multiple_target_references() {
    for (index, case) in heroic_cases().iter().enumerate() {
        let mut e = engine(181_033_000 + index as u64);
        let top = seat_on_top(&mut e, 0, &["storm_crow"]);
        let card = cast_hero(&mut e, case.id, case.mana);
        let hand0 = e.state.players[0].hand.len();
        let hand1 = e.state.players[1].hand.len();
        let lib0 = e.state.players[0].library.len();
        let lib1 = e.state.players[1].library.len();
        // Seeds of Strength has three independent target-creature instances; all may name the hero.
        let seeds = inject_card_into_hand(&mut e, 0, "seeds_of_strength");
        give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 0));
        let slot = hand_index_for_card(&e, 0, "seeds_of_strength");
        let targets: Vec<TargetRef> = (0..3)
            .map(|group_index| TargetRef {
                object_id: card,
                group_index,
                ..Default::default()
            })
            .collect();
        e.apply_scenario_command(0, &cast_spell(slot, targets))
            .expect("cast Seeds of Strength naming the hero three times");
        choose_heroic_damage_target_if_needed(&mut e, case.id);
        let scry_prompts = resolve_stack_with_scry(&mut e, false);
        assert_eq!(
            scry_prompts,
            usize::from(case.id == "chorus_of_the_tides"),
            "{}: exactly one scry prompt at most",
            case.id
        );
        match case.id {
            "centaur_battlemaster" => {
                assert_eq!(counter_count(&e, card), 3, "one trigger, not three");
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(9), Some(9))
                );
            }
            "setessan_battle_priest" => {
                assert_eq!(e.state.players[0].life, 22, "one trigger, not six life");
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(4), Some(6))
                );
            }
            "triton_fortune_hunter" => {
                assert_eq!(e.state.players[0].hand.len(), hand0 + 1, "one draw");
                assert_eq!(e.state.players[0].library.len(), lib0 - 1);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(5), Some(5))
                );
            }
            "chorus_of_the_tides" => {
                assert_eq!(scry_prompts, 1, "one scry trigger, not three");
                assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(6), Some(5))
                );
            }
            "labyrinth_champion" => {
                assert_eq!(e.state.players[1].life, 18, "one damage trigger, not three");
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(5), Some(5))
                );
            }
            other => panic!("unknown heroic case {other}"),
        }
        assert_eq!(e.state.objects[&seeds].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        assert_eq!(e.state.players[1].hand.len(), hand1, "{}", case.id);
        assert_eq!(e.state.players[1].library.len(), lib1, "{}", case.id);
        assert_eq!(
            e.state.players[0].life,
            if case.id == "setessan_battle_priest" {
                22
            } else {
                20
            },
            "{}: only Setessan Battle Priest changes life",
            case.id
        );
        assert_eq!(
            e.state.players[1].life,
            if case.id == "labyrinth_champion" {
                18
            } else {
                20
            },
            "{}: only Labyrinth Champion's trigger damages the opponent",
            case.id
        );
    }
}

#[test]
fn q181_heroic_trigger_does_not_repeat_for_a_copied_targeting_spell() {
    for (index, case) in heroic_cases().iter().enumerate() {
        let mut e = engine(181_034_000 + index as u64);
        let card = cast_hero(&mut e, case.id, case.mana);
        let hand0 = e.state.players[0].hand.len();
        let hand1 = e.state.players[1].hand.len();
        let lib0 = e.state.players[0].library.len();
        let lib1 = e.state.players[1].library.len();
        let growth = cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        choose_heroic_damage_target_if_needed(&mut e, case.id);
        cast_to_stack(
            &mut e,
            0,
            "twincast",
            mana(0, 2, 0, 0, 0, 0),
            stack_target(growth),
        );
        let batch = pass_both_players_with_batch(&mut e);
        let choice = resolve_to_choice(&mut e, batch);
        assert_eq!(
            choice.deciding_player_id, 0,
            "the copier chooses new targets"
        );
        e.apply_scenario_command(0, &submit_resolution_choice(vec![card]))
            .expect("the copy keeps targeting the hero");
        let scry_prompts = resolve_stack_with_scry(&mut e, false);
        assert_eq!(
            scry_prompts,
            usize::from(case.id == "chorus_of_the_tides"),
            "{}: only the original cast triggers once",
            case.id
        );
        match case.id {
            "centaur_battlemaster" => {
                assert_eq!(counter_count(&e, card), 3, "copy adds no trigger");
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(12), Some(12))
                );
            }
            "setessan_battle_priest" => {
                assert_eq!(
                    e.state.players[0].life, 22,
                    "two Giant Growths, one heroic gain"
                );
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(7), Some(9))
                );
            }
            "triton_fortune_hunter" => {
                assert_eq!(e.state.players[0].hand.len(), hand0 + 1, "one heroic draw");
                assert_eq!(e.state.players[0].library.len(), lib0 - 1);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(8), Some(8))
                );
            }
            "chorus_of_the_tides" => {
                assert_eq!(scry_prompts, 1, "one heroic scry");
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(9), Some(8))
                );
            }
            "labyrinth_champion" => {
                assert_eq!(e.state.players[1].life, 18, "one heroic damage trigger");
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(8), Some(8))
                );
            }
            other => panic!("unknown heroic case {other}"),
        }
        assert_eq!(e.state.objects[&growth].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&growth].card_id, "giant_growth");
        assert_eq!(e.state.players[1].hand.len(), hand1);
        assert_eq!(e.state.players[1].library.len(), lib1);
        assert_eq!(
            e.state.players[0].life,
            if case.id == "setessan_battle_priest" {
                22
            } else {
                20
            }
        );
        assert_eq!(
            e.state.players[1].life,
            if case.id == "labyrinth_champion" {
                18
            } else {
                20
            }
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q181_heroic_cards_reject_underfunded_casts_atomically() {
    for (index, case) in heroic_cases().iter().enumerate() {
        let mut e = engine(181_035_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, underfunded(case.mana));
        let before = pool(&e);
        let hand_before = e.state.players[0].hand.len();
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: underfunded cast rejected",
            case.id
        );
        assert_eq!(pool(&e), before, "{}: no mana spent", case.id);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q181_labyrinth_champion_heroic_damage_targets_creatures_and_fizzles_on_stale_target() {
    // Any target includes a creature; 2 damage is marked and the source is not tapped.
    {
        let mut e = engine(181_036_001);
        let card = cast_hero(&mut e, "labyrinth_champion", mana(0, 0, 0, 1, 0, 3));
        let victim = inject_creature_with_stats(&mut e, 1, "windborn_muse", 2, 3);
        cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        assert_eq!(e.state.pending_triggers.len(), 1);
        e.apply_scenario_command(0, &choose_trigger_target(target_object(victim)))
            .expect("choose a creature for the any-target damage trigger");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&victim].damage, 2);
        assert_eq!(e.state.objects[&victim].zone, Zone::Battlefield);
        assert!(!e.state.objects[&card].tapped, "the source is not tapped");
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(5), Some(5)),
            "Giant Growth also resolved on the Champion"
        );
        assert!(e.state.stack.is_empty());
    }
    // If the chosen target leaves in response, the trigger finishes without damaging anything.
    {
        let mut e = engine(181_036_002);
        let card = cast_hero(&mut e, "labyrinth_champion", mana(0, 0, 0, 1, 0, 3));
        let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        e.apply_scenario_command(0, &choose_trigger_target(target_object(victim)))
            .expect("choose the victim");
        move_permanent_to_graveyard(&mut e, 1, victim);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&victim].damage, 0);
        assert_eq!(e.state.objects[&bystander].damage, 0);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(5), Some(5))
        );
        assert!(e.state.stack.is_empty());
        assert!(e.state.pending_triggers.is_empty());
        assert!(e.state.pending_resolution.is_none());
    }
}

#[test]
fn q181_heroic_trigger_resolves_before_giant_growth_when_giant_growth_is_countered() {
    // The heroic trigger is already above Giant Growth; countering Giant Growth does not stop it.
    for (index, case) in heroic_cases().iter().enumerate() {
        let mut e = engine(181_037_000 + index as u64);
        let card = cast_hero(&mut e, case.id, case.mana);
        let hand0 = e.state.players[0].hand.len();
        let hand1 = e.state.players[1].hand.len();
        let growth = cast_to_stack(
            &mut e,
            0,
            "giant_growth",
            mana(0, 0, 0, 0, 1, 0),
            target_object(card),
        );
        choose_heroic_damage_target_if_needed(&mut e, case.id);
        e.apply_scenario_command(0, &pass())
            .expect("pass to opponent");
        cast_to_stack(
            &mut e,
            1,
            "counterspell",
            mana(0, 2, 0, 0, 0, 0),
            stack_target(growth),
        );
        let scry_prompts = resolve_stack_with_scry(&mut e, false);
        assert_eq!(
            scry_prompts,
            usize::from(case.id == "chorus_of_the_tides"),
            "{}: one scry trigger at most",
            case.id
        );
        assert_eq!(e.state.objects[&growth].zone, Zone::Graveyard);
        assert_eq!(
            e.state.players[0].hand.len(),
            hand0 + usize::from(case.id == "triton_fortune_hunter"),
            "{}: only Triton Fortune Hunter draws",
            case.id
        );
        assert_eq!(e.state.players[1].hand.len(), hand1, "{}", case.id);
        match case.id {
            "centaur_battlemaster" => {
                assert_eq!(counter_count(&e, card), 3);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(6), Some(6))
                );
            }
            "setessan_battle_priest" => {
                assert_eq!(e.state.players[0].life, 22);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(1), Some(3))
                );
            }
            "triton_fortune_hunter" => {
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(2), Some(2))
                );
            }
            "chorus_of_the_tides" => {
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(3), Some(2))
                );
            }
            "labyrinth_champion" => {
                assert_eq!(e.state.players[1].life, 18);
                assert_eq!(
                    (e.effective_power(card), e.effective_toughness(card)),
                    (Some(2), Some(2))
                );
            }
            other => panic!("unknown heroic case {other}"),
        }
        assert_eq!(
            e.state.players[0].life,
            if case.id == "setessan_battle_priest" {
                22
            } else {
                20
            },
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[1].life,
            if case.id == "labyrinth_champion" {
                18
            } else {
                20
            },
            "{}",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}
