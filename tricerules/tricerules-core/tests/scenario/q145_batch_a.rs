//! Actual-card scenarios for the queue-v145 three-family batch:
//!
//! * `q145-01-count-creature`: ten creatures with a creature-count P/T CDA;
//! * `q145-02-count-land`: four creatures with a land-count P/T CDA;
//! * `q145-03-cant-be-blocked-by`: nine creatures with keyword-filtered evasion.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{GameEngine, Zone};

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

fn enter_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
}

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: Vec<u32>) {
    enter_combat(e);
    e.apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare attackers");
    resolve_entire_stack_two_player(e);
    pass_both_players(e);
}

fn legal_block_pair(e: &mut GameEngine, attacker: u32, blocker: u32) -> bool {
    e.initial_response_batch().legal_by_player[&1]
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker)
}

// ── 01 creature-count P/T CDA ─────────────────────────────────────────────

#[test]
fn q145_count_creature_canary_simplest_crusader_counts_each_creature_you_control() {
    let mut e = engine(145_010_001, &["crusader_of_odric"], &[]);
    let crusader = move_ready_to_battlefield(&mut e, 0, "crusader_of_odric");
    assert_eq!(
        (e.effective_power(crusader), e.effective_toughness(crusader)),
        (Some(1), Some(1)),
        "CR 604.3/208.2a: the CDA counts Crusader itself"
    );

    let own_a = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let own_b = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert_eq!(
        (e.effective_power(crusader), e.effective_toughness(crusader)),
        (Some(3), Some(3)),
        "only creatures you control are counted"
    );
    assert!(e.state.objects.contains_key(&opposing));

    move_permanent_to_graveyard(&mut e, 0, own_a);
    assert_eq!(
        (e.effective_power(crusader), e.effective_toughness(crusader)),
        (Some(2), Some(2)),
        "the CDA is live and shrinks when a creature leaves"
    );

    move_permanent_to_graveyard(&mut e, 0, own_b);
    assert_eq!(
        (e.effective_power(crusader), e.effective_toughness(crusader)),
        (Some(1), Some(1)),
        "the battlefield count is the only input"
    );
}

#[test]
fn q145_count_creature_canary_hardest_esgaroth_power_and_recruit() {
    fn resolve(seed: u64, discard_nonland: bool) -> GameEngine {
        let mut e = engine(seed, &["esgaroth_garrison", "grizzly_bears"], &[]);
        let discard_id = if discard_nonland {
            "grizzly_bears"
        } else {
            "forest"
        };
        ensure_in_hand(&mut e, 0, discard_id);
        let discard_oid = e.state.players[0].hand[hand_index_for_card(&e, 0, discard_id)];
        move_ready_to_battlefield(&mut e, 0, "esgaroth_garrison");
        pass_both_players(&mut e);
        let choice = e
            .state
            .pending_resolution
            .as_ref()
            .expect("Recruit discard choice");
        assert_eq!((choice.presentation.min, choice.presentation.max), (1, 1));
        assert!(choice.presentation.candidates.contains(&discard_oid));
        e.apply_scenario_command(0, &submit_resolution_choice(vec![discard_oid]))
            .expect("discard for Recruit");
        assert_eq!(e.state.objects[&discard_oid].zone, Zone::Graveyard);
        e
    }

    let nonland = resolve(145_010_002, true);
    let garrison = battlefield_object_for_card(&nonland, 0, "esgaroth_garrison");
    assert_eq!(
        (
            nonland.effective_power(garrison),
            nonland.effective_toughness(garrison)
        ),
        (Some(2), Some(5)),
        "CR 208.2a: Garrison's power counts itself and the new Soldier"
    );
    assert_eq!(
        battlefield_token_oids(&nonland, 0, "human_soldier_w_1_1").len(),
        1,
        "a discarded nonland card creates the Human Soldier"
    );

    let land = resolve(145_010_003, false);
    let garrison = battlefield_object_for_card(&land, 0, "esgaroth_garrison");
    assert_eq!(
        (
            land.effective_power(garrison),
            land.effective_toughness(garrison)
        ),
        (Some(1), Some(5)),
        "a discarded land creates no token"
    );
    assert!(
        battlefield_token_oids(&land, 0, "human_soldier_w_1_1").is_empty(),
        "the token branch is nonland-only"
    );
}

// ── 02 land-count P/T CDA ─────────────────────────────────────────────────

#[test]
fn q145_count_land_canary_simplest_mirkwood_counts_each_land_you_control() {
    let mut e = engine(145_020_001, &["mirkwood_pathmaker"], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "forest");
    let mirkwood = move_ready_to_battlefield(&mut e, 0, "mirkwood_pathmaker");
    assert_eq!(
        (e.effective_power(mirkwood), e.effective_toughness(mirkwood)),
        (Some(1), Some(1)),
        "CR 604.3/208.2a: the CDA counts the land already on the battlefield"
    );

    inject_permanent_on_battlefield(&mut e, 0, "forest");
    inject_permanent_on_battlefield(&mut e, 0, "island");
    assert_eq!(
        (e.effective_power(mirkwood), e.effective_toughness(mirkwood)),
        (Some(3), Some(3)),
        "all lands you control are counted, not just Forests"
    );
    inject_permanent_on_battlefield(&mut e, 1, "forest");
    assert_eq!(
        (e.effective_power(mirkwood), e.effective_toughness(mirkwood)),
        (Some(3), Some(3)),
        "an opponent's land is not counted"
    );
}

#[test]
fn q145_count_land_canary_hardest_grovestrider_ward_and_land_count() {
    fn engine_with_lands(seed: u64) -> GameEngine {
        let mut e = engine(seed, &["harmonious_grovestrider"], &["doom_blade"]);
        inject_permanent_on_battlefield(&mut e, 0, "forest");
        inject_permanent_on_battlefield(&mut e, 0, "forest");
        e
    }

    let mut paid = engine_with_lands(145_020_002);
    let grovestrider = move_ready_to_battlefield(&mut paid, 0, "harmonious_grovestrider");
    assert_eq!(
        (
            paid.effective_power(grovestrider),
            paid.effective_toughness(grovestrider)
        ),
        (Some(2), Some(2)),
        "two lands make a 2/2"
    );
    let id = inject_card_into_hand(&mut paid, 1, "doom_blade");
    assert!(paid.state.objects.contains_key(&id));
    give_mana(
        &mut paid,
        1,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    semantic::accepted(&mut paid, 0, &pass());
    let slot = hand_index_for_card(&paid, 1, "doom_blade");
    semantic::accepted(&mut paid, 1, &cast_spell(slot, target_object(grovestrider)));
    pass_both_players(&mut paid);
    give_mana(
        &mut paid,
        1,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    submit_mana_resolution_decision(
        &mut paid,
        1,
        tricerules_proto::ruled::v1::ResolutionChoiceDecision::PayMana,
    )
    .expect("pay Ward");
    pass_both_players(&mut paid);
    assert_eq!(
        paid.state.objects[&grovestrider].zone,
        Zone::Graveyard,
        "paying the printed {{2}} lets Doom Blade resolve"
    );

    let mut declined = engine_with_lands(145_020_003);
    let grovestrider = move_ready_to_battlefield(&mut declined, 0, "harmonious_grovestrider");
    inject_card_into_hand(&mut declined, 1, "doom_blade");
    give_mana(
        &mut declined,
        1,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    semantic::accepted(&mut declined, 0, &pass());
    let slot = hand_index_for_card(&declined, 1, "doom_blade");
    semantic::accepted(
        &mut declined,
        1,
        &cast_spell(slot, target_object(grovestrider)),
    );
    pass_both_players(&mut declined);
    semantic::accepted(
        &mut declined,
        1,
        &submit_resolution_decision(tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline),
    );
    pass_both_players(&mut declined);
    assert_eq!(
        declined.state.objects[&grovestrider].zone,
        Zone::Battlefield,
        "declining Ward counters the spell"
    );
}

// ── 03 keyword-filtered cant_be_blocked_by ────────────────────────────────

#[test]
fn q145_cant_be_blocked_canary_simplest_treetop_scout_except_flying() {
    let mut e = engine(145_030_001, &["treetop_scout"], &[]);
    let scout = move_ready_to_battlefield(&mut e, 0, "treetop_scout");
    let ordinary = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let flyer = inject_creature_on_battlefield(&mut e, 1, "storm_crow");
    let reach = inject_creature_on_battlefield(&mut e, 1, "giant_spider");
    attack_and_reach_blockers(&mut e, vec![scout]);

    assert!(
        legal_block_pair(&mut e, scout, flyer),
        "a creature with flying can block 'except by creatures with flying'"
    );
    assert!(
        !legal_block_pair(&mut e, scout, ordinary),
        "an ordinary creature cannot block it"
    );
    assert!(
        !legal_block_pair(&mut e, scout, reach),
        "CR 702.17 + pinned 2007-05-01: reach is not flying"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: scout,
                blocker_id: reach,
            }]),
        )
        .is_err(),
        "the engine rejects a reach blocker"
    );
}

#[test]
fn q145_cant_be_blocked_canary_hardest_signal_pest_battle_cry_and_flying_or_reach() {
    let mut cry = engine(145_030_002, &["signal_pest"], &[]);
    let pest = move_ready_to_battlefield(&mut cry, 0, "signal_pest");
    let other = inject_creature_on_battlefield(&mut cry, 0, "grizzly_bears");
    enter_combat(&mut cry);
    cry.apply_scenario_command(0, &declare_attackers(vec![pest, other]))
        .expect("declare both attackers");
    resolve_entire_stack_two_player(&mut cry);
    assert_eq!(
        cry.effective_power(other),
        Some(3),
        "CR 702.91: battle cry pumps each other attacking creature"
    );
    assert_eq!(
        (cry.effective_power(pest), cry.effective_toughness(pest)),
        (Some(0), Some(1)),
        "battle cry does not pump the source"
    );
    assert_eq!(
        cry.effective_toughness(other),
        Some(2),
        "battle cry is power-only"
    );

    let mut blocked = engine(145_030_003, &["signal_pest"], &[]);
    let pest = move_ready_to_battlefield(&mut blocked, 0, "signal_pest");
    let ordinary = inject_creature_on_battlefield(&mut blocked, 1, "grizzly_bears");
    let flyer = inject_creature_on_battlefield(&mut blocked, 1, "storm_crow");
    let reach = inject_creature_on_battlefield(&mut blocked, 1, "giant_spider");
    attack_and_reach_blockers(&mut blocked, vec![pest]);
    assert!(
        legal_block_pair(&mut blocked, pest, flyer),
        "flying is one of the two allowed qualities"
    );
    assert!(
        legal_block_pair(&mut blocked, pest, reach),
        "reach is one of the two allowed qualities"
    );
    assert!(
        !legal_block_pair(&mut blocked, pest, ordinary),
        "a creature with neither flying nor reach cannot block"
    );
}

// ── replicated-card coverage ──────────────────────────────────────────────

#[test]
fn q145_count_creature_cards_share_the_printed_cda() {
    let cases: [(&str, u32, u32, &[tricerules_cards::Keyword]); 10] = [
        ("crusader_of_odric", 3, 3, &[]),
        ("esgaroth_garrison", 3, 5, &[]),
        (
            "battle_squadron",
            3,
            3,
            &[tricerules_cards::Keyword::Flying],
        ),
        (
            "burrowguard_mentor",
            3,
            3,
            &[tricerules_cards::Keyword::Trample],
        ),
        ("scion_of_the_wild", 3, 3, &[]),
        (
            "seraph_of_the_masses",
            3,
            3,
            &[
                tricerules_cards::Keyword::Convoke,
                tricerules_cards::Keyword::Flying,
            ],
        ),
        ("freedom_fighter_recruit", 3, 2, &[]),
        (
            "snow_villiers",
            3,
            3,
            &[tricerules_cards::Keyword::Vigilance],
        ),
        (
            "soulsurge_elemental",
            3,
            1,
            &[tricerules_cards::Keyword::FirstStrike],
        ),
        ("zurgos_vanguard", 3, 3, &[]),
    ];
    for (index, (id, power, toughness, keywords)) in cases.into_iter().enumerate() {
        let mut e = engine(145_040_000 + index as u64, &[id], &[]);
        let card = relocate_to_battlefield(&mut e, 0, id, false);
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(power), Some(toughness)),
            "{id}: printed CDA with three creatures you control"
        );
        for keyword in keywords {
            assert!(
                e.effective_has_keyword(card, *keyword),
                "{id}: printed keyword {keyword:?}"
            );
        }
    }
}

#[test]
fn q145_zurgos_vanguard_mobilize_creates_a_tapped_attacker_and_sacrifices_it() {
    let mut e = engine(145_041_001, &["zurgos_vanguard"], &[]);
    let zurgo = relocate_to_battlefield(&mut e, 0, "zurgos_vanguard", false);
    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![zurgo]))
        .expect("declare Zurgo's Vanguard");
    resolve_entire_stack_two_player(&mut e);
    let tokens = battlefield_token_oids(&e, 0, "warrior_r_1_1");
    assert_eq!(tokens.len(), 1, "Mobilize 1 creates exactly one Warrior");
    let token = tokens[0];
    assert!(e.state.objects[&token].tapped, "the Warrior enters tapped");
    assert!(
        e.state
            .combat
            .as_ref()
            .is_some_and(|combat| combat.attacking.contains(&token)),
        "the Warrior enters attacking"
    );
    for _ in 0..12 {
        if e.state.turn_step == tricerules_core::TurnStep::EndStep {
            break;
        }
        e.apply_scenario_command(0, &primitive_yield())
            .expect("advance toward the end step");
    }
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::EndStep);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !e.state.objects.contains_key(&token),
        "the Warrior is sacrificed at the beginning of the next end step"
    );
}

#[test]
fn q145_count_land_cards_share_the_printed_cda() {
    let cases: [(&str, &[tricerules_cards::Keyword]); 4] = [
        ("mirkwood_pathmaker", &[]),
        ("harmonious_grovestrider", &[]),
        ("dakkon_blackblade", &[]),
        ("flora_colossus", &[tricerules_cards::Keyword::Hexproof]),
    ];
    for (index, (id, keywords)) in cases.into_iter().enumerate() {
        let mut e = engine(145_050_000 + index as u64, &[id], &[]);
        inject_permanent_on_battlefield(&mut e, 0, "forest");
        inject_permanent_on_battlefield(&mut e, 0, "forest");
        inject_permanent_on_battlefield(&mut e, 0, "island");
        inject_permanent_on_battlefield(&mut e, 1, "forest");
        let card = relocate_to_battlefield(&mut e, 0, id, false);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(3), Some(3)),
            "{id}: printed CDA with three lands you control"
        );
        for keyword in keywords {
            assert!(
                e.effective_has_keyword(card, *keyword),
                "{id}: printed keyword {keyword:?}"
            );
        }
    }
}

#[test]
fn q145_cant_be_blocked_cards_share_the_printed_keyword_restrictions() {
    #[derive(Clone, Copy, PartialEq)]
    enum Mode {
        FlyerOnly,
        NonFlyerOnly,
        NonFlyerOrNonReach,
    }
    let cases: [(&str, Mode, &[tricerules_cards::Keyword]); 9] = [
        ("gnat_alley_creeper", Mode::FlyerOnly, &[]),
        (
            "skyscythe_engulfer",
            Mode::FlyerOnly,
            &[
                tricerules_cards::Keyword::Reach,
                tricerules_cards::Keyword::Trample,
            ],
        ),
        ("stone_spirit", Mode::FlyerOnly, &[]),
        (
            "silhana_ledgewalker",
            Mode::NonFlyerOnly,
            &[tricerules_cards::Keyword::Hexproof],
        ),
        ("treetop_rangers", Mode::NonFlyerOnly, &[]),
        ("treetop_scout", Mode::NonFlyerOnly, &[]),
        ("orchard_spirit", Mode::NonFlyerOrNonReach, &[]),
        ("spire_tracer", Mode::NonFlyerOrNonReach, &[]),
        ("signal_pest", Mode::NonFlyerOrNonReach, &[]),
    ];
    for (index, (id, mode, keywords)) in cases.into_iter().enumerate() {
        let mut e = engine(145_060_000 + index as u64, &[id], &[]);
        let attacker = move_ready_to_battlefield(&mut e, 0, id);
        for keyword in keywords {
            assert!(
                e.effective_has_keyword(attacker, *keyword),
                "{id}: printed keyword {keyword:?}"
            );
        }
        let other_attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let ordinary = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let flyer = inject_creature_on_battlefield(&mut e, 1, "storm_crow");
        let reach = inject_creature_on_battlefield(&mut e, 1, "giant_spider");
        attack_and_reach_blockers(&mut e, vec![attacker, other_attacker]);
        let ordinary_allowed = mode == Mode::FlyerOnly;
        let flyer_allowed = mode != Mode::FlyerOnly;
        let reach_allowed = mode != Mode::NonFlyerOnly;
        assert_eq!(
            legal_block_pair(&mut e, attacker, ordinary),
            ordinary_allowed,
            "{id}: ordinary handling"
        );
        assert_eq!(
            legal_block_pair(&mut e, attacker, flyer),
            flyer_allowed,
            "{id}: flying handling"
        );
        assert_eq!(
            legal_block_pair(&mut e, attacker, reach),
            reach_allowed,
            "{id}: reach handling"
        );
        assert!(
            legal_block_pair(&mut e, other_attacker, ordinary),
            "{id}: the restriction is source-only"
        );
    }
}
