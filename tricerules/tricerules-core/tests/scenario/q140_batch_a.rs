//! Actual-card scenarios for the queue-v140 three-family batch:
//!
//! * `q140-01-fetch-lands`: Arid Mesa, Bloodstained Mire, Flooded Strand, Marsh Flats,
//!   Misty Rainforest, Polluted Delta, Scalding Tarn, Verdant Catacombs, Windswept Heath,
//!   Wooded Foothills;
//! * `q140-02-kicked-counter-creatures`: Aether Figment, Baloth Gorger, Cragplate Baloth,
//!   Kavu Primarch, Llanowar Elite, Untamed Kavu;
//! * `q140-03-mill-spells`: Brain Freeze, Dream Twist, Glimpse the Unthinkable, Thought Scour.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/601.2c (targets), 118.3/119.4 (life as a cost), 121.1 (draw and mill), 122.1
//! (counters), 508.1/509.1b (combat and evasion), 601.2 (casting), 608.2b (stale targets),
//! 614.1c/614.12 (entry replacements), 701.6 (countering), 701.17a-b (mill), 701.21a
//! (sacrifice as a cost), 701.23b/e (hidden-zone search), 701.24a (shuffle), 702.10 (haste),
//! 702.16 (hexproof), 702.19 (trample), 702.20 (vigilance), 702.33 (kicker), 702.34 (flashback),
//! 702.40 (storm) and 702.51 (convoke).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_event::Ev;

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("cinder_barrens", own),
        deck_with("cinder_barrens", opposing),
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

fn gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn plus_one(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn cast_spell_from_hand(
    e: &mut GameEngine,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    e.state.stack.last().expect("spell on stack").id
}

fn cast_creature(e: &mut GameEngine, card_id: &str, mana: ManaGift, kicked: bool) -> u32 {
    inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    let selections = if kicked {
        vec![CastCostGroupSelection {
            group_index: 0,
            option_index: 0,
            ..Default::default()
        }]
    } else {
        Vec::new()
    };
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, vec![], selections),
    )
    .unwrap_or_else(|error| panic!("kicked={kicked}: cast {card_id}: {error:?}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, card_id)
}

fn fetch_engine(seed: u64, card_id: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("cinder_barrens", &[card_id]),
        deck_with("cinder_barrens", &[]),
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

/// Activate the fetch land, resolve the ability, and return the printed one-card search offer.
fn activate_fetch(
    e: &mut GameEngine,
    card_id: &str,
) -> (
    u32,
    tricerules_proto::ruled::v1::ResolutionChoiceRequired,
    RuledEventBatch,
) {
    let land = relocate_to_battlefield(e, 0, card_id, false);
    let command = activate_ability_for(e, land, 0, vec![]);
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("activate {card_id}: {error}"));
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("opponent passes and the ability resolves");
    let choice = find_resolution_choice(&batch).expect("library-search choice");
    (land, choice, batch)
}

// ── 01 fetch lands ───────────────────────────────────────────────────────

#[test]
fn q140_fetch_canary_arid_mesa_pays_life_sacrifices_and_searches_untapped() {
    let mut e = fetch_engine(140_010_001, "arid_mesa");
    let plains = inject_library_card(&mut e, 0, "plains");
    let mountain = inject_library_card(&mut e, 0, "mountain");
    let island = inject_library_card(&mut e, 0, "island");
    let taiga = inject_library_card(&mut e, 0, "taiga");
    let hand_before = e.state.players[0].hand.len();
    let (land, choice, search_batch) = activate_fetch(&mut e, "arid_mesa");

    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 19, "exactly one life was paid");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!((choice.min, choice.max), (0, 1), "one optional card");
    assert!(choice.candidate_object_ids.contains(&plains));
    assert!(choice.candidate_object_ids.contains(&mountain));
    assert!(
        choice.candidate_object_ids.contains(&taiga),
        "Taiga has the Mountain subtype"
    );
    assert!(
        !choice.candidate_object_ids.contains(&island),
        "Island is not in the printed pair"
    );

    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![plains]))
        .expect("choose Plains");
    let object = e.state.objects.get(&plains).expect("Plains object");
    assert_eq!(object.zone, Zone::Battlefield);
    assert!(!object.tapped, "the found land enters untapped");
    assert_eq!((object.owner, object.controller), (0, 0));
    assert!(e.state.players[0].battlefield.contains(&plains));
    assert!(!e.state.players[0].library.contains(&plains));
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the search does not draw or move any other card"
    );
    assert!(completion.events.iter().any(|event| {
        matches!(
            &event.ev,
            Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
        )
    }));
    assert!(
        search_batch.events.iter().all(|event| {
            !matches!(
                &event.ev,
                Some(Ev::Log(log)) if log.text.to_lowercase().contains("plains")
            )
        }),
        "the hidden search does not name the chosen card publicly before it enters"
    );
    assert!(e.state.pending_resolution.is_none());
}

const FETCHES: &[(&str, [&str; 2])] = &[
    ("arid_mesa", ["plains", "mountain"]),
    ("bloodstained_mire", ["swamp", "mountain"]),
    ("flooded_strand", ["plains", "island"]),
    ("marsh_flats", ["plains", "swamp"]),
    ("misty_rainforest", ["forest", "island"]),
    ("polluted_delta", ["island", "swamp"]),
    ("scalding_tarn", ["island", "mountain"]),
    ("verdant_catacombs", ["swamp", "forest"]),
    ("windswept_heath", ["forest", "plains"]),
    ("wooded_foothills", ["mountain", "forest"]),
];

#[test]
fn q140_fetch_lands_offer_exactly_their_printed_subtype_pairs() {
    // Taiga is a nonbasic land with the Mountain and Forest subtypes; the search is by subtype,
    // not by basic supertype, so it must be a candidate for any pair containing either.
    let taiga_types = ["mountain", "forest"];
    for (index, (id, pair)) in FETCHES.iter().enumerate() {
        let mut e = fetch_engine(140_011_000 + index as u64, id);
        let basics: Vec<(&str, u32)> = ["plains", "island", "swamp", "mountain", "forest"]
            .into_iter()
            .map(|basic| (basic, inject_library_card(&mut e, 0, basic)))
            .collect();
        let taiga = inject_library_card(&mut e, 0, "taiga");
        let (_, choice, _) = activate_fetch(&mut e, id);

        let mut expected: Vec<u32> = basics
            .iter()
            .filter(|(basic, _)| pair.contains(basic))
            .map(|(_, object)| *object)
            .collect();
        if taiga_types.iter().any(|subtype| pair.contains(subtype)) {
            expected.push(taiga);
        }
        expected.sort_unstable();
        let mut actual = choice.candidate_object_ids.clone();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{id}: exactly the printed {pair:?} pair");
    }
}

#[test]
fn q140_fetch_lands_fail_to_find_and_still_shuffle() {
    let mut e = fetch_engine(140_012_001, "arid_mesa");
    let island = inject_library_card(&mut e, 0, "island");
    let swamp = inject_library_card(&mut e, 0, "swamp");
    let hand_before = e.state.players[0].hand.len();
    let battlefield_before = e.state.players[0].battlefield.clone();
    let (land, choice, _) = activate_fetch(&mut e, "arid_mesa");
    assert_eq!((choice.min, choice.max), (0, 1));
    assert!(!choice.candidate_object_ids.contains(&island));
    assert!(!choice.candidate_object_ids.contains(&swamp));

    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("fail to find");
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 19);
    assert!(e.state.players[0].library.contains(&island));
    assert!(e.state.players[0].library.contains(&swamp));
    assert_eq!(e.state.players[0].battlefield, battlefield_before);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert!(completion.events.iter().any(|event| {
        matches!(
            &event.ev,
            Some(Ev::Log(log)) if log.text == "P0 finds no card."
        )
    }));
    assert!(completion.events.iter().any(|event| {
        matches!(
            &event.ev,
            Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
        )
    }));
}

// ── 02 kicked counter creatures ──────────────────────────────────────────

struct KickScenario {
    id: &'static str,
    base: ManaGift,
    total: ManaGift,
    counters: u32,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
}

fn kick_scenarios() -> [KickScenario; 6] {
    [
        KickScenario {
            id: "aether_figment",
            base: ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
            total: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            counters: 2,
            power: 1,
            toughness: 1,
            keywords: &[],
        },
        KickScenario {
            id: "baloth_gorger",
            base: ManaGift {
                g: 2,
                c: 2,
                ..Default::default()
            },
            total: ManaGift {
                g: 2,
                c: 6,
                ..Default::default()
            },
            counters: 3,
            power: 4,
            toughness: 4,
            keywords: &[],
        },
        KickScenario {
            id: "cragplate_baloth",
            base: ManaGift {
                g: 2,
                c: 5,
                ..Default::default()
            },
            total: ManaGift {
                g: 3,
                c: 7,
                ..Default::default()
            },
            counters: 4,
            power: 6,
            toughness: 6,
            keywords: &[Keyword::Hexproof, Keyword::Haste],
        },
        KickScenario {
            id: "kavu_primarch",
            base: ManaGift {
                g: 1,
                c: 3,
                ..Default::default()
            },
            total: ManaGift {
                g: 1,
                c: 7,
                ..Default::default()
            },
            counters: 4,
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Convoke],
        },
        KickScenario {
            id: "llanowar_elite",
            base: ManaGift {
                g: 1,
                ..Default::default()
            },
            total: ManaGift {
                g: 1,
                c: 8,
                ..Default::default()
            },
            counters: 5,
            power: 1,
            toughness: 1,
            keywords: &[Keyword::Trample],
        },
        KickScenario {
            id: "untamed_kavu",
            base: ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            total: ManaGift {
                g: 1,
                c: 4,
                ..Default::default()
            },
            counters: 3,
            power: 2,
            toughness: 2,
            keywords: &[Keyword::Vigilance, Keyword::Trample],
        },
    ]
}

#[test]
fn q140_kicked_canary_baloth_gorger_adds_three_only_when_kicked() {
    for (index, kicked) in [false, true].into_iter().enumerate() {
        let case = kick_scenarios()
            .into_iter()
            .find(|case| case.id == "baloth_gorger")
            .unwrap();
        let mut e = engine(140_020_000 + index as u64, &[], &[]);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(
            &mut e,
            0,
            if kicked {
                gift(&case.total)
            } else {
                gift(&case.base)
            },
        );
        let slot = hand_index_for_card(&e, 0, case.id);
        let selections = if kicked {
            vec![CastCostGroupSelection {
                group_index: 0,
                option_index: 0,
                ..Default::default()
            }]
        } else {
            Vec::new()
        };
        e.apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(slot, vec![], selections),
        )
        .unwrap_or_else(|error| panic!("kicked={kicked}: {error:?}"));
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
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            plus_one(&e, permanent),
            if kicked { case.counters } else { 0 },
            "kicked={kicked}: only a kicked entry gets the printed counters"
        );
        let bonus = if kicked { case.counters } else { 0 };
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.power + bonus), Some(case.toughness + bonus)),
            "kicked={kicked}: the counters are reflected in the body"
        );
    }
}

#[test]
fn q140_kicked_creatures_match_their_printed_bodies_and_keywords() {
    for (index, case) in kick_scenarios().iter().enumerate() {
        for (variant, kicked) in [false, true].into_iter().enumerate() {
            let mut e = engine(140_021_000 + (index * 2 + variant) as u64, &[], &[]);
            let mana = if kicked {
                gift(&case.total)
            } else {
                gift(&case.base)
            };
            let permanent = cast_creature(&mut e, case.id, mana, kicked);
            let bonus = if kicked { case.counters } else { 0 };
            assert_eq!(
                plus_one(&e, permanent),
                if kicked { case.counters } else { 0 },
                "{}: kicked={kicked} counters",
                case.id
            );
            assert_eq!(
                (
                    e.effective_power(permanent),
                    e.effective_toughness(permanent)
                ),
                (Some(case.power + bonus), Some(case.toughness + bonus)),
                "{}: kicked={kicked} body",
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
fn q140_kicked_aether_figment_is_unblockable() {
    let case = kick_scenarios()
        .into_iter()
        .find(|case| case.id == "aether_figment")
        .unwrap();
    let mut e = engine(140_022_001, &[], &[]);
    let figment = cast_creature(&mut e, case.id, gift(&case.total), true);
    // The scenario attacks on the same turn; clear only the turn-based summoning restriction so
    // the printed unblockability itself is what the combat offer exercises.
    e.state
        .objects
        .get_mut(&figment)
        .expect("Aether Figment")
        .summoning_sick = false;
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![figment]))
        .expect("declare the unblockable attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == figment && pair.blocker_id == blocker),
        "Aether Figment cannot be blocked"
    );
}

#[test]
fn q140_kicked_cragplate_baloth_stays_uncountered_and_enters_with_four() {
    let case = kick_scenarios()
        .into_iter()
        .find(|case| case.id == "cragplate_baloth")
        .unwrap();
    let mut e = engine(140_023_001, &[], &[]);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.total));
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            vec![],
            vec![CastCostGroupSelection {
                group_index: 0,
                option_index: 0,
                ..Default::default()
            }],
        ),
    )
    .expect("cast the kicked Baloth");
    let spell = e.state.stack.last().expect("Baloth on the stack").id;
    e.apply_scenario_command(0, &pass()).expect("caster passes");

    inject_card_into_hand(&mut e, 1, "counterspell");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let counter_slot = hand_index_for_card(&e, 1, "counterspell");
    e.apply_scenario_command(
        1,
        &cast_spell(
            counter_slot,
            vec![TargetRef {
                object_id: spell,
                kind: TargetRefKind::Stack as i32,
                group_index: 0,
                ..Default::default()
            }],
        ),
    )
    .expect("counter the Baloth");
    resolve_entire_stack_two_player(&mut e);

    let permanent = battlefield_object_for_card(&e, 0, case.id);
    assert_eq!(plus_one(&e, permanent), 4);
    assert!(e.effective_has_keyword(permanent, Keyword::Hexproof));
    assert!(e.effective_has_keyword(permanent, Keyword::Haste));
    assert!(
        e.state.players[1]
            .graveyard
            .iter()
            .any(|object| e.state.objects[object].card_id == "counterspell"),
        "Counterspell resolved but failed to counter the Baloth"
    );
}

#[test]
fn q140_kicked_creature_put_onto_the_battlefield_is_not_kicked() {
    let mut e = engine(140_024_001, &["baloth_gorger"], &[]);
    let permanent = move_ready_to_battlefield(&mut e, 0, "baloth_gorger");
    assert_eq!(
        plus_one(&e, permanent),
        0,
        "pinned 2024-11-08: a permanent put onto the battlefield without being cast is not kicked"
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(4), Some(4))
    );
}

// ── 03 mill spells ───────────────────────────────────────────────────────

#[test]
fn q140_mill_canary_glimpse_the_unthinkable_mills_exactly_ten() {
    let mut e = engine(140_030_001, &[], &[]);
    let library_before = e.state.players[1].library.len();
    let caster_library = e.state.players[0].library.len();
    let graveyard_before = e.state.players[1].graveyard.len();
    let top: Vec<u32> = e.state.players[1]
        .library
        .iter()
        .take(10)
        .copied()
        .collect();
    cast_spell_from_hand(
        &mut e,
        "glimpse_the_unthinkable",
        ManaGift {
            u: 1,
            b: 1,
            ..Default::default()
        },
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].library.len(), library_before - 10);
    assert_eq!(
        e.state.players[1].graveyard.len(),
        graveyard_before + 10,
        "exactly ten cards were milled"
    );
    for object in top {
        assert!(
            e.state.players[1].graveyard.contains(&object),
            "the top card was milled"
        );
    }
    assert_eq!(
        e.state.players[0].library.len(),
        caster_library,
        "the caster was not milled"
    );
}

#[test]
fn q140_mill_thought_scour_mills_then_draws_in_printed_order() {
    let mut e = engine(140_031_001, &[], &[]);
    let top: Vec<u32> = e.state.players[0].library.iter().take(3).copied().collect();
    let library_before = e.state.players[0].library.len();
    let hand_before = e.state.players[0].hand.len();
    cast_spell_from_hand(
        &mut e,
        "thought_scour",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        target_player(0),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 3,
        "two cards milled and one drawn"
    );
    assert!(e.state.players[0].graveyard.contains(&top[0]));
    assert!(e.state.players[0].graveyard.contains(&top[1]));
    assert!(
        e.state.players[0].hand.contains(&top[2]),
        "the draw happens after the two-card mill"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the injected spell is replaced by the printed draw"
    );
}

#[test]
fn q140_mill_spells_mill_their_printed_counts_to_the_chosen_player() {
    let cases = [
        (
            "brain_freeze",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
            3u32,
        ),
        (
            "dream_twist",
            ManaGift {
                u: 1,
                ..Default::default()
            },
            3u32,
        ),
        (
            "glimpse_the_unthinkable",
            ManaGift {
                u: 1,
                b: 1,
                ..Default::default()
            },
            10u32,
        ),
        (
            "thought_scour",
            ManaGift {
                u: 1,
                ..Default::default()
            },
            2u32,
        ),
    ];
    for (index, (id, mana, count)) in cases.into_iter().enumerate() {
        let mut e = engine(140_032_000 + index as u64, &[], &[]);
        let opponent_library = e.state.players[1].library.len();
        let caster_library = e.state.players[0].library.len();
        let opponent_graveyard = e.state.players[1].graveyard.len();
        cast_spell_from_hand(&mut e, id, gift(&mana), target_player(1));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[1].library.len(),
            opponent_library - count as usize,
            "{id}: exact mill count"
        );
        assert_eq!(
            e.state.players[1].graveyard.len(),
            opponent_graveyard + count as usize,
            "{id}: exact graveyard count excluding the spell"
        );
        assert_eq!(
            e.state.players[0].library.len(),
            caster_library - if id == "thought_scour" { 1 } else { 0 },
            "{id}: only Thought Scour's own draw touches the caster's library"
        );
    }
}

fn cast_flashback(
    e: &mut GameEngine,
    player: i32,
    object: u32,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) {
    give_mana(e, player, mana);
    let generation = e
        .state
        .zone_change_generation
        .get(&object)
        .copied()
        .unwrap_or(0);
    e.apply_scenario_command(
        player,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Flashback as i32,
                targets,
                source: Some(graveyard_cast_source(object, generation)),
                ..Default::default()
            })),
        },
    )
    .unwrap_or_else(|error| panic!("flashback cast: {error}"));
    resolve_entire_stack_two_player(e);
}

#[test]
fn q140_mill_hardest_dream_twist_flashes_back_and_exiles_itself() {
    let mut e = engine(140_033_001, &[], &[]);
    let opponent_library = e.state.players[1].library.len();
    let spell = cast_spell_from_hand(
        &mut e,
        "dream_twist",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library - 3,
        "the hand cast mills three"
    );
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "a normal cast resolves into the graveyard"
    );

    let opponent_library = e.state.players[1].library.len();
    cast_flashback(
        &mut e,
        0,
        spell,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target_player(1),
    );
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library - 3,
        "the flashback cast mills three more"
    );
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Exile,
        "CR 702.34a exiles the flashback spell after resolution"
    );
    assert!(!e.state.players[0].graveyard.contains(&spell));
}

#[test]
fn q140_mill_brain_freeze_storm_copy_mills_again_and_is_not_cast() {
    let mut e = engine(140_034_001, &[], &[]);
    // One earlier spell this turn makes Storm create exactly one copy.
    inject_card_into_hand(&mut e, 0, "divination");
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
    e.apply_scenario_command(0, &cast_spell(divination, vec![]))
        .expect("cast the prelude");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.turn_history.current.spells_cast, 1);

    let opponent_library = e.state.players[1].library.len();
    cast_spell_from_hand(
        &mut e,
        "brain_freeze",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target_player(1),
    );
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the Storm trigger offers the copy's new target");
    assert_eq!(pending.deciding_player, 0);
    e.apply_scenario_command(
        0,
        &submit_resolution_player_choice(vec![e.state.players[1].id]),
    )
    .expect("keep the copy pointed at the same player");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library - 6,
        "the original and the Storm copy each mill three"
    );
    assert_eq!(
        e.state.turn_history.current.spells_cast, 2,
        "the Storm copy is not cast"
    );
}

#[test]
fn q140_mill_thought_scour_fizzles_when_its_player_target_leaves() {
    let decks = Some(vec![
        deck_with("cinder_barrens", &[]),
        deck_with("cinder_barrens", &[]),
        deck_with("cinder_barrens", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        140_035_001,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("three-player engine");
    advance_to_main1_from_game_start(&mut e);
    inject_card_into_hand(&mut e, 0, "thought_scour");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "thought_scour");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(e.state.players[2].id)))
        .expect("cast Thought Scour at the third player");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    e.apply_scenario_command(0, &pass()).expect("P0 passes");
    e.apply_scenario_command(1, &pass()).expect("P1 passes");
    e.apply_scenario_command(2, &concede())
        .expect("P2 concedes");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "CR 608.2b: the fizzled Thought Scour does not draw"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "CR 608.2b: no card is drawn"
    );
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|object| e.state.objects[object].card_id == "thought_scour"),
        "the fizzled spell is in the graveyard"
    );
}
