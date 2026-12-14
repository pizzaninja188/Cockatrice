//! Actual-card scenarios for the queue-v159 cohorts.
//!
//! 4/4 green Beast token spells, second-from-top library placement, and artifact-entry self-pump
//! triggers. Expectations are printed Oracle values or Comprehensive Rules consequences, never
//! values read back from the definitions under test.
//!
//! CR 111.1/111.4 (tokens), 400.3 (owner's library), 601.2b/702.34 (flashback), 702.40 (storm),
//! 603.6a (entry triggers), 601.2f (target-matching cost reduction), 608.2b (stale targets) and
//! 611.2a/514.2 (until-end-of-turn pump).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{primitives::Keyword, Color};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand, TargetRef};

fn target(object_id: u32) -> Vec<TargetRef> {
    target_object(object_id)
}

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("forest", ours), deck_with("island", theirs)]);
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

fn flashback_command(engine: &GameEngine, object_id: u32) -> RuledCommand {
    let generation = engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(object_id, generation)),
            targets: vec![],
            x_value: 0,
            ..Default::default()
        })),
    }
}

fn assert_beast_token(engine: &GameEngine, player: usize, token: u32) {
    let object = engine.state.objects.get(&token).expect("token object");
    assert!(object.is_token(), "the Beast is a token");
    assert_eq!(object.card_id, "beast_g_4_4");
    let characteristics = engine
        .characteristics(token)
        .expect("Beast token characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Beast"));
    assert_eq!(
        characteristics.colors,
        vec![Color::Green],
        "the Beast token is green"
    );
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(4), Some(4)),
        "the Beast token is exactly 4/4"
    );
    assert!(
        engine
            .state
            .players
            .iter()
            .all(|p| p.id == engine.state.players[player].id
                || p.battlefield.iter().all(|&oid| oid != token)),
        "the token is on the caster's battlefield"
    );
}

fn assert_beast_tokens(engine: &GameEngine, player: usize, expected: usize) {
    let tokens = battlefield_token_oids(engine, player, "beast_g_4_4");
    assert_eq!(
        tokens.len(),
        expected,
        "P{player}: exactly {expected} Beast token(s)"
    );
    for token in tokens {
        assert_beast_token(engine, player, token);
    }
}

// ── Simplicity canaries ────────────────────────────────────────────────────

#[test]
fn q159_canary_simplest_shadowbeast_sighting_creates_beast_and_flashbacks() {
    let mut engine = game(159_010_001, &[], &[]);
    let sighting = inject_card_into_hand(&mut engine, 0, "shadowbeast_sighting");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "shadowbeast_sighting");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Shadowbeast Sighting for {3}{G}");
    resolve_entire_stack_two_player(&mut engine);

    assert_beast_tokens(&engine, 0, 1);
    assert_beast_tokens(&engine, 1, 0);
    assert_eq!(engine.state.objects[&sighting].zone, Zone::Graveyard);

    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 6,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &flashback_command(&engine, sighting))
        .expect("flashback Shadowbeast Sighting for {6}{G}");
    let printed = engine.state.stack.last().expect("spell on stack");
    let printed_face = tricerules_cards::registry::global()
        .get("shadowbeast_sighting")
        .expect("definition")
        .primary_face();
    assert_eq!(
        printed_face.mana_cost.mana_value_on_stack(printed.chosen_x),
        4,
        "flashback keeps the printed mana value, not the alternative cost"
    );
    resolve_entire_stack_two_player(&mut engine);

    assert_beast_tokens(&engine, 0, 2);
    assert_beast_tokens(&engine, 1, 0);
    assert_eq!(
        engine.state.objects[&sighting].zone,
        Zone::Exile,
        "a flashback spell is exiled instead of changing zones"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 6,
            ..Default::default()
        },
    );
    assert!(
        engine
            .apply_scenario_command(0, &flashback_command(&engine, sighting))
            .is_err(),
        "an exiled flashback card cannot be cast again"
    );
}

#[test]
fn q159_canary_simplest_isolation_at_orthanc_places_target_second_from_top() {
    let mut engine = game(159_020_001, &[], &[]);
    let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    let library_before: Vec<u32> = engine.state.players[1].library.iter().copied().collect();
    assert!(
        library_before.len() >= 2,
        "the fixture needs at least two cards below the top"
    );
    let spell = inject_card_into_hand(&mut engine, 0, "isolation_at_orthanc");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "isolation_at_orthanc");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target(bear)))
        .expect("cast Isolation at Orthanc for {3}{U}");
    resolve_entire_stack_two_player(&mut engine);

    let mut expected = library_before;
    expected.insert(1, bear);
    let library_after: Vec<u32> = engine.state.players[1].library.iter().copied().collect();
    assert_eq!(
        library_after, expected,
        "the target is inserted second from the top without disturbing the rest"
    );
    let object = engine.state.objects.get(&bear).expect("target object");
    assert_eq!(object.zone, Zone::Library);
    assert_eq!(object.owner, 1, "the owner's library receives the card");
    assert_eq!(object.controller, 1, "a library object resets to its owner");
    assert!(!object.tapped);
    assert_eq!(object.damage, 0);
    assert!(!engine.state.players[1].battlefield.contains(&bear));
    assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
}

#[test]
fn q159_canary_simplest_towashi_songshaper_pumps_only_for_another_artifact() {
    let mut engine = game(
        159_030_001,
        &["towashi_songshaper", "bonesplitter", "grizzly_bears"],
        &["bonesplitter", "grizzly_bears"],
    );
    let songshaper = move_ready_to_battlefield(&mut engine, 0, "towashi_songshaper");
    assert!(
        engine.state.stack.is_empty(),
        "entering itself is not another artifact and does not trigger"
    );
    assert_eq!(engine.effective_power(songshaper), Some(2));
    assert_eq!(engine.effective_toughness(songshaper), Some(2));

    let artifact = move_ready_to_battlefield(&mut engine, 0, "bonesplitter");
    assert!(
        engine.state.players[0].battlefield.contains(&artifact),
        "another artifact you control entered"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.effective_power(songshaper),
        Some(3),
        "Towashi Songshaper gets +1/+0 until end of turn"
    );
    assert_eq!(engine.effective_toughness(songshaper), Some(2));

    move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.effective_power(songshaper),
        Some(3),
        "a nonartifact creature entering does not trigger"
    );
    assert_eq!(engine.effective_toughness(songshaper), Some(2));

    move_ready_to_battlefield(&mut engine, 1, "bonesplitter");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.effective_power(songshaper),
        Some(3),
        "an opponent's artifact does not trigger"
    );
    assert_eq!(engine.effective_toughness(songshaper), Some(2));

    end_active_turn(&mut engine, 0);
    assert_eq!(
        engine.effective_power(songshaper),
        Some(2),
        "the pump ends with the turn"
    );
    assert_eq!(engine.effective_toughness(songshaper), Some(2));
}

// ── Hardest canaries ───────────────────────────────────────────────────────

#[test]
fn q159_canary_hardest_hunting_pack_storm_copies_the_token_effect() {
    let mut engine = game(159_010_002, &["divination", "hunting_pack"], &[]);
    let pack = inject_card_into_hand(&mut engine, 0, "hunting_pack");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 2,
            c: 5,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "hunting_pack");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Hunting Pack with no earlier spell for {5}{G}{G}");
    resolve_entire_stack_two_player(&mut engine);
    assert_beast_tokens(&engine, 0, 1);
    assert_beast_tokens(&engine, 1, 0);
    assert_eq!(engine.state.objects[&pack].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.turn_history.current.spells_cast, 1,
        "the Storm copy is not cast"
    );

    let mut engine = game(159_010_003, &["divination", "hunting_pack"], &[]);
    let prelude = inject_card_into_hand(&mut engine, 0, "divination");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "divination");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Divination as the earlier spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&prelude].zone, Zone::Graveyard);
    assert_eq!(engine.state.turn_history.current.spells_cast, 1);

    let pack = inject_card_into_hand(&mut engine, 0, "hunting_pack");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 2,
            c: 5,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "hunting_pack");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Hunting Pack with one earlier spell for {5}{G}{G}");
    resolve_entire_stack_two_player(&mut engine);
    assert_beast_tokens(&engine, 0, 2);
    assert_beast_tokens(&engine, 1, 0);
    assert_eq!(engine.state.objects[&pack].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.turn_history.current.spells_cast, 2,
        "only Divination and the original Hunting Pack were cast"
    );
}

fn advance_main1_to_declare_attackers(engine: &mut GameEngine) {
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active player passes in beginning of combat");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defender passes in beginning of combat");
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
}

#[test]
fn q159_canary_hardest_bury_in_books_reduces_for_an_attacker_and_places_second_from_top() {
    let mut engine = game(159_020_002, &["bury_in_books"], &["grizzly_bears"]);
    let attacker = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 2, 2);
    let nonattacker = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
    advance_main1_to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    let own_library_before: Vec<u32> = engine.state.players[0].library.iter().copied().collect();
    assert!(own_library_before.len() >= 2);

    inject_card_into_hand(&mut engine, 0, "bury_in_books");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "bury_in_books");
    let reduced = cast_spell(slot, target(attacker));
    assert!(
        engine.apply_scenario_command(0, &reduced).is_err(),
        "an attacking target does not make the spell cost only {{1}}{{U}}"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &reduced)
        .expect("Bury in Books costs {2}{U} when targeting an attacking creature");
    resolve_entire_stack_two_player(&mut engine);
    let mut expected = own_library_before;
    expected.insert(1, attacker);
    let own_library_after: Vec<u32> = engine.state.players[0].library.iter().copied().collect();
    assert_eq!(
        own_library_after, expected,
        "the attacking creature is placed second from the top of its owner's library"
    );
    assert_eq!(engine.state.objects[&attacker].owner, 0);
    assert_eq!(engine.state.objects[&attacker].controller, 0);

    inject_card_into_hand(&mut engine, 0, "bury_in_books");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "bury_in_books");
    let full = cast_spell(slot, target(nonattacker));
    assert!(
        engine.apply_scenario_command(0, &full).is_err(),
        "a nonattacking target does not qualify for the reduction"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &full)
        .expect("Bury in Books costs the full {4}{U} for a nonattacking target");
    let opposing_library_before: Vec<u32> =
        engine.state.players[1].library.iter().copied().collect();
    assert!(opposing_library_before.len() >= 2);
    resolve_entire_stack_two_player(&mut engine);
    let mut expected = opposing_library_before;
    expected.insert(1, nonattacker);
    let opposing_library_after: Vec<u32> =
        engine.state.players[1].library.iter().copied().collect();
    assert_eq!(
        opposing_library_after, expected,
        "the nonattacking creature is placed second from the top of its owner's library"
    );
}

#[test]
fn q159_canary_hardest_glaze_fiend_flying_and_colored_artifact_trigger() {
    let mut engine = game(
        159_030_002,
        &["glaze_fiend", "bonesplitter", "+2_mace", "grizzly_bears"],
        &["bonesplitter"],
    );
    let fiend = move_ready_to_battlefield(&mut engine, 0, "glaze_fiend");
    assert!(
        engine.state.stack.is_empty(),
        "Glaze Fiend's own entry is not another artifact"
    );
    let base = engine
        .characteristics(fiend)
        .expect("Glaze Fiend characteristics");
    assert_eq!(
        (base.power, base.toughness),
        (Some(0), Some(1)),
        "Glaze Fiend is a 0/1"
    );
    assert!(base.has_type("Artifact"));
    assert_eq!(base.colors, vec![Color::Black]);
    assert!(
        base.keywords.contains(&Keyword::Flying),
        "Glaze Fiend has flying"
    );

    let colored_artifact = move_ready_to_battlefield(&mut engine, 0, "+2_mace");
    let mace = engine
        .characteristics(colored_artifact)
        .expect("+2 Mace characteristics");
    assert!(mace.has_type("Artifact"));
    assert_eq!(
        mace.colors,
        vec![Color::White],
        "a colored artifact still triggers the artifact watcher"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(fiend), Some(2));
    assert_eq!(engine.effective_toughness(fiend), Some(3));

    move_ready_to_battlefield(&mut engine, 0, "bonesplitter");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.effective_power(fiend),
        Some(4),
        "two triggering artifacts stack two +2/+2 pumps"
    );
    assert_eq!(engine.effective_toughness(fiend), Some(5));

    move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(fiend), Some(4));
    assert_eq!(engine.effective_toughness(fiend), Some(5));

    move_ready_to_battlefield(&mut engine, 1, "bonesplitter");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(fiend), Some(4));
    assert_eq!(engine.effective_toughness(fiend), Some(5));

    end_active_turn(&mut engine, 0);
    assert_eq!(
        engine.effective_power(fiend),
        Some(0),
        "the pumps end with the turn"
    );
    assert_eq!(engine.effective_toughness(fiend), Some(1));
}

// ── Remaining cards ────────────────────────────────────────────────────────

fn pool_total(engine: &GameEngine, player: usize) -> u32 {
    let pool = &engine.state.players[player].mana_pool.unrestricted();
    pool.white + pool.blue + pool.black + pool.red + pool.green + pool.colorless
}

#[test]
fn q159_beast_attack_creates_beast_on_normal_and_flashback_casts() {
    let mut engine = game(159_010_004, &[], &[]);
    let attack = inject_card_into_hand(&mut engine, 0, "beast_attack");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 3,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "beast_attack");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Beast Attack for {2}{G}{G}{G}");
    assert_eq!(pool_total(&engine, 0), 0, "exact printed cost");
    resolve_entire_stack_two_player(&mut engine);
    assert_beast_tokens(&engine, 0, 1);
    assert_beast_tokens(&engine, 1, 0);
    assert_eq!(engine.state.objects[&attack].zone, Zone::Graveyard);

    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 3,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &flashback_command(&engine, attack))
        .expect("flashback Beast Attack for {2}{G}{G}{G}");
    let printed = engine.state.stack.last().expect("spell on stack");
    let printed_face = tricerules_cards::registry::global()
        .get("beast_attack")
        .expect("definition")
        .primary_face();
    assert_eq!(
        printed_face.mana_cost.mana_value_on_stack(printed.chosen_x),
        5,
        "flashback keeps the printed mana value, not the alternative cost"
    );
    assert_eq!(pool_total(&engine, 0), 0, "exact flashback cost");
    resolve_entire_stack_two_player(&mut engine);
    assert_beast_tokens(&engine, 0, 2);
    assert_beast_tokens(&engine, 1, 0);
    assert_eq!(
        engine.state.objects[&attack].zone,
        Zone::Exile,
        "a flashback spell is exiled instead of changing zones"
    );
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 3,
            c: 2,
            ..Default::default()
        },
    );
    assert!(
        engine
            .apply_scenario_command(0, &flashback_command(&engine, attack))
            .is_err(),
        "an exiled flashback card cannot be cast again"
    );
}

struct PlaceCase {
    id: &'static str,
    mana: ManaGift,
}

fn place_cases() -> [PlaceCase; 3] {
    [
        PlaceCase {
            id: "isolation_at_orthanc",
            mana: ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
        },
        PlaceCase {
            id: "chronostutter",
            mana: ManaGift {
                u: 1,
                c: 5,
                ..Default::default()
            },
        },
        PlaceCase {
            id: "bury_in_books",
            mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
        },
    ]
}

#[test]
fn q159_second_from_top_canaries_place_target_second_from_top_for_all_three() {
    for (index, case) in place_cases().into_iter().enumerate() {
        let mut engine = game(159_020_010 + index as u64, &[], &[]);
        let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
        engine.state.objects.get_mut(&bear).expect("bear").tapped = true;
        engine.state.objects.get_mut(&bear).expect("bear").damage = 1;
        let before: Vec<u32> = engine.state.players[1].library.iter().copied().collect();
        assert!(
            before.len() >= 2,
            "{}: library has cards below top",
            case.id
        );
        let spell = inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.mana);
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, target(bear)))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        assert_eq!(pool_total(&engine, 0), 0, "{}: exact printed cost", case.id);
        resolve_entire_stack_two_player(&mut engine);

        let mut expected = before;
        expected.insert(1, bear);
        let after: Vec<u32> = engine.state.players[1].library.iter().copied().collect();
        assert_eq!(
            after, expected,
            "{}: the target is second from the top",
            case.id
        );
        let object = engine.state.objects.get(&bear).expect("target object");
        assert_eq!(object.zone, Zone::Library, "{}", case.id);
        assert_eq!((object.owner, object.controller), (1, 1), "{}", case.id);
        assert!(!object.tapped, "{}: a library card is untapped", case.id);
        assert_eq!(object.damage, 0, "{}: damage clears on leaving", case.id);
        assert!(
            !engine.state.players[1].battlefield.contains(&bear),
            "{}",
            case.id
        );
        assert_eq!(
            engine.state.objects[&spell].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
    }
}

#[test]
fn q159_second_from_top_cards_empty_library_rule() {
    for (index, case) in place_cases().into_iter().enumerate() {
        let mut engine = game(159_020_020 + index as u64, &[], &[]);
        let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
        engine.state.players[1].library.clear();
        inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.mana);
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, target(bear)))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut engine);
        let library: Vec<u32> = engine.state.players[1].library.iter().copied().collect();
        assert_eq!(
            library,
            vec![bear],
            "{}: an empty library makes the target the top card",
            case.id
        );
        assert_eq!(
            engine.state.objects[&bear].zone,
            Zone::Library,
            "{}",
            case.id
        );
    }
}

#[test]
fn q159_second_from_top_cards_reject_noncreature_targets() {
    for (index, case) in place_cases().into_iter().enumerate() {
        let mut engine = game(159_020_030 + index as u64, &[], &[]);
        let land = inject_permanent_on_battlefield(&mut engine, 1, "forest");
        inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.mana);
        let slot = hand_index_for_card(&engine, 0, case.id);
        let card = engine.state.players[0].hand[slot];
        let pool_before = pool_total(&engine, 0);
        assert!(
            engine
                .apply_scenario_command(0, &cast_spell(slot, target(land)))
                .is_err(),
            "{}: a land is not a legal creature target",
            case.id
        );
        assert_eq!(
            engine.state.objects[&card].zone,
            Zone::Hand,
            "{}: the rejected card stays in hand",
            case.id
        );
        assert_eq!(
            engine.state.objects[&land].zone,
            Zone::Battlefield,
            "{}: the land is untouched",
            case.id
        );
        assert!(engine.state.stack.is_empty(), "{}", case.id);
        assert_eq!(
            pool_total(&engine, 0),
            pool_before,
            "{}: rejection spends no mana",
            case.id
        );

        let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
        engine
            .apply_scenario_command(0, &cast_spell(slot, target(bear)))
            .unwrap_or_else(|error| panic!("{}: legal creature cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&bear].zone,
            Zone::Library,
            "{}: the same card still resolves on a legal creature target",
            case.id
        );
        assert_eq!(
            engine.state.objects[&card].zone,
            Zone::Graveyard,
            "{}",
            case.id
        );
    }
}

#[test]
fn q159_second_from_top_cards_fizzle_when_target_leaves() {
    for (index, case) in place_cases().into_iter().enumerate() {
        let mut engine = game(159_020_040 + index as u64, &[], &[]);
        let bear = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 2, 2);
        let library_before: Vec<u32> = engine.state.players[1].library.iter().copied().collect();
        let spell = inject_card_into_hand(&mut engine, 0, case.id);
        give_mana(&mut engine, 0, case.mana);
        let slot = hand_index_for_card(&engine, 0, case.id);
        engine
            .apply_scenario_command(0, &cast_spell(slot, target(bear)))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        move_permanent_to_graveyard(&mut engine, 1, bear);
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&bear].zone,
            Zone::Graveyard,
            "{}: a stale target stays in its new zone",
            case.id
        );
        let library_after: Vec<u32> = engine.state.players[1].library.iter().copied().collect();
        assert_eq!(
            library_after, library_before,
            "{}: a fizzled spell moves nothing",
            case.id
        );
        assert_eq!(
            engine.state.objects[&spell].zone,
            Zone::Graveyard,
            "{}: the fizzled spell goes to the graveyard",
            case.id
        );
    }
}

#[test]
fn q159_artifact_pump_mandible_justiciar_lifelink_and_trigger() {
    let mut engine = game(
        159_030_003,
        &["mandible_justiciar", "bonesplitter", "grizzly_bears"],
        &["bonesplitter", "grizzly_bears"],
    );
    let justiciar = move_ready_to_battlefield(&mut engine, 0, "mandible_justiciar");
    assert!(
        engine.state.stack.is_empty(),
        "entering itself is not another artifact"
    );
    let base = engine
        .characteristics(justiciar)
        .expect("Mandible Justiciar characteristics");
    assert_eq!(
        (base.power, base.toughness),
        (Some(2), Some(1)),
        "Mandible Justiciar is a 2/1"
    );
    assert!(base.has_type("Artifact"));
    assert_eq!(base.colors, vec![Color::White]);
    assert!(
        base.keywords.contains(&Keyword::Lifelink),
        "Mandible Justiciar has lifelink"
    );

    move_ready_to_battlefield(&mut engine, 0, "bonesplitter");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.effective_power(justiciar),
        Some(3),
        "another artifact you control gives +1/+1"
    );
    assert_eq!(engine.effective_toughness(justiciar), Some(2));

    move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(justiciar), Some(3));
    assert_eq!(engine.effective_toughness(justiciar), Some(2));

    move_ready_to_battlefield(&mut engine, 1, "bonesplitter");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.effective_power(justiciar),
        Some(3),
        "an opponent's artifact does not trigger"
    );
    assert_eq!(engine.effective_toughness(justiciar), Some(2));

    end_active_turn(&mut engine, 0);
    assert_eq!(engine.effective_power(justiciar), Some(2));
    assert_eq!(engine.effective_toughness(justiciar), Some(1));
}
