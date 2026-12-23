//! Actual-card scenarios for the queue-v173 three-family batch.
//!
//! * `q173-01-named-etb-search`: Screaming Seahawk, Avarax, Daru Cavalier, Embermage Goblin.
//! * `q173-02-single-card-tutor-spells`: fifteen one-line library-search spells.
//! * `q173-03-embalm-graveyard-copies`: Sacred Cat, Oketra's Attendant, Tah-Crop Skirmisher,
//!   Aven Initiate, Honored Hydra, Unwavering Initiate.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/115.1d (resolution choices are not targets), 117/118 (costs), 120.3 (damage),
//! 508/509 (combat), 602.2/602.5d (activated abilities and sorcery timing), 603.6a (enters
//! triggers), 608.2b (stale targets), 701.20 (reveal), 701.23 (search and failing to find),
//! 701.24 (shuffle), 702.9a-b (flying), 702.7 (first strike), 702.10 (haste), 702.15 (lifelink),
//! 702.19 (trample), 702.20 (vigilance), 702.29a-b (cycling), 702.128 (embalm) and 707.2
//! (copiable values).
use super::helpers::*;
use super::helpers::{first_player_mana, mana_gift, shuffle_log_count};
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::primitives::AbilitySourceZone;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::{EngineError, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{
    ChoiceKind, ResolutionChoiceDecision, RuledCommand, RuledEventBatch,
};

fn engine(seed: u64) -> GameEngine {
    let mut e = engine_at_main1(seed, None);
    for player in 0..2 {
        let mut removed: Vec<u32> = Vec::new();
        removed.append(&mut e.state.players[player].hand);
        removed.extend(e.state.players[player].library.iter().copied());
        e.state.players[player].library.clear();
        removed.append(&mut e.state.players[player].graveyard);
        for oid in removed {
            if let Some(object) = e.state.objects.get_mut(&oid) {
                object.zone = Zone::Exile;
            }
        }
    }
    e
}

fn advance_to_next_own_main(e: &mut GameEngine) {
    for (player, card) in [(0, "plains"), (1, "island")] {
        if e.state.players[player].library.is_empty() {
            inject_library_card(e, player, card);
        }
    }
    end_active_turn(e, 0);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), 1, "opponent's turn");
    end_active_turn(e, 1);
    advance_to_main1_from_game_start(e);
    assert_eq!(
        e.state.active_player_id(),
        0,
        "back on the controller's turn"
    );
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

fn any_reveal(batch: &RuledEventBatch) -> bool {
    batch
        .events
        .iter()
        .any(|event| matches!(&event.ev, Some(Ev::CardsRevealed(_))))
}

fn cast_from_hand(e: &mut GameEngine, player: i32, card_id: &str, payment: ManaGift) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_tutor(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> RuledEventBatch {
    let _ = cast_from_hand(e, 0, card_id, payment);
    e.apply_scenario_command(0, &pass())
        .expect("caster passes priority");
    e.apply_scenario_command(1, &pass())
        .expect("opponent passes priority and the spell resolves")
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
    let card = cast_from_hand(e, 0, card_id, payment);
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
    assert_eq!((pending.presentation.min, pending.presentation.max), (0, 1));
    batch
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

// ---------------------------------------------------------------------------
// q173-01-named-etb-search
// ---------------------------------------------------------------------------

#[test]
fn q173_canary_simplest_screaming_seahawk_searches_named_card() {
    let mut e = engine(173_010_001);
    let target = inject_library_card(&mut e, 0, "screaming_seahawk");
    let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
    let opponent_copy = inject_library_card(&mut e, 1, "screaming_seahawk");
    let seahawk =
        cast_etb_search_creature(&mut e, "screaming_seahawk", mana_gift(0, 1, 0, 0, 0, 4));
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed cast cost"
    );
    assert_eq!(
        (e.effective_power(seahawk), e.effective_toughness(seahawk)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert!(e.effective_has_keyword(seahawk, Keyword::Flying));
    let branch_batch = choose_search_branch(&mut e);
    assert!(
        !any_reveal(&branch_batch),
        "offering the search reveals nothing"
    );
    let candidates = e
        .state
        .pending_resolution
        .as_ref()
        .expect("library search")
        .presentation
        .candidates
        .clone();
    assert_eq!(
        candidates,
        vec![target],
        "only a card named Screaming Seahawk in your own library is offered"
    );
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![target]))
        .expect("choose the named card");
    assert!(revealed_card(&completion, target, "Screaming Seahawk"));
    assert_eq!(shuffle_log_count(&completion, 0), 1);
    assert_eq!(e.state.objects[&target].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&target));
    assert_eq!(e.state.players[0].hand.len(), 1);
    assert_eq!(e.state.objects[&distractor].zone, Zone::Library);
    assert_eq!(e.state.objects[&opponent_copy].zone, Zone::Library);
    assert!(e.state.players[1].library.contains(&opponent_copy));
    assert!(!e.state.players[0].library.contains(&target));
    assert_eq!(e.state.objects[&seahawk].zone, Zone::Battlefield);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q173_canary_hardest_embermage_goblin_searches_and_pings() {
    let mut e = engine(173_010_002);
    let target = inject_library_card(&mut e, 0, "embermage_goblin");
    let goblin = cast_etb_search_creature(&mut e, "embermage_goblin", mana_gift(0, 0, 0, 1, 0, 3));
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed cast cost"
    );
    assert_eq!(
        (e.effective_power(goblin), e.effective_toughness(goblin)),
        (Some(1), Some(1)),
        "printed 1/1 body"
    );
    assert!(e
        .characteristics(goblin)
        .expect("characteristics")
        .keywords
        .is_empty());
    choose_search_branch(&mut e);
    let search = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![target]))
        .expect("choose Embermage Goblin");
    assert!(revealed_card(&search, target, "Embermage Goblin"));
    assert_eq!(e.state.objects[&target].zone, Zone::Hand);
    assert_eq!(shuffle_log_count(&search, 0), 1);
    assert_eq!(e.state.objects[&goblin].zone, Zone::Battlefield);

    let before = format!("{:?}", e.state);
    assert!(
        apply_ability(&mut e, 0, goblin, 0, target_player(1)).is_err(),
        "a summoning-sick creature cannot pay {{T}}"
    );
    assert_eq!(format!("{:?}", e.state), before, "rejection is atomic");
    advance_to_next_own_main(&mut e);
    apply_ability(&mut e, 0, goblin, 0, target_player(1))
        .expect("activate {T}: deals 1 damage to any target");
    assert!(e.state.objects[&goblin].tapped, "tap is an activation cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 19,
        "exactly one damage to the player"
    );
    assert_eq!(e.state.players[0].life, 20, "the controller is not damaged");
}

#[test]
fn q173_named_etb_search_cards_match_printed_costs_bodies_and_keywords() {
    let cases = [
        (
            "screaming_seahawk",
            mana_gift(0, 1, 0, 0, 0, 4),
            (2, 2),
            Some(Keyword::Flying),
        ),
        (
            "avarax",
            mana_gift(0, 0, 0, 2, 0, 3),
            (3, 3),
            Some(Keyword::Haste),
        ),
        (
            "daru_cavalier",
            mana_gift(1, 0, 0, 0, 0, 3),
            (2, 2),
            Some(Keyword::FirstStrike),
        ),
        (
            "embermage_goblin",
            mana_gift(0, 0, 0, 1, 0, 3),
            (1, 1),
            None,
        ),
    ];
    for (index, (id, payment, pt, keyword)) in cases.into_iter().enumerate() {
        let mut e = engine(173_011_000 + index as u64);
        let card = cast_etb_search_creature(&mut e, id, payment);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cost"
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(pt.0), Some(pt.1)),
            "{id}: printed body"
        );
        assert_eq!(
            e.effective_has_keyword(card, Keyword::Flying),
            keyword == Some(Keyword::Flying),
            "{id}: printed Flying"
        );
        assert_eq!(
            e.effective_has_keyword(card, Keyword::FirstStrike),
            keyword == Some(Keyword::FirstStrike),
            "{id}: printed First strike"
        );
        assert_eq!(
            e.effective_has_keyword(card, Keyword::Haste),
            keyword == Some(Keyword::Haste),
            "{id}: printed Haste"
        );
        decline_search_branch(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
    }
}

#[test]
fn q173_named_etb_search_cards_find_only_their_named_card() {
    for (index, (id, payment)) in [
        ("screaming_seahawk", mana_gift(0, 1, 0, 0, 0, 4)),
        ("avarax", mana_gift(0, 0, 0, 2, 0, 3)),
        ("daru_cavalier", mana_gift(1, 0, 0, 0, 0, 3)),
        ("embermage_goblin", mana_gift(0, 0, 0, 1, 0, 3)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(173_012_000 + index as u64);
        let target = inject_library_card(&mut e, 0, id);
        let bear = inject_library_card(&mut e, 0, "grizzly_bears");
        let crow = inject_library_card(&mut e, 0, "storm_crow");
        let opponent_copy = inject_library_card(&mut e, 1, id);
        let card = cast_etb_search_creature(&mut e, id, payment);
        choose_search_branch(&mut e);
        let candidates = e
            .state
            .pending_resolution
            .as_ref()
            .expect("library search")
            .presentation
            .candidates
            .clone();
        assert_eq!(
            candidates,
            vec![target],
            "{id}: exact-name own-library filter"
        );
        let completion = e
            .apply_scenario_command(0, &submit_resolution_choice(vec![target]))
            .expect("choose the named copy");
        let printed_name = e
            .characteristics(target)
            .expect("target characteristics")
            .names[0]
            .clone();
        assert!(
            revealed_card(&completion, target, &printed_name),
            "{id}: revealed"
        );
        assert_eq!(shuffle_log_count(&completion, 0), 1, "{id}: one shuffle");
        assert_eq!(e.state.objects[&target].zone, Zone::Hand, "{id}");
        assert!(e.state.players[0].hand.contains(&target), "{id}");
        assert_eq!(e.state.objects[&bear].zone, Zone::Library, "{id}");
        assert_eq!(e.state.objects[&crow].zone, Zone::Library, "{id}");
        assert_eq!(e.state.objects[&opponent_copy].zone, Zone::Library, "{id}");
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert!(e.state.pending_resolution.is_none(), "{id}");
    }
}

#[test]
fn q173_named_etb_search_cards_may_decline_without_searching() {
    for (index, (id, payment)) in [
        ("screaming_seahawk", mana_gift(0, 1, 0, 0, 0, 4)),
        ("avarax", mana_gift(0, 0, 0, 2, 0, 3)),
        ("daru_cavalier", mana_gift(1, 0, 0, 0, 0, 3)),
        ("embermage_goblin", mana_gift(0, 0, 0, 1, 0, 3)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(173_013_000 + index as u64);
        let target = inject_library_card(&mut e, 0, id);
        let _card = cast_etb_search_creature(&mut e, id, payment);
        let library_before = e.state.players[0].library.clone();
        let batch = decline_search_branch(&mut e);
        assert!(!any_reveal(&batch), "{id}: decline reveals nothing");
        assert_eq!(shuffle_log_count(&batch, 0), 0, "{id}: no shuffle");
        assert_eq!(
            e.state.players[0].library, library_before,
            "{id}: no library change"
        );
        assert_eq!(e.state.objects[&target].zone, Zone::Library, "{id}");
        assert!(!e.state.players[0].hand.contains(&target), "{id}");
    }
}

#[test]
fn q173_named_etb_search_may_fail_to_find_and_still_shuffles() {
    let mut e = engine(173_014_001);
    let distractor = inject_library_card(&mut e, 0, "grizzly_bears");
    let _card = cast_etb_search_creature(&mut e, "screaming_seahawk", mana_gift(0, 1, 0, 0, 0, 4));
    choose_search_branch(&mut e);
    let pending = e.state.pending_resolution.as_ref().expect("search choice");
    assert!(pending.presentation.candidates.is_empty());
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("may fail to find");
    assert_eq!(shuffle_log_count(&completion, 0), 1, "searching shuffles");
    assert_eq!(e.state.objects[&distractor].zone, Zone::Library);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.players[0].hand.is_empty());
}

#[test]
fn q173_named_etb_search_cards_exercise_avarax_pump_and_embermage_ping() {
    // Avarax: {1}{R}: this creature gets +1/+0 until end of turn, and it has printed Haste.
    let mut e = engine(173_015_001);
    let avarax = cast_etb_search_creature(&mut e, "avarax", mana_gift(0, 0, 0, 2, 0, 3));
    decline_search_branch(&mut e);
    assert!(e.effective_has_keyword(avarax, Keyword::Haste));
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 1, 0, 1));
    apply_ability(&mut e, 0, avarax, 0, vec![]).expect("activate Avarax pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{R}} activation cost"
    );
    assert_eq!(
        (e.effective_power(avarax), e.effective_toughness(avarax)),
        (Some(4), Some(3)),
        "+1/+0 until end of turn"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert_eq!(
        (e.effective_power(avarax), e.effective_toughness(avarax)),
        (Some(3), Some(3)),
        "the pump expires at cleanup"
    );

    // Embermage Goblin: {T}: this creature deals 1 damage to any target.
    let mut goblin_game = engine(173_015_002);
    let goblin = cast_etb_search_creature(
        &mut goblin_game,
        "embermage_goblin",
        mana_gift(0, 0, 0, 1, 0, 3),
    );
    decline_search_branch(&mut goblin_game);
    let victim = inject_creature_on_battlefield(&mut goblin_game, 1, "grizzly_bears");
    advance_to_next_own_main(&mut goblin_game);
    let before = format!("{:?}", goblin_game.state);
    let error = apply_ability(&mut goblin_game, 0, goblin, 0, vec![])
        .expect_err("AnyTarget requires a target");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(
        format!("{:?}", goblin_game.state),
        before,
        "missing-target rejection is atomic"
    );
    apply_ability(&mut goblin_game, 0, goblin, 0, target_object(victim)).expect("ping a creature");
    resolve_entire_stack_two_player(&mut goblin_game);
    assert_eq!(goblin_game.state.objects[&victim].zone, Zone::Battlefield);
    assert_eq!(goblin_game.state.objects[&victim].damage, 1);
    assert!(goblin_game.state.objects[&goblin].tapped);
}

// ---------------------------------------------------------------------------
// q173-02-single-card-tutor-spells
// ---------------------------------------------------------------------------

struct TutorCase {
    id: &'static str,
    payment: ManaGift,
    positives: &'static [&'static str],
    distractors: &'static [&'static str],
    choose: &'static str,
    revealed_name: &'static str,
}

fn tutor_cases() -> Vec<TutorCase> {
    vec![
        TutorCase {
            id: "call_the_gatewatch",
            payment: mana_gift(1, 0, 0, 0, 0, 2),
            positives: &["jace_beleren"],
            distractors: &["grizzly_bears", "pacifism", "sol_ring"],
            choose: "jace_beleren",
            revealed_name: "Jace Beleren",
        },
        TutorCase {
            id: "cateran_summons",
            payment: mana_gift(0, 0, 1, 0, 0, 0),
            positives: &["rathi_fiend"],
            distractors: &["grizzly_bears", "sol_ring"],
            choose: "rathi_fiend",
            revealed_name: "Rathi Fiend",
        },
        TutorCase {
            id: "eerie_procession",
            payment: mana_gift(0, 1, 0, 0, 0, 2),
            positives: &["rend_flesh"],
            distractors: &["lightning_bolt", "divination", "grizzly_bears"],
            choose: "rend_flesh",
            revealed_name: "Rend Flesh",
        },
        TutorCase {
            id: "eladamris_call",
            payment: mana_gift(1, 0, 0, 0, 1, 0),
            positives: &["grizzly_bears"],
            distractors: &["sol_ring", "pacifism", "lightning_bolt"],
            choose: "grizzly_bears",
            revealed_name: "Grizzly Bears",
        },
        TutorCase {
            id: "fabricate",
            payment: mana_gift(0, 1, 0, 0, 0, 2),
            positives: &["sol_ring"],
            distractors: &["grizzly_bears", "pacifism", "lightning_bolt"],
            choose: "sol_ring",
            revealed_name: "Sol Ring",
        },
        TutorCase {
            id: "idyllic_tutor",
            payment: mana_gift(1, 0, 0, 0, 0, 2),
            positives: &["pacifism"],
            distractors: &["bonesplitter", "lightning_bolt", "grizzly_bears"],
            choose: "pacifism",
            revealed_name: "Pacifism",
        },
        TutorCase {
            id: "merchant_scroll",
            payment: mana_gift(0, 1, 0, 0, 0, 1),
            positives: &["counterspell"],
            distractors: &["divination", "lightning_bolt", "grizzly_bears"],
            choose: "counterspell",
            revealed_name: "Counterspell",
        },
        TutorCase {
            id: "open_the_armory",
            payment: mana_gift(1, 0, 0, 0, 0, 1),
            positives: &["pacifism", "bonesplitter"],
            distractors: &["sol_ring", "lightning_bolt", "grizzly_bears"],
            choose: "pacifism",
            revealed_name: "Pacifism",
        },
        TutorCase {
            id: "open_the_gates",
            payment: mana_gift(0, 0, 0, 0, 1, 0),
            positives: &["plains", "gateway_plaza"],
            distractors: &["orzhov_basilica", "grizzly_bears", "sol_ring"],
            choose: "gateway_plaza",
            revealed_name: "Gateway Plaza",
        },
        TutorCase {
            id: "safewright_quest",
            payment: mana_gift(0, 0, 0, 0, 1, 0),
            positives: &["forest", "plains"],
            distractors: &["island", "mountain", "grizzly_bears"],
            choose: "forest",
            revealed_name: "Forest",
        },
        TutorCase {
            id: "sarkhans_triumph",
            payment: mana_gift(0, 0, 0, 1, 0, 2),
            positives: &["shivan_dragon"],
            distractors: &["grizzly_bears", "jace_beleren", "sol_ring"],
            choose: "shivan_dragon",
            revealed_name: "Shivan Dragon",
        },
        TutorCase {
            id: "solve_the_equation",
            payment: mana_gift(0, 1, 0, 0, 0, 2),
            positives: &["counterspell", "divination"],
            distractors: &["grizzly_bears", "pacifism", "sol_ring", "plains"],
            choose: "divination",
            revealed_name: "Divination",
        },
        TutorCase {
            id: "steelshapers_gift",
            payment: mana_gift(1, 0, 0, 0, 0, 0),
            positives: &["bonesplitter"],
            distractors: &["sol_ring", "lightning_bolt", "grizzly_bears"],
            choose: "bonesplitter",
            revealed_name: "Bonesplitter",
        },
        TutorCase {
            id: "sylvan_scrying",
            payment: mana_gift(0, 0, 0, 0, 1, 1),
            positives: &["gateway_plaza", "forest"],
            distractors: &["grizzly_bears", "sol_ring", "lightning_bolt"],
            choose: "gateway_plaza",
            revealed_name: "Gateway Plaza",
        },
        TutorCase {
            id: "time_of_need",
            payment: mana_gift(0, 0, 0, 0, 1, 1),
            positives: &["akroma,_angel_of_wrath"],
            distractors: &["grizzly_bears", "jace_beleren", "sol_ring"],
            choose: "akroma,_angel_of_wrath",
            revealed_name: "Akroma, Angel of Wrath",
        },
    ]
}

type CardOid = (String, u32);
type TutorSetup = (Vec<CardOid>, Vec<CardOid>, u32, RuledEventBatch);

fn cast_tutor_with_library(e: &mut GameEngine, case: &TutorCase) -> TutorSetup {
    let mut positives = Vec::new();
    for id in case.positives {
        positives.push(((*id).to_string(), inject_library_card(e, 0, id)));
    }
    let mut distractors = Vec::new();
    for id in case.distractors {
        distractors.push(((*id).to_string(), inject_library_card(e, 0, id)));
    }
    let opponent_copy = inject_library_card(e, 1, case.choose);
    let batch = cast_tutor(e, case.id, case.payment);
    (positives, distractors, opponent_copy, batch)
}

#[test]
fn q173_canary_simplest_sylvan_scrying_searches_a_land() {
    let case = tutor_cases()
        .into_iter()
        .find(|case| case.id == "sylvan_scrying")
        .expect("Sylvan Scrying case");
    let mut e = engine(173_020_001);
    let land = inject_library_card(&mut e, 0, "gateway_plaza");
    let bear = inject_library_card(&mut e, 0, "grizzly_bears");
    let batch = cast_tutor(&mut e, "sylvan_scrying", case.payment);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed cast cost"
    );
    let choice = find_resolution_choice(&batch).expect("library search choice");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert!(choice.public_reveal.is_none());
    assert!(choice.candidate_object_ids.contains(&land));
    assert!(!choice.candidate_object_ids.contains(&bear));
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![land]))
        .expect("choose the land");
    assert!(revealed_card(&completion, land, "Gateway Plaza"));
    assert_eq!(shuffle_log_count(&completion, 0), 1);
    assert_eq!(e.state.objects[&land].zone, Zone::Hand);
    assert_eq!(e.state.objects[&bear].zone, Zone::Library);
    assert!(e.state.players[0].hand.contains(&land));
    assert!(!e.state.players[0].library.contains(&land));
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(count_card_id_in_graveyard(&e, 0, "sylvan_scrying"), 1);
}

#[test]
fn q173_canary_hardest_open_the_armory_searches_aura_or_equipment() {
    let case = tutor_cases()
        .into_iter()
        .find(|case| case.id == "open_the_armory")
        .expect("Open the Armory case");
    let mut e = engine(173_020_002);
    let aura = inject_library_card(&mut e, 0, "pacifism");
    let equipment = inject_library_card(&mut e, 0, "bonesplitter");
    let artifact = inject_library_card(&mut e, 0, "sol_ring");
    let bear = inject_library_card(&mut e, 0, "grizzly_bears");
    let batch = cast_tutor(&mut e, "open_the_armory", case.payment);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed cast cost"
    );
    let choice = find_resolution_choice(&batch).expect("library search choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert!(choice.candidate_object_ids.contains(&aura));
    assert!(choice.candidate_object_ids.contains(&equipment));
    assert!(!choice.candidate_object_ids.contains(&artifact));
    assert!(!choice.candidate_object_ids.contains(&bear));
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![equipment]))
        .expect("choose Equipment");
    assert!(revealed_card(&completion, equipment, "Bonesplitter"));
    assert_eq!(shuffle_log_count(&completion, 0), 1);
    assert_eq!(e.state.objects[&equipment].zone, Zone::Hand);
    assert_eq!(e.state.objects[&aura].zone, Zone::Library);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Library);
    assert_eq!(e.state.objects[&bear].zone, Zone::Library);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q173_single_card_tutor_spells_cast_and_filter_each_printed_clause() {
    for (index, case) in tutor_cases().into_iter().enumerate() {
        let mut e = engine(173_021_000 + index as u64);
        let (positives, distractors, opponent_copy, batch) = cast_tutor_with_library(&mut e, &case);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        let choice = find_resolution_choice(&batch)
            .unwrap_or_else(|| panic!("{}: library search choice", case.id));
        assert_eq!(choice.deciding_player_id, 0, "{}", case.id);
        assert_eq!(
            choice.choice_kind(),
            ChoiceKind::LibrarySearch,
            "{}",
            case.id
        );
        assert_eq!((choice.min, choice.max), (0, 1), "{}", case.id);
        assert!(
            choice.public_reveal.is_none(),
            "{}: candidates stay private",
            case.id
        );
        assert!(
            !any_reveal(&batch),
            "{}: nothing revealed before selection",
            case.id
        );
        for (id, oid) in &positives {
            assert!(
                choice.candidate_object_ids.contains(oid),
                "{id}: matching card is offered for {}",
                case.id
            );
        }
        for (id, oid) in &distractors {
            assert!(
                !choice.candidate_object_ids.contains(oid),
                "{id}: nonmatching card is excluded for {}",
                case.id
            );
        }
        assert!(
            !choice.candidate_object_ids.contains(&opponent_copy),
            "{}",
            case.id
        );
        let chosen = positives
            .iter()
            .find(|(id, _)| id == case.choose)
            .unwrap_or_else(|| panic!("{}: positive fixture {}", case.id, case.choose))
            .1;
        let completion = e
            .apply_scenario_command(0, &submit_resolution_choice(vec![chosen]))
            .expect("choose the matching card");
        assert!(
            revealed_card(&completion, chosen, case.revealed_name),
            "{}",
            case.id
        );
        assert_eq!(shuffle_log_count(&completion, 0), 1, "{}", case.id);
        assert_eq!(e.state.objects[&chosen].zone, Zone::Hand, "{}", case.id);
        assert!(e.state.players[0].hand.contains(&chosen), "{}", case.id);
        assert_eq!(e.state.players[0].hand.len(), 1, "{}", case.id);
        for (id, oid) in &positives {
            if id != case.choose {
                assert_eq!(
                    e.state.objects[oid].zone,
                    Zone::Library,
                    "{}: {id}",
                    case.id
                );
            }
        }
        for (_, oid) in &distractors {
            assert_eq!(e.state.objects[oid].zone, Zone::Library, "{}", case.id);
        }
        assert!(
            e.state.players[1].library.contains(&opponent_copy),
            "{}",
            case.id
        );
        assert_eq!(count_card_id_in_graveyard(&e, 0, case.id), 1, "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q173_single_card_tutor_spells_require_printed_colored_costs() {
    for (index, case) in tutor_cases().into_iter().enumerate() {
        let mut e = engine(173_022_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        let total = case.payment.w
            + case.payment.u
            + case.payment.b
            + case.payment.r
            + case.payment.g
            + case.payment.c;
        give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, total));
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: colorless mana cannot pay a colored symbol",
            case.id
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert!(e.state.players[0].hand.contains(&card), "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, total),
            "{}: rejected cast spends no mana",
            case.id
        );
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q173_single_card_tutor_spells_may_fail_to_find_and_still_shuffle() {
    for (index, case) in tutor_cases().into_iter().enumerate() {
        let mut e = engine(173_023_000 + index as u64);
        let mut distractors = Vec::new();
        for id in case.distractors {
            distractors.push((id, inject_library_card(&mut e, 0, id)));
        }
        let batch = cast_tutor(&mut e, case.id, case.payment);
        let choice = find_resolution_choice(&batch)
            .unwrap_or_else(|| panic!("{}: library search choice", case.id));
        assert!(
            choice.candidate_object_ids.is_empty(),
            "{}: no matching card is offered",
            case.id
        );
        let completion = e
            .apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .expect("may fail to find");
        assert_eq!(
            shuffle_log_count(&completion, 0),
            1,
            "{}: searching shuffles",
            case.id
        );
        for (id, oid) in distractors {
            assert_eq!(
                e.state.objects[&oid].zone,
                Zone::Library,
                "{}: {id}",
                case.id
            );
        }
        assert!(e.state.players[0].hand.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q173_safewright_quest_accepts_either_hybrid_half() {
    for (index, payment) in [mana_gift(0, 0, 0, 0, 1, 0), mana_gift(1, 0, 0, 0, 0, 0)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(173_024_000 + index as u64);
        let forest = inject_library_card(&mut e, 0, "forest");
        let island = inject_library_card(&mut e, 0, "island");
        let batch = cast_tutor(&mut e, "safewright_quest", payment);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "either half pays the hybrid cost"
        );
        let choice = find_resolution_choice(&batch).expect("library search choice");
        assert!(choice.candidate_object_ids.contains(&forest));
        assert!(!choice.candidate_object_ids.contains(&island));
        let completion = e
            .apply_scenario_command(0, &submit_resolution_choice(vec![forest]))
            .expect("choose Forest");
        assert!(revealed_card(&completion, forest, "Forest"));
        assert_eq!(e.state.objects[&forest].zone, Zone::Hand);
    }
}

// ---------------------------------------------------------------------------
// q173-03-embalm-graveyard-copies
// ---------------------------------------------------------------------------

struct EmbalmCase {
    id: &'static str,
    name: &'static str,
    cast: ManaGift,
    embalm: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    token: &'static str,
    token_types: &'static [&'static str],
    embalm_index: u32,
}

fn embalm_cases() -> Vec<EmbalmCase> {
    vec![
        EmbalmCase {
            id: "tah-crop_skirmisher",
            name: "Tah-Crop Skirmisher",
            cast: mana_gift(0, 1, 0, 0, 0, 1),
            embalm: mana_gift(0, 1, 0, 0, 0, 3),
            power: 2,
            toughness: 1,
            keywords: &[],
            token: "tah-crop_skirmisher_w_2_1_zombie_snake_warrior",
            token_types: &["Creature", "Snake", "Warrior", "Zombie"],
            embalm_index: 0,
        },
        EmbalmCase {
            id: "sacred_cat",
            name: "Sacred Cat",
            cast: mana_gift(1, 0, 0, 0, 0, 0),
            embalm: mana_gift(1, 0, 0, 0, 0, 0),
            power: 1,
            toughness: 1,
            keywords: &[Keyword::Lifelink],
            token: "sacred_cat_w_1_1_zombie_cat",
            token_types: &["Creature", "Cat", "Zombie"],
            embalm_index: 0,
        },
        EmbalmCase {
            id: "oketras_attendant",
            name: "Oketra's Attendant",
            cast: mana_gift(2, 0, 0, 0, 0, 3),
            embalm: mana_gift(2, 0, 0, 0, 0, 3),
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Flying],
            token: "oketras_attendant_w_3_3_zombie_bird_soldier",
            token_types: &["Creature", "Bird", "Soldier", "Zombie"],
            embalm_index: 1,
        },
        EmbalmCase {
            id: "aven_initiate",
            name: "Aven Initiate",
            cast: mana_gift(0, 1, 0, 0, 0, 3),
            embalm: mana_gift(0, 1, 0, 0, 0, 6),
            power: 3,
            toughness: 2,
            keywords: &[Keyword::Flying],
            token: "aven_initiate_w_3_2_zombie_bird_warrior",
            token_types: &["Creature", "Bird", "Warrior", "Zombie"],
            embalm_index: 0,
        },
        EmbalmCase {
            id: "honored_hydra",
            name: "Honored Hydra",
            cast: mana_gift(0, 0, 0, 0, 1, 5),
            embalm: mana_gift(0, 0, 0, 0, 1, 3),
            power: 6,
            toughness: 6,
            keywords: &[Keyword::Trample],
            token: "honored_hydra_w_6_6_zombie_snake_hydra",
            token_types: &["Creature", "Snake", "Hydra", "Zombie"],
            embalm_index: 0,
        },
        EmbalmCase {
            id: "unwavering_initiate",
            name: "Unwavering Initiate",
            cast: mana_gift(1, 0, 0, 0, 0, 2),
            embalm: mana_gift(1, 0, 0, 0, 0, 4),
            power: 3,
            toughness: 2,
            keywords: &[Keyword::Vigilance],
            token: "unwavering_initiate_w_3_2_zombie_human_warrior",
            token_types: &["Creature", "Human", "Warrior", "Zombie"],
            embalm_index: 0,
        },
    ]
}

fn cast_embalm_card(e: &mut GameEngine, case: &EmbalmCase) -> u32 {
    let card = cast_from_hand(e, 0, case.id, case.cast);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "{}",
        case.id
    );
    card
}

fn graveyard_ability_command(
    e: &GameEngine,
    source: u32,
    ability_index: u32,
    zone: AbilitySourceZone,
) -> RuledCommand {
    let mut command = activate_ability_for(e, source, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.source_zone = zone as i32;
    command
}

fn embalm_command(e: &GameEngine, case: &EmbalmCase, source: u32) -> RuledCommand {
    graveyard_ability_command(e, source, case.embalm_index, AbilitySourceZone::Graveyard)
}

fn kill_to_graveyard(e: &mut GameEngine, source: u32) {
    move_permanent_to_graveyard(e, 0, source);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
}

fn activate_embalm(e: &mut GameEngine, case: &EmbalmCase, source: u32) -> u32 {
    give_mana(e, 0, case.embalm);
    e.apply_scenario_command(0, &embalm_command(e, case, source))
        .unwrap_or_else(|error| panic!("{}: activate embalm: {error:?}", case.id));
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Exile,
        "{}: exiling the card is part of the cost",
        case.id
    );
    assert_eq!(
        first_player_mana(e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact embalm cost",
        case.id
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "{}: ability is on the stack",
        case.id
    );
    assert!(
        battlefield_token_oids(e, 0, case.token).is_empty(),
        "{}: no token before resolution",
        case.id
    );
    resolve_entire_stack_two_player(e);
    let tokens = battlefield_token_oids(e, 0, case.token);
    assert_eq!(tokens.len(), 1, "{}: exactly one token", case.id);
    tokens[0]
}

fn assert_token(e: &GameEngine, case: &EmbalmCase, token: u32) {
    let c = e.characteristics(token).expect("token characteristics");
    assert_eq!(c.names, [case.name], "{}: token copies the name", case.id);
    assert_eq!(c.colors, [Color::White], "{}: token is white", case.id);
    let mut types = c.types.clone();
    types.sort();
    let mut expected_types = case.token_types.to_vec();
    expected_types.sort();
    assert_eq!(types, expected_types, "{}: token types", case.id);
    assert_eq!(c.mana_value, 0, "{}: no mana cost means MV 0", case.id);
    assert_eq!(c.power, Some(case.power), "{}: printed power", case.id);
    assert_eq!(
        c.toughness,
        Some(case.toughness),
        "{}: printed toughness",
        case.id
    );
    assert_eq!(c.keywords, case.keywords, "{}: printed keywords", case.id);
    assert!(e.state.objects[&token].counters.is_empty(), "{}", case.id);
    assert!(!e.state.objects[&token].tapped, "{}", case.id);
    assert!(e.state.objects[&token].summoning_sick, "{}", case.id);
}

#[test]
fn q173_canary_simplest_tah_crop_skirmisher_exiles_and_copies() {
    let case = embalm_cases()
        .into_iter()
        .find(|case| case.id == "tah-crop_skirmisher")
        .expect("Tah-Crop Skirmisher case");
    let mut e = engine(173_030_001);
    let source = cast_embalm_card(&mut e, &case);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(1))
    );
    kill_to_graveyard(&mut e, source);
    let token = activate_embalm(&mut e, &case, source);
    assert_token(&e, &case, token);
    assert_eq!(e.state.objects[&source].zone, Zone::Exile);
}

#[test]
fn q173_canary_hardest_oketras_attendant_copies_flying_cycling_and_embalm() {
    let case = embalm_cases()
        .into_iter()
        .find(|case| case.id == "oketras_attendant")
        .expect("Oketra's Attendant case");
    let mut e = engine(173_030_002);
    let source = cast_embalm_card(&mut e, &case);
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3))
    );
    kill_to_graveyard(&mut e, source);
    let token = activate_embalm(&mut e, &case, source);
    assert_token(&e, &case, token);
    assert!(e.effective_has_keyword(token, Keyword::Flying));
    let definition = tricerules_cards::registry::global()
        .get(case.token)
        .expect("token definition");
    assert_eq!(
        definition.primary_face().activated_abilities.len(),
        2,
        "token copies both printed cycling and embalm abilities"
    );
}

#[test]
fn q173_embalm_cards_match_printed_costs_bodies_and_keywords() {
    for (index, case) in embalm_cases().into_iter().enumerate() {
        let mut rejected = engine(173_031_000 + index as u64);
        let rejected_card = inject_card_into_hand(&mut rejected, 0, case.id);
        let total =
            case.cast.w + case.cast.u + case.cast.b + case.cast.r + case.cast.g + case.cast.c;
        give_mana(&mut rejected, 0, mana_gift(0, 0, 0, 0, 0, total));
        let slot = hand_index_for_card(&rejected, 0, case.id);
        assert!(
            rejected
                .apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: colored cost requires colored mana",
            case.id
        );
        assert_eq!(
            rejected.state.objects[&rejected_card].zone,
            Zone::Hand,
            "{}",
            case.id
        );
        assert!(
            rejected.state.players[0].hand.contains(&rejected_card),
            "{}",
            case.id
        );
        assert!(rejected.state.stack.is_empty(), "{}", case.id);
        assert_eq!(
            first_player_mana(&rejected),
            (0, 0, 0, 0, 0, total),
            "{}",
            case.id
        );
        assert!(rejected.state.pending_resolution.is_none(), "{}", case.id);

        let mut e = engine(173_032_000 + index as u64);
        let card = cast_embalm_card(&mut e, &case);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            e.characteristics(card).expect("characteristics").keywords,
            case.keywords,
            "{}: printed keywords",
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
fn q173_embalm_cards_create_exact_white_zombie_copy_tokens() {
    for (index, case) in embalm_cases().into_iter().enumerate() {
        let mut e = engine(173_033_000 + index as u64);
        let source = cast_embalm_card(&mut e, &case);
        e.state
            .objects
            .get_mut(&source)
            .expect("source")
            .set_counter(CounterKind::PlusOnePlusOne, 2);
        e.state.objects.get_mut(&source).expect("source").tapped = true;
        kill_to_graveyard(&mut e, source);
        let token = activate_embalm(&mut e, &case, source);
        assert_token(&e, &case, token);
        assert_eq!(e.state.objects[&source].zone, Zone::Exile, "{}", case.id);
        assert_eq!(e.state.objects[&token].card_id, case.token, "{}", case.id);
    }
}

#[test]
fn q173_embalm_only_as_a_sorcery_and_rejects_bad_payments() {
    for (index, case) in embalm_cases().into_iter().enumerate() {
        let mut e = engine(173_034_000 + index as u64);
        let source = cast_embalm_card(&mut e, &case);
        kill_to_graveyard(&mut e, source);

        // Wrong player cannot activate the owner's graveyard ability.
        give_mana(&mut e, 0, case.embalm);
        let before = format!("{:?}", e.state);
        assert!(
            e.apply_scenario_command(1, &embalm_command(&e, &case, source))
                .is_err(),
            "{}: wrong actor",
            case.id
        );
        assert_eq!(format!("{:?}", e.state), before, "{}: atomic", case.id);
        e.state.players[0].mana_pool = Default::default();

        // Missing colored mana rejects atomically.
        let before = format!("{:?}", e.state);
        assert!(
            e.apply_scenario_command(0, &embalm_command(&e, &case, source))
                .is_err(),
            "{}: insufficient mana",
            case.id
        );
        assert_eq!(format!("{:?}", e.state), before, "{}: atomic", case.id);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);

        // Opponent's main phase is not sorcery timing.
        inject_library_card(&mut e, 0, "plains");
        inject_library_card(&mut e, 1, "island");
        end_active_turn(&mut e, 0);
        advance_to_main1_from_game_start(&mut e);
        assert_eq!(e.state.active_player_id(), 1, "{}", case.id);
        give_mana(&mut e, 0, case.embalm);
        let before = format!("{:?}", e.state);
        assert!(
            e.apply_scenario_command(0, &embalm_command(&e, &case, source))
                .is_err(),
            "{}: only as a sorcery",
            case.id
        );
        assert_eq!(format!("{:?}", e.state), before, "{}: atomic", case.id);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
        e.state.players[0].mana_pool = Default::default();

        // Back on the owner's own main phase it is legal.
        end_active_turn(&mut e, 1);
        advance_to_main1_from_game_start(&mut e);
        assert_eq!(e.state.active_player_id(), 0, "{}", case.id);
        let token = activate_embalm(&mut e, &case, source);
        assert_token(&e, &case, token);
    }
}

#[test]
fn q173_oketras_attendant_cycles_for_two_mana_and_draws_one() {
    let mut e = engine(173_035_001);
    let oketra = inject_card_into_hand(&mut e, 0, "oketras_attendant");
    let draw = inject_library_card(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(
        0,
        &graveyard_ability_command(&e, oketra, 0, AbilitySourceZone::Hand),
    )
    .expect("activate Cycling {2}");
    assert_eq!(
        e.state.objects[&oketra].zone,
        Zone::Graveyard,
        "discarding this card is a cycling cost"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
    assert!(
        e.state.players[0].hand.contains(&draw),
        "draw exactly one card"
    );
    assert_eq!(e.state.players[0].hand.len(), 1);
    assert!(e.state.players[0].library.is_empty());
    assert_eq!(e.state.objects[&oketra].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}
