//! Actual-card scenarios for the queue-v123 three-family batch.
//!
//! * `q123-01-pump-keyword`: Daring Leap, Sangrite Surge, Uncaged Fury, Sudden Breakthrough;
//! * `q123-02-modal-two-mode`: Artistic Refusal, Run Ashore, Shredded Sails;
//! * `q123-03-resource-doubling`: Anointed Procession, Parallel Lives, Boon Reflection,
//!   Mr. Spock, Science Officer.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a value
//! read back from the definition under test.
//!
//! CR 111.1/111.4 (tokens), 115.1a/601.2c (targets), 119.3 (life gain), 121.1 (draw), 400.3/401.4
//! (library placement), 601.2b/601.2c (modal choice and targets), 608.2b (stale targets), 608.2c
//! (printed order), 611.2a/613.4c/514.2 (until-end-of-turn pump), 613.1f (keyword grants in layer
//! 6), 614.5/616 (replacement effects), 700.2 (modal choice), 701.6 (counter), 701.8 (destroy),
//! 701.9 (discard), 701.26 (tap), 702.4 (double strike), 702.7 (first strike), 702.9 (flying),
//! 702.29 (cycling) and 702.51 (convoke).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, BlockPair, ChoiceKind,
    ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRef,
};

// ============================================================================
// Shared helpers
// ============================================================================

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

fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cast_named(e: &mut GameEngine, card: &str, mana: ManaGift, targets: Vec<TargetRef>) {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_entire_stack_two_player(e);
}

fn health(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].life
}

/// Finish a resolution that may park for replacement-effect ordering. The pending presentation's
/// candidate ids are the offered application ids, and the deciding player chooses one per event.
fn resolve_with_replacements(e: &mut GameEngine) {
    for _ in 0..64 {
        if let Some(pending) = e.state.pending_resolution.as_ref() {
            assert_eq!(
                pending.presentation.choice_kind,
                ChoiceKind::ReplacementEffect,
                "the draw-doubler fixtures only park for replacement ordering"
            );
            let chosen = pending.presentation.candidates[0];
            let actor = pending.deciding_player;
            e.apply_scenario_command(actor, &submit_resolution_choice(vec![chosen]))
                .expect("choose a replacement application");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass to finish resolution");
    }
    panic!("resolution stalled before the stack emptied");
}

fn cast_named_with_replacements(
    e: &mut GameEngine,
    card: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_with_replacements(e);
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn hand_ability(e: &GameEngine, source: u32) -> RuledCommand {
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
            ability_index: 0,
            ..Default::default()
        })),
    }
}

fn advance_to_next_upkeep(engine: &mut GameEngine) {
    let starting_turn = engine.state.turn_instance;
    for _ in 0..240 {
        if engine.state.turn_instance > starting_turn
            && engine.state.turn_step == tricerules_core::TurnStep::Upkeep
        {
            return;
        }
        resolve_cleanup_discards_if_any(engine);
        let priority = engine.state.priority_player_id();
        engine
            .apply_scenario_command(priority, &pass())
            .expect("advance to the next upkeep");
    }
    panic!("turn advancement stalled before the next upkeep");
}

// ============================================================================
// Family 01: pump + keyword
// ============================================================================

#[test]
fn q123_pump_keyword_canary_simplest_uncaged_fury_grants_exact_pump_and_double_strike() {
    let mut e = engine(123_010_001, &[], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_named(
        &mut e,
        "uncaged_fury",
        gift(0, 0, 0, 1, 0, 2),
        target_object(bear),
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3)),
        "the printed +1/+1 is applied in layer 7c"
    );
    assert!(
        e.effective_has_keyword(bear, Keyword::DoubleStrike),
        "the printed double-strike keyword is granted in layer 6"
    );
    assert!(
        !e.effective_has_keyword(bear, Keyword::FirstStrike),
        "double strike is not first strike"
    );
    assert!(
        !e.effective_has_keyword(bear, Keyword::Flying),
        "no keyword outside the printed text"
    );
}

#[test]
fn q123_pump_keyword_canary_hardest_sudden_breakthrough_adds_first_strike_and_a_treasure() {
    let mut e = engine(123_010_002, &[], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 1, 1);
    cast_named(
        &mut e,
        "sudden_breakthrough",
        gift(0, 0, 0, 1, 0, 1),
        target_object(bear),
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(1)),
        "the printed +2/+0 is applied in layer 7c"
    );
    assert!(
        e.effective_has_keyword(bear, Keyword::FirstStrike),
        "the printed first-strike keyword is granted"
    );
    assert!(
        !e.effective_has_keyword(bear, Keyword::DoubleStrike),
        "first strike is not double strike"
    );
    let treasures = battlefield_token_oids(&e, 0, "treasure");
    assert_eq!(treasures.len(), 1, "exactly one Treasure token is created");
    assert_eq!(
        e.state.objects[&treasures[0]].controller, 0,
        "the caster controls the Treasure"
    );
    assert!(
        battlefield_token_oids(&e, 1, "treasure").is_empty(),
        "no Treasure enters under the opponent"
    );
}

struct PumpCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
}

fn pump_cases() -> [PumpCase; 4] {
    [
        PumpCase {
            id: "daring_leap",
            mana: gift(1, 1, 0, 0, 0, 1),
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Flying, Keyword::FirstStrike],
        },
        PumpCase {
            id: "sangrite_surge",
            mana: gift(0, 0, 0, 1, 1, 4),
            power: 5,
            toughness: 5,
            keywords: &[Keyword::DoubleStrike],
        },
        PumpCase {
            id: "uncaged_fury",
            mana: gift(0, 0, 0, 1, 0, 2),
            power: 3,
            toughness: 3,
            keywords: &[Keyword::DoubleStrike],
        },
        PumpCase {
            id: "sudden_breakthrough",
            mana: gift(0, 0, 0, 1, 0, 1),
            power: 4,
            toughness: 2,
            keywords: &[Keyword::FirstStrike],
        },
    ]
}

#[test]
fn q123_pump_keyword_each_member_applies_its_printed_values() {
    for (index, case) in pump_cases().into_iter().enumerate() {
        let mut e = engine(123_010_100 + index as u64, &[], &[]);
        let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        cast_named(&mut e, case.id, case.mana, target_object(bear));
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed pump",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(bear, *keyword),
                "{}: printed keyword {keyword:?}",
                case.id
            );
        }
        let treasure_count = battlefield_token_oids(&e, 0, "treasure").len();
        assert_eq!(
            treasure_count,
            usize::from(case.id == "sudden_breakthrough"),
            "{}: only the printed Treasure rider creates a token",
            case.id
        );
    }
}

#[test]
fn q123_pump_keyword_cards_fizzle_when_the_target_left() {
    for (index, case) in pump_cases().into_iter().enumerate() {
        let mut e = engine(123_010_200 + index as u64, &[], &[]);
        let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let bystander = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.mana);
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(slot, target_object(bear)))
            .expect("cast at the doomed target");
        move_permanent_to_graveyard(&mut e, 0, bear);
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.state.players[0].graveyard.contains(&bear),
            "{}: the stale target stays in the graveyard",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(bystander),
                e.effective_toughness(bystander)
            ),
            (Some(2), Some(2)),
            "{}: the fizzled spell did not pump another creature",
            case.id
        );
        assert_eq!(
            battlefield_token_oids(&e, 0, "treasure").len(),
            0,
            "{}: a fizzled spell creates no Treasure",
            case.id
        );
        assert!(
            count_card_id_in_graveyard(&e, 0, case.id) == 1,
            "{}: the fizzled spell is in its owner's graveyard",
            case.id
        );
    }
}

#[test]
fn q123_pump_keyword_cards_reject_a_noncreature_target() {
    for (index, case) in pump_cases().into_iter().enumerate() {
        assert!(
            tricerules_cards::registry::global().get(case.id).is_some(),
            "{}: the card under test must be registered",
            case.id
        );
        let mut e = engine(123_010_300 + index as u64, &[], &[]);
        let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.mana);
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_object(artifact)))
                .is_err(),
            "{}: an artifact is not a legal creature target",
            case.id
        );
        assert_eq!(
            e.state.objects[&artifact].zone,
            Zone::Battlefield,
            "{}: the rejected cast leaves the artifact alone",
            case.id
        );
    }
}

#[test]
fn q123_pump_keyword_cards_expire_during_cleanup() {
    let case = &pump_cases()[2];
    let mut e = engine(123_010_400, &[], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_named(&mut e, case.id, case.mana, target_object(bear));
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3)),
        "the pump is active in the current turn"
    );
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "the pump expires during cleanup (CR 514.2)"
    );
    assert!(
        !e.effective_has_keyword(bear, Keyword::DoubleStrike),
        "the keyword grant also expires"
    );
}

#[test]
fn q123_pump_keyword_daring_leap_after_blockers_stays_blocked() {
    // Pinned 2004-10-04: granting flying after a blocker is assigned does not remove the block.
    let decks = Some(vec![
        deck_with("forest", &["grizzly_bears"]),
        deck_with("forest", &["grizzly_bears"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        123_010_500,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    let attacker = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the blocker");

    // The active player still has priority in the declare-blockers step.
    inject_card_into_hand(&mut e, 0, "daring_leap");
    give_mana(&mut e, 0, gift(1, 1, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "daring_leap");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(attacker)))
        .expect("cast Daring Leap after the block");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(attacker, Keyword::Flying),
        "the printed flying is granted"
    );
    assert_eq!(
        e.state
            .combat
            .as_ref()
            .expect("combat state")
            .blockers
            .get(&attacker),
        Some(&vec![blocker]),
        "the attacker remains blocked after the grant"
    );

    // First-strike damage resolves against the blocker, and the player takes nothing.
    let life_before = health(&e, 1);
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&blocker),
        "the pumped first-strike attacker kills the 2/2 blocker"
    );
    assert_eq!(
        health(&e, 1),
        life_before,
        "no combat damage reaches the player because the attack stayed blocked"
    );
    assert_eq!(
        e.state.objects[&attacker].zone,
        Zone::Battlefield,
        "the attacker survives the blocker's absent return damage"
    );
}

// ============================================================================
// Family 02: modal two-mode
// ============================================================================

#[test]
fn q123_modal_canary_simplest_shredded_sails_chooses_exactly_one_mode() {
    let mut e = engine(123_020_001, &[], &[]);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bone_saw");
    inject_card_into_hand(&mut e, 0, "shredded_sails");
    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "shredded_sails");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(slot, vec![(0, target_object(artifact))]),
    )
    .expect("cast the destroy-artifact mode");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Graveyard,
        "the artifact is destroyed"
    );
    assert!(
        e.state.players[1].graveyard.contains(&artifact),
        "the destroyed artifact is in its owner's graveyard"
    );

    // The second mode is a four-damage flier-only effect. A 5/5 flier survives with exactly four
    // marked damage, so the printed amount is observable.
    let mut e = engine(123_020_002, &[], &["serra_angel"]);
    let flier = inject_creature_with_stats(&mut e, 1, "serra_angel", 5, 5);
    inject_card_into_hand(&mut e, 0, "shredded_sails");
    give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "shredded_sails");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(flier))]))
        .expect("cast the damage mode");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&flier].damage, 4,
        "exactly the printed four damage is marked"
    );
    assert_eq!(
        e.state.objects[&flier].zone,
        Zone::Battlefield,
        "a 5/5 flier survives four damage"
    );
}

#[test]
fn q123_modal_canary_hardest_run_ashore_keeps_a_bounced_aura_out_of_the_graveyard() {
    // Pinned 2021-02-05: both modes resolve in printed order with nothing between them. The Aura is
    // returned to hand before state-based actions can see it unattached.
    let mut e = engine(123_020_101, &[], &[]);
    // The permanent is owned and controlled by player 1 while player 0 is the caster, so the
    // placement chooser proves the owner contract rather than the caster's identity.
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_named(
        &mut e,
        "flight",
        gift(0, 1, 0, 0, 0, 0),
        target_object(creature),
    );
    let aura = battlefield_object_for_card(&e, 0, "flight");

    inject_card_into_hand(&mut e, 0, "run_ashore");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "run_ashore");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(creature)), (1, target_object(aura))],
        ),
    )
    .expect("cast both Run Ashore modes");
    e.apply_scenario_command(0, &pass())
        .expect("caster passes priority");
    let parked = e
        .apply_scenario_command(1, &pass())
        .expect("spell resolves to the owner placement choice");
    let choice = find_resolution_choice(&parked).expect("top or bottom choice");
    assert_eq!(
        choice.deciding_player_id, 1,
        "the owner, not the caster, chooses top or bottom"
    );
    assert_eq!(choice.resolution_branches[0].label, "Top");
    assert_eq!(choice.resolution_branches[1].label, "Bottom");
    assert!(
        e.apply_scenario_command(0, &select_branch(1)).is_err(),
        "the caster is not the owner and may not choose the placement"
    );
    e.apply_scenario_command(1, &select_branch(1))
        .expect("the owner chooses bottom");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Library,
        "the first mode puts the creature into its owner's library"
    );
    assert_eq!(
        e.state.players[1].library.back(),
        Some(&creature),
        "the owner's bottom choice puts it on the bottom"
    );
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Hand,
        "the second mode returns the Aura to its owner's hand before state-based actions"
    );
    assert!(
        e.state.players[0].hand.contains(&aura),
        "the Aura is in its owner's hand"
    );
    assert!(
        !e.state.players[0].graveyard.contains(&aura),
        "the Aura never reaches the graveyard"
    );
}

#[test]
fn q123_modal_run_ashore_same_target_resolves_placement_before_bounce() {
    // The first mode resolves first. It moves the shared target to the library, so the second
    // mode's target is illegal and the bounce does nothing. Reversing the modes would leave the
    // creature in hand, which this final state excludes.
    let mut e = engine(123_020_102, &[], &[]);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "run_ashore");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "run_ashore");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(creature)), (1, target_object(creature))],
        ),
    )
    .expect("cast both modes at the same permanent");
    e.apply_scenario_command(0, &pass())
        .expect("caster passes priority");
    let parked = e
        .apply_scenario_command(1, &pass())
        .expect("owner placement choice");
    let _ = find_resolution_choice(&parked).expect("placement choice");
    e.apply_scenario_command(0, &select_branch(0))
        .expect("owner chooses top");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Library,
        "the placement mode resolved first"
    );
    assert_eq!(
        e.state.players[0].library.front(),
        Some(&creature),
        "the top choice is the final placement"
    );
    assert!(
        !e.state.players[0].hand.contains(&creature),
        "the later bounce mode did not resolve against the departed permanent"
    );
}

#[test]
fn q123_modal_artistic_refusal_counters_a_spell() {
    let mut e = engine(123_020_201, &[], &[]);
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 1, 1));
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bear_slot, Vec::new()))
        .expect("cast the bear");
    let bear_spell = e.state.stack.last().expect("bear on the stack").id;

    inject_card_into_hand(&mut e, 0, "artistic_refusal");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "artistic_refusal");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(slot, vec![(0, target_object(bear_spell))]),
    )
    .expect("cast the counter mode");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.stack.is_empty(), "both spells left the stack");
    assert!(
        !e.state.players.iter().any(|p| p
            .battlefield
            .iter()
            .any(|oid| { e.state.objects[oid].card_id == "grizzly_bears" })),
        "the countered creature spell never entered the battlefield"
    );
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "grizzly_bears"),
        1,
        "the countered creature card is in its owner's graveyard"
    );
}

#[test]
fn q123_modal_artistic_refusal_draws_then_discards() {
    let mut e = engine(123_020_202, &[], &[]);
    let first = inject_library_card(&mut e, 0, "forest");
    let second = inject_library_card(&mut e, 0, "forest");
    e.state.players[0]
        .library
        .retain(|oid| *oid != first && *oid != second);
    e.state.players[0].library.push_front(first);
    e.state.players[0].library.push_front(second);
    let hand_before = e.state.players[0].hand.len();
    inject_card_into_hand(&mut e, 0, "artistic_refusal");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "artistic_refusal");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, Vec::new())]))
        .expect("cast the draw-and-discard mode");
    resolve_entire_stack_two_player(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the printed discard is pending");
    assert!(
        pending.presentation.candidates.contains(&first)
            && pending.presentation.candidates.contains(&second),
        "both drawn cards are offered to the discard choice"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![first]))
        .expect("discard one drawn card");
    assert_eq!(
        e.state.objects[&first].zone,
        Zone::Graveyard,
        "the chosen card is discarded"
    );
    assert_eq!(
        e.state.objects[&second].zone,
        Zone::Hand,
        "the other drawn card stays in hand"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "draw two then discard one leaves one net card"
    );
}

fn draft_convoke(
    engine: &GameEngine,
    card: &str,
    convoked: &[u32],
    mana: &ManaGift,
    targets: Vec<TargetRef>,
) -> tricerules_proto::ruled::v1::CastSpell {
    let hand = hand_index_for_card(engine, 0, card);
    let hand_object = engine.state.players[0].hand[hand];
    tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets,
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: hand_object,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&hand_object)
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: engine.state.command_index,
            convoke: convoked
                .iter()
                .map(
                    |&oid| tricerules_proto::ruled::v1::ObjectPaymentContribution {
                        object: Some(tricerules_proto::ruled::v1::CostObjectRef {
                            object_id: oid,
                            zone_change_generation: engine
                                .state
                                .zone_change_generation
                                .get(&oid)
                                .copied()
                                .unwrap_or(0),
                        }),
                        kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                    },
                )
                .collect(),
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                w: mana.w,
                u: mana.u,
                b: mana.b,
                r: mana.r,
                g: mana.g,
                c: mana.c,
            }),
        }),
        ..Default::default()
    }
}

#[test]
fn q123_modal_artistic_refusal_convokes_a_creature_toward_the_generic_cost() {
    let mut e = engine(123_020_204, &[], &[]);
    let helper = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let first = inject_library_card(&mut e, 0, "forest");
    let second = inject_library_card(&mut e, 0, "forest");
    e.state.players[0]
        .library
        .retain(|oid| *oid != first && *oid != second);
    e.state.players[0].library.push_front(first);
    e.state.players[0].library.push_front(second);
    inject_card_into_hand(&mut e, 0, "artistic_refusal");
    let mana = gift(0, 2, 0, 0, 0, 3); // {4}{U}{U} minus one generic from convoke
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 3));
    let mut cast = draft_convoke(&e, "artistic_refusal", &[helper], &mana, Vec::new());
    cast.selected_modes = vec![tricerules_proto::ruled::v1::SelectedSpellMode {
        mode_index: 1,
        targets: Vec::new(),
    }];
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(cast)),
        },
    )
    .expect("convoke pays for the draw-and-discard mode");
    assert!(
        e.state.objects[&helper].tapped,
        "the convoked creature is tapped after the cost is paid"
    );
    resolve_entire_stack_two_player(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the printed discard is pending after the draw");
    let discard = pending.presentation.candidates[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![discard]))
        .expect("discard one drawn card");
    assert_eq!(
        e.state.objects[&discard].zone,
        Zone::Graveyard,
        "the draw-and-discard mode resolved after the convoked cast"
    );
}

#[test]
fn q123_modal_artistic_refusal_illegal_counter_target_fizzles_the_whole_spell() {
    // Pinned 2023-04-14: if both modes are chosen and the first mode's spell target is illegal at
    // resolution, the whole spell does not resolve, so the draw/discard mode does nothing either.
    let mut e = engine(123_020_203, &[], &[]);
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 1, 1));
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bear_slot, Vec::new()))
        .expect("cast the bear");
    let bear_spell = e.state.stack.last().expect("bear on the stack").id;

    inject_card_into_hand(&mut e, 0, "artistic_refusal");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "artistic_refusal");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(slot, vec![(0, target_object(bear_spell)), (1, Vec::new())]),
    )
    .expect("cast both modes");

    inject_card_into_hand(&mut e, 0, "counterspell");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 0));
    let counter_slot = hand_index_for_card(&e, 0, "counterspell");
    e.apply_scenario_command(0, &cast_spell(counter_slot, target_object(bear_spell)))
        .expect("counter the bear in response");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    // Counterspell resolves first, then Artistic Refusal sees only an illegal target.
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.pending_resolution.is_none(),
        "the whole Artistic Refusal fizzles without a discard choice"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the fizzled spell draws no cards"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "the fizzled spell takes no cards from the library"
    );
    assert!(
        count_card_id_in_graveyard(&e, 0, "grizzly_bears") == 1,
        "the countered bear is in the graveyard"
    );
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "artistic_refusal"),
        1,
        "Artistic Refusal itself is in the graveyard"
    );
}

#[test]
fn q123_modal_run_ashore_modes_work_alone() {
    // Mode 0 alone: the owner chooses the top of the library.
    let mut e = engine(123_020_301, &[], &[]);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "run_ashore");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "run_ashore");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(slot, vec![(0, target_object(creature))]),
    )
    .expect("cast the placement mode");
    e.apply_scenario_command(0, &pass()).expect("caster pass");
    let parked = e
        .apply_scenario_command(1, &pass())
        .expect("owner placement choice");
    let _ = find_resolution_choice(&parked).expect("placement choice");
    e.apply_scenario_command(0, &select_branch(0))
        .expect("owner chooses top");
    assert_eq!(
        e.state.players[0].library.front(),
        Some(&creature),
        "the top choice puts the permanent on top"
    );

    // Mode 1 alone: bounce the permanent to hand.
    let mut e = engine(123_020_302, &[], &[]);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "run_ashore");
    give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "run_ashore");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(slot, vec![(1, target_object(creature))]),
    )
    .expect("cast the bounce mode");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[0].hand.contains(&creature),
        "the bounce mode returns the creature to its owner's hand"
    );
}

#[test]
fn q123_modal_run_ashore_rejects_lands_in_both_modes() {
    for mode in [0, 1] {
        assert!(
            tricerules_cards::registry::global()
                .get("run_ashore")
                .is_some(),
            "the card under test must be registered"
        );
        let mut e = engine(123_020_310 + mode as u64, &[], &[]);
        let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
        inject_card_into_hand(&mut e, 0, "run_ashore");
        give_mana(&mut e, 0, gift(0, 2, 0, 0, 0, 4));
        let slot = hand_index_for_card(&e, 0, "run_ashore");
        assert!(
            e.apply_scenario_command(
                0,
                &cast_modal_spell(slot, vec![(mode, target_object(land))]),
            )
            .is_err(),
            "mode {mode}: a land is not a legal nonland-permanent target"
        );
        assert_eq!(
            e.state.objects[&land].zone,
            Zone::Battlefield,
            "mode {mode}: the rejected cast leaves the land alone"
        );
    }
}

#[test]
fn q123_modal_shredded_sails_rejects_wrong_target_types() {
    assert!(
        tricerules_cards::registry::global()
            .get("shredded_sails")
            .is_some(),
        "the card under test must be registered"
    );
    let mut artifact_mode = engine(123_020_401, &[], &[]);
    let bear = inject_creature_with_stats(&mut artifact_mode, 0, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut artifact_mode, 0, "shredded_sails");
    give_mana(&mut artifact_mode, 0, gift(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&artifact_mode, 0, "shredded_sails");
    assert!(
        artifact_mode
            .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(bear))]))
            .is_err(),
        "the artifact mode rejects a creature"
    );
    assert!(
        artifact_mode.state.players[0].hand.contains(&card),
        "the rejected artifact-mode cast leaves the card in hand"
    );

    let mut damage_mode = engine(123_020_402, &[], &[]);
    let artifact = inject_permanent_on_battlefield(&mut damage_mode, 1, "bone_saw");
    let card = inject_card_into_hand(&mut damage_mode, 0, "shredded_sails");
    give_mana(&mut damage_mode, 0, gift(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&damage_mode, 0, "shredded_sails");
    assert!(
        damage_mode
            .apply_scenario_command(
                0,
                &cast_modal_spell(slot, vec![(1, target_object(artifact))])
            )
            .is_err(),
        "the flying-damage mode rejects a nonflier"
    );
    assert!(
        damage_mode.state.players[0].hand.contains(&card),
        "the rejected damage-mode cast leaves the card in hand"
    );
}

#[test]
fn q123_modal_shredded_sails_cycles_for_two_and_draws_one() {
    let mut e = engine(123_020_402, &[], &[]);
    let card = inject_card_into_hand(&mut e, 0, "shredded_sails");
    let drawn = inject_library_card(&mut e, 0, "forest");
    e.state.players[0].library.retain(|oid| *oid != drawn);
    e.state.players[0].library.push_front(drawn);
    let hand_before = e.state.players[0].hand.len();
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability(&e, card))
        .expect("activate Cycling {2}");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling discards the card as a cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[0].hand.contains(&drawn),
        "cycling draws exactly one card"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "discard one then draw one"
    );
}

#[test]
fn q123_modal_members_offer_their_printed_mode_bounds() {
    let registry = tricerules_cards::registry::global();
    for (id, max_modes) in [
        ("artistic_refusal", 2),
        ("run_ashore", 2),
        ("shredded_sails", 1),
    ] {
        let face = registry
            .get(id)
            .unwrap_or_else(|| panic!("{id}: missing definition"))
            .primary_face();
        let modal = face
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: one printed modal ability"));
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, max_modes),
            "{id}: printed mode bound"
        );
        assert_eq!(
            modal.modes.len(),
            2,
            "{id}: exactly two printed bullet modes"
        );
        for (index, mode) in modal.modes.iter().enumerate() {
            assert!(
                !mode.effects.is_empty() || mode.program.is_some(),
                "{id}: mode {index} has a resolution body"
            );
        }
    }
    let sails = registry
        .get("shredded_sails")
        .expect("Shredded Sails")
        .primary_face();
    assert_eq!(
        sails.activated_abilities.len(),
        1,
        "Shredded Sails prints one cycling ability"
    );
}

// ============================================================================
// Family 03: resource doubling
// ============================================================================

#[test]
fn q123_doubling_canary_simplest_boon_reflection_doubles_life_gain() {
    let mut e = engine(123_030_001, &[], &[]);
    let boon = inject_permanent_on_battlefield(&mut e, 0, "boon_reflection");
    assert_eq!(e.state.objects[&boon].controller, 0);
    let life_before = health(&e, 0);
    cast_named(
        &mut e,
        "healing_hands",
        gift(1, 0, 0, 0, 0, 2),
        target_player(0),
    );
    assert_eq!(
        health(&e, 0),
        life_before + 8,
        "the printed four life becomes eight under Boon Reflection"
    );
}

#[test]
fn q123_doubling_canary_hardest_anointed_procession_stacks_token_creation() {
    let mut e = engine(123_030_101, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "anointed_procession");
    inject_permanent_on_battlefield(&mut e, 0, "anointed_procession");
    cast_named(
        &mut e,
        "call_the_cavalry",
        gift(1, 0, 0, 0, 0, 3),
        Vec::new(),
    );
    let knights = battlefield_token_oids(&e, 0, "knight_w_2_2_vigilance");
    assert_eq!(
        knights.len(),
        8,
        "two Anointed Processions quadruple the printed two tokens (pinned 2017-04-18)"
    );
    let unique: std::collections::HashSet<u32> = knights.iter().copied().collect();
    assert_eq!(
        unique.len(),
        8,
        "each doubled token has its own object identity"
    );
    for knight in knights {
        assert_eq!(e.state.objects[&knight].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&knight].controller, 0);
        assert_eq!(e.effective_power(knight), Some(2));
        assert_eq!(e.effective_toughness(knight), Some(2));
        assert!(
            e.effective_has_keyword(knight, Keyword::Vigilance),
            "the printed 2/2 vigilance Knight token is doubled with its keyword"
        );
    }
    assert!(
        battlefield_token_oids(&e, 1, "knight_w_2_2_vigilance").is_empty(),
        "no token enters under the opponent"
    );
}

#[test]
fn q123_doubling_each_member_doubles_its_resource() {
    // Anointed Procession: one copy doubles the printed two Knights to four.
    let mut e = engine(123_030_200, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "anointed_procession");
    cast_named(
        &mut e,
        "call_the_cavalry",
        gift(1, 0, 0, 0, 0, 3),
        Vec::new(),
    );
    assert_eq!(
        battlefield_token_oids(&e, 0, "knight_w_2_2_vigilance").len(),
        4,
        "Anointed Procession doubles one token instruction"
    );

    // Parallel Lives: the same doubled count per the pinned 2023-09-01 ruling.
    let mut e = engine(123_030_201, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "parallel_lives");
    cast_named(
        &mut e,
        "call_the_cavalry",
        gift(1, 0, 0, 0, 0, 3),
        Vec::new(),
    );
    assert_eq!(
        battlefield_token_oids(&e, 0, "knight_w_2_2_vigilance").len(),
        4,
        "Parallel Lives doubles one token instruction"
    );

    // Boon Reflection: four life becomes eight.
    let mut e = engine(123_030_202, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "boon_reflection");
    let before = health(&e, 0);
    cast_named(
        &mut e,
        "healing_hands",
        gift(1, 0, 0, 0, 0, 2),
        target_player(0),
    );
    assert_eq!(
        health(&e, 0),
        before + 8,
        "Boon Reflection doubles life gain"
    );

    // Mr. Spock: Divination's two cards become four.
    let mut e = engine(123_030_203, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "mr._spock,_science_officer");
    let library_before = e.state.players[0].library.len();
    let hand_before = e.state.players[0].hand.len();
    cast_named(&mut e, "divination", gift(0, 1, 0, 0, 0, 2), Vec::new());
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 4,
        "Mr. Spock doubles each of the two card draws"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 4,
        "four cards are drawn and Divination leaves the hand"
    );
}

#[test]
fn q123_doubling_parallel_lives_two_copies_stack() {
    // Pinned 2023-09-01: two Parallel Lives create four times the original number.
    let mut e = engine(1_230_302_010, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "parallel_lives");
    inject_permanent_on_battlefield(&mut e, 0, "parallel_lives");
    cast_named(
        &mut e,
        "call_the_cavalry",
        gift(1, 0, 0, 0, 0, 3),
        Vec::new(),
    );
    assert_eq!(
        battlefield_token_oids(&e, 0, "knight_w_2_2_vigilance").len(),
        8,
        "two Parallel Lives quadruple the printed two Knights"
    );
}

#[test]
fn q123_doubling_parallel_lives_preserves_the_tapped_property() {
    let mut e = engine(123_030_300, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "parallel_lives");
    let moxite = inject_permanent_on_battlefield(&mut e, 0, "melded_moxite");
    give_mana(&mut e, 0, gift(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(0, &activate_ability_for(&e, moxite, 0, Vec::new()))
        .expect("activate Melded Moxite");
    resolve_entire_stack_two_player(&mut e);
    let robots = battlefield_token_oids(&e, 0, "robot_c_2_2");
    assert_eq!(
        robots.len(),
        2,
        "Parallel Lives doubles the printed one token"
    );
    assert!(
        robots.iter().all(|robot| e.state.objects[robot].tapped),
        "the additional token keeps the original 'tapped' property"
    );
}

#[test]
fn q123_doubling_token_replacement_uses_the_recipient_controller() {
    let mut e = engine(123_030_301, &[], &["grizzly_bears"]);
    inject_permanent_on_battlefield(&mut e, 0, "anointed_procession");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_named(
        &mut e,
        "beast_within",
        gift(0, 0, 0, 0, 1, 2),
        target_object(victim),
    );
    assert_eq!(
        battlefield_token_oids(&e, 1, "beast_g_3_3").len(),
        1,
        "the opponent's token is not doubled by the caster's Anointed Procession"
    );
    assert!(
        battlefield_token_oids(&e, 0, "beast_g_3_3").is_empty(),
        "the token enters under the affected permanent's controller"
    );

    // The positive direction: the token recipient's own Anointed Procession applies even though
    // the caster controls none.
    let mut e = engine(123_030_302, &["grizzly_bears"], &["grizzly_bears"]);
    inject_permanent_on_battlefield(&mut e, 1, "anointed_procession");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_named(
        &mut e,
        "beast_within",
        gift(0, 0, 0, 0, 1, 2),
        target_object(victim),
    );
    assert_eq!(
        battlefield_token_oids(&e, 1, "beast_g_3_3").len(),
        2,
        "the recipient's Anointed Procession doubles the opponent-created token"
    );
    assert!(
        battlefield_token_oids(&e, 0, "beast_g_3_3").is_empty(),
        "the doubled tokens still enter under the recipient"
    );
}

#[test]
fn q123_doubling_multiple_identical_replacements_compound() {
    // Two Boon Reflections multiply one life gain by four.
    let mut e = engine(123_030_400, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "boon_reflection");
    inject_permanent_on_battlefield(&mut e, 0, "boon_reflection");
    let before = health(&e, 0);
    cast_named(
        &mut e,
        "healing_hands",
        gift(1, 0, 0, 0, 0, 2),
        target_player(0),
    );
    assert_eq!(
        health(&e, 0),
        before + 16,
        "two Boon Reflections quadruple the printed four life"
    );

    // Mr. Spock and Thought Reflection each double the same draws.
    let mut e = engine(123_030_401, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 0, "mr._spock,_science_officer");
    inject_permanent_on_battlefield(&mut e, 0, "thought_reflection");
    let library_before = e.state.players[0].library.len();
    cast_named_with_replacements(&mut e, "divination", gift(0, 1, 0, 0, 0, 2), Vec::new());
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 8,
        "two identical draw doublers make Divination draw eight"
    );
}

#[test]
fn q123_doubling_does_not_double_an_opponents_resources() {
    // Boon Reflection only doubles its controller's life gain.
    let mut e = engine(123_030_500, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 1, "boon_reflection");
    let before = health(&e, 0);
    cast_named(
        &mut e,
        "healing_hands",
        gift(1, 0, 0, 0, 0, 2),
        target_player(0),
    );
    assert_eq!(
        health(&e, 0),
        before + 4,
        "the opponent's Boon Reflection does not double this player's life gain"
    );

    // Mr. Spock only doubles its controller's draws.
    let mut e = engine(123_030_501, &[], &[]);
    inject_permanent_on_battlefield(&mut e, 1, "mr._spock,_science_officer");
    let library_before = e.state.players[0].library.len();
    cast_named(&mut e, "divination", gift(0, 1, 0, 0, 0, 2), Vec::new());
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 2,
        "the opponent's Mr. Spock does not double this player's draws"
    );
}
