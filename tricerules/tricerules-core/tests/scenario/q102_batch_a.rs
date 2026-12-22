//! Actual-card scenarios for the queue-v102 "devoid exile" cohort: Complete Disregard, Oblivion
//! Strike and Fanged Flames.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value read
//! back from the engine.
//!
//! CR 702.114a: devoid is a characteristic-defining ability that makes the object colorless in every
//! zone; CR 903.4 keeps the printed colored pip in the Commander color identity. CR 115.1a/601.2c:
//! the target is chosen as the spell is cast. CR 701.13: exile moves the card to its owner's exile
//! zone. CR 608.2b: a sole target that is gone at resolution makes the spell do nothing. CR 614.6:
//! the turn-scoped exile replacement applies to any destruction of the damaged object, not only
//! lethal damage.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::TargetRef;

struct Case {
    id: &'static str,
    /// Printed mana value, which no rider changes.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "complete_disregard",
            // {2}{B}
            mana_value: 3,
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
        },
        Case {
            id: "oblivion_strike",
            // {3}{B}
            mana_value: 4,
            mana: ManaGift {
                b: 1,
                c: 3,
                ..Default::default()
            },
        },
        Case {
            id: "fanged_flames",
            // {1}{R}
            mana_value: 2,
            mana: ManaGift {
                r: 1,
                c: 1,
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn cast_and_resolve(e: &mut GameEngine, case: &Case, targets: Vec<TargetRef>) {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
}

fn printed_mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

#[test]
fn q102_devoid_exile_canary_complete_disregard_exiles_a_small_creature() {
    let case = &cases()[0];
    let mut e = engine(102_010_001, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    cast_and_resolve(&mut e, case, target_object(victim));
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Exile,
        "the printed power-3-or-less creature is exiled (CR 701.13)"
    );
    assert!(
        e.state.players[1].exile.contains(&victim),
        "the exiled card belongs to its owner's exile zone"
    );
    assert_eq!(
        printed_mana_value(case.id),
        case.mana_value,
        "the printed mana value is 3 (CR 202.3)"
    );
}

#[test]
fn q102_devoid_exile_canary_hardest_fanged_flames_exiles_a_creature_that_dies_to_its_own_trigger() {
    // The hardest member: two entries on one shared target group, and the exile is a turn-scoped
    // replacement that must fire even when the creature dies to something other than the damage.
    let case = &cases()[2];
    let mut e = engine(102_010_002, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_and_resolve(&mut e, case, target_object(victim));
    assert_eq!(
        e.state.objects[&victim].damage, 4,
        "the printed four damage is marked (CR 120.3)"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim),
        "a 4-damage mark on a 6-toughness creature is not lethal"
    );
    // A separate destruction effect later in the turn must still exile it: the pinned 2024-06-07
    // ruling says the replacement applies if it would die for any reason.
    let doom = inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(hand, target_object(victim)))
        .expect("cast the follow-up destroy");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !e.state.players[1].battlefield.contains(&victim),
        "the follow-up destroy removed the creature"
    );
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Exile,
        "the turn-scoped replacement exiles it instead of the graveyard (pinned 2024-06-07)"
    );
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|oid| *oid == doom && e.state.objects[oid].card_id == "murder"),
        "the follow-up spell itself finished in its caster's graveyard, not in exile"
    );
}

#[test]
fn q102_devoid_exile_each_member_exiles_its_printed_target() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(102_010_100 + index as u64, case.id);
        let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        cast_and_resolve(&mut e, case, target_object(victim));
        assert_eq!(
            e.state.objects[&victim].zone,
            Zone::Exile,
            "{}: the chosen creature is exiled",
            case.id
        );
        assert!(
            !e.state.players[1].graveyard.contains(&victim),
            "{}: an exiled permanent does not touch the graveyard",
            case.id
        );
        assert_eq!(
            printed_mana_value(case.id),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
    }
}

#[test]
fn q102_devoid_exile_complete_disregard_rejects_a_power_four_creature() {
    // The printed filter is power 3 or less; CR 613.1g compares current power at cast time.
    let case = &cases()[0];
    let mut e = engine(102_010_003, case.id);
    let big = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let hand = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, target_object(big)))
            .is_err(),
        "a power-4 creature is not a legal target for Complete Disregard"
    );
    assert_eq!(
        e.state.objects[&big].zone,
        Zone::Battlefield,
        "the rejected cast left the creature alone"
    );
}

#[test]
fn q102_devoid_exile_oblivion_strike_accepts_a_large_creature() {
    // Oblivion Strike has no power restriction, which distinguishes it from its cohort sibling.
    let case = &cases()[1];
    let mut e = engine(102_010_004, case.id);
    let big = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
    cast_and_resolve(&mut e, case, target_object(big));
    assert_eq!(
        e.state.objects[&big].zone,
        Zone::Exile,
        "Oblivion Strike exiles any creature regardless of power"
    );
}

#[test]
fn q102_devoid_exile_fanged_flames_accepts_a_planeswalker_and_creature_but_not_a_player() {
    let case = &cases()[2];
    let mut e = engine(102_010_005, case.id);
    let walker = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(tricerules_cards::CounterKind::Loyalty, 7);
    cast_and_resolve(&mut e, case, target_object(walker));
    assert_eq!(
        e.state
            .objects
            .get(&walker)
            .expect("planeswalker")
            .counter_count(tricerules_cards::CounterKind::Loyalty),
        3,
        "the printed four damage removes four loyalty (CR 306.8)"
    );
    assert!(
        e.state.players[1].battlefield.contains(&walker),
        "a walker left at three loyalty survives"
    );

    // The printed target is "creature or planeswalker", so a player is not legal.
    let mut e = engine(102_010_006, case.id);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let hand = hand_index_for_card(&e, 0, case.id);
    let player = TargetRef {
        object_id: e.state.players[1].id as u32,
        ..Default::default()
    };
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, vec![player]))
            .is_err(),
        "a player is not a legal Fanged Flames target"
    );
}

#[test]
fn q102_devoid_exile_cards_are_colorless_but_keep_their_color_identity() {
    // CR 702.114a / 903.4, asserted on the loaded definitions rather than the RON text.
    for (index, (id, identity_color)) in [
        ("complete_disregard", tricerules_cards::Color::Black),
        ("oblivion_strike", tricerules_cards::Color::Black),
        ("fanged_flames", tricerules_cards::Color::Red),
    ]
    .into_iter()
    .enumerate()
    {
        let _ = index;
        let face = tricerules_cards::registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .primary_face();
        assert!(
            face.colors().is_empty(),
            "{id}: a devoid card is colorless in every zone (CR 702.114a)"
        );
        assert_eq!(
            face.mana_cost.colors(),
            vec![identity_color],
            "{id}: the printed pip still defines the Commander color identity (CR 903.4)"
        );
    }
}

#[test]
fn q102_devoid_exile_stale_target_costs_stay_paid() {
    // CR 608.2b: the spell does nothing if its only target is gone, but the mana is already spent.
    // The target is moved with the engine's own helper so its zone-change generation is bumped and
    // the cast's target receipt genuinely goes stale; a bare splice-and-zone-write would leave the
    // receipt current, and both the fizzle branch and a silent no-op would satisfy the assertions.
    let case = &cases()[1];
    let mut e = engine(102_010_007, case.id);
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let hand = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand, target_object(victim)))
        .expect("cast Oblivion Strike");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the printed cost is paid at cast and not refunded"
    );
    move_permanent_to_graveyard(&mut e, 1, victim);
    // A second, live creature proves the fizzle is target-specific: a bug that retargeted the
    // sole-target spell at any legal creature would exile this bystander instead.
    let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let batch = pass_both_players_with_batch(&mut e);
    assert!(
        batch.events.iter().any(|event| matches!(
            &event.ev,
            Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(log))
                if log.text.contains("Oblivion Strike")
                    && log.text.contains("fizzles (no legal targets)")
        )),
        "Oblivion Strike must fizzle rather than resolve: {:?}",
        batch.events
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !e.state.players[1].exile.contains(&victim),
        "the already-departed target is not exiled by the fizzled spell"
    );
    assert!(
        e.state.players[1].battlefield.contains(&bystander)
            && e.state.objects[&bystander].zone == Zone::Battlefield,
        "a fizzled sole-target spell never retargets itself at another creature (CR 608.2b)"
    );
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|oid| e.state.objects[oid].card_id == case.id),
        "the spell itself finished in its owner's graveyard; its cost was not refunded"
    );
}
