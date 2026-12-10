//! Actual-card scenarios for Torpor Orb and Doorkeeper Thrull (#354).
//!
//! Expectations come from the printed Oracle text and rulings, not from emitted effects:
//! "Creatures entering don't cause abilities to trigger" (Torpor Orb) and "Artifacts and
//! creatures entering don't cause abilities to trigger" (Doorkeeper Thrull). Under CR 603.2 and
//! 603.6a the entering permanent's own abilities and every observer's are stopped for every
//! player, the entrant is judged as it exists on the battlefield, replacement effects
//! (CR 603.6d, 614.1c) still apply, and a trigger caused by another event (the same permanent
//! later going to a graveyard) is unaffected. Each suppressing case has a control without the
//! suppressor so the asserted absence is not vacuous.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("island", &[])]);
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

fn cast_from_hand(e: &mut GameEngine, card_id: &str, mana: ManaGift, targets: Vec<TargetRef>) {
    inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    resolve_entire_stack_two_player(e);
    assert!(
        e.state.stack.is_empty(),
        "{card_id}: nothing left on the stack"
    );
}

fn generic(c: u32) -> ManaGift {
    ManaGift {
        c,
        ..ManaGift::default()
    }
}

/// Elvish Visionary's own "draw a card" and Soul Warden's "gain 1 life" observer.
fn visionary_results(suppressor: Option<(usize, &str)>, seed: u64) -> (usize, i32) {
    let mut e = engine(seed);
    if let Some((controller, card)) = suppressor {
        inject_permanent_on_battlefield(&mut e, controller, card);
    }
    inject_permanent_on_battlefield(&mut e, 0, "soul_warden");
    inject_permanent_on_battlefield(&mut e, 1, "soul_warden");
    let hand_before = e.state.players[0].hand.len();
    let life_before = (e.state.players[0].life, e.state.players[1].life);
    cast_from_hand(
        &mut e,
        "elvish_visionary",
        ManaGift {
            g: 1,
            c: 1,
            ..ManaGift::default()
        },
        vec![],
    );
    battlefield_object_for_card(&e, 0, "elvish_visionary");
    let drawn = e.state.players[0].hand.len() - hand_before;
    let gained =
        (e.state.players[0].life - life_before.0) + (e.state.players[1].life - life_before.1);
    (drawn, gained)
}

#[test]
fn torpor_orb_stops_a_creatures_own_and_every_observers_entry_triggers() {
    assert_eq!(
        visionary_results(None, 35_400_001),
        (1, 2),
        "control: Visionary draws and both players' Soul Wardens trigger"
    );
    for (seed, card) in [
        (35_400_002, "torpor_orb"),
        (35_400_003, "doorkeeper_thrull"),
    ] {
        assert_eq!(
            visionary_results(Some((0, card)), seed),
            (0, 0),
            "{card}: neither the entrant's own ability nor any observer triggers"
        );
        assert_eq!(
            visionary_results(Some((1, card)), seed + 10),
            (0, 0),
            "{card}: the effect is global, so an opponent's copy also applies"
        );
    }
}

#[test]
fn torpor_orb_stops_creature_tokens_entering() {
    for (seed, suppressor, expected) in [(35_400_021, None, 2), (35_400_022, Some("torpor_orb"), 0)]
    {
        let mut e = engine(seed);
        if let Some(card) = suppressor {
            inject_permanent_on_battlefield(&mut e, 0, card);
        }
        inject_permanent_on_battlefield(&mut e, 0, "soul_warden");
        let life_before = e.state.players[0].life;
        cast_from_hand(
            &mut e,
            "raise_the_alarm",
            ManaGift {
                w: 1,
                c: 1,
                ..ManaGift::default()
            },
            vec![],
        );
        assert_eq!(
            battlefield_token_oids(&e, 0, "soldier_w_1_1").len(),
            2,
            "{suppressor:?}: both Soldiers are created"
        );
        assert_eq!(
            e.state.players[0].life - life_before,
            expected,
            "{suppressor:?}: one Soul Warden trigger per Soldier only without Torpor Orb"
        );
    }
}

#[test]
fn torpor_orb_lets_noncreature_artifacts_cause_triggers_and_keeps_entry_replacements() {
    let mut e = engine(35_400_031);
    inject_permanent_on_battlefield(&mut e, 0, "torpor_orb");
    let hand_before = e.state.players[0].hand.len();
    cast_from_hand(&mut e, "ichor_wellspring", generic(2), vec![]);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "a noncreature artifact still causes its own entry trigger under Torpor Orb"
    );

    cast_from_hand(
        &mut e,
        "brambleback_brute",
        ManaGift {
            r: 1,
            c: 2,
            ..ManaGift::default()
        },
        vec![],
    );
    let brute = battlefield_object_for_card(&e, 0, "brambleback_brute");
    assert_eq!(
        e.state.objects[&brute].counter_count(CounterKind::MinusOneMinusOne),
        2,
        "the enters-with-counters replacement is not a trigger and still applies"
    );
}

#[test]
fn doorkeeper_thrull_stops_artifacts_entering_but_not_their_later_departure() {
    for (seed, suppressor, entry_draw) in [
        (35_400_041, None, 1),
        (35_400_042, Some("doorkeeper_thrull"), 0),
    ] {
        let mut e = engine(seed);
        if let Some(card) = suppressor {
            inject_permanent_on_battlefield(&mut e, 0, card);
        }
        let hand_before = e.state.players[0].hand.len();
        cast_from_hand(&mut e, "ichor_wellspring", generic(2), vec![]);
        assert_eq!(
            e.state.players[0].hand.len() - hand_before,
            entry_draw,
            "{suppressor:?}: Ichor Wellspring's entry half"
        );
        let wellspring = battlefield_object_for_card(&e, 0, "ichor_wellspring");
        let hand_before = e.state.players[0].hand.len();
        cast_from_hand(
            &mut e,
            "shatter",
            ManaGift {
                r: 1,
                c: 1,
                ..ManaGift::default()
            },
            target_object(wellspring),
        );
        assert_eq!(e.state.objects[&wellspring].zone, Zone::Graveyard);
        assert_eq!(
            e.state.players[0].hand.len() - hand_before,
            1,
            "{suppressor:?}: the injected Shatter was cast, then the graveyard half drew one card"
        );
    }
}

#[test]
fn doorkeeper_thrull_stops_artifact_lands_but_not_other_lands() {
    for (seed, land, expected_power) in [
        (35_400_051, "plains", 2),
        (35_400_052, "goldmire_bridge", 0),
    ] {
        let mut e = engine(seed);
        inject_permanent_on_battlefield(&mut e, 0, "doorkeeper_thrull");
        let hellhound = inject_permanent_on_battlefield(&mut e, 0, "akoum_hellhound");
        inject_card_into_hand(&mut e, 0, land);
        let slot = hand_index_for_card(&e, 0, land);
        e.apply_scenario_command(0, &play_land(slot))
            .unwrap_or_else(|error| panic!("play {land}: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        battlefield_object_for_card(&e, 0, land);
        assert_eq!(
            e.characteristics(hellhound)
                .and_then(|characteristics| characteristics.power),
            Some(expected_power),
            "{land}: landfall triggers only for a nonartifact, noncreature land"
        );
    }
}

#[test]
fn doorkeeper_thrull_entering_is_itself_covered() {
    for (seed, suppressor, expected) in [
        (35_400_061, "grizzly_bears", 1),
        (35_400_062, "doorkeeper_thrull", 0),
    ] {
        let mut e = engine(seed);
        inject_permanent_on_battlefield(&mut e, 0, "soul_warden");
        let life_before = e.state.players[0].life;
        let mana = if suppressor == "grizzly_bears" {
            ManaGift {
                g: 1,
                c: 1,
                ..ManaGift::default()
            }
        } else {
            ManaGift {
                w: 1,
                c: 1,
                ..ManaGift::default()
            }
        };
        cast_from_hand(&mut e, suppressor, mana, vec![]);
        battlefield_object_for_card(&e, 0, suppressor);
        assert_eq!(
            e.state.players[0].life - life_before,
            expected,
            "{suppressor}: a creature entering with the suppressor is covered by it"
        );
    }
}
