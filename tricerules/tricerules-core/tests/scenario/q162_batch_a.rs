//! Actual-card scenarios for the queue-v162 cohorts.
//!
//! * `q162-01-token-doubling`: Adrix and Nev, Twincasters; Exalted Sunborn; Bard, King of Dale.
//! * `q162-02-dies-return-grant`: Supernatural Stamina, Undying Malice, Feign Death,
//!   Infuse with Vitality, Pain 101.
//! * `q162-03-library-reorder`: Inkfathom Divers, Sage of Epityr, Aven Fateshaper, Crystal Seer,
//!   Halimar Depths, Gilt-Leaf Seer, Index, Discombobulate.
//!
//! Every expected value comes from the pinned printed Oracle text or the Comprehensive Rules.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Evasion;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastMethod, CastSpell, ChoiceKind, ResolutionChoiceDecision, ResolutionChoiceRequired,
    RuledCommand, RuledEventBatch, TargetRef,
};

fn target(object_id: u32) -> Vec<TargetRef> {
    target_object(object_id)
}

fn target_player_id(player_id: i32) -> Vec<TargetRef> {
    target_player(player_id)
}

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("island", ours), deck_with("forest", theirs)]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(engine: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let plain = engine.state.players[0].mana_pool.unrestricted();
    (
        plain.white,
        plain.blue,
        plain.black,
        plain.red,
        plain.green,
        plain.colorless,
    )
}

fn resolve_to_choice(
    engine: &mut GameEngine,
    mut batch: RuledEventBatch,
) -> ResolutionChoiceRequired {
    for _ in 0..12 {
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
        batch = pass_both_players_with_batch(engine);
    }
    panic!("resolution choice never parked");
}

fn play_land_from_hand(engine: &mut GameEngine, player: i32, card_id: &str) -> u32 {
    let oid = inject_card_into_hand(engine, player as usize, card_id);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &play_land(slot))
        .unwrap_or_else(|error| panic!("play {card_id}: {error:?}"));
    assert_eq!(
        engine.state.objects[&oid].zone,
        Zone::Battlefield,
        "{card_id}: land entered battlefield"
    );
    oid
}

fn cast_from_hand(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    gift: ManaGift,
    targets: Vec<TargetRef>,
) {
    inject_card_into_hand(engine, player as usize, card_id);
    give_mana(engine, player, gift);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
}

fn seat_library_top(engine: &mut GameEngine, player: usize, cards: &[&str]) -> Vec<u32> {
    engine.state.players[player].library.clear();
    let ids: Vec<u32> = cards
        .iter()
        .map(|card| inject_library_card(engine, player, card))
        .collect();
    engine.state.players[player]
        .library
        .retain(|object| !ids.contains(object));
    for id in ids.iter().rev() {
        engine.state.players[player].library.push_front(*id);
    }
    ids
}

fn cast_etb_look_and_park(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    gift: ManaGift,
) -> ResolutionChoiceRequired {
    cast_from_hand(engine, player, card_id, gift, vec![]);
    for _ in 0..6 {
        let batch = pass_both_players_with_batch(engine);
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
    }
    panic!("{card_id}: ETB look choice never parked");
}

fn finish_look_choice(
    engine: &mut GameEngine,
    expected_candidates: &[u32],
    count: u32,
    submission: Vec<u32>,
) -> ResolutionChoiceRequired {
    let choice = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("library look pending");
    assert_eq!(
        choice.presentation.choice_kind,
        ChoiceKind::LibraryLook,
        "private library look uses the LibraryLook choice kind"
    );
    assert_eq!(choice.deciding_player, 0);
    assert_eq!((choice.presentation.min, choice.presentation.max), (0, 0));
    assert_eq!(choice.presentation.candidates, expected_candidates);
    let batch = engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep every looked-at card on top");
    let ordering = find_resolution_choice(&batch).expect("ordered top choice");
    assert_eq!(ordering.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!((ordering.min, ordering.max), (count, count));
    assert!(ordering.ordered, "top order choice must be ordered");
    assert_eq!(ordering.candidate_object_ids, expected_candidates);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(submission))
        .expect("submit top-library order");
    assert!(engine.state.pending_resolution.is_none());
    ordering
}

// ── Simplest canaries ──────────────────────────────────────────────────────

#[test]
fn q162_canary_simplest_adrix_and_nev_ward_and_doubles_created_tokens() {
    let mut engine = game(162_010_001, &[], &["murder"]);
    cast_from_hand(
        &mut engine,
        0,
        "adrix_and_nev,_twincasters",
        mana(0, 1, 0, 0, 1, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let adrix = battlefield_object_for_card(&engine, 0, "adrix_and_nev,_twincasters");
    assert_eq!(
        (
            engine.effective_power(adrix),
            engine.effective_toughness(adrix)
        ),
        (Some(2), Some(2)),
        "Adrix and Nev is a 2/2"
    );
    assert_eq!(
        engine.characteristics(adrix).unwrap().mana_value,
        4,
        "{{2}}{{G}}{{U}} has mana value 4"
    );

    // Ward {2}: an opponent's Murder targeting Adrix triggers Ward. Declining to pay {2}
    // counters the Murder and keeps Adrix on the battlefield.
    engine
        .apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    inject_card_into_hand(&mut engine, 1, "murder");
    give_mana(&mut engine, 1, mana(0, 0, 2, 0, 0, 1));
    let murder = hand_index_for_card(&engine, 1, "murder");
    engine
        .apply_scenario_command(1, &cast_spell(murder, target(adrix)))
        .expect("Murder may target Adrix and trigger Ward");
    pass_both_players(&mut engine);
    assert!(
        engine.state.pending_resolution.is_some(),
        "Ward {{2}} payment is offered to the spell's controller"
    );
    engine
        .apply_scenario_command(
            1,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline to pay Ward {{2}}");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&adrix].zone,
        Zone::Battlefield,
        "unpaid Ward kept Adrix on the battlefield"
    );
    assert!(
        engine.state.players[1]
            .graveyard
            .iter()
            .any(|oid| engine.state.objects[oid].card_id == "murder"),
        "the unpaid Murder was countered into its owner's graveyard"
    );

    // One Raise the Alarm creates two Soldier tokens; Adrix doubles them to four.
    cast_from_hand(
        &mut engine,
        0,
        "raise_the_alarm",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let tokens = battlefield_token_oids(&engine, 0, "soldier_w_1_1");
    assert_eq!(tokens.len(), 4, "two created Soldiers double to four");
    assert!(tokens
        .iter()
        .all(|token| engine.state.objects[token].controller == 0));
    assert!(engine
        .state
        .objects
        .values()
        .filter(|object| object.id != adrix && object.zone == Zone::Battlefield)
        .all(|object| object.token_origin.is_some()));
}

#[test]
fn q162_canary_simplest_supernatural_stamina_pumps_and_returns_tapped() {
    let mut engine = game(162_020_001, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast_from_hand(
        &mut engine,
        0,
        "supernatural_stamina",
        mana(0, 0, 1, 0, 0, 0),
        target(bear),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(4), Some(2)),
        "Supernatural Stamina grants +2/+0 until end of turn"
    );

    let generation_before = engine
        .state
        .zone_change_generation
        .get(&bear)
        .copied()
        .unwrap_or(0);
    engine.state.objects.get_mut(&bear).expect("bear").damage = 2;
    engine
        .apply_scenario_command(0, &pass())
        .expect("lethal damage state-based action");
    assert_eq!(
        engine.state.stack.len(),
        1,
        "the granted dies trigger fires once"
    );
    resolve_entire_stack_two_player(&mut engine);

    let returned = engine.state.objects.get(&bear).expect("returned bear");
    assert_eq!(returned.zone, Zone::Battlefield);
    assert!(returned.tapped, "the creature returns tapped");
    assert_eq!(
        returned.controller, 0,
        "it returns under its owner's control"
    );
    assert_eq!(
        engine
            .state
            .zone_change_generation
            .get(&bear)
            .copied()
            .unwrap_or(0),
        generation_before + 2,
        "death and return are distinct zone changes"
    );
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(2), Some(2)),
        "the returned object is a new 2/2 Grizzly Bears"
    );
    assert_eq!(
        engine.state.players[0]
            .graveyard
            .iter()
            .filter(|oid| engine.state.objects[oid].card_id == "grizzly_bears")
            .count(),
        0,
        "the returned card is no longer in the graveyard"
    );
}

#[test]
fn q162_canary_simplest_sage_of_epityr_looks_privately_and_reorders_four() {
    let mut engine = game(162_030_001, &[], &[]);
    let top = seat_library_top(&mut engine, 0, &["island", "forest", "swamp", "mountain"]);
    let choice = cast_etb_look_and_park(&mut engine, 0, "sage_of_epityr", mana(0, 1, 0, 0, 0, 0));
    let sage = battlefield_object_for_card(&engine, 0, "sage_of_epityr");
    assert_eq!(
        (
            engine.effective_power(sage),
            engine.effective_toughness(sage)
        ),
        (Some(1), Some(1))
    );
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 0));
    assert_eq!(choice.candidate_object_ids, top);
    assert!(
        choice.public_reveal.is_none(),
        "the look is private, not a public reveal"
    );
    assert_eq!(engine.state.players[0].graveyard.len(), 0);

    finish_look_choice(&mut engine, &top, 4, vec![top[3], top[2], top[1], top[0]]);
    assert!(engine.state.stack.is_empty());
    assert_eq!(
        engine.state.players[0]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        top,
        "the submitted reverse order restores the original top order"
    );
    assert_eq!(engine.state.players[0].graveyard.len(), 0);
}

// ── Hardest canaries ───────────────────────────────────────────────────────

#[test]
fn q162_canary_hardest_exalted_sunborn_warps_exiles_and_doubles_tokens() {
    let mut engine = game(162_010_002, &[], &[]);
    let airborne = inject_card_into_hand(&mut engine, 0, "exalted_sunborn");
    give_mana(&mut engine, 0, mana(1, 0, 0, 0, 1, 0));
    let slot = hand_index_for_card(&engine, 0, "exalted_sunborn");
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(CastSpell {
                    source: Some(hand_cast_source(slot)),
                    cast_method: CastMethod::Warp as i32,
                    ..Default::default()
                })),
            },
        )
        .expect("cast Exalted Sunborn for its Warp {1}{W} cost");
    resolve_entire_stack_two_player(&mut engine);
    let source = battlefield_object_for_card(&engine, 0, "exalted_sunborn");
    assert_eq!(source, airborne);
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(4), Some(5)),
        "Exalted Sunborn is a 4/5"
    );
    assert!(engine.effective_has_keyword(source, Keyword::Flying));
    assert!(engine.effective_has_keyword(source, Keyword::Lifelink));
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().white,
        0,
        "the Warp cost {{1}}{{W}} was fully paid"
    );

    cast_from_hand(
        &mut engine,
        0,
        "raise_the_alarm",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        battlefield_token_oids(&engine, 0, "soldier_w_1_1").len(),
        4,
        "Exalted Sunborn doubles the two created Soldiers to four"
    );

    // CR 702.185: the Warp delayed trigger exiles the creature at the beginning of the next
    // end step and creates a later-turn cast permission from exile.
    engine.state.turn_step = TurnStep::Main2;
    pass_both_players(&mut engine);
    assert!(
        !engine.state.stack.is_empty(),
        "the Warp end-step trigger is on the stack"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&source].zone,
        Zone::Exile,
        "the warped creature is exiled at the beginning of the next end step"
    );
    let permission_id = engine
        .state
        .active_exile_play_permissions
        .iter()
        .find(|permission| permission.object_id == source)
        .expect("its owner receives the later-turn cast permission")
        .group_id;

    // On a later turn the owner may cast the exiled card normally from exile.
    engine.state.turn_instance += 1;
    engine.state.turn_step = TurnStep::Main1;
    engine.state.priority_idx = 0;
    grant_pool(&mut engine, 0);
    let generation = engine.state.zone_change_generation[&source];
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(CastSpell {
                    source: Some(exile_cast_source(source, generation)),
                    cast_method: CastMethod::Normal as i32,
                    casting_permission_id: Some(permission_id),
                    ..Default::default()
                })),
            },
        )
        .expect("recast Exalted Sunborn from exile on a later turn");
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        engine.state.active_exile_play_permissions.is_empty(),
        "the later-turn cast permission is consumed"
    );
    assert_eq!(
        engine.state.objects[&source].zone,
        Zone::Battlefield,
        "the recast creature stays on the battlefield"
    );
}

#[test]
fn q162_canary_hardest_infuse_with_vitality_grants_deathtouch_life_and_return() {
    let mut engine = game(162_020_002, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast_from_hand(
        &mut engine,
        0,
        "infuse_with_vitality",
        mana(0, 0, 1, 0, 1, 0),
        target(bear),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[0].life, 22,
        "You gain 2 life as Infuse with Vitality resolves"
    );
    assert!(engine.effective_has_keyword(bear, Keyword::Deathtouch));
    assert_eq!(
        (
            engine.effective_power(bear),
            engine.effective_toughness(bear)
        ),
        (Some(2), Some(2)),
        "Infuse with Vitality does not change power or toughness"
    );

    engine.state.objects.get_mut(&bear).expect("bear").damage = 2;
    engine
        .apply_scenario_command(0, &pass())
        .expect("lethal damage state-based action");
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);

    let returned = engine.state.objects.get(&bear).expect("returned bear");
    assert_eq!(returned.zone, Zone::Battlefield);
    assert!(returned.tapped);
    assert_eq!(returned.controller, 0);
    assert_eq!(
        engine.state.players[0].life, 22,
        "the life gain happens only when the spell resolves"
    );
    assert!(
        !engine.effective_has_keyword(bear, Keyword::Deathtouch),
        "the returned creature is a new object and loses the until-end-of-turn keyword grant"
    );
}

#[test]
fn q162_canary_hardest_aven_fateshaper_etb_and_activated_look_four() {
    let mut engine = game(162_030_002, &[], &[]);
    let first_top = seat_library_top(&mut engine, 0, &["island", "forest", "swamp", "mountain"]);
    let choice = cast_etb_look_and_park(&mut engine, 0, "aven_fateshaper", mana(0, 1, 0, 0, 0, 6));
    let aven = battlefield_object_for_card(&engine, 0, "aven_fateshaper");
    assert_eq!(
        (
            engine.effective_power(aven),
            engine.effective_toughness(aven)
        ),
        (Some(4), Some(5))
    );
    assert!(engine.effective_has_keyword(aven, Keyword::Flying));
    assert_eq!(choice.candidate_object_ids, first_top);
    finish_look_choice(
        &mut engine,
        &first_top,
        4,
        vec![first_top[3], first_top[2], first_top[1], first_top[0]],
    );

    // {4}{U}: look at the top four cards and put them back in any order — an activated,
    // non-mana ability that uses the same private LibraryPartition Look continuation.
    let second_top = seat_library_top(&mut engine, 0, &["plains", "island", "mountain", "swamp"]);
    give_mana(&mut engine, 0, mana(0, 1, 0, 0, 0, 4));
    let activation = activate_ability_for(&engine, aven, 0, vec![]);
    let mut batch = engine
        .apply_scenario_command(0, &activation)
        .expect("activate Aven Fateshaper's {4}{U} ability");
    let activated_choice = loop {
        if let Some(choice) = find_resolution_choice(&batch) {
            break choice;
        }
        batch = pass_both_players_with_batch(&mut engine);
    };
    assert_eq!(activated_choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(activated_choice.deciding_player_id, 0);
    assert_eq!((activated_choice.min, activated_choice.max), (0, 0));
    assert_eq!(activated_choice.candidate_object_ids, second_top);
    assert!(activated_choice.public_reveal.is_none());
    finish_look_choice(
        &mut engine,
        &second_top,
        4,
        vec![second_top[3], second_top[2], second_top[1], second_top[0]],
    );
    assert_eq!(
        engine.state.objects[&aven].zone,
        Zone::Battlefield,
        "the {{4}}{{U}} ability does not move its source"
    );
    assert!(
        !engine.state.objects[&aven].tapped,
        "the {{4}}{{U}} cost does not tap Aven Fateshaper"
    );
}

// ── Full cohort scenarios: token doubling ──────────────────────────────────

fn token_doubler_cases() -> [(&'static str, ManaGift, u32, u32, &'static [Keyword]); 3] {
    [
        (
            "adrix_and_nev,_twincasters",
            mana(0, 1, 0, 0, 1, 2),
            2,
            2,
            &[],
        ),
        (
            "exalted_sunborn",
            mana(2, 0, 0, 0, 0, 3),
            4,
            5,
            &[Keyword::Flying, Keyword::Lifelink],
        ),
        (
            "bard,_king_of_dale",
            mana(1, 1, 0, 0, 0, 4),
            3,
            5,
            &[Keyword::Reach, Keyword::Vigilance],
        ),
    ]
}

#[test]
fn q162_token_doubling_cards_cast_and_match_printed_characteristics() {
    for (index, (id, gift, power, toughness, keywords)) in
        token_doubler_cases().into_iter().enumerate()
    {
        let mut engine = game(162_011_000 + index as u64, &[], &[]);
        cast_from_hand(&mut engine, 0, id, gift, vec![]);
        assert_eq!(
            pool(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cost"
        );
        resolve_entire_stack_two_player(&mut engine);
        let source = battlefield_object_for_card(&engine, 0, id);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        for keyword in keywords {
            assert!(
                engine.effective_has_keyword(source, *keyword),
                "{id}: printed keyword {keyword:?}"
            );
        }
        let other_keywords = [
            Keyword::Flying,
            Keyword::Lifelink,
            Keyword::Reach,
            Keyword::Vigilance,
        ];
        for keyword in other_keywords {
            assert_eq!(
                engine.effective_has_keyword(source, keyword),
                keywords.contains(&keyword),
                "{id}: keyword {keyword:?} presence matches the printed line"
            );
        }
        assert!(engine.state.objects[&source].summoning_sick);
        assert_eq!(
            engine.characteristics(source).unwrap().mana_value,
            match id {
                "adrix_and_nev,_twincasters" => 4,
                "exalted_sunborn" => 5,
                "bard,_king_of_dale" => 6,
                _ => unreachable!(),
            },
            "{id}: printed mana value"
        );
    }
}

#[test]
fn q162_token_doubling_cards_double_only_their_controllers_created_tokens() {
    for (index, (id, _, _, _, _)) in token_doubler_cases().into_iter().enumerate() {
        let mut engine = game(162_012_000 + index as u64, &[], &[]);
        inject_permanent_on_battlefield(&mut engine, 0, id);
        cast_from_hand(
            &mut engine,
            0,
            "raise_the_alarm",
            mana(1, 0, 0, 0, 0, 1),
            vec![],
        );
        resolve_entire_stack_two_player(&mut engine);
        let ours = battlefield_token_oids(&engine, 0, "soldier_w_1_1");
        assert_eq!(
            ours.len(),
            4,
            "{id}: controller's two tokens double to four"
        );

        engine
            .apply_scenario_command(0, &pass())
            .expect("pass priority to the opponent");
        cast_from_hand(
            &mut engine,
            1,
            "raise_the_alarm",
            mana(1, 0, 0, 0, 0, 1),
            vec![],
        );
        resolve_entire_stack_two_player(&mut engine);
        let theirs = battlefield_token_oids(&engine, 1, "soldier_w_1_1");
        assert_eq!(
            theirs.len(),
            2,
            "{id}: an opponent's tokens are not created under this controller"
        );
        assert_eq!(battlefield_token_oids(&engine, 0, "soldier_w_1_1").len(), 4);
        assert!(theirs
            .iter()
            .all(|token| engine.state.objects[token].controller == 1));
        assert!(ours
            .iter()
            .all(|token| engine.state.objects[token].controller == 0));
    }
}

#[test]
fn q162_token_doubling_cards_preserve_tapped_and_multi_kind_created_tokens() {
    for (index, (id, _, _, _, _)) in token_doubler_cases().into_iter().enumerate() {
        let mut tapped_engine = game(162_013_000 + index as u64, &[], &[]);
        inject_permanent_on_battlefield(&mut tapped_engine, 0, id);
        let moxite = inject_permanent_on_battlefield(&mut tapped_engine, 0, "melded_moxite");
        give_mana(&mut tapped_engine, 0, mana(0, 0, 0, 0, 0, 3));
        let activation = activate_ability_for(&tapped_engine, moxite, 0, vec![]);
        tapped_engine
            .apply_scenario_command(0, &activation)
            .expect("activate Melded Moxite");
        resolve_entire_stack_two_player(&mut tapped_engine);
        let robots = battlefield_token_oids(&tapped_engine, 0, "robot_c_2_2");
        assert_eq!(
            robots.len(),
            2,
            "{id}: one created Robot token doubles to two"
        );
        assert!(
            robots
                .iter()
                .all(|token| tapped_engine.state.objects[token].tapped),
            "{id}: doubled tokens keep the original tapped creation property"
        );

        let mut batch_engine = game(162_013_500 + index as u64, &[], &[]);
        inject_permanent_on_battlefield(&mut batch_engine, 0, id);
        let titan = inject_permanent_on_battlefield(&mut batch_engine, 0, "triplicate_titan");
        batch_engine
            .state
            .objects
            .get_mut(&titan)
            .expect("Triplicate Titan")
            .damage = 9;
        batch_engine
            .apply_scenario_command(0, &pass())
            .expect("lethal Titan damage state-based action");
        assert_eq!(batch_engine.state.stack.len(), 1);
        resolve_entire_stack_two_player(&mut batch_engine);
        for token_id in [
            "golem_c_3_3_flying",
            "golem_c_3_3_vigilance",
            "golem_c_3_3_trample",
        ] {
            assert_eq!(
                battlefield_token_oids(&batch_engine, 0, token_id).len(),
                2,
                "{id}: each created token kind doubles independently"
            );
        }
        assert_eq!(
            batch_engine
                .state
                .objects
                .values()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.token_origin.is_some()
                        && object.card_id.starts_with("golem_c_3_3")
                })
                .count(),
            6,
            "{id}: all six Golem tokens enter"
        );
    }
}

#[test]
fn q162_token_doubling_bard_draws_double_except_first_own_draw_step_draw() {
    let mut engine = game(162_014_001, &[], &[]);
    inject_permanent_on_battlefield(&mut engine, 0, "bard,_king_of_dale");
    for _ in 0..30 {
        inject_library_card(&mut engine, 0, "island");
    }

    let hand_before = engine.state.players[0].hand.len();
    cast_from_hand(&mut engine, 0, "divination", mana(0, 1, 0, 0, 0, 2), vec![]);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.players[0].hand.len(),
        hand_before + 4,
        "Divination's two draws are each replaced with two cards"
    );

    engine.state.turn_instance = 2;
    engine.state.turn_step = TurnStep::Upkeep;
    engine.state.priority_idx = 0;
    let hand_before_draw_step = engine.state.players[0].hand.len();
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.turn_step, TurnStep::Draw);
    assert_eq!(
        engine.state.players[0].hand.len(),
        hand_before_draw_step + 1,
        "the first card drawn in your own draw step is not doubled"
    );

    let brainstorm = inject_card_into_hand(&mut engine, 0, "brainstorm");
    give_mana(&mut engine, 0, mana(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&engine, 0, "brainstorm");
    let batch = engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Brainstorm during the draw step after its first draw");
    let hand_after_cast = engine.state.players[0].hand.len();
    let mut batch = batch;
    let choice = loop {
        if let Some(choice) = find_resolution_choice(&batch) {
            break choice;
        }
        batch = pass_both_players_with_batch(&mut engine);
    };
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!(
        engine.state.players[0].hand.len(),
        hand_after_cast + 6,
        "three later draws in the same draw step are each replaced with two"
    );
    engine
        .apply_scenario_command(
            0,
            &submit_resolution_choice(choice.candidate_object_ids[..2].to_vec()),
        )
        .expect("put two cards back on top for Brainstorm");
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.objects[&brainstorm].zone, Zone::Graveyard);
}

#[test]
fn q162_adrix_and_nev_ward_can_be_paid_to_let_the_spell_resolve() {
    let mut engine = game(162_010_003, &[], &["murder"]);
    cast_from_hand(
        &mut engine,
        0,
        "adrix_and_nev,_twincasters",
        mana(0, 1, 0, 0, 1, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let adrix = battlefield_object_for_card(&engine, 0, "adrix_and_nev,_twincasters");

    engine
        .apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    inject_card_into_hand(&mut engine, 1, "murder");
    give_mana(&mut engine, 1, mana(0, 0, 2, 0, 0, 1));
    let murder = hand_index_for_card(&engine, 1, "murder");
    engine
        .apply_scenario_command(1, &cast_spell(murder, target(adrix)))
        .expect("Murder targets Adrix and triggers Ward");
    pass_both_players(&mut engine);
    assert!(engine.state.pending_resolution.is_some());
    give_mana(&mut engine, 1, mana(0, 0, 0, 0, 0, 2));
    submit_mana_resolution_decision(&mut engine, 1, ResolutionChoiceDecision::PayMana)
        .expect("pay Ward {{2}}");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&adrix].zone,
        Zone::Graveyard,
        "paying Ward {{2}} lets Murder resolve and destroy Adrix and Nev"
    );
}

#[test]
fn q162_bard_doubles_amass_army_and_the_unchosen_zero_zero_army_dies() {
    let mut engine = game(162_014_002, &[], &[]);
    inject_permanent_on_battlefield(&mut engine, 0, "bard,_king_of_dale");
    cast_from_hand(
        &mut engine,
        0,
        "goblin-town_flunkies",
        mana(0, 0, 0, 1, 0, 1),
        vec![],
    );
    let mut batch = pass_both_players_with_batch(&mut engine);
    let choice = loop {
        if let Some(choice) = find_resolution_choice(&batch) {
            break choice;
        }
        batch = pass_both_players_with_batch(&mut engine);
    };
    assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (1, 1));
    assert_eq!(
        choice.candidate_object_ids.len(),
        2,
        "Amass creates two Goblin Army tokens under Bard's replacement"
    );
    let chosen = choice.candidate_object_ids[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![chosen]))
        .expect("choose one Army to receive the +1/+1 counter");
    resolve_entire_stack_two_player(&mut engine);
    let armies = battlefield_token_oids(&engine, 0, "goblin_army_b_0_0");
    assert_eq!(
        armies,
        vec![chosen],
        "the unchosen 0/0 Army is put into its owner's graveyard by state-based actions"
    );
    assert_eq!(
        engine.state.objects[&chosen].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "amass puts its counter on the chosen Army"
    );
    let characteristics = engine.characteristics(chosen).expect("chosen Army");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(1), Some(1))
    );
}

#[test]
fn q162_token_doubling_cards_double_attacking_tokens_and_keep_the_end_step_sacrifice() {
    for (index, (id, _, _, _, _)) in token_doubler_cases().into_iter().enumerate() {
        let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            162_015_000 + index as u64,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        inject_permanent_on_battlefield(&mut engine, 0, id);
        let packbeasts = inject_creature_on_battlefield(&mut engine, 0, "dalkovan_packbeasts");
        advance_to_declare_attackers(&mut engine);
        engine
            .apply_scenario_command(0, &declare_attackers(vec![packbeasts]))
            .expect("Dalkovan Packbeasts attacks and its trigger creates attacking Warrior tokens");
        resolve_entire_stack_two_player(&mut engine);
        let tokens = battlefield_token_oids(&engine, 0, "warrior_r_1_1");
        assert_eq!(
            tokens.len(),
            6,
            "{id}: the three created attacking Warriors double to six"
        );
        let combat = engine.state.combat.as_ref().expect("combat");
        assert!(
            tokens
                .iter()
                .all(|token| engine.state.objects[token].tapped),
            "{id}: doubled attacking tokens remain tapped"
        );
        assert!(
            tokens.iter().all(|token| combat.attacking.contains(token)),
            "{id}: doubled tokens enter attacking"
        );
        for _ in 0..12 {
            if engine.state.turn_step == TurnStep::EndStep {
                break;
            }
            engine
                .apply_scenario_command(0, &primitive_yield())
                .expect("advance toward the end step");
        }
        assert_eq!(engine.state.turn_step, TurnStep::EndStep);
        resolve_entire_stack_two_player(&mut engine);
        assert!(
            battlefield_token_oids(&engine, 0, "warrior_r_1_1").is_empty(),
            "{id}: the delayed next-end-step sacrifice removes all six tokens"
        );
    }
}

// ── Full cohort scenarios: dies-return grants ──────────────────────────────

struct ReturnGrantCase {
    id: &'static str,
    gift: ManaGift,
    power_bonus: u32,
    deathtouch: bool,
    life_gain: u32,
    returns_with_counter: bool,
}

fn return_grant_cases() -> [ReturnGrantCase; 5] {
    [
        ReturnGrantCase {
            id: "supernatural_stamina",
            gift: mana(0, 0, 1, 0, 0, 0),
            power_bonus: 2,
            deathtouch: false,
            life_gain: 0,
            returns_with_counter: false,
        },
        ReturnGrantCase {
            id: "undying_malice",
            gift: mana(0, 0, 1, 0, 0, 0),
            power_bonus: 0,
            deathtouch: false,
            life_gain: 0,
            returns_with_counter: true,
        },
        ReturnGrantCase {
            id: "feign_death",
            gift: mana(0, 0, 1, 0, 0, 0),
            power_bonus: 0,
            deathtouch: false,
            life_gain: 0,
            returns_with_counter: true,
        },
        ReturnGrantCase {
            id: "infuse_with_vitality",
            gift: mana(0, 0, 1, 0, 1, 0),
            power_bonus: 0,
            deathtouch: true,
            life_gain: 2,
            returns_with_counter: false,
        },
        ReturnGrantCase {
            id: "pain_101",
            gift: mana(0, 0, 1, 0, 0, 1),
            power_bonus: 0,
            deathtouch: true,
            life_gain: 0,
            returns_with_counter: false,
        },
    ]
}

#[test]
fn q162_dies_return_cards_apply_printed_bonuses_and_gain_life_once() {
    for (index, case) in return_grant_cases().into_iter().enumerate() {
        let mut engine = game(162_021_000 + index as u64, &[], &[]);
        let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let life_before = engine.state.players[0].life;
        cast_from_hand(&mut engine, 0, case.id, case.gift, target(bear));
        assert_eq!(
            pool(&engine),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.effective_power(bear),
            Some(2 + case.power_bonus),
            "{}: printed power bonus",
            case.id
        );
        assert_eq!(
            engine.effective_toughness(bear),
            Some(2),
            "{}: toughness unchanged",
            case.id
        );
        assert_eq!(
            engine.effective_has_keyword(bear, Keyword::Deathtouch),
            case.deathtouch,
            "{}: printed deathtouch grant",
            case.id
        );
        assert_eq!(
            engine.state.players[0].life,
            life_before + case.life_gain as i32,
            "{}: printed life gain",
            case.id
        );
        assert_eq!(count_card_id_in_graveyard(&engine, 0, case.id), 1);
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn q162_dies_return_cards_return_dead_creature_tapped_with_printed_counters_once() {
    for (index, case) in return_grant_cases().into_iter().enumerate() {
        let mut engine = game(162_022_000 + index as u64, &[], &[]);
        let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        cast_from_hand(&mut engine, 0, case.id, case.gift, target(bear));
        resolve_entire_stack_two_player(&mut engine);
        let generation_before = engine
            .state
            .zone_change_generation
            .get(&bear)
            .copied()
            .unwrap_or(0);
        engine.state.objects.get_mut(&bear).expect("bear").damage = 2;
        engine
            .apply_scenario_command(0, &pass())
            .expect("lethal damage state-based action");
        assert_eq!(
            engine.state.stack.len(),
            1,
            "{}: the granted dies trigger fires",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        let returned = engine.state.objects.get(&bear).expect("returned bear");
        assert_eq!(returned.zone, Zone::Battlefield, "{}", case.id);
        assert!(returned.tapped, "{}: returns tapped", case.id);
        assert_eq!(
            returned.controller, 0,
            "{}: returns under its owner's control",
            case.id
        );
        assert_eq!(
            engine
                .state
                .zone_change_generation
                .get(&bear)
                .copied()
                .unwrap_or(0),
            generation_before + 2,
            "{}: death and return are distinct zone changes",
            case.id
        );
        let counters = returned.counter_count(CounterKind::PlusOnePlusOne);
        assert_eq!(
            counters,
            u32::from(case.returns_with_counter),
            "{}: printed entry counter",
            case.id
        );
        assert_eq!(
            (
                engine.effective_power(bear),
                engine.effective_toughness(bear)
            ),
            if case.returns_with_counter {
                (Some(3), Some(3))
            } else {
                (Some(2), Some(2))
            },
            "{}: returned printed body plus counters",
            case.id
        );
        assert_eq!(
            count_card_id_in_graveyard(&engine, 0, "grizzly_bears"),
            0,
            "{}: the returned card left the graveyard",
            case.id
        );

        // The returned creature is a new object; the granted ability applies only once.
        engine
            .state
            .objects
            .get_mut(&bear)
            .expect("returned bear")
            .damage = 10;
        engine
            .apply_scenario_command(0, &pass())
            .expect("lethal damage to the returned bear");
        assert_eq!(
            engine.state.objects[&bear].zone,
            Zone::Graveyard,
            "{}: the returned creature dies normally",
            case.id
        );
        assert!(
            engine.state.stack.is_empty(),
            "{}: the granted trigger does not persist on the new object",
            case.id
        );
    }
}

#[test]
fn q162_dies_return_cards_return_opponents_creature_under_its_owners_control() {
    for (index, case) in return_grant_cases().into_iter().enumerate() {
        let mut engine = game(162_023_000 + index as u64, &[], &[]);
        let foreign_bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        cast_from_hand(&mut engine, 0, case.id, case.gift, target(foreign_bear));
        resolve_entire_stack_two_player(&mut engine);
        engine
            .state
            .objects
            .get_mut(&foreign_bear)
            .expect("foreign bear")
            .damage = 2;
        engine
            .apply_scenario_command(0, &pass())
            .expect("lethal damage state-based action");
        assert_eq!(engine.state.stack.len(), 1, "{}", case.id);
        resolve_entire_stack_two_player(&mut engine);
        let returned = engine
            .state
            .objects
            .get(&foreign_bear)
            .expect("returned foreign bear");
        assert_eq!(returned.zone, Zone::Battlefield, "{}", case.id);
        assert!(returned.tapped, "{}", case.id);
        assert_eq!(
            returned.controller, 1,
            "{}: returns under its owner's control, not the caster's",
            case.id
        );
        assert!(
            engine.state.players[1].battlefield.contains(&foreign_bear),
            "{}",
            case.id
        );
        assert!(
            !engine.state.players[0].battlefield.contains(&foreign_bear),
            "{}",
            case.id
        );
    }
}

#[test]
fn q162_dies_return_cards_reject_noncreature_and_fizzle_on_stale_target() {
    for (index, case) in return_grant_cases().into_iter().enumerate() {
        let mut engine = game(162_024_000 + index as u64, &[], &[]);
        let land = inject_permanent_on_battlefield(&mut engine, 0, "island");
        inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.gift);
        let slot = hand_index_for_card(&engine, 0, case.id);
        let hand_before = engine.state.players[0].hand.clone();
        let error = engine
            .apply_scenario_command(0, &cast_spell(slot, target(land)))
            .expect_err("a noncreature permanent is not a legal target");
        assert!(
            matches!(error, EngineError::Illegal(_)),
            "{}: noncreature target rejected: {error:?}",
            case.id
        );
        assert_eq!(
            engine.state.players[0].hand, hand_before,
            "{}: rejected cast leaves the card in hand",
            case.id
        );
        assert!(engine.state.stack.is_empty(), "{}", case.id);

        let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let life_before = engine.state.players[0].life;
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, target(bear)))
            .unwrap_or_else(|error| panic!("{}: cast at creature: {error:?}", case.id));
        move_permanent_to_graveyard(&mut engine, 0, bear);
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.players[0].life, life_before,
            "{}: a fizzled spell gains no life",
            case.id
        );
        assert_eq!(
            count_card_id_in_graveyard(&engine, 0, case.id),
            1,
            "{}: the fizzled instant is in its owner's graveyard",
            case.id
        );
        assert!(engine.state.stack.is_empty(), "{}", case.id);
        assert!(engine.state.pending_resolution.is_none(), "{}", case.id);
    }
}

#[test]
fn q162_dies_return_cards_expire_at_cleanup() {
    for (index, case) in return_grant_cases().into_iter().enumerate() {
        let mut engine = game(162_025_000 + index as u64, &[], &[]);
        let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        cast_from_hand(&mut engine, 0, case.id, case.gift, target(bear));
        resolve_entire_stack_two_player(&mut engine);
        end_active_turn(&mut engine, 0);
        engine.state.objects.get_mut(&bear).expect("bear").damage = 2;
        engine
            .apply_scenario_command(1, &pass())
            .expect("next-turn lethal damage state-based action");
        assert_eq!(
            engine.state.objects[&bear].zone,
            Zone::Graveyard,
            "{}: the until-end-of-turn grant expired",
            case.id
        );
        assert!(
            engine.state.stack.is_empty(),
            "{}: no dies trigger after cleanup",
            case.id
        );
    }
}

#[test]
fn q162_dies_return_cards_affect_only_the_targeted_creature() {
    for (index, case) in return_grant_cases().into_iter().enumerate() {
        let mut engine = game(162_027_000 + index as u64, &[], &[]);
        let targeted = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let bystander = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        cast_from_hand(&mut engine, 0, case.id, case.gift, target(targeted));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.effective_power(targeted),
            Some(2 + case.power_bonus),
            "{}: targeted creature receives the printed bonus",
            case.id
        );
        assert_eq!(
            engine.effective_has_keyword(targeted, Keyword::Deathtouch),
            case.deathtouch,
            "{}: targeted creature receives deathtouch only where printed",
            case.id
        );
        assert_eq!(
            engine.effective_power(bystander),
            Some(2),
            "{}: untargeted bystander power is unchanged",
            case.id
        );
        assert_eq!(
            engine.effective_toughness(bystander),
            Some(2),
            "{}: untargeted bystander toughness is unchanged",
            case.id
        );
        assert!(
            !engine.effective_has_keyword(bystander, Keyword::Deathtouch),
            "{}: untargeted bystander never gains deathtouch",
            case.id
        );
        engine
            .state
            .objects
            .get_mut(&bystander)
            .expect("bystander")
            .damage = 2;
        engine
            .apply_scenario_command(0, &pass())
            .expect("lethal damage to the untargeted bystander");
        assert_eq!(
            engine.state.objects[&bystander].zone,
            Zone::Graveyard,
            "{}: untargeted bystander dies normally",
            case.id
        );
        assert!(
            engine.state.stack.is_empty(),
            "{}: the untargeted bystander receives no dies-return trigger",
            case.id
        );
        assert_eq!(
            engine.state.objects[&targeted].zone,
            Zone::Battlefield,
            "{}: only the target remains on the battlefield",
            case.id
        );
    }
}

#[test]
fn q162_pain_101_token_target_triggers_but_does_not_return() {
    let mut engine = game(162_026_001, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "raise_the_alarm",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let token = battlefield_token_oids(&engine, 0, "soldier_w_1_1")[0];
    cast_from_hand(
        &mut engine,
        0,
        "pain_101",
        mana(0, 0, 1, 0, 0, 1),
        target(token),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.effective_has_keyword(token, Keyword::Deathtouch));
    let sibling = battlefield_token_oids(&engine, 0, "soldier_w_1_1")
        .into_iter()
        .find(|other| *other != token)
        .expect("the untargeted Soldier token");
    assert!(
        !engine.effective_has_keyword(sibling, Keyword::Deathtouch),
        "the untargeted Soldier token never gains deathtouch"
    );
    let life_before = engine.state.players[0].life;
    engine.state.objects.get_mut(&token).expect("token").damage = 1;
    engine
        .apply_scenario_command(0, &pass())
        .expect("lethal damage to the token");
    assert_eq!(
        engine.state.stack.len(),
        1,
        "the granted dies ability triggers for a token"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        !engine.state.players[0].battlefield.contains(&token),
        "the targeted token does not return to the battlefield"
    );
    assert_eq!(
        battlefield_token_oids(&engine, 0, "soldier_w_1_1").len(),
        1,
        "the other Soldier token is unaffected"
    );
    assert!(
        !engine.state.players[0].graveyard.contains(&token),
        "the token ceased to exist instead of remaining in a graveyard"
    );
    assert_eq!(engine.state.players[0].life, life_before);
}

// ── Full cohort scenarios: library reorder ─────────────────────────────────

#[test]
fn q162_library_reorder_etb_cards_look_privately_and_reorder_top() {
    let cases = [
        (
            "inkfathom_divers",
            mana(0, 2, 0, 0, 0, 3),
            3u32,
            3u32,
            false,
            true,
        ),
        ("sage_of_epityr", mana(0, 1, 0, 0, 0, 0), 1, 1, false, false),
        ("aven_fateshaper", mana(0, 1, 0, 0, 0, 6), 4, 5, true, false),
        ("crystal_seer", mana(0, 1, 0, 0, 0, 4), 2, 2, false, false),
    ];
    let library_cards = ["island", "forest", "swamp", "mountain"];
    for (index, (id, gift, power, toughness, flying, islandwalk)) in cases.into_iter().enumerate() {
        let mut engine = game(162_031_000 + index as u64, &[], &[]);
        let top = seat_library_top(&mut engine, 0, &library_cards);
        let choice = cast_etb_look_and_park(&mut engine, 0, id, gift);
        assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0), "{id}: printed cost");
        let source = battlefield_object_for_card(&engine, 0, id);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        assert_eq!(
            engine.effective_has_keyword(source, Keyword::Flying),
            flying,
            "{id}: printed flying presence"
        );
        assert_eq!(
            engine
                .characteristics(source)
                .expect("characteristics")
                .evasions
                .contains(&Evasion::Landwalk {
                    land_subtype: "Island".into(),
                }),
            islandwalk,
            "{id}: printed islandwalk presence"
        );
        assert_eq!(choice.candidate_object_ids, top, "{id}");
        assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook, "{id}");
        assert_eq!(choice.deciding_player_id, 0, "{id}");
        assert_eq!((choice.min, choice.max), (0, 0), "{id}");
        assert!(choice.public_reveal.is_none(), "{id}: private look");
        finish_look_choice(&mut engine, &top, 4, vec![top[3], top[2], top[1], top[0]]);
        assert_eq!(
            engine.state.players[0]
                .library
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            top,
            "{id}: submitted reverse order restores the top four"
        );
        assert_eq!(engine.state.players[0].graveyard.len(), 0, "{id}");
        assert!(engine.state.stack.is_empty(), "{id}");
    }
}

#[test]
fn q162_crystal_seer_returns_itself_to_its_owners_hand_for_four_blue() {
    let mut engine = game(162_032_001, &[], &[]);
    let top = seat_library_top(&mut engine, 0, &["island", "forest", "swamp", "mountain"]);
    let choice = cast_etb_look_and_park(&mut engine, 0, "crystal_seer", mana(0, 1, 0, 0, 0, 4));
    let seer = battlefield_object_for_card(&engine, 0, "crystal_seer");
    assert_eq!(choice.candidate_object_ids, top);
    finish_look_choice(&mut engine, &top, 4, vec![top[0], top[1], top[2], top[3]]);
    let library_before = engine.state.players[0].library.clone();
    give_mana(&mut engine, 0, mana(0, 1, 0, 0, 0, 4));
    let activation = activate_ability_for(&engine, seer, 0, vec![]);
    engine
        .apply_scenario_command(0, &activation)
        .expect("activate {4}{U}: return Crystal Seer to its owner's hand");
    assert_eq!(engine.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&seer].zone, Zone::Hand);
    assert!(engine.state.players[0].hand.contains(&seer));
    assert!(!engine.state.players[0].battlefield.contains(&seer));
    assert_eq!(engine.state.players[0].library, library_before);
    assert_eq!(pool(&engine), (0, 0, 0, 0, 0, 0));
}

#[test]
fn q162_halimar_depths_enters_tapped_looks_three_and_taps_for_blue() {
    let mut engine = game(162_033_001, &[], &[]);
    let top = seat_library_top(&mut engine, 0, &["island", "forest", "swamp"]);
    let depths = play_land_from_hand(&mut engine, 0, "halimar_depths");
    assert!(
        engine.state.objects[&depths].tapped,
        "Halimar Depths enters tapped"
    );
    let mut batch = pass_both_players_with_batch(&mut engine);
    let choice = loop {
        if let Some(choice) = find_resolution_choice(&batch) {
            break choice;
        }
        batch = pass_both_players_with_batch(&mut engine);
    };
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 0));
    assert_eq!(choice.candidate_object_ids, top);
    assert!(choice.public_reveal.is_none());
    finish_look_choice(&mut engine, &top, 3, vec![top[2], top[1], top[0]]);
    assert_eq!(
        engine.state.players[0]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        top
    );
    assert_eq!(engine.state.players[0].graveyard.len(), 0);

    let mut mana_engine = game(162_033_002, &[], &[]);
    let untapped = inject_permanent_on_battlefield(&mut mana_engine, 0, "halimar_depths");
    let activation = activate_ability_for(&mana_engine, untapped, 0, vec![]);
    mana_engine
        .apply_scenario_command(0, &activation)
        .expect("tap Halimar Depths for blue mana");
    assert!(mana_engine.state.objects[&untapped].tapped);
    assert!(
        mana_engine.state.stack.is_empty(),
        "the mana ability does not use the stack"
    );
    let plain = mana_engine.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            plain.white,
            plain.blue,
            plain.black,
            plain.red,
            plain.green,
            plain.colorless
        ),
        (0, 1, 0, 0, 0, 0)
    );
}

#[test]
fn q162_index_and_gilt_leaf_seer_use_printed_counts_and_costs() {
    let mut index_engine = game(162_034_001, &[], &[]);
    let index_top = seat_library_top(
        &mut index_engine,
        0,
        &["island", "forest", "swamp", "mountain", "plains"],
    );
    cast_from_hand(
        &mut index_engine,
        0,
        "index",
        mana(0, 1, 0, 0, 0, 0),
        vec![],
    );
    assert_eq!(pool(&index_engine), (0, 0, 0, 0, 0, 0));
    let mut batch = pass_both_players_with_batch(&mut index_engine);
    let index_choice = loop {
        if let Some(choice) = find_resolution_choice(&batch) {
            break choice;
        }
        batch = pass_both_players_with_batch(&mut index_engine);
    };
    assert_eq!(index_choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(index_choice.deciding_player_id, 0);
    assert_eq!((index_choice.min, index_choice.max), (0, 0));
    assert_eq!(index_choice.candidate_object_ids, index_top);
    finish_look_choice(
        &mut index_engine,
        &index_top,
        5,
        vec![
            index_top[4],
            index_top[3],
            index_top[2],
            index_top[1],
            index_top[0],
        ],
    );
    assert_eq!(
        index_engine.state.players[0]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        index_top
    );
    assert!(index_engine.state.stack.is_empty());
    assert_eq!(count_card_id_in_graveyard(&index_engine, 0, "index"), 1);

    let mut seer_engine = game(162_034_002, &[], &[]);
    let seer = inject_permanent_on_battlefield(&mut seer_engine, 0, "gilt-leaf_seer");
    let seer_top = seat_library_top(&mut seer_engine, 0, &["island", "forest"]);
    give_mana(&mut seer_engine, 0, mana(0, 0, 0, 0, 1, 0));
    let activation = activate_ability_for(&seer_engine, seer, 0, vec![]);
    let mut batch = seer_engine
        .apply_scenario_command(0, &activation)
        .expect("activate Gilt-Leaf Seer: {G}, {T}");
    assert_eq!(
        pool(&seer_engine),
        (0, 0, 0, 0, 0, 0),
        "the printed {{G}} cost is paid"
    );
    assert!(seer_engine.state.objects[&seer].tapped);
    let seer_choice = loop {
        if let Some(choice) = find_resolution_choice(&batch) {
            break choice;
        }
        batch = pass_both_players_with_batch(&mut seer_engine);
    };
    assert_eq!(seer_choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(seer_choice.deciding_player_id, 0);
    assert_eq!((seer_choice.min, seer_choice.max), (0, 0));
    assert_eq!(seer_choice.candidate_object_ids, seer_top);
    finish_look_choice(
        &mut seer_engine,
        &seer_top,
        2,
        vec![seer_top[1], seer_top[0]],
    );
    assert_eq!(
        seer_engine.state.players[0]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        seer_top
    );
    assert!(seer_engine.state.stack.is_empty());
    assert!(seer_engine.state.objects[&seer].tapped);
}

#[test]
fn q162_library_reorder_short_library_looks_at_only_available_cards() {
    let mut engine = game(162_035_001, &[], &[]);
    let top = seat_library_top(&mut engine, 0, &["island", "forest"]);
    cast_from_hand(&mut engine, 0, "index", mana(0, 1, 0, 0, 0, 0), vec![]);
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = resolve_to_choice(&mut engine, batch);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!((choice.min, choice.max), (0, 0));
    assert_eq!(choice.candidate_object_ids, top);
    finish_look_choice(&mut engine, &top, 2, vec![top[1], top[0]]);
    assert_eq!(
        engine.state.players[0]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        top
    );
    assert!(engine.state.stack.is_empty());
}

#[test]
fn q162_inkfathom_divers_islandwalk_rejects_blocks_while_defender_controls_island() {
    let decks = Some(vec![deck_with("island", &[]), deck_with("island", &[])]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        162_036_001,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_permanent_on_battlefield(&mut engine, 1, "island");
    advance_to_declare_attackers(&mut engine);
    let inkfathom = inject_creature_on_battlefield(&mut engine, 0, "inkfathom_divers");
    let vanilla = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &declare_attackers(vec![inkfathom, vanilla]))
        .expect("declare landwalker and vanilla attacker");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active pass declare attackers");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defender pass reaches manual blockers");
    assert_eq!(engine.state.turn_step, TurnStep::DeclareBlockers);
    let error = engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: inkfathom,
                blocker_id: blocker,
            }]),
        )
        .expect_err("islandwalk attacker cannot be blocked while defender controls an Island");
    assert!(
        error.to_string().contains("evasion"),
        "unexpected block error: {error}"
    );
    assert!(
        !engine
            .state
            .combat
            .as_ref()
            .expect("combat")
            .blockers_declared
    );
}

#[test]
fn q162_discombobulate_counters_a_spell_then_looks_privately_and_reorders_four() {
    let mut engine = game(162_037_001, &[], &[]);
    let top = seat_library_top(&mut engine, 1, &["island", "forest", "swamp", "mountain"]);
    cast_from_hand(
        &mut engine,
        0,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        target_player_id(1),
    );
    let bolt = engine
        .state
        .stack
        .last()
        .expect("Lightning Bolt on stack")
        .id;
    engine
        .apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    inject_card_into_hand(&mut engine, 1, "discombobulate");
    give_mana(&mut engine, 1, mana(0, 2, 0, 0, 0, 2));
    let slot = hand_index_for_card(&engine, 1, "discombobulate");
    engine
        .apply_scenario_command(
            1,
            &cast_spell(
                slot,
                vec![TargetRef {
                    object_id: bolt,
                    ..Default::default()
                }],
            ),
        )
        .expect("Discombobulate targets the spell on the stack");
    engine
        .apply_scenario_command(1, &pass())
        .expect("P1 passes priority");
    let batch = engine
        .apply_scenario_command(0, &pass())
        .expect("resolve Discombobulate to its look choice");
    let choice = resolve_to_choice(&mut engine, batch);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 1);
    assert_eq!((choice.min, choice.max), (0, 0));
    assert_eq!(choice.candidate_object_ids, top);
    assert!(choice.public_reveal.is_none());
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.players[1].life, 20,
        "the countered Lightning Bolt never dealt damage"
    );
    let order_batch = engine
        .apply_scenario_command(1, &submit_resolution_choice(vec![]))
        .expect("keep all four looked-at cards");
    let ordering = find_resolution_choice(&order_batch).expect("ordered top choice");
    assert_eq!(ordering.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(ordering.deciding_player_id, 1);
    assert_eq!((ordering.min, ordering.max), (4, 4));
    assert!(ordering.ordered);
    engine
        .apply_scenario_command(
            1,
            &submit_resolution_choice(vec![top[3], top[2], top[1], top[0]]),
        )
        .expect("submit the top order");
    assert!(engine.state.stack.is_empty());
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(
        engine.state.players[1]
            .library
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        top
    );
    assert_eq!(engine.state.players[1].life, 20);
}

#[test]
fn q162_discombobulate_rejects_a_nonstack_target_atomically() {
    let mut engine = game(162_038_001, &[], &[]);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &pass())
        .expect("P1 gets priority");
    inject_card_into_hand(&mut engine, 1, "discombobulate");
    give_mana(&mut engine, 1, mana(0, 2, 0, 0, 0, 2));
    let slot = hand_index_for_card(&engine, 1, "discombobulate");
    let hand_before = engine.state.players[1].hand.clone();
    let error = engine
        .apply_scenario_command(1, &cast_spell(slot, target(bear)))
        .expect_err("a battlefield creature is not a spell target");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(engine.state.players[1].hand, hand_before);
    assert!(engine.state.stack.is_empty());
    let plain = engine.state.players[1].mana_pool.unrestricted();
    assert_eq!(
        (
            plain.white,
            plain.blue,
            plain.black,
            plain.red,
            plain.green,
            plain.colorless,
        ),
        (0, 2, 0, 0, 0, 2),
        "the rejected cast spends no mana"
    );
}

#[test]
fn q162_discombobulate_fizzles_without_look_when_target_leaves_the_stack() {
    let mut engine = game(162_039_001, &[], &[]);
    let library = seat_library_top(&mut engine, 1, &["island", "forest", "swamp", "mountain"]);
    let library_before = engine.state.players[1].library.clone();
    cast_from_hand(
        &mut engine,
        0,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        target_player_id(1),
    );
    let bolt = engine
        .state
        .stack
        .last()
        .expect("Lightning Bolt on stack")
        .id;
    engine
        .apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    inject_card_into_hand(&mut engine, 1, "discombobulate");
    give_mana(&mut engine, 1, mana(0, 2, 0, 0, 0, 2));
    let slot = hand_index_for_card(&engine, 1, "discombobulate");
    engine
        .apply_scenario_command(
            1,
            &cast_spell(
                slot,
                vec![TargetRef {
                    object_id: bolt,
                    ..Default::default()
                }],
            ),
        )
        .expect("Discombobulate targets Lightning Bolt");
    engine
        .apply_scenario_command(1, &pass())
        .expect("P1 passes priority to P0");
    inject_card_into_hand(&mut engine, 0, "counterspell");
    give_mana(&mut engine, 0, mana(0, 2, 0, 0, 0, 0));
    let counter_slot = hand_index_for_card(&engine, 0, "counterspell");
    engine
        .apply_scenario_command(
            0,
            &cast_spell(
                counter_slot,
                vec![TargetRef {
                    object_id: bolt,
                    ..Default::default()
                }],
            ),
        )
        .expect("Counterspell targets Lightning Bolt");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[1].life, 20);
    assert!(engine.state.stack.is_empty());
    assert!(
        engine.state.pending_resolution.is_none(),
        "a fizzled Discombobulate never parks the look choice"
    );
    assert_eq!(engine.state.players[1].library, library_before);
    assert_eq!(
        library.to_vec(),
        library_before.iter().copied().collect::<Vec<_>>()
    );
    assert_eq!(
        count_card_id_in_graveyard(&engine, 1, "discombobulate"),
        1,
        "the fizzled Discombobulate is in its owner's graveyard"
    );
}
