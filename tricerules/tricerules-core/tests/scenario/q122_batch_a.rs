//! Actual-card scenarios for the queue-v122 three-family batch.
//!
//! * `q122-01-additional-cost-sacrifice`: Infernal Plunge, Demon of Catastrophes, Kuldotha Rebirth,
//!   Incendiary Sabotage, Final Flare;
//! * `q122-02-self-cost-reduction`: Bone Picker, Cryptic Serpent, Wizard's Retort, Fantastic Bounce;
//! * `q122-03-combat-self-pump`: Sustainer of the Realm, Pygmy Troll, Fortress Cyclops.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a value
//! read back from the definition under test.
//!
//! CR 106.1a/106.4 (ritual mana), 118.8 and 601.2f-h (additional sacrifice costs), 120.3e (damage
//! marked on creatures), 121.1 (draw), 400.3 (owner's zone), 500.5 (unused mana empties),
//! 508.3a/508.1m (attack triggers), 509.3a-b and 509.3d (block and becomes-blocked triggers),
//! 601.2c/601.2f (target announcement and total-cost lock), 602.1a/602.2 (activation),
//! 611.2a/613.4c/514.2 (until-end-of-turn pump), 701.6 (counter), 701.19 (regeneration), 702.9
//! (flying) and 704.5g (lethal damage).
use super::helpers::first_player_mana;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_proto::ruled::v1::{BlockPair, TargetRef};

struct SacrificeCase {
    id: &'static str,
    mana: ManaGift,
}

fn sacrifice_cases() -> [SacrificeCase; 5] {
    [
        SacrificeCase {
            id: "infernal_plunge",
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
        },
        SacrificeCase {
            id: "demon_of_catastrophes",
            mana: ManaGift {
                b: 2,
                c: 2,
                ..Default::default()
            },
        },
        SacrificeCase {
            id: "kuldotha_rebirth",
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
        },
        SacrificeCase {
            id: "incendiary_sabotage",
            mana: ManaGift {
                r: 2,
                c: 2,
                ..Default::default()
            },
        },
        SacrificeCase {
            id: "final_flare",
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
        },
    ]
}

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", own), deck_with("forest", opposing)]),
    )
}

fn sacrifice(permanent: u32) -> Vec<tricerules_proto::ruled::v1::CostSelection> {
    vec![permanent_cost_selection(0, permanent)]
}

fn cast_with_fodder(
    e: &mut GameEngine,
    case: &SacrificeCase,
    fodder: u32,
    targets: Vec<TargetRef>,
) -> Result<(), tricerules_core::EngineError> {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let hand = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell_with_costs(hand, targets, sacrifice(fodder)))
        .map(|_| ())
}

// ============================================================================
// Family 01: additional-cost sacrifice
// ============================================================================

#[test]
fn q122_sac_cost_canary_simplest_infernal_plunge_adds_three_red() {
    let case = &sacrifice_cases()[0];
    let mut e = engine(122_010_001, &[], &[]);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "empty pool before the cast"
    );
    cast_with_fodder(&mut e, case, fodder, Vec::new()).expect("cast Infernal Plunge");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the creature is sacrificed as a cast cost (CR 601.2f-h)"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "the cost is paid before the sorcery resolves"
    );
    pass_both_players(&mut e);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 3, 0, 0),
        "the printed three red mana is added on resolution (CR 106.1a)"
    );
    assert_eq!(
        e.state.stack.len(),
        0,
        "the sorcery has resolved after both players pass"
    );
}

#[test]
fn q122_sac_cost_hardest_demon_of_catastrophes_requires_a_creature_and_lands_six_six() {
    let case = &sacrifice_cases()[1];
    let mut e = engine(122_010_002, &[], &[]);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_with_fodder(&mut e, case, fodder, Vec::new()).expect("cast Demon of Catastrophes");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the creature is sacrificed before the creature spell resolves"
    );
    pass_both_players(&mut e);
    let demon = battlefield_object_for_card(&e, 0, "demon_of_catastrophes");
    assert_eq!(
        (e.effective_power(demon), e.effective_toughness(demon)),
        (Some(6), Some(6)),
        "printed 6/6 body"
    );
    assert!(
        e.effective_has_keyword(demon, Keyword::Flying),
        "printed flying"
    );
    assert!(
        e.effective_has_keyword(demon, Keyword::Trample),
        "printed trample"
    );

    let mut no_fodder = engine(122_010_003, &[], &[]);
    inject_card_into_hand(&mut no_fodder, 0, case.id);
    give_mana(&mut no_fodder, 0, case.mana);
    let hand = hand_index_for_card(&no_fodder, 0, case.id);
    assert!(
        no_fodder
            .apply_scenario_command(0, &cast_spell(hand, Vec::new()))
            .is_err(),
        "the spell cannot be cast without sacrificing exactly one creature"
    );
}

#[test]
fn q122_sac_cost_each_member_applies_its_printed_payload() {
    // Kuldotha Rebirth: the artifact is gone and exactly three 1/1 red Goblin tokens enter.
    let mut e = engine(122_010_100, &["bone_saw"], &[]);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    let case = &sacrifice_cases()[2];
    cast_with_fodder(&mut e, case, artifact, Vec::new()).expect("cast Kuldotha Rebirth");
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&artifact),
        "the artifact is sacrificed as a cost"
    );
    let tokens = battlefield_token_oids(&e, 0, "goblin_r_1_1");
    assert_eq!(tokens.len(), 3, "the printed three Goblin tokens enter");
    for token in tokens {
        assert_eq!(e.effective_power(token), Some(1), "printed 1/1");
        assert_eq!(e.effective_toughness(token), Some(1), "printed 1/1");
        assert_eq!(e.state.objects[&token].controller, 0, "the caster owns it");
    }
    assert!(
        battlefield_token_oids(&e, 1, "goblin_r_1_1").is_empty(),
        "no token enters under the opponent"
    );

    // Incendiary Sabotage: three damage to each surviving creature on both sides.
    let mut e = engine(122_010_101, &["bone_saw"], &["grizzly_bears"]);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    let ours = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_fodder(&mut e, &sacrifice_cases()[3], artifact, Vec::new())
        .expect("cast Incendiary Sabotage");
    assert!(
        e.state.players[0].graveyard.contains(&artifact),
        "the artifact is sacrificed before the sweep resolves"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&ours].damage, 3,
        "the sweep includes friendly creatures"
    );
    assert_eq!(
        e.state.objects[&theirs].damage, 3,
        "the sweep includes opposing creatures"
    );
    assert!(
        e.state.players[0].battlefield.contains(&ours),
        "a 5/5 survives three damage"
    );

    // Final Flare: the creature branch sacrifices a creature and deals five.
    let mut e = engine(122_010_102, &[], &["grizzly_bears"]);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_fodder(&mut e, &sacrifice_cases()[4], fodder, target_object(victim))
        .expect("cast Final Flare with the creature branch");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the creature is sacrificed as a cost"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&victim].damage, 5,
        "the printed five damage is marked on the target"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim),
        "a 6/6 survives the printed five"
    );
}

#[test]
fn q122_sac_cost_enchantment_creature_branch_deals_exactly_five_and_survives_five() {
    // The printed ruling: sacrificing an enchantment creature has no extra effect. A 6/6 target
    // survives the printed five, so the exact amount is observable and the branch has no bonus.
    let mut e = engine(122_010_110, &[], &["grizzly_bears"]);
    let enchantment = inject_permanent_on_battlefield(&mut e, 0, "clammy_prowler");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_fodder(
        &mut e,
        &sacrifice_cases()[4],
        enchantment,
        target_object(victim),
    )
    .expect("cast Final Flare sacrificing an enchantment creature");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&victim].damage, 5,
        "the printed five is dealt exactly once"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim),
        "a 6/6 survives five damage"
    );
}

#[test]
fn q122_sac_cost_final_flare_accepts_a_noncreature_enchantment() {
    // The printed filter is "a creature or enchantment"; a noncreature enchantment is the
    // disjunction's second branch and must be accepted on its own.
    let mut e = engine(122_010_111, &[], &["grizzly_bears"]);
    let enchantment = inject_permanent_on_battlefield(&mut e, 0, "abundance");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_fodder(
        &mut e,
        &sacrifice_cases()[4],
        enchantment,
        target_object(victim),
    )
    .expect("cast Final Flare sacrificing a noncreature enchantment");
    assert!(
        e.state.players[0].graveyard.contains(&enchantment),
        "the noncreature enchantment is sacrificed as a cost"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&victim].damage, 5,
        "the printed five damage is marked on the target"
    );
}

#[test]
fn q122_sac_cost_final_flare_rejects_no_sacrifice_and_an_artifact() {
    let case = &sacrifice_cases()[4];
    assert!(
        tricerules_cards::registry::global().get(case.id).is_some(),
        "the card under test must be registered"
    );
    let mut e = engine(122_010_112, &["bone_saw"], &["grizzly_bears"]);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, target_object(victim)))
            .is_err(),
        "Final Flare cannot be cast without sacrificing a permanent"
    );

    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell_with_costs(hand, target_object(victim), sacrifice(artifact)),
        )
        .is_err(),
        "Final Flare cannot sacrifice an artifact"
    );
    assert!(
        e.state.players[0].battlefield.contains(&artifact),
        "the rejected artifact stays on the battlefield"
    );
    assert_eq!(
        e.state.objects[&victim].damage, 0,
        "no rejected cast dealt damage"
    );
}

#[test]
fn q122_sac_cost_exactly_one_selection_rejects_a_second_fodder() {
    for (index, case) in [
        &sacrifice_cases()[0],
        &sacrifice_cases()[1],
        &sacrifice_cases()[4],
    ]
    .into_iter()
    .enumerate()
    {
        assert!(
            tricerules_cards::registry::global().get(case.id).is_some(),
            "the card under test must be registered"
        );
        let mut e = engine(122_010_140 + index as u64, &[], &["grizzly_bears"]);
        let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.mana);
        let hand = hand_index_for_card(&e, 0, case.id);
        let targets = match case.id {
            "infernal_plunge" | "demon_of_catastrophes" => Vec::new(),
            _ => target_object(victim),
        };
        let two = cast_spell_with_costs(
            hand,
            targets,
            vec![
                permanent_cost_selection(0, first),
                permanent_cost_selection(1, second),
            ],
        );
        assert!(
            e.apply_scenario_command(0, &two).is_err(),
            "{}: there is exactly one additional cost, so a second selection is rejected",
            case.id
        );
        assert!(
            e.state.players[0].battlefield.contains(&first)
                && e.state.players[0].battlefield.contains(&second),
            "{}: the rejected cast sacrificed nothing",
            case.id
        );
    }
}

#[test]
fn q122_sac_cost_infernal_plunge_mana_empties_when_the_step_ends() {
    let case = &sacrifice_cases()[0];
    let mut e = engine(122_010_150, &[], &[]);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_with_fodder(&mut e, case, fodder, Vec::new()).expect("cast Infernal Plunge");
    pass_both_players(&mut e);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 3, 0, 0),
        "the three red mana is retained during the current step"
    );
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "unused mana empties when the step ends (CR 500.5)"
    );
}

#[test]
fn q122_sac_cost_members_reject_the_wrong_permanent_kind() {
    // Kuldotha Rebirth prints "sacrifice an artifact"; a creature is not an artifact.
    let case = &sacrifice_cases()[2];
    let mut e = engine(122_010_120, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        cast_with_fodder(&mut e, case, creature, Vec::new()).is_err(),
        "Kuldotha Rebirth cannot sacrifice a creature"
    );
    assert!(
        e.state.players[0].battlefield.contains(&creature),
        "the rejected cast left the creature on the battlefield"
    );
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, Vec::new(), sacrifice(artifact)),
    )
    .expect("the artifact branch pays the printed cost");
    assert!(
        !e.state.stack.is_empty(),
        "the accepted cast reached the stack"
    );

    // Incendiary Sabotage prints "sacrifice an artifact"; a creature is not an artifact.
    let case = &sacrifice_cases()[3];
    let mut e = engine(122_010_121, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        cast_with_fodder(&mut e, case, creature, Vec::new()).is_err(),
        "Incendiary Sabotage cannot sacrifice a creature"
    );
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, Vec::new(), sacrifice(artifact)),
    )
    .expect("the artifact branch pays the printed cost");
    assert!(
        !e.state.stack.is_empty(),
        "the accepted cast reached the stack"
    );

    // Infernal Plunge prints "sacrifice a creature"; an artifact is not a creature.
    let case = &sacrifice_cases()[0];
    let mut e = engine(122_010_122, &["bone_saw"], &[]);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    assert!(
        cast_with_fodder(&mut e, case, artifact, Vec::new()).is_err(),
        "Infernal Plunge cannot sacrifice an artifact"
    );
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, Vec::new(), sacrifice(creature)),
    )
    .expect("the creature branch pays the printed cost");
    assert!(
        !e.state.stack.is_empty(),
        "the accepted cast reached the stack"
    );
}

#[test]
fn q122_sac_cost_final_flare_stale_target_keeps_the_cost_paid_and_deals_nothing() {
    // CR 608.2b: the only target is gone, so the spell does not resolve; the additional cost is
    // not refunded.
    let case = &sacrifice_cases()[4];
    let mut e = engine(122_010_130, &[], &["grizzly_bears"]);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_fodder(&mut e, case, fodder, target_object(victim))
        .expect("cast Final Flare at the victim");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice is already paid"
    );
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    move_permanent_to_graveyard(&mut e, 1, victim);
    pass_both_players(&mut e);
    assert!(
        !e.state.players[1].battlefield.contains(&victim),
        "the target left the battlefield before resolution"
    );
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the paid sacrifice stays paid when the spell fizzles"
    );
    assert!(e.state.stack.is_empty(), "the spell left the stack");
    assert_eq!(
        e.state.objects[&bystander].damage, 0,
        "the fizzled spell dealt no damage to any creature"
    );
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "final_flare"),
        1,
        "the fizzled spell is in its owner's graveyard"
    );
}

// ============================================================================
// Family 02: self cost reduction
// ============================================================================

#[test]
fn q122_cost_reduction_canary_simplest_bone_picker_needs_a_death_this_turn() {
    let mut e = engine(
        122_020_001,
        &["bone_picker", "flame_slash"],
        &["grizzly_bears"],
    );
    // No death yet: the printed {3}{B} is not reduced, so one black mana is not enough.
    inject_card_into_hand(&mut e, 0, "bone_picker");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, "bone_picker");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, Vec::new()))
            .is_err(),
        "one black mana cannot pay the unreduced {{3}}{{B}}"
    );

    // Cause a creature death this turn through a real removal spell.
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "flame_slash");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let removal = hand_index_for_card(&e, 0, "flame_slash");
    e.apply_scenario_command(0, &cast_spell(removal, target_object(victim)))
        .expect("cast Flame Slash");
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&victim),
        "the removal spell really killed a creature this turn"
    );

    // The death is in this turn's history, so the printed reduction now applies.
    inject_card_into_hand(&mut e, 0, "bone_picker");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, "bone_picker");
    e.apply_scenario_command(0, &cast_spell(hand, Vec::new()))
        .expect("the reduced {B} is enough after the death");
    pass_both_players(&mut e);
    let picker = battlefield_object_for_card(&e, 0, "bone_picker");
    assert_eq!(
        (e.effective_power(picker), e.effective_toughness(picker)),
        (Some(3), Some(2)),
        "printed 3/2 body"
    );
    assert!(
        e.effective_has_keyword(picker, Keyword::Flying),
        "printed flying"
    );
    assert!(
        e.effective_has_keyword(picker, Keyword::Deathtouch),
        "printed deathtouch"
    );
    assert_eq!(
        e.state.priority_player_id(),
        e.state.active_player_id(),
        "both spells resolved"
    );
}

#[test]
fn q122_cost_reduction_hardest_cryptic_serpent_counts_instant_and_sorcery_cards() {
    let case = "cryptic_serpent";
    // Four instant/sorcery cards reduce the generic five by four, leaving {1}{U}{U}.
    let mut e = engine(122_020_101, &[case, "flame_slash"], &[]);
    for _ in 0..4 {
        inject_graveyard_card(&mut e, 0, "flame_slash");
    }
    inject_card_into_hand(&mut e, 0, case);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            c: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case);
    e.apply_scenario_command(0, &cast_spell(hand, Vec::new()))
        .expect("four graveyard instants pay {1}{U}{U}");
    pass_both_players(&mut e);
    let serpent = battlefield_object_for_card(&e, 0, case);
    assert_eq!(
        (e.effective_power(serpent), e.effective_toughness(serpent)),
        (Some(6), Some(5)),
        "printed 6/5 body"
    );
    assert_eq!(
        tricerules_cards::registry::global()
            .get(case)
            .expect("definition")
            .primary_face()
            .mana_cost
            .mana_value(),
        7,
        "the reduction does not change the printed mana value"
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "the reduced {{1}}{{U}}{{U}} was paid exactly"
    );

    // With no graveyard cards, the full {5}{U}{U} is still required.
    let mut e = engine(122_020_102, &[case], &[]);
    inject_card_into_hand(&mut e, 0, case);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case);
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, Vec::new()))
            .is_err(),
        "an empty graveyard leaves the full {{5}}{{U}}{{U}}"
    );

    // Six cards remove no colored symbol: {U}{U} pays and the cost is not reduced below it.
    let mut e = engine(122_020_103, &[case], &[]);
    for _ in 0..6 {
        inject_graveyard_card(&mut e, 0, "flame_slash");
    }
    inject_card_into_hand(&mut e, 0, case);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case);
    e.apply_scenario_command(0, &cast_spell(hand, Vec::new()))
        .expect("{U}{U} is the floor with six qualifying cards");
    pass_both_players(&mut e);
    assert!(
        e.state.players.iter().any(|p| p
            .battlefield
            .iter()
            .any(|oid| { e.state.objects[oid].card_id == case })),
        "the serpent resolved"
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "only the colored {{U}}{{U}} was paid at the floor"
    );

    // Opponents' graveyards do not reduce this spell.
    let mut e = engine(122_020_104, &[case], &["flame_slash"]);
    for _ in 0..5 {
        inject_graveyard_card(&mut e, 1, "flame_slash");
    }
    inject_card_into_hand(&mut e, 0, case);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case);
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, Vec::new()))
            .is_err(),
        "five cards in an opponent's graveyard leave the full {{5}}{{U}}{{U}}"
    );
}

#[test]
fn q122_cost_reduction_wizards_retort_needs_a_live_wizard() {
    // Catalogue a real Wizard on the battlefield for the reduced branch.
    let mut e = engine(122_020_201, &["academy_journeymage", "grizzly_bears"], &[]);
    inject_creature_on_battlefield(&mut e, 0, "academy_journeymage");
    // Cast a spell of our own, then counter it with the reduced Retort.
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bear_hand = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bear_hand, Vec::new()))
        .expect("cast the bear");
    let bear_spell = e.state.stack.last().expect("bear on stack").id;
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "wizards_retort");
    let retort_hand = hand_index_for_card(&e, 0, "wizards_retort");
    e.apply_scenario_command(
        0,
        &cast_spell(
            retort_hand,
            vec![TargetRef {
                object_id: bear_spell,
                ..Default::default()
            }],
        ),
    )
    .expect("the Wizard's presence reduces {1}{U}{U} to {U}{U}");
    pass_both_players(&mut e);
    assert!(
        e.state.stack.is_empty(),
        "the Retort resolved and left no stack objects"
    );
    assert!(
        !e.state.players.iter().any(|p| p
            .battlefield
            .iter()
            .any(|oid| { e.state.objects[oid].card_id == "grizzly_bears" })),
        "the countered creature spell never entered the battlefield"
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "the reduced {{U}}{{U}} was paid exactly"
    );

    // Without a Wizard the printed {1}{U}{U} is not reduced and two blue mana is insufficient.
    let mut e = engine(122_020_202, &["grizzly_bears"], &[]);
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bear_hand = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bear_hand, Vec::new()))
        .expect("cast the bear");
    let bear_spell = e.state.stack.last().expect("bear on stack").id;
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "wizards_retort");
    let retort_hand = hand_index_for_card(&e, 0, "wizards_retort");
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(
                retort_hand,
                vec![TargetRef {
                    object_id: bear_spell,
                    ..Default::default()
                }],
            ),
        )
        .is_err(),
        "two blue mana cannot pay the unreduced {{1}}{{U}}{{U}}"
    );

    // An opponent's Wizard does not reduce this player's spell.
    let mut e = engine(122_020_203, &["grizzly_bears"], &["academy_journeymage"]);
    inject_creature_on_battlefield(&mut e, 1, "academy_journeymage");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let bear_hand = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bear_hand, Vec::new()))
        .expect("cast the bear");
    let bear_spell = e.state.stack.last().expect("bear on stack").id;
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "wizards_retort");
    let retort_hand = hand_index_for_card(&e, 0, "wizards_retort");
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(
                retort_hand,
                vec![TargetRef {
                    object_id: bear_spell,
                    ..Default::default()
                }],
            ),
        )
        .is_err(),
        "an opponent's Wizard does not satisfy the controller condition"
    );
}

#[test]
fn q122_cost_reduction_fantastic_bounce_checks_the_announced_target() {
    // A tapped creature target reduces {3}{U} to {1}{U}.
    let mut e = engine(122_020_301, &["fantastic_bounce"], &["grizzly_bears"]);
    let tapped = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state
        .objects
        .get_mut(&tapped)
        .expect("tapped target")
        .tapped = true;
    e.initial_response_batch();
    inject_card_into_hand(&mut e, 0, "fantastic_bounce");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, "fantastic_bounce");
    let library_before = e.state.players[0].library.len();
    e.apply_scenario_command(0, &cast_spell(hand, target_object(tapped)))
        .expect("the tapped target reduces the cost to {1}{U}");
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].hand.contains(&tapped),
        "the target is returned to its owner's hand"
    );
    assert_eq!(
        e.state.players[0].library.len() + 1,
        library_before,
        "the spell's controller draws exactly one card"
    );

    // The same mana is insufficient for an untapped creature target.
    let mut e = engine(122_020_302, &["fantastic_bounce"], &["grizzly_bears"]);
    let untapped = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "fantastic_bounce");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, "fantastic_bounce");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, target_object(untapped)))
            .is_err(),
        "an untapped target does not reduce the printed {{3}}{{U}}"
    );
}

#[test]
fn q122_cost_reduction_fantastic_bounce_stale_target_fizzles_without_bounce_or_draw() {
    // CR 608.2b: the only target is gone, so the spell does not resolve. The reduced cost is
    // still paid; the creature is not returned and no card is drawn.
    let mut e = engine(122_020_303, &["fantastic_bounce"], &["grizzly_bears"]);
    let tapped = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state
        .objects
        .get_mut(&tapped)
        .expect("tapped target")
        .tapped = true;
    e.initial_response_batch();
    inject_card_into_hand(&mut e, 0, "fantastic_bounce");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, "fantastic_bounce");
    let library_before = e.state.players[0].library.len();
    e.apply_scenario_command(0, &cast_spell(hand, target_object(tapped)))
        .expect("cast at the tapped target");
    move_permanent_to_graveyard(&mut e, 1, tapped);
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&tapped),
        "the stale target stays in the graveyard"
    );
    assert!(
        !e.state.players[1].hand.contains(&tapped),
        "the fizzled spell did not return the target to hand"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "the fizzled spell did not draw a card"
    );
    assert!(e.state.stack.is_empty(), "the spell left the stack");
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "the reduced {{1}}{{U}} stayed paid when the spell fizzled"
    );
}

// ============================================================================
// Family 03: combat-role self pump
// ============================================================================

fn setup_block(card: &str, seed: u64, blockers: usize) -> (GameEngine, u32, u32) {
    let mut e = engine_at_attack(
        seed,
        Some([
            deck_with("forest", &["grizzly_bears", "grizzly_bears"]),
            deck_with("forest", &[card, "grizzly_bears", "grizzly_bears"]),
        ]),
    );
    let attacking_bear = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = move_ready_to_battlefield(&mut e, 1, card);
    let mut block_ids: Vec<u32> = if blockers == 0 {
        Vec::new()
    } else {
        vec![blocker]
    };
    for _ in 1..blockers {
        block_ids.push(move_ready_to_battlefield(&mut e, 1, "grizzly_bears"));
    }
    e.apply_scenario_command(0, &declare_attackers(vec![attacking_bear]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    if !block_ids.is_empty() {
        e.apply_scenario_command(
            1,
            &declare_blockers(
                block_ids
                    .iter()
                    .map(|block| BlockPair {
                        attacker_id: attacking_bear,
                        blocker_id: *block,
                    })
                    .collect(),
            ),
        )
        .expect("declare the blockers");
    }
    (e, blocker, attacking_bear)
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

fn setup_attack_blocked(card: &str, seed: u64, blockers: usize) -> (GameEngine, u32, Vec<u32>) {
    let mut e = engine_at_attack(
        seed,
        Some([
            deck_with("forest", &[card]),
            deck_with("forest", &["grizzly_bears", "grizzly_bears"]),
        ]),
    );
    let attacker = move_ready_to_battlefield(&mut e, 0, card);
    let block_ids: Vec<u32> = (0..blockers)
        .map(|_| move_ready_to_battlefield(&mut e, 1, "grizzly_bears"))
        .collect();
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(
            block_ids
                .iter()
                .map(|block| BlockPair {
                    attacker_id: attacker,
                    blocker_id: *block,
                })
                .collect(),
        ),
    )
    .expect("declare the blockers");
    (e, attacker, block_ids)
}

fn setup_attack(card: &str, seed: u64) -> (GameEngine, u32) {
    let mut e = engine_at_attack(
        seed,
        Some([
            deck_with("mountain", &[card]),
            deck_with("forest", &["grizzly_bears"]),
        ]),
    );
    let attacker = move_ready_to_battlefield(&mut e, 0, card);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    (e, attacker)
}

#[test]
fn q122_combat_pump_canary_simplest_sustainer_of_the_realm() {
    let (mut e, blocker, _) = setup_block("sustainer_of_the_realm", 122_030_001, 1);
    assert_eq!(e.state.stack.len(), 1, "one block trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(blocker), e.effective_toughness(blocker)),
        (Some(2), Some(5)),
        "the printed +0/+2 applies once"
    );
    assert!(
        e.effective_has_keyword(blocker, Keyword::Flying),
        "printed flying"
    );
    // The pump expires at end of turn.
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(blocker), e.effective_toughness(blocker)),
        (Some(2), Some(3)),
        "the pump expires during cleanup"
    );
}

#[test]
fn q122_combat_pump_canary_hardest_fortress_cyclops() {
    let (mut e, attacker) = setup_attack("fortress_cyclops", 122_030_101);
    assert_eq!(e.state.stack.len(), 1, "one attack trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(attacker), e.effective_toughness(attacker)),
        (Some(6), Some(3)),
        "the printed +3/+0 attack pump"
    );

    let (mut e, blocker, _) = setup_block("fortress_cyclops", 122_030_102, 1);
    assert_eq!(e.state.stack.len(), 1, "one block trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(blocker), e.effective_toughness(blocker)),
        (Some(3), Some(6)),
        "the printed +0/+3 block pump"
    );
}

#[test]
fn q122_combat_pump_pygmy_troll_pumps_per_blocker_and_regenerates() {
    let (mut e, attacker, _) = setup_attack_blocked("pygmy_troll", 122_030_201, 2);
    answer_trigger_order_in_engine_order(&mut e);
    assert_eq!(e.state.stack.len(), 2, "one trigger per blocking creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(attacker), e.effective_toughness(attacker)),
        (Some(3), Some(3)),
        "two blockers make two +1/+1 occurrences"
    );

    // The printed {G} regenerate shields the same creature from lethal damage.
    let troll = inject_creature_on_battlefield(&mut e, 0, "pygmy_troll");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, troll, 0, Vec::new()))
        .expect("activate the printed {G} regenerate");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&troll].regeneration_shields, 1,
        "one regeneration shield"
    );
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(hand, target_object(troll)))
        .expect("cast lethal instant damage at the shielded Troll");
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].battlefield.contains(&troll),
        "the shield replaces lethal destruction"
    );
    assert_eq!(
        e.state.objects[&troll].damage, 0,
        "regeneration removes the marked damage"
    );
    assert_eq!(
        e.state.objects[&troll].regeneration_shields, 0,
        "the shield is consumed"
    );
}

#[test]
fn q122_combat_pump_cards_do_not_pump_off_combat() {
    let (e, blocker, _) = setup_block("sustainer_of_the_realm", 122_030_301, 0);
    assert!(
        e.state.stack.is_empty(),
        "no block trigger without a declared blocker"
    );
    assert_eq!(
        (e.effective_power(blocker), e.effective_toughness(blocker)),
        (Some(2), Some(3)),
        "the body is unchanged out of combat"
    );

    let mut e = engine(122_030_302, &["fortress_cyclops"], &[]);
    let cyclops = inject_creature_with_stats(&mut e, 0, "fortress_cyclops", 3, 3);
    assert!(
        e.state.stack.is_empty(),
        "the attack trigger does not fire without an attack declaration"
    );
    assert_eq!(
        (e.effective_power(cyclops), e.effective_toughness(cyclops)),
        (Some(3), Some(3)),
        "the printed 3/3 body"
    );
}

#[test]
fn culling_the_weak_sacrifices_a_creature_as_a_cost_and_adds_four_black() {
    let mut e = engine(122_010_160, &[], &["grizzly_bears"]);
    inject_card_into_hand(&mut e, 0, "culling_the_weak");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let theirs = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand = hand_index_for_card(&e, 0, "culling_the_weak");
    for wrong in [theirs, artifact] {
        assert!(e
            .apply_scenario_command(
                0,
                &cast_spell_with_costs(hand, Vec::new(), sacrifice(wrong))
            )
            .is_err());
    }
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, Vec::new(), sacrifice(fodder)),
    )
    .expect("sacrificing your own creature pays the cost");
    assert!(e.state.players[0].graveyard.contains(&fodder));
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
    pass_both_players(&mut e);
    assert_eq!(first_player_mana(&e), (0, 0, 4, 0, 0, 0));
}
