//! Actual-card scenarios for the queue-v101 "affinity payloads" cohort: Furnace Hellkite,
//! Panther Robot, Lens Flare and Thoughtcast.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 702.41a: affinity for artifacts reduces only the generic component by one for each artifact
//! its controller controls. CR 601.2f: the reduction applies while the spell is on the stack and
//! never changes the printed mana value (CR 202.3). CR 702.9/702.17/702.19 are the printed keyword
//! riders. CR 115.1a/601.2c choose the attacking-or-blocking target as the spell is cast; CR 120.3
//! deals the damage. CR 121.1 draws the printed count.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;

struct Case {
    id: &'static str,
    /// The whole printed cost, paid with no artifacts on the battlefield.
    full_mana: ManaGift,
    /// The cost with exactly two of your artifacts on the battlefield.
    reduced_two_mana: ManaGift,
    /// The coloured pips alone, which no artifact can reduce.
    colored_only: ManaGift,
    /// Generic symbols in the printed cost.
    generic: u32,
    /// Printed power and toughness; `None` for the noncreature members.
    body: Option<(u32, u32)>,
    /// Printed keywords this card carries.
    keywords: &'static [Keyword],
    /// Whether the printed payload requires a combat-role target.
    needs_combat_target: bool,
}

fn cases() -> [Case; 4] {
    [
        Case {
            id: "furnace_hellkite",
            // {5}{R}{R}
            full_mana: ManaGift {
                r: 2,
                c: 5,
                ..Default::default()
            },
            reduced_two_mana: ManaGift {
                r: 2,
                c: 3,
                ..Default::default()
            },
            colored_only: ManaGift {
                r: 2,
                ..Default::default()
            },
            generic: 5,
            body: Some((5, 5)),
            keywords: &[Keyword::Flying],
            needs_combat_target: false,
        },
        Case {
            id: "panther_robot",
            // {10}
            full_mana: ManaGift {
                c: 10,
                ..Default::default()
            },
            reduced_two_mana: ManaGift {
                c: 8,
                ..Default::default()
            },
            colored_only: ManaGift::default(),
            generic: 10,
            body: Some((8, 8)),
            keywords: &[Keyword::Reach, Keyword::Trample],
            needs_combat_target: false,
        },
        Case {
            id: "lens_flare",
            // {4}{W}
            full_mana: ManaGift {
                w: 1,
                c: 4,
                ..Default::default()
            },
            reduced_two_mana: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            colored_only: ManaGift {
                w: 1,
                ..Default::default()
            },
            generic: 4,
            body: None,
            keywords: &[],
            needs_combat_target: true,
        },
        Case {
            id: "thoughtcast",
            // {4}{U}
            full_mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            reduced_two_mana: ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            colored_only: ManaGift {
                u: 1,
                ..Default::default()
            },
            generic: 4,
            body: None,
            keywords: &[],
            needs_combat_target: false,
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", &["grizzly_bears", "arrogant_wurm"]),
        deck_with("mountain", &[]),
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

fn generic_cost_reduction_for(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let hand_index = hand_index_for_card(e, player, card_id) as u32;
    let batch = e.initial_response_batch();
    batch.legal_by_player[&(player as i32)]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == hand_index)
        .unwrap_or_else(|| panic!("missing cast action for {card_id}"))
        .generic_cost_reduction
}

fn generic_cost_reduction(e: &mut GameEngine, card_id: &str) -> u32 {
    generic_cost_reduction_for(e, 0, card_id)
}

fn inject_artifacts(e: &mut GameEngine, player: usize, count: usize) {
    for index in 0..count {
        let card = if index % 2 == 0 {
            "ornithopter"
        } else {
            "short_sword"
        };
        inject_permanent_on_battlefield(e, player, card);
    }
}

/// Advance this main1 engine into the declare-attackers step and return a creature that is legally
/// attacking, for the one member whose printed filter names a combat role. The role has to come from
/// the real combat sequence: a merely-present permanent is not "attacking or blocking".
fn attacking_creature(e: &mut GameEngine) -> u32 {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    // A begin-combat round needs an eligible attacker on the battlefield before it can advance.
    let attacker = inject_creature_with_stats(e, 0, "grizzly_bears", 8, 8);
    pass_both_players(e);
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers,
        "the begin-combat round opened the declare-attackers step"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    attacker
}

/// Cast `card` from P0's hand for `mana`, targeting the combat-role creature when the member needs
/// one. Returns the spell's stack object id.
fn cast_member(e: &mut GameEngine, case: &Case, mana: ManaGift) -> u32 {
    let targets = if case.needs_combat_target {
        target_object(attacking_creature(e))
    } else {
        vec![]
    };
    give_mana(e, 0, gift(&mana));
    inject_card_into_hand(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand_index_for_card(e, 0, case.id), targets))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    e.state.stack.last().expect("spell on stack").id
}

#[test]
fn q101_affinity_payloads_canary_thoughtcast_reduces_and_draws_two() {
    // Simplest canary: the shared entry plus the one payload with no target and one number.
    let mut e = engine(101_020_001);
    inject_artifacts(&mut e, 0, 2);
    inject_card_into_hand(&mut e, 0, "thoughtcast");
    assert_eq!(
        generic_cost_reduction(&mut e, "thoughtcast"),
        2,
        "two artifacts reduce the generic component by exactly two (CR 702.41a)"
    );
    let library_before = e.state.players[0].library.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &cast_spell(hand_index_for_card(&e, 0, "thoughtcast"), vec![]),
    )
    .expect("cast Thoughtcast");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the reduced generic cost and the blue pip are paid exactly"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 2,
        "Thoughtcast draws its printed two (CR 121.1)"
    );
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "thoughtcast"),
        "Thoughtcast resolves to the graveyard"
    );
}

#[test]
fn q101_affinity_payloads_canary_hardest_furnace_hellkite_keeps_flying_and_pump() {
    // Hardest member: the shared entry plus a printed keyword plus an activated ability, and it is
    // the only member whose pump has a coloured cost.
    let mut e = engine(101_020_002);
    inject_artifacts(&mut e, 0, 2);
    inject_card_into_hand(&mut e, 0, "furnace_hellkite");
    assert_eq!(
        generic_cost_reduction(&mut e, "furnace_hellkite"),
        2,
        "two artifacts reduce the generic component by exactly two"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 3,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &cast_spell(hand_index_for_card(&e, 0, "furnace_hellkite"), vec![]),
    )
    .expect("cast Furnace Hellkite");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "the exact reduced cost");
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "furnace_hellkite");
    assert_eq!(
        (
            e.effective_power(permanent),
            e.effective_toughness(permanent)
        ),
        (Some(5), Some(5)),
        "printed body"
    );
    assert!(
        e.effective_has_keyword(permanent, Keyword::Flying),
        "printed flying"
    );
    // The printed {R} pump is a real activated ability, not just presentation.
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let command = activate_ability_for(&e, permanent, 0, vec![]);
    e.apply_scenario_command(0, &command)
        .expect("activate the printed pump");
    pass_both_players(&mut e);
    assert_eq!(
        e.effective_power(permanent),
        Some(6),
        "the printed pump adds one power"
    );
    assert_eq!(
        e.effective_toughness(permanent),
        Some(5),
        "the printed pump adds no toughness"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the printed {{R}} pump cost is spent"
    );
}

#[test]
fn q101_affinity_payloads_each_member_casts_at_its_printed_full_cost() {
    // With no artifacts, every member must cost exactly its printed mana and land with its printed
    // characteristics. A wrong generic count would reject the cast.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(101_021_000 + index as u64);
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            0,
            "{}: no artifacts means no reduction",
            case.id
        );
        cast_member(&mut e, case, case.full_mana);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: the exact printed cost is spent",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        if let Some((power, toughness)) = case.body {
            let permanent = battlefield_object_for_card(&e, 0, case.id);
            assert_eq!(
                (
                    e.effective_power(permanent),
                    e.effective_toughness(permanent)
                ),
                (Some(power), Some(toughness)),
                "{}: printed body",
                case.id
            );
            for keyword in case.keywords {
                assert!(
                    e.effective_has_keyword(permanent, *keyword),
                    "{}: printed keyword {keyword:?}",
                    case.id
                );
            }
        } else {
            assert!(
                e.state.players[0]
                    .graveyard
                    .iter()
                    .any(|oid| e.state.objects[oid].card_id == case.id),
                "{}: the noncreature spell finishes in the graveyard",
                case.id
            );
        }
    }
}

#[test]
fn q101_affinity_payloads_reduce_only_for_artifacts_you_control() {
    // CR 702.41a counts artifacts *you* control. Three opponent artifacts must not reduce your
    // spell, so only your one artifact applies.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(101_022_000 + index as u64);
        inject_artifacts(&mut e, 1, 3);
        inject_artifacts(&mut e, 0, 1);
        inject_card_into_hand(&mut e, 0, case.id);
        // Establish the combat role, if the member needs one, before pooling mana: advancing a
        // step empties the mana pool (CR 500.4), so pooling first would silently drain it.
        let combat_target = if case.needs_combat_target {
            Some(attacking_creature(&mut e))
        } else {
            None
        };
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            1,
            "{}: only the controller's one artifact reduces the generic cost",
            case.id
        );
        give_mana(&mut e, 0, gift(&case.colored_only));
        let probe_targets = combat_target.map(target_object).unwrap_or_default();
        assert!(
            e.apply_scenario_command(
                0,
                &cast_spell(hand_index_for_card(&e, 0, case.id), probe_targets)
            )
            .is_err(),
            "{}: the unsupported generic remainder rejects the cast",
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
                case.colored_only.c,
            ),
            "{}: the rejected cast spends no mana",
            case.id
        );
        // Supply the remaining generic symbols on top of the pips still in the pool and cast for
        // real: one artifact already paid for one generic symbol, so the shortfall is
        // `generic - 1`. The rejected attempt above spent nothing, so the pips are still pooled.
        let remainder = ManaGift {
            c: case.generic - 1,
            ..Default::default()
        };
        give_mana(&mut e, 0, remainder);
        let targets = combat_target.map(target_object).unwrap_or_default();
        e.apply_scenario_command(0, &cast_spell(hand_index_for_card(&e, 0, case.id), targets))
            .unwrap_or_else(|error| panic!("{}: remainder cast: {error:?}", case.id));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}", case.id);
    }
}

#[test]
fn q101_affinity_payloads_two_artifacts_pay_the_reduced_printed_total() {
    // The printed two-artifact total from the source table is castable and the pool empties
    // exactly, which pins the per-artifact reduction at one generic symbol each (CR 702.41a).
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(101_022_500 + index as u64);
        inject_artifacts(&mut e, 0, 2);
        inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            generic_cost_reduction(&mut e, case.id),
            2,
            "{}: two artifacts reduce two generic symbols",
            case.id
        );
        cast_member(&mut e, case, case.reduced_two_mana);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact reduced cost",
            case.id
        );
    }
}

#[test]
fn q101_affinity_payloads_keep_their_printed_mana_value() {
    // CR 202.3: the reduction never changes the printed mana value.
    for case in cases().iter() {
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost.mana_value(),
            case.generic
                + case.colored_only.w
                + case.colored_only.u
                + case.colored_only.b
                + case.colored_only.r
                + case.colored_only.g
                + case.colored_only.c,
            "{}: printed mana value",
            case.id
        );
    }
}

#[test]
fn q101_affinity_payloads_lens_flare_needs_an_attacking_or_blocking_creature() {
    // The printed combat-role restriction (CR 115.1a and 509.1b) rejects a plain battlefield
    // creature at targeting time and spends nothing.
    let mut e = engine(101_023_001);
    let idle = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    inject_card_into_hand(&mut e, 0, "lens_flare");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&e, 0, "lens_flare"),
                target_object(idle)
            ),
        )
        .is_err(),
        "Lens Flare rejects a creature that is neither attacking nor blocking"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the rejected cast spends no card"
    );
    assert_eq!(
        pool(&e),
        (1, 0, 0, 0, 0, 4),
        "the rejected cast spends no mana"
    );
    assert_eq!(
        e.state.objects[&idle].damage, 0,
        "the rejected cast deals no damage"
    );
}

#[test]
fn q101_affinity_payloads_lens_flare_damages_an_attacking_creature() {
    // The positive leg: a declared attacker is a legal target and takes the printed five.
    let mut e = engine(101_023_002);
    let attacker = attacking_creature(&mut e);
    inject_card_into_hand(&mut e, 0, "lens_flare");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &cast_spell(
            hand_index_for_card(&e, 0, "lens_flare"),
            target_object(attacker),
        ),
    )
    .expect("Lens Flare targets the declared attacker");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&attacker].damage, 5,
        "Lens Flare deals its printed five to the attacking creature (CR 120.3)"
    );
}

#[test]
fn q101_affinity_payloads_reduced_cast_does_not_count_opponent_artifacts() {
    // A precise negative: five opponent artifacts plus zero of yours must leave the full printed
    // generic cost, so paying only the coloured pips is rejected.
    let mut e = engine(101_024_001);
    inject_artifacts(&mut e, 1, 5);
    inject_card_into_hand(&mut e, 0, "thoughtcast");
    assert_eq!(
        generic_cost_reduction(&mut e, "thoughtcast"),
        0,
        "opponent artifacts never reduce your spell"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(&e, 0, "thoughtcast"), vec![])
        )
        .is_err(),
        "the full printed generic cost is not payable from the blue pip alone"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().blue,
        1,
        "no mana spent"
    );
}

#[test]
fn q101_affinity_payloads_opponent_spells_are_unaffected() {
    // The reduction is scoped to the spell's controller (CR 702.41a), so the opponent's
    // Thoughtcast is not reduced by the other player's artifacts.
    //
    // The opponent must actually hold priority in their own main phase. Putting a sorcery in their
    // hand while the other player is active would be refused by the sorcery-speed gate before cost
    // determination, so the assertion would pass without ever reaching the reduction.
    let mut e = engine(101_025_001);
    inject_artifacts(&mut e, 0, 4);
    inject_card_into_hand(&mut e, 1, "thoughtcast");
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    // The distinguishing assertion: the opponent's spell sees a zero reduction even though four
    // artifacts controlled by the other player are on the battlefield.
    assert_eq!(
        generic_cost_reduction_for(&mut e, 1, "thoughtcast"),
        0,
        "another player's artifacts never reduce this spell"
    );
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(
            1,
            &cast_spell(hand_index_for_card(&e, 1, "thoughtcast"), vec![])
        )
        .is_err(),
        "the opponent's unreduced Thoughtcast cannot be cast for the blue pip alone"
    );
    assert_eq!(
        e.state.players[1].mana_pool.unrestricted().blue,
        1,
        "no mana spent"
    );
}

#[test]
fn q101_affinity_payloads_thoughtcast_draws_nothing_when_rejected() {
    // A rejected cast must not have advanced the library; a partial implementation that drew
    // before checking payment would show it here.
    let mut e = engine(101_026_001);
    inject_card_into_hand(&mut e, 0, "thoughtcast");
    let library_before = e.state.players[0].library.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(&e, 0, "thoughtcast"), vec![])
        )
        .is_err(),
        "the unreduced Thoughtcast cannot be cast"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "a rejected cast draws nothing"
    );
    assert_eq!(
        e.state
            .objects
            .values()
            .filter(|o| o.zone == Zone::Graveyard)
            .count(),
        0,
        "a rejected cast puts nothing in the graveyard"
    );
}

// The printed zones and destinations of a reduced cast: the card leaves hand, resolves, and the
// permanent stays on the battlefield for the creature members.
#[test]
fn q101_affinity_payloads_furnace_hellkite_stays_on_the_battlefield_after_a_reduced_cast() {
    let mut e = engine(101_027_001);
    inject_artifacts(&mut e, 0, 2);
    inject_card_into_hand(&mut e, 0, "furnace_hellkite");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 3,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &cast_spell(hand_index_for_card(&e, 0, "furnace_hellkite"), vec![]),
    )
    .expect("cast Furnace Hellkite");
    resolve_entire_stack_two_player(&mut e);
    let permanent = battlefield_object_for_card(&e, 0, "furnace_hellkite");
    assert_eq!(
        e.state.objects[&permanent].zone,
        Zone::Battlefield,
        "the resolved creature is a battlefield permanent"
    );
    assert!(
        !e.state.players[0]
            .hand
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "furnace_hellkite"),
        "the card left its owner's hand"
    );
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .all(|oid| e.state.objects[oid].card_id != "furnace_hellkite"),
        "the resolved creature is not in the graveyard"
    );
}
