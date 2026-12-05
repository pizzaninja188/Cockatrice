//! Actual-card scenarios for the queue-v97 controller-wide one-shot pump cohort: Plated Onslaught,
//! Claws Out, Rally the Peasants, Violent Outburst and Overwhelm.
//!
//! Every card prints "Creatures you control get +N/+M until end of turn" as its payload and differs
//! only in the printed rider (two affinity classes, flashback, cascade, convoke) and in the pump
//! values. Expectations are printed Oracle values or Comprehensive Rules citations.
//!
//! CR 611.2a / 613.4c: the layer-7c modification applies to the creatures the resolving spell's
//! controller controls and ends at cleanup (CR 514.2). CR 702.41a: affinity reduces only generic
//! mana. CR 702.34a-b: flashback is an alternative cost and exiles the card. CR 702.85a: cascade
//! resolves before the spell. CR 702.51a: convoke taps creatures to pay.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand};

struct Case {
    id: &'static str,
    /// Printed generic mana, as the number of creatures the convoke cast taps. Zero for every
    /// member without convoke.
    convoke_generic: u32,
    /// Coloured-and-remaining mana the plain cast pays from the pool.
    mana: ManaGift,
    power: i32,
    toughness: i32,
    /// Printed mana value, which no alternative cost changes.
    mana_value: u32,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "plated_onslaught",
            convoke_generic: 0,
            // {3}{W}{W} reduced by two artifacts to {1}{W}{W}.
            mana: ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 1,
            mana_value: 5,
        },
        Case {
            id: "claws_out",
            convoke_generic: 0,
            // {3}{W}{W} reduced by two Cats to {1}{W}{W}.
            mana: ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            mana_value: 5,
        },
        Case {
            id: "rally_the_peasants",
            convoke_generic: 0,
            // {2}{W}
            mana: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            power: 2,
            toughness: 0,
            mana_value: 3,
        },
        Case {
            id: "violent_outburst",
            convoke_generic: 0,
            // {1}{R}{G}
            mana: ManaGift {
                r: 1,
                g: 1,
                c: 1,
                ..Default::default()
            },
            power: 1,
            toughness: 0,
            mana_value: 3,
        },
        Case {
            id: "overwhelm",
            // {5}{G}{G}: three creatures convoke three generic, leaving {2}{G}{G}.
            convoke_generic: 3,
            mana: ManaGift {
                g: 2,
                c: 2,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            mana_value: 7,
        },
    ]
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", &[deck_card, "grizzly_bears"]),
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

/// Cast `case.id` from hand for its printed (rider-reduced) cost, tapping `convoked` creatures for
/// a convoke payment when the card prints convoke.
fn cast_case(e: &mut GameEngine, case: &Case, convoked: &[u32]) {
    give_mana(e, 0, gift(&case.mana));
    let hand = hand_index_for_card(e, 0, case.id);
    let payment = rv1::PaymentSelection {
        waterbend: vec![],
        source: Some(object_ref(e, e.state.players[0].hand[hand])),
        expected_state_revision: e.state.command_index,
        convoke: convoked
            .iter()
            .map(|&oid| rv1::ObjectPaymentContribution {
                object: Some(object_ref(e, oid)),
                kind: rv1::ObjectPaymentKind::Generic as i32,
            })
            .collect(),
        mana: Some(rv1::PaymentMana {
            w: case.mana.w,
            u: case.mana.u,
            b: case.mana.b,
            r: case.mana.r,
            g: case.mana.g,
            c: case.mana.c,
        }),
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Normal as i32,
                source: Some(hand_cast_source(hand)),
                payment: Some(payment),
                ..Default::default()
            })),
        },
    )
    .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
}

#[test]
fn q97_team_pump_canary_simplest_plated_onslaught_pumps_only_its_controllers_creatures() {
    // Plated Onslaught is the simplest member: one affinity class, no other rider. The sharpest
    // observable is scope: a widened "all creatures" pump would also pump the opponent's Bear.
    let case = cases()
        .into_iter()
        .find(|case| case.id == "plated_onslaught")
        .expect("family member");
    let mut e = engine(97_020_000, case.id);
    // Two artifacts pay for two generic.
    inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    let mine = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, case.id);
    cast_case(&mut e, &case, &[]);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(mine), e.effective_toughness(mine)),
        (Some(4), Some(3)),
        "printed +2/+1 on the caster's creature"
    );
    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(2), Some(2)),
        "the opponent's creature is untouched"
    );
}

#[test]
fn q97_team_pump_canary_hardest_overwhelm_convokes_and_pumps_for_three() {
    // Overwhelm is the hardest member: convoke, the largest pump and the largest cost. Three
    // creatures pay {3} of the {5}, so {2}{G}{G} must still come from the pool.
    let case = cases()
        .into_iter()
        .find(|case| case.id == "overwhelm")
        .expect("family member");
    let mut e = engine(97_021_000, case.id);
    let mine = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let mut convoked = Vec::new();
    for _ in 0..case.convoke_generic {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    inject_card_into_hand(&mut e, 0, case.id);
    cast_case(&mut e, &case, &convoked);
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the remaining {{2}}{{G}}{{G}} was paid exactly"
    );
    for oid in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "convoke tapped the creature it used"
        );
    }
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(mine), e.effective_toughness(mine)),
        (Some(5), Some(5)),
        "printed +3/+3 on the caster's creature"
    );
    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(2), Some(2)),
        "the opponent's creature is untouched"
    );
}

#[test]
fn q97_team_pump_every_member_pumps_by_its_printed_values() {
    // Each member's pump amount is distinct except the two affinity cards, so a shared wrong value
    // cannot pass. The convoke member gets its own tapped creatures.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(97_022_000 + index as u64, case.id);
        if case.id == "plated_onslaught" {
            inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
            inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
        }
        if case.id == "claws_out" {
            inject_permanent_on_battlefield(&mut e, 0, "canyon_wildcat");
            inject_permanent_on_battlefield(&mut e, 0, "canyon_wildcat");
        }
        let mine = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let mut convoked = Vec::new();
        for _ in 0..case.convoke_generic {
            convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
        }
        inject_card_into_hand(&mut e, 0, case.id);
        cast_case(&mut e, &case, &convoked);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        resolve_declining_offers(&mut e);
        assert_eq!(
            (e.effective_power(mine), e.effective_toughness(mine)),
            (
                Some((2 + case.power) as u32),
                Some((2 + case.toughness) as u32)
            ),
            "{}: the printed pump values",
            case.id
        );
    }
}

#[test]
fn q97_team_pump_affinity_members_reduce_only_generic_mana_and_keep_their_mana_value() {
    // CR 702.41a: affinity cannot reach the coloured pips. Paying exactly {1}{W}{W} for a {3}{W}{W}
    // spell proves both that the two generic were removed and that the two white were not, and
    // CR 202.3 keeps the printed mana value at 5.
    for case in cases()
        .into_iter()
        .filter(|case| matches!(case.id, "plated_onslaught" | "claws_out"))
    {
        let mut e = engine(97_023_000, case.id);
        let counting = if case.id == "plated_onslaught" {
            "bone_saw"
        } else {
            "canyon_wildcat"
        };
        for _ in 0..2 {
            inject_permanent_on_battlefield(&mut e, 0, counting);
        }
        inject_card_into_hand(&mut e, 0, case.id);
        cast_case(&mut e, &case, &[]);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exactly the reduced total was required",
            case.id
        );
        let on_stack = e.state.stack.last().expect("the cast spell");
        assert_eq!(
            e.characteristics(on_stack.id).map(|c| c.mana_value),
            Some(case.mana_value),
            "{}: the printed mana value is unchanged by the reduction",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
    }
}

#[test]
fn q97_team_pump_affinity_members_count_only_their_printed_class() {
    // The counting class is a real restriction, not "any permanent you control". This is the test
    // that fails if `permanent_types: [Artifact]` / `required_subtypes: ["Cat"]` is widened to the
    // unfiltered permanent kind: the widened predicate counts four permanents instead of two, so the
    // generic demand falls two lower than the exact gift below covers and the cast is REJECTED as
    // unpayable (verified by mutation: widening the predicate fails this test at the cast).
    struct Counting {
        id: &'static str,
        counting: &'static str,
        /// Same shape as the counting permanent but *outside* the printed class, so a widened
        /// predicate counts it and the exact pool assertion fails.
        displaced: &'static str,
    }
    let cases = [
        Counting {
            id: "plated_onslaught",
            counting: "bone_saw",
            displaced: "canyon_wildcat",
        },
        Counting {
            id: "claws_out",
            counting: "canyon_wildcat",
            displaced: "bone_saw",
        },
    ];
    for (index, spec) in cases.into_iter().enumerate() {
        let case = super::q97_batch_b::cases()
            .into_iter()
            .find(|case| case.id == spec.id)
            .expect("family member");
        let mut e = engine(97_027_000 + index as u64, spec.id);
        // Two counting permanents and two displaced decoys. A widened predicate would reduce by
        // four, so the cast would be two generic short and the exact pool assertion would fail.
        for _ in 0..2 {
            inject_permanent_on_battlefield(&mut e, 0, spec.counting);
        }
        for _ in 0..2 {
            inject_permanent_on_battlefield(&mut e, 0, spec.displaced);
        }
        inject_card_into_hand(&mut e, 0, spec.id);
        cast_case(&mut e, &case, &[]);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: only the two {} reduced the cost, not the two {}",
            spec.id,
            spec.counting,
            spec.displaced
        );
        resolve_entire_stack_two_player(&mut e);
    }
}

#[test]
fn q97_team_pump_affinity_members_ignore_opponents_permanents() {
    // Two of the counting class on the caster's side plus five on the opponent's. A controller-blind
    // filter would reduce by the full {3}{W}{W} generic, so the {1}{W}{W} below is what proves the
    // count stopped at the caster's two.
    for case in cases()
        .into_iter()
        .filter(|case| matches!(case.id, "plated_onslaught" | "claws_out"))
    {
        let mut e = engine(97_024_000, case.id);
        let counting = if case.id == "plated_onslaught" {
            "bone_saw"
        } else {
            "canyon_wildcat"
        };
        for _ in 0..2 {
            inject_permanent_on_battlefield(&mut e, 0, counting);
        }
        for _ in 0..5 {
            inject_permanent_on_battlefield(&mut e, 1, counting);
        }
        inject_card_into_hand(&mut e, 0, case.id);
        cast_case(&mut e, &case, &[]);
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: only the caster's two permanents reduced the cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
    }
}

#[test]
fn q97_team_pump_rally_the_peasants_flashbacks_and_keeps_its_printed_mana_value() {
    // CR 702.34a: the graveyard alternative cost is the printed {2}{R}; CR 702.34b exiles the card.
    let case = cases()
        .into_iter()
        .find(|case| case.id == "rally_the_peasants")
        .expect("family member");
    let mut e = engine(97_025_000, case.id);
    let mine = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let spell = inject_card_into_hand(&mut e, 0, case.id);
    let graveyard = move_to_graveyard(&mut e, 0, spell);
    let generation = e.state.zone_change_generation[&graveyard];
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &flashback_cast(graveyard, generation))
        .expect("flashback cast");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the printed {{2}}{{R}} flashback cost"
    );
    let on_stack = e.state.stack.last().expect("the flashback spell");
    assert_eq!(
        e.characteristics(on_stack.id).map(|c| c.mana_value),
        Some(case.mana_value),
        "the printed mana value is unchanged by the alternative cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&graveyard].zone,
        Zone::Exile,
        "CR 702.34b: the flashed-back card is exiled"
    );
    assert_eq!(
        e.effective_power(mine),
        Some(4),
        "the flashback cast still pumps for the printed +2/+0"
    );
}

#[test]
fn q97_team_pump_leaves_opponent_zones_and_life_untouched() {
    // Privacy and scope for the whole cohort. Without this a defect that milled the opponent, drained
    // life, or exiled from their library during the cast would pass every other test in the family.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(97_028_000 + index as u64, case.id);
        if case.id == "plated_onslaught" {
            inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
            inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
        }
        if case.id == "claws_out" {
            inject_permanent_on_battlefield(&mut e, 0, "canyon_wildcat");
            inject_permanent_on_battlefield(&mut e, 0, "canyon_wildcat");
        }
        let mut convoked = Vec::new();
        for _ in 0..case.convoke_generic {
            convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
        }
        let opponent = (
            e.state.players[1].hand.len(),
            e.state.players[1].library.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[1].exile.len(),
            e.state.players[1].life,
        );
        inject_card_into_hand(&mut e, 0, case.id);
        cast_case(&mut e, &case, &convoked);
        resolve_declining_offers(&mut e);
        assert_eq!(
            (
                e.state.players[1].hand.len(),
                e.state.players[1].library.len(),
                e.state.players[1].graveyard.len(),
                e.state.players[1].exile.len(),
                e.state.players[1].life,
            ),
            opponent,
            "{}: the opponent's hand, library, graveyard, exile and life are unchanged",
            case.id
        );
    }
}

#[test]
fn q97_team_pump_violent_outburst_cascades_into_a_cheaper_spell() {
    // CR 702.85a: cascade exiles through the first nonland cheaper than the printed mana value 3 and
    // offers it. The library is stacked so the offer is deterministic.
    let case = cases()
        .into_iter()
        .find(|case| case.id == "violent_outburst")
        .expect("family member");
    let mut e = engine(97_026_000, case.id);
    let mine = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    // The printed mana value is what cascade compares against; the payload assertion below is the
    // observable for that. The library is stacked so the offer is deterministic, and the offer is
    // declined by the shared resolver (a declined cascade goes to the bottom in random order, so the
    // final library state is not a cascade observable and is not asserted).
    put_on_top_of_library(&mut e, 0, "accelerate");
    put_on_top_of_library(&mut e, 0, "opt");
    inject_card_into_hand(&mut e, 0, case.id);
    cast_case(&mut e, &case, &[]);
    // CR 702.85a: cascade is a cast trigger that sits above the spell. Assert the trigger's
    // identity and its printed-mana-value payload, not merely that the cast added a stack object.
    let spell = e
        .state
        .stack
        .iter()
        .find(|item| item.card_id == case.id)
        .expect("Violent Outburst on the stack")
        .id;
    let cascade = e
        .state
        .stack
        .iter()
        .find(|item| item.ability_text.as_deref() == Some("Cascade"))
        .unwrap_or_else(|| {
            panic!(
                "cascade must trigger on cast; stack holds {:?}",
                e.state
                    .stack
                    .iter()
                    .map(|item| (item.card_id.clone(), item.ability_text.clone()))
                    .collect::<Vec<_>>()
            )
        });
    assert_eq!(
        cascade.source_permanent_id,
        Some(spell),
        "the cascade trigger belongs to the cast spell"
    );
    assert_eq!(
        cascade
            .triggered_ability
            .as_ref()
            .expect("a trigger carries its definition")
            .effect,
        [tricerules_cards::primitives::SpellEffectKind::Cascade {
            source_mana_value: case.mana_value
        }],
        "cascade compares against the printed mana value 3, not the total cost paid"
    );
    resolve_declining_offers(&mut e);
    assert_eq!(
        e.effective_power(mine),
        Some(3),
        "the pump resolved for the printed +1/+0"
    );
}

/// Resolve the stack, declining every optional offer (cascade's SpecialCast included).
fn resolve_declining_offers(e: &mut GameEngine) {
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
                ),
            )
            .expect("decline the optional offer");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        pass_both_players(e);
    }
    panic!("the stack did not resolve");
}

fn put_on_top_of_library(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

fn move_to_graveyard(e: &mut GameEngine, player: usize, object: u32) -> u32 {
    e.state.players[player].hand.retain(|oid| *oid != object);
    e.state.players[player].graveyard.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
    object
}

fn flashback_cast(spell: u32, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: vec![],
            ..Default::default()
        })),
    }
}
