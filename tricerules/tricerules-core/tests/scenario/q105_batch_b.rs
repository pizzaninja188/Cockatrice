//! Actual-card scenarios for the queue-v105 "colorless land riders" cohort: Archaeological Dig,
//! Blasted Landscape, Holdout Settlement and Survivors' Encampment.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 605.1a/605.3b: the printed "{T}: Add {C}." is a colorless mana ability that resolves without
//! using the stack. CR 701.26a: an additional "tap an untapped creature you control" cost taps that
//! creature as part of the cost; CR 302.6 does not apply to that creature because it is not the
//! ability's source. CR 118.3/701.21a: the sacrifice is a cost, paid before the ability resolves.
//! CR 702.29a-b: cycling is a hand-zone activated ability that discards the card as a cost and draws
//! a card, so it is not a spell (pinned Blasted Landscape 2008-10-01).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, AbilitySourceZone, ActivateAbility, CostObjectRef, CostObjectRefs,
    CostSelection, RuledCommand,
};

/// One cohort member: printed id and the second ability's printed shape.
struct Case {
    id: &'static str,
    /// Printed rider.
    rider: Rider,
    /// True when the printed type line includes the Desert subtype.
    desert: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rider {
    /// "{T}, Sacrifice this land: Add one mana of any color."
    SacrificeForAnyColor,
    /// "Cycling {2}" as a hand-zone ability.
    Cycling,
    /// "{T}, Tap an untapped creature you control: Add one mana of any color."
    TapCreatureForAnyColor,
}

fn cases() -> [Case; 4] {
    [
        Case {
            id: "archaeological_dig",
            rider: Rider::SacrificeForAnyColor,
            desert: false,
        },
        Case {
            id: "blasted_landscape",
            rider: Rider::Cycling,
            desert: false,
        },
        Case {
            id: "holdout_settlement",
            rider: Rider::TapCreatureForAnyColor,
            desert: false,
        },
        Case {
            id: "survivors_encampment",
            rider: Rider::TapCreatureForAnyColor,
            desert: true,
        },
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64, _deck_card: &str) -> GameEngine {
    // The cohort card is injected on demand, and only one copy exists, so a "card id is still in
    // hand" assertion cannot be satisfied by a second deck copy from the opening draw.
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let pool = &e.state.players[0].mana_pool.unrestricted();
    (
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    )
}

fn pool_total(e: &GameEngine, player: usize) -> u32 {
    let pool = &e.state.players[player].mana_pool.unrestricted();
    pool.white + pool.blue + pool.black + pool.red + pool.green + pool.colorless
}

/// Activate a hand-zone ability (cycling) on the card at `hand_index`.
fn activate_hand_ability(e: &GameEngine, hand_index: usize, ability_index: u32) -> RuledCommand {
    let object = e.state.players[0].hand[hand_index];
    RuledCommand {
        cmd: Some(
            tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(ActivateAbility {
                source_object_id: object,
                source_zone: AbilitySourceZone::Hand as i32,
                expected_zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&object)
                    .copied()
                    .unwrap_or(0),
                ability_index,
                ..Default::default()
            }),
        ),
    }
}

/// The `TapPermanents` cost is a selection, not a target: it needs one explicit battlefield object
/// reference so the payment planner can debit it.
fn tap_selection(engine: &GameEngine, cost_index: u32, objects: &[u32]) -> CostSelection {
    CostSelection {
        cost_index,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: objects
                .iter()
                .map(|&object_id| CostObjectRef {
                    object_id,
                    zone_change_generation: engine
                        .state
                        .zone_change_generation
                        .get(&object_id)
                        .copied()
                        .unwrap_or(0),
                })
                .collect(),
        })),
    }
}

/// Activate the tap-a-creature rider announcing one explicit creature as the additional tap cost,
/// and pick the first printed color option. This is the command shape the positive control uses; a
/// negative case differs only in which object it announces, so the candidate filter is what decides.
fn activate_with_tap(
    e: &mut GameEngine,
    land: u32,
    creature: u32,
) -> Result<(), tricerules_core::EngineError> {
    let mut command = activate_ability_for(e, land, 1, vec![]);
    let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(activation)) =
        command.cmd.as_mut()
    else {
        unreachable!("activate_ability_for emits ActivateAbility")
    };
    activation.cost_selections = vec![tap_selection(e, 1, &[creature])];
    activation.mana_option_index = 0;
    e.apply_scenario_command(0, &command).map(|_| ())
}

/// Put the land onto the battlefield through its printed land drop.
fn place_land(e: &mut GameEngine, id: &str) -> u32 {
    inject_card_into_hand(e, 0, id);
    let slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &play_land(slot))
        .unwrap_or_else(|error| panic!("{id}: play land: {error:?}"));
    let object = battlefield_object_for_card(e, 0, id);
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Battlefield,
        "{id}: the land drop resolves onto the battlefield"
    );
    object
}

#[test]
fn q105_colorless_lands_canary_blasted_landscape_cycles_as_an_ability_not_a_spell() {
    // The simplest rider to observe: Blasted Landscape's whole non-mana text is the hand-zone
    // cycling ability. The pinned 2008-10-01 ruling says it is an activated ability, not a spell,
    // and the printed cost discards the card and draws one.
    let case = case("blasted_landscape");
    let mut e = engine(105_020_001, case.id);
    // Create the exact {2} the printed cycling cost needs.
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let card = inject_card_into_hand(&mut e, 0, case.id);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let spell_casts_before = e.state.turn_history.current.spells_cast;
    let hand = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &activate_hand_ability(&e, hand, 1))
        .expect("activate the printed hand-zone cycling ability");
    assert_eq!(
        e.state.turn_history.current.spells_cast, spell_casts_before,
        "the pinned ruling: cycling is an activated ability, not a spell cast"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "exactly one activated ability is on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "the exact card was discarded as the cost, so it is in the graveyard"
    );
    assert!(
        !e.state.players[0].hand.contains(&card),
        "the discarded object is no longer in hand"
    );
    // Draw one: the hand loses the discarded card and gains one, so the size is unchanged.
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the printed cycling draw replaces the discarded card"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "exactly one card was drawn from the library"
    );
}

#[test]
fn q105_colorless_lands_canary_holdout_settlement_taps_a_creature_with_summoning_sickness() {
    // Hardest member: the additional creature-tap cost. The pinned 2016-01-22 ruling says the
    // tapped creature need not have been controlled since the turn began, so a creature that
    // entered this turn is a legal payment. The land itself must still be untapped.
    let case = case("holdout_settlement");
    let mut e = engine(105_020_002, case.id);
    let land = place_land(&mut e, case.id);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    // The pinned ruling's subject is a creature not controlled since the turn began. Summoning
    // sickness is the observable form of that: the creature entered this turn.
    e.state
        .objects
        .get_mut(&creature)
        .expect("fixture")
        .summoning_sick = true;
    let command = {
        let mut command = activate_ability_for(&e, land, 1, vec![]);
        let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(activation)) =
            command.cmd.as_mut()
        else {
            unreachable!("activate_ability_for emits ActivateAbility")
        };
        activation.cost_selections = vec![tap_selection(&e, 1, &[creature])];
        // ProduceMana options are indexed WUBRG: 0 white, 1 blue, 2 black, 3 red, 4 green.
        activation.mana_option_index = 3;
        command
    };
    e.apply_scenario_command(0, &command)
        .expect("tap the summoning-sick creature for one red mana");
    assert!(e.state.objects[&land].tapped, "the land is tapped");
    assert!(
        e.state.objects[&creature].tapped,
        "the chosen creature is tapped as part of the cost"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 1, 0, 0),
        "the printed any-color option produced exactly one red mana"
    );
}

#[test]
fn q105_colorless_lands_each_member_produces_its_printed_colorless_mana() {
    // The family's shared entry: every member is a Land whose first printed ability is "{T}: Add
    // {C}.". The Desert subtype (Survivors' Encampment) grants no mana of its own — pinned
    // 2017-04-18 — so all four produce exactly one colorless mana and nothing else.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_020_100 + index as u64, case.id);
        let land = place_land(&mut e, case.id);
        assert_eq!(
            e.state.objects[&land].zone,
            Zone::Battlefield,
            "{}: the land is on the battlefield",
            case.id
        );
        assert_eq!(
            pool_total(&e, 0),
            0,
            "{}: the land produces nothing until activated",
            case.id
        );
        apply_ability(&mut e, 0, land, 0, vec![])
            .unwrap_or_else(|error| panic!("{}: tap for colorless: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 1),
            "{}: the printed {{T}} ability adds exactly one colorless mana",
            case.id
        );
        assert!(
            e.state.objects[&land].tapped,
            "{}: the land is tapped",
            case.id
        );
        assert_eq!(
            e.state.stack.len(),
            0,
            "{}: CR 605.3b, a mana ability resolves without using the stack",
            case.id
        );
        assert_eq!(
            e.state.objects[&land].card_id, case.id,
            "{}: the object is the printed card",
            case.id
        );
        // The Desert subtype is printed on exactly Survivors' Encampment; the runtime type line is
        // asserted in `q105_colorless_lands_desert_subtype_is_printed_but_grants_no_mana`.
        assert_eq!(
            case.desert,
            case.id == "survivors_encampment",
            "{}: the fixture records of the Desert subtype agree with the printed type line",
            case.id
        );
    }
}

#[test]
fn q105_colorless_lands_each_rider_produces_or_draws_its_printed_result() {
    // Every rider is exercised end to end on its own card. The two tap-a-creature members also
    // prove that the untargeted second ability needs a real creature to be legal.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_020_200 + index as u64, case.id);
        let land = place_land(&mut e, case.id);
        match case.rider {
            Rider::SacrificeForAnyColor => {
                let command = {
                    let mut command = activate_ability_for(&e, land, 1, vec![]);
                    let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(
                        activation,
                    )) = command.cmd.as_mut()
                    else {
                        unreachable!()
                    };
                    // Option 2 is black in the printed WUBRG order.
                    activation.mana_option_index = 2;
                    command
                };
                e.apply_scenario_command(0, &command)
                    .unwrap_or_else(|error| {
                        panic!("{}: sacrifice for any color: {error:?}", case.id)
                    });
                assert_eq!(
                    pool(&e),
                    (0, 0, 1, 0, 0, 0),
                    "{}: the rider adds one black mana",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&land].zone,
                    Zone::Graveyard,
                    "{}: the land was sacrificed as the cost",
                    case.id
                );
            }
            Rider::TapCreatureForAnyColor => {
                let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
                let command = {
                    let mut command = activate_ability_for(&e, land, 1, vec![]);
                    let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(
                        activation,
                    )) = command.cmd.as_mut()
                    else {
                        unreachable!()
                    };
                    activation.cost_selections = vec![tap_selection(&e, 1, &[creature])];
                    // Option 4 is green in the WUBRG-indexed option list.
                    activation.mana_option_index = 4;
                    command
                };
                e.apply_scenario_command(0, &command)
                    .unwrap_or_else(|error| {
                        panic!("{}: tap a creature for any color: {error:?}", case.id)
                    });
                assert_eq!(
                    pool(&e),
                    (0, 0, 0, 0, 1, 0),
                    "{}: the rider adds one green mana",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&land].zone,
                    Zone::Battlefield,
                    "{}: the land itself stays on the battlefield",
                    case.id
                );
                assert!(
                    e.state.objects[&creature].tapped,
                    "{}: the creature is tapped",
                    case.id
                );
            }
            Rider::Cycling => {
                give_mana(
                    &mut e,
                    0,
                    ManaGift {
                        c: 2,
                        ..Default::default()
                    },
                );
                // Cycling is a hand-zone ability, so the land must be in hand, not on the
                // battlefield. Move this copy back to hand first.
                if e.state.objects[&land].zone == Zone::Battlefield {
                    e.state.players[0].battlefield.retain(|oid| *oid != land);
                    e.state.players[0].hand.push(land);
                    e.state.objects.get_mut(&land).expect("land").zone = Zone::Hand;
                    e.state.objects.get_mut(&land).expect("land").tapped = false;
                    e.initial_response_batch();
                }
                let library_before = e.state.players[0].library.len();
                let hand_before = e.state.players[0].hand.len();
                let cycling_card = land;
                let hand = hand_index_for_card(&e, 0, case.id);
                let command = activate_hand_ability(&e, hand, 1);
                e.apply_scenario_command(0, &command)
                    .unwrap_or_else(|error| panic!("{}: cycling: {error:?}", case.id));
                resolve_entire_stack_two_player(&mut e);
                assert_eq!(
                    e.state.players[0].library.len(),
                    library_before - 1,
                    "{}: cycling draws exactly one card",
                    case.id
                );
                assert_eq!(
                    e.state.players[0].hand.len(),
                    hand_before,
                    "{}: the drawn card replaces the discarded one",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&cycling_card].zone,
                    Zone::Graveyard,
                    "{}: the exact cycled card is in the graveyard",
                    case.id
                );
            }
        }
    }
}

#[test]
fn q105_colorless_lands_second_ability_rejects_an_illegal_creature_payment() {
    // CR 118.3: a cost that cannot be paid cannot be chosen. The readability of this test depends on
    // announcing a real tap selection, because a command with no cost selection is rejected before
    // the candidate filter is consulted at all; asserting only `.is_err()` on an empty selection
    // would pass even if the filter were deleted. Each negative case below names a candidate that
    // the printed filter must reject, and a positive control proves the same command shape succeeds
    // with a legal creature.
    for id in ["holdout_settlement", "survivors_encampment"] {
        let case = case(id);
        let mut e = engine(105_020_300, case.id);
        let land = place_land(&mut e, case.id);

        // Negative 1: the announced creature is tapped.
        let tapped = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        e.state.objects.get_mut(&tapped).expect("own").tapped = true;
        assert!(
            activate_with_tap(&mut e, land, tapped).is_err(),
            "{id}: a tapped own creature cannot pay the tap cost"
        );
        assert!(
            !e.state.objects[&land].tapped,
            "{id}: the land stays untapped"
        );
        assert_eq!(pool_total(&e, 0), 0, "{id}: no mana was produced");

        // Negative 2: the announced creature is controlled by the opponent.
        let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        assert!(
            activate_with_tap(&mut e, land, opposing).is_err(),
            "{id}: an untapped opposing creature cannot pay a \"you control\" tap cost"
        );
        assert!(!e.state.objects[&land].tapped, "{id}: still untapped");
        assert_eq!(pool_total(&e, 0), 0, "{id}: still no mana");

        // Negative 3: the source itself is not a legal payment. During cost planning it is still
        // untapped (the {T} debit is planned, not committed), so this rejection comes from the
        // `kind: Creature` filter and the `exclude_source` flag rather than from tappedness. It is
        // asserted for the printed "untapped creature you control" wording; the filter flags
        // themselves are pinned structurally by the registry test.
        assert!(
            activate_with_tap(&mut e, land, land).is_err(),
            "{id}: the land cannot tap itself as the additional creature"
        );
        assert_eq!(pool_total(&e, 0), 0, "{id}: still no mana");

        // Positive control: an untapped own creature with the same command shape pays.
        let legal = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        activate_with_tap(&mut e, land, legal)
            .unwrap_or_else(|error| panic!("{id}: a legal own creature must pay: {error:?}"));
        assert!(e.state.objects[&land].tapped, "{id}: the land is tapped");
        assert!(
            e.state.objects[&legal].tapped,
            "{id}: the announced creature is tapped"
        );
        assert_eq!(pool_total(&e, 0), 1, "{id}: exactly one mana is produced");
    }
}

#[test]
fn q105_colorless_lands_mana_ability_is_not_the_stack_and_is_not_summoning_sick() {
    // CR 605.3b: the colorless mana ability resolves immediately. A land has no summoning sickness
    // (CR 302.6 applies to creatures), so a land played this turn can be used at once.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_020_400 + index as u64, case.id);
        let land = place_land(&mut e, case.id);
        assert_eq!(
            e.state.stack.len(),
            0,
            "{}: the land itself puts nothing on the stack",
            case.id
        );
        apply_ability(&mut e, 0, land, 0, vec![])
            .unwrap_or_else(|error| panic!("{}: tap for colorless: {error:?}", case.id));
        assert_eq!(
            e.state.stack.len(),
            0,
            "{}: the mana ability is not a spell",
            case.id
        );
    }
}

#[test]
fn q105_colorless_lands_desert_subtype_is_printed_but_grants_no_mana() {
    // Pinned 2017-04-18: Desert is a land subtype with no special meaning and no intrinsic mana
    // ability. Both halves are asserted against the engine's own derived characteristics: the type
    // line carries the subtype, and the only mana the permanent can produce is the printed
    // colorless ability.
    let case = case("survivors_encampment");
    let mut e = engine(105_020_500, case.id);
    let land = place_land(&mut e, case.id);
    let printed_types = e
        .characteristics(land)
        .expect("battlefield characteristics")
        .types;
    assert_eq!(
        printed_types,
        vec!["Land".to_string(), "Desert".to_string()],
        "the printed type line carries the Desert subtype"
    );
    // Before activating anything, the Desert produces no mana at all.
    assert_eq!(pool_total(&e, 0), 0, "the subtype grants no mana on entry");
    apply_ability(&mut e, 0, land, 0, vec![]).expect("the printed {T} ability");
    assert_eq!(
        pool_total(&e, 0),
        1,
        "only the printed ability produces mana, and exactly one"
    );
    assert_eq!(
        (pool(&e).0, pool(&e).1, pool(&e).2, pool(&e).3, pool(&e).4),
        (0, 0, 0, 0, 0),
        "the subtype adds no colored mana"
    );
}
