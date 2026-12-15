//! Issue #303: the CR 701.50 connive keyword action and its first twelve complete cards.
//!
//! To connive N, the permanent's controller draws N cards, discards N cards, then puts a +1/+1
//! counter on it for each nonland card discarded (CR 701.50a, 701.50d). A departed permanent
//! still connives through last known information but receives no counter (CR 701.50b), and
//! connive 0 does nothing (CR 701.50e). Expectations are printed Oracle values and those rules,
//! not engine output.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ruled_event::Ev, AbilitySourceZone, ActivateAbility, ChoiceKind,
    ResolutionChoiceDecision, RuledCommand, RuledEventBatch, SubmitResolutionChoice,
};

fn engine(seed: u64, mine: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("island", mine), deck_with("forest", theirs)]);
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

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

/// A creature with its printed body that can attack this turn.
fn ready_creature(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    put_creature_on_battlefield(e, player, card)
}

fn plus_one(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object].counter_count(CounterKind::PlusOnePlusOne)
}

fn body(e: &GameEngine, object: u32) -> (Option<u32>, Option<u32>) {
    (e.effective_power(object), e.effective_toughness(object))
}

fn lots_of_mana() -> ManaGift {
    ManaGift {
        w: 2,
        u: 2,
        b: 2,
        r: 2,
        g: 2,
        c: 6,
    }
}

/// Cast `card` from hand and let it resolve; its entry trigger, if any, waits on the stack.
fn cast_creature(e: &mut GameEngine, card: &str) -> u32 {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, lots_of_mana());
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    pass_both_players(e);
    battlefield_object_for_card(e, 0, card)
}

/// Pass priority until the top stack object resolves; returns that resolution's batch.
fn resolve_top(e: &mut GameEngine) -> RuledEventBatch {
    let first = e.state.priority_player_id();
    e.apply_scenario_command(first, &pass())
        .expect("first pass");
    e.apply_scenario_command(1 - first, &pass())
        .expect("second pass resolves the top object")
}

/// The pending private connive discard: the controller's whole hand, exactly `count` cards.
fn expect_discard_prompt(e: &GameEngine, count: u32) -> Vec<u32> {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("connive asks its controller to discard");
    assert_eq!(pending.deciding_player, 0);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::HandCards);
    assert_eq!(
        (pending.presentation.min, pending.presentation.max),
        (count, count),
        "connive discards exactly as many cards as it drew"
    );
    let mut hand = e.state.players[0].hand.clone();
    hand.sort_unstable();
    let mut candidates = pending.presentation.candidates.clone();
    candidates.sort_unstable();
    assert_eq!(candidates, hand, "every card in hand is a candidate");
    candidates
}

fn discard(e: &mut GameEngine, cards: Vec<u32>) -> RuledEventBatch {
    e.apply_scenario_command(0, &submit_resolution_choice(cards))
        .expect("submit the connive discard")
}

fn logged(batch: &RuledEventBatch, text: &str) -> bool {
    batch
        .events
        .iter()
        .any(|event| matches!(&event.ev, Some(Ev::Log(log)) if log.text.contains(text)))
}

struct EntryCase {
    id: &'static str,
    body: (u32, u32),
    keyword: Option<Keyword>,
}

fn entry_cases() -> [EntryCase; 7] {
    [
        EntryCase {
            id: "red_room_recruit",
            body: (1, 2),
            keyword: None,
        },
        EntryCase {
            id: "raffines_informant",
            body: (2, 1),
            keyword: None,
        },
        EntryCase {
            id: "revel_ruiner",
            body: (3, 1),
            keyword: Some(Keyword::Menace),
        },
        EntryCase {
            id: "echo_inspector",
            body: (2, 3),
            keyword: Some(Keyword::Flying),
        },
        EntryCase {
            id: "psionic_snoop",
            body: (0, 3),
            keyword: Some(Keyword::Flash),
        },
        EntryCase {
            id: "a.i.m._scientists",
            body: (3, 3),
            keyword: None,
        },
        EntryCase {
            id: "scurrilous_sentry",
            body: (2, 3),
            keyword: Some(Keyword::Menace),
        },
    ]
}

#[test]
fn issue_303_canary_entry_connive_draws_discards_a_nonland_and_adds_one_counter() {
    let mut e = engine(303_001, &[], &[]);
    let drawn = put_on_top(&mut e, 0, "storm_crow");
    let recruit = cast_creature(&mut e, "red_room_recruit");
    let hand_before = e.state.players[0].hand.len();
    resolve_top(&mut e);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand, "it drew first");
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    let candidates = expect_discard_prompt(&e, 1);
    assert!(candidates.contains(&drawn));
    assert_eq!(plus_one(&e, recruit), 0, "no counter before the discard");

    let batch = discard(&mut e, vec![drawn]);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(plus_one(&e, recruit), 1);
    assert_eq!(body(&e, recruit), (Some(2), Some(3)));
    assert!(logged(&batch, "connives"), "the connive event completes");
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
}

#[test]
fn issue_303_entry_connivers_count_only_a_nonland_discard_and_publish_their_keywords() {
    for (index, case) in entry_cases().into_iter().enumerate() {
        for discard_land in [false, true] {
            let seed = 303_100 + 2 * index as u64 + u64::from(discard_land);
            let mut e = engine(seed, &[], &[]);
            let drawn = put_on_top(
                &mut e,
                0,
                if discard_land { "island" } else { "storm_crow" },
            );
            let source = cast_creature(&mut e, case.id);
            resolve_top(&mut e);
            expect_discard_prompt(&e, 1);
            discard(&mut e, vec![drawn]);
            let expected = u32::from(!discard_land);
            assert_eq!(plus_one(&e, source), expected, "{}", case.id);
            assert_eq!(
                body(&e, source),
                (Some(case.body.0 + expected), Some(case.body.1 + expected)),
                "{}: printed body plus counters",
                case.id
            );
            if let Some(keyword) = case.keyword {
                assert!(e.effective_has_keyword(source, keyword), "{}", case.id);
            }
            assert!(e.state.stack.is_empty(), "{}", case.id);
        }
    }
}

#[test]
fn issue_303_any_hand_card_may_be_discarded_not_only_the_drawn_one() {
    let mut e = engine(303_002, &[], &[]);
    put_on_top(&mut e, 0, "island");
    let kept_nonland = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let informant = cast_creature(&mut e, "raffines_informant");
    resolve_top(&mut e);
    expect_discard_prompt(&e, 1);
    discard(&mut e, vec![kept_nonland]);
    assert_eq!(e.state.objects[&kept_nonland].zone, Zone::Graveyard);
    assert_eq!(plus_one(&e, informant), 1);
}

#[test]
fn issue_303_departed_conniver_still_draws_and_discards_but_gets_no_counter() {
    let mut e = engine(303_003, &[], &["shock"]);
    let drawn = put_on_top(&mut e, 0, "storm_crow");
    let informant = cast_creature(&mut e, "raffines_informant");
    assert_eq!(e.state.stack.len(), 1, "the entry trigger waits");
    // The opponent kills the 2/1 in response.
    let first = e.state.priority_player_id();
    assert_eq!(first, 0);
    e.apply_scenario_command(0, &pass()).expect("P0 passes");
    inject_card_into_hand(&mut e, 1, "shock");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "shock");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(informant)))
        .expect("Shock the informant");
    resolve_top(&mut e);
    assert_eq!(e.state.objects[&informant].zone, Zone::Graveyard);
    assert_eq!(
        e.state.stack.len(),
        1,
        "the connive trigger is still waiting"
    );

    resolve_top(&mut e);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand, "it still drew");
    expect_discard_prompt(&e, 1);
    let batch = discard(&mut e, vec![drawn]);
    assert_eq!(
        e.state.objects[&drawn].zone,
        Zone::Graveyard,
        "it still discarded"
    );
    assert_eq!(
        plus_one(&e, informant),
        0,
        "the departed creature gets nothing"
    );
    assert!(logged(&batch, "connives"), "the creature still connived");
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn issue_303_mob_lookout_makes_its_target_connive() {
    let mut e = engine(303_004, &[], &[]);
    let bear = ready_creature(&mut e, 0, "grizzly_bears");
    let drawn = put_on_top(&mut e, 0, "storm_crow");
    inject_card_into_hand(&mut e, 0, "mob_lookout");
    give_mana(&mut e, 0, lots_of_mana());
    let slot = hand_index_for_card(&e, 0, "mob_lookout");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mob Lookout");
    pass_both_players(&mut e);
    let lookout = battlefield_object_for_card(&e, 0, "mob_lookout");
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(
                tricerules_proto::ruled::v1::ChooseTriggerTarget {
                    decline: false,
                    selected_modes: Vec::new(),
                    targets: target_object(bear),
                },
            )),
        },
    )
    .expect("target a creature you control");
    resolve_top(&mut e);
    expect_discard_prompt(&e, 1);
    discard(&mut e, vec![drawn]);
    assert_eq!(plus_one(&e, bear), 1, "the target connived");
    assert_eq!(body(&e, bear), (Some(3), Some(3)));
    assert_eq!(plus_one(&e, lookout), 0);
    assert_eq!(body(&e, lookout), (Some(0), Some(3)), "printed 0/3");
}

#[test]
fn issue_303_mob_lookout_cannot_target_an_opponents_creature() {
    let mut e = engine(303_005, &[], &[]);
    let theirs = ready_creature(&mut e, 1, "grizzly_bears");
    let mine = ready_creature(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "mob_lookout");
    give_mana(&mut e, 0, lots_of_mana());
    let slot = hand_index_for_card(&e, 0, "mob_lookout");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Mob Lookout");
    pass_both_players(&mut e);
    let choose = |target| RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(
            tricerules_proto::ruled::v1::ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: target_object(target),
            },
        )),
    };
    e.apply_scenario_command(0, &choose(theirs))
        .expect_err("an opponent's creature is not a legal target");
    e.apply_scenario_command(0, &choose(mine))
        .expect("your own creature is legal");
}

#[test]
fn issue_303_hypnotic_grifter_connives_for_three_generic() {
    let mut e = engine(303_006, &[], &[]);
    let grifter = ready_creature(&mut e, 0, "hypnotic_grifter");
    assert_eq!(body(&e, grifter), (Some(1), Some(2)));
    let drawn = put_on_top(&mut e, 0, "storm_crow");
    apply_ability(&mut e, 0, grifter, 0, vec![]).expect_err("{3} is required");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, grifter, 0, vec![]).expect("activate for {3}");
    assert!(
        !e.state.objects[&grifter].tapped,
        "the ability has no tap cost"
    );
    resolve_top(&mut e);
    expect_discard_prompt(&e, 1);
    discard(&mut e, vec![drawn]);
    assert_eq!(plus_one(&e, grifter), 1);
    assert_eq!(body(&e, grifter), (Some(2), Some(3)));
}

/// From main phase 1, move to declare attackers and attack with `attacker` alone.
fn attack_with(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
}

#[test]
fn issue_303_attack_connivers_connive_when_they_attack() {
    for (index, (id, printed, keyword)) in [
        ("atlantean_skirmisher", (1, 2), None),
        ("doc_ocks_henchmen", (2, 1), Some(Keyword::Flash)),
        ("scurrilous_sentry", (2, 3), Some(Keyword::Menace)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(303_200 + index as u64, &[], &[]);
        let attacker = ready_creature(&mut e, 0, id);
        let drawn = put_on_top(&mut e, 0, "storm_crow");
        attack_with(&mut e, attacker);
        assert_eq!(e.state.stack.len(), 1, "{id}: one attack trigger");
        resolve_top(&mut e);
        expect_discard_prompt(&e, 1);
        discard(&mut e, vec![drawn]);
        assert_eq!(plus_one(&e, attacker), 1, "{id}");
        assert_eq!(
            body(&e, attacker),
            (Some(printed.0 + 1), Some(printed.1 + 1)),
            "{id}"
        );
        if let Some(keyword) = keyword {
            assert!(e.effective_has_keyword(attacker, keyword), "{id}");
        }
    }
}

#[test]
fn issue_303_entry_only_connivers_do_not_connive_on_attack() {
    let mut e = engine(303_210, &[], &[]);
    let recruit = ready_creature(&mut e, 0, "red_room_recruit");
    attack_with(&mut e, recruit);
    assert!(e.state.stack.is_empty(), "no attack trigger");
}

#[test]
fn issue_303_scurrilous_sentry_connives_on_entry_and_again_on_attack() {
    let mut e = engine(303_211, &[], &[]);
    let first = put_on_top(&mut e, 0, "storm_crow");
    let sentry = cast_creature(&mut e, "scurrilous_sentry");
    resolve_top(&mut e);
    discard(&mut e, vec![first]);
    assert_eq!(plus_one(&e, sentry), 1);
    // Summoning sickness ends on the controller's next turn; clear it directly instead.
    e.state.objects.get_mut(&sentry).unwrap().summoning_sick = false;
    let second = put_on_top(&mut e, 0, "storm_crow");
    attack_with(&mut e, sentry);
    resolve_top(&mut e);
    discard(&mut e, vec![second]);
    assert_eq!(plus_one(&e, sentry), 2);
    assert_eq!(body(&e, sentry), (Some(4), Some(5)));
}

fn spymasters_vault(e: &mut GameEngine) -> u32 {
    inject_permanent_on_battlefield(e, 0, "spymasters_vault")
}

#[test]
fn issue_303_spymasters_vault_connives_x_for_creatures_that_died_this_turn() {
    let mut e = engine(303_300, &[], &[]);
    let vault = spymasters_vault(&mut e);
    let bear = ready_creature(&mut e, 0, "grizzly_bears");
    e.state.turn_history.current.creatures_died = 2;
    let land = put_on_top(&mut e, 0, "island");
    let nonland = put_on_top(&mut e, 0, "storm_crow");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, vault, 1, target_object(bear)).expect("activate the vault");
    assert!(e.state.objects[&vault].tapped, "{{B}}, {{T}}");
    let hand_before = e.state.players[0].hand.len();
    resolve_top(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 2,
        "X = 2 draws"
    );
    assert_eq!(e.state.objects[&land].zone, Zone::Hand);
    assert_eq!(e.state.objects[&nonland].zone, Zone::Hand);
    expect_discard_prompt(&e, 2);
    let batch = discard(&mut e, vec![land, nonland]);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(
        plus_one(&e, bear),
        1,
        "one counter per nonland card discarded"
    );
    assert_eq!(body(&e, bear), (Some(3), Some(3)));
    assert!(logged(&batch, "connives 2"));
}

#[test]
fn issue_303_spymasters_vault_connive_zero_does_nothing() {
    let mut e = engine(303_301, &[], &[]);
    let vault = spymasters_vault(&mut e);
    let bear = ready_creature(&mut e, 0, "grizzly_bears");
    assert_eq!(e.state.turn_history.current.creatures_died, 0);
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, vault, 1, target_object(bear)).expect("activate the vault");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let batch = resolve_top(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before, "no draw");
    assert_eq!(e.state.players[0].library.len(), library_before);
    assert!(e.state.pending_resolution.is_none(), "no discard");
    assert_eq!(plus_one(&e, bear), 0);
    assert!(!logged(&batch, "connives"), "CR 701.50e: no connive event");
}

#[test]
fn issue_303_spymasters_vault_taps_for_black_and_checks_for_a_swamp_as_it_enters() {
    let mut e = engine(303_302, &["spymasters_vault", "spymasters_vault"], &[]);
    let vault = spymasters_vault(&mut e);
    let pool_before = e.state.players[0].mana_pool.total().black;
    apply_ability(&mut e, 0, vault, 0, vec![]).expect("{T}: Add {B}");
    assert_eq!(e.state.players[0].mana_pool.total().black, pool_before + 1);
    assert!(
        e.state.stack.is_empty(),
        "a mana ability does not use the stack"
    );

    for with_swamp in [false, true] {
        let mut e = engine(303_303 + u64::from(with_swamp), &["spymasters_vault"], &[]);
        if with_swamp {
            inject_permanent_on_battlefield(&mut e, 0, "swamp");
        }
        ensure_card_in_hand(&mut e, 0, "spymasters_vault");
        let slot = hand_index_for_card(&e, 0, "spymasters_vault");
        e.apply_scenario_command(0, &play_land(slot))
            .expect("play Spymaster's Vault");
        let played = battlefield_object_for_card(&e, 0, "spymasters_vault");
        assert_eq!(
            e.state.objects[&played].tapped, !with_swamp,
            "enters tapped unless you control a Swamp"
        );
    }
}

#[test]
fn issue_303_aim_scientists_basic_landcycling_from_hand() {
    let mut e = engine(303_400, &[], &[]);
    let source = inject_card_into_hand(&mut e, 0, "a.i.m._scientists");
    let plains = put_on_top(&mut e, 0, "plains");
    let command = |e: &GameEngine| RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index: 0,
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command(&e))
        .expect_err("basic landcycling costs {2}");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &command(&e))
        .expect("basic landcycling");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    let search = resolve_top(&mut e);
    let choice = find_resolution_choice(&search).expect("private library search");
    assert!(choice.candidate_object_ids.contains(&plains));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![plains]))
        .expect("take the basic land");
    assert_eq!(e.state.objects[&plains].zone, Zone::Hand);
}

#[test]
fn issue_303_library_of_leng_hidden_discard_still_counts_as_nonland() {
    let mut e = engine(303_500, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "library_of_leng");
    let drawn = put_on_top(&mut e, 0, "storm_crow");
    let recruit = cast_creature(&mut e, "red_room_recruit");
    resolve_top(&mut e);
    expect_discard_prompt(&e, 1);
    discard(&mut e, vec![drawn]);
    let replacement = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Library of Leng destination choice parks the discard");
    assert_eq!(
        replacement.presentation.choice_kind,
        ChoiceKind::PrivateReplacement
    );
    assert_eq!(
        plus_one(&e, recruit),
        0,
        "no counter before the discard commits"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![1]))
        .expect("discard to the top of the library");
    assert_eq!(e.state.objects[&drawn].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.front(), Some(&drawn));
    assert_eq!(plus_one(&e, recruit), 1, "a nonland card was discarded");
    assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
}

#[test]
fn issue_303_counter_replacements_order_the_connive_counter_then_resolution_finishes() {
    for (scales_first, expected) in [(true, 4), (false, 3)] {
        let mut e = engine(303_600 + u64::from(scales_first), &[], &[]);
        inject_permanent_on_battlefield(&mut e, 0, "hardened_scales");
        inject_creature_on_battlefield(&mut e, 0, "corpsejack_menace");
        let drawn = put_on_top(&mut e, 0, "storm_crow");
        let recruit = cast_creature(&mut e, "red_room_recruit");
        resolve_top(&mut e);
        let batch = discard(&mut e, vec![drawn]);
        let choice = find_resolution_choice(&batch).expect("two replacements need an order");
        assert_eq!(choice.replacement_options.len(), 2);
        assert!(!logged(&batch, "connives"), "connive is not complete yet");
        let summary = if scales_first {
            "Hardened Scales adds one +1/+1 counter"
        } else {
            "Corpsejack Menace doubles +1/+1 counters"
        };
        let option = choice
            .replacement_options
            .iter()
            .find(|option| option.effect_summary.contains(summary))
            .expect("replacement offer");
        let done = e
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                        resolution_prompt_id: choice.resolution_prompt_id,
                        chosen_object_ids: vec![option.application_id],
                        ..Default::default()
                    })),
                },
            )
            .expect("order the replacements");
        assert_eq!(plus_one(&e, recruit), expected);
        assert!(
            logged(&done, "connives"),
            "connive completes after the counters"
        );
        assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
    }
}

#[test]
fn issue_303_a_draw_replacement_prompt_parks_connive_before_its_discard() {
    let mut e = engine(303_700, &["abundance"], &[]);
    move_ready_to_battlefield(&mut e, 0, "abundance");
    let drawn = put_on_top(&mut e, 0, "storm_crow");
    let recruit = cast_creature(&mut e, "red_room_recruit");
    let batch = resolve_top(&mut e);
    let replacement = find_resolution_choice(&batch).expect("Abundance offers its replacement");
    assert_eq!(replacement.choice_kind(), ChoiceKind::ResolutionBranch);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Library, "not drawn yet");
    // Decline the replacement and draw normally.
    let labels = replacement
        .resolution_branches
        .iter()
        .map(|branch| (branch.branch_index, branch.label.clone()))
        .collect::<Vec<_>>();
    let declined = labels
        .iter()
        .find(|(_, label)| label == "Draw normally")
        .map(|(index, _)| *index)
        .unwrap_or_else(|| panic!("an ordinary-draw branch: {labels:?}"));
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                resolution_prompt_id: 0,
                decision: ResolutionChoiceDecision::SelectBranch as i32,
                selected_branch_index: declined,
                ..Default::default()
            })),
        },
    )
    .expect("draw normally");
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand);
    expect_discard_prompt(&e, 1);
    discard(&mut e, vec![drawn]);
    assert_eq!(plus_one(&e, recruit), 1);
    assert!(e.state.stack.is_empty());
}
