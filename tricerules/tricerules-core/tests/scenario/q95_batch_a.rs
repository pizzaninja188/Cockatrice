//! Actual-card scenarios for the queue-v95 card data.
//!
//! Module 1 covers the six affinity parameter cases, module 2 the four kicker entry-counter
//! creatures, and module 3 the three "This creature enters tapped." creatures with one printed
//! keyword. Every expectation is a printed Oracle value or a Comprehensive Rules citation, never
//! a value read back from the engine.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::CastCostGroupSelection;

fn engine(seed: u64, player0: &str, player1: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with(player0, &["grizzly_bears"]),
        deck_with(player1, &["grizzly_bears"]),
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn generic_cost_reduction(e: &mut GameEngine, card_id: &str) -> u32 {
    let hand_index = hand_index_for_card(e, 0, card_id) as u32;
    let batch = e.initial_response_batch();
    batch.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == hand_index)
        .unwrap_or_else(|| panic!("missing cast action for {card_id}"))
        .generic_cost_reduction
}

/// Place `count` permanents with the given card id on `player`'s battlefield.
fn inject(e: &mut GameEngine, player: usize, card_id: &str, count: usize) {
    for _ in 0..count {
        inject_permanent_on_battlefield(e, player, card_id);
    }
}

/// Count the +1/+1 counters on a permanent.
fn plus_one_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&tricerules_cards::CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

// ══ 01 Affinity lands and enchantments ═══════════════════════════════════

struct AffinityCase {
    id: &'static str,
    /// The permanent class this card's affinity counts.
    counting_permanent: &'static str,
    /// The matching mana gifts.
    full: ManaGift,
    with_two: ManaGift,
    colored_only: ManaGift,
    generic: u32,
    body: (u32, u32),
    keywords: &'static [Keyword],
}

fn affinity_cases() -> Vec<AffinityCase> {
    vec![
        AffinityCase {
            id: "myr_enforcer",
            counting_permanent: "short_sword",
            full: ManaGift {
                c: 7,
                ..Default::default()
            },
            with_two: ManaGift {
                c: 5,
                ..Default::default()
            },
            colored_only: ManaGift::default(),
            generic: 7,
            body: (4, 4),
            keywords: &[],
        },
        AffinityCase {
            id: "frogmite",
            counting_permanent: "short_sword",
            full: ManaGift {
                c: 4,
                ..Default::default()
            },
            with_two: ManaGift {
                c: 2,
                ..Default::default()
            },
            colored_only: ManaGift::default(),
            generic: 4,
            body: (2, 2),
            keywords: &[],
        },
        AffinityCase {
            id: "tangle_golem",
            counting_permanent: "forest",
            full: ManaGift {
                c: 7,
                ..Default::default()
            },
            with_two: ManaGift {
                c: 5,
                ..Default::default()
            },
            colored_only: ManaGift::default(),
            generic: 7,
            body: (5, 4),
            keywords: &[],
        },
        AffinityCase {
            id: "oxidda_golem",
            counting_permanent: "mountain",
            full: ManaGift {
                c: 6,
                ..Default::default()
            },
            with_two: ManaGift {
                c: 4,
                ..Default::default()
            },
            colored_only: ManaGift::default(),
            generic: 6,
            body: (3, 2),
            keywords: &[Keyword::Haste],
        },
        AffinityCase {
            id: "razor_golem",
            counting_permanent: "plains",
            full: ManaGift {
                c: 6,
                ..Default::default()
            },
            with_two: ManaGift {
                c: 4,
                ..Default::default()
            },
            colored_only: ManaGift::default(),
            generic: 6,
            body: (3, 4),
            keywords: &[Keyword::Vigilance],
        },
        AffinityCase {
            id: "brine_giant",
            counting_permanent: "spirited_companion",
            full: ManaGift {
                u: 1,
                c: 6,
                ..Default::default()
            },
            with_two: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            colored_only: ManaGift {
                u: 1,
                ..Default::default()
            },
            generic: 6,
            body: (5, 6),
            keywords: &[],
        },
    ]
}

#[test]
fn q95_affinity_canary_simplest_myr_enforcer_casts_for_printed_cost_with_no_artifacts() {
    let mut e = engine(95_010_000, "plains", "island");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            c: 7,
            ..Default::default()
        }),
    );
    inject_card_into_hand(&mut e, 0, "myr_enforcer");
    assert_eq!(
        generic_cost_reduction(&mut e, "myr_enforcer"),
        0,
        "no artifacts means no reduction"
    );
    let spell = hand_index_for_card(&e, 0, "myr_enforcer");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Myr Enforcer");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cost");
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "myr_enforcer");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(4), Some(4)),
        "printed 4/4"
    );
    assert!(e.state.objects[&permanent].zone == Zone::Battlefield);
}

#[test]
fn q95_affinity_canary_hardest_brine_giant_counts_only_its_own_enchantments_and_keeps_the_pip() {
    // Brine Giant is the hardest member: the only colored card, and the only one whose counting
    // class is neither an artifact nor a basic-land subtype.
    let mut e = engine(95_011_000, "island", "mountain");
    // Two enchantments you control count; three on the opponent's side do not.
    inject(&mut e, 0, "spirited_companion", 2);
    inject(&mut e, 1, "spirited_companion", 3);
    inject_card_into_hand(&mut e, 0, "brine_giant");
    assert_eq!(
        generic_cost_reduction(&mut e, "brine_giant"),
        2,
        "only your two enchantments reduce the generic cost"
    );
    // The pinned 2020-01-24 ruling: the blue pip is never reduced.
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            u: 1,
            c: 4,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "brine_giant");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Brine Giant");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the blue pip and the two-reduced generic were paid exactly"
    );
    // Pinned 2020-01-24 ruling 3: only 5 mana was paid, yet the spell on the stack still has
    // mana value 7. Reading the stack permanent's derived characteristics is what makes this
    // falsifiable: an implementation that folded the reduction into the spell's mana value
    // would report 5 here and fail, even though the pool assertion above still passed.
    let stack = e.state.stack.last().expect("Brine Giant on the stack").id;
    assert_eq!(
        e.characteristics(stack)
            .expect("stack characteristics")
            .mana_value,
        7,
        "CR 202.3: the reduction changes the total cost, never the spell's mana value"
    );
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "brine_giant");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(5), Some(6)),
        "printed 5/6"
    );
}

#[test]
fn q95_affinity_cards_count_only_their_own_class_you_control() {
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(95_020_000 + index as u64, "plains", "island");
        inject(&mut e, 0, case.counting_permanent, 2);
        // A permanent of a different class on your side must not count.
        let decoy = match case.id {
            "tangle_golem" | "oxidda_golem" | "razor_golem" => "short_sword",
            _ => "forest",
        };
        inject(&mut e, 0, decoy, 2);
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            2,
            "{}: only the two matching permanents reduce the cost",
            case.id
        );
        give_mana(&mut e, 0, gift(&case.with_two));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: reduced cast: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: paid the reduced total exactly",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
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

#[test]
fn q95_affinity_cards_ignore_opponents_permanents() {
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(95_030_000 + index as u64, "plains", "island");
        inject(&mut e, 1, case.counting_permanent, 5);
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            0,
            "{}: an opponent's permanents never reduce your cost",
            case.id
        );
        // With no reduction the full printed cost is the only legal payment.
        give_mana(&mut e, 0, gift(&case.colored_only));
        let spell = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(spell, vec![]))
                .is_err(),
            "{}: the missing generic cannot be paid",
            case.id
        );
        assert_eq!(
            pool(&e),
            (
                case.colored_only.w,
                case.colored_only.u,
                case.colored_only.b,
                case.colored_only.r,
                case.colored_only.g,
                case.colored_only.c
            ),
            "{}: the rejected cast spends no mana",
            case.id
        );
        give_mana(
            &mut e,
            0,
            gift(&ManaGift {
                c: case.generic,
                ..Default::default()
            }),
        );
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: full-cost cast: {error:?}", case.id));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}", case.id);
    }
}

#[test]
fn q95_affinity_cards_floor_at_zero_and_never_require_negative_generic() {
    // CR 601.2f / 118.7: a cost cannot go below zero. Extra matches are simply wasted.
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(95_040_000 + index as u64, "plains", "island");
        inject(
            &mut e,
            0,
            case.counting_permanent,
            case.generic as usize + 3,
        );
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            case.generic + 3,
            "{}: every matching permanent is counted before the floor applies",
            case.id
        );
        give_mana(&mut e, 0, gift(&case.colored_only));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: colored-only cast: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: only the colored pips remained payable",
            case.id
        );
    }
}

#[test]
fn q95_affinity_cards_leave_opponent_hidden_zones_and_life_untouched() {
    for (index, case) in affinity_cases().into_iter().enumerate() {
        let mut e = engine(95_050_000 + index as u64, "plains", "island");
        let opponent_hand = e.state.players[1].hand.len();
        let opponent_library = e.state.players[1].library.len();
        give_mana(&mut e, 0, gift(&case.full));
        inject_card_into_hand(&mut e, 0, case.id);
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[1].hand.len(),
            opponent_hand,
            "{}: opponent hand unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opponent_library,
            "{}: opponent library unchanged",
            case.id
        );
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    }
}

// ══ 02 Kicker entry counters ═════════════════════════════════════════════

fn mana_kicker() -> Vec<CastCostGroupSelection> {
    vec![CastCostGroupSelection {
        group_index: 0,
        option_index: 0,
        ..Default::default()
    }]
}

struct KickerCase {
    id: &'static str,
    /// Printed mana cost; asserted against the parsed definition so a transcription slip in this
    /// table cannot silently diverge from the card file.
    mana: &'static str,
    /// Total mana needed when kicked, spelled out as a gift.
    kicked_total: ManaGift,
    base_total: ManaGift,
    body: (u32, u32),
    /// Expected body when kicked: the printed body plus two +1/+1 counters.
    kicked_body: (u32, u32),
}

fn kicker_cases() -> Vec<KickerCase> {
    vec![
        KickerCase {
            id: "academy_drake",
            mana: "{2}{U}",
            kicked_total: ManaGift {
                u: 1,
                c: 6,
                ..Default::default()
            },
            base_total: ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 2),
            kicked_body: (4, 4),
        },
        KickerCase {
            id: "shalais_acolyte",
            mana: "{4}{W}",
            kicked_total: ManaGift {
                w: 1,
                g: 1,
                c: 5,
                ..Default::default()
            },
            base_total: ManaGift {
                w: 1,
                c: 4,
                ..Default::default()
            },
            body: (3, 4),
            kicked_body: (5, 6),
        },
        KickerCase {
            id: "stronghold_confessor",
            mana: "{B}",
            kicked_total: ManaGift {
                b: 1,
                c: 3,
                ..Default::default()
            },
            base_total: ManaGift {
                b: 1,
                ..Default::default()
            },
            body: (1, 1),
            kicked_body: (3, 3),
        },
        KickerCase {
            id: "ghastly_gloomhunter",
            mana: "{1}{B}",
            kicked_total: ManaGift {
                b: 2,
                c: 4,
                ..Default::default()
            },
            base_total: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            body: (1, 1),
            kicked_body: (3, 3),
        },
    ]
}

#[test]
fn q95_kicker_canary_simplest_academy_drake_enters_with_two_counters_only_when_kicked() {
    for (index, kicked) in [false, true].into_iter().enumerate() {
        let mut e = engine(95_100_000 + index as u64, "island", "mountain");
        inject_card_into_hand(&mut e, 0, "academy_drake");
        give_mana(
            &mut e,
            0,
            gift(&ManaGift {
                u: 1,
                c: if kicked { 6 } else { 2 },
                ..Default::default()
            }),
        );
        let spell = hand_index_for_card(&e, 0, "academy_drake");
        let selections = if kicked { mana_kicker() } else { Vec::new() };
        e.apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(spell, vec![], selections),
        )
        .unwrap_or_else(|error| panic!("kicked={kicked}: cast: {error:?}"));
        assert_eq!(
            e.state
                .stack
                .last()
                .expect("spell")
                .cast_cost_receipts
                .len(),
            usize::from(kicked),
            "kicked={kicked}: one receipt iff the kicker cost was paid"
        );
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, "academy_drake");
        assert_eq!(
            plus_one_counters(&e, permanent),
            if kicked { 2 } else { 0 },
            "kicked={kicked}: +1/+1 counters"
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            if kicked {
                (Some(4), Some(4))
            } else {
                (Some(2), Some(2))
            },
            "kicked={kicked}: the counters are reflected in the body"
        );
        assert!(
            e.effective_has_keyword(permanent, Keyword::Flying),
            "kicked={kicked}: flying is printed, not kicker-dependent"
        );
    }
}

#[test]
fn q95_kicker_canary_hardest_shalais_acolyte_charges_its_green_fee_on_a_white_body() {
    // Shalai's Acolyte is the hardest member: a green kicker fee on a white card, so a naive
    // color-inferred fee would be wrong.
    let mut e = engine(95_101_000, "plains", "forest");
    inject_card_into_hand(&mut e, 0, "shalais_acolyte");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            w: 1,
            g: 1,
            c: 5,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "shalais_acolyte");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(spell, vec![], mana_kicker()),
    )
    .expect("cast kicked Shalai's Acolyte");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "base {{4}}{{W}} plus {{1}}{{G}} was paid exactly"
    );
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "shalais_acolyte");
    assert_eq!(plus_one_counters(&e, permanent), 2, "kicked counters");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(5), Some(6)),
        "printed 3/4 plus two counters"
    );
}

#[test]
fn q95_kicker_cards_take_exactly_two_extra_for_the_same_two_counters() {
    for (index, case) in kicker_cases().into_iter().enumerate() {
        for (variant, kicked) in [false, true].into_iter().enumerate() {
            let mut e = engine(
                95_110_000 + (index * 2 + variant) as u64,
                "plains",
                "island",
            );
            inject_card_into_hand(&mut e, 0, case.id);
            give_mana(
                &mut e,
                0,
                gift(if kicked {
                    &case.kicked_total
                } else {
                    &case.base_total
                }),
            );
            assert_eq!(
                tricerules_cards::registry::global()
                    .get(case.id)
                    .unwrap_or_else(|| panic!("missing {}", case.id))
                    .primary_face()
                    .mana_cost
                    .to_string(),
                case.mana,
                "{}: printed mana cost",
                case.id
            );
            let spell = hand_index_for_card(&e, 0, case.id);
            let selections = if kicked { mana_kicker() } else { Vec::new() };
            e.apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(spell, vec![], selections),
            )
            .unwrap_or_else(|error| panic!("{}: kicked={kicked}: cast: {error:?}", case.id));
            assert_eq!(
                pool(&e),
                (0, 0, 0, 0, 0, 0),
                "{}: kicked={kicked}: exact total cost",
                case.id
            );
            resolve_entire_stack_two_player(&mut e);
            let permanent = battlefield_object_for_card(&e, 0, case.id);
            assert_eq!(
                plus_one_counters(&e, permanent),
                if kicked { 2 } else { 0 },
                "{}: kicked={kicked}: counters",
                case.id
            );
            let expected = if kicked { case.kicked_body } else { case.body };
            assert_eq!(
                (
                    e.effective_power(permanent),
                    e.effective_toughness(permanent)
                ),
                (Some(expected.0), Some(expected.1)),
                "{}: kicked={kicked}: body",
                case.id
            );
            assert_eq!(
                e.state.objects[&permanent].zone,
                Zone::Battlefield,
                "{}: the spell resolved as a permanent",
                case.id
            );
        }
    }
}

#[test]
fn q95_kicker_cards_reject_the_kicker_fee_when_it_cannot_be_paid() {
    // CR 601.2h: an announced additional cost that cannot be paid makes the cast illegal, so the
    // card stays in hand and no mana is spent.
    for (index, case) in kicker_cases().into_iter().enumerate() {
        let mut e = engine(95_120_000 + index as u64, "plains", "island");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.base_total));
        // Snapshot the pre-cast state so the assertions do not depend on the shuffled opener.
        let hand_before = e.state.players[0].hand.len();
        let pool_before = pool(&e);
        let battlefield_before = e.state.players[0].battlefield.len();
        let spell = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(spell, vec![], mana_kicker()),
            )
            .is_err(),
            "{}: the base-only pool cannot pay the kicker fee",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: the rejected cast leaves the card in hand",
            case.id
        );
        assert_eq!(
            pool(&e),
            pool_before,
            "{}: the rejected cast spends no mana",
            case.id
        );
        assert_eq!(
            e.state.players[0].battlefield.len(),
            battlefield_before,
            "{}: nothing entered the battlefield",
            case.id
        );
    }
}

#[test]
fn q95_kicker_cards_leave_opponents_untouched() {
    for (index, case) in kicker_cases().into_iter().enumerate() {
        let mut e = engine(95_130_000 + index as u64, "plains", "island");
        let opponent_hand = e.state.players[1].hand.len();
        let opponent_library = e.state.players[1].library.len();
        give_mana(&mut e, 0, gift(&case.kicked_total));
        inject_card_into_hand(&mut e, 0, case.id);
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(spell, vec![], mana_kicker()),
        )
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[1].hand.len(),
            opponent_hand,
            "{}: opponent hand unchanged",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            opponent_library,
            "{}: opponent library unchanged",
            case.id
        );
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    }
}

// ══ 03 Enters tapped plus one keyword ════════════════════════════════════

struct TappedCase {
    id: &'static str,
    full: ManaGift,
    body: (u32, u32),
    keywords: &'static [Keyword],
}

fn tapped_cases() -> Vec<TappedCase> {
    vec![
        TappedCase {
            id: "carrion_crow",
            full: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            body: (2, 2),
            keywords: &[Keyword::Flying],
        },
        TappedCase {
            id: "custodian_of_the_trove",
            full: ManaGift {
                c: 3,
                ..Default::default()
            },
            body: (2, 5),
            keywords: &[Keyword::Defender],
        },
        TappedCase {
            id: "undersea_invader",
            full: ManaGift {
                u: 2,
                c: 4,
                ..Default::default()
            },
            body: (5, 6),
            keywords: &[Keyword::Flash],
        },
    ]
}

#[test]
fn q95_enters_tapped_canary_simplest_carrion_crow_enters_tapped_with_flying() {
    let mut e = engine(95_200_000, "swamp", "mountain");
    inject_card_into_hand(&mut e, 0, "carrion_crow");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "carrion_crow");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("cast Carrion Crow");
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "carrion_crow");
    assert!(e.state.objects[&permanent].tapped, "enters tapped");
    assert!(
        e.effective_has_keyword(permanent, Keyword::Flying),
        "printed flying"
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(2), Some(2)),
        "printed 2/2"
    );
}

#[test]
fn q95_enters_tapped_canary_hardest_undersea_invader_is_flash_castable_and_still_enters_tapped() {
    // Undersea Invader is the hardest member: CR 702.8a makes Flash a permission that changes
    // *when* the spell may be cast, while CR 614.1d/614.12 make the entry clause a replacement
    // on the permanent. The test must therefore prove both: an actual cast on the opponent's
    // turn (which a sorcery-speed-only card could not do) and the tapped entry.
    let mut e = engine(95_201_000, "island", "mountain");
    inject_card_into_hand(&mut e, 0, "undersea_invader");
    // End our own turn first: a mana pool empties at end of turn (CR 500.5), so the mana must
    // be granted after the turn has passed.
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "the opponent holds priority on their own turn"
    );
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            u: 2,
            c: 4,
            ..Default::default()
        }),
    );
    let spell = hand_index_for_card(&e, 0, "undersea_invader");
    e.apply_scenario_command(0, &cast_spell(spell, vec![]))
        .expect("flash lets Undersea Invader be cast on the opponent's turn");
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "undersea_invader");
    assert!(
        e.state.objects[&permanent].zone == Zone::Battlefield,
        "the flash spell resolved on the opponent's turn"
    );
    assert!(e.state.objects[&permanent].tapped, "enters tapped");
    assert!(
        e.effective_has_keyword(permanent, Keyword::Flash),
        "printed flash"
    );
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(5), Some(6)),
        "printed 5/6"
    );
}

#[test]
fn q95_enters_tapped_cards_enter_tapped_and_keep_their_printed_characteristics() {
    for (index, case) in tapped_cases().into_iter().enumerate() {
        let mut e = engine(95_210_000 + index as u64, "island", "mountain");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.full));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert!(
            e.state.objects[&permanent].tapped,
            "{}: the entry replacement applied",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(permanent, *keyword),
                "{}: printed {keyword:?}",
                case.id
            );
        }
        assert_eq!(e.state.players[0].life, 20, "{}", case.id);
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
    }
}

#[test]
fn q95_enters_tapped_cards_untap_during_their_controllers_next_untap_step() {
    // CR 502.3 / 110.5: the tapped status set by the entry replacement is ordinary tapped
    // status, so the permanent untaps in its controller's next untap step like any other.
    for (index, case) in tapped_cases().into_iter().enumerate() {
        let mut e = engine(95_215_000 + index as u64, "island", "mountain");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.full));
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert!(
            e.state.objects[&permanent].tapped,
            "{}: it entered tapped",
            case.id
        );
        // The shipped enters-tapped cohort uses this exact idiom: end our turn, yield through
        // the opponent's turn until the active player is us again.
        end_active_turn(&mut e, 0);
        for _ in 0..12 {
            if e.state.active_player_id() == e.state.players[0].id {
                break;
            }
            e.apply_scenario_command(1, &primitive_yield())
                .expect("opponent yields");
            resolve_cleanup_discards_if_any(&mut e);
        }
        assert_eq!(
            e.state.active_player_id(),
            e.state.players[0].id,
            "{}: the turn came back around",
            case.id
        );
        assert!(
            !e.state.objects[&permanent].tapped,
            "{}: the entry replacement's tapped status cleared in the untap step",
            case.id
        );
    }
}

#[test]
fn q95_enters_tapped_cards_do_not_tap_other_permanents_or_the_opponent() {
    // The replacement is source-only: a second creature you control that does not print the
    // clause must enter untapped in the same turn, and an opponent's permanent must be
    // untouched. The opponent side matters because `EntersTappedAffected::Permanents` exists
    // and would tap every permanent in play rather than only the entering one.
    for (index, case) in tapped_cases().into_iter().enumerate() {
        let mut e = engine(95_220_000 + index as u64, "island", "mountain");
        // An opponent's permanent that must stay untapped throughout.
        let theirs = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
        assert!(
            !e.state.objects[&theirs].tapped,
            "{}: the fixture permanent starts untapped",
            case.id
        );
        inject_card_into_hand(&mut e, 0, case.id);
        inject_card_into_hand(&mut e, 0, "grizzly_bears");
        give_mana(&mut e, 0, gift(&case.full));
        give_mana(
            &mut e,
            0,
            gift(&ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            }),
        );
        let spell = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        let tapping = battlefield_object_for_card(&e, 0, case.id);
        let spell = hand_index_for_card(&e, 0, "grizzly_bears");
        e.apply_scenario_command(0, &cast_spell(spell, vec![]))
            .expect("cast Grizzly Bears");
        resolve_entire_stack_two_player(&mut e);
        let ordinary = battlefield_object_for_card(&e, 0, "grizzly_bears");
        assert!(
            e.state.objects[&tapping].tapped,
            "{}: the clause bearer entered tapped",
            case.id
        );
        assert!(
            !e.state.objects[&ordinary].tapped,
            "{}: an ordinary creature in the same turn entered untapped",
            case.id
        );
        assert!(
            !e.state.objects[&theirs].tapped,
            "{}: the opponent's permanent is still untapped",
            case.id
        );
        assert_eq!(
            e.state.players[1].battlefield.len(),
            1,
            "{}: the opponent gained nothing",
            case.id
        );
    }
}
