//! Actual-card scenarios for the queue-v135 three-family batch.
//!
//! * `q135-01-etb-mill`: Homarid Explorer, Returned Centaur, Wall of Lost Thoughts;
//! * `q135-02-etb-proliferate`: Bloom Hulk, Huatli's Raptor, Kiora's Dambreaker;
//! * `q135-03-etb-bounce`: Keymaster Rogue, Shrieking Drake, Storm Sculptor, Whitemane Lion.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1d/608.2c-d (resolution choices, not targets), 603.6a (enters triggers), 701.17a-b
//! (mill), 701.34 (proliferate), 702.3 (defender), 702.8a (flash), 702.9a-b (flying),
//! 702.20 (vigilance) and 509.1b (unblockable).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    BlockPair, ChoiceKind, ChooseTriggerTarget, RuledCommand, SubmitResolutionChoice,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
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

fn choose_player_target(pid: i32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_player(pid),
        })),
    }
}

fn choose_permanent(object_id: u32) -> RuledCommand {
    submit_resolution_choice(vec![object_id])
}

fn choose_proliferate(objects: Vec<u32>, players: Vec<i32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_object_ids: objects,
            chosen_player_ids: players,
            ..Default::default()
        })),
    }
}

fn put_ready(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    move_ready_to_battlefield(e, player, card_id)
}

fn place_top(e: &mut GameEngine, player: usize, ids: &[&str]) -> Vec<u32> {
    let objects: Vec<_> = ids
        .iter()
        .map(|id| inject_library_card(e, player, id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object| !objects.contains(object));
    for &object in objects.iter().rev() {
        e.state.players[player].library.push_front(object);
    }
    objects
}

fn plus_one_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object].counter_count(CounterKind::PlusOnePlusOne)
}

fn advance_to_main1_for(e: &mut GameEngine, player: i32) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..200 {
        if e.state.turn_instance > starting_turn
            && e.state.turn_step == TurnStep::Main1
            && e.state.active_player_id() == player
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority_player = e.state.priority_player_id();
        e.apply_scenario_command(priority_player, &pass())
            .expect("pass toward the requested main phase");
    }
    panic!("game did not reach player {player}'s next main phase");
}

fn drive_to_choice(e: &mut GameEngine) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..60 {
        answer_trigger_order_in_engine_order(e);
        let player = e.state.priority_player_id();
        let batch = semantic::accepted(e, player, &pass());
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
    }
    panic!("resolution never parked on a choice");
}

// ── 01 enters-the-battlefield mill ───────────────────────────────────────

#[test]
fn q135_etb_mill_homarid_explorer_mills_the_chosen_player_four() {
    let mut e = engine(135_010_001, &[], &["grizzly_bears"]);
    let top = place_top(
        &mut e,
        1,
        &["forest", "island", "mountain", "swamp", "storm_crow"],
    );
    let library_before = e.state.players[1].library.len();
    let controller_library_before = e.state.players[0].library.len();
    let explorer = put_ready(&mut e, 0, "homarid_explorer");
    e.apply_scenario_command(0, &choose_player_target(1))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].library.len(),
        library_before - 4,
        "exactly four cards leave the target's library"
    );
    for object in &top[..4] {
        assert_eq!(
            e.state.objects[object].zone,
            Zone::Graveyard,
            "the top four cards are milled"
        );
    }
    assert_eq!(
        e.state.objects[&top[4]].zone,
        Zone::Library,
        "the fifth card stays in the library"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        controller_library_before,
        "the controller's library is untouched"
    );
    assert_eq!(
        (e.effective_power(explorer), e.effective_toughness(explorer)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert!(e.state.pending_resolution.is_none(), "no further choice");

    // CR 701.17b: a short library mills every remaining card.
    let mut short = engine(135_010_002, &[], &[]);
    let first = inject_library_card(&mut short, 1, "forest");
    let second = inject_library_card(&mut short, 1, "island");
    short.state.players[1].library.clear();
    short.state.players[1].library.push_back(first);
    short.state.players[1].library.push_back(second);
    put_ready(&mut short, 0, "homarid_explorer");
    short
        .apply_scenario_command(0, &choose_player_target(1))
        .expect("target the short library");
    resolve_entire_stack_two_player(&mut short);
    assert!(short.state.players[1].library.is_empty());
    assert_eq!(short.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(short.state.objects[&second].zone, Zone::Graveyard);
}

#[test]
fn q135_etb_mill_returned_centaur_can_mill_its_controller() {
    let mut e = engine(135_011_001, &[], &["grizzly_bears"]);
    let top = place_top(
        &mut e,
        0,
        &["island", "mountain", "swamp", "forest", "storm_crow"],
    );
    let library_before = e.state.players[0].library.len();
    let opponent_library_before = e.state.players[1].library.len();
    put_ready(&mut e, 0, "returned_centaur");
    e.apply_scenario_command(0, &choose_player_target(0))
        .expect("target the controller");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].library.len(), library_before - 4);
    for object in &top[..4] {
        assert_eq!(e.state.objects[object].zone, Zone::Graveyard);
    }
    assert_eq!(e.state.objects[&top[4]].zone, Zone::Library);
    assert_eq!(e.state.players[1].library.len(), opponent_library_before);
}

#[test]
fn q135_etb_mill_wall_of_lost_thoughts_defends_and_mills_four() {
    let mut e = engine(135_012_001, &[], &["grizzly_bears"]);
    let top = place_top(
        &mut e,
        1,
        &["forest", "island", "mountain", "swamp", "storm_crow"],
    );
    let wall = put_ready(&mut e, 0, "wall_of_lost_thoughts");
    assert!(
        e.effective_has_keyword(wall, Keyword::Defender),
        "printed Defender is effective"
    );
    e.apply_scenario_command(0, &choose_player_target(1))
        .expect("target the opponent");
    resolve_entire_stack_two_player(&mut e);
    for object in &top[..4] {
        assert_eq!(e.state.objects[object].zone, Zone::Graveyard);
    }
    assert_eq!(
        (e.effective_power(wall), e.effective_toughness(wall)),
        (Some(0), Some(4)),
        "printed 0/4 body"
    );
}

// ── 02 enters-the-battlefield proliferate ────────────────────────────────

#[test]
fn q135_etb_proliferate_bloom_hulk_adds_one_counter_of_each_kind() {
    let mut e = engine(135_020_001, &[], &["grizzly_bears"]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&bear)
        .expect("bear")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    e.state
        .objects
        .get_mut(&bear)
        .expect("bear")
        .set_counter(CounterKind::Stun, 1);
    let hulk = put_ready(&mut e, 0, "bloom_hulk");
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::Proliferate);
    assert_eq!(choice.deciding_player_id, 0, "the controller chooses");
    assert!(
        choice.candidate_object_ids.contains(&bear),
        "the counter-bearing creature is a legal choice"
    );
    e.apply_scenario_command(0, &choose_proliferate(vec![bear], vec![]))
        .expect("proliferate the bear");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(plus_one_counters(&e, bear), 2, "one more +1/+1 counter");
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::Stun),
        2,
        "one more counter of the other existing kind"
    );
    assert_eq!(
        plus_one_counters(&e, hulk),
        0,
        "no counter without a choice"
    );
    assert_eq!(
        (e.effective_power(hulk), e.effective_toughness(hulk)),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );
}

#[test]
fn q135_etb_proliferate_huatli_s_raptor_keeps_vigilance_and_allows_zero() {
    let mut e = engine(135_021_001, &[], &["grizzly_bears"]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&bear)
        .expect("bear")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    let raptor = put_ready(&mut e, 0, "huatlis_raptor");
    assert!(
        e.effective_has_keyword(raptor, Keyword::Vigilance),
        "printed vigilance is effective"
    );
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::Proliferate);
    e.apply_scenario_command(0, &choose_proliferate(vec![], vec![]))
        .expect("proliferate with zero choices");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, bear),
        1,
        "zero choices add no counter"
    );
    assert_eq!(plus_one_counters(&e, raptor), 0);
    assert_eq!(
        (e.effective_power(raptor), e.effective_toughness(raptor)),
        (Some(2), Some(3)),
        "printed 2/3 body"
    );
}

#[test]
fn q135_etb_proliferate_kiora_s_dambreaker_can_grow_a_player_counter() {
    let mut e = engine(135_022_001, &[], &["grizzly_bears"]);
    e.state.players[0].counters.insert(CounterKind::Poison, 1);
    let drake = put_ready(&mut e, 0, "kioras_dambreaker");
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::Proliferate);
    e.apply_scenario_command(0, &choose_proliferate(vec![], vec![0]))
        .expect("proliferate the controller's poison counter");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0]
            .counters
            .get(&CounterKind::Poison)
            .copied(),
        Some(2),
        "the chosen player gets one more counter of a kind it has"
    );
    assert_eq!(
        (e.effective_power(drake), e.effective_toughness(drake)),
        (Some(5), Some(6)),
        "printed 5/6 body"
    );
}

// ── 03 enters-the-battlefield bounce ─────────────────────────────────────

#[test]
fn q135_etb_bounce_keymaster_rogue_returns_a_chosen_creature() {
    let mut e = engine(135_030_001, &[], &["grizzly_bears"]);
    let ally = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let rogue = put_ready(&mut e, 0, "keymaster_rogue");
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
    assert_eq!(choice.deciding_player_id, 0);
    assert!(choice.candidate_object_ids.contains(&ally));
    assert!(choice.candidate_object_ids.contains(&rogue));
    assert!(
        !choice.candidate_object_ids.contains(&enemy),
        "an opponent's creature is never a legal choice"
    );
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .is_err(),
        "the mandatory 1..1 choice rejects an empty selection"
    );
    e.apply_scenario_command(0, &choose_permanent(ally))
        .expect("return the chosen own creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&ally].zone, Zone::Hand);
    assert_eq!(e.state.objects[&rogue].zone, Zone::Battlefield);
    assert!(e.state.players[0].hand.contains(&ally));
    assert_eq!(
        (e.effective_power(rogue), e.effective_toughness(rogue)),
        (Some(3), Some(2)),
        "printed 3/2 body"
    );
}

fn resolve_single_choice_return(e: &mut GameEngine) -> Option<Vec<u32>> {
    let mut seen = None;
    for _ in 0..40 {
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        let player = e.state.priority_player_id();
        let batch = semantic::accepted(e, player, &pass());
        if let Some(choice) = find_resolution_choice(&batch) {
            assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
            assert_eq!(choice.deciding_player_id, 0);
            seen = Some(choice.candidate_object_ids.clone());
            let pick = choice.candidate_object_ids[0];
            e.apply_scenario_command(0, &choose_permanent(pick))
                .expect("return the only legal creature");
        }
    }
    resolve_entire_stack_two_player(e);
    seen
}

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: &[u32]) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare attackers");
    pass_both_players(e);
}

#[test]
fn q135_etb_bounce_unblockable_statics_reject_blockers() {
    for (index, id) in ["keymaster_rogue", "storm_sculptor"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(135_034_000 + index as u64, &[], &["grizzly_bears"]);
        let ally = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let source = put_ready(&mut e, 0, id);
        let choice = drive_to_choice(&mut e);
        assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
        assert!(choice.candidate_object_ids.contains(&ally));
        assert!(choice.candidate_object_ids.contains(&source));
        e.apply_scenario_command(0, &choose_permanent(ally))
            .expect("return the ally, keeping the unblockable source");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&ally].zone, Zone::Hand);

        let ordinary = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        attack_and_reach_blockers(&mut e, &[source, ordinary]);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == source),
            "{id}: no legal blocker is offered for the restricted source"
        );
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == ordinary && pair.blocker_id == blocker),
            "{id}: an ordinary attacker is still blockable"
        );
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: source,
                    blocker_id: blocker,
                }]),
            )
            .is_err(),
            "{id}: the engine rejects the forbidden block"
        );
    }
}

#[test]
fn q135_etb_bounce_shrieking_drake_returns_itself_when_alone() {
    let mut e = engine(135_031_001, &[], &[]);
    let drake = put_ready(&mut e, 0, "shrieking_drake");
    assert!(
        e.effective_has_keyword(drake, Keyword::Flying),
        "printed flying is effective"
    );
    let choices = resolve_single_choice_return(&mut e);
    if let Some(candidates) = choices {
        assert_eq!(
            candidates,
            vec![drake],
            "the source is the only legal creature you control"
        );
    }
    assert_eq!(e.state.objects[&drake].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&drake));
}

#[test]
fn q135_etb_bounce_storm_sculptor_returns_itself_without_targeting() {
    let mut e = engine(135_032_001, &[], &[]);
    let sculptor = put_ready(&mut e, 0, "storm_sculptor");
    let choices = resolve_single_choice_return(&mut e);
    if let Some(candidates) = choices {
        assert_eq!(
            candidates,
            vec![sculptor],
            "the choice is a resolution choice, not a target"
        );
    }
    assert_eq!(e.state.objects[&sculptor].zone, Zone::Hand);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q135_etb_bounce_whitemane_lion_flashes_in_and_returns_itself() {
    let mut e = engine(135_033_001, &[], &["grizzly_bears"]);
    inject_card_into_hand(&mut e, 0, "whitemane_lion");
    advance_to_main1_for(&mut e, 1);
    let priority = e.state.priority_player_id();
    e.apply_scenario_command(priority, &pass())
        .expect("pass priority to the nonactive player");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "whitemane_lion");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("Flash allows the Lion during the opponent's main phase");
    pass_both_players(&mut e);
    let lion = battlefield_object_for_card(&e, 0, "whitemane_lion");
    assert!(
        e.effective_has_keyword(lion, Keyword::Flash),
        "printed flash is effective"
    );
    let choices = resolve_single_choice_return(&mut e);
    if let Some(candidates) = choices {
        assert_eq!(candidates, vec![lion]);
    }
    assert_eq!(e.state.objects[&lion].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&lion));
}
