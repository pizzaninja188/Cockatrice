//! Actual-card scenarios for the queue-v130 three-family batch.
//!
//! * `q130-01-x-spells`: Death Wind, Stream of Life, Volcanic Geyser;
//! * `q130-02-counter-triggers`: Bloodbriar, Gixian Infiltrator, Celebrity Fencer,
//!   Guardian Kirin, Lat-Nam Adept, Thunder Drake, Lorescale Coatl;
//! * `q130-03-keyword-grants`: Glimmering Angel, Kavu Glider, Pseudodragon Familiar,
//!   War-Spike Changeling.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 107.3 (X is chosen as the spell is cast), 115.1/115.3 (targets), 119.3 (life gain),
//! 120.3 (damage), 121.1 (draw), 122.1 (counters), 514.2 (cleanup), 601.2 (casting),
//! 602.1/602.2 (activation), 603.2/603.6a/603.6c (triggers), 608.2b (stale target),
//! 611.2a (until-end-of-turn grants), 613.4c (layer-7c pump), 700.4 (dies), 701.21a
//! (sacrifice), 702.7 (first strike), 702.9a-b (flying), 702.18 (shroud), 702.73a (changeling)
//! and 704.5f (zero toughness).

use crate::helpers::ScenarioCommandExt;

use super::helpers::semantic;
use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1::TargetRef;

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

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn plus_one_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

#[track_caller]
fn counter_after(e: &GameEngine, object: u32, expected: u32, message: &str) {
    assert_eq!(plus_one_counters(e, object), expected, "{message}");
}

fn graveyard_target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index: 0,
        kind: tricerules_proto::ruled::v1::TargetRefKind::Graveyard as i32,
        ..Default::default()
    }
}

#[test]
fn q130_batch_creatures_cast_with_exact_printed_characteristics() {
    struct Case {
        card: &'static str,
        mana: ManaGift,
        body: (u32, u32),
    }
    let cases = [
        Case {
            card: "bloodbriar",
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 3),
        },
        Case {
            card: "gixian_infiltrator",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            body: (2, 1),
        },
        Case {
            card: "celebrity_fencer",
            mana: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            body: (3, 2),
        },
        Case {
            card: "guardian_kirin",
            mana: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            body: (2, 3),
        },
        Case {
            card: "lat-nam_adept",
            mana: ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            body: (3, 3),
        },
        Case {
            card: "thunder_drake",
            mana: ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            body: (2, 3),
        },
        Case {
            card: "lorescale_coatl",
            mana: ManaGift {
                g: 1,
                u: 1,
                c: 1,
                ..Default::default()
            },
            body: (2, 2),
        },
        Case {
            card: "glimmering_angel",
            mana: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            body: (2, 2),
        },
        Case {
            card: "kavu_glider",
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 1),
        },
        Case {
            card: "pseudodragon_familiar",
            mana: ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 1),
        },
        Case {
            card: "war-spike_changeling",
            mana: ManaGift {
                r: 1,
                c: 3,
                ..Default::default()
            },
            body: (3, 3),
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(1_130_000 + index as u64, &[], &[]);
        give_mana(&mut e, 0, case.mana);
        let slot = inject_card_into_hand(&mut e, 0, case.card);
        let hand_slot = hand_index_for_card(&e, 0, case.card);
        semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost consumed",
            case.card
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Battlefield,
            "{}: resolves onto the battlefield",
            case.card
        );
        assert_eq!(
            (e.effective_power(slot), e.effective_toughness(slot)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.card
        );
        assert_eq!(
            e.state.objects[&slot].controller, e.state.players[0].id,
            "{}: controller",
            case.card
        );
    }
}

#[test]
fn q130_x_spells_canary_simplest_death_wind_uses_the_chosen_x() {
    let mut e = engine(1_230_100, &["death_wind", "grizzly_bears", "murder"], &[]);
    let bears = relocate_to_battlefield(&mut e, 0, "grizzly_bears", false);
    ensure_in_hand(&mut e, 0, "death_wind");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&e, 0, "death_wind");
    semantic::accepted(&mut e, 0, &cast_spell_x(hand_slot, target_object(bears), 3));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "{{X}}{{B}} with X=3 consumes three generic and one black"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Graveyard,
        "CR 704.5f: a 2/2 with -3/-3 has zero toughness and is put into the graveyard"
    );
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "death_wind"),
        1,
        "the resolving instant leaves the stack for its owner's graveyard"
    );

    let mut zero = engine(1_230_101, &["death_wind", "grizzly_bears"], &[]);
    let bears = relocate_to_battlefield(&mut zero, 0, "grizzly_bears", false);
    inject_card_into_hand(&mut zero, 0, "death_wind");
    give_mana(
        &mut zero,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&zero, 0, "death_wind");
    semantic::accepted(
        &mut zero,
        0,
        &cast_spell_x(hand_slot, target_object(bears), 0),
    );
    assert_eq!(
        pool(&zero, 0),
        (0, 0, 0, 0, 0, 0),
        "X=0 still consumes the printed black pip"
    );
    resolve_entire_stack_two_player(&mut zero);
    assert_eq!(
        (zero.effective_power(bears), zero.effective_toughness(bears)),
        (Some(2), Some(2)),
        "CR 107.3: X=0 gives -0/-0 and leaves the creature unchanged"
    );

    // The target filter is any creature, including an opponent's creature, and never a land.
    let mut opposing = engine(1_230_103, &["death_wind"], &["grizzly_bears"]);
    let bears = relocate_to_battlefield(&mut opposing, 1, "grizzly_bears", false);
    ensure_in_hand(&mut opposing, 0, "death_wind");
    give_mana(
        &mut opposing,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&opposing, 0, "death_wind");
    semantic::accepted(
        &mut opposing,
        0,
        &cast_spell_x(hand_slot, target_object(bears), 2),
    );
    resolve_entire_stack_two_player(&mut opposing);
    assert_eq!(
        opposing.state.objects[&bears].zone,
        Zone::Graveyard,
        "Death Wind may target an opponent's creature"
    );
    assert_eq!(
        opposing.state.players[1].life, 20,
        "the opponent is not damaged by the creature pump"
    );

    let mut land = engine(1_230_104, &["death_wind"], &[]);
    let forest = relocate_to_battlefield(&mut land, 0, "forest", false);
    ensure_in_hand(&mut land, 0, "death_wind");
    give_mana(
        &mut land,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&land, 0, "death_wind");
    assert!(
        land.apply_scenario_command(0, &cast_spell_x(hand_slot, target_object(forest), 1))
            .is_err(),
        "target creature excludes a land"
    );
    assert!(land.state.stack.is_empty());
    assert_eq!(
        pool(&land, 0),
        (0, 0, 1, 0, 0, 1),
        "the rejected cast spends no mana"
    );

    // The printed duration is until end of turn, not a permanent shrink.
    let mut duration = engine(1_230_105, &["death_wind", "grizzly_bears"], &[]);
    let bears = relocate_to_battlefield(&mut duration, 0, "grizzly_bears", false);
    ensure_in_hand(&mut duration, 0, "death_wind");
    give_mana(
        &mut duration,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&duration, 0, "death_wind");
    semantic::accepted(
        &mut duration,
        0,
        &cast_spell_x(hand_slot, target_object(bears), 1),
    );
    resolve_entire_stack_two_player(&mut duration);
    assert_eq!(
        (
            duration.effective_power(bears),
            duration.effective_toughness(bears)
        ),
        (Some(1), Some(1)),
        "X=1 applies -1/-1 until end of turn"
    );
    end_active_turn(&mut duration, 0);
    assert_eq!(
        (
            duration.effective_power(bears),
            duration.effective_toughness(bears)
        ),
        (Some(2), Some(2)),
        "CR 514.2: the -1/-1 expires at cleanup"
    );

    // A stale sole target makes the spell fail to resolve (CR 608.2b).
    let mut stale = engine(1_230_102, &["death_wind", "grizzly_bears", "murder"], &[]);
    let bears = relocate_to_battlefield(&mut stale, 0, "grizzly_bears", false);
    ensure_in_hand(&mut stale, 0, "death_wind");
    ensure_in_hand(&mut stale, 0, "murder");
    give_mana(
        &mut stale,
        0,
        ManaGift {
            b: 3,
            c: 4,
            ..Default::default()
        },
    );
    let death_wind = hand_index_for_card(&stale, 0, "death_wind");
    let stale_death_wind = stale.state.players[0].hand[death_wind];
    semantic::accepted(
        &mut stale,
        0,
        &cast_spell_x(death_wind, target_object(bears), 2),
    );
    let murder = hand_index_for_card(&stale, 0, "murder");
    semantic::accepted(&mut stale, 0, &cast_spell(murder, target_object(bears)));
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(
        stale.state.objects[&bears].zone,
        Zone::Graveyard,
        "Murder resolves first and destroys the Death Wind target"
    );
    assert_eq!(
        count_card_id_in_graveyard(&stale, 0, "death_wind"),
        1,
        "CR 608.2b: Death Wind has no legal target on resolution"
    );
    assert_eq!(
        stale.state.objects[&stale_death_wind].zone,
        Zone::Graveyard,
        "the stale Death Wind resolved into its owner's graveyard"
    );
}

#[test]
fn q130_x_spells_stream_of_life_gains_the_chosen_x_for_either_player() {
    let mut e = engine(1_230_200, &["stream_of_life"], &[]);
    ensure_in_hand(&mut e, 0, "stream_of_life");
    let slot = e.state.players[0].hand[hand_index_for_card(&e, 0, "stream_of_life")];
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 4,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&e, 0, "stream_of_life");
    semantic::accepted(&mut e, 0, &cast_spell_x(hand_slot, target_player(1), 4));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "{{X}}{{G}} with X=4 consumes four generic and one green"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 24,
        "the targeted opponent gains exactly the chosen X life"
    );
    assert_eq!(
        e.state.players[0].life, 20,
        "the caster is not the life recipient"
    );
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Graveyard,
        "the resolving sorcery leaves the stack for its owner's graveyard"
    );

    let mut zero = engine(1_230_201, &["stream_of_life"], &[]);
    inject_card_into_hand(&mut zero, 0, "stream_of_life");
    give_mana(
        &mut zero,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&zero, 0, "stream_of_life");
    semantic::accepted(&mut zero, 0, &cast_spell_x(hand_slot, target_player(0), 0));
    resolve_entire_stack_two_player(&mut zero);
    assert_eq!(
        zero.state.players[0].life, 20,
        "X=0 gains no life and still pays the green pip"
    );
    assert_eq!(
        pool(&zero, 0),
        (0, 0, 0, 0, 0, 0),
        "X=0 consumes the printed green pip"
    );
}

#[test]
fn q130_x_spells_canary_hardest_volcanic_geyser_hits_any_target() {
    let mut player = engine(1_230_300, &["volcanic_geyser"], &[]);
    ensure_in_hand(&mut player, 0, "volcanic_geyser");
    let slot = player.state.players[0].hand[hand_index_for_card(&player, 0, "volcanic_geyser")];
    give_mana(
        &mut player,
        0,
        ManaGift {
            r: 2,
            c: 3,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&player, 0, "volcanic_geyser");
    semantic::accepted(
        &mut player,
        0,
        &cast_spell_x(hand_slot, target_player(1), 3),
    );
    assert_eq!(
        pool(&player, 0),
        (0, 0, 0, 0, 0, 0),
        "{{X}}{{R}}{{R}} with X=3 consumes three generic and two red"
    );
    resolve_entire_stack_two_player(&mut player);
    assert_eq!(
        player.state.players[1].life, 17,
        "the any-target damage spell can damage a player"
    );
    assert_eq!(
        player.state.objects[&slot].zone,
        Zone::Graveyard,
        "the resolving instant leaves the stack"
    );

    let mut creature = engine(1_230_301, &["volcanic_geyser", "grizzly_bears"], &[]);
    let bears = relocate_to_battlefield(&mut creature, 0, "grizzly_bears", false);
    inject_card_into_hand(&mut creature, 0, "volcanic_geyser");
    give_mana(
        &mut creature,
        0,
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&creature, 0, "volcanic_geyser");
    semantic::accepted(
        &mut creature,
        0,
        &cast_spell_x(hand_slot, target_object(bears), 2),
    );
    resolve_entire_stack_two_player(&mut creature);
    assert_eq!(
        creature.state.objects[&bears].zone,
        Zone::Graveyard,
        "two damage to a 2/2 creature is lethal"
    );
    assert_eq!(
        creature.state.players[1].life, 20,
        "the caster's creature was damaged, not the opponent"
    );
}

#[test]
fn q130_counter_triggers_canary_simplest_bloodbriar_counts_another_sacrifice() {
    let mut e = engine(1_330_100, &["bloodbriar", "mogg_fanatic"], &[]);
    let briar = move_ready_to_battlefield(&mut e, 0, "bloodbriar");
    let mogg = move_ready_to_battlefield(&mut e, 0, "mogg_fanatic");
    assert_eq!(e.state.players[1].life, 20, "opponent starts at 20");
    let sacrifice = activate_ability_for(&e, mogg, 0, target_player(1));
    semantic::accepted(&mut e, 0, &sacrifice);
    assert_eq!(
        e.state.objects[&mogg].zone,
        Zone::Graveyard,
        "CR 701.21a: sacrificing Mogg Fanatic is the activation cost"
    );
    counter_after(&e, briar, 0, "the trigger has not resolved yet");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, briar),
        1,
        "another permanent was sacrificed, so Bloodbriar gets one +1/+1 counter"
    );
    assert_eq!(
        (e.effective_power(briar), e.effective_toughness(briar)),
        (Some(3), Some(4)),
        "CR 122.1: the counter modifies the printed 2/3 body"
    );
    assert_eq!(
        e.state.players[1].life, 19,
        "Mogg Fanatic's own damage still resolves"
    );

    // The trigger watches any permanent, not only creatures: Aeolipile is an artifact.
    let mut artifact = engine(1_330_101, &["bloodbriar", "aeolipile"], &[]);
    let briar = move_ready_to_battlefield(&mut artifact, 0, "bloodbriar");
    let aeolipile = move_ready_to_battlefield(&mut artifact, 0, "aeolipile");
    give_mana(
        &mut artifact,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let sacrifice = activate_ability_for(&artifact, aeolipile, 0, target_player(1));
    semantic::accepted(&mut artifact, 0, &sacrifice);
    assert_eq!(
        artifact.state.objects[&aeolipile].zone,
        Zone::Graveyard,
        "the artifact is sacrificed as the activation cost"
    );
    assert!(
        artifact
            .state
            .stack
            .iter()
            .any(|item| item.source_permanent_id == Some(briar)),
        "the sacrifice trigger is on the stack before it resolves"
    );
    resolve_entire_stack_two_player(&mut artifact);
    assert_eq!(
        plus_one_counters(&artifact, briar),
        1,
        "sacrificing a non-creature artifact still triggers Bloodbriar"
    );
}

#[test]
fn q130_counter_triggers_gixian_infiltrator_shares_the_sacrifice_trigger() {
    let mut e = engine(1_330_110, &["gixian_infiltrator", "mogg_fanatic"], &[]);
    let gixian = move_ready_to_battlefield(&mut e, 0, "gixian_infiltrator");
    let mogg = move_ready_to_battlefield(&mut e, 0, "mogg_fanatic");
    let sacrifice = activate_ability_for(&e, mogg, 0, target_player(1));
    semantic::accepted(&mut e, 0, &sacrifice);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, gixian),
        1,
        "the printed sacrifice trigger counts another permanent"
    );
    assert_eq!(
        (e.effective_power(gixian), e.effective_toughness(gixian)),
        (Some(3), Some(2)),
        "the counter modifies the printed 2/1 body"
    );
}

#[test]
fn q130_counter_triggers_celebrity_fencer_alliance_and_self_entry() {
    let mut e = engine(1_330_200, &["celebrity_fencer", "grizzly_bears"], &[]);
    let fencer = move_ready_to_battlefield(&mut e, 0, "celebrity_fencer");
    ensure_in_hand(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bears_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(bears_slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, fencer),
        1,
        "Alliance: another creature you control entered, so Fencer gets one counter"
    );
    assert_eq!(
        (e.effective_power(fencer), e.effective_toughness(fencer)),
        (Some(4), Some(3)),
        "the counter modifies the printed 3/2 body"
    );

    let mut own_entry = engine(1_330_201, &["celebrity_fencer"], &[]);
    give_mana(
        &mut own_entry,
        0,
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
    );
    ensure_in_hand(&mut own_entry, 0, "celebrity_fencer");
    let hand_slot = hand_index_for_card(&own_entry, 0, "celebrity_fencer");
    let slot = own_entry.state.players[0].hand[hand_slot];
    semantic::accepted(&mut own_entry, 0, &cast_spell(hand_slot, vec![]));
    resolve_entire_stack_two_player(&mut own_entry);
    assert_eq!(
        plus_one_counters(&own_entry, slot),
        0,
        "the source is excluded from its own enters trigger"
    );
}

#[test]
fn q130_counter_triggers_canary_hardest_guardian_kirin_simultaneous_death() {
    let mut e = engine(
        1_330_300,
        &["guardian_kirin", "mogg_fanatic", "wrath_of_god"],
        &[],
    );
    let kirin = move_ready_to_battlefield(&mut e, 0, "guardian_kirin");
    let mogg = move_ready_to_battlefield(&mut e, 0, "mogg_fanatic");
    assert!(e.effective_has_keyword(kirin, Keyword::Flying));
    let sacrifice = activate_ability_for(&e, mogg, 0, target_player(1));
    semantic::accepted(&mut e, 0, &sacrifice);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, kirin),
        1,
        "another creature you control died, so Guardian Kirin gets one counter"
    );
    assert_eq!(
        (e.effective_power(kirin), e.effective_toughness(kirin)),
        (Some(3), Some(4)),
        "the counter modifies the printed 2/3 body"
    );

    // CR 603.6c and the pinned ruling: when Kirin and another creature die simultaneously,
    // the trigger still resolves but Kirin is no longer on the battlefield to receive it.
    let mut simultaneous = engine(
        1_330_301,
        &["guardian_kirin", "grizzly_bears", "wrath_of_god"],
        &[],
    );
    let kirin = move_ready_to_battlefield(&mut simultaneous, 0, "guardian_kirin");
    let bears = move_ready_to_battlefield(&mut simultaneous, 0, "grizzly_bears");
    ensure_in_hand(&mut simultaneous, 0, "wrath_of_god");
    give_mana(
        &mut simultaneous,
        0,
        ManaGift {
            w: 2,
            c: 2,
            ..Default::default()
        },
    );
    let wrath = hand_index_for_card(&simultaneous, 0, "wrath_of_god");
    semantic::accepted(&mut simultaneous, 0, &cast_spell(wrath, vec![]));
    pass_both_players(&mut simultaneous);
    assert!(
        simultaneous
            .state
            .stack
            .iter()
            .any(|item| item.source_permanent_id == Some(kirin)),
        "the pinned ruling: the death trigger is still put on the stack after Kirin dies"
    );
    resolve_entire_stack_two_player(&mut simultaneous);
    assert_eq!(
        simultaneous.state.objects[&kirin].zone,
        Zone::Graveyard,
        "Kirin dies with the other creature"
    );
    assert_eq!(
        simultaneous.state.objects[&bears].zone,
        Zone::Graveyard,
        "the other creature dies in the same event"
    );
    assert_eq!(
        plus_one_counters(&simultaneous, kirin),
        0,
        "the pinned ruling: a simultaneous death cannot save Kirin with its own counter"
    );
}

#[test]
fn q130_counter_triggers_lat_nam_adept_counts_the_second_card_not_the_second_draw_event() {
    let mut e = engine(
        1_330_400,
        &["lat-nam_adept", "divination", "obsessive_search"],
        &[],
    );
    let adept = move_ready_to_battlefield(&mut e, 0, "lat-nam_adept");
    ensure_in_hand(&mut e, 0, "divination");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let divination = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(divination, vec![]));
    assert_eq!(
        plus_one_counters(&e, adept),
        0,
        "no card has been drawn yet, so the second-card trigger has not fired"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, adept),
        1,
        "Divination draws two cards in one event; the second card is the trigger, not a second event"
    );
    assert_eq!(
        (e.effective_power(adept), e.effective_toughness(adept)),
        (Some(4), Some(4)),
        "the counter modifies the printed 3/3 body"
    );

    ensure_in_hand(&mut e, 0, "obsessive_search");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let third = hand_index_for_card(&e, 0, "obsessive_search");
    semantic::accepted(&mut e, 0, &cast_spell(third, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, adept),
        1,
        "the third card drawn is not a second-card trigger and adds no counter"
    );
}

#[test]
fn q130_counter_triggers_thunder_drake_counts_only_the_second_spell() {
    let mut e = engine(
        1_330_500,
        &[
            "thunder_drake",
            "obsessive_search",
            "obsessive_search",
            "obsessive_search",
        ],
        &[],
    );
    let drake = move_ready_to_battlefield(&mut e, 0, "thunder_drake");
    assert!(e.effective_has_keyword(drake, Keyword::Flying));
    ensure_in_hand(&mut e, 0, "obsessive_search");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let first = hand_index_for_card(&e, 0, "obsessive_search");
    semantic::accepted(&mut e, 0, &cast_spell(first, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, drake),
        0,
        "the first spell of the turn does not trigger the second-spell ability"
    );

    ensure_in_hand(&mut e, 0, "obsessive_search");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let second = hand_index_for_card(&e, 0, "obsessive_search");
    semantic::accepted(&mut e, 0, &cast_spell(second, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, drake),
        1,
        "Thunder Drake triggers once on the second spell and not again that turn"
    );
    assert_eq!(
        (e.effective_power(drake), e.effective_toughness(drake)),
        (Some(3), Some(4)),
        "the counter modifies the printed 2/3 body"
    );

    ensure_in_hand(&mut e, 0, "obsessive_search");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let third = hand_index_for_card(&e, 0, "obsessive_search");
    semantic::accepted(&mut e, 0, &cast_spell(third, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, drake),
        1,
        "CR and the pinned ruling: the ability triggers only once each turn"
    );

    // The pinned ruling: casting Thunder Drake itself as the second spell does not trigger,
    // because Thunder Drake was not on the battlefield when that spell was cast.
    let mut self_second = engine(1_330_501, &["thunder_drake", "obsessive_search"], &[]);
    ensure_in_hand(&mut self_second, 0, "obsessive_search");
    give_mana(
        &mut self_second,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let first = hand_index_for_card(&self_second, 0, "obsessive_search");
    semantic::accepted(&mut self_second, 0, &cast_spell(first, vec![]));
    resolve_entire_stack_two_player(&mut self_second);
    ensure_in_hand(&mut self_second, 0, "thunder_drake");
    give_mana(
        &mut self_second,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(&self_second, 0, "thunder_drake");
    let drake_slot = self_second.state.players[0].hand[hand_slot];
    semantic::accepted(&mut self_second, 0, &cast_spell(hand_slot, vec![]));
    resolve_entire_stack_two_player(&mut self_second);
    assert_eq!(
        plus_one_counters(&self_second, drake_slot),
        0,
        "the pinned ruling: Thunder Drake is not on the battlefield when it is cast as the second spell"
    );
}

#[test]
fn q130_counter_triggers_lorescale_coatl_distinguishes_draw_from_hand_movement() {
    let mut e = engine(
        1_330_600,
        &[
            "lorescale_coatl",
            "obsessive_search",
            "divination",
            "recollect",
        ],
        &[],
    );
    let coatl = move_ready_to_battlefield(&mut e, 0, "lorescale_coatl");
    ensure_in_hand(&mut e, 0, "obsessive_search");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let search = hand_index_for_card(&e, 0, "obsessive_search");
    semantic::accepted(&mut e, 0, &cast_spell(search, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, coatl),
        1,
        "one card drawn triggers one counter"
    );

    ensure_in_hand(&mut e, 0, "divination");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let divination = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(divination, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, coatl),
        3,
        "Divination draws two cards and triggers the ability once per draw"
    );

    ensure_in_hand(&mut e, 0, "recollect");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let divination_card = e.state.players[0]
        .graveyard
        .iter()
        .copied()
        .find(|id| e.state.objects[id].card_id == "divination")
        .expect("the resolved Divination is in the graveyard");
    let recollect = hand_index_for_card(&e, 0, "recollect");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(recollect, vec![graveyard_target(divination_card)]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, coatl),
        3,
        "the pinned ruling: moving a card from the graveyard to hand is not a draw"
    );
    assert_eq!(
        e.state.players[0]
            .hand
            .iter()
            .filter(|id| e.state.objects[id].card_id == "divination")
            .count(),
        1,
        "Recollect moved the graveyard Divination into hand"
    );
}

#[test]
fn q130_keyword_grants_canary_simplest_war_spike_changeling_first_strike() {
    let mut e = engine(1_430_100, &["war-spike_changeling"], &[]);
    let changeling = move_ready_to_battlefield(&mut e, 0, "war-spike_changeling");
    assert!(
        e.characteristics(changeling)
            .expect("changeling characteristics")
            .all_creature_types,
        "CR 702.73a: changeling is every creature type"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let grant = activate_ability_for(&e, changeling, 0, vec![]);
    semantic::accepted(&mut e, 0, &grant);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(changeling, Keyword::FirstStrike),
        "{{R}}: the creature gains first strike until end of turn"
    );
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(changeling, Keyword::FirstStrike),
        "CR 514.2: the first-strike grant expires at cleanup"
    );
    assert_eq!(
        (
            e.effective_power(changeling),
            e.effective_toughness(changeling)
        ),
        (Some(3), Some(3)),
        "the printed 3/3 body is unchanged"
    );
}

#[test]
fn q130_keyword_grants_glimmering_angel_shroud_fizzles_the_only_target() {
    let mut e = engine(1_430_200, &["glimmering_angel", "murder", "murder"], &[]);
    let angel = move_ready_to_battlefield(&mut e, 0, "glimmering_angel");
    assert!(e.effective_has_keyword(angel, Keyword::Flying));
    ensure_in_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(murder, target_object(angel)));
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let shroud = activate_ability_for(&e, angel, 0, vec![]);
    semantic::accepted(&mut e, 0, &shroud);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(angel, Keyword::Shroud),
        "the pinned ruling: shroud may be activated in response to targeting"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&angel].zone,
        Zone::Battlefield,
        "CR 608.2b: the only target is illegal on resolution, so Murder fizzles"
    );
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "murder"),
        1,
        "the fizzled Murder still goes to the graveyard"
    );

    ensure_in_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let second = hand_index_for_card(&e, 0, "murder");
    assert!(
        e.apply_scenario_command(0, &cast_spell(second, target_object(angel)))
            .is_err(),
        "a shrouded creature cannot be targeted by a new spell"
    );
    assert!(
        e.state.stack.is_empty(),
        "the rejected cast leaves no spell on the stack"
    );
}

#[test]
fn q130_keyword_grants_kavu_glider_pump_and_flying_expire_together() {
    let mut e = engine(1_430_300, &["kavu_glider"], &[]);
    let kavu = move_ready_to_battlefield(&mut e, 0, "kavu_glider");
    assert_eq!(
        (e.effective_power(kavu), e.effective_toughness(kavu)),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let pump = activate_ability_for(&e, kavu, 0, vec![]);
    semantic::accepted(&mut e, 0, &pump);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(kavu), e.effective_toughness(kavu)),
        (Some(2), Some(2)),
        "{{W}}: the creature gets +0/+1 until end of turn"
    );
    assert!(
        !e.effective_has_keyword(kavu, Keyword::Flying),
        "the pump does not grant flying"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let flying = activate_ability_for(&e, kavu, 1, vec![]);
    semantic::accepted(&mut e, 0, &flying);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(kavu, Keyword::Flying),
        "{{U}}: the creature gains flying until end of turn"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(kavu), e.effective_toughness(kavu)),
        (Some(2), Some(1)),
        "CR 514.2: the +0/+1 pump expires at cleanup"
    );
    assert!(
        !e.effective_has_keyword(kavu, Keyword::Flying),
        "CR 514.2: the flying grant expires at cleanup"
    );
}

#[test]
fn q130_keyword_grants_canary_hardest_pseudodragon_familiar_grants_flying_to_another() {
    let mut e = engine(1_430_400, &["pseudodragon_familiar", "grizzly_bears"], &[]);
    let dragon = move_ready_to_battlefield(&mut e, 0, "pseudodragon_familiar");
    let bears = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        e.effective_has_keyword(dragon, Keyword::Flying),
        "the Dragon's own printed flying is separate from the grant"
    );
    assert!(
        !e.effective_has_keyword(bears, Keyword::Flying),
        "the target does not start with flying"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let grant = activate_ability_for(&e, dragon, 0, target_object(bears));
    semantic::accepted(&mut e, 0, &grant);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(bears, Keyword::Flying),
        "{{2}}{{U}}: target creature gains flying until end of turn"
    );
    assert!(
        e.effective_has_keyword(dragon, Keyword::Flying),
        "the source keeps its own flying"
    );
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(bears, Keyword::Flying),
        "CR 514.2: the granted flying expires at cleanup"
    );
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(2), Some(2)),
        "the grant does not change the target's body"
    );
}
