//! Actual-card scenarios for the queue-v99 two-mode modal cohort: Molten Blast, Fiery Intervention,
//! Ready to Rumble and Tangletrap.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 700.2: a modal spell's controller chooses its modes as part of casting, and the choice is
//! recorded on the spell. CR 601.2b/601.2c: modes are announced before targets, and each mode has
//! its own target group. CR 115.4: "target creature or planeswalker" is one union target. CR 120.1:
//! damage is dealt, not life loss. CR 701.8: destroy moves the permanent to its owner's graveyard and
//! is replaced by indestructible. CR 115.1a/601.2c and 608.2b: a "with flying" target filter is
//! checked when targets are chosen and rechecked as the spell resolves.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, RuledCommand, SelectedSpellMode};

/// One cohort member: printed id, printed mana value, and the mode-1 shape.
struct Case {
    id: &'static str,
    /// Printed mode-1 damage. `None` means mode 1 destroys instead (not in this family).
    amount: Option<u32>,
    /// Printed mana value, which the mode choice never changes.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
    /// True when mode 1's target filter admits a planeswalker.
    mode_one_admits_planeswalker: bool,
    /// True when mode 1's target filter requires flying.
    mode_one_requires_flying: bool,
}

fn cases() -> [Case; 4] {
    [
        Case {
            id: "molten_blast",
            // {2}{R}; mode 1 = 2 damage to creature or planeswalker; mode 2 = destroy artifact.
            amount: Some(2),
            mana_value: 3,
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            mode_one_admits_planeswalker: true,
            mode_one_requires_flying: false,
        },
        Case {
            id: "fiery_intervention",
            // {4}{R}; mode 1 = 5 damage to creature; mode 2 = destroy artifact.
            amount: Some(5),
            mana_value: 5,
            mana: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
            mode_one_admits_planeswalker: false,
            mode_one_requires_flying: false,
        },
        Case {
            id: "ready_to_rumble",
            // {4}{R}; mode 1 = 5 damage to creature or planeswalker; mode 2 = destroy artifact.
            amount: Some(5),
            mana_value: 5,
            mana: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
            mode_one_admits_planeswalker: true,
            mode_one_requires_flying: false,
        },
        Case {
            id: "tangletrap",
            // {1}{G}; mode 1 = 5 damage to creature with flying; mode 2 = destroy artifact.
            amount: Some(5),
            mana_value: 2,
            mana: ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            mode_one_admits_planeswalker: false,
            mode_one_requires_flying: true,
        },
    ]
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[deck_card]),
        deck_with("forest", &["grizzly_bears"]),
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

/// Cast `case` in mode `mode_index` at `target`.
fn cast_mode(
    e: &mut GameEngine,
    case: &Case,
    mode_index: u32,
    target: u32,
) -> Result<(), tricerules_core::EngineError> {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let hand = hand_index_for_card(e, 0, case.id);
    let command = RuledCommand {
        cmd: Some(Cmd::CastSpell(tricerules_proto::ruled::v1::CastSpell {
            cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand)),
            selected_modes: vec![SelectedSpellMode {
                mode_index,
                targets: target_object(target),
            }],
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command).map(|_| ())
}

#[test]
fn q99_modal_damage_canary_molten_blast_mode_one_deals_its_printed_two() {
    let case = &cases()[0];
    let mut e = engine(99_030_001, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_mode(&mut e, case, 0, victim).expect("cast mode 1");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects.get(&victim).expect("victim").damage,
        case.amount.expect("mode 1 deals damage"),
        "mode 1 deals the printed 2 damage"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim),
        "2 damage does not destroy a 6/6"
    );
}

#[test]
fn q99_modal_damage_canary_molten_blast_mode_two_destroys_an_artifact() {
    let case = &cases()[0];
    let mut e = engine(99_030_002, case.id);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    cast_mode(&mut e, case, 1, artifact).expect("cast mode 2");
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&artifact),
        "mode 2 destroys the target artifact (CR 701.8)"
    );
}

#[test]
fn q99_modal_damage_each_member_mode_two_destroys_an_artifact() {
    // Mode 2 is the family's stable shape: every member prints the same artifact-destruction mode.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(99_030_100 + index as u64, case.id);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
        cast_mode(&mut e, case, 1, artifact)
            .unwrap_or_else(|error| panic!("{}: mode 2: {error}", case.id));
        pass_both_players(&mut e);
        assert!(
            e.state.players[1].graveyard.contains(&artifact),
            "{}: mode 2 destroys the target artifact",
            case.id
        );
    }
}

#[test]
fn q99_modal_damage_each_member_mode_one_deals_its_printed_amount() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(99_030_200 + index as u64, case.id);
        let victim = if case.mode_one_requires_flying {
            inject_creature_with_stats(&mut e, 1, "academy_drake", 6, 6)
        } else {
            inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6)
        };
        cast_mode(&mut e, case, 0, victim)
            .unwrap_or_else(|error| panic!("{}: mode 1: {error}", case.id));
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects.get(&victim).expect("victim").damage,
            case.amount.expect("mode 1 deals damage"),
            "{}: printed mode-1 damage",
            case.id
        );
    }
}

#[test]
fn q99_modal_damage_fiery_intervention_mode_one_rejects_a_planeswalker() {
    let case = &cases()[1];
    let mut e = engine(99_030_003, case.id);
    // Fiery Intervention's mode 1 says "target creature", so a planeswalker is illegal there but
    // legal for Ready to Rumble and Molten Blast, which say "creature or planeswalker".
    let walker = inject_permanent_on_battlefield(&mut e, 1, "chandra,_novice_pyromancer");
    assert!(
        !case.mode_one_admits_planeswalker,
        "the fixture expects a creature-only mode 1"
    );
    assert!(
        cast_mode(&mut e, case, 0, walker).is_err(),
        "mode 1 is creature-only and rejects a planeswalker"
    );
    assert!(
        e.state.players[1].battlefield.contains(&walker),
        "the rejected cast left the planeswalker alone"
    );
}

#[test]
fn q99_modal_damage_ready_to_rumble_mode_one_admits_a_planeswalker() {
    let case = &cases()[2];
    let mut e = engine(99_030_004, case.id);
    let walker = inject_permanent_on_battlefield(&mut e, 1, "chandra,_novice_pyromancer");
    // Give the walker enough loyalty to survive the printed 5, so the assertion reads a counter
    // difference rather than a dead planeswalker (the shipped damage_any_target fixture does the same).
    e.state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(tricerules_cards::CounterKind::Loyalty, 20);
    let starting_loyalty =
        e.state.objects[&walker].counter_count(tricerules_cards::CounterKind::Loyalty);
    assert!(
        case.mode_one_admits_planeswalker,
        "the fixture expects a union mode 1"
    );
    cast_mode(&mut e, case, 0, walker).expect("mode 1 admits a planeswalker");
    pass_both_players(&mut e);
    // CR 120.3c: damage to a planeswalker removes that many loyalty counters, it is not marked
    // damage. The printed 5 must come off the counter total.
    assert_eq!(
        e.state.objects[&walker].counter_count(tricerules_cards::CounterKind::Loyalty),
        starting_loyalty - case.amount.expect("mode 1 deals damage"),
        "the printed 5 damage removes five loyalty counters"
    );
    assert_eq!(
        e.state.objects.get(&walker).expect("walker").damage,
        0,
        "planeswalker damage is not marked damage"
    );
}

#[test]
fn q99_modal_damage_tangletrap_mode_one_rejects_a_nonflyer() {
    let case = &cases()[3];
    let mut e = engine(99_030_005, case.id);
    let ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    assert!(
        case.mode_one_requires_flying,
        "the fixture expects a flying-restricted mode 1"
    );
    assert!(
        cast_mode(&mut e, case, 0, ground).is_err(),
        "mode 1 requires a creature with flying"
    );
    assert_eq!(
        e.state.objects.get(&ground).expect("ground").damage,
        0,
        "the rejected cast dealt no damage"
    );
}

#[test]
fn q99_modal_damage_canary_hardest_ready_to_rumble_sorcery_speed_and_printed_five() {
    // The hardest member: sorcery timing at {4}{R} with the union mode-1 filter. Both modes are
    // exercised at the printed amount on one board so the mode choice cannot be conflated.
    let case = &cases()[2];
    let mut e = engine(99_030_006, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 7, 7);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    // Mode 1 at the printed 5.
    cast_mode(&mut e, case, 0, victim).expect("cast mode 1");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects.get(&victim).expect("victim").damage,
        5,
        "mode 1 deals the printed 5"
    );
    // Mode 2 on the same board destroys the artifact and leaves the damaged creature alone.
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    let command = RuledCommand {
        cmd: Some(Cmd::CastSpell(tricerules_proto::ruled::v1::CastSpell {
            cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand)),
            selected_modes: vec![SelectedSpellMode {
                mode_index: 1,
                targets: target_object(artifact),
            }],
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command).expect("cast mode 2");
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&artifact),
        "mode 2 destroys the artifact"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim),
        "mode 2 does not touch the creature"
    );
    // The printed mana value is 5 in both modes.
    assert_eq!(
        tricerules_cards::registry::global()
            .get(case.id)
            .expect("definition")
            .primary_face()
            .mana_cost
            .mana_value(),
        case.mana_value,
        "the mode choice never changes the mana value"
    );
}

#[test]
fn q99_modal_damage_indestructible_survives_every_members_mode_two() {
    // CR 701.8: destroy is replaced by indestructible. Every member's mode 2 is `Destroy`, so every
    // member must be checked rather than only the canary.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(99_030_700 + index as u64, case.id);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "darksteel_myr");
        cast_mode(&mut e, case, 1, artifact)
            .unwrap_or_else(|error| panic!("{}: cast mode 2: {error}", case.id));
        pass_both_players(&mut e);
        assert!(
            e.state.players[1].battlefield.contains(&artifact),
            "{}: an indestructible artifact survives destroy",
            case.id
        );
        assert_eq!(
            e.state.objects.get(&artifact).expect("object").zone,
            Zone::Battlefield,
            "{}: the indestructible artifact never left the battlefield",
            case.id
        );
    }
}

#[test]
fn q99_modal_damage_cards_fizzle_a_stale_target_without_damaging_anything_else() {
    // CR 608.2b: a modal spell whose only chosen-mode target is illegal at resolution does nothing.
    // Every member is checked, because each mode 1 has a different target filter and a fizzle that
    // fell through to a sibling effect would be card-specific.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(99_030_800 + index as u64, case.id);
        let victim = if case.mode_one_requires_flying {
            inject_creature_with_stats(&mut e, 1, "academy_drake", 7, 7)
        } else {
            inject_creature_with_stats(&mut e, 1, "grizzly_bears", 7, 7)
        };
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 7, 7);
        // A second flyer, so a "retarget to any creature with flying" mutant has a candidate to hit
        // on the Tangletrap leg.
        let flyer_bystander = inject_creature_with_stats(&mut e, 1, "academy_drake", 7, 7);
        let opponent_life = e.state.players[1].life;
        cast_mode(&mut e, case, 0, victim)
            .unwrap_or_else(|error| panic!("{}: cast mode 1: {error}", case.id));
        move_permanent_to_graveyard(&mut e, 1, victim);
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects.get(&bystander).expect("bystander").damage,
            0,
            "{}: a fizzled mode 1 damages nothing else",
            case.id
        );
        assert_eq!(
            e.state.objects.get(&flyer_bystander).expect("flyer").damage,
            0,
            "{}: a fizzled mode 1 does not retarget onto another flyer",
            case.id
        );
        assert_eq!(
            e.state.players[1].life, opponent_life,
            "{}: a fizzled creature target deals no damage to the player",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}: the stack emptied", case.id);
    }
}

#[test]
fn q99_modal_damage_mode_two_fizzles_when_the_artifact_is_gone() {
    // The other mode's stale-target path: destroy does nothing and does not spill onto another
    // artifact.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(99_030_900 + index as u64, case.id);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
        let bystander = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
        cast_mode(&mut e, case, 1, artifact)
            .unwrap_or_else(|error| panic!("{}: cast mode 2: {error}", case.id));
        move_permanent_to_graveyard(&mut e, 1, artifact);
        pass_both_players(&mut e);
        assert!(
            e.state.players[1].battlefield.contains(&bystander),
            "{}: a fizzled mode 2 does not destroy another artifact",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}: the stack emptied", case.id);
    }
}
