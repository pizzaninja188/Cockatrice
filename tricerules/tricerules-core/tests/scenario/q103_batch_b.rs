//! Actual-card scenarios for the queue-v103 "any-color rocks" cohort: Signpost Scarecrow,
//! Energy Refractor and Crossroads Candleguide.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 605.1a/605.3b: `{2}: Add one mana of any color` is a targetless mana ability, so it resolves
//! immediately and does not use the stack. CR 106.1a: the choice is one of the five colors, made as
//! the ability resolves (the printed wording has no "activate only ..." rider). CR 118.3: the
//! printed `{2}` is the whole cost, so the source is not tapped and can be activated again.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;

struct Case {
    id: &'static str,
    /// Printed mana value.
    mana_value: u32,
    /// Printed body, or `None` for a noncreature artifact.
    body: Option<(i32, i32)>,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "signpost_scarecrow",
            // {4}
            mana_value: 4,
            body: Some((2, 4)),
        },
        Case {
            id: "energy_refractor",
            // {2}
            mana_value: 2,
            body: None,
        },
        Case {
            id: "crossroads_candleguide",
            // {4}
            mana_value: 4,
            body: Some((3, 4)),
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[card]), deck_with("island", &[])]);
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

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(object_id),
        })),
    }
}

fn mana_command(e: &GameEngine, source: u32, ability: u32, option: u32) -> RuledCommand {
    let mut command = activate_ability_for(e, source, ability, vec![]);
    let Some(Cmd::ActivateAbility(activated)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activated.mana_option_index = option;
    command
}

#[test]
fn q103_any_color_rocks_canary_energy_refractor_offers_all_five_colors() {
    // The simplest member: no body, so the only printed ability is the shared mana ability.
    let case = &cases()[1];
    for option in 0u32..5 {
        let mut e = engine(103_020_001 + u64::from(option), case.id);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 2,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &mana_command(&e, source, 0, option))
            .expect("activate the chosen mana option");
        let mut expected = [0u32; 6];
        expected[option as usize] = 1;
        assert_eq!(
            pool(&e, 0),
            (
                expected[0],
                expected[1],
                expected[2],
                expected[3],
                expected[4],
                expected[5],
            ),
            "option {option} produces exactly one mana of the printed color"
        );
        assert!(
            !e.state.objects[&source].tapped,
            "the printed cost is only {{2}}, so the source stays untapped"
        );
    }
}

#[test]
fn q103_any_color_rocks_members_print_their_body_and_mana_value() {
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
        assert_eq!(
            (face.power, face.toughness),
            case.body.map_or((None, None), |(p, t)| (Some(p), Some(t))),
            "{}: printed body",
            case.id
        );
    }
}

#[test]
fn q103_any_color_rocks_each_member_produces_one_mana_of_the_printed_cost() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(103_020_100 + index as u64, case.id);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 2,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &mana_command(&e, source, 0, 4))
            .expect("activate for green");
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 1, 0),
            "{}: {{2}} becomes one green mana",
            case.id
        );
        assert_eq!(
            pool(&e, 1),
            (0, 0, 0, 0, 0, 0),
            "{}: the activator, not the opponent, gets the mana",
            case.id
        );
        assert!(
            !e.state.objects[&source].tapped,
            "{}: the ability has no tap cost",
            case.id
        );
    }
}

#[test]
fn q103_any_color_rocks_the_ability_is_repeatable_within_one_turn() {
    // CR 605.3b: the untapped, untargeted mana ability can be activated again; there is no
    // "activate only once each turn" rider on any printed card in this cohort.
    let case = &cases()[0];
    let mut e = engine(103_020_002, case.id);
    let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &mana_command(&e, source, 0, 0))
        .expect("first activation for white");
    e.apply_scenario_command(0, &mana_command(&e, source, 0, 1))
        .expect("second activation for blue");
    assert_eq!(
        pool(&e, 0),
        (1, 1, 0, 0, 0, 0),
        "two activations produce two separate mana"
    );
}

#[test]
fn q103_any_color_rocks_reject_activation_without_the_printed_cost() {
    // CR 118.3: a cost that cannot be paid means the ability cannot be activated.
    let case = &cases()[1];
    let mut e = engine(103_020_003, case.id);
    let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let command_index = e.state.command_index;
    assert!(
        e.apply_scenario_command(0, &mana_command(&e, source, 0, 0))
            .is_err(),
        "{case_id}: one generic mana cannot pay {{2}}",
        case_id = case.id
    );
    assert_eq!(
        e.state.command_index, command_index,
        "{}: a rejected activation changes no state",
        case.id
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 1),
        "{}: the unpayable cost is not spent",
        case.id
    );
}

#[test]
fn q103_any_color_rocks_canary_hardest_crossroads_candleguide_exiles_a_graveyard_card() {
    // The hardest member adds an unrelated enters trigger: `exile up to one target card from a
    // graveyard`. CR 603.6a: the trigger targets as it is put on the stack. CR 701.13/406.1: the
    // card moves to its owner's exile zone. The "up to one" wording makes the target optional.
    let case = &cases()[2];
    let mut e = engine(103_020_004, case.id);
    let doomed = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Crossroads Candleguide");
    // CR 603.6a: the enters trigger targets as it goes on the stack, not as the spell is cast.
    resolve_entire_stack_two_player(&mut e);
    e.apply_scenario_command(0, &choose_trigger_target(doomed))
        .expect("choose the graveyard card for the enters trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&doomed].zone,
        Zone::Exile,
        "the targeted graveyard card is exiled (CR 701.13)"
    );
    assert!(
        e.state.players[1].exile.contains(&doomed),
        "the exiled card belongs to its owner's exile zone"
    );
    let source = battlefield_object_for_card(&e, 0, case.id);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

    // The shared mana ability still works on the same permanent.
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &mana_command(&e, source, 0, 2))
        .expect("activate for black");
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 0));
}

#[test]
fn q103_any_color_rocks_crossroads_candleguide_may_decline_the_graveyard_target() {
    // CR 115.1: "up to one target" is optional, so the controller may decline even when a legal
    // card is available. The prompt is answered with an explicit `decline`, and the seeded card
    // must stay in the graveyard. That distinguishes the decline path from the empty-graveyard
    // path, where the engine simply retires a trigger with no legal candidate.
    let case = &cases()[2];
    let mut e = engine(103_020_005, case.id);
    let seeded = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast with no target declared");
    pass_both_players(&mut e);
    // The enters trigger now offers a legal target and must be declined explicitly.
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the targeted enters trigger waits for its target choice"
    );
    // The trigger itself is mandatory; "up to one target" is a target-group choice, so the
    // decline form is choosing zero targets for the group. The engine rejects `decline` on a
    // non-optional trigger, which this cohort's printed text never uses.
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: Vec::new(),
            })),
        },
    )
    .expect("choosing zero targets for an up-to-one group is allowed");
    resolve_entire_stack_two_player(&mut e);
    let source = battlefield_object_for_card(&e, 0, case.id);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(
        e.state.stack.is_empty(),
        "the declined trigger resolves and does nothing"
    );
    assert!(
        e.state.pending_triggers.is_empty(),
        "the declined trigger is no longer waiting"
    );
    assert_eq!(
        e.state.objects[&seeded].zone,
        Zone::Graveyard,
        "the declined card stays in the graveyard"
    );
    assert!(
        !e.state.players[1].exile.contains(&seeded),
        "declining never exiles the legal target"
    );
}
