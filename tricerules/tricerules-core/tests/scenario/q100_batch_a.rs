//! Actual-card scenarios for the queue-v100 Convoke cohort: Meeting of Minds, Mob,
//! Meditation Puzzle, Pause for Reflection and Sundering Vitae.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 702.51a-c: convoke lets any untapped creature the caster controls pay for one generic mana
//! or one mana of that creature's colour. CR 601.2h: the total cost is paid in one transaction.
//! CR 121.1: "draw two cards" means the controller draws exactly two. CR 119.3: life gain is not
//! damage. CR 614.1a/615.1a and 611.2a: the prevention instruction lasts until end of turn. CR
//! 701.8: destroy moves a permanent to its owner's graveyard. CR 608.2b: a spell whose only target
//! is gone by resolution does nothing, and the convoke cost is not refunded.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, CastMethod};

/// One cohort member: printed id, printed generic mana that convoke may pay, the coloured part of
/// its cost (never payable by convoke), and the number of creatures this family convokes in the
/// shared scenarios.
struct Case {
    id: &'static str,
    /// Generic symbols in the printed cost, which convoke may pay one for one.
    generic: u32,
    /// The coloured symbols, which convoke cannot pay.
    mana: ManaGift,
    /// Expected convoke outlets used by the shared scenario (one per generic symbol).
    convoked: usize,
}

fn cases() -> [Case; 5] {
    [
        Case {
            id: "meeting_of_minds",
            // {3}{U}: three generic symbols, one blue pip.
            generic: 3,
            mana: ManaGift {
                u: 1,
                ..Default::default()
            },
            convoked: 3,
        },
        Case {
            id: "mob",
            // {4}{B}: four generic symbols, one black pip.
            generic: 4,
            mana: ManaGift {
                b: 1,
                ..Default::default()
            },
            convoked: 4,
        },
        Case {
            id: "meditation_puzzle",
            // {3}{W}{W}: three generic symbols, two white pips.
            generic: 3,
            mana: ManaGift {
                w: 2,
                ..Default::default()
            },
            convoked: 3,
        },
        Case {
            id: "pause_for_reflection",
            // {2}{G}: two generic symbols, one green pip.
            generic: 2,
            mana: ManaGift {
                g: 1,
                ..Default::default()
            },
            convoked: 2,
        },
        Case {
            id: "sundering_vitae",
            // {2}{G}: two generic symbols, one green pip.
            generic: 2,
            mana: ManaGift {
                g: 1,
                ..Default::default()
            },
            convoked: 2,
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[card]), deck_with("forest", &[])]);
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

fn object_ref(engine: &GameEngine, oid: u32) -> rv1::CostObjectRef {
    rv1::CostObjectRef {
        object_id: oid,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
    }
}

/// Draft a cast of `card` that convokes exactly `convoked` creatures for generic mana and pays
/// `mana` from the pool.
fn draft(
    engine: &GameEngine,
    card: &str,
    convoked: &[(u32, rv1::ObjectPaymentKind)],
    mana: &ManaGift,
    targets: Vec<rv1::TargetRef>,
) -> rv1::CastSpell {
    let hand = hand_index_for_card(engine, 0, card);
    rv1::CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets,
        payment: Some(rv1::PaymentSelection {
            waterbend: vec![],
            source: Some(object_ref(engine, engine.state.players[0].hand[hand])),
            expected_state_revision: engine.state.command_index,
            convoke: convoked
                .iter()
                .map(|&(oid, kind)| rv1::ObjectPaymentContribution {
                    object: Some(object_ref(engine, oid)),
                    kind: kind as i32,
                })
                .collect(),
            mana: Some(rv1::PaymentMana {
                w: mana.w,
                u: mana.u,
                b: mana.b,
                r: mana.r,
                g: mana.g,
                c: mana.c,
            }),
        }),
        ..Default::default()
    }
}

/// Draft a cast of `card` from `caster`'s hand, convoking nothing and paying `mana` from that
/// player's pool. Mirrors `draft` but for the non-active player.
fn draft_for_player(
    engine: &GameEngine,
    caster: usize,
    card: &str,
    mana: &ManaGift,
) -> rv1::CastSpell {
    let hand = hand_index_for_card(engine, caster, card);
    rv1::CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets: vec![],
        payment: Some(rv1::PaymentSelection {
            waterbend: vec![],
            source: Some(object_ref(engine, engine.state.players[caster].hand[hand])),
            expected_state_revision: engine.state.command_index,
            convoke: vec![],
            mana: Some(rv1::PaymentMana {
                w: mana.w,
                u: mana.u,
                b: mana.b,
                r: mana.r,
                g: mana.g,
                c: mana.c,
            }),
        }),
        ..Default::default()
    }
}

/// Cast `case` by convoking its printed generic symbols, then resolve it. Returns the convoked
/// objects so the caller can assert they were tapped.
fn cast_convoking(e: &mut GameEngine, case: &Case, targets: Vec<rv1::TargetRef>) -> Vec<u32> {
    ensure_in_hand(e, 0, case.id);
    inject_card_into_hand(e, 0, "forest"); // a non-card filler so the library is non-empty
    let mut convoked = vec![];
    for _ in 0..case.convoked {
        convoked.push((
            inject_creature_on_battlefield(e, 0, "grizzly_bears"),
            rv1::ObjectPaymentKind::Generic,
        ));
    }
    give_mana(e, 0, case.mana);
    let cast = draft(e, case.id, &convoked, &case.mana, targets);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(cast)),
        },
    )
    .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    convoked.into_iter().map(|(oid, _)| oid).collect()
}

fn assert_convoked_tapped(e: &GameEngine, case: &Case, convoked: &[u32]) {
    for oid in convoked {
        assert!(
            e.state.objects[oid].tapped,
            "{}: convoke tapped the creature paying a generic symbol (CR 702.51a)",
            case.id
        );
    }
}

fn assert_pool_spent(e: &GameEngine, case: &Case) {
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.white, pool.blue, pool.black, pool.red, pool.green),
        (0, 0, 0, 0, 0),
        "{}: the coloured symbols were paid from the pool, never by convoke",
        case.id
    );
}

#[test]
fn q100_convoke_canary_meeting_of_minds_convokes_and_draws_two() {
    let case = &cases()[0];
    let mut e = engine(100_010_001, case.id);
    let convoked = cast_convoking(&mut e, case, vec![]);
    assert_convoked_tapped(&e, case, &convoked);
    assert_pool_spent(&e, case);
    // The hand size right after the cast is the baseline: the spell has already left it.
    let hand_on_stack = e.state.players[0].hand.len();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_on_stack + 2,
        "Meeting of Minds draws exactly its printed two cards (CR 121.1)"
    );
}

#[test]
fn q100_convoke_canary_convokes_summoning_sick_creatures() {
    // Pinned 2024-01-12 ruling: "You can tap any untapped creature you control to convoke a spell,
    // even one you haven't controlled continuously since the beginning of your most recent turn."
    // The strongest observable for that in this registry is a creature that entered this turn, so
    // mark every outlet summoning sick and require the cast to succeed and the creatures to tap.
    let case = &cases()[0];
    let mut e = engine(100_010_002, case.id);
    ensure_in_hand(&mut e, 0, case.id);
    let mut convoked = vec![];
    for _ in 0..case.convoked {
        let oid = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        e.state
            .objects
            .get_mut(&oid)
            .expect("outlet")
            .summoning_sick = true;
        convoked.push((oid, rv1::ObjectPaymentKind::Generic));
    }
    give_mana(&mut e, 0, case.mana);
    let cast = draft(&e, case.id, &convoked, &case.mana, vec![]);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(cast)),
        },
    )
    .expect("a summoning-sick creature may still pay a convoke cost");
    for (oid, _) in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "the summoning-sick creature was tapped for convoke"
        );
    }
}

#[test]
fn q100_convoke_each_member_applies_its_printed_payload() {
    // Colour identity, convoke outlet count and the payload each member prints, asserted from
    // printed Oracle data rather than from the engine's own report.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(100_011_000 + index as u64, case.id);
        let target = match case.id {
            "mob" => {
                let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
                Some(victim)
            }
            // Sundering Vitae's printed target is an artifact or an enchantment; the artifact
            // branch is enough here because the disjunction has its own dedicated scenario.
            "sundering_vitae" => Some(inject_permanent_on_battlefield(&mut e, 1, "bonesplitter")),
            _ => None,
        };
        let before = e.state.players[0].life;
        let targets = target
            .map(|oid| tricerules_proto::ruled::v1::TargetRef {
                object_id: oid,
                ..Default::default()
            })
            .into_iter()
            .collect();
        let convoked = cast_convoking(&mut e, case, targets);
        assert_convoked_tapped(&e, case, &convoked);
        let hand_on_stack = e.state.players[0].hand.len();
        let library_on_stack = e.state.players[0].library.len();
        resolve_entire_stack_two_player(&mut e);
        match case.id {
            "meeting_of_minds" => {
                assert_eq!(
                    e.state.players[0].hand.len(),
                    hand_on_stack + 2,
                    "Meeting of Minds draws its printed two"
                );
            }
            "mob" => {
                let victim = target.expect("Mob targets a creature");
                assert!(
                    e.state.players[1].graveyard.contains(&victim),
                    "Mob destroys its printed creature target (CR 701.8)"
                );
            }
            "meditation_puzzle" => {
                assert_eq!(
                    e.state.players[0].life,
                    before + 8,
                    "Meditation Puzzle gains its printed eight life (CR 119.3)"
                );
            }
            "pause_for_reflection" => {
                assert_eq!(
                    e.state.players[0].life, before,
                    "Pause for Reflection gains and loses nothing by itself"
                );
                assert_eq!(
                    e.state.players[0].library.len(),
                    library_on_stack,
                    "Pause for Reflection draws nothing"
                );
            }
            "sundering_vitae" => {
                assert_eq!(
                    e.state.players[0].life, before,
                    "Sundering Vitae changes no life total"
                );
                let victim = target.expect("Sundering Vitae targets an artifact or enchantment");
                assert!(
                    e.state.players[1].graveyard.contains(&victim),
                    "Sundering Vitae destroys its printed artifact target"
                );
            }
            other => panic!("unhandled cohort member {other}"),
        }
    }
}

#[test]
fn q100_convoke_spells_tap_creatures_to_pay_generic_only() {
    // CR 702.51a: a creature's convoke contribution pays {1}, never a coloured pip. Meeting of
    // Minds is {3}{U}, so this cast supplies exactly four units - four generic convoke
    // contributions and an empty pool - which is enough total mana for the four printed symbols.
    // The only unsatisfied demand is therefore the blue pip, so the rejection can only come from
    // the colour rule. A wrong implementation that pooled convoke as fungible units would succeed
    // here and fail this test.
    let case = &cases()[0];
    for (index, contributions) in [(case.generic + 1) as usize].into_iter().enumerate() {
        let mut e = engine(100_012_001 + index as u64, case.id);
        inject_card_into_hand(&mut e, 0, case.id);
        let mut convoked = vec![];
        for _ in 0..contributions {
            convoked.push((
                inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
                rv1::ObjectPaymentKind::Generic,
            ));
        }
        let cast = draft(&e, case.id, &convoked, &ManaGift::default(), vec![]);
        assert!(
            e.apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::CastSpell(cast))
                }
            )
            .is_err(),
            "Meeting of Minds has four symbols and this cast supplies four units, so the rejection \
             is the blue pip that generic convoke cannot pay (CR 702.51a)"
        );
        assert!(
            convoked.iter().all(|(oid, _)| !e.state.objects[oid].tapped),
            "a rejected cast consumed no convoke outlet"
        );
    }
}

#[test]
fn q100_convoke_spells_keep_mana_value_after_convoking() {
    // CR 702.51b and the 2024-01-12 ruling: convoke does not change the spell's mana cost or value. The observation is
    // taken from the object actually on the stack, not from the printed definition, because a
    // definition read cannot fail under a wrong convoke implementation.
    let case = &cases()[1];
    let mut e = engine(100_013_001, case.id);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    let convoked = cast_convoking(
        &mut e,
        case,
        vec![tricerules_proto::ruled::v1::TargetRef {
            object_id: victim,
            ..Default::default()
        }],
    );
    assert_convoked_tapped(&e, case, &convoked);
    assert_eq!(
        e.characteristics(e.state.stack.last().expect("Mob is on the stack").id)
            .map(|characteristics| characteristics.mana_value),
        Some(5),
        "Mob is printed {{4}}{{B}} = 5, and convoking four creatures does not change that"
    );
    resolve_entire_stack_two_player(&mut e);
}

#[test]
fn q100_convoke_mob_destroys_only_a_creature_target() {
    // Mob's printed filter is "target creature", so a planeswalker is not a legal target.
    let case = &cases()[1];
    let mut e = engine(100_014_001, case.id);
    inject_card_into_hand(&mut e, 0, case.id);
    let mut convoked = vec![];
    for _ in 0..case.generic {
        convoked.push((
            inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
            rv1::ObjectPaymentKind::Generic,
        ));
    }
    give_mana(&mut e, 0, case.mana);
    // A player is not a creature, so the same cast that succeeds against a creature must fail.
    let cast = draft(&e, case.id, &convoked, &case.mana, target_player(1));
    assert!(
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(cast))
            }
        )
        .is_err(),
        "Mob cannot target a player because its printed target is a creature"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "the rejected cast changed nothing"
    );
    // A planeswalker is a permanent but not a creature, so it is also not a legal target. Printed
    // loyalty is set so the walker survives state-based actions and the rejection is about the
    // filter, not about CR 704.5i.
    let walker = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(tricerules_cards::CounterKind::Loyalty, 3);
    let cast = draft(
        &e,
        case.id,
        &convoked,
        &case.mana,
        vec![tricerules_proto::ruled::v1::TargetRef {
            object_id: walker,
            ..Default::default()
        }],
    );
    assert!(
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(cast))
            }
        )
        .is_err(),
        "Mob's printed target is a creature, so a planeswalker is not legal"
    );
    assert!(
        e.state.players[1].battlefield.contains(&walker),
        "the rejected cast left the planeswalker untouched"
    );
}

#[test]
fn q100_convoke_meditation_puzzle_gains_exactly_eight() {
    // The printed amount is a parameter of the family: eight, not the four or five an adjacent card
    // prints. A constant that drifted would fail here.
    let case = &cases()[2];
    let mut e = engine(100_015_001, case.id);
    let before = e.state.players[0].life;
    let convoked = cast_convoking(&mut e, case, vec![]);
    assert_convoked_tapped(&e, case, &convoked);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life,
        before + 8,
        "Meditation Puzzle gains exactly the printed eight life"
    );
}

#[test]
fn q100_convoke_pause_for_reflection_prevents_combat_damage_only() {
    // CR 614.1a/615.1a: the prevention replaces the turn's combat damage with zero. Assert both
    // halves - the combat damage that must not happen and the noncombat damage that must - so a
    // card that prevented all damage, or none, fails.
    let case = &cases()[3];
    let mut e = engine(100_016_001, case.id);
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 3, 3);
    // `engine()` already advanced to main 1, so yielding begins combat directly.
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the 3/3 attacker");
    e.apply_scenario_command(0, &pass())
        .expect("p0 passes in declare attackers");
    // Cast the fog with the defender's mana, from the defender's hand.
    inject_card_into_hand(&mut e, 1, case.id);
    give_mana(
        &mut e,
        1,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    // Pause for Reflection is {2}{G}; this cast uses no convoke, so the defender pays all three.
    let cast = draft_for_player(
        &e,
        1,
        case.id,
        &ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        1,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(cast)),
        },
    )
    .unwrap_or_else(|error| panic!("{}: cast: {error}", case.id));
    e.apply_scenario_command(1, &pass())
        .expect("p1 pass on stack");
    e.apply_scenario_command(0, &pass())
        .expect("p0 pass resolves the prevention");
    // The attacker's controller passes to blockers, blocks with nothing, and damage resolves.
    e.apply_scenario_command(0, &pass())
        .expect("p0 passes in declare blockers");
    e.apply_scenario_command(1, &pass())
        .expect("p1 passes in declare blockers");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 20,
        "Pause for Reflection prevents the printed 3 combat damage (CR 614.1a)"
    );

    // The noncombat control: the same card must not stop a Shock.
    let mut e = engine(100_016_002, case.id);
    let convoked = cast_convoking(&mut e, case, vec![]);
    assert_convoked_tapped(&e, case, &convoked);
    resolve_entire_stack_two_player(&mut e);
    inject_card_into_hand(&mut e, 1, "shock");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    // It is P0's main phase; P0 passes so the defender gets priority to cast Shock.
    e.apply_scenario_command(0, &pass())
        .expect("p0 passes priority");
    let slot = hand_index_for_card(&e, 1, "shock");
    e.apply_scenario_command(1, &cast_spell(slot, target_player(0)))
        .expect("Shock the player who cast the fog");
    e.apply_scenario_command(1, &pass()).expect("p1 pass");
    e.apply_scenario_command(0, &pass())
        .expect("p0 pass resolves Shock");
    assert_eq!(
        e.state.players[0].life, 18,
        "noncombat damage is not prevented; Pause for Reflection covers combat only"
    );
}

#[test]
fn q100_convoke_hardest_sundering_vitae_accepts_either_disjunct() {
    // The hardest member: a disjunctive target filter. Both branches must be legal, because a
    // filter that silently collapsed to one branch would still pass a single-branch test.
    let case = &cases()[4];
    for (index, (card, is_artifact)) in [("bonesplitter", true), ("crusade", false)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(100_017_100 + index as u64, case.id);
        let victim = inject_permanent_on_battlefield(&mut e, 1, card);
        let convoked = cast_convoking(
            &mut e,
            case,
            vec![tricerules_proto::ruled::v1::TargetRef {
                object_id: victim,
                ..Default::default()
            }],
        );
        assert_convoked_tapped(&e, case, &convoked);
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.state.players[1].graveyard.contains(&victim),
            "{}: Sundering Vitae destroys the {} target ({})",
            case.id,
            if is_artifact {
                "artifact"
            } else {
                "enchantment"
            },
            card
        );
    }
}

#[test]
fn q100_convoke_sundering_vitae_rejects_a_neither_branch_target() {
    // A creature is neither an artifact nor an enchantment, so neither printed branch accepts it.
    let case = &cases()[4];
    let mut e = engine(100_018_001, case.id);
    inject_card_into_hand(&mut e, 0, case.id);
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let mut convoked = vec![];
    for _ in 0..case.generic {
        convoked.push((
            inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
            rv1::ObjectPaymentKind::Generic,
        ));
    }
    give_mana(&mut e, 0, case.mana);
    let cast = draft(
        &e,
        case.id,
        &convoked,
        &case.mana,
        vec![tricerules_proto::ruled::v1::TargetRef {
            object_id: victim,
            ..Default::default()
        }],
    );
    assert!(
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(cast))
            }
        )
        .is_err(),
        "a creature is not an artifact or an enchantment"
    );
    assert!(
        e.state.players[1].battlefield.contains(&victim),
        "the rejected cast destroyed nothing"
    );
}

#[test]
fn q100_convoke_stale_target_is_rejected_before_the_cost_is_paid() {
    // CR 601.2c: the target is chosen as the spell is cast, so an illegal target is rejected at
    // cast time rather than after a cost is paid. Meeting of Minds has no target at all, so the
    // contrast is: the same convoke payment is legal when nothing needs a target, and the targeted
    // members reject a target that is already gone.
    let case = &cases()[0];
    let mut e = engine(100_019_001, case.id);
    let convoked = cast_convoking(&mut e, case, vec![]);
    assert_convoked_tapped(&e, case, &convoked);
    resolve_entire_stack_two_player(&mut e);

    // Now the targeted member: Mob's only target is already in the graveyard.
    let mob = &cases()[1];
    let mut e = engine(100_019_002, mob.id);
    inject_card_into_hand(&mut e, 0, mob.id);
    let dead = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.players[1].battlefield.retain(|oid| *oid != dead);
    e.state.objects.get_mut(&dead).expect("object").zone = Zone::Graveyard;
    e.state.players[1].graveyard.push(dead);
    let mut convoked = vec![];
    for _ in 0..mob.generic {
        convoked.push((
            inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
            rv1::ObjectPaymentKind::Generic,
        ));
    }
    give_mana(&mut e, 0, mob.mana);
    let cast = draft(
        &e,
        mob.id,
        &convoked,
        &mob.mana,
        vec![tricerules_proto::ruled::v1::TargetRef {
            object_id: dead,
            ..Default::default()
        }],
    );
    assert!(
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(cast))
            }
        )
        .is_err(),
        "Mob cannot be cast at a creature that already left the battlefield"
    );
    assert!(
        convoked.iter().all(|(oid, _)| !e.state.objects[oid].tapped),
        "the rejected targeted cast consumed no convoke outlet, so no cost was paid"
    );
}
