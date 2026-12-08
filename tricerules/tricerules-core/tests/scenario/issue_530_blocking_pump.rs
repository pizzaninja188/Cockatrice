//! Issue #530 — "Blocking creatures get +X/+Y until end of turn." instants: Piety, Hold the Line
//! and Rally, authored as untargeted creature scopes with the blocking combat role.
//!
//! CR 509.1g / 506.4: a creature is a blocking creature from its declaration until it is removed
//! from combat (here by regeneration, CR 701.19a) or the combat phase ends. CR 611.2c: the set of
//! creatures the resolving pump affects is fixed as it resolves, so creatures that stopped blocking
//! first, or block only later, are outside it. CR 613.4c applies the pump in layer 7c and CR 514.2
//! ends it at cleanup. No Scryfall rulings exist for these cards.
use super::helpers::*;
use tricerules_core::{TurnStep, Zone};

struct Case {
    id: &'static str,
    mana: ManaGift,
    pump: (u32, u32),
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "piety",
            mana: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            pump: (0, 3),
        },
        Case {
            id: "hold_the_line",
            mana: ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
            pump: (7, 7),
        },
        Case {
            id: "rally",
            mana: ManaGift {
                w: 2,
                ..Default::default()
            },
            pump: (1, 1),
        },
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .expect("one of the #530 cards")
}

fn engine(seed: u64) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("swamp", &[]), deck_with("plains", &[])]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn to_declare_attackers(engine: &mut GameEngine) {
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    pass_priority_round(engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
}

fn to_declare_blockers(engine: &mut GameEngine) {
    pass_priority_round(engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareBlockers);
}

fn stats(engine: &GameEngine, oid: u32) -> (Option<u32>, Option<u32>) {
    (engine.effective_power(oid), engine.effective_toughness(oid))
}

fn pumped(case: &Case) -> (Option<u32>, Option<u32>) {
    (Some(2 + case.pump.0), Some(2 + case.pump.1))
}

const BEARS: (Option<u32>, Option<u32>) = (Some(2), Some(2));

/// The defending player casts `case` with exactly its printed cost and keeps priority.
fn cast_by_defender(engine: &mut GameEngine, case: &Case) {
    inject_card_into_hand(engine, 1, case.id);
    give_mana(engine, 1, case.mana);
    let slot = hand_index_for_card(engine, 1, case.id);
    engine
        .apply_scenario_command(1, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    let pool = engine.state.players[1].mana_pool.unrestricted();
    assert_eq!(
        (pool.white, pool.colorless),
        (0, 0),
        "{}: the printed cost is paid exactly",
        case.id
    );
}

fn advance_to_next_turn(engine: &mut GameEngine) {
    let starting_turn = engine.state.turn;
    for _ in 0..30 {
        let (actor, command) = match engine.state.cleanup_discard_player {
            Some(player) => {
                let player_index = engine.state.player_idx(player).expect("cleanup player");
                let excess = engine.state.players[player_index].hand.len() - 7;
                (player, discard_cleanup_batch((0..excess as u32).collect()))
            }
            None => (engine.state.priority_player_id(), pass()),
        };
        engine
            .apply_scenario_command(actor, &command)
            .expect("pass through the end of the turn");
        if engine.state.turn > starting_turn {
            return;
        }
    }
    panic!("game did not reach the next turn");
}

/// Only creatures blocking as the spell resolves get the printed bonus: not the attackers (blocked
/// or unblocked), not the defender's nonblocking creature and not the attacker's bystander. The
/// bonus lasts through combat and ends at cleanup.
#[test]
fn issue_530_cards_pump_only_blocking_creatures_until_end_of_turn() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut engine = engine(530_000 + index as u64);
        let blocked = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let unblocked = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let bystander = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        let nonblocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        to_declare_attackers(&mut engine);
        engine
            .apply_scenario_command(0, &declare_attackers(vec![blocked, unblocked]))
            .expect("declare two attackers");
        to_declare_blockers(&mut engine);
        engine
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: blocked,
                    blocker_id: blocker,
                }]),
            )
            .expect("block one attacker");
        engine
            .apply_scenario_command(0, &pass())
            .expect("active player passes after blocks");

        cast_by_defender(&mut engine, &case);
        resolve_entire_stack_two_player(&mut engine);

        assert_eq!(
            stats(&engine, blocker),
            pumped(&case),
            "{}: blocker",
            case.id
        );
        for (label, oid) in [
            ("blocked attacker", blocked),
            ("unblocked attacker", unblocked),
            ("attacking player's bystander", bystander),
            ("defending player's nonblocker", nonblocker),
        ] {
            assert_eq!(stats(&engine, oid), BEARS, "{}: {label}", case.id);
        }

        advance_to_next_turn(&mut engine);
        assert_eq!(
            engine.state.objects[&blocker].zone,
            Zone::Battlefield,
            "{}: the pumped blocker survives the 2/2 attacker",
            case.id
        );
        assert_eq!(
            stats(&engine, blocker),
            BEARS,
            "{}: the bonus ends at cleanup",
            case.id
        );
    }
}

/// CR 506.4 / 701.19a / 611.2c: a blocker that regenerates in response is removed from combat, so
/// it is no longer blocking when the spell resolves and is not pumped; a blocker still in combat is.
#[test]
fn issue_530_creature_that_stops_blocking_before_resolution_is_not_pumped() {
    let case = case("rally");
    let mut engine = engine(530_100);
    let first = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let regenerated = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine
        .state
        .objects
        .get_mut(&regenerated)
        .expect("regenerating blocker")
        .regeneration_shields = 1;
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![first, second]))
        .expect("declare two attackers");
    to_declare_blockers(&mut engine);
    engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![
                BlockPair {
                    attacker_id: first,
                    blocker_id: regenerated,
                },
                BlockPair {
                    attacker_id: second,
                    blocker_id: blocker,
                },
            ]),
        )
        .expect("block both attackers");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active player passes after blocks");

    cast_by_defender(&mut engine, &case);
    engine
        .apply_scenario_command(1, &pass())
        .expect("defender passes with Rally on the stack");
    inject_card_into_hand(&mut engine, 0, "murder");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder = hand_index_for_card(&engine, 0, "murder");
    engine
        .apply_scenario_command(0, &cast_spell(murder, target_object(regenerated)))
        .expect("respond with Murder on the shielded blocker");
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.stack.len(), 1, "Murder resolved; Rally waits");

    let object = &engine.state.objects[&regenerated];
    assert_eq!(object.zone, Zone::Battlefield, "regenerated, not destroyed");
    assert!(object.tapped, "regeneration taps it");
    let combat = engine.state.combat.as_ref().expect("combat continues");
    assert!(
        !combat.is_blocking(regenerated),
        "regeneration removes the blocker from combat"
    );
    assert!(combat.is_blocking(blocker));

    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        stats(&engine, regenerated),
        BEARS,
        "a creature that stopped blocking before resolution is outside the set"
    );
    assert_eq!(
        stats(&engine, blocker),
        pumped(&case),
        "the remaining blocker"
    );
}

/// CR 611.2c: cast after attackers but before blocks, the spell affects no creature, and creatures
/// that block afterwards do not join the already-fixed set.
#[test]
fn issue_530_cast_before_blocks_does_not_pump_later_blockers() {
    let case = case("hold_the_line");
    let mut engine = engine(530_200);
    let attacker = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active player passes after attacks");

    cast_by_defender(&mut engine, &case);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        stats(&engine, attacker),
        BEARS,
        "an attacker is not blocking"
    );
    assert_eq!(stats(&engine, blocker), BEARS, "nothing is blocking yet");

    to_declare_blockers(&mut engine);
    engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("block after the spell resolved");
    assert_eq!(
        stats(&engine, blocker),
        BEARS,
        "a one-shot effect does not acquire creatures that block later"
    );
}
