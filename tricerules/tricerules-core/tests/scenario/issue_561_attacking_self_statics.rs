//! Issue #561: self-scoped static abilities that apply "as long as it's attacking".
//!
//! `GameCondition::ObjectInCombat` reads the source's live combat status (CR 506.4), which is not
//! a characteristic (CR 109.3), so the layer pipeline applies the keyword (layer 6, CR 613.1f) or
//! P/T modifier (layer 7c, CR 613.4c) from attacker declaration (CR 508.1k) until combat ends
//! (CR 511.3). Expectations are printed Oracle values: blocking never satisfies the condition, a
//! second attacker never gains the source's bonus, and the bonus is gone after combat.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChoiceKind, ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice,
};

fn engine_at_declare_attackers(seed: u64, mine: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("forest", mine), deck_with("forest", theirs)]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    // Also injects an eligible Grizzly Bears attacker for player 0.
    advance_to_declare_attackers(&mut e);
    e
}

fn engine_at_main1(seed: u64, mine: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("forest", mine), deck_with("forest", &[])]);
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

fn injected_bears(e: &GameEngine) -> u32 {
    battlefield_object_for_card(e, 0, "grizzly_bears")
}

fn pass_until(e: &mut GameEngine, step: TurnStep) {
    for _ in 0..12 {
        if e.state.turn_step == step {
            return;
        }
        pass_both_players(e);
    }
    panic!("did not reach {step:?}; at {:?}", e.state.turn_step);
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn cast_from_hand(
    e: &mut GameEngine,
    card: &str,
    mana: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

/// (id, printed power, printed toughness)
const FIRST_STRIKERS: &[(&str, u32, u32)] = &[
    ("kor_scythemaster", 3, 1),
    ("voldaren_stinger", 1, 1),
    ("thorned_moloch", 2, 2),
    ("purraj_of_urborg", 2, 3),
];

#[test]
fn issue_561_first_strike_applies_only_while_the_source_is_attacking() {
    for (index, &(id, power, toughness)) in FIRST_STRIKERS.iter().enumerate() {
        let mut e = engine_at_declare_attackers(56_100 + index as u64, &[id], &[]);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        let other = injected_bears(&e);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power), Some(toughness)),
            "{id}: printed body"
        );
        assert!(
            !e.effective_has_keyword(source, Keyword::FirstStrike),
            "{id}: no first strike before attackers are declared"
        );
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");

        e.apply_scenario_command(0, &declare_attackers(vec![source, other]))
            .expect("declare both attackers");
        assert!(
            e.effective_has_keyword(source, Keyword::FirstStrike),
            "{id}: first strike from declaration (CR 508.1k)"
        );
        assert!(
            !e.effective_has_keyword(other, Keyword::FirstStrike),
            "{id}: another attacker does not gain first strike"
        );
        e.apply_scenario_command(0, &pass())
            .expect("active pass attackers");
        e.apply_scenario_command(1, &pass())
            .expect("defender pass attackers");
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: source,
                blocker_id: blocker,
            }]),
        )
        .expect("block the source with a 2/2");
        e.apply_scenario_command(0, &pass())
            .expect("active pass blockers");
        e.apply_scenario_command(1, &pass())
            .expect("defender pass blockers");

        assert_eq!(e.state.turn_step, TurnStep::FirstStrikeDamage, "{id}");
        assert_eq!(
            e.state.objects[&source].damage, 0,
            "{id}: no return damage yet"
        );
        if power >= 2 {
            assert_ne!(
                e.state.objects.get(&blocker).map(|object| object.zone),
                Some(Zone::Battlefield),
                "{id}: the blocker dies before it deals damage"
            );
        } else {
            assert_eq!(
                e.state.objects[&blocker].damage, power,
                "{id}: first-strike damage is dealt in the first step"
            );
        }
        assert_eq!(
            e.state.players[1].life, 20,
            "{id}: the bears without first strike deal no damage in the first step"
        );
        pass_both_players(&mut e);
        assert_eq!(e.state.turn_step, TurnStep::CombatDamage, "{id}");
        assert_eq!(
            e.state.players[1].life, 18,
            "{id}: the bears hit in the regular step"
        );

        pass_until(&mut e, TurnStep::Main2);
        if e.state.objects[&source].zone == Zone::Battlefield {
            assert!(
                !e.effective_has_keyword(source, Keyword::FirstStrike),
                "{id}: first strike ends with combat (CR 511.3)"
            );
        } else {
            assert_eq!(
                id, "voldaren_stinger",
                "only the 1/1 dies to its 2/2 blocker"
            );
        }
    }
}

#[test]
fn issue_561_a_blocking_source_does_not_have_first_strike() {
    let mut e = engine_at_declare_attackers(56_110, &[], &["kor_scythemaster"]);
    let scythemaster = move_ready_to_battlefield(&mut e, 1, "kor_scythemaster");
    let attacker = injected_bears(&e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the bears");
    e.apply_scenario_command(0, &pass())
        .expect("active pass attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass attackers");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: scythemaster,
        }]),
    )
    .expect("Kor Scythemaster blocks");
    assert!(
        !e.effective_has_keyword(scythemaster, Keyword::FirstStrike),
        "blocking is not attacking"
    );
    e.apply_scenario_command(0, &pass())
        .expect("active pass blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass blockers");
    assert_eq!(
        e.state.turn_step,
        TurnStep::CombatDamage,
        "no first-strike damage step (CR 702.7b)"
    );
    for (oid, card) in [(scythemaster, "Kor Scythemaster"), (attacker, "the bears")] {
        assert_ne!(
            e.state.objects.get(&oid).map(|object| object.zone),
            Some(Zone::Battlefield),
            "{card} dies to simultaneous damage"
        );
    }
}

#[test]
fn issue_561_spirit_of_the_night_strikes_first_only_while_attacking() {
    let mut e = engine_at_declare_attackers(56_120, &["spirit_of_the_night"], &[]);
    let spirit = move_ready_to_battlefield(&mut e, 0, "spirit_of_the_night");
    assert_eq!(
        (e.effective_power(spirit), e.effective_toughness(spirit)),
        (Some(6), Some(5))
    );
    for keyword in [Keyword::Flying, Keyword::Trample, Keyword::Haste] {
        assert!(e.effective_has_keyword(spirit, keyword), "{keyword:?}");
    }
    assert!(!e.effective_has_keyword(spirit, Keyword::FirstStrike));
    e.apply_scenario_command(0, &declare_attackers(vec![spirit]))
        .expect("declare Spirit of the Night");
    assert!(e.effective_has_keyword(spirit, Keyword::FirstStrike));
    pass_until(&mut e, TurnStep::FirstStrikeDamage);
    assert_eq!(e.state.players[1].life, 14, "six damage in the first step");
    pass_both_players(&mut e);
    assert_eq!(e.state.players[1].life, 14, "no second hit");
    pass_until(&mut e, TurnStep::Main2);
    assert!(!e.effective_has_keyword(spirit, Keyword::FirstStrike));
}

#[test]
fn issue_561_attacking_power_bonuses_apply_only_during_the_attack() {
    for (index, (id, power, bonus)) in [("grasping_scoundrel", 1, 1), ("unchained_berserker", 1, 2)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine_at_declare_attackers(56_130 + index as u64, &[id], &[]);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        let other = injected_bears(&e);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power), Some(1)),
            "{id}: printed body before attacking"
        );
        e.apply_scenario_command(0, &declare_attackers(vec![source, other]))
            .expect("declare both attackers");
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(power + bonus), Some(1)),
            "{id}: +{bonus}/+0 while attacking"
        );
        assert_eq!(
            e.effective_power(other),
            Some(2),
            "{id}: the bears are unchanged"
        );
        pass_until(&mut e, TurnStep::CombatDamage);
        assert_eq!(
            e.state.players[1].life,
            20 - (power + bonus + 2) as i32,
            "{id}: combat damage uses the attacking power"
        );
        pass_until(&mut e, TurnStep::Main2);
        assert_eq!(
            e.effective_power(source),
            Some(power),
            "{id}: bonus ends with combat"
        );
    }
}

#[test]
fn issue_561_unchained_berserker_keeps_printed_protection_from_white() {
    let mut e = engine_at_main1(56_135, &["unchained_berserker", "swords_to_plowshares"]);
    let berserker = move_ready_to_battlefield(&mut e, 0, "unchained_berserker");
    inject_card_into_hand(&mut e, 0, "swords_to_plowshares");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "swords_to_plowshares");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(berserker)))
        .expect_err("a white spell cannot target it (CR 702.16b)");
}

#[test]
fn issue_561_attacking_flyers_have_flying_only_while_attacking() {
    for (index, id) in ["kitesail_corsair", "vivid_flying_fish"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine_at_declare_attackers(56_140 + index as u64, &[id], &[]);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        let ground = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let flyer = inject_creature_on_battlefield(&mut e, 1, "air_elemental");
        assert!(!e.effective_has_keyword(source, Keyword::Flying), "{id}");
        e.apply_scenario_command(0, &declare_attackers(vec![source]))
            .expect("declare the attacker");
        assert!(
            e.effective_has_keyword(source, Keyword::Flying),
            "{id}: flying immediately after it attacks (2024-11-08 ruling)"
        );
        e.apply_scenario_command(0, &pass())
            .expect("active pass attackers");
        let batch = e
            .apply_scenario_command(1, &pass())
            .expect("defender pass attackers");
        let pairs = &batch.legal_by_player[&1].legal_block_pairs;
        assert!(
            !pairs
                .iter()
                .any(|pair| pair.attacker_id == source && pair.blocker_id == ground),
            "{id}: a ground creature cannot block it (CR 702.9b)"
        );
        assert!(
            pairs
                .iter()
                .any(|pair| pair.attacker_id == source && pair.blocker_id == flyer),
            "{id}: a flyer can block it"
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: source,
                blocker_id: ground,
            }]),
        )
        .expect_err("the ground block is illegal");
    }
}

#[test]
fn issue_561_a_blocking_kitesail_corsair_cannot_block_a_flyer() {
    let mut e = engine_at_declare_attackers(56_145, &["air_elemental"], &["kitesail_corsair"]);
    let corsair = move_ready_to_battlefield(&mut e, 1, "kitesail_corsair");
    let flyer = move_ready_to_battlefield(&mut e, 0, "air_elemental");
    let ground = injected_bears(&e);
    e.apply_scenario_command(0, &declare_attackers(vec![flyer, ground]))
        .expect("declare both attackers");
    e.apply_scenario_command(0, &pass())
        .expect("active pass attackers");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("defender pass attackers");
    assert!(!e.effective_has_keyword(corsair, Keyword::Flying));
    let pairs = &batch.legal_by_player[&1].legal_block_pairs;
    assert!(
        !pairs
            .iter()
            .any(|pair| pair.attacker_id == flyer && pair.blocker_id == corsair),
        "a defending Corsair has no flying to block a flyer"
    );
    assert!(pairs
        .iter()
        .any(|pair| pair.attacker_id == ground && pair.blocker_id == corsair));
}

#[test]
fn issue_561_voldaren_stinger_pumps_itself_and_strikes_first_when_attacking() {
    let mut e = engine_at_declare_attackers(56_150, &["voldaren_stinger"], &[]);
    let stinger = move_ready_to_battlefield(&mut e, 0, "voldaren_stinger");
    let other = injected_bears(&e);
    e.apply_scenario_command(0, &declare_attackers(vec![stinger, other]))
        .expect("declare both attackers");
    assert!(e.effective_has_keyword(stinger, Keyword::FirstStrike));
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, stinger, 0, vec![]))
        .expect("activate {2}{R} after attacking");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact activation cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(stinger), e.effective_toughness(stinger)),
        (Some(3), Some(1)),
        "+2/+0 until end of turn"
    );
    assert_eq!(
        e.effective_power(other),
        Some(2),
        "only the source is pumped"
    );
    pass_until(&mut e, TurnStep::FirstStrikeDamage);
    assert_eq!(e.state.players[1].life, 17, "three first-strike damage");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 15,
        "the bears hit in the regular step"
    );
    pass_until(&mut e, TurnStep::Main2);
    assert_eq!(
        (
            e.effective_power(stinger),
            e.effective_has_keyword(stinger, Keyword::FirstStrike)
        ),
        (Some(3), false),
        "the pump lasts the turn; first strike ends with combat"
    );
}

#[test]
fn issue_561_thorned_moloch_prowess_pumps_only_itself() {
    let mut e = engine_at_main1(56_160, &["thorned_moloch"]);
    let moloch = move_ready_to_battlefield(&mut e, 0, "thorned_moloch");
    cast_from_hand(
        &mut e,
        "shock",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18, "Shock resolved");
    assert_eq!(
        (e.effective_power(moloch), e.effective_toughness(moloch)),
        (Some(3), Some(3)),
        "prowess: +1/+1 for a noncreature spell"
    );
    assert!(!e.effective_has_keyword(moloch, Keyword::FirstStrike));
}

#[test]
fn issue_561_purraj_of_urborg_pays_black_for_a_counter_or_declines() {
    for pay in [true, false] {
        let mut e = engine_at_main1(56_170 + u64::from(pay), &["purraj_of_urborg"]);
        let purraj = move_ready_to_battlefield(&mut e, 0, "purraj_of_urborg");
        cast_from_hand(
            &mut e,
            "dark_ritual",
            ManaGift {
                b: 1,
                ..Default::default()
            },
            vec![],
        );
        give_mana(
            &mut e,
            0,
            ManaGift {
                b: 1,
                ..Default::default()
            },
        );
        let batch = pass_both_players_with_batch(&mut e);
        let choice = find_resolution_choice(&batch).expect("pay-or-pass branch");
        assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
        assert_eq!(choice.deciding_player_id, 0);
        if pay {
            e.apply_scenario_command(0, &select_branch(0))
                .expect("select the pay branch");
            submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
                .expect("pay {B}");
        } else {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(ResolutionChoiceDecision::Decline),
            )
            .expect("decline");
        }
        assert_eq!(
            (e.effective_power(purraj), e.effective_toughness(purraj)),
            if pay {
                (Some(3), Some(4))
            } else {
                (Some(2), Some(3))
            },
            "pay={pay}: one +1/+1 counter only when {{B}} is paid"
        );
        assert_eq!(
            pool(&e).2,
            if pay { 0 } else { 1 },
            "pay={pay}: exact payment"
        );
    }
}
