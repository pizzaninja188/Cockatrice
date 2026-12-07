//! Actual-card scenarios for the queue-v105 "modal restricted destroy" cohort: Crushing Canopy,
//! Crushing Vines and Destroy Evil.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 700.2: "Choose one —" is a modal spell whose mode is chosen as it is cast and recorded on the
//! spell; the other modes are treated as though they do not exist and the chosen mode resolves in
//! printed order. CR 601.2b/601.2c: the mode is announced before its target group. CR
//! 115.1a/601.2c: each mode owns exactly one target, and a "creature with flying" or "creature with
//! toughness 4 or greater" filter is checked as the target is chosen. CR 608.2b/609.3: the filter is
//! rechecked as the spell resolves, so a target that no longer matches is illegal and that mode does
//! nothing. CR 701.8: destroy moves the permanent to its owner's graveyard.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

/// One cohort member: printed id, mana value and cost gift, and the mode-1 filter shape.
struct Case {
    id: &'static str,
    /// Printed mana value, which the mode choice never changes.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
    /// Printed mode 1 filter.
    mode_one: ModeOne,
    /// Printed mode 2 permanent type.
    mode_two: ModeTwo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModeOne {
    Flying,
    ToughnessAtLeast4,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModeTwo {
    Enchantment,
    Artifact,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "crushing_canopy",
            // {2}{G}
            mana_value: 3,
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            mode_one: ModeOne::Flying,
            mode_two: ModeTwo::Enchantment,
        },
        Case {
            id: "crushing_vines",
            // {2}{G}
            mana_value: 3,
            mana: ManaGift {
                g: 1,
                c: 2,
                ..Default::default()
            },
            mode_one: ModeOne::Flying,
            mode_two: ModeTwo::Artifact,
        },
        Case {
            id: "destroy_evil",
            // {1}{W}
            mana_value: 2,
            mana: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            mode_one: ModeOne::ToughnessAtLeast4,
            mode_two: ModeTwo::Enchantment,
        },
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    // Disfigure is the deck's real shrink path, used by the Destroy Evil canary to move a chosen
    // target below the printed toughness bound while the modal spell is on the stack.
    let decks = Some(vec![
        deck_with("forest", &[deck_card, "disfigure"]),
        deck_with("forest", &[]),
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

/// A legal mode-1 target for the printed filter.
fn mode_one_target(e: &mut GameEngine, case: &Case) -> u32 {
    match case.mode_one {
        // Academy Drake is a real printed flying creature; the 7/7 body makes 5 damage survivable
        // if a sibling mutant ever dealt damage instead of destroying.
        ModeOne::Flying => inject_creature_with_stats(e, 1, "academy_drake", 7, 7),
        ModeOne::ToughnessAtLeast4 => inject_creature_with_stats(e, 1, "hill_giant", 4, 4),
    }
}

/// A legal mode-2 target for the printed permanent type.
fn mode_two_target(e: &mut GameEngine, case: &Case) -> u32 {
    match case.mode_two {
        ModeTwo::Enchantment => inject_permanent_on_battlefield(e, 1, "honor_of_the_pure"),
        ModeTwo::Artifact => inject_permanent_on_battlefield(e, 1, "bonesplitter"),
    }
}

fn cast_mode(
    e: &mut GameEngine,
    case: &Case,
    mode_index: u32,
    target: u32,
) -> Result<(), tricerules_core::EngineError> {
    give_mana(e, 0, case.mana);
    inject_card_into_hand(e, 0, case.id);
    let card_slot = hand_index_for_card(e, 0, case.id);
    let command = cast_modal_spell(card_slot, vec![(mode_index, target_object(target))]);
    e.apply_scenario_command(0, &command).map(|_| ())
}

fn mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

#[test]
fn q105_modal_restricted_canary_crushing_canopy_destroys_a_flyer() {
    // The simplest member: mode 1 destroys a creature only because it has flying. A grounded
    // creature with an identical body is the control, so a flying filter that was ignored would
    // also destroy the control when it is the chosen target.
    let case = case("crushing_canopy");
    let mut e = engine(105_010_001, case.id);
    let flyer = inject_creature_with_stats(&mut e, 1, "academy_drake", 2, 2);
    let grounded = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_mode(&mut e, &case, 0, flyer).expect("cast mode 1");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&flyer].zone,
        Zone::Graveyard,
        "the printed flying target is destroyed"
    );
    assert_eq!(
        e.state.objects[&grounded].zone,
        Zone::Battlefield,
        "the un-targeted grounded creature survives"
    );
    assert!(
        e.state.players[1].graveyard.contains(&flyer),
        "destroy moves the permanent to its owner's graveyard (CR 701.8)"
    );
    assert_eq!(
        e.state.players[1].battlefield,
        vec![grounded],
        "the flyer left the opponent's battlefield and only the grounded creature remains"
    );
}

#[test]
fn q105_modal_restricted_canary_destroy_evil_rechecks_its_toughness_bound() {
    // Hardest member: the toughness-4 filter is checked as the target is chosen and rechecked at
    // resolution (CR 608.2b). A 4/4 is legal when chosen; shrinking it below the bound before the
    // spell resolves makes its only target illegal, so the spell destroys nothing.
    let case = case("destroy_evil");
    let mut e = engine(105_010_002, case.id);
    // 4 toughness is exactly on the printed bound ("4 or greater").
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    let survivor = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    give_mana(&mut e, 0, case.mana);
    inject_card_into_hand(&mut e, 0, case.id);
    let card_slot = hand_index_for_card(&e, 0, case.id);
    let command = cast_modal_spell(card_slot, vec![(0, target_object(target))]);
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("{}: cast mode 0: {error:?}", case.id));
    assert_eq!(e.state.stack.len(), 1, "the chosen mode waits on the stack");
    // Shrink the chosen target below the printed bound through the real engine path: Disfigure
    // gives -2/-2, so the 4/4 is a 2/2 when Destroy Evil tries to resolve.
    ensure_in_hand(&mut e, 0, "disfigure");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let shrink_slot = hand_index_for_card(&e, 0, "disfigure");
    e.apply_scenario_command(0, &cast_spell(shrink_slot, target_object(target)))
        .expect("cast Disfigure at the chosen target above Destroy Evil");
    // Disfigure went on the stack second, so it resolves first (LIFO), shrinking the target to 2
    // toughness; Destroy Evil then rechecks its own filter and finds its only target illegal.
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.stack.is_empty(), "the whole stack resolved");
    assert_eq!(
        e.effective_toughness(target),
        Some(2),
        "Disfigure resolved first and left the 4/4 at 2 toughness"
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "CR 608.2b: a target that no longer matches the toughness filter is illegal"
    );
    assert_eq!(
        e.state.objects[&survivor].zone,
        Zone::Battlefield,
        "the spell does not retarget onto another creature"
    );
    assert!(
        e.state.players[1].graveyard.is_empty(),
        "no permanent is destroyed"
    );
}

#[test]
fn q105_modal_restricted_each_member_destroys_its_printed_mode_one_filter() {
    // Every member's mode 1 destroys exactly the printed characteristics-restricted creature.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_010_100 + index as u64, case.id);
        let victim = mode_one_target(&mut e, case);
        let control = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        cast_mode(&mut e, case, 0, victim)
            .unwrap_or_else(|error| panic!("{}: cast mode 1: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&victim].zone,
            Zone::Graveyard,
            "{}: the printed mode-1 target is destroyed",
            case.id
        );
        assert_eq!(
            e.state.objects[&control].zone,
            Zone::Battlefield,
            "{}: the un-targeted control survives",
            case.id
        );
    }
}

#[test]
fn q105_modal_restricted_each_member_destroys_its_printed_mode_two_type() {
    // Mode 2 is the family's second printed payload, and it differs by type: enchantment on
    // Crushing Canopy and Destroy Evil, artifact on Crushing Vines.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_010_200 + index as u64, case.id);
        let victim = mode_two_target(&mut e, case);
        // A permanent of the other printed type is the control: mode 2 must not destroy it.
        let control = match case.mode_two {
            ModeTwo::Enchantment => inject_permanent_on_battlefield(&mut e, 1, "bonesplitter"),
            ModeTwo::Artifact => inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure"),
        };
        cast_mode(&mut e, case, 1, victim)
            .unwrap_or_else(|error| panic!("{}: cast mode 2: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&victim].zone,
            Zone::Graveyard,
            "{}: the printed mode-2 permanent type is destroyed",
            case.id
        );
        assert_eq!(
            e.state.objects[&control].zone,
            Zone::Battlefield,
            "{}: the other printed type is not a mode-2 target and survives",
            case.id
        );
    }
}

#[test]
fn q105_modal_restricted_mode_one_rejects_the_wrong_characteristics() {
    // CR 601.2c: a target is legal only if it matches the chosen mode's filter. A grounded
    // creature is not a legal mode-1 target for a flying-restricted mode, and a 3-toughness
    // creature is not a legal mode-1 target for "toughness 4 or greater".
    let canopy = case("crushing_canopy");
    let mut e = engine(105_010_300, canopy.id);
    let grounded = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    assert!(
        cast_mode(&mut e, &canopy, 0, grounded).is_err(),
        "a grounded creature is not a legal flying-restricted mode-1 target"
    );
    assert_eq!(
        e.state.objects[&grounded].zone,
        Zone::Battlefield,
        "the rejected cast leaves the creature alone"
    );

    let evil = case("destroy_evil");
    let mut e = engine(105_010_301, evil.id);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    assert!(
        cast_mode(&mut e, &evil, 0, small).is_err(),
        "a 3/3 is not a legal target for toughness 4 or greater"
    );
    assert_eq!(
        e.state.objects[&small].zone,
        Zone::Battlefield,
        "the rejected cast leaves the 3/3 alone"
    );
}

#[test]
fn q105_modal_restricted_mode_two_rejects_the_wrong_type() {
    // CR 601.2c: each mode's filter admits only its printed type. A creature is not an
    // enchantment or an artifact, so mode 2 cannot target one.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_010_400 + index as u64, case.id);
        let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        assert!(
            cast_mode(&mut e, case, 1, creature).is_err(),
            "{}: a creature is not a legal mode-2 target",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Battlefield,
            "{}: the rejected cast leaves the creature alone",
            case.id
        );
    }
}

#[test]
fn q105_modal_restricted_mode_one_fizzles_when_its_only_target_is_gone() {
    // CR 608.2b: the chosen mode's only target is illegal at resolution because it left the
    // battlefield. The spell resolves and does nothing; it never retargets onto another creature
    // and never falls through into the unchosen mode.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_010_500 + index as u64, case.id);
        let victim = mode_one_target(&mut e, case);
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 7, 7);
        // A second legal mode-1 target, so a "retarget onto any legal creature" mutant has a
        // candidate the assertion would catch.
        let spare = mode_one_target(&mut e, case);
        // A legal mode-2 permanent, so a fall-through into the unchosen mode would be visible.
        let spare_mode_two = mode_two_target(&mut e, case);
        cast_mode(&mut e, case, 0, victim)
            .unwrap_or_else(|error| panic!("{}: cast mode 1: {error:?}", case.id));
        move_permanent_to_graveyard(&mut e, 1, victim);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&bystander].zone,
            Zone::Battlefield,
            "{}: a fizzled mode 1 destroys nothing else",
            case.id
        );
        assert_eq!(
            e.state.objects[&spare].zone,
            Zone::Battlefield,
            "{}: a fizzled mode 1 does not retarget onto another legal creature",
            case.id
        );
        assert_eq!(
            e.state.objects[&spare_mode_two].zone,
            Zone::Battlefield,
            "{}: the unchosen mode does not resolve",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}: the stack emptied", case.id);
    }
}

#[test]
fn q105_modal_restricted_regeneration_shield_replaces_the_destroy() {
    // CR 701.8: a regeneration shield replaces the destroy, so the permanent stays on the
    // battlefield even though it was a legal mode-1 target.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_010_600 + index as u64, case.id);
        let victim = mode_one_target(&mut e, case);
        e.state
            .objects
            .get_mut(&victim)
            .expect("victim")
            .regeneration_shields = 0;
        // Darksteel Citadel is an indestructible artifact land; the printed mode 1 still names a
        // creature, so the indestructible check is exercised through a shield instead: a
        // regeneration shield replaces the destroy.
        e.state
            .objects
            .get_mut(&victim)
            .expect("victim")
            .regeneration_shields = 1;
        cast_mode(&mut e, case, 0, victim)
            .unwrap_or_else(|error| panic!("{}: cast mode 1: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&victim].zone,
            Zone::Battlefield,
            "{}: the regeneration shield replaces the destroy (CR 701.8)",
            case.id
        );
        assert_eq!(
            e.state.objects[&victim].regeneration_shields, 0,
            "{}: the shield was consumed",
            case.id
        );
    }
}

#[test]
fn q105_modal_restricted_each_member_has_its_printed_mana_value() {
    // The mode choice never changes the printed mana value, and the RON id equals slugify(name).
    for case in cases() {
        assert_eq!(
            mana_value(case.id),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
    }
}
