//! Actual-card scenarios for the queue-v149 protection-Aura cohort.
//!
//! Green Ward, Red Ward, Mask of Law and Grace, Shield of Duty and Reason, Holy Mantle and Spirit
//! Mantle each print one Aura with `AttachedModifier` protections and optionally a P/T pump.
//! Expectations are printed Oracle values. CR 303.4 (Aura attach and illegal-target fizzle),
//! 613.4c (attached P/T modifier) and 702.16a-c (protection: no targeting, damage, attachment or
//! blocking by the named quality) govern. The pinned 2013-01-24 Holy Mantle ruling requires
//! protection from creatures to stop creature-source targeting and damage; the pinned 2004-10-04
//! Mask ruling is about a text-changing effect that is not present in this cohort.
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::primitives::{ProtectionCardType, ProtectionQuality};
use tricerules_cards::Color;
use tricerules_core::{AttachmentRecipient, Zone};

use super::helpers::*;

struct Case {
    id: &'static str,
    mana: ManaGift,
    pump: (u32, u32),
    protections: &'static [ProtectionQuality],
}

const CREATURE_PROTECTION: ProtectionQuality =
    ProtectionQuality::CardType(ProtectionCardType::Creature);

const CASES: [Case; 6] = [
    Case {
        id: "green_ward",
        mana: mana(1, 0, 0, 0, 0, 0),
        pump: (0, 0),
        protections: &[ProtectionQuality::Color(Color::Green)],
    },
    Case {
        id: "red_ward",
        mana: mana(1, 0, 0, 0, 0, 0),
        pump: (0, 0),
        protections: &[ProtectionQuality::Color(Color::Red)],
    },
    Case {
        id: "mask_of_law_and_grace",
        mana: mana(1, 0, 0, 0, 0, 0),
        pump: (0, 0),
        protections: &[
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Red),
        ],
    },
    Case {
        id: "shield_of_duty_and_reason",
        mana: mana(1, 0, 0, 0, 0, 0),
        pump: (0, 0),
        protections: &[
            ProtectionQuality::Color(Color::Green),
            ProtectionQuality::Color(Color::Blue),
        ],
    },
    Case {
        id: "holy_mantle",
        mana: mana(2, 0, 0, 0, 0, 2),
        pump: (2, 2),
        protections: &[CREATURE_PROTECTION],
    },
    Case {
        id: "spirit_mantle",
        mana: mana(1, 0, 0, 0, 0, 1),
        pump: (1, 1),
        protections: &[CREATURE_PROTECTION],
    },
];

const fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("forest", &[]), deck_with("mountain", &[])]),
        true,
    )
    .unwrap();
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

fn cast_aura(e: &mut GameEngine, id: &str, target: u32, mana: ManaGift) -> u32 {
    give_mana(e, 0, mana);
    let _slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {id}: {error:?}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, id)
}

fn protected_target_spell(color: Color) -> (&'static str, ManaGift) {
    match color {
        Color::White => ("swords_to_plowshares", mana(1, 0, 0, 0, 0, 0)),
        Color::Blue => ("unsummon", mana(0, 1, 0, 0, 0, 0)),
        Color::Black => ("murder", mana(0, 0, 2, 0, 0, 1)),
        Color::Red => ("lightning_bolt", mana(0, 0, 0, 1, 0, 0)),
        Color::Green => ("giant_growth", mana(0, 0, 0, 0, 1, 0)),
    }
}

#[test]
fn q149_protection_aura_canary_simplest_green_ward_attaches_and_grants_green_protection() {
    let mut e = engine(149_030_001);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_aura(&mut e, "green_ward", creature, gift(&CASES[0].mana));
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(creature))
    );
    let c = e.characteristics(creature).expect("characteristics");
    assert_eq!(c.protections, [ProtectionQuality::Color(Color::Green)]);
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));

    inject_card_into_hand(&mut e, 0, "giant_growth");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    let slot = hand_index_for_card(&e, 0, "giant_growth");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(creature)))
            .is_err(),
        "a green spell cannot target the protected creature"
    );
    assert!(e.state.stack.is_empty());

    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(creature)))
        .expect("red is not protected");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
}

#[test]
fn q149_protection_aura_canary_hardest_holy_mantle_pumps_and_protects_from_creatures() {
    let mut e = engine(149_030_002);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_aura(&mut e, "holy_mantle", creature, gift(&CASES[4].mana));
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(creature))
    );
    let c = e.characteristics(creature).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)));
    assert_eq!(c.protections, [CREATURE_PROTECTION]);

    let pinger = inject_creature_on_battlefield(&mut e, 1, "prodigal_pyromancer");
    let command = activate_ability_for(&e, pinger, 0, target_object(creature));
    let before = format!("{:?}", e.state);
    e.apply_scenario_command(1, &command)
        .expect_err("a creature ability cannot target the protected creature");
    assert_eq!(format!("{:?}", e.state), before);

    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(creature)))
        .expect("a noncreature source is not protected from");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&creature].damage, 3);
}

#[test]
fn q149_protection_auras_all_attach_with_exact_printed_qualities_and_pump() {
    for (index, case) in CASES.iter().enumerate() {
        let mut e = engine(149_031_000 + index as u64);
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_aura(&mut e, case.id, creature, gift(&case.mana));
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(creature)),
            "{}: attached",
            case.id
        );
        let c = e.characteristics(creature).expect("characteristics");
        assert_eq!(
            c.protections, case.protections,
            "{}: exact protections",
            case.id
        );
        assert_eq!(
            (c.power, c.toughness),
            (Some(2 + case.pump.0), Some(2 + case.pump.1)),
            "{}: printed pump",
            case.id
        );
        assert_eq!(c.names, ["Grizzly Bears"], "{}", case.id);
    }
}

#[test]
fn q149_protection_auras_reject_each_protected_color_target() {
    for (index, case) in CASES.iter().enumerate() {
        for (offset, protection) in case.protections.iter().enumerate() {
            let ProtectionQuality::Color(color) = protection else {
                continue;
            };
            let mut e = engine(149_032_000 + (index * 10 + offset) as u64);
            let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
            cast_aura(&mut e, case.id, creature, gift(&case.mana));
            let (spell, mana) = protected_target_spell(*color);
            inject_card_into_hand(&mut e, 0, spell);
            give_mana(&mut e, 0, mana);
            let slot = hand_index_for_card(&e, 0, spell);
            assert!(
                e.apply_scenario_command(0, &cast_spell(slot, target_object(creature)))
                    .is_err(),
                "{}: {spell} of protected color {color:?} cannot target",
                case.id
            );
            assert!(e.state.stack.is_empty(), "{}", case.id);
            assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
        }
    }
}

#[test]
fn q149_protection_mantles_reject_creature_ability_targeting() {
    for case in &CASES[4..] {
        let mut e = engine(149_033_000 + case.pump.0 as u64);
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        cast_aura(&mut e, case.id, creature, gift(&case.mana));
        let pinger = inject_creature_on_battlefield(&mut e, 1, "prodigal_pyromancer");
        let command = activate_ability_for(&e, pinger, 0, target_object(creature));
        e.apply_scenario_command(1, &command)
            .expect_err("protection from creatures rejects a creature ability");
        assert_eq!(e.state.objects[&creature].damage, 0, "{}", case.id);
    }
}

#[test]
fn q149_protection_auras_stay_attached_when_the_quality_does_not_match_the_aura() {
    for case in &CASES {
        let mut e = engine(149_034_000 + case.pump.0 as u64);
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_aura(&mut e, case.id, creature, gift(&case.mana));
        e.apply_scenario_command(0, &pass()).expect("pass");
        e.apply_scenario_command(1, &pass()).expect("pass");
        assert_eq!(
            e.state.objects[&aura].zone,
            Zone::Battlefield,
            "{}: Aura stays",
            case.id
        );
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(creature)),
            "{}: still attached",
            case.id
        );
    }
}

#[test]
fn q149_protection_aura_rejects_a_noncreature_target_at_cast() {
    let mut e = engine(149_035_001);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    inject_card_into_hand(&mut e, 0, "green_ward");
    let slot = hand_index_for_card(&e, 0, "green_ward");
    let before = format!("{:?}", e.state);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(land)))
        .expect_err("Enchant creature cannot target a land");
    assert_eq!(format!("{:?}", e.state), before);
}
