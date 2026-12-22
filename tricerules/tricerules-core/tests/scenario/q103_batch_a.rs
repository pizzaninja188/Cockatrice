//! Actual-card scenarios for the queue-v103 "modal one or both" cohort: Subtle Strike, Winterflame,
//! Artful Takedown and Crush Contraband.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 700.2: "Choose one or both" is a modal spell whose modes are chosen as it is cast; each chosen
//! mode resolves in printed order. CR 115.1: each mode owns its own target group, so the two modes
//! may name the same object or different ones (pinned Winterflame and Artful Takedown rulings).
//! CR 608.2b: a mode whose target is illegal at resolution does nothing while the other mode still
//! resolves (pinned Subtle Strike and Crush Contraband rulings).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::TargetRef;

struct Case {
    id: &'static str,
    /// Printed mana value.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
}

fn cases() -> [Case; 4] {
    [
        Case {
            id: "subtle_strike",
            // {1}{B}
            mana_value: 2,
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
        },
        Case {
            id: "winterflame",
            // {1}{U}{R}
            mana_value: 3,
            mana: ManaGift {
                u: 1,
                r: 1,
                c: 1,
                ..Default::default()
            },
        },
        Case {
            id: "artful_takedown",
            // {2}{U}{B}
            mana_value: 4,
            mana: ManaGift {
                u: 1,
                b: 1,
                c: 2,
                ..Default::default()
            },
        },
        Case {
            id: "crush_contraband",
            // {3}{W}
            mana_value: 4,
            mana: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
        },
    ]
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("swamp", &[deck_card]),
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

/// Cast a chosen subset of the printed modes in printed order.
fn cast_modes(e: &mut GameEngine, case: &Case, modes: Vec<(u32, Vec<TargetRef>)>) {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_modal_spell(slot, modes))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
}

#[test]
fn q103_modal_one_or_both_canary_winterflame_taps_and_damages_one_creature() {
    // The simplest member whose two modes can both name the same creature: mode 1 taps it and
    // mode 2 deals 2 damage to it. CR 700.2 resolves the chosen modes in printed order.
    let case = &cases()[1];
    let mut e = engine(103_010_001, case.id);
    // A 3/3 survives the printed 2 damage, so the exact amount is observable: a 4-damage
    // implementation would kill it, and an unmarked hit would leave damage at 0.
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    cast_modes(
        &mut e,
        case,
        vec![(0, target_object(victim)), (1, target_object(victim))],
    );
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Battlefield,
        "2 damage is not lethal to a 3/3"
    );
    assert_eq!(
        e.state.objects[&victim].damage, 2,
        "exactly the printed 2 damage is marked (CR 120.3)"
    );
    assert!(
        e.state.objects[&victim].tapped,
        "the first printed mode taps the same creature (CR 701.26)"
    );
}

#[test]
fn q103_modal_one_or_both_canary_subtle_strike_can_shrink_and_grow_the_same_creature() {
    // Both modes on one creature: -1/-1 then a +1/+1 counter. CR 613.4c applies the -1/-1 in
    // layer 7c and the counter in layer 7d, so a 2/2 ends as a 2/2 with one counter on it.
    let case = &cases()[0];
    let mut e = engine(103_010_002, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_modes(
        &mut e,
        case,
        vec![(0, target_object(target)), (1, target_object(target))],
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "the 2/2 survives -1/-1"
    );
    assert_eq!(
        e.state.objects[&target].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        1,
        "mode 2 puts one +1/+1 counter on the target (CR 122.1)"
    );
    // CR 613.4c applies the -1/-1 in layer 7c and the counter in layer 7d, so the effective body is
    // 2/2: base 2/2, minus 1/1, plus 1/1. A PumpTarget that silently did nothing would leave 3/3,
    // and a counter that never landed would leave 1/1, so both modes are observed here.
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(2), Some(2)),
        "both printed modes are visible on the effective characteristics"
    );
}

#[test]
fn q103_modal_one_or_both_each_member_offers_exactly_its_two_printed_modes() {
    // CR 700.2: the modal spell chooses one or both, never more and never none.
    let registry = tricerules_cards::registry::global();
    for case in cases() {
        let face = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id))
            .primary_face();
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        let modal = face
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{}: one printed modal ability", case.id));
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, 2),
            "{}: the printed wording is 'choose one or both'",
            case.id
        );
        assert_eq!(
            modal.modes.len(),
            2,
            "{}: exactly two printed bullet modes",
            case.id
        );
        for (index, mode) in modal.modes.iter().enumerate() {
            assert!(
                !mode.effects.is_empty() || mode.program.is_some(),
                "{}: mode {index} has a resolution body",
                case.id
            );
            let targeting = mode
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{}: mode {index} prints a target", case.id));
            assert_eq!(
                targeting.groups.len(),
                1,
                "{}: mode {index} owns exactly one target group",
                case.id
            );
            assert_eq!(
                (targeting.groups[0].min, targeting.groups[0].max),
                (1, 1),
                "{}: mode {index} takes exactly one target",
                case.id
            );
        }
        assert!(
            face.activated_abilities.is_empty(),
            "{}: an instant has no activated ability",
            case.id
        );
    }
}

#[test]
fn q103_modal_one_or_both_single_mode_is_legal_and_only_that_mode_resolves() {
    // CR 700.2: choosing one mode is always legal. Choose only the damage mode of Winterflame and
    // require the un-targeted creature to stay untapped.
    let case = &cases()[1];
    let mut e = engine(103_010_003, case.id);
    let damaged = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let untouched = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    cast_modes(&mut e, case, vec![(1, target_object(untouched))]);
    assert_eq!(
        e.state.objects[&untouched].damage, 2,
        "the chosen damage mode resolves"
    );
    // The only supplied target is `untouched`. If the engine wrongly also resolved the unchosen
    // tap mode, it would have to tap that same object; a separate bystander cannot be reached by
    // the spell at all, because its sole target group has max 1.
    assert!(
        !e.state.objects[&untouched].tapped,
        "the unchosen tap mode does not apply to the supplied target"
    );
    assert_eq!(
        e.state.objects[&damaged].damage, 0,
        "no second creature is affected"
    );
    assert!(
        !e.state.objects[&damaged].tapped,
        "no second creature is tapped"
    );
}

#[test]
fn q103_modal_one_or_both_stale_target_in_one_mode_leaves_the_other_mode_resolving() {
    // CR 608.2b plus the pinned Subtle Strike (2020-09-25) and Crush Contraband (2018-10-05)
    // rulings: an illegal target for one mode does not stop the other chosen mode.
    let case = &cases()[3];
    let mut e = engine(103_010_004, case.id);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "letter_of_acceptance");
    let doomed_enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_modal_spell(
            slot,
            vec![
                (0, target_object(artifact)),
                (1, target_object(doomed_enchantment)),
            ],
        ),
    )
    .expect("cast both modes");
    // CR 608.2b: the enchantment leaves before resolution, so only its mode is countered.
    move_permanent_to_graveyard(&mut e, 1, doomed_enchantment);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Exile,
        "the artifact mode still resolves (pinned 2018-10-05)"
    );
    assert!(
        e.state.players[1].exile.contains(&artifact),
        "the exiled artifact is in its owner's exile zone"
    );
    // The departed enchantment is not a legal target any more: its own mode does nothing, so the
    // card stays in the graveyard and never reaches exile (CR 608.2b).
    assert_eq!(
        e.state.objects[&doomed_enchantment].zone,
        Zone::Graveyard,
        "the fizzled mode does not exile the departed enchantment"
    );
    assert!(
        !e.state.players[1].exile.contains(&doomed_enchantment),
        "the departed enchantment is not in the exile zone"
    );
}

#[test]
fn q103_modal_one_or_both_hardest_crush_contraband_exiles_one_artifact_and_one_enchantment() {
    // The hardest member: two different permanent-type filters, each on its own group, resolving
    // one after the other. CR 701.13 / 406.1 move each card to its owner's exile zone.
    let case = &cases()[3];
    let mut e = engine(103_010_005, case.id);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "letter_of_acceptance");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    cast_modes(
        &mut e,
        case,
        vec![
            (0, target_object(artifact)),
            (1, target_object(enchantment)),
        ],
    );
    for (object, label) in [(artifact, "artifact"), (enchantment, "enchantment")] {
        assert_eq!(
            e.state.objects[&object].zone,
            Zone::Exile,
            "the target {label} is exiled"
        );
        assert!(
            e.state.players[1].exile.contains(&object),
            "the exiled {label} is in its owner's exile zone"
        );
        assert!(
            !e.state.players[1].graveyard.contains(&object),
            "an exiled {label} never touches the graveyard"
        );
    }
}

#[test]
fn q103_modal_one_or_both_artifact_mode_rejects_a_creature() {
    // The two printed modes are type-specific: mode 1 is artifact only.
    let case = &cases()[3];
    let mut e = engine(103_010_006, case.id);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let slot = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(bear))]),)
            .is_err(),
        "a creature is not a legal artifact-mode target"
    );
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "the rejected cast leaves the creature alone"
    );
}

#[test]
fn q103_modal_one_or_both_artful_takedown_taps_and_shrinks_the_same_creature() {
    // Artful Takedown's pinned 2018-10-05 ruling allows both modes to name one creature. A 5/5
    // becomes a tapped 3/1 after the printed -2/-4, so a wrong magnitude is observable: only -2/-2
    // would leave 3/3 and only the tap would leave 5/5.
    let case = &cases()[2];
    let mut e = engine(103_010_007, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 5, 5);
    cast_modes(
        &mut e,
        case,
        vec![(0, target_object(target)), (1, target_object(target))],
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(3), Some(1)),
        "CR 613.4c: the printed -2/-4 is applied to the effective body"
    );
    assert!(
        e.state.objects[&target].tapped,
        "the first printed mode taps the same creature (CR 701.26)"
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "a 5/5 at 3/1 survives"
    );
}

#[test]
fn q103_modal_one_or_both_winterflame_keeps_the_damage_mode_when_the_tap_target_leaves() {
    // Pinned Winterflame 2014-09-20: "Winterflame won't affect any target that's illegal as it
    // tries to resolve." CR 608.2b: the departed target's mode does nothing while the other chosen
    // mode still resolves. The two modes here name two different creatures so only one goes stale.
    let case = &cases()[1];
    let mut e = engine(103_010_008, case.id);
    let leaves = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let survives = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(leaves)), (1, target_object(survives))],
        ),
    )
    .expect("cast tap on one creature and damage on the other");
    move_permanent_to_graveyard(&mut e, 1, leaves);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&survives].damage, 2,
        "the damage mode resolves against its still-legal target"
    );
    assert_eq!(
        e.state.objects[&survives].zone,
        Zone::Battlefield,
        "the 4/4 survives the printed 2 damage"
    );
    assert_eq!(
        e.state.objects[&leaves].zone,
        Zone::Graveyard,
        "the stale tap target stays in the graveyard"
    );
}

#[test]
fn q103_modal_one_or_both_subtle_strike_keeps_the_counter_when_the_pump_target_leaves() {
    // Pinned Subtle Strike 2020-09-25: "If you choose both modes and one target becomes illegal
    // before Subtle Strike resolves, the other target is affected as appropriate." The pump target
    // leaves, so only the counter mode resolves, on its own still-legal target.
    let case = &cases()[0];
    let mut e = engine(103_010_009, case.id);
    let leaves = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let grows = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(leaves)), (1, target_object(grows))],
        ),
    )
    .expect("cast -1/-1 on one creature and a counter on the other");
    move_permanent_to_graveyard(&mut e, 1, leaves);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&grows].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        1,
        "the counter mode resolves against its still-legal target"
    );
    assert_eq!(
        (e.effective_power(grows), e.effective_toughness(grows)),
        (Some(3), Some(3)),
        "the 2/2 plus one +1/+1 counter is a 3/3"
    );
    assert_eq!(
        e.state.objects[&leaves].zone,
        Zone::Graveyard,
        "the stale pump target stays in the graveyard"
    );
}
