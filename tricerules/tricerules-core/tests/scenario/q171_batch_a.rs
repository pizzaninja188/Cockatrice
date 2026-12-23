//! Actual-card scenarios for the queue-v171 cohorts.
//!
//! * `q171-01-delirium-self-modifiers`: Moldgraf Scavenger, Gnarlwood Dryad, Foul Watcher.
//! * `q171-02-powerstone-etb-tokens`: Koilos Roc, Stone Retrieval Unit, Argothian Opportunist.
//! * `q171-03-aura-regenerate-grants`: Regeneration, Gaea's Embrace, Serpent Skin.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use super::helpers::{first_player_mana, mana_gift};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{EngineError, Zone};

fn clear_hands(engine: &mut GameEngine) {
    for player in [0usize, 1] {
        let cards: Vec<u32> = engine.state.players[player].hand.drain(..).collect();
        for oid in cards {
            engine.state.objects.get_mut(&oid).expect("hand card").zone = Zone::Library;
            engine.state.players[player].library.push_back(oid);
        }
    }
}

fn game(seed: u64) -> GameEngine {
    let mut engine = engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("island", &[])]),
    );
    clear_hands(&mut engine);
    engine
}

fn cast_from_hand(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(engine, player as usize, card_id);
    give_mana(engine, player, payment);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn resolve_to_choice(
    engine: &mut GameEngine,
    mut batch: RuledEventBatch,
) -> (ResolutionChoiceRequired, RuledEventBatch) {
    for _ in 0..16 {
        if let Some(choice) = find_resolution_choice(&batch) {
            return (choice, batch);
        }
        batch = pass_both_players_with_batch(engine);
    }
    panic!("resolution choice never parked");
}

fn seat_on_top(engine: &mut GameEngine, cards: &[&str]) -> Vec<u32> {
    let oids: Vec<u32> = cards
        .iter()
        .map(|card_id| inject_library_card(engine, 0, card_id))
        .collect();
    engine.state.players[0]
        .library
        .retain(|oid| !oids.contains(oid));
    for &oid in oids.iter().rev() {
        engine.state.players[0].library.push_front(oid);
    }
    oids
}

fn no_public_reveal(batch: &RuledEventBatch) -> bool {
    !batch.events.iter().any(|event| {
        matches!(
            &event.ev,
            Some(tricerules_proto::ruled::v1::ruled_event::Ev::CardsRevealed(
                _
            ))
        )
    })
}

fn cast_murder(engine: &mut GameEngine, target: u32) {
    inject_card_into_hand(engine, 0, "murder");
    cast_targeted_instant_and_resolve(
        engine,
        0,
        "murder",
        mana_gift(0, 0, 2, 0, 0, 1),
        target_object(target),
    );
}

// ---------------------------------------------------------------------------
// q171-01-delirium-self-modifiers
// ---------------------------------------------------------------------------

#[test]
fn q171_canary_simplest_moldgraf_scavenger_counts_distinct_card_types() {
    let mut engine = game(171_010_001);
    let scavenger = cast_from_hand(
        &mut engine,
        0,
        "moldgraf_scavenger",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.objects[&scavenger].zone, Zone::Battlefield);
    assert_eq!(
        (
            engine.effective_power(scavenger),
            engine.effective_toughness(scavenger)
        ),
        (Some(0), Some(4)),
        "Moldgraf Scavenger starts as printed 0/4 with no graveyard types"
    );

    inject_graveyard_card(&mut engine, 0, "forest");
    inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    inject_graveyard_card(&mut engine, 0, "divination");
    assert_eq!(
        (
            engine.effective_power(scavenger),
            engine.effective_toughness(scavenger)
        ),
        (Some(0), Some(4)),
        "three card types do not turn on delirium"
    );

    inject_graveyard_card(&mut engine, 0, "bonesplitter");
    assert_eq!(
        (
            engine.effective_power(scavenger),
            engine.effective_toughness(scavenger)
        ),
        (Some(3), Some(4)),
        "artifact, creature, instant, land and sorcery types enable +3/+0"
    );
}

#[test]
fn q171_canary_hardest_foul_watcher_surveil_turns_on_delirium() {
    let mut engine = game(171_011_001);
    inject_graveyard_card(&mut engine, 0, "forest");
    inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    inject_graveyard_card(&mut engine, 0, "divination");
    let top = seat_on_top(&mut engine, &["bonesplitter", "grizzly_bears"]);
    let watcher = cast_from_hand(
        &mut engine,
        0,
        "foul_watcher",
        mana_gift(0, 1, 0, 0, 0, 1),
        vec![],
    );
    let batch = pass_both_players_with_batch(&mut engine);
    let (choice, choice_batch) = resolve_to_choice(&mut engine, batch);
    assert!(
        no_public_reveal(&choice_batch),
        "surveil does not publicly reveal the looked card"
    );
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(
        engine.state.objects[&watcher].zone,
        Zone::Battlefield,
        "Foul Watcher is on the battlefield while its entry trigger resolves"
    );
    assert_eq!(
        (
            engine.effective_power(watcher),
            engine.effective_toughness(watcher)
        ),
        (Some(1), Some(2)),
        "only three card types are in the graveyard before surveil"
    );

    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the looked-at top card into the graveyard");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(engine.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(
        (
            engine.effective_power(watcher),
            engine.effective_toughness(watcher)
        ),
        (Some(2), Some(2)),
        "surveil adds the fourth card type and turns on +1/+0"
    );
    assert!(engine.effective_has_keyword(watcher, Keyword::Flying));
}

#[test]
fn q171_delirium_cards_match_printed_bodies_conditions_and_keywords() {
    let cases = [
        (
            "moldgraf_scavenger",
            mana_gift(0, 0, 0, 0, 1, 1),
            (0u32, 4u32),
            (3u32, 4u32),
            None,
        ),
        (
            "gnarlwood_dryad",
            mana_gift(0, 0, 0, 0, 1, 0),
            (1, 1),
            (3, 3),
            Some(Keyword::Deathtouch),
        ),
        (
            "foul_watcher",
            mana_gift(0, 1, 0, 0, 0, 1),
            (1, 2),
            (2, 2),
            Some(Keyword::Flying),
        ),
    ];
    for (index, (id, gift, base, boosted, keyword)) in cases.into_iter().enumerate() {
        let mut engine = game(171_012_000 + index as u64);
        if id == "foul_watcher" {
            seat_on_top(&mut engine, &["grizzly_bears"]);
        }
        let card = cast_from_hand(&mut engine, 0, id, gift, vec![]);
        if id == "foul_watcher" {
            let batch = pass_both_players_with_batch(&mut engine);
            let (choice, _) = resolve_to_choice(&mut engine, batch);
            assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
            engine
                .apply_scenario_command(0, &submit_resolution_choice(vec![]))
                .expect("keep the looked card on top");
        }
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cast cost"
        );
        assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            (
                engine.effective_power(card),
                engine.effective_toughness(card)
            ),
            (Some(base.0), Some(base.1)),
            "{id}: printed body without delirium"
        );
        if let Some(keyword) = keyword {
            assert!(
                engine.effective_has_keyword(card, keyword),
                "{id}: printed keyword"
            );
        }
        inject_graveyard_card(&mut engine, 0, "forest");
        inject_graveyard_card(&mut engine, 0, "lightning_bolt");
        inject_graveyard_card(&mut engine, 0, "divination");
        inject_graveyard_card(&mut engine, 0, "bonesplitter");
        assert_eq!(
            (
                engine.effective_power(card),
                engine.effective_toughness(card)
            ),
            (Some(boosted.0), Some(boosted.1)),
            "{id}: printed delirium bonus"
        );
        if let Some(keyword) = keyword {
            assert!(
                engine.effective_has_keyword(card, keyword),
                "{id}: keyword remains under delirium"
            );
        }
    }
}

#[test]
fn q171_delirium_counts_only_controllers_distinct_card_types() {
    let mut engine = game(171_013_001);
    let scavenger = cast_from_hand(
        &mut engine,
        0,
        "moldgraf_scavenger",
        mana_gift(0, 0, 0, 0, 1, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        (
            engine.effective_power(scavenger),
            engine.effective_toughness(scavenger)
        ),
        (Some(0), Some(4))
    );
    for _ in 0..4 {
        inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    }
    assert_eq!(
        (
            engine.effective_power(scavenger),
            engine.effective_toughness(scavenger)
        ),
        (Some(0), Some(4)),
        "four cards of one type still count as one card type"
    );
    inject_graveyard_card(&mut engine, 1, "forest");
    inject_graveyard_card(&mut engine, 1, "lightning_bolt");
    inject_graveyard_card(&mut engine, 1, "divination");
    inject_graveyard_card(&mut engine, 1, "bonesplitter");
    assert_eq!(
        (
            engine.effective_power(scavenger),
            engine.effective_toughness(scavenger)
        ),
        (Some(0), Some(4)),
        "only cards in the controller's own graveyard count"
    );
    inject_graveyard_card(&mut engine, 0, "forest");
    inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    inject_graveyard_card(&mut engine, 0, "divination");
    assert_eq!(
        (
            engine.effective_power(scavenger),
            engine.effective_toughness(scavenger)
        ),
        (Some(3), Some(4)),
        "creature, land, instant and sorcery card types enable delirium"
    );
}

#[test]
fn q171_foul_watcher_surveil_keeps_top_card_without_delirium() {
    let mut engine = game(171_014_001);
    inject_graveyard_card(&mut engine, 0, "forest");
    inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    inject_graveyard_card(&mut engine, 0, "divination");
    let top = seat_on_top(&mut engine, &["grizzly_bears", "island"]);
    let watcher = cast_from_hand(
        &mut engine,
        0,
        "foul_watcher",
        mana_gift(0, 1, 0, 0, 0, 1),
        vec![],
    );
    let batch = pass_both_players_with_batch(&mut engine);
    let (choice, choice_batch) = resolve_to_choice(&mut engine, batch);
    assert!(no_public_reveal(&choice_batch));
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert_eq!((choice.min, choice.max), (0, 1));
    engine
        .apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
        .expect("keep the looked card on top");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(engine.state.players[0].library.front(), Some(&top[0]));
    assert_eq!(
        (
            engine.effective_power(watcher),
            engine.effective_toughness(watcher)
        ),
        (Some(1), Some(2)),
        "keeping the card on top leaves only three graveyard card types"
    );
    assert!(engine.effective_has_keyword(watcher, Keyword::Flying));
}

// ---------------------------------------------------------------------------
// q171-02-powerstone-etb-tokens
// ---------------------------------------------------------------------------

fn assert_powerstone_token(engine: &GameEngine, token: u32, player: usize) {
    let object = engine.state.objects.get(&token).expect("Powerstone token");
    assert!(object.is_token(), "the permanent is a token");
    assert_eq!(object.card_id, "powerstone");
    assert_eq!(object.owner, engine.state.players[player].id);
    assert_eq!(object.controller, engine.state.players[player].id);
    let characteristics = engine
        .characteristics(token)
        .expect("Powerstone characteristics");
    assert!(characteristics.has_type("Artifact"), "artifact token");
    assert!(characteristics.has_type("Powerstone"), "Powerstone subtype");
    assert!(
        !characteristics.is_creature(),
        "Powerstone is not a creature"
    );
    assert!(characteristics.colors.is_empty(), "Powerstone is colorless");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (None, None),
        "Powerstone has no power or toughness"
    );
    assert!(engine.state.players[player].battlefield.contains(&token));
}

fn assert_created_powerstone(engine: &GameEngine, player: usize, expected: usize) {
    let tokens = battlefield_token_oids(engine, player, "powerstone");
    assert_eq!(
        tokens.len(),
        expected,
        "P{player}: exactly {expected} Powerstone token(s)"
    );
    for &token in &tokens {
        assert_powerstone_token(engine, token, player);
        assert!(
            engine.state.objects[&token].tapped,
            "the created Powerstone enters tapped"
        );
    }
    for (index, _) in engine.state.players.iter().enumerate() {
        if index != player {
            assert!(
                battlefield_token_oids(engine, index, "powerstone").is_empty(),
                "opponents do not receive the token"
            );
        }
    }
}

fn exercise_powerstone_mana(engine: &mut GameEngine, token: u32) {
    // The token entered tapped; clear that initial status so its printed {T} ability can be used
    // in this resolution window (CR 110.5b initial entry status is separate from a tap cost).
    engine
        .state
        .objects
        .get_mut(&token)
        .expect("Powerstone token")
        .tapped = false;
    let activate = activate_ability_for(engine, token, 0, vec![]);
    engine
        .apply_scenario_command(0, &activate)
        .expect("activate Powerstone for {C}");
    assert!(
        engine.state.stack.is_empty(),
        "the mana ability does not use the stack"
    );
    assert!(engine.state.objects[&token].tapped);
    let contributions = engine.state.players[0].mana_pool.restricted_contributions();
    let [contribution] = contributions.as_slice() else {
        panic!("expected one restricted mana contribution");
    };
    let amount = &contribution.amount;
    assert_eq!(
        (amount.w, amount.u, amount.b, amount.r, amount.g, amount.c),
        (0, 0, 0, 0, 0, 1),
        "Powerstone adds one colorless mana"
    );
    let group = contribution.restriction_group_id;
    assert_eq!(
        engine.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "the produced mana is restricted"
    );

    // A nonartifact spell cannot use the Powerstone mana, even for its generic component.
    let bears = inject_card_into_hand(engine, 0, "grizzly_bears");
    give_mana(engine, 0, mana_gift(0, 0, 0, 0, 1, 0));
    let slot = hand_index_for_card(engine, 0, "grizzly_bears");
    let mut command = cast_spell(slot, vec![]);
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        unreachable!()
    };
    cast.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group,
        c: 1,
        ..Default::default()
    });
    let pool_before = first_player_mana(engine);
    let restricted_before = engine.state.players[0].mana_pool.restricted_contributions();
    let error = engine
        .apply_scenario_command(0, &command)
        .expect_err("Powerstone mana cannot cast a nonartifact spell");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(
        first_player_mana(engine),
        pool_before,
        "rejected cast spends no mana"
    );
    assert_eq!(
        engine.state.players[0].mana_pool.restricted_contributions(),
        restricted_before
    );
    assert_eq!(engine.state.objects[&bears].zone, Zone::Hand);
    assert!(engine.state.stack.is_empty());

    // Artifact spells can use the colorless restricted mana.
    inject_card_into_hand(engine, 0, "bonesplitter");
    let slot = hand_index_for_card(engine, 0, "bonesplitter");
    let mut command = cast_spell(slot, vec![]);
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        unreachable!()
    };
    cast.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group,
        c: 1,
        ..Default::default()
    });
    engine
        .apply_scenario_command(0, &command)
        .expect("Powerstone mana casts an artifact spell");
    assert!(engine.state.players[0]
        .mana_pool
        .restricted_contributions()
        .is_empty());
    resolve_entire_stack_two_player(engine);
    assert_eq!(
        engine.state.objects[&battlefield_object_for_card(engine, 0, "bonesplitter")].zone,
        Zone::Battlefield
    );

    // A nonartifact permanent's activated ability can use the mana; the green component comes
    // from the unrestricted green mana left over from the rejected cast above.
    engine
        .state
        .objects
        .get_mut(&token)
        .expect("Powerstone token")
        .tapped = false;
    let activate = activate_ability_for(engine, token, 0, vec![]);
    engine
        .apply_scenario_command(0, &activate)
        .expect("activate Powerstone again");
    let group =
        engine.state.players[0].mana_pool.restricted_contributions()[0].restriction_group_id;
    let rootwalla = inject_creature_with_stats(engine, 0, "basking_rootwalla", 1, 1);
    let mut command = activate_ability_for(engine, rootwalla, 0, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group,
        c: 1,
        ..Default::default()
    });
    engine
        .apply_scenario_command(0, &command)
        .expect("Powerstone mana pays a nonartifact creature's activated ability");
    assert!(engine.state.players[0]
        .mana_pool
        .restricted_contributions()
        .is_empty());
    assert_eq!(
        first_player_mana(engine),
        (0, 0, 0, 0, 0, 0),
        "both the restricted colorless and printed green costs were paid"
    );
    resolve_entire_stack_two_player(engine);
    assert_eq!(
        (
            engine.effective_power(rootwalla),
            engine.effective_toughness(rootwalla)
        ),
        (Some(3), Some(3)),
        "Basking Rootwalla got +2/+2"
    );
}

#[test]
fn q171_canary_simplest_stone_retrieval_unit_creates_tapped_powerstone() {
    let mut engine = game(171_020_001);
    let card = cast_from_hand(
        &mut engine,
        0,
        "stone_retrieval_unit",
        mana_gift(0, 0, 0, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield);
    let characteristics = engine
        .characteristics(card)
        .expect("Stone Retrieval Unit characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Construct"));
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(3))
    );
    assert_created_powerstone(&engine, 0, 1);
}

#[test]
fn q171_canary_hardest_koilos_roc_powerstone_and_restricted_mana() {
    let mut engine = game(171_021_001);
    let card = cast_from_hand(
        &mut engine,
        0,
        "koilos_roc",
        mana_gift(0, 1, 0, 0, 0, 4),
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (
            engine.effective_power(card),
            engine.effective_toughness(card)
        ),
        (Some(3), Some(3))
    );
    assert!(engine.effective_has_keyword(card, Keyword::Flash));
    assert!(engine.effective_has_keyword(card, Keyword::Flying));
    assert_created_powerstone(&engine, 0, 1);
    let token = battlefield_token_oids(&engine, 0, "powerstone")[0];
    exercise_powerstone_mana(&mut engine, token);
}

struct PowerstoneCase {
    id: &'static str,
    gift: ManaGift,
    pt: (u32, u32),
    keywords: &'static [Keyword],
}

#[test]
fn q171_powerstone_cards_match_costs_bodies_keywords_and_tokens() {
    let cases = [
        PowerstoneCase {
            id: "koilos_roc",
            gift: mana_gift(0, 1, 0, 0, 0, 4),
            pt: (3, 3),
            keywords: &[Keyword::Flash, Keyword::Flying],
        },
        PowerstoneCase {
            id: "stone_retrieval_unit",
            gift: mana_gift(0, 0, 0, 0, 0, 4),
            pt: (2, 3),
            keywords: &[],
        },
        PowerstoneCase {
            id: "argothian_opportunist",
            gift: mana_gift(0, 0, 0, 0, 1, 2),
            pt: (3, 2),
            keywords: &[],
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let id = case.id;
        let mut engine = game(171_022_000 + index as u64);
        let card = cast_from_hand(&mut engine, 0, id, case.gift, vec![]);
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cast cost"
        );
        assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            (
                engine.effective_power(card),
                engine.effective_toughness(card)
            ),
            (Some(case.pt.0), Some(case.pt.1)),
            "{id}: printed body"
        );
        assert_eq!(
            engine.effective_has_keyword(card, Keyword::Flash),
            case.keywords.contains(&Keyword::Flash),
            "{id}: printed Flash"
        );
        assert_eq!(
            engine.effective_has_keyword(card, Keyword::Flying),
            case.keywords.contains(&Keyword::Flying),
            "{id}: printed Flying"
        );
        assert_created_powerstone(&engine, 0, 1);
    }
}

#[test]
fn q171_powerstone_cards_reject_unpaid_casts_without_tokens() {
    let cases = [
        ("koilos_roc", mana_gift(0, 1, 0, 0, 0, 3)),
        ("stone_retrieval_unit", mana_gift(0, 0, 0, 0, 0, 3)),
        ("argothian_opportunist", mana_gift(0, 0, 0, 0, 1, 1)),
    ];
    for (index, (id, gift)) in cases.into_iter().enumerate() {
        let mut engine = game(171_023_000 + index as u64);
        let card = inject_card_into_hand(&mut engine, 0, id);
        give_mana(&mut engine, 0, gift);
        let before = first_player_mana(&engine);
        let slot = hand_index_for_card(&engine, 0, id);
        let error = engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect_err("underfunded cast must be rejected");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&engine),
            before,
            "{id}: rejected cast spends no mana"
        );
        assert_eq!(engine.state.objects[&card].zone, Zone::Hand, "{id}");
        assert!(engine.state.stack.is_empty(), "{id}");
        assert!(
            battlefield_token_oids(&engine, 0, "powerstone").is_empty(),
            "{id}: no Powerstone token is created"
        );
    }
}

// ---------------------------------------------------------------------------
// q171-03-aura-regenerate-grants
// ---------------------------------------------------------------------------

#[test]
fn q171_canary_simplest_regeneration_aura_shields_and_stays_attached() {
    let mut engine = game(171_030_001);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast_from_hand(
        &mut engine,
        0,
        "regeneration",
        mana_gift(0, 0, 0, 0, 1, 1),
        target_object(bears),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 0, 0),
        "exact printed cost"
    );
    let aura = battlefield_object_for_card(&engine, 0, "regeneration");
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(2), Some(2)),
        "Regeneration grants no P/T bonus"
    );

    let error = apply_ability(&mut engine, 0, aura, 0, vec![])
        .expect_err("the {G} regeneration activation requires mana");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.objects[&bears].regeneration_shields, 0);
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));

    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 1, 0));
    apply_ability(&mut engine, 0, aura, 0, vec![])
        .expect("activate {G}: Regenerate enchanted creature");
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0));
    assert_eq!(engine.state.stack.len(), 1);
    assert_eq!(
        engine.state.objects[&aura].zone,
        Zone::Battlefield,
        "the Aura stays on the battlefield"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bears].regeneration_shields, 1);
    assert_eq!(
        zone_view_rules_annotation_labels(&mut engine, 0, bears),
        vec!["Regeneration shield"]
    );

    cast_murder(&mut engine, bears);
    assert_eq!(
        engine.state.objects[&bears].zone,
        Zone::Battlefield,
        "the shield replaces the next destruction"
    );
    assert!(engine.state.objects[&bears].tapped);
    assert_eq!(engine.state.objects[&bears].regeneration_shields, 0);
    assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield);
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    cast_murder(&mut engine, bears);
    assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&aura].zone, Zone::Graveyard);
    assert!(engine.state.stack.is_empty());
}

fn give_p0_priority(engine: &mut GameEngine) {
    for _ in 0..8 {
        if engine.state.priority_player_id() == engine.state.players[0].id {
            return;
        }
        let actor = engine.state.priority_player_id();
        engine
            .apply_scenario_command(actor, &pass())
            .expect("pass priority to player 0");
    }
    panic!("player 0 never received priority");
}

#[test]
fn q171_canary_hardest_serpent_skin_flashes_and_regenerates() {
    let mut engine = game(171_031_001);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let control = inject_card_into_hand(&mut engine, 0, "regeneration");
    let skin = inject_card_into_hand(&mut engine, 0, "serpent_skin");
    end_active_turn(&mut engine, 0);
    pass_both_players(&mut engine);
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.priority_player_id(),
        engine.state.players[1].id,
        "the opponent has priority on their own turn"
    );
    engine
        .apply_scenario_command(engine.state.players[1].id, &pass())
        .expect("opponent passes priority");
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 2, 3));
    let before = first_player_mana(&engine);
    let control_slot = hand_index_for_card(&engine, 0, "regeneration");
    let error = engine
        .apply_scenario_command(0, &cast_spell(control_slot, target_object(bears)))
        .expect_err("a non-Flash Aura cannot be cast during the opponent's turn");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(first_player_mana(&engine), before);
    assert_eq!(engine.state.objects[&control].zone, Zone::Hand);
    assert!(engine.state.stack.is_empty());

    let skin_slot = hand_index_for_card(&engine, 0, "serpent_skin");
    engine
        .apply_scenario_command(0, &cast_spell(skin_slot, target_object(bears)))
        .expect("Flash allows Serpent Skin during the opponent's turn");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        first_player_mana(&engine),
        (0, 0, 0, 0, 1, 1),
        "Serpent Skin paid two generic and one green, leaving the rejected Regeneration mana"
    );
    assert_eq!(engine.state.objects[&skin].zone, Zone::Battlefield);
    let aura = skin;
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert!(engine.effective_has_keyword(aura, Keyword::Flash));
    assert_eq!(
        (
            engine.effective_power(bears),
            engine.effective_toughness(bears)
        ),
        (Some(3), Some(3)),
        "Serpent Skin gives +1/+1"
    );

    give_p0_priority(&mut engine);
    give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 1, 0));
    apply_ability(&mut engine, 0, aura, 0, vec![])
        .expect("activate Serpent Skin on the opponent's turn");
    assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 1, 1));
    assert_eq!(engine.state.stack.len(), 1);
    assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bears].regeneration_shields, 1);
}

#[test]
fn q171_aura_regenerate_cards_match_costs_modifiers_and_shield_expiry() {
    let cases = [
        ("regeneration", mana_gift(0, 0, 0, 0, 1, 1), (2, 2), false),
        ("gaeas_embrace", mana_gift(0, 0, 0, 0, 2, 2), (5, 5), true),
        ("serpent_skin", mana_gift(0, 0, 0, 0, 1, 2), (3, 3), false),
    ];
    for (index, (id, gift, expected_pt, trample)) in cases.into_iter().enumerate() {
        let mut engine = game(171_032_000 + index as u64);
        let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        cast_from_hand(&mut engine, 0, id, gift, target_object(bears));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            first_player_mana(&engine),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cast cost"
        );
        let aura = battlefield_object_for_card(&engine, 0, id);
        assert_eq!(
            engine.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(bears)),
            "{id}"
        );
        assert_eq!(
            (
                engine.effective_power(bears),
                engine.effective_toughness(bears)
            ),
            (Some(expected_pt.0), Some(expected_pt.1)),
            "{id}: printed attached modifier"
        );
        assert_eq!(
            engine.effective_has_keyword(bears, Keyword::Trample),
            trample,
            "{id}: printed Trample"
        );

        let error = apply_ability(&mut engine, 0, aura, 0, vec![])
            .expect_err("the {G} activation requires mana");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert!(engine.state.stack.is_empty(), "{id}");
        assert_eq!(engine.state.objects[&bears].regeneration_shields, 0, "{id}");

        give_mana(&mut engine, 0, mana_gift(0, 0, 0, 0, 1, 0));
        apply_ability(&mut engine, 0, aura, 0, vec![])
            .unwrap_or_else(|error| panic!("{id}: activate regeneration: {error:?}"));
        assert_eq!(first_player_mana(&engine), (0, 0, 0, 0, 0, 0), "{id}");
        assert_eq!(engine.state.stack.len(), 1, "{id}");
        assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield, "{id}");
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.state.objects[&bears].regeneration_shields, 1, "{id}");
        end_active_turn(&mut engine, 0);
        assert_eq!(
            engine.state.objects[&bears].regeneration_shields, 0,
            "{id}: the shield expires at cleanup"
        );
        assert_eq!(engine.state.objects[&bears].zone, Zone::Battlefield, "{id}");
        assert_eq!(engine.state.objects[&aura].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            engine.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(bears)),
            "{id}: the Aura remains attached"
        );
    }
}

#[test]
fn q171_aura_regenerate_cards_reject_land_and_stale_targets() {
    let cases = [
        ("regeneration", mana_gift(0, 0, 0, 0, 1, 1)),
        ("gaeas_embrace", mana_gift(0, 0, 0, 0, 2, 2)),
        ("serpent_skin", mana_gift(0, 0, 0, 0, 1, 2)),
    ];
    for (index, (id, gift)) in cases.into_iter().enumerate() {
        let mut land_engine = game(171_033_000 + index as u64);
        let land = inject_permanent_on_battlefield(&mut land_engine, 0, "forest");
        let card = inject_card_into_hand(&mut land_engine, 0, id);
        give_mana(&mut land_engine, 0, gift);
        let before = first_player_mana(&land_engine);
        let slot = hand_index_for_card(&land_engine, 0, id);
        let error = land_engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .expect_err("Enchant creature cannot target a land");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(
            first_player_mana(&land_engine),
            before,
            "{id}: rejected cast spends no mana"
        );
        assert_eq!(land_engine.state.objects[&card].zone, Zone::Hand, "{id}");
        assert!(land_engine.state.stack.is_empty(), "{id}");
        assert!(
            land_engine.state.players[0]
                .battlefield
                .iter()
                .all(|oid| land_engine.state.objects[oid].card_id != id),
            "{id}: no Aura entered"
        );

        let mut stale = game(171_033_100 + index as u64);
        let bears = inject_creature_on_battlefield(&mut stale, 0, "grizzly_bears");
        inject_card_into_hand(&mut stale, 0, id);
        give_mana(&mut stale, 0, gift);
        let slot = hand_index_for_card(&stale, 0, id);
        stale
            .apply_scenario_command(0, &cast_spell(slot, target_object(bears)))
            .unwrap_or_else(|error| panic!("{id}: cast Aura: {error:?}"));
        assert_eq!(stale.state.stack.len(), 1, "{id}");
        move_permanent_to_graveyard(&mut stale, 0, bears);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            count_card_id_in_graveyard(&stale, 0, id),
            1,
            "{id}: the fizzled Aura spell goes to the graveyard"
        );
        assert!(
            stale.state.players[0]
                .battlefield
                .iter()
                .all(|oid| stale.state.objects[oid].card_id != id),
            "{id}: no Aura entered the battlefield"
        );
        assert!(stale.state.stack.is_empty(), "{id}");
        assert!(stale.state.pending_resolution.is_none(), "{id}");
    }
}
