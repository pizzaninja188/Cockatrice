//! Actual-card scenarios for the queue-v170 cohorts.
//!
//! * `q170-01-kicked-entry-counters`: Urborg Skeleton, Kavu Aggressor, Ardent Soldier,
//!   Pincer Spider.
//! * `q170-02-converge-entry-counters`: Rancorous Archaic, Tajuru Stalwart, Skyrider Elf,
//!   Woodland Wanderer.
//! * `q170-03-cycle-discard-pump`: Flameblade Adept, Grisly Survivor, Hekma Sentinels,
//!   Shadowstorm Vizier.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use super::helpers::mana_gift;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, BlockPair, CastCostGroupSelection, ChoiceKind, RuledCommand,
};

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

fn plus_one(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn kicker_selection() -> Vec<CastCostGroupSelection> {
    vec![CastCostGroupSelection {
        group_index: 0,
        option_index: 0,
        ..Default::default()
    }]
}

fn cast_card(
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

fn cast_creature_with_kicker(
    e: &mut GameEngine,
    card_id: &str,
    payment: ManaGift,
    kicked: bool,
) -> u32 {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card_id);
    let selections = if kicked {
        kicker_selection()
    } else {
        Vec::new()
    };
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, vec![], selections),
    )
    .unwrap_or_else(|error| panic!("kicked={kicked}: cast {card_id}: {error:?}"));
    card
}

fn cast_x(e: &mut GameEngine, card_id: &str, payment: ManaGift, x: u32) -> u32 {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card_id);
    e.apply_scenario_command(0, &cast_spell_x(slot, vec![], x))
        .unwrap_or_else(|error| panic!("cast {card_id} with X={x}: {error:?}"));
    card
}

fn hand_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

fn put_on_top(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_library_card(e, player, card_id);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

fn resolve_top_stack_batch(e: &mut GameEngine) -> tricerules_proto::ruled::v1::RuledEventBatch {
    let first = e.state.priority_player_id();
    let second = if first == e.state.players[0].id {
        e.state.players[1].id
    } else {
        e.state.players[0].id
    };
    e.apply_scenario_command(first, &pass())
        .expect("first player passes");
    e.apply_scenario_command(second, &pass())
        .expect("second player passes")
}

// ---------------------------------------------------------------------------
// q170-01 kicked entry counters.

#[test]
fn q170_canary_simplest_ardent_soldier_counters_only_when_kicked() {
    for (index, kicked) in [false, true].into_iter().enumerate() {
        let mut e = game(170_001_001 + index as u64);
        let payment = if kicked {
            mana_gift(1, 0, 0, 0, 0, 3)
        } else {
            mana_gift(1, 0, 0, 0, 0, 1)
        };
        let card = cast_creature_with_kicker(&mut e, "ardent_soldier", payment, kicked);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "kicked={kicked}: exact printed total"
        );
        assert_eq!(
            e.state
                .stack
                .last()
                .expect("spell")
                .cast_cost_receipts
                .len(),
            usize::from(kicked),
            "kicked={kicked}: one receipt iff the kicker fee was paid"
        );
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, "ardent_soldier");
        assert_eq!(permanent, card);
        assert_eq!(
            plus_one(&e, permanent),
            if kicked { 1 } else { 0 },
            "kicked={kicked}: +1/+1 counter"
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            if kicked {
                (Some(2), Some(3))
            } else {
                (Some(1), Some(2))
            },
            "kicked={kicked}: printed 1/2 body plus counters"
        );
        assert!(
            e.effective_has_keyword(permanent, Keyword::Vigilance),
            "printed Vigilance is independent of kicker"
        );
    }
}

#[test]
fn q170_canary_hardest_urborg_skeleton_kicked_counter_and_regeneration() {
    let mut e = game(170_001_101);
    let card =
        cast_creature_with_kicker(&mut e, "urborg_skeleton", mana_gift(0, 0, 1, 0, 0, 3), true);
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{B}} plus kicker {{3}}"
    );
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell")
            .cast_cost_receipts
            .len(),
        1,
        "one kicker receipt"
    );
    resolve_entire_stack_two_player(&mut e);
    let skeleton = battlefield_object_for_card(&e, 0, "urborg_skeleton");
    assert_eq!(skeleton, card);
    assert_eq!(plus_one(&e, skeleton), 1, "kicked counter on the 0/1");
    assert_eq!(
        (e.effective_power(skeleton), e.effective_toughness(skeleton)),
        (Some(1), Some(2)),
        "kicked 0/1 becomes 1/2"
    );

    give_mana(&mut e, 0, mana_gift(0, 0, 1, 0, 0, 0));
    e.apply_scenario_command(0, &activate_ability_for(&e, skeleton, 0, vec![]))
        .expect("activate {B}: Regenerate this creature");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact {{B}} activation cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&skeleton].regeneration_shields, 1,
        "the activation creates one regeneration shield"
    );

    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(skeleton)))
        .expect("cast lethal Lightning Bolt at the shielded Skeleton");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&skeleton].zone,
        Zone::Battlefield,
        "the regeneration shield replaces lethal destruction"
    );
    assert!(e.state.objects[&skeleton].tapped, "regeneration taps it");
    assert_eq!(
        e.state.objects[&skeleton].regeneration_shields, 0,
        "the shield is consumed"
    );
    assert_eq!(
        e.state.objects[&skeleton].damage, 0,
        "regeneration removes the marked damage"
    );
}

struct KickerCase {
    id: &'static str,
    base: ManaGift,
    kicked: ManaGift,
    base_body: (u32, u32),
    kicked_body: (u32, u32),
    keywords: &'static [Keyword],
}

fn kicker_cases() -> [KickerCase; 4] {
    [
        KickerCase {
            id: "urborg_skeleton",
            base: mana_gift(0, 0, 1, 0, 0, 0),
            kicked: mana_gift(0, 0, 1, 0, 0, 3),
            base_body: (0, 1),
            kicked_body: (1, 2),
            keywords: &[],
        },
        KickerCase {
            id: "kavu_aggressor",
            base: mana_gift(0, 0, 0, 1, 0, 2),
            kicked: mana_gift(0, 0, 0, 1, 0, 6),
            base_body: (3, 2),
            kicked_body: (4, 3),
            keywords: &[],
        },
        KickerCase {
            id: "ardent_soldier",
            base: mana_gift(1, 0, 0, 0, 0, 1),
            kicked: mana_gift(1, 0, 0, 0, 0, 3),
            base_body: (1, 2),
            kicked_body: (2, 3),
            keywords: &[Keyword::Vigilance],
        },
        KickerCase {
            id: "pincer_spider",
            base: mana_gift(0, 0, 0, 0, 1, 2),
            kicked: mana_gift(0, 0, 0, 0, 1, 5),
            base_body: (2, 3),
            kicked_body: (3, 4),
            keywords: &[Keyword::Reach],
        },
    ]
}

#[test]
fn q170_kicked_cards_match_printed_bodies_fees_and_keywords() {
    for (index, case) in kicker_cases().iter().enumerate() {
        for (variant, kicked) in [false, true].into_iter().enumerate() {
            let mut e = game(170_002_000 + (index * 2 + variant) as u64);
            let payment = if kicked { case.kicked } else { case.base };
            let card = cast_creature_with_kicker(&mut e, case.id, payment, kicked);
            assert_eq!(
                pool(&e),
                (0, 0, 0, 0, 0, 0),
                "{}: kicked={kicked}: exact total cost",
                case.id
            );
            assert_eq!(
                e.state
                    .stack
                    .last()
                    .expect("spell")
                    .cast_cost_receipts
                    .len(),
                usize::from(kicked),
                "{}: kicked={kicked}: receipt",
                case.id
            );
            resolve_entire_stack_two_player(&mut e);
            let permanent = battlefield_object_for_card(&e, 0, case.id);
            assert_eq!(permanent, card);
            assert_eq!(
                plus_one(&e, permanent),
                if kicked { 1 } else { 0 },
                "{}: kicked={kicked}: counter",
                case.id
            );
            let expected = if kicked {
                case.kicked_body
            } else {
                case.base_body
            };
            assert_eq!(
                (
                    e.effective_power(permanent),
                    e.effective_toughness(permanent)
                ),
                (Some(expected.0), Some(expected.1)),
                "{}: kicked={kicked}: body",
                case.id
            );
            for keyword in case.keywords {
                assert!(
                    e.effective_has_keyword(permanent, *keyword),
                    "{}: printed {keyword:?}",
                    case.id
                );
            }
        }
    }
}

#[test]
fn q170_kicked_cards_reject_unpayable_kicker_and_preserve_state() {
    for (index, case) in kicker_cases().iter().enumerate() {
        let mut e = game(170_003_000 + index as u64);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.base);
        let hand_before = e.state.players[0].hand.clone();
        let pool_before = pool(&e);
        let battlefield_before = e.state.players[0].battlefield.clone();
        let command_index_before = e.state.command_index;
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(slot, vec![], kicker_selection()),
            )
            .is_err(),
            "{}: base-only mana cannot pay the kicker fee",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand, hand_before,
            "{}: card stays in hand",
            case.id
        );
        assert_eq!(pool(&e), pool_before, "{}: no mana spent", case.id);
        assert_eq!(
            e.state.players[0].battlefield, battlefield_before,
            "{}: no permanent entered",
            case.id
        );
        assert_eq!(
            e.state.command_index, command_index_before,
            "{}: rejected cast did not advance commands",
            case.id
        );
    }
}

#[test]
fn q170_kicked_creatures_preserve_printed_extras() {
    // Kavu Aggressor's printed "This creature can't block." is a source restriction.
    let mut kavu = game(170_004_001);
    let attacker = inject_creature_on_battlefield(&mut kavu, 0, "grizzly_bears");
    inject_library_card(&mut kavu, 1, "kavu_aggressor");
    let restricted = move_ready_to_battlefield(&mut kavu, 1, "kavu_aggressor");
    let ordinary = inject_creature_on_battlefield(&mut kavu, 1, "grizzly_bears");
    kavu.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut kavu);
    kavu.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    pass_both_players(&mut kavu);
    let legal = &kavu.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == restricted),
        "Kavu Aggressor is not offered as a blocker"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == ordinary),
        "an ordinary creature is still offered"
    );
    assert!(
        kavu.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: restricted,
            }]),
        )
        .is_err(),
        "the engine rejects Kavu Aggressor blocking"
    );

    // Pincer Spider's printed Reach lets it block a flying attacker.
    let mut spider_engine = game(170_004_002);
    let flyer = inject_creature_on_battlefield(&mut spider_engine, 0, "storm_crow");
    inject_library_card(&mut spider_engine, 1, "pincer_spider");
    let spider = move_ready_to_battlefield(&mut spider_engine, 1, "pincer_spider");
    spider_engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut spider_engine);
    spider_engine
        .apply_scenario_command(0, &declare_attackers(vec![flyer]))
        .expect("declare flying attacker");
    pass_both_players(&mut spider_engine);
    let legal = &spider_engine.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == flyer && pair.blocker_id == spider),
        "Pincer Spider's Reach is offered against a flyer"
    );

    // Ardent Soldier's printed Vigilance leaves it untapped when it attacks.
    let mut soldier_engine = game(170_004_003);
    let soldier = cast_creature_with_kicker(
        &mut soldier_engine,
        "ardent_soldier",
        mana_gift(1, 0, 0, 0, 0, 1),
        false,
    );
    resolve_entire_stack_two_player(&mut soldier_engine);
    assert_eq!(
        soldier,
        battlefield_object_for_card(&soldier_engine, 0, "ardent_soldier")
    );
    soldier_engine
        .state
        .objects
        .get_mut(&soldier)
        .expect("Ardent Soldier")
        .summoning_sick = false;
    soldier_engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut soldier_engine);
    soldier_engine
        .apply_scenario_command(0, &declare_attackers(vec![soldier]))
        .expect("declare Ardent Soldier as attacker");
    assert!(
        !soldier_engine.state.objects[&soldier].tapped,
        "Vigilance keeps it untapped"
    );
}

#[test]
fn q170_kicked_creature_not_cast_has_no_counter() {
    for (index, case) in kicker_cases().iter().enumerate() {
        let mut e = game(170_005_000 + index as u64);
        inject_library_card(&mut e, 0, case.id);
        let permanent = move_ready_to_battlefield(&mut e, 0, case.id);
        assert_eq!(
            plus_one(&e, permanent),
            0,
            "{}: a permanent put onto the battlefield without being cast is not kicked",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.base_body.0), Some(case.base_body.1)),
            "{}: printed base body without counters",
            case.id
        );
    }
}

// ---------------------------------------------------------------------------
// q170-02 converge entry counters.

#[test]
fn q170_canary_simplest_tajuru_stalwart_counts_colors_spent() {
    for (index, (payment, expected, body)) in [
        (mana_gift(0, 0, 0, 0, 3, 0), 1u32, (1u32, 2u32)),
        (mana_gift(1, 1, 0, 0, 1, 0), 3, (3, 4)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(170_011_001 + index as u64);
        let card = cast_card(&mut e, 0, "tajuru_stalwart", payment, vec![]);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{2}}{{G}}");
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, "tajuru_stalwart");
        assert_eq!(permanent, card);
        assert_eq!(
            plus_one(&e, permanent),
            expected,
            "one counter per color of mana spent"
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(body.0), Some(body.1)),
            "printed 0/1 body plus counters"
        );
    }
}

#[test]
fn q170_canary_hardest_skyrider_elf_x_and_five_colors() {
    for (index, (x, payment, expected)) in [
        (0u32, mana_gift(0, 1, 0, 0, 1, 0), 2u32),
        (3, mana_gift(1, 1, 1, 1, 1, 0), 5),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(170_011_101 + index as u64);
        let card = cast_x(&mut e, "skyrider_elf", payment, x);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "X={x}: exact printed {{X}}{{G}}{{U}} total"
        );
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, "skyrider_elf");
        assert_eq!(permanent, card);
        assert_eq!(
            plus_one(&e, permanent),
            expected,
            "X={x}: counters count colors spent, not X"
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(expected), Some(expected)),
            "the printed 0/0 enters with the counters"
        );
        assert!(
            e.effective_has_keyword(permanent, Keyword::Flying),
            "printed Flying is independent of converge"
        );
    }
}

struct ConvergeCase {
    id: &'static str,
    x: u32,
    payment: ManaGift,
    counters: u32,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
}

fn converge_cases() -> [ConvergeCase; 9] {
    [
        ConvergeCase {
            id: "rancorous_archaic",
            x: 0,
            payment: mana_gift(0, 0, 0, 0, 0, 5),
            counters: 0,
            power: 2,
            toughness: 2,
            keywords: &[Keyword::Reach, Keyword::Trample],
        },
        ConvergeCase {
            id: "rancorous_archaic",
            x: 0,
            payment: mana_gift(0, 0, 0, 0, 5, 0),
            counters: 1,
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Reach, Keyword::Trample],
        },
        ConvergeCase {
            id: "rancorous_archaic",
            x: 0,
            payment: mana_gift(1, 1, 1, 1, 1, 0),
            counters: 5,
            power: 7,
            toughness: 7,
            keywords: &[Keyword::Reach, Keyword::Trample],
        },
        ConvergeCase {
            id: "tajuru_stalwart",
            x: 0,
            payment: mana_gift(0, 0, 0, 0, 1, 2),
            counters: 1,
            power: 1,
            toughness: 2,
            keywords: &[],
        },
        ConvergeCase {
            id: "tajuru_stalwart",
            x: 0,
            payment: mana_gift(0, 1, 0, 0, 1, 1),
            counters: 2,
            power: 2,
            toughness: 3,
            keywords: &[],
        },
        ConvergeCase {
            id: "skyrider_elf",
            x: 1,
            payment: mana_gift(1, 1, 0, 0, 1, 0),
            counters: 3,
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Flying],
        },
        ConvergeCase {
            id: "skyrider_elf",
            x: 0,
            payment: mana_gift(0, 1, 0, 0, 1, 0),
            counters: 2,
            power: 2,
            toughness: 2,
            keywords: &[Keyword::Flying],
        },
        ConvergeCase {
            id: "woodland_wanderer",
            x: 0,
            payment: mana_gift(0, 0, 0, 0, 4, 0),
            counters: 1,
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Vigilance, Keyword::Trample],
        },
        ConvergeCase {
            id: "woodland_wanderer",
            x: 0,
            payment: mana_gift(1, 1, 1, 0, 1, 0),
            counters: 4,
            power: 6,
            toughness: 6,
            keywords: &[Keyword::Vigilance, Keyword::Trample],
        },
    ]
}

#[test]
fn q170_converge_cards_count_colors_and_keep_bodies() {
    for (index, case) in converge_cases().iter().enumerate() {
        let mut e = game(170_012_000 + index as u64);
        let card = if case.x == 0 {
            cast_card(&mut e, 0, case.id, case.payment, vec![])
        } else {
            cast_x(&mut e, case.id, case.payment, case.x)
        };
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: case {index}: exact total cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(permanent, card);
        assert_eq!(
            plus_one(&e, permanent),
            case.counters,
            "{}: case {index}: color count",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.power), Some(case.toughness)),
            "{}: case {index}: body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(permanent, *keyword),
                "{}: case {index}: printed {keyword:?}",
                case.id
            );
        }
    }
}

#[test]
fn q170_converge_noncast_entry_has_zero_counters() {
    for (index, (id, base_power, base_toughness)) in [
        ("rancorous_archaic", 2u32, 2u32),
        ("tajuru_stalwart", 0, 1),
        ("skyrider_elf", 0, 0),
        ("woodland_wanderer", 2, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(170_013_000 + index as u64);
        inject_library_card(&mut e, 0, id);
        if (base_power, base_toughness) == (0, 0) {
            // The printed 0/0 dies immediately on entry when no counters are added.
            let graveyard_before = e.state.players[0].graveyard.clone();
            let player_id = e.state.players[0].id;
            e.enable_dev_commands();
            e.apply_scenario_command(
                player_id,
                &RuledCommand {
                    cmd: Some(Cmd::DevCommand(tricerules_proto::ruled::v1::DevCommand {
                        target_player_id: player_id,
                        dev: Some(tricerules_proto::ruled::v1::dev_command::Dev::MoveCard(
                            tricerules_proto::ruled::v1::DevMoveCard {
                                card_name: "Skyrider Elf".into(),
                                zone: tricerules_proto::ruled::v1::DevZone::Battlefield as i32,
                                ready: true,
                            },
                        )),
                    })),
                },
            )
            .expect("move Skyrider Elf onto the battlefield without casting it");
            let permanent = *e.state.players[0]
                .graveyard
                .iter()
                .find(|oid| {
                    !graveyard_before.contains(oid)
                        && e.state.objects[oid].card_id == "skyrider_elf"
                })
                .expect("the 0/0 entered and died with zero counters");
            assert_eq!(
                plus_one(&e, permanent),
                0,
                "{id}: no mana was spent to cast a non-cast permanent"
            );
            assert_eq!(
                e.state.objects[&permanent].zone,
                Zone::Graveyard,
                "{id}: the printed 0/0 dies with zero counters"
            );
            continue;
        }
        let permanent = move_ready_to_battlefield(&mut e, 0, id);
        assert_eq!(
            plus_one(&e, permanent),
            0,
            "{id}: no mana was spent to cast a non-cast permanent"
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(base_power), Some(base_toughness)),
            "{id}: printed base body with zero counters"
        );
    }
}

#[test]
fn q170_converge_rejects_illegal_payment_preserving_state() {
    for (index, (id, payment)) in [
        ("rancorous_archaic", mana_gift(0, 0, 0, 0, 0, 4)),
        ("tajuru_stalwart", mana_gift(0, 0, 0, 0, 0, 3)),
        ("woodland_wanderer", mana_gift(0, 0, 0, 0, 0, 4)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(170_014_000 + index as u64);
        inject_card_into_hand(&mut e, 0, id);
        give_mana(&mut e, 0, payment);
        let hand_before = e.state.players[0].hand.clone();
        let pool_before = pool(&e);
        let battlefield_before = e.state.players[0].battlefield.clone();
        let slot = hand_index_for_card(&e, 0, id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{id}: the printed colored requirement or cost cannot be paid"
        );
        assert_eq!(
            e.state.players[0].hand, hand_before,
            "{id}: card stays in hand"
        );
        assert_eq!(pool(&e), pool_before, "{id}: no mana spent");
        assert_eq!(
            e.state.players[0].battlefield, battlefield_before,
            "{id}: nothing entered"
        );
    }
}

#[test]
fn q170_converge_cast_without_paying_mana_spends_zero_colors() {
    let mut e = game(170_015_001);
    let _forest = put_on_top(&mut e, 0, "forest");
    let stalwart = put_on_top(&mut e, 0, "tajuru_stalwart");
    cast_card(
        &mut e,
        0,
        "maelstrom_colossus",
        mana_gift(0, 0, 0, 0, 0, 8),
        vec![],
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "Maelstrom Colossus {{8}}");
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Cascade offers the cheaper nonland Tajuru Stalwart");
    assert_eq!(pending.deciding_player, 0);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    assert_eq!(pending.presentation.candidates, [stalwart]);
    let prompt = pending.resolution_prompt_id.get();
    let generation = e.state.zone_change_generation[&stalwart];
    let action = e.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == stalwart)
        .cloned()
        .expect("Cascade publishes the qualifying free cast");
    let announcement = rv1::CastSpell {
        source: Some(exile_cast_source(stalwart, generation)),
        face_index: action.face_index,
        cast_method: action.cast_method,
        casting_permission_id: action.casting_permission_id,
        ..Default::default()
    };
    let command = RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
            resolution_prompt_id: prompt,
            decision: rv1::ResolutionChoiceDecision::CastSpell as i32,
            cast_spell: Some(announcement),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command)
        .expect("cast Tajuru Stalwart for free through cascade");
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "tajuru_stalwart");
    assert_eq!(
        plus_one(&e, permanent),
        0,
        "a spell cast without paying mana spends zero colors of mana"
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(0), Some(1)),
        "printed 0/1 base body with no counters"
    );
}

// ---------------------------------------------------------------------------
// q170-03 cycle/discard pump.

#[test]
fn q170_canary_simplest_hekma_sentinels_pumps_on_cycle_before_draw() {
    let mut e = game(170_021_001);
    let permanent = cast_card(
        &mut e,
        0,
        "hekma_sentinels",
        mana_gift(0, 1, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{2}}{{U}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        permanent,
        battlefield_object_for_card(&e, 0, "hekma_sentinels")
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(2), Some(3)),
        "printed 2/3 body"
    );

    let drawn = put_on_top(&mut e, 0, "grizzly_bears");
    let angelsong = inject_card_into_hand(&mut e, 0, "angelsong");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability(&e, angelsong, 0))
        .expect("cycle Angelsong for {2}");
    assert_eq!(
        e.state.objects[&angelsong].zone,
        Zone::Graveyard,
        "the cycling cost discards the card before the ability resolves"
    );
    assert!(!e.state.players[0].hand.contains(&angelsong));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact cycling {{2}}");
    assert_eq!(
        e.state.objects[&drawn].zone,
        Zone::Library,
        "the cycling draw has not resolved yet"
    );
    assert_eq!(
        e.state
            .stack
            .iter()
            .filter(|item| item.is_triggered)
            .count(),
        1,
        "cycling one card creates exactly one pump trigger"
    );
    assert!(
        e.state.stack.last().expect("top of stack").is_triggered,
        "the discard trigger is above the cycling ability"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&drawn].zone,
        Zone::Hand,
        "the cycling draw resolves after the trigger"
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(3), Some(4)),
        "the printed +1/+1 pump applies"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(2), Some(3)),
        "the pump ends at cleanup"
    );
}

#[test]
fn q170_canary_hardest_flameblade_adept_menace_cycle_and_discard() {
    let mut e = game(170_021_101);
    let permanent = cast_card(
        &mut e,
        0,
        "flameblade_adept",
        mana_gift(0, 0, 0, 1, 0, 0),
        vec![],
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{R}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        permanent,
        battlefield_object_for_card(&e, 0, "flameblade_adept")
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(1), Some(2)),
        "printed 1/2 body"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::Menace),
        "printed Menace"
    );

    let angelsong = inject_card_into_hand(&mut e, 0, "angelsong");
    put_on_top(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability(&e, angelsong, 0))
        .expect("cycle Angelsong");
    assert_eq!(
        e.state
            .stack
            .iter()
            .filter(|item| item.is_triggered)
            .count(),
        1,
        "cycling triggers only once even though the wording says cycle or discard"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(2), Some(2)),
        "one cycling pump +1/+0"
    );

    // Pure discard: Careful Study discards two cards at once and creates two triggers.
    let mut discard_engine = game(170_021_102);
    let adept = cast_card(
        &mut discard_engine,
        0,
        "flameblade_adept",
        mana_gift(0, 0, 0, 1, 0, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut discard_engine);
    let drawn_a = put_on_top(&mut discard_engine, 0, "grizzly_bears");
    let drawn_b = put_on_top(&mut discard_engine, 0, "storm_crow");
    let study = inject_card_into_hand(&mut discard_engine, 0, "careful_study");
    give_mana(&mut discard_engine, 0, mana_gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&discard_engine, 0, "careful_study");
    discard_engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Careful Study");
    let batch = resolve_top_stack_batch(&mut discard_engine);
    let choice = find_resolution_choice(&batch).expect("Careful Study discard choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!((choice.min, choice.max), (2, 2));
    discard_engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![drawn_a, drawn_b]))
        .expect("discard the two drawn cards");
    resolve_entire_stack_two_player(&mut discard_engine);
    assert_eq!(discard_engine.state.objects[&study].zone, Zone::Graveyard);
    assert_eq!(discard_engine.state.objects[&drawn_a].zone, Zone::Graveyard);
    assert_eq!(discard_engine.state.objects[&drawn_b].zone, Zone::Graveyard);
    assert_eq!(
        (
            discard_engine.effective_power(adept),
            discard_engine.effective_toughness(adept)
        ),
        (Some(3), Some(2)),
        "discarding two cards creates two +1/+0 triggers"
    );
}

struct PumpCase {
    id: &'static str,
    payment: ManaGift,
    base_body: (u32, u32),
    delta: (u32, u32),
    keywords: &'static [Keyword],
}

fn pump_cases() -> [PumpCase; 4] {
    [
        PumpCase {
            id: "flameblade_adept",
            payment: mana_gift(0, 0, 0, 1, 0, 0),
            base_body: (1, 2),
            delta: (1, 0),
            keywords: &[Keyword::Menace],
        },
        PumpCase {
            id: "grisly_survivor",
            payment: mana_gift(0, 0, 1, 0, 0, 2),
            base_body: (2, 3),
            delta: (2, 0),
            keywords: &[],
        },
        PumpCase {
            id: "hekma_sentinels",
            payment: mana_gift(0, 1, 0, 0, 0, 2),
            base_body: (2, 3),
            delta: (1, 1),
            keywords: &[],
        },
        PumpCase {
            id: "shadowstorm_vizier",
            payment: mana_gift(0, 1, 1, 0, 0, 0),
            base_body: (1, 3),
            delta: (1, 1),
            keywords: &[Keyword::Flying],
        },
    ]
}

#[test]
fn q170_cycle_discard_cards_match_printed_pumps_and_keywords() {
    for (index, case) in pump_cases().iter().enumerate() {
        let mut e = game(170_022_000 + index as u64);
        let permanent = cast_card(&mut e, 0, case.id, case.payment, vec![]);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(permanent, battlefield_object_for_card(&e, 0, case.id));
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.base_body.0), Some(case.base_body.1)),
            "{}: printed base body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(permanent, *keyword),
                "{}: printed {keyword:?}",
                case.id
            );
        }
        let drawn = put_on_top(&mut e, 0, "grizzly_bears");
        let angelsong = inject_card_into_hand(&mut e, 0, "angelsong");
        give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
        e.apply_scenario_command(0, &hand_ability(&e, angelsong, 0))
            .unwrap_or_else(|error| panic!("{}: cycle Angelsong: {error:?}", case.id));
        assert_eq!(
            e.state.objects[&angelsong].zone,
            Zone::Graveyard,
            "{}: cycling discards its card as cost",
            case.id
        );
        assert_eq!(
            e.state
                .stack
                .iter()
                .filter(|item| item.is_triggered)
                .count(),
            1,
            "{}: one trigger for cycling one card",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&drawn].zone,
            Zone::Hand,
            "{}: the cycling draw resolves",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (
                Some(case.base_body.0 + case.delta.0),
                Some(case.base_body.1 + case.delta.1)
            ),
            "{}: printed pump",
            case.id
        );
        end_active_turn(&mut e, 0);
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.base_body.0), Some(case.base_body.1)),
            "{}: pump expires at cleanup",
            case.id
        );
    }
}

#[test]
fn q170_cycle_or_discard_triggers_once_per_card_and_ignores_opponents() {
    // A two-card discard creates one trigger per discarded card for each printed pump value.
    for (index, case) in pump_cases().iter().enumerate() {
        let mut e = game(170_023_000 + index as u64);
        let permanent = cast_card(&mut e, 0, case.id, case.payment, vec![]);
        resolve_entire_stack_two_player(&mut e);
        let drawn_a = put_on_top(&mut e, 0, "grizzly_bears");
        let drawn_b = put_on_top(&mut e, 0, "storm_crow");
        let study = inject_card_into_hand(&mut e, 0, "careful_study");
        give_mana(&mut e, 0, mana_gift(0, 1, 0, 0, 0, 0));
        let slot = hand_index_for_card(&e, 0, "careful_study");
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast Careful Study");
        let batch = resolve_top_stack_batch(&mut e);
        let choice = find_resolution_choice(&batch).expect("discard choice");
        assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
        e.apply_scenario_command(0, &submit_resolution_choice(vec![drawn_a, drawn_b]))
            .expect("discard two cards");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&study].zone, Zone::Graveyard);
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (
                Some(case.base_body.0 + 2 * case.delta.0),
                Some(case.base_body.1 + 2 * case.delta.1)
            ),
            "{}: two discarded cards create two triggers",
            case.id
        );
    }

    // The opponent discarding a card does not pump this controller's creature.
    let mut e = game(170_023_901);
    let sentinels = cast_card(
        &mut e,
        0,
        "hekma_sentinels",
        mana_gift(0, 1, 0, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent in main 1");
    let fodder = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    let thrills = inject_card_into_hand(&mut e, 1, "thrill_of_possibility");
    give_mana(&mut e, 1, mana_gift(0, 0, 0, 1, 0, 1));
    let fodder_slot = hand_index_for_card(&e, 1, "grizzly_bears");
    let slot = hand_index_for_card(&e, 1, "thrill_of_possibility");
    e.apply_scenario_command(
        1,
        &cast_spell_with_costs(
            slot,
            vec![],
            vec![hand_cost_selection(0, fodder_slot as u32)],
        ),
    )
    .expect("opponent casts the instant Thrill of Possibility, discarding a card");
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the opponent discarded the additional-cost card"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&thrills].zone, Zone::Graveyard);
    assert_eq!(
        (
            e.effective_power(sentinels),
            e.effective_toughness(sentinels)
        ),
        (Some(2), Some(3)),
        "an opponent's discard does not trigger the controller-only ability"
    );
}

#[test]
fn q170_cleanup_step_discard_still_triggers_the_pump() {
    let mut e = game(170_023_950);
    let sentinels = cast_card(
        &mut e,
        0,
        "hekma_sentinels",
        mana_gift(0, 1, 0, 0, 0, 2),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    for _ in 0..8 {
        inject_card_into_hand(&mut e, 0, "forest");
    }
    assert_eq!(e.state.players[0].hand.len(), 8);
    e.state.turn_step = tricerules_core::TurnStep::EndStep;
    let active = e.state.active_player_id();
    let opponent = e.state.players[1].id;
    e.apply_scenario_command(active, &pass())
        .expect("active player passes end step");
    e.apply_scenario_command(opponent, &pass())
        .expect("opponent passes end step into cleanup");
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::Cleanup);
    assert_eq!(e.state.cleanup_discard_player, Some(active));
    e.apply_scenario_command(active, &discard_cleanup_batch(vec![0]))
        .expect("discard one card in cleanup");
    assert_eq!(e.state.cleanup_discard_player, None);
    assert_eq!(
        e.state
            .stack
            .iter()
            .filter(|item| item.is_triggered)
            .count(),
        1,
        "a cleanup-step discard triggers the printed pump"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(sentinels),
            e.effective_toughness(sentinels)
        ),
        (Some(3), Some(4)),
        "the trigger resolves during cleanup"
    );
}
