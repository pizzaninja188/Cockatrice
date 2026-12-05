//! Actual-card scenarios for the queue-v101 "uncounterable red" cohort: Heated Debate,
//! Inescapable Blaze, Tears of Valakut, Volcanic Fallout and Lightning Mare.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 113.6g: an ability that says a spell can't be countered functions on the stack; CR 701.6a:
//! a spell that can't be countered is not moved from the stack by a countering effect, and the
//! counterspell still resolves. CR 115.1a/601.2c choose targets as the spell is cast. CR 120.2/120.3
//! deal damage; CR 120.3a makes the damaged player lose that much life. CR 608.2b removes a spell whose
//! only target is illegal. CR 509.1b: a declared blocker must satisfy the attacker's restrictions,
//! and 105.2/202.2 read the blocker's current colour. CR 602.1/602.2 and 611.2a/613.4c govern the
//! printed activated pump.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::BlockPair;

struct Case {
    id: &'static str,
    /// The exact pool this cast spends; the biggest number of each colour is the printed pip.
    mana: ManaGift,
}

fn cases() -> [Case; 4] {
    [
        Case {
            id: "heated_debate",
            // {2}{R}: four mana value, one red pip.
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
        },
        Case {
            id: "inescapable_blaze",
            // {4}{R}{R}: six mana value, two red pips.
            mana: ManaGift {
                r: 2,
                c: 4,
                ..Default::default()
            },
        },
        Case {
            id: "tears_of_valakut",
            // {1}{R}: two mana value, one red pip.
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        },
        Case {
            id: "volcanic_fallout",
            // {1}{R}{R}: three mana value, two red pips.
            mana: ManaGift {
                r: 2,
                c: 1,
                ..Default::default()
            },
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[card]),
        deck_with("mountain", &[]),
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

fn cast_named(
    e: &mut GameEngine,
    player: i32,
    card: &str,
    mana: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) -> u32 {
    inject_card_into_hand(e, player as usize, card);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    e.state.stack.last().expect("cast spell on stack").id
}

fn cast_sweep(e: &mut GameEngine, case: &Case) {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "{}: the exact printed cost is spent from the pool",
        case.id
    );
}

/// Resolve the pending Counterspell alone and return nothing; the caller then asserts the spell's
/// own effect. CR 113.6g/701.6a: the counterspell resolves but does not move an uncounterable spell
/// off the stack.
///
/// The load-bearing observation is taken *between* the two resolutions: after the counterspell has
/// left the stack the spell must still be a stack object. A spell that was actually countered also
/// ends in its owner's graveyard, so "it is in the graveyard at the end" cannot tell the two cases
/// apart; "it was still on the stack when the counterspell had already resolved" can.
fn resolve_counter_attempt(e: &mut GameEngine, spell: u32, card: &str) {
    e.apply_scenario_command(0, &pass()).expect("pass priority");
    let counterspell = cast_named(
        e,
        1,
        "counterspell",
        ManaGift {
            u: 2,
            ..Default::default()
        },
        target_object(spell),
    );
    // One full two-player round resolves exactly the top object, the counterspell.
    pass_both_players(e);
    assert!(
        !e.state.stack.iter().any(|item| item.id == counterspell),
        "{card}: the counterspell has resolved"
    );
    assert!(
        e.state.players[1]
            .graveyard
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "counterspell"),
        "{card}: the counterspell is in its owner's graveyard"
    );
    assert_eq!(
        e.state.objects[&counterspell].zone,
        Zone::Graveyard,
        "{card}: the counterspell left the stack"
    );
    assert!(
        e.state.stack.iter().any(|item| item.id == spell),
        "{card}: an uncounterable spell is still on the stack after the counterspell resolved \
         (CR 113.6g/701.6a), so it was not countered"
    );
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Stack,
        "{card}: the spell object is still in the stack zone"
    );
    // Now let the surviving spell resolve so the caller can assert its printed payload.
    resolve_entire_stack_two_player(e);
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|oid| e.state.objects[oid].card_id == card),
        "{card}: the resolved spell finishes in its owner's graveyard"
    );
    assert!(e.state.stack.is_empty(), "{card}: the stack is empty");
}

#[test]
fn q101_uncounterable_red_canary_heated_debate_damages_a_planeswalker_through_a_counter() {
    // Simplest canary: one target, one damage number, plus the shared static. A planeswalker target
    // distinguishes the printed Creature|Planeswalker leg from a plain creature-only bolt, and the
    // counter attempt distinguishes the static from an ordinary spell.
    let mut e = engine(101_010_001, "heated_debate");
    let walker = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    // Direct injection bypasses the entry replacement that materializes printed loyalty, so a
    // walker with no counters would be binned by CR 704.5i and the leg would pass without the spell.
    // Five loyalty, not three: at three, a wrong amount of three or five would also leave zero and
    // the assertion could not distinguish the printed four from either neighbour.
    e.state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(tricerules_cards::CounterKind::Loyalty, 5);
    assert_eq!(
        e.state
            .objects
            .get(&walker)
            .expect("planeswalker")
            .counter_count(tricerules_cards::CounterKind::Loyalty),
        5,
        "the walker holds five loyalty before the cast"
    );
    let spell = cast_named(
        &mut e,
        0,
        "heated_debate",
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
        target_object(walker),
    );
    resolve_counter_attempt(&mut e, spell, "heated_debate");
    assert_eq!(
        e.state
            .objects
            .get(&walker)
            .expect("planeswalker")
            .counter_count(tricerules_cards::CounterKind::Loyalty),
        1,
        "Heated Debate deals exactly its printed four to a five-loyalty walker (CR 306.8)"
    );
    assert!(
        e.state.players[1].battlefield.contains(&walker),
        "a walker left at loyalty 1 stays on the battlefield"
    );

    // CR 704.5i: the same printed four is lethal to a walker set to exactly four loyalty.
    let mut lethal = engine(101_010_004, "heated_debate");
    let doomed = inject_permanent_on_battlefield(&mut lethal, 1, "jace_beleren");
    lethal
        .state
        .objects
        .get_mut(&doomed)
        .expect("planeswalker")
        .set_counter(tricerules_cards::CounterKind::Loyalty, 4);
    let second = cast_named(
        &mut lethal,
        0,
        "heated_debate",
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
        target_object(doomed),
    );
    resolve_counter_attempt(&mut lethal, second, "heated_debate");
    assert!(
        lethal.state.players[1].graveyard.contains(&doomed),
        "loyalty 0 sends the planeswalker to the graveyard (CR 704.5i)"
    );
}

#[test]
fn q101_uncounterable_red_canary_hardest_lightning_mare_keeps_three_printed_abilities() {
    // The hardest member of the family prints three independent entries, and the third is an
    // activated ability with a printed cost. Mudbrawler Raiders is the shipped analogue for the
    // colour-declared blocking restriction, so the same assertion shape applies with Blue here.
    let mut e = engine(101_010_002, "lightning_mare");
    let source = move_ready_to_battlefield(&mut e, 0, "lightning_mare");
    assert_eq!(e.effective_power(source), Some(3), "printed power");
    assert_eq!(e.effective_toughness(source), Some(1), "printed toughness");

    // The spell-side static is on the face even though this card is a creature: it functions on
    // the stack (CR 113.6g).
    let definition = tricerules_cards::registry::global()
        .get("lightning_mare")
        .expect("lightning_mare");
    let face = definition.primary_face();
    assert_eq!(
        face.static_abilities.len(),
        2,
        "the printed uncounterable static and the printed blocking restriction, and no third static"
    );
    assert_eq!(face.activated_abilities.len(), 1, "one printed pump");
    assert_eq!(
        face.static_abilities[0].definition,
        tricerules_cards::primitives::StaticAbilityDef::SpellCannotBeCountered,
        "the first static is the uncounterable entry"
    );
    assert_eq!(
        face.activated_abilities[0].costs,
        [tricerules_cards::AbilityCost::Mana(
            tricerules_cards::ManaCost::parse("{1}{R}").expect("printed cost")
        )],
        "the printed pump cost is {{1}}{{R}}"
    );

    // A blue blocker is rejected and a nonblue blocker is legal: the restriction names a colour,
    // not "any creature" and not the wrong colour. Coral Merfolk is a {1}{U} creature, so its
    // printed colour is blue (CR 105.2/202.2).
    let blue_blocker = inject_creature_on_battlefield(&mut e, 1, "coral_merfolk");
    let colourless_blocker = inject_creature_on_battlefield(&mut e, 1, "ornithopter");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("declare attackers");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == source && pair.blocker_id == blue_blocker),
        "a blue blocker is forbidden against Lightning Mare"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == source && pair.blocker_id == colourless_blocker),
        "a nonblue blocker is legal against Lightning Mare"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: source,
                blocker_id: blue_blocker,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden blue block"
    );

    // Pay the printed pump and require exactly the printed +1/+0. This runs in a fresh game
    // because the attack above moved priority to the defending player.
    let mut pumped = engine(101_010_003, "lightning_mare");
    let pumped_source = move_ready_to_battlefield(&mut pumped, 0, "lightning_mare");
    // Both the before and after values are literals: reading `before` from the engine and expecting
    // `before + 1` would pass for any printed power.
    assert_eq!(
        pumped.effective_power(pumped_source),
        Some(3),
        "printed power"
    );
    give_mana(
        &mut pumped,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let command = activate_ability_for(&pumped, pumped_source, 0, vec![]);
    pumped
        .apply_scenario_command(0, &command)
        .expect("activate the printed pump");
    pass_both_players(&mut pumped);
    assert_eq!(
        pumped.effective_power(pumped_source),
        Some(4),
        "the printed pump adds exactly one power"
    );
    assert_eq!(
        pumped.effective_toughness(pumped_source),
        Some(1),
        "the printed pump adds no toughness"
    );
    let pool = pumped.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.red, pool.colorless),
        (0, 0),
        "the printed {{1}}{{R}} cost is spent"
    );
}

#[test]
fn q101_uncounterable_red_members_deal_their_printed_damage_through_a_counter() {
    // Every spell member is exercised through the same counter attempt, then its printed payload is
    // asserted from printed Oracle data.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(101_011_000 + index as u64, case.id);
        let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
        let flying = inject_creature_with_stats(&mut e, 1, "storm_crow", 7, 7);
        let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 7, 7);
        let targets = match case.id {
            "heated_debate" => target_object(victim),
            "inescapable_blaze" => target_object(victim),
            "tears_of_valakut" => target_object(flying),
            _ => vec![],
        };
        let spell = cast_named(&mut e, 0, case.id, case.mana, targets);
        let own_life = e.state.players[0].life;
        let their_life = e.state.players[1].life;
        resolve_counter_attempt(&mut e, spell, case.id);
        match case.id {
            "heated_debate" => assert_eq!(
                e.state.objects[&victim].damage, 4,
                "Heated Debate deals its printed four (CR 120.3)"
            ),
            "inescapable_blaze" => {
                assert_eq!(
                    e.state.objects[&victim].damage, 6,
                    "Inescapable Blaze deals its printed six"
                );
                assert_eq!(
                    e.state.players[0].life, own_life,
                    "Inescapable Blaze does not touch its caster's life"
                );
                assert_eq!(
                    e.state.players[1].life, their_life,
                    "Inescapable Blaze does not touch the opponent's life"
                );
            }
            "tears_of_valakut" => assert_eq!(
                e.state.objects[&flying].damage, 5,
                "Tears of Valakut deals its printed five"
            ),
            "volcanic_fallout" => {
                assert_eq!(
                    e.state.objects[&victim].damage, 2,
                    "Volcanic Fallout deals its printed two to each creature"
                );
                assert_eq!(
                    e.state.objects[&own].damage, 2,
                    "Volcanic Fallout also damages the caster's own creatures"
                );
                assert_eq!(
                    e.state.players[0].life,
                    own_life - 2,
                    "Volcanic Fallout makes each player lose the printed two"
                );
                assert_eq!(
                    e.state.players[1].life,
                    their_life - 2,
                    "Volcanic Fallout damages the opponent too"
                );
            }
            other => panic!("unhandled cohort member {other}"),
        }
    }
}

#[test]
fn q101_uncounterable_red_blaze_can_hit_a_player_and_debate_cannot() {
    // The three payload kinds are distinguishable: any target accepts a player, a
    // creature-or-planeswalker spell does not.
    let mut e = engine(101_012_001, "inescapable_blaze");
    let spell = cast_named(
        &mut e,
        0,
        "inescapable_blaze",
        ManaGift {
            r: 2,
            c: 4,
            ..Default::default()
        },
        target_player(1),
    );
    let life = e.state.players[1].life;
    resolve_counter_attempt(&mut e, spell, "inescapable_blaze");
    assert_eq!(
        e.state.players[1].life,
        life - 6,
        "Inescapable Blaze burns the targeted player for its printed six"
    );

    let mut rejected = engine(101_012_002, "heated_debate");
    inject_card_into_hand(&mut rejected, 0, "heated_debate");
    let hand_before = rejected.state.players[0].hand.len();
    give_mana(
        &mut rejected,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&rejected, 0, "heated_debate");
    assert!(
        rejected
            .apply_scenario_command(0, &cast_spell(slot, target_player(1)))
            .is_err(),
        "Heated Debate cannot target a player"
    );
    assert_eq!(
        rejected.state.players[0].hand.len(),
        hand_before,
        "the rejected cast spends no card"
    );
    assert_eq!(
        {
            let p = rejected.state.players[0].mana_pool.unrestricted();
            (p.white, p.blue, p.black, p.red, p.green, p.colorless)
        },
        (0, 0, 0, 1, 0, 2),
        "the rejected cast spends no mana"
    );
}

#[test]
fn q101_uncounterable_red_tears_rejects_a_nonflying_creature() {
    // The printed flying filter (CR 702.9) is load-bearing: the same spell on a ground creature must
    // be rejected at targeting time and must not spend the card or the mana.
    let mut e = engine(101_012_101, "tears_of_valakut");
    let ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    inject_card_into_hand(&mut e, 0, "tears_of_valakut");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "tears_of_valakut");
    let hand_before = e.state.players[0].hand.len();
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(ground)))
            .is_err(),
        "Tears of Valakut requires a flying target"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the rejected cast spends no card"
    );
    assert_eq!(
        e.state.objects[&ground].damage, 0,
        "the rejected cast deals no damage"
    );
}

#[test]
fn q101_uncounterable_red_stale_target_still_costs_the_printed_mana() {
    // CR 608.2b: a spell whose only target is gone does nothing, but the cost was already paid and
    // the card still goes to the graveyard.
    let mut e = engine(101_013_001, "heated_debate");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
    inject_card_into_hand(&mut e, 0, "heated_debate");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "heated_debate");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(victim)))
        .expect("cast Heated Debate");
    assert_eq!(
        {
            let p = e.state.players[0].mana_pool.unrestricted();
            (p.red, p.colorless)
        },
        (0, 0),
        "the printed cost is paid at cast"
    );
    // Remove the only target before resolution. The helper bumps `zone_change_generation`, so the
    // spell's target receipt goes stale; a bare splices-and-push would leave the receipt current and
    // both the fizzle branch and a no-op damage write would satisfy the damage assertion.
    move_permanent_to_graveyard(&mut e, 1, victim);
    // A second, live creature proves the fizzle is target-specific: a spell that resolves without
    // being able to write damage would leave this one untouched too, but a replaced-target bug that
    // redirected the only-target spell at any legal creature would hit it.
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
    let batch = pass_both_players_with_batch(&mut e);
    assert!(
        batch.events.iter().any(|event| matches!(
            &event.ev,
            Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(log))
                if log.text.contains("Heated Debate") && log.text.contains("fizzles (no legal targets)")
        )),
        "Heated Debate must fizzle rather than resolve: {:?}",
        batch.events
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bystander].damage, 0,
        "a fizzled spell never retargets itself at another creature (CR 608.2b)"
    );
    assert_eq!(
        e.state.objects[&victim].damage, 0,
        "a spell with only an illegal target deals no damage (CR 608.2b)"
    );
    assert!(e.state.stack.is_empty(), "the fizzled spell left the stack");
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "heated_debate"),
        "the spell still goes to the graveyard"
    );
}

#[test]
fn q101_uncounterable_red_sweep_hits_every_creature_and_both_players() {
    // Volcanic Fallout's own two-verb payload, asserted from printed data rather than from any
    // single branch.
    let case = &cases()[3];
    let mut e = engine(101_014_001, case.id);
    let own_big = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 7, 7);
    let their_big = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 7, 7);
    let their_tiny = inject_creature_with_stats(&mut e, 1, "savannah_lions", 1, 1);
    cast_sweep(&mut e, case);
    let spell = e.state.stack.last().expect("spell on stack").id;
    resolve_counter_attempt(&mut e, spell, case.id);
    assert_eq!(e.state.objects[&own_big].damage, 2, "own creature");
    assert_eq!(e.state.objects[&their_big].damage, 2, "opponent creature");
    assert_eq!(
        e.state.objects[&their_tiny].zone,
        Zone::Graveyard,
        "lethal damage is a state-based action (CR 704.5g)"
    );
    assert_eq!(e.state.players[0].life, 18, "each player loses two");
    assert_eq!(e.state.players[1].life, 18);
}
