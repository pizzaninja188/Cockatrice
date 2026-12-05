//! Actual-card scenarios for the queue-v98 "deals N damage to any target" rider cohort: Puncture
//! Blast, Reality Hemorrhage and Stoke the Flames.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 115.4: a spell that says "any target" may target a creature, a player or a battle; the family
//! scenarios exercise the creature and player legs. CR 702.80a: damage a wither source deals to a
//! creature is dealt as that many -1/-1 counters instead of marked damage, while damage to a player
//! is ordinary life loss (CR 120.3a). CR 702.114a: a devoid object is colorless in every zone, though its
//! coloured mana symbols still count for colour identity (CR 903.4). CR 702.51a-c: convoke taps
//! creatures to pay generic mana or one mana of a matching colour, after the total cost is
//! calculated, and never changes the spell's mana value.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand};

/// One cohort member: printed id and the printed damage amount.
struct Case {
    id: &'static str,
    /// Printed damage. The amount is a parameter of one typed `DamageTarget` effect.
    amount: u32,
    /// Printed mana value, which no rider changes.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "puncture_blast",
            // {2}{R}; Puncture Blast deals 3 damage to any target.
            amount: 3,
            mana_value: 3,
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
        },
        Case {
            id: "reality_hemorrhage",
            // {1}{R}; Reality Hemorrhage deals 2 damage to any target.
            amount: 2,
            mana_value: 2,
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        },
        Case {
            id: "stoke_the_flames",
            // {2}{R}{R}; Stoke the Flames deals 4 damage to any target.
            amount: 4,
            mana_value: 4,
            mana: ManaGift {
                r: 2,
                c: 2,
                ..Default::default()
            },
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

/// CR 601.2h: an object payment contribution names the physical object by id and generation.
fn object_ref(engine: &GameEngine, oid: u32) -> tricerules_proto::ruled::v1::CostObjectRef {
    tricerules_proto::ruled::v1::CostObjectRef {
        object_id: oid,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
    }
}

/// Cast `id` from hand for its printed cost at `targets` and resolve the whole stack.
fn cast_and_resolve(
    e: &mut GameEngine,
    case: &Case,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
}

/// Draft a cast of `id` that pays with explicit convoke creatures and an explicit pool.
fn draft_convoke(
    e: &GameEngine,
    card: &str,
    convoked: &[u32],
    mana: tricerules_proto::ruled::v1::PaymentMana,
) -> RuledCommand {
    let hand = hand_index_for_card(e, 0, card);
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand)),
            payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
                waterbend: vec![],
                source: Some(object_ref(e, e.state.players[0].hand[hand])),
                expected_state_revision: e.state.command_index,
                convoke: convoked
                    .iter()
                    .map(
                        |&oid| tricerules_proto::ruled::v1::ObjectPaymentContribution {
                            object: Some(object_ref(e, oid)),
                            kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                        },
                    )
                    .collect(),
                mana: Some(mana),
            }),
            ..Default::default()
        })),
    }
}

#[test]
fn q98_any_target_damage_canary_puncture_blast_wither_places_minus_counters() {
    // Puncture Blast is the family canary and its printed ruling is the reason: it is the only
    // instant or sorcery spell with wither, so the resolving *spell* must be the wither source.
    // An 8/8 is used so the creature survives 3 damage-as-counters and the counters are readable.
    let case = &cases()[0];
    let mut e = engine(98_010_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, target_object(target));
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cost",
        case.id
    );
    assert_eq!(
        e.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
        3,
        "CR 702.80a: 3 damage from a wither source is 3 -1/-1 counters"
    );
    assert_eq!(
        e.state.objects[&target].damage, 0,
        "CR 702.80a: wither deals no marked damage"
    );
    assert_eq!(
        e.effective_power(target),
        Some(5),
        "the 8/8 is a 5/5 after three -1/-1 counters"
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "5 toughness remains, so the creature survives"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "the creature's controller loses no life"
    );
}

#[test]
fn q98_any_target_damage_canary_hardest_stoke_the_flames_convokes_for_generic_only() {
    // Stoke the Flames is the hardest member: {2}{R}{R} where only the two generic can be convoked.
    // Two creatures pay the generic, the pool pays the two red pips, and the printed mana value
    // stays 4. A parser that let convoke pay coloured mana would accept one creature plus more red,
    // so the assertion is that two creatures were tapped *and* two red were spent.
    let case = &cases()[2];
    let mut e = engine(98_020_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
    inject_card_into_hand(&mut e, 0, case.id);
    let convoked = vec![
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
    ];
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            ..Default::default()
        },
    );
    let mut cast = draft_convoke(
        &e,
        case.id,
        &convoked,
        tricerules_proto::ruled::v1::PaymentMana {
            r: 2,
            ..Default::default()
        },
    );
    if let Some(Cmd::CastSpell(spell)) = cast.cmd.as_mut() {
        spell.targets = target_object(target);
    }
    e.apply_scenario_command(0, &cast)
        .expect("Stoke the Flames pays two generic with convoke and two red from the pool");
    assert_eq!(
        e.characteristics(e.state.stack.last().expect("on stack").id)
            .map(|c| c.mana_value),
        Some(case.mana_value),
        "CR 702.51c: convoke does not change the printed mana value"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "two red were spent exactly");
    for oid in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "CR 702.51a: the convoking creature is tapped"
        );
    }
    assert_eq!(
        e.state.objects[&target].damage, 4,
        "the printed 4 damage is marked, not converted: Stoke the Flames has no wither"
    );
    assert_eq!(
        e.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne),
        0,
        "a non-wither spell places no -1/-1 counters"
    );
}

#[test]
fn q98_any_target_damage_stoke_the_flames_convokes_a_summoning_sick_creature() {
    // CR 702.51b: "You can tap any untapped creature you control to convoke a spell, even one you
    // haven't controlled continuously since the beginning of your most recent turn." Summoning
    // sickness is not a restriction on convoking, and a summoning-sick creature can be convoked.
    let case = &cases()[2];
    let mut e = engine(98_022_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    inject_card_into_hand(&mut e, 0, case.id);
    let fresh = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&fresh)
        .expect("fresh")
        .summoning_sick = true;
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    let mut cast = draft_convoke(
        &e,
        case.id,
        &[fresh],
        tricerules_proto::ruled::v1::PaymentMana {
            r: 2,
            c: 1,
            ..Default::default()
        },
    );
    if let Some(Cmd::CastSpell(spell)) = cast.cmd.as_mut() {
        spell.targets = target_object(target);
    }
    e.apply_scenario_command(0, &cast)
        .expect("a summoning-sick creature still convokes one generic unit");
    assert!(
        e.state.objects[&fresh].tapped,
        "the summoning-sick creature was tapped for convoke"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 4,
        "the printed 4 damage resolved"
    );
}

#[test]
fn q98_any_target_damage_stoke_the_flames_convokes_a_blocker_in_combat() {
    // CR 702.51b: "Tapping an untapped creature that's attacking or blocking to convoke a spell
    // won't cause that creature to stop attacking or blocking." Stoke the Flames is an instant, so
    // the *defender* can cast it in their declare-blockers step and convoke the blocking creature
    // they control. Convoke pays only creatures you control, so the caster is the blocker's owner.
    let case = &cases()[2];
    let decks = Some(vec![
        deck_with("forest", &["grizzly_bears"]),
        deck_with("mountain", &[case.id]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        98_023_000,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender reaches declare blockers");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the blocker");
    // Still in the declare-blockers step: hand priority to the defender, who casts the instant and
    // convokes the untapped blocking creature they control.
    if e.state.priority_player_id() != 1 {
        e.apply_scenario_command(0, &pass())
            .expect("active player passes priority to the defender");
    }
    inject_card_into_hand(&mut e, 1, case.id);
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 1, case.id);
    // `hand_cast_source` names an index into the casting player's own hand, and the command is
    // submitted by player 1, so the index is player-relative. The payment source must name the same
    // physical card.
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand)),
            targets: target_object(blocker),
            payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
                waterbend: vec![],
                source: Some(object_ref(&e, e.state.players[1].hand[hand])),
                expected_state_revision: e.state.command_index,
                convoke: vec![tricerules_proto::ruled::v1::ObjectPaymentContribution {
                    object: Some(object_ref(&e, blocker)),
                    kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                }],
                mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                    r: 2,
                    c: 1,
                    ..Default::default()
                }),
            }),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(1, &cast)
        .expect("convoke the blocking creature while casting in combat");
    assert!(
        e.state.objects[&blocker].tapped,
        "the blocker was tapped for convoke"
    );
    let combat = e.state.combat.as_ref().expect("combat state");
    assert!(
        combat
            .blockers
            .get(&attacker)
            .is_some_and(|b| b.contains(&blocker)),
        "CR 702.51b: convoking the blocker did not remove it from combat"
    );
}

#[test]
fn q98_any_target_damage_stoke_the_flames_cannot_convoke_its_red_pips() {
    // CR 702.51b: convoke pays {1} or one mana of the creature's colour. Two green creatures cannot
    // pay the two red pips of {2}{R}{R}, so a pool holding only two colourless mana must be
    // rejected: the red requirement is real and is not satisfied by convoke.
    let case = &cases()[2];
    let mut e = engine(98_021_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
    inject_card_into_hand(&mut e, 0, case.id);
    let convoked = vec![
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
        inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"),
    ];
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    let mut cast = draft_convoke(
        &e,
        case.id,
        &convoked,
        tricerules_proto::ruled::v1::PaymentMana {
            c: 2,
            ..Default::default()
        },
    );
    if let Some(Cmd::CastSpell(spell)) = cast.cmd.as_mut() {
        spell.targets = target_object(target);
    }
    assert!(
        e.apply_scenario_command(0, &cast).is_err(),
        "CR 702.51b: generic convoke and colorless mana cannot pay the two red pips"
    );
    assert!(
        e.state.stack.is_empty(),
        "the rejected cast put nothing on the stack"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 2),
        "the rejected cast spent nothing"
    );
    for oid in &convoked {
        assert!(
            !e.state.objects[oid].tapped,
            "a rejected cast taps no convoke creature"
        );
    }
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the rejected card stayed in hand"
    );
    assert_eq!(e.state.objects[&target].damage, 0, "no damage was dealt");
}

#[test]
fn q98_any_target_damage_each_member_deals_its_printed_amount_to_a_player() {
    // CR 115.4: "any target" includes a player. Puncture Blast's ruling says its player leg "behaves
    // normally", so a wither spell must deal ordinary life loss and place no counter anywhere.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_030_000 + index as u64, case.id);
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        inject_card_into_hand(&mut e, 0, case.id);
        let life_before = e.state.players[1].life;
        cast_and_resolve(&mut e, &case, target_player(1));
        assert_eq!(
            e.state.players[1].life,
            life_before - case.amount as i32,
            "{}: the printed {} damage is life loss",
            case.id,
            case.amount
        );
        assert_eq!(
            e.state.objects[&bystander].damage, 0,
            "{}: only the chosen player was damaged",
            case.id
        );
        assert_eq!(
            e.state.objects[&bystander].counter_count(CounterKind::MinusOneMinusOne),
            0,
            "{}: no creature received a counter",
            case.id
        );
    }
}

#[test]
fn q98_any_target_damage_each_member_damages_a_creature_for_its_printed_amount() {
    // The non-wither members mark damage; the wither member converts it. Each expectation is the
    // printed number, and the wither member's is the same number of counters instead of marked
    // damage - which is what makes the family one payload with three riders rather than three
    // different effects.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_040_000 + index as u64, case.id);
        // Large enough that no member's damage destroys it, so the aftermath is readable.
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
        inject_card_into_hand(&mut e, 0, case.id);
        cast_and_resolve(&mut e, &case, target_object(target));
        let marked = e.state.objects[&target].damage;
        let counters = e.state.objects[&target].counter_count(CounterKind::MinusOneMinusOne);
        if case.id == "puncture_blast" {
            assert_eq!(
                (marked, counters),
                (0, case.amount),
                "{}: wither converts all of it",
                case.id
            );
        } else {
            assert_eq!(
                (marked, counters),
                (case.amount, 0),
                "{}: no wither, so the damage is marked",
                case.id
            );
        }
        assert_eq!(
            e.state.objects[&target].zone,
            Zone::Battlefield,
            "{}: the 9/9 survives",
            case.id
        );
    }
}

#[test]
fn q98_any_target_damage_reality_hemorrhage_is_colorless_but_keeps_red_identity() {
    // CR 702.114a: a devoid object is colorless. CR 903.4: its coloured mana symbols still
    // make its colour identity red, which is why a Commander deck may not treat it as a colourless
    // card. The face is read from the registry, which is the authority for both.
    let definition = tricerules_cards::registry::global()
        .get("reality_hemorrhage")
        .expect("reality_hemorrhage definition");
    let face = definition.primary_face();
    assert!(
        face.colors().is_empty(),
        "CR 702.114a: devoid makes the face colorless in every zone"
    );
    assert_eq!(
        face.mana_cost.colors(),
        vec![tricerules_cards::Color::Red],
        "CR 903.4: the printed red pip still gives the card a red colour identity"
    );
    // Its sibling Stoke the Flames prints the same red pip and is *not* devoid, so the emptiness
    // above is the devoid CDA and not a parser artefact.
    let stoke = tricerules_cards::registry::global()
        .get("stoke_the_flames")
        .expect("stoke_the_flames definition")
        .primary_face()
        .colors();
    assert_eq!(
        stoke,
        vec![tricerules_cards::Color::Red],
        "a non-devoid red face keeps its red colour"
    );
    // And the devoid card still deals its printed damage: the CDA must not disturb the payload.
    let mut e = engine(98_050_000, "reality_hemorrhage");
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    inject_card_into_hand(&mut e, 0, "reality_hemorrhage");
    let case = &cases()[1];
    cast_and_resolve(&mut e, case, target_object(target));
    assert_eq!(
        e.state.objects[&target].damage, 2,
        "a colorless spell still deals its printed 2 damage"
    );
}

#[test]
fn q98_any_target_damage_leaves_opponent_zones_and_hand_untouched() {
    // Privacy and scope: a targeted creature spell must not touch the opponent's hand, library or
    // graveyard. Each member is cast at a creature, and the opponent's hidden zones are compared
    // before and after.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_060_000 + index as u64, case.id);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_before = e.state.players[1].hand.len();
        let library_before = e.state.players[1].library.len();
        let graveyard_before = e.state.players[1].graveyard.len();
        cast_and_resolve(&mut e, &case, target_object(target));
        assert_eq!(
            e.state.players[1].hand.len(),
            hand_before,
            "{}: the opponent's hand is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            library_before,
            "{}: the opponent's library is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].graveyard.len(),
            graveyard_before,
            "{}: the opponent's graveyard is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[0].graveyard.len(),
            1,
            "{}: the resolved spell itself went to its owner's graveyard",
            case.id
        );
        assert_eq!(e.state.stack.len(), 0, "{}: the stack is empty", case.id);
    }
}

#[test]
fn q98_any_target_damage_requires_a_target() {
    // CR 601.2c: a spell with a single target must have a legal target chosen as it is cast. Every
    // member says "any target", so casting one with no target must be rejected and must not spend
    // mana or move the card.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_070_000 + index as u64, case.id);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.mana));
        let slot = hand_index_for_card(&e, 0, case.id);
        let pool_before = pool(&e);
        let hand_before = e.state.players[0].hand.len();
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: a single-target spell cannot be cast with no target",
            case.id
        );
        assert_eq!(
            pool(&e),
            pool_before,
            "{}: the rejected cast spent nothing",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: the rejected card stayed in hand",
            case.id
        );
        assert!(
            e.state.stack.is_empty(),
            "{}: nothing reached the stack",
            case.id
        );
    }
}

#[test]
fn q98_any_target_damage_stale_target_removes_the_spell_before_resolution() {
    // CR 608.2b: if every target is illegal when the spell would resolve, the spell does not
    // resolve and none of its effects happen. Puncture Blast is used because its wither effect would
    // otherwise be visible as counters on a replacement creature.
    let case = &cases()[0];
    let mut e = engine(98_080_000, case.id);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let survivor = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast at the first creature");
    assert_eq!(e.state.stack.len(), 1, "the spell is on the stack");
    // Remove the only target before resolution.
    e.state.objects.get_mut(&target).expect("target").zone = Zone::Graveyard;
    e.state.players[1].battlefield.retain(|&oid| oid != target);
    // CR 400.7: a zone change gives the object a new identity, so the spell's stored generation is
    // now stale. This exercises the stale-identity path, not merely the zone recheck.
    *e.state.zone_change_generation.entry(target).or_insert(0) += 1;
    e.initial_response_batch();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&survivor].damage, 0,
        "CR 608.2b: no damage was dealt to any other creature"
    );
    assert_eq!(
        e.state.objects[&survivor].counter_count(CounterKind::MinusOneMinusOne),
        0,
        "CR 608.2b: no wither counters were placed"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "CR 608.2b: the spell did not resolve, so no player was damaged"
    );
    assert_eq!(
        e.state.players[0].graveyard.len(),
        1,
        "the spell went to the graveyard without resolving"
    );
}
