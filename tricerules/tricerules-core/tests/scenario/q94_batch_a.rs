//! Actual-card scenarios for the queue-v94 card data.
//!
//! Module 1 covers the three unconditional "This creature can't be blocked" creatures,
//! module 2 the four "This creature attacks each combat if able" creatures, and module 3
//! the four "This spell can't be countered" creatures. Expectations are printed Oracle
//! values: CR 509.1b (blocking restrictions), CR 508.1d (must-attack), CR 113.6g/701.6
//! (uncounterable) and CR 702.16 (protection).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{Color, Keyword, ProtectionQuality};
use tricerules_core::Zone;

fn main1_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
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

fn cast_named(
    e: &mut GameEngine,
    player: i32,
    card: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    inject_card_into_hand(e, player as usize, card);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card);
    semantic::accepted(e, player, &cast_spell(slot, targets));
    e.state.stack.last().expect("cast spell on stack").id
}

// ── 01 unblockable creatures ─────────────────────────────────────────────

struct Unblockable {
    id: &'static str,
    power: u32,
    toughness: u32,
}

fn unblockable_cases() -> [Unblockable; 3] {
    [
        Unblockable {
            id: "storm_fleet_sprinter",
            power: 2,
            toughness: 2,
        },
        Unblockable {
            id: "invisible_stalker",
            power: 1,
            toughness: 1,
        },
        Unblockable {
            id: "azorius_knight-arbiter",
            power: 2,
            toughness: 5,
        },
    ]
}

fn unblockable_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[card]), deck_with("forest", &[])]);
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

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: &[u32]) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare attackers");
    pass_both_players(e);
}

#[test]
fn q94_unblockable_canary_simplest_storm_fleet_sprinter_cannot_be_blocked() {
    let mut e = unblockable_engine(94_001_000, "storm_fleet_sprinter");
    let source = move_ready_to_battlefield(&mut e, 0, "storm_fleet_sprinter");
    assert_eq!(e.effective_power(source), Some(2), "printed power");
    assert_eq!(e.effective_toughness(source), Some(2), "printed toughness");
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, source),
        vec!["Can't be blocked"],
        "the blocking restriction is published"
    );

    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    attack_and_reach_blockers(&mut e, &[source]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == source),
        "no legal blocker is offered"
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
        "the engine rejects the forbidden block"
    );
}

#[test]
fn q94_unblockable_canary_hardest_azorius_knight_arbiter_keeps_vigilance_and_is_unblockable() {
    let mut e = unblockable_engine(94_002_000, "azorius_knight-arbiter");
    let source = move_ready_to_battlefield(&mut e, 0, "azorius_knight-arbiter");
    assert_eq!(e.effective_power(source), Some(2), "printed power");
    assert_eq!(e.effective_toughness(source), Some(5), "printed toughness");
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, source),
        vec!["Can't be blocked"],
        "the restriction is the only published combat annotation"
    );

    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    attack_and_reach_blockers(&mut e, &[source]);
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: source,
                blocker_id: blocker,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden block"
    );
    // CR 702.20: vigilance leaves the attacker untapped after declaring it.
    assert!(
        !e.state.objects[&source].tapped,
        "vigilance keeps the attacker untapped"
    );
}

#[test]
fn q94_unblockable_cards_are_unblockable_and_restrict_only_themselves() {
    for (index, case) in unblockable_cases().into_iter().enumerate() {
        let mut e = unblockable_engine(94_003_000 + index as u64, case.id);
        let restricted = move_ready_to_battlefield(&mut e, 0, case.id);
        assert_eq!(
            e.effective_power(restricted),
            Some(case.power),
            "{}: printed power",
            case.id
        );
        assert_eq!(
            e.effective_toughness(restricted),
            Some(case.toughness),
            "{}: printed toughness",
            case.id
        );

        let ordinary = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        attack_and_reach_blockers(&mut e, &[ordinary, restricted]);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == ordinary && pair.blocker_id == blocker),
            "{}: an unrestricted attacker is still blockable",
            case.id
        );
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == restricted),
            "{}: the restriction is source-only",
            case.id
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: ordinary,
                blocker_id: blocker,
            }]),
        )
        .expect("the ordinary attacker is blocked");
    }
}

#[test]
fn q94_unblockable_cards_keep_their_printed_keyword_lines() {
    // Invisible Stalker prints Hexproof, Storm Fleet Sprinter prints Haste, and
    // Azorius Knight-Arbiter prints Vigilance. Those are independent typed lines and
    // must survive alongside the restriction.
    let registry = tricerules_cards::registry::global();
    for (id, keyword) in [
        ("storm_fleet_sprinter", "Haste"),
        ("invisible_stalker", "Hexproof"),
        ("azorius_knight-arbiter", "Vigilance"),
    ] {
        let face = registry.get(id).expect(id).primary_face();
        let labels: Vec<_> = face
            .keywords
            .iter()
            .map(|keyword| keyword.as_str())
            .collect();
        assert!(
            labels.contains(&keyword),
            "{id}: prints {keyword}, got {labels:?}"
        );
        assert_eq!(labels.len(), 1, "{id}: exactly one printed keyword");
    }
}

// ── 02 must-attack creatures ─────────────────────────────────────────────

struct MustAttack {
    id: &'static str,
    power: u32,
    toughness: u32,
    land: &'static str,
}

fn must_attack_cases() -> [MustAttack; 4] {
    [
        MustAttack {
            id: "urborg_drake",
            power: 2,
            toughness: 3,
            land: "island",
        },
        MustAttack {
            id: "utvara_scalper",
            power: 1,
            toughness: 2,
            land: "mountain",
        },
        MustAttack {
            id: "reckless_brute",
            power: 3,
            toughness: 1,
            land: "mountain",
        },
        MustAttack {
            id: "riot_piker",
            power: 2,
            toughness: 1,
            land: "mountain",
        },
    ]
}

fn must_attack_engine(seed: u64, card: &str, land: &str) -> GameEngine {
    let decks = Some(vec![deck_with(land, &[card]), deck_with("forest", &[])]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    e
}

#[test]
fn q94_must_attack_canary_simplest_urborg_drake_must_attack() {
    let mut e = must_attack_engine(94_011_000, "urborg_drake", "island");
    let source = move_ready_to_battlefield(&mut e, 0, "urborg_drake");
    assert_eq!(e.effective_power(source), Some(2), "printed power");
    assert_eq!(e.effective_toughness(source), Some(3), "printed toughness");
    assert!(
        e.effective_combat_restriction(source).must_attack,
        "the printed must-attack characteristic is loaded"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("declare the must-attack creature");
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .attacking
            .contains(&source),
        "the creature is attacking"
    );
}

#[test]
fn q94_must_attack_canary_hardest_reckless_brute_rejects_omission_and_keeps_haste() {
    let mut e = must_attack_engine(94_012_000, "reckless_brute", "mountain");
    let source = move_ready_to_battlefield(&mut e, 0, "reckless_brute");
    assert_eq!(e.effective_power(source), Some(3), "printed power");
    assert_eq!(e.effective_toughness(source), Some(1), "printed toughness");
    assert!(
        e.effective_combat_restriction(source).must_attack,
        "must attack"
    );
    assert!(
        e.effective_has_keyword(source, Keyword::Haste),
        "the printed haste line survives"
    );
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .is_err(),
        "omitting an able must-attack creature is illegal"
    );
    assert!(
        e.state
            .combat
            .as_ref()
            .is_none_or(|combat| !combat.attacking.contains(&source)),
        "the rejected declaration leaves no attacker"
    );
    // The pinned 2012-07-01 ruling: it still attacks once a legal declaration is made.
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("the legal declaration is accepted");
}

#[test]
fn q94_must_attack_cards_apply_the_printed_body_and_allow_skip_when_unable() {
    for (index, case) in must_attack_cases().into_iter().enumerate() {
        let mut e = must_attack_engine(94_013_000 + index as u64, case.id, case.land);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        assert_eq!(
            e.effective_power(source),
            Some(case.power),
            "{}: printed power",
            case.id
        );
        assert_eq!(
            e.effective_toughness(source),
            Some(case.toughness),
            "{}: printed toughness",
            case.id
        );
        assert!(
            e.effective_combat_restriction(source).must_attack,
            "{}: must attack",
            case.id
        );
        assert!(
            e.apply_scenario_command(0, &declare_attackers(vec![]))
                .is_err(),
            "{}: omitting an able must-attack creature is illegal",
            case.id
        );
    }

    // CR 302.6: a summoning-sick creature is not able, so it may be skipped — unless it
    // has haste (CR 702.10b), which ignores summoning sickness. Reckless Brute prints Haste,
    // so it stays required and is excluded from this half of the loop.
    for (index, case) in must_attack_cases().into_iter().enumerate() {
        if case.id == "reckless_brute" {
            continue;
        }
        let mut e = must_attack_engine(94_014_000 + index as u64, case.id, case.land);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        e.state
            .objects
            .get_mut(&source)
            .expect("source")
            .summoning_sick = true;
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .expect("a summoning-sick must-attack creature may be skipped");
    }

    // Reckless Brute's Haste (CR 702.10b) means summoning sickness does *not* make it
    // unable, so it is still required even on the turn it arrives.
    let mut e = must_attack_engine(94_015_000, "reckless_brute", "mountain");
    let hasty = move_ready_to_battlefield(&mut e, 0, "reckless_brute");
    e.state
        .objects
        .get_mut(&hasty)
        .expect("source")
        .summoning_sick = true;
    assert!(
        e.effective_has_keyword(hasty, Keyword::Haste),
        "haste is active"
    );
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .is_err(),
        "a summoning-sick hasty must-attack creature is still required"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![hasty]))
        .expect("the hasty creature still attacks");
}

#[test]
fn q94_must_attack_cards_keep_their_printed_keyword_lines() {
    let registry = tricerules_cards::registry::global();
    for (id, keyword) in [
        ("urborg_drake", "Flying"),
        ("utvara_scalper", "Flying"),
        ("reckless_brute", "Haste"),
        ("riot_piker", "First strike"),
    ] {
        let face = registry.get(id).expect(id).primary_face();
        let labels: Vec<_> = face
            .keywords
            .iter()
            .map(|keyword| keyword.as_str())
            .collect();
        assert_eq!(labels, vec![keyword], "{id}: printed keyword");
    }
}

// ── 03 uncounterable creatures ───────────────────────────────────────────

struct Uncounterable {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
}

fn uncounterable_cases() -> [Uncounterable; 4] {
    [
        Uncounterable {
            id: "skylasher",
            mana: ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
        },
        Uncounterable {
            id: "carnage_tyrant",
            mana: ManaGift {
                g: 2,
                c: 4,
                ..Default::default()
            },
            power: 7,
            toughness: 6,
        },
        Uncounterable {
            id: "great_sable_stag",
            mana: ManaGift {
                g: 2,
                c: 1,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
        },
        Uncounterable {
            id: "hit-monkey",
            mana: ManaGift {
                g: 1,
                c: 3,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
        },
    ]
}

#[test]
fn q94_uncounterable_canary_simplest_skylasher_resists_a_counter_and_keeps_protection() {
    let mut e = main1_engine(94_021_000);
    let creature = cast_named(
        &mut e,
        0,
        "skylasher",
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    e.apply_scenario_command(0, &pass()).expect("pass priority");
    let counterspell = cast_named(
        &mut e,
        1,
        "counterspell",
        ManaGift {
            u: 2,
            ..Default::default()
        },
        target_object(creature),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Battlefield,
        "the creature spell is not countered"
    );
    assert_eq!(
        e.state.objects[&counterspell].zone,
        Zone::Graveyard,
        "the counterspell still goes to the graveyard"
    );
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(2), Some(2)),
        "printed body"
    );
}

#[test]
fn q94_uncounterable_canary_hardest_great_sable_stag_unblockable_by_blue_or_black() {
    // The pinned 2009-10-01 ruling and CR 702.16: protection from blue AND from black.
    // Skylasher's protection is a separate single-color line, so the two-sided case is
    // the hardest card in this family.
    let registry = tricerules_cards::registry::global();
    let face = registry
        .get("great_sable_stag")
        .expect("great_sable_stag")
        .primary_face();
    assert_eq!(
        face.protections,
        [
            ProtectionQuality::Color(Color::Blue),
            ProtectionQuality::Color(Color::Black),
        ],
        "both printed color protections"
    );
    assert!(
        face.keywords.is_empty(),
        "the card prints no keyword line of its own"
    );
    assert_eq!(face.power, Some(3), "printed power");
    assert_eq!(face.toughness, Some(3), "printed toughness");

    // Both protected colors must be rejected at targeting time, and neither attempt
    // may spend a card or any mana.
    for (index, (removal, mana)) in [
        (
            "unsummon",
            ManaGift {
                u: 1,
                ..Default::default()
            },
        ),
        (
            "victim_of_night",
            ManaGift {
                b: 2,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = main1_engine(94_022_100 + index as u64);
        let stag = cast_named(
            &mut e,
            0,
            "great_sable_stag",
            ManaGift {
                g: 2,
                c: 1,
                ..Default::default()
            },
            vec![],
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&stag].zone,
            Zone::Battlefield,
            "{removal}: the pinned body enters"
        );
        let hand_before = e.state.players[0].hand.len();
        inject_card_into_hand(&mut e, 0, removal);
        give_mana(&mut e, 0, mana);
        let slot = hand_index_for_card(&e, 0, removal);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_object(stag)))
                .is_err(),
            "{removal}: protection rejects the coloured target"
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before + 1,
            "{removal}: no card spent"
        );
    }
}

#[test]
fn q94_uncounterable_cards_all_resolve_through_a_counter_attempt() {
    for (index, case) in uncounterable_cases().into_iter().enumerate() {
        let mut e = main1_engine(94_023_000 + index as u64);
        let creature = cast_named(&mut e, 0, case.id, case.mana, vec![]);
        e.apply_scenario_command(0, &pass()).expect("pass priority");
        let counterspell = cast_named(
            &mut e,
            1,
            "counterspell",
            ManaGift {
                u: 2,
                ..Default::default()
            },
            target_object(creature),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Battlefield,
            "{}: the creature spell is not countered",
            case.id
        );
        assert_eq!(
            e.state.objects[&counterspell].zone,
            Zone::Graveyard,
            "{}: the counterspell still goes to the graveyard",
            case.id
        );
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
    }
}

#[test]
fn q94_uncounterable_cards_keep_their_printed_keywords() {
    let registry = tricerules_cards::registry::global();
    for (id, keywords) in [
        ("skylasher", vec!["Reach", "Flash"]),
        ("carnage_tyrant", vec!["Trample", "Hexproof"]),
        ("great_sable_stag", vec![]),
        (
            "hit-monkey",
            vec!["Reach", "Vigilance", "Deathtouch", "Hexproof", "Haste"],
        ),
    ] {
        let face = registry.get(id).expect(id).primary_face();
        let labels: Vec<_> = face
            .keywords
            .iter()
            .map(|keyword| keyword.as_str())
            .collect();
        assert_eq!(labels, keywords, "{id}: printed keyword lines");
    }
}

/// CR 702.16d: Great Sable Stag's protection from blue and from black means a blue or black
/// Equipment can't equip it. This is the stag's second pinned 2009-10-01 ruling, and it is the
/// only card in this batch whose printed protection names a colour an Equipment can have.
///
/// Both Equipment and both creatures are placed directly on the battlefield so the Equipment's own
/// enters-the-battlefield attach trigger cannot be mistaken for the equip permission under test.
#[test]
fn q94_uncounterable_great_sable_stag_rejects_blue_and_black_equipment() {
    for (index, (equipment, reason)) in [
        (
            "illvoi_light_jammer",
            "protection from blue rejects blue Equipment",
        ),
        (
            "barbed_bloodletter",
            "protection from black rejects black Equipment",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let decks = Some(vec![
            deck_with("forest", &["great_sable_stag", equipment, "grizzly_bears"]),
            deck_with("forest", &[]),
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            94_030_000 + index as u64,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        advance_to_main1_from_game_start(&mut e);

        let stag = relocate_to_battlefield(&mut e, 0, "great_sable_stag", false);
        let bear = relocate_to_battlefield(&mut e, 0, "grizzly_bears", false);
        let equipment_id = relocate_to_battlefield(&mut e, 0, equipment, false);

        // The protected creature is not a legal equip recipient ...
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 3,
                ..Default::default()
            },
        );
        assert!(
            apply_ability(&mut e, 0, equipment_id, 0, target_object(stag)).is_err(),
            "{reason}"
        );
        assert_eq!(
            e.state.objects[&equipment_id].attached_to, None,
            "{reason}: the Equipment stays unattached"
        );

        // ... while an unprotected creature in the same deck is, so the refusal is protection
        // and not a broken equip path. The equip resolves on the stack, so reset priority first.
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 3,
                ..Default::default()
            },
        );
        apply_ability(&mut e, 0, equipment_id, 0, target_object(bear))
            .expect("an unprotected creature is a legal equip recipient");
        pass_both_players(&mut e);
        assert!(
            e.state.objects[&equipment_id].attached_to.is_some(),
            "{reason}: the Equipment does attach to the unprotected creature"
        );
    }
}
