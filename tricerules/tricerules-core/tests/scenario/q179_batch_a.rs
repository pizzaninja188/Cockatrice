//! Actual-card scenarios for the queue-v179 three-family batch.
//!
//! * `q179-01-dies-mill`: Koma's Faithful, Returned Reveler, Forsaken Drifters,
//!   Burrowing Razormaw, Mindeye Drake, Rotcrown Ghoul.
//! * `q179-02-etb-token-creatures`: Elturgard Ranger, Ferocious Pup, Valorous Steed,
//!   Gallant Cavalry.
//! * `q179-03-named-self-search`: Squadron Hawk, Nesting Wurm, Skyshroud Sentinel,
//!   Howling Wolf.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 111.10 (token creation), 603.6a (entry triggers), 603.6c/603.10a (dies triggers look back
//! in time), 608.2b (stale targets), 701.17a-b (mill, including short libraries), 701.20
//! (reveal), 701.23 (search and failing to find), 701.24 (shuffle) and 702.15a-b (lifelink).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ruled_event::Ev, ChoiceKind, ChooseTriggerTarget, ResolutionChoiceDecision,
    RuledCommand, RuledEventBatch,
};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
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

fn underfunded(mana: ManaGift) -> ManaGift {
    let mut m = mana;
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

fn set_library(e: &mut GameEngine, player: usize, cards: &[&str]) -> Vec<u32> {
    e.state.players[player].library.clear();
    cards
        .iter()
        .map(|id| inject_library_card(e, player, id))
        .collect()
}

fn choose_trigger_target(targets: Vec<tricerules_proto::ruled::v1::TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn cast_from_hand(e: &mut GameEngine, player: i32, card_id: &str, mana: ManaGift) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card_id);
    semantic::accepted(e, player, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(e);
    card
}

fn cast_bolt(e: &mut GameEngine, player: i32, target: u32) {
    let card = inject_card_into_hand(e, player as usize, "lightning_bolt");
    give_mana(
        e,
        player,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, player as usize, "lightning_bolt");
    semantic::accepted(e, player, &cast_spell(slot, target_object(target)));
    let _ = card;
    resolve_entire_stack_two_player(e);
}

fn cast_murder(e: &mut GameEngine, player: i32, target: u32) {
    inject_card_into_hand(e, player as usize, "murder");
    give_mana(
        e,
        player,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, player as usize, "murder");
    semantic::accepted(e, player, &cast_spell(slot, target_object(target)));
    resolve_entire_stack_two_player(e);
}

struct TokenSpec {
    token_id: &'static str,
    name: &'static str,
    types: &'static [&'static str],
    colors: &'static [Color],
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
}

const WOLF_TOKEN: TokenSpec = TokenSpec {
    token_id: "wolf_g_2_2",
    name: "Wolf",
    types: &["Creature", "Wolf"],
    colors: &[Color::Green],
    power: 2,
    toughness: 2,
    keywords: &[],
};

const KNIGHT_TOKEN: TokenSpec = TokenSpec {
    token_id: "knight_w_2_2_vigilance",
    name: "Knight",
    types: &["Creature", "Knight"],
    colors: &[Color::White],
    power: 2,
    toughness: 2,
    keywords: &[Keyword::Vigilance],
};

fn assert_token_body(e: &GameEngine, token: u32, spec: &TokenSpec) {
    let characteristics = e.characteristics(token).expect("token characteristics");
    assert_eq!(characteristics.names, vec![spec.name.to_string()]);
    assert_eq!(
        characteristics.types,
        spec.types.iter().map(|v| v.to_string()).collect::<Vec<_>>()
    );
    assert_eq!(characteristics.colors, spec.colors.to_vec());
    assert_eq!(characteristics.power, Some(spec.power));
    assert_eq!(characteristics.toughness, Some(spec.toughness));
    assert_eq!(characteristics.keywords, spec.keywords.to_vec());
    assert_eq!(e.state.objects[&token].card_id, spec.token_id);
    assert_eq!(
        (
            e.state.objects[&token].owner,
            e.state.objects[&token].controller
        ),
        (0, 0)
    );
    assert_eq!(e.state.objects[&token].zone, Zone::Battlefield);
    assert!(!e.state.objects[&token].tapped);
}

// ============================================================================
// q179-01-dies-mill
// ============================================================================

#[test]
fn q179_canary_dies_mill_simplest_forsaken_drifters_mills_four() {
    let mut e = engine(179_010_001);
    let own_top = set_library(
        &mut e,
        0,
        &["island", "mountain", "swamp", "plains", "forest"],
    );
    let opp_top = set_library(
        &mut e,
        1,
        &["island", "mountain", "swamp", "plains", "forest"],
    );
    let own_library_before = e.state.players[0].library.len();
    let opp_library_before = e.state.players[1].library.len();
    let hand_before = e.state.players[0].hand.len();
    let opp_hand_before = e.state.players[1].hand.len();
    let drifter = cast_from_hand(
        &mut e,
        0,
        "forsaken_drifters",
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(
        (e.effective_power(drifter), e.effective_toughness(drifter)),
        (Some(4), Some(2)),
        "printed 4/2 body"
    );
    assert!(e
        .characteristics(drifter)
        .expect("characteristics")
        .keywords
        .is_empty());
    assert_eq!(e.state.objects[&drifter].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].library.len(), own_library_before);
    assert_eq!(e.state.players[1].library.len(), opp_library_before);
    assert_eq!(e.state.players[0].hand.len(), hand_before);

    cast_bolt(&mut e, 0, drifter);
    assert_eq!(e.state.objects[&drifter].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.len(), own_library_before - 4);
    assert_eq!(e.state.players[1].library.len(), opp_library_before);
    for card in &own_top[..4] {
        assert_eq!(e.state.objects[card].zone, Zone::Graveyard);
        assert!(e.state.players[0].graveyard.contains(card));
    }
    assert_eq!(e.state.objects[&own_top[4]].zone, Zone::Library);
    for card in &opp_top {
        assert_eq!(e.state.objects[card].zone, Zone::Library);
    }
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[1].hand.len(), opp_hand_before);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
}

#[test]
fn q179_canary_dies_mill_hardest_mindeye_drake_mills_target_player_five() {
    let mut e = engine(179_010_002);
    let own_top = set_library(
        &mut e,
        0,
        &[
            "island",
            "mountain",
            "swamp",
            "plains",
            "forest",
            "grizzly_bears",
        ],
    );
    let opp_top = set_library(
        &mut e,
        1,
        &[
            "forest",
            "plains",
            "swamp",
            "mountain",
            "island",
            "grizzly_bears",
        ],
    );
    let own_library_before = e.state.players[0].library.len();
    let opp_library_before = e.state.players[1].library.len();
    let drake = cast_from_hand(
        &mut e,
        0,
        "mindeye_drake",
        ManaGift {
            u: 1,
            c: 4,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(
        (e.effective_power(drake), e.effective_toughness(drake)),
        (Some(2), Some(5)),
        "printed 2/5 body"
    );
    assert!(e.effective_has_keyword(drake, Keyword::Flying));
    assert_eq!(e.state.objects[&drake].zone, Zone::Battlefield);

    cast_murder(&mut e, 0, drake);
    assert_eq!(e.state.objects[&drake].zone, Zone::Graveyard);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("choose target player for the dies trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].library.len(), opp_library_before - 5);
    assert_eq!(e.state.players[0].library.len(), own_library_before);
    for card in &opp_top[..5] {
        assert_eq!(e.state.objects[card].zone, Zone::Graveyard);
        assert!(e.state.players[1].graveyard.contains(card));
    }
    assert_eq!(e.state.objects[&opp_top[5]].zone, Zone::Library);
    for card in &own_top {
        assert_eq!(e.state.objects[card].zone, Zone::Library);
    }
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
}

// ============================================================================
// q179-02-etb-token-creatures
// ============================================================================

#[test]
fn q179_canary_etb_token_simplest_ferocious_pup_creates_wolf() {
    let mut e = engine(179_020_001);
    let library_before = e.state.players[0].library.len();
    let opp_library_before = e.state.players[1].library.len();
    let hand_before = e.state.players[0].hand.len();
    let pup = cast_from_hand(
        &mut e,
        0,
        "ferocious_pup",
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.objects[&pup].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(pup), e.effective_toughness(pup)),
        (Some(0), Some(1)),
        "printed 0/1 body"
    );
    let wolves = battlefield_token_oids(&e, 0, "wolf_g_2_2");
    assert_eq!(wolves.len(), 1, "exactly one printed Wolf token");
    assert!(battlefield_token_oids(&e, 1, "wolf_g_2_2").is_empty());
    assert_token_body(&e, wolves[0], &WOLF_TOKEN);
    assert_eq!(e.state.players[0].library.len(), library_before);
    assert_eq!(e.state.players[1].library.len(), opp_library_before);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
}

#[test]
fn q179_canary_etb_token_hardest_valorous_steed_creates_vigilant_knight() {
    let mut e = engine(179_020_002);
    let steed = cast_from_hand(
        &mut e,
        0,
        "valorous_steed",
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.objects[&steed].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(steed), e.effective_toughness(steed)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert!(e.effective_has_keyword(steed, Keyword::Vigilance));
    let knights = battlefield_token_oids(&e, 0, "knight_w_2_2_vigilance");
    assert_eq!(knights.len(), 1, "exactly one printed Knight token");
    assert!(battlefield_token_oids(&e, 1, "knight_w_2_2_vigilance").is_empty());
    assert_token_body(&e, knights[0], &KNIGHT_TOKEN);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
}

// ============================================================================
// q179-03-named-self-search
// ============================================================================

fn any_reveal(batch: &RuledEventBatch) -> bool {
    batch
        .events
        .iter()
        .any(|event| matches!(&event.ev, Some(Ev::CardsRevealed(_))))
}

fn revealed_card(batch: &RuledEventBatch, object_id: u32, card_name: &str) -> bool {
    batch.events.iter().any(|event| {
        matches!(
            &event.ev,
            Some(Ev::CardsRevealed(reveal))
                if reveal
                    .cards
                    .iter()
                    .any(|card| card.object_id == object_id && card.card_name == card_name)
        )
    })
}

fn shuffle_log_count(batch: &RuledEventBatch, player: i32) -> usize {
    batch
        .events
        .iter()
        .filter(|event| {
            matches!(
                &event.ev,
                Some(Ev::Log(log)) if log.text == format!("P{player} shuffles their library.")
            )
        })
        .count()
}

fn assert_pending_branch(e: &GameEngine) {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("optional search branch prompt");
    assert_eq!(pending.deciding_player, 0);
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    assert!(pending.presentation.candidates.is_empty());
    assert_eq!((pending.presentation.min, pending.presentation.max), (0, 1));
}

fn cast_etb_search_creature(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> u32 {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card_id);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    pass_both_players(e);
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "{card_id}: enters the battlefield"
    );
    assert_pending_branch(e);
    card
}

fn choose_search_branch(e: &mut GameEngine) -> RuledEventBatch {
    let batch = e
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
        )
        .expect("choose to search");
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("library search choice");
    assert_eq!(pending.deciding_player, 0);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::LibrarySearch);
    assert_eq!((pending.presentation.min, pending.presentation.max), (0, 3));
    batch
}

fn submit_choice(e: &mut GameEngine, chosen: Vec<u32>) -> RuledEventBatch {
    e.apply_scenario_command(0, &submit_resolution_choice(chosen))
        .expect("submit search selection")
}

fn search_canary(
    seed: u64,
    id: &str,
    payment: ManaGift,
    printed_name: &str,
    keyword: Option<Keyword>,
) {
    let mut e = engine(seed);
    e.state.players[0].library.clear();
    e.state.players[1].library.clear();
    let copies: Vec<u32> = (0..4).map(|_| inject_library_card(&mut e, 0, id)).collect();
    let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
    let opponent_copy = inject_library_card(&mut e, 1, id);
    let card = cast_etb_search_creature(&mut e, id, payment);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
    if let Some(expected) = keyword {
        assert!(
            e.effective_has_keyword(card, expected),
            "{id}: printed keyword"
        );
    }
    let branch_batch = choose_search_branch(&mut e);
    assert!(!any_reveal(&branch_batch));
    let candidates = e
        .state
        .pending_resolution
        .as_ref()
        .expect("library search")
        .presentation
        .candidates
        .clone();
    assert_eq!(
        candidates, copies,
        "{id}: only own exact-name copies offered"
    );
    let chosen = vec![copies[0], copies[1], copies[2]];
    let completion = submit_choice(&mut e, chosen.clone());
    for &copy in &chosen {
        assert!(
            revealed_card(&completion, copy, printed_name),
            "{id}: revealed"
        );
        assert_eq!(e.state.objects[&copy].zone, Zone::Hand);
        assert!(e.state.players[0].hand.contains(&copy));
    }
    assert_eq!(shuffle_log_count(&completion, 0), 1, "{id}: one shuffle");
    assert_eq!(e.state.objects[&copies[3]].zone, Zone::Library);
    assert_eq!(e.state.objects[&distractor].zone, Zone::Library);
    assert_eq!(e.state.objects[&opponent_copy].zone, Zone::Library);
    assert!(e.state.players[1].library.contains(&opponent_copy));
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q179_canary_named_search_simplest_skyshroud_sentinel_finds_three_copies() {
    search_canary(
        179_030_001,
        "skyshroud_sentinel",
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
        "Skyshroud Sentinel",
        None,
    );
}

#[test]
fn q179_canary_named_search_hardest_squadron_hawk_finds_three_copies() {
    search_canary(
        179_030_002,
        "squadron_hawk",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        "Squadron Hawk",
        Some(Keyword::Flying),
    );
}

// ============================================================================
// Full family coverage
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum MillScope {
    Controller,
    EachPlayer,
    TargetPlayer,
}

struct MillCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keyword: Option<Keyword>,
    mill: u32,
    scope: MillScope,
}

fn mill_cases() -> [MillCase; 6] {
    [
        MillCase {
            id: "komas_faithful",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            power: 3,
            toughness: 1,
            keyword: Some(Keyword::Lifelink),
            mill: 3,
            scope: MillScope::EachPlayer,
        },
        MillCase {
            id: "returned_reveler",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            power: 1,
            toughness: 3,
            keyword: None,
            mill: 3,
            scope: MillScope::EachPlayer,
        },
        MillCase {
            id: "forsaken_drifters",
            mana: ManaGift {
                b: 1,
                c: 3,
                ..Default::default()
            },
            power: 4,
            toughness: 2,
            keyword: None,
            mill: 4,
            scope: MillScope::Controller,
        },
        MillCase {
            id: "burrowing_razormaw",
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            power: 4,
            toughness: 2,
            keyword: None,
            mill: 4,
            scope: MillScope::Controller,
        },
        MillCase {
            id: "mindeye_drake",
            mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            power: 2,
            toughness: 5,
            keyword: Some(Keyword::Flying),
            mill: 5,
            scope: MillScope::TargetPlayer,
        },
        MillCase {
            id: "rotcrown_ghoul",
            mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            keyword: None,
            mill: 5,
            scope: MillScope::TargetPlayer,
        },
    ]
}

fn expected_keywords(keyword: Option<Keyword>) -> Vec<Keyword> {
    keyword.into_iter().collect()
}

fn card_keywords(e: &GameEngine, card: u32) -> Vec<Keyword> {
    e.characteristics(card)
        .expect("card characteristics")
        .keywords
}

#[test]
fn q179_dies_mill_cards_cast_at_exact_costs_and_have_printed_bodies() {
    for (index, case) in mill_cases().iter().enumerate() {
        let mut e = engine(179_040_000 + index as u64);
        let hand_before = e.state.players[0].hand.len();
        let opp_hand_before = e.state.players[1].hand.len();
        let library_before = e.state.players[0].library.len();
        let opp_library_before = e.state.players[1].library.len();
        let card = cast_from_hand(&mut e, 0, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            card_keywords(&e, card),
            expected_keywords(case.keyword),
            "{}: printed keywords",
            case.id
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(
            e.state.players[1].hand.len(),
            opp_hand_before,
            "{}: opponent hand unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opp_library_before,
            "{}",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
    }
}

#[test]
fn q179_dies_mill_targeted_cards_reject_illegal_targets() {
    for (index, (id, mana)) in [
        (
            "mindeye_drake",
            ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
        ),
        (
            "rotcrown_ghoul",
            ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(179_045_000 + index as u64);
        let own_top = set_library(
            &mut e,
            0,
            &[
                "island",
                "mountain",
                "swamp",
                "plains",
                "forest",
                "grizzly_bears",
            ],
        );
        let opp_top = set_library(
            &mut e,
            1,
            &[
                "forest",
                "plains",
                "swamp",
                "mountain",
                "island",
                "grizzly_bears",
            ],
        );
        let witness = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let own_hand_before = e.state.players[0].hand.clone();
        let opp_hand_before = e.state.players[1].hand.clone();
        let card = cast_from_hand(&mut e, 0, id, mana);
        cast_murder(&mut e, 0, card);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard, "{id}");
        assert_eq!(e.state.pending_triggers.len(), 1, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
        let before = format!("{:?}", e.state);
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(target_object(witness)))
                .is_err(),
            "{id}: a creature object is not a legal player target"
        );
        assert_eq!(
            format!("{:?}", e.state),
            before,
            "{id}: object rejection is atomic"
        );
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(target_player(2)))
                .is_err(),
            "{id}: an out-of-game player is not a legal target"
        );
        assert_eq!(
            format!("{:?}", e.state),
            before,
            "{id}: player rejection is atomic"
        );
        assert_eq!(e.state.pending_triggers.len(), 1, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
        for object in own_top.iter().chain(opp_top.iter()) {
            assert_eq!(e.state.objects[object].zone, Zone::Library, "{id}");
        }
        e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
            .expect("choose a legal player target");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.players[1].library.len(), 1, "{id}");
        for milled in &opp_top[..5] {
            assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{id}");
            assert!(e.state.players[1].graveyard.contains(milled), "{id}");
        }
        assert_eq!(e.state.objects[&opp_top[5]].zone, Zone::Library, "{id}");
        for kept in &own_top {
            assert_eq!(e.state.objects[kept].zone, Zone::Library, "{id}");
        }
        assert_eq!(e.state.objects[&witness].zone, Zone::Battlefield, "{id}");
        assert!(e.state.players[0].graveyard.contains(&card), "{id}");
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard, "{id}");
        assert_eq!(e.state.players[0].hand, own_hand_before, "{id}");
        assert_eq!(e.state.players[1].hand, opp_hand_before, "{id}");
        assert_eq!(e.state.players[0].life, 20, "{id}");
        assert_eq!(e.state.players[1].life, 20, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
        assert!(e.state.pending_triggers.is_empty(), "{id}");
    }
}

#[test]
fn q179_dies_mill_cards_reject_underfunded_casts_and_do_not_trigger_on_exile() {
    for (index, case) in mill_cases().iter().enumerate() {
        let mut e = engine(179_041_000 + index as u64 * 2);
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

        let mut exiled = engine(179_041_001 + index as u64 * 2);
        let own_top = set_library(&mut exiled, 0, &["island", "mountain", "swamp"]);
        let opp_top = set_library(&mut exiled, 1, &["forest", "plains", "swamp"]);
        let creature = cast_from_hand(&mut exiled, 0, case.id, case.mana);
        inject_card_into_hand(&mut exiled, 0, "swords_to_plowshares");
        give_mana(
            &mut exiled,
            0,
            ManaGift {
                w: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&exiled, 0, "swords_to_plowshares");
        semantic::accepted(&mut exiled, 0, &cast_spell(slot, target_object(creature)));
        resolve_entire_stack_two_player(&mut exiled);
        assert_eq!(
            exiled.state.objects[&creature].zone,
            Zone::Exile,
            "{}: Swords exiles it",
            case.id
        );
        assert!(
            exiled.state.pending_triggers.is_empty(),
            "{}: dies trigger does not fire on exile",
            case.id
        );
        assert!(exiled.state.stack.is_empty(), "{}", case.id);
        for card in own_top.iter().chain(opp_top.iter()) {
            assert_eq!(
                exiled.state.objects[card].zone,
                Zone::Library,
                "{}: exile mills nothing",
                case.id
            );
        }
    }
}

#[test]
fn q179_dies_mill_cards_mill_exactly_their_printed_cards() {
    const TOP: [&str; 6] = [
        "island",
        "mountain",
        "swamp",
        "plains",
        "forest",
        "grizzly_bears",
    ];
    for (index, case) in mill_cases().iter().enumerate() {
        match case.scope {
            MillScope::Controller => {
                let mut e = engine(179_042_000 + index as u64);
                let own = set_library(&mut e, 0, &TOP);
                let opp = set_library(&mut e, 1, &TOP);
                let own_hand_before = e.state.players[0].hand.clone();
                let opp_hand_before = e.state.players[1].hand.clone();
                let opp_grave_before = e.state.players[1].graveyard.clone();
                let opp_bf_before = e.state.players[1].battlefield.clone();
                let card = cast_from_hand(&mut e, 0, case.id, case.mana);
                cast_murder(&mut e, 0, card);
                assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
                assert!(e.state.players[0].graveyard.contains(&card), "{}", case.id);
                assert!(e.state.stack.is_empty(), "{}", case.id);
                assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
                assert_eq!(e.state.players[0].life, 20, "{}", case.id);
                assert_eq!(e.state.players[1].life, 20, "{}", case.id);
                assert_eq!(e.state.players[0].hand, own_hand_before, "{}", case.id);
                assert_eq!(e.state.players[1].hand, opp_hand_before, "{}", case.id);
                assert_eq!(
                    e.state.players[1].graveyard, opp_grave_before,
                    "{}",
                    case.id
                );
                assert_eq!(e.state.players[1].battlefield, opp_bf_before, "{}", case.id);
                assert_eq!(
                    e.state.players[0].library.len(),
                    TOP.len() - case.mill as usize,
                    "{}: own library milled",
                    case.id
                );
                assert_eq!(e.state.players[1].library.len(), TOP.len(), "{}", case.id);
                for milled in &own[..case.mill as usize] {
                    assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{}", case.id);
                    assert!(e.state.players[0].graveyard.contains(milled), "{}", case.id);
                }
                assert_eq!(
                    e.state.objects[&own[case.mill as usize]].zone,
                    Zone::Library,
                    "{}: next card stays on top",
                    case.id
                );
                for kept in &opp {
                    assert_eq!(e.state.objects[kept].zone, Zone::Library, "{}", case.id);
                }
            }
            MillScope::EachPlayer => {
                let mut e = engine(179_042_000 + index as u64);
                let own = set_library(&mut e, 0, &TOP);
                let opp = set_library(&mut e, 1, &TOP);
                let own_hand_before = e.state.players[0].hand.clone();
                let opp_hand_before = e.state.players[1].hand.clone();
                let opp_bf_before = e.state.players[1].battlefield.clone();
                let card = cast_from_hand(&mut e, 0, case.id, case.mana);
                cast_murder(&mut e, 0, card);
                assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
                assert!(e.state.players[0].graveyard.contains(&card), "{}", case.id);
                assert!(e.state.stack.is_empty(), "{}", case.id);
                assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
                assert_eq!(e.state.players[0].life, 20, "{}", case.id);
                assert_eq!(e.state.players[1].life, 20, "{}", case.id);
                assert_eq!(e.state.players[0].hand, own_hand_before, "{}", case.id);
                assert_eq!(e.state.players[1].hand, opp_hand_before, "{}", case.id);
                assert_eq!(e.state.players[1].battlefield, opp_bf_before, "{}", case.id);
                assert_eq!(
                    e.state.players[0].library.len(),
                    TOP.len() - case.mill as usize,
                    "{}: controller library milled",
                    case.id
                );
                assert_eq!(
                    e.state.players[1].library.len(),
                    TOP.len() - case.mill as usize,
                    "{}: opponent library milled",
                    case.id
                );
                for milled in &own[..case.mill as usize] {
                    assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{}", case.id);
                    assert!(e.state.players[0].graveyard.contains(milled), "{}", case.id);
                }
                for milled in &opp[..case.mill as usize] {
                    assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{}", case.id);
                    assert!(e.state.players[1].graveyard.contains(milled), "{}", case.id);
                }
                assert_eq!(
                    e.state.objects[&own[case.mill as usize]].zone,
                    Zone::Library,
                    "{}",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&opp[case.mill as usize]].zone,
                    Zone::Library,
                    "{}",
                    case.id
                );
            }
            MillScope::TargetPlayer => {
                for (target_controller, seed_offset) in [(1i32, 0u64), (0, 500)] {
                    let mut e = engine(179_042_000 + index as u64 + seed_offset);
                    let own = set_library(&mut e, 0, &TOP);
                    let opp = set_library(&mut e, 1, &TOP);
                    let own_hand_before = e.state.players[0].hand.clone();
                    let opp_hand_before = e.state.players[1].hand.clone();
                    let card = cast_from_hand(&mut e, 0, case.id, case.mana);
                    cast_murder(&mut e, 0, card);
                    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
                    assert!(e.state.players[0].graveyard.contains(&card), "{}", case.id);
                    assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
                    let target_idx = target_controller as usize;
                    let other_idx = 1 - target_idx;
                    let other_hand_before = e.state.players[other_idx].hand.clone();
                    let other_grave_before = e.state.players[other_idx].graveyard.clone();
                    let other_bf_before = e.state.players[other_idx].battlefield.clone();
                    e.apply_scenario_command(
                        0,
                        &choose_trigger_target(target_player(target_controller)),
                    )
                    .expect("choose target player");
                    resolve_entire_stack_two_player(&mut e);
                    assert!(e.state.stack.is_empty(), "{}", case.id);
                    assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
                    assert_eq!(e.state.players[0].life, 20, "{}", case.id);
                    assert_eq!(e.state.players[1].life, 20, "{}", case.id);
                    assert_eq!(e.state.players[0].hand, own_hand_before, "{}", case.id);
                    assert_eq!(e.state.players[1].hand, opp_hand_before, "{}", case.id);
                    assert_eq!(
                        e.state.players[other_idx].hand, other_hand_before,
                        "{}: out-of-scope hand unchanged",
                        case.id
                    );
                    assert_eq!(
                        e.state.players[other_idx].graveyard, other_grave_before,
                        "{}: out-of-scope graveyard unchanged",
                        case.id
                    );
                    assert_eq!(
                        e.state.players[other_idx].battlefield, other_bf_before,
                        "{}: out-of-scope battlefield unchanged",
                        case.id
                    );
                    let target_cards = if target_controller == 0 { &own } else { &opp };
                    let other_cards = if target_controller == 0 { &opp } else { &own };
                    assert_eq!(
                        e.state.players[target_idx].library.len(),
                        TOP.len() - case.mill as usize,
                        "{}: chosen player milled",
                        case.id
                    );
                    assert_eq!(
                        e.state.players[other_idx].library.len(),
                        TOP.len(),
                        "{}: other player's library untouched",
                        case.id
                    );
                    for milled in &target_cards[..case.mill as usize] {
                        assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{}", case.id);
                        assert!(
                            e.state.players[target_idx].graveyard.contains(milled),
                            "{}",
                            case.id
                        );
                    }
                    assert_eq!(
                        e.state.objects[&target_cards[case.mill as usize]].zone,
                        Zone::Library,
                        "{}",
                        case.id
                    );
                    for kept in other_cards {
                        assert_eq!(e.state.objects[kept].zone, Zone::Library, "{}", case.id);
                    }
                }
            }
        }
    }
}

#[test]
fn q179_dies_mill_cards_mill_as_much_as_possible_when_library_is_short() {
    for (index, case) in mill_cases().iter().enumerate() {
        let mut e = engine(179_043_000 + index as u64);
        let own = set_library(&mut e, 0, &["island", "mountain"]);
        let opp = set_library(&mut e, 1, &["forest", "plains"]);
        let own_hand_before = e.state.players[0].hand.clone();
        let opp_hand_before = e.state.players[1].hand.clone();
        let opp_grave_before = e.state.players[1].graveyard.clone();
        let opp_bf_before = e.state.players[1].battlefield.clone();
        let card = cast_from_hand(&mut e, 0, case.id, case.mana);
        cast_murder(&mut e, 0, card);
        assert!(e.state.players[0].graveyard.contains(&card), "{}", case.id);
        if case.scope == MillScope::TargetPlayer {
            assert_eq!(e.state.pending_triggers.len(), 1, "{}", case.id);
            let own_grave_before = e.state.players[0].graveyard.clone();
            let own_bf_before = e.state.players[0].battlefield.clone();
            e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
                .expect("choose target player");
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(e.state.players[0].library.len(), 2, "{}", case.id);
            assert!(e.state.players[1].library.is_empty(), "{}", case.id);
            assert_eq!(
                e.state.players[0].hand, own_hand_before,
                "{}: out-of-scope hand unchanged",
                case.id
            );
            assert_eq!(
                e.state.players[0].graveyard, own_grave_before,
                "{}: out-of-scope graveyard unchanged",
                case.id
            );
            assert_eq!(
                e.state.players[0].battlefield, own_bf_before,
                "{}: out-of-scope battlefield unchanged",
                case.id
            );
            for kept in &own {
                assert_eq!(e.state.objects[kept].zone, Zone::Library, "{}", case.id);
            }
            for milled in &opp {
                assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{}", case.id);
                assert!(e.state.players[1].graveyard.contains(milled), "{}", case.id);
            }
        } else {
            match case.scope {
                MillScope::Controller => {
                    assert!(e.state.players[0].library.is_empty(), "{}", case.id);
                    assert_eq!(e.state.players[1].library.len(), 2, "{}", case.id);
                    assert_eq!(e.state.players[0].hand, own_hand_before, "{}", case.id);
                    assert_eq!(e.state.players[1].hand, opp_hand_before, "{}", case.id);
                    assert_eq!(
                        e.state.players[1].graveyard, opp_grave_before,
                        "{}",
                        case.id
                    );
                    assert_eq!(e.state.players[1].battlefield, opp_bf_before, "{}", case.id);
                    for card in &own {
                        assert_eq!(e.state.objects[card].zone, Zone::Graveyard, "{}", case.id);
                        assert!(e.state.players[0].graveyard.contains(card), "{}", case.id);
                    }
                    for kept in &opp {
                        assert_eq!(e.state.objects[kept].zone, Zone::Library, "{}", case.id);
                    }
                }
                MillScope::EachPlayer => {
                    assert!(e.state.players[0].library.is_empty(), "{}", case.id);
                    assert!(e.state.players[1].library.is_empty(), "{}", case.id);
                    assert_eq!(e.state.players[0].hand, own_hand_before, "{}", case.id);
                    assert_eq!(e.state.players[1].hand, opp_hand_before, "{}", case.id);
                    assert_eq!(e.state.players[1].battlefield, opp_bf_before, "{}", case.id);
                    for milled in &own {
                        assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{}", case.id);
                        assert!(e.state.players[0].graveyard.contains(milled), "{}", case.id);
                    }
                    for milled in &opp {
                        assert_eq!(e.state.objects[milled].zone, Zone::Graveyard, "{}", case.id);
                        assert!(e.state.players[1].graveyard.contains(milled), "{}", case.id);
                    }
                }
                MillScope::TargetPlayer => unreachable!("handled above"),
            }
        }
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
    }
}

#[test]
fn q179_komas_faithful_lifelink_gains_life_when_dealing_damage() {
    let mut e = engine(179_044_001);
    let koma = cast_from_hand(
        &mut e,
        0,
        "komas_faithful",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert!(e.effective_has_keyword(koma, Keyword::Lifelink));
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    end_active_turn(&mut e, 1);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 0);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass()).expect("ap pass");
    e.apply_scenario_command(1, &pass()).expect("nap pass");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![koma]))
        .expect("declare Koma's Faithful attacker");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers -> combat damage");
    assert_eq!(e.state.players[0].life, 23, "lifelink gained 3 life");
    assert_eq!(e.state.players[1].life, 17, "unblocked 3/1 dealt 3 damage");
    assert_eq!(e.state.turn_history.current.player(0).life_gained, 3);
    assert_eq!(e.state.turn_history.current.player(1).life_lost, 3);
}

struct EtbTokenCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    token: &'static TokenSpec,
}

fn etb_token_cases() -> [EtbTokenCase; 4] {
    [
        EtbTokenCase {
            id: "elturgard_ranger",
            mana: ManaGift {
                g: 1,
                c: 4,
                ..Default::default()
            },
            power: 4,
            toughness: 1,
            keywords: &[Keyword::Reach],
            token: &WOLF_TOKEN,
        },
        EtbTokenCase {
            id: "ferocious_pup",
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            power: 0,
            toughness: 1,
            keywords: &[],
            token: &WOLF_TOKEN,
        },
        EtbTokenCase {
            id: "valorous_steed",
            mana: ManaGift {
                w: 1,
                c: 4,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Vigilance],
            token: &KNIGHT_TOKEN,
        },
        EtbTokenCase {
            id: "gallant_cavalry",
            mana: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            keywords: &[Keyword::Vigilance],
            token: &KNIGHT_TOKEN,
        },
    ]
}

#[test]
fn q179_etb_token_cards_cast_at_exact_costs_and_create_exact_tokens() {
    for (index, case) in etb_token_cases().iter().enumerate() {
        let mut e = engine(179_050_000 + index as u64);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let opp_library_before = e.state.players[1].library.len();
        let opp_hand_before = e.state.players[1].hand.len();
        let card = cast_from_hand(&mut e, 0, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            card_keywords(&e, card),
            case.keywords.to_vec(),
            "{}: printed keywords",
            case.id
        );
        let tokens = battlefield_token_oids(&e, 0, case.token.token_id);
        assert_eq!(tokens.len(), 1, "{}: one printed token", case.id);
        assert!(
            battlefield_token_oids(&e, 1, case.token.token_id).is_empty(),
            "{}: no opponent token",
            case.id
        );
        assert_token_body(&e, tokens[0], case.token);
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(
            e.state.players[0].library.len(),
            library_before,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opp_library_before,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[1].hand.len(),
            opp_hand_before,
            "{}",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_triggers.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q179_etb_token_cards_reject_underfunded_casts_without_creating_tokens() {
    for (index, case) in etb_token_cases().iter().enumerate() {
        let mut e = engine(179_051_000 + index as u64);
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
        assert!(
            battlefield_token_oids(&e, 0, case.token.token_id).is_empty(),
            "{}",
            case.id
        );
        assert!(
            battlefield_token_oids(&e, 1, case.token.token_id).is_empty(),
            "{}",
            case.id
        );
    }
}

struct SearchCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keyword: Option<Keyword>,
    printed_name: &'static str,
}

fn search_cases() -> [SearchCase; 4] {
    [
        SearchCase {
            id: "squadron_hawk",
            mana: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            power: 1,
            toughness: 1,
            keyword: Some(Keyword::Flying),
            printed_name: "Squadron Hawk",
        },
        SearchCase {
            id: "nesting_wurm",
            mana: ManaGift {
                g: 2,
                c: 4,
                ..Default::default()
            },
            power: 4,
            toughness: 3,
            keyword: Some(Keyword::Trample),
            printed_name: "Nesting Wurm",
        },
        SearchCase {
            id: "skyshroud_sentinel",
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            power: 1,
            toughness: 1,
            keyword: None,
            printed_name: "Skyshroud Sentinel",
        },
        SearchCase {
            id: "howling_wolf",
            mana: ManaGift {
                g: 2,
                c: 2,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            keyword: None,
            printed_name: "Howling Wolf",
        },
    ]
}

fn decline_search_branch(e: &mut GameEngine) -> RuledEventBatch {
    let batch = e
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the optional search");
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    batch
}

fn revealed_count(batch: &RuledEventBatch) -> usize {
    batch
        .events
        .iter()
        .map(|event| match &event.ev {
            Some(Ev::CardsRevealed(reveal)) => reveal.cards.len(),
            _ => 0,
        })
        .sum()
}

#[test]
fn q179_named_self_search_cards_cast_at_exact_costs_with_printed_bodies() {
    for (index, case) in search_cases().iter().enumerate() {
        let mut e = engine(179_060_000 + index as u64);
        e.state.players[0].library.clear();
        let copy = inject_library_card(&mut e, 0, case.id);
        let hand_before = e.state.players[0].hand.len();
        let card = cast_etb_search_creature(&mut e, case.id, case.mana);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            card_keywords(&e, card),
            expected_keywords(case.keyword),
            "{}: printed keywords",
            case.id
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(e.state.objects[&copy].zone, Zone::Library, "{}", case.id);
        let batch = decline_search_branch(&mut e);
        assert!(!any_reveal(&batch), "{}", case.id);
        assert_eq!(shuffle_log_count(&batch, 0), 0, "{}", case.id);
        assert_eq!(e.state.objects[&copy].zone, Zone::Library, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
    }
}

#[test]
fn q179_named_self_search_cards_find_up_to_three_named_copies() {
    for (index, case) in search_cases().iter().enumerate() {
        let mut e = engine(179_061_000 + index as u64);
        e.state.players[0].library.clear();
        e.state.players[1].library.clear();
        let copies: Vec<u32> = (0..4)
            .map(|_| inject_library_card(&mut e, 0, case.id))
            .collect();
        let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
        let opponent_copy = inject_library_card(&mut e, 1, case.id);
        let card = cast_etb_search_creature(&mut e, case.id, case.mana);
        let branch_batch = choose_search_branch(&mut e);
        assert!(!any_reveal(&branch_batch), "{}", case.id);
        let candidates = e
            .state
            .pending_resolution
            .as_ref()
            .expect("library search")
            .presentation
            .candidates
            .clone();
        assert_eq!(
            candidates, copies,
            "{}: only own exact-name copies",
            case.id
        );
        let chosen = vec![copies[0], copies[1], copies[2]];
        let completion = submit_choice(&mut e, chosen.clone());
        assert_eq!(
            revealed_count(&completion),
            3,
            "{}: exactly the chosen three are revealed",
            case.id
        );
        for &copy in &chosen {
            assert!(
                revealed_card(&completion, copy, case.printed_name),
                "{}: selected copy revealed",
                case.id
            );
            assert_eq!(e.state.objects[&copy].zone, Zone::Hand, "{}", case.id);
            assert!(e.state.players[0].hand.contains(&copy), "{}", case.id);
        }
        assert_eq!(shuffle_log_count(&completion, 0), 1, "{}", case.id);
        assert_eq!(
            e.state.objects[&copies[3]].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&distractor].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&opponent_copy].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert!(
            e.state.players[1].library.contains(&opponent_copy),
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q179_named_self_search_cards_accept_zero_one_or_two_choices() {
    for (index, case) in search_cases().iter().enumerate() {
        for chosen_count in 0..=2usize {
            let mut e = engine(179_062_000 + index as u64 * 10 + chosen_count as u64);
            e.state.players[0].library.clear();
            let copies: Vec<u32> = (0..3)
                .map(|_| inject_library_card(&mut e, 0, case.id))
                .collect();
            let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
            let _card = cast_etb_search_creature(&mut e, case.id, case.mana);
            choose_search_branch(&mut e);
            let chosen = copies[..chosen_count].to_vec();
            let completion = submit_choice(&mut e, chosen.clone());
            assert_eq!(
                revealed_count(&completion),
                chosen_count,
                "{}: choosing {chosen_count} reveals that many",
                case.id
            );
            for (position, &copy) in copies.iter().enumerate() {
                let expected_zone = if position < chosen_count {
                    Zone::Hand
                } else {
                    Zone::Library
                };
                assert_eq!(e.state.objects[&copy].zone, expected_zone, "{}", case.id);
                if position < chosen_count {
                    assert!(
                        revealed_card(&completion, copy, case.printed_name),
                        "{}",
                        case.id
                    );
                }
            }
            assert_eq!(
                e.state.objects[&distractor].zone,
                Zone::Library,
                "{}",
                case.id
            );
            assert_eq!(shuffle_log_count(&completion, 0), 1, "{}", case.id);
            assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        }
    }
}

#[test]
fn q179_named_self_search_cards_may_decline_without_searching() {
    for (index, case) in search_cases().iter().enumerate() {
        let mut e = engine(179_063_000 + index as u64);
        e.state.players[0].library.clear();
        let copy = inject_library_card(&mut e, 0, case.id);
        let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
        let card = cast_etb_search_creature(&mut e, case.id, case.mana);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.clone();
        let batch = decline_search_branch(&mut e);
        assert!(!any_reveal(&batch), "{}: decline reveals nothing", case.id);
        assert_eq!(shuffle_log_count(&batch, 0), 0, "{}: no shuffle", case.id);
        assert_eq!(e.state.players[0].library, library_before, "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert_eq!(e.state.objects[&copy].zone, Zone::Library, "{}", case.id);
        assert_eq!(
            e.state.objects[&distractor].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
    }
}

#[test]
fn q179_named_self_search_cards_may_fail_to_find_and_still_shuffle() {
    for (index, case) in search_cases().iter().enumerate() {
        let mut e = engine(179_064_000 + index as u64);
        e.state.players[0].library.clear();
        let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
        let opponent_copy = inject_library_card(&mut e, 1, case.id);
        let _card = cast_etb_search_creature(&mut e, case.id, case.mana);
        let hand_before = e.state.players[0].hand.len();
        choose_search_branch(&mut e);
        let pending = e.state.pending_resolution.as_ref().expect("search choice");
        assert!(pending.presentation.candidates.is_empty(), "{}", case.id);
        let completion = submit_choice(&mut e, vec![]);
        assert_eq!(revealed_count(&completion), 0, "{}", case.id);
        assert_eq!(shuffle_log_count(&completion, 0), 1, "{}", case.id);
        assert_eq!(
            e.state.objects[&distractor].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&opponent_copy].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q179_named_self_search_rejects_non_candidate_selection() {
    for (index, case) in search_cases().iter().enumerate() {
        let mut e = engine(179_065_000 + index as u64);
        e.state.players[0].library.clear();
        let copy = inject_library_card(&mut e, 0, case.id);
        let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
        let opponent_copy = inject_library_card(&mut e, 1, case.id);
        let _card = cast_etb_search_creature(&mut e, case.id, case.mana);
        choose_search_branch(&mut e);
        let before = format!("{:?}", e.state);
        assert!(
            e.apply_scenario_command(0, &submit_resolution_choice(vec![distractor]))
                .is_err(),
            "{}: a differently named own card is not selectable",
            case.id
        );
        assert_eq!(format!("{:?}", e.state), before, "{}", case.id);
        assert!(
            e.apply_scenario_command(0, &submit_resolution_choice(vec![opponent_copy]))
                .is_err(),
            "{}: an opponent's card is not selectable",
            case.id
        );
        assert_eq!(format!("{:?}", e.state), before, "{}", case.id);
        assert!(e.state.pending_resolution.is_some(), "{}", case.id);
        let completion = submit_choice(&mut e, vec![copy]);
        assert_eq!(revealed_count(&completion), 1, "{}", case.id);
        assert_eq!(e.state.objects[&copy].zone, Zone::Hand, "{}", case.id);
        assert_eq!(
            e.state.objects[&distractor].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&opponent_copy].zone,
            Zone::Library,
            "{}",
            case.id
        );
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}
