//! Actual-card scenarios for the queue-v150 protection-keyword cohort.
//!
//! Paladin en-Vec, Mirran Crusader, Commander Eesha and Angelic Curator each print only
//! face-level keywords and a `protections` list. Expectations are printed Oracle values.
//! CR 702.4 (double strike), 702.7 (first strike), 702.9 (flying) and 702.16b-f (protection:
//! targeting, attachment, damage, blocking and Fortify) govern. No card has a pinned ruling.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{ProtectionCardType, ProtectionQuality};
use tricerules_cards::{Color, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::BlockPair;

struct Case {
    id: &'static str,
    mana: &'static str,
    body: (u32, u32),
    keywords: &'static [Keyword],
    protections: &'static [ProtectionQuality],
}

const CREATURE_PROTECTION: ProtectionQuality =
    ProtectionQuality::CardType(ProtectionCardType::Creature);
const ARTIFACT_PROTECTION: ProtectionQuality =
    ProtectionQuality::CardType(ProtectionCardType::Artifact);

fn cases() -> [Case; 4] {
    [
        Case {
            id: "paladin_en-vec",
            mana: "{1}{W}{W}",
            body: (2, 2),
            keywords: &[Keyword::FirstStrike],
            protections: &[
                ProtectionQuality::Color(Color::Black),
                ProtectionQuality::Color(Color::Red),
            ],
        },
        Case {
            id: "mirran_crusader",
            mana: "{1}{W}{W}",
            body: (2, 2),
            keywords: &[Keyword::DoubleStrike],
            protections: &[
                ProtectionQuality::Color(Color::Black),
                ProtectionQuality::Color(Color::Green),
            ],
        },
        Case {
            id: "commander_eesha",
            mana: "{2}{W}{W}",
            body: (2, 4),
            keywords: &[Keyword::Flying],
            protections: &[CREATURE_PROTECTION],
        },
        Case {
            id: "angelic_curator",
            mana: "{1}{W}",
            body: (1, 1),
            keywords: &[Keyword::Flying],
            protections: &[ARTIFACT_PROTECTION],
        },
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("plains", &[])]);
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

fn gift_for(cost: &str) -> ManaGift {
    let mut m = ManaGift::default();
    for symbol in cost.split('}') {
        let Some(inner) = symbol.split('{').nth(1) else {
            continue;
        };
        for color in inner.chars() {
            match color {
                'W' => m.w += 1,
                'U' => m.u += 1,
                'B' => m.b += 1,
                'R' => m.r += 1,
                'G' => m.g += 1,
                _ => {}
            }
        }
        if let Ok(count) = inner.parse::<u32>() {
            m.c += count;
        }
    }
    m
}

fn cast_creature(e: &mut GameEngine, case: &Case) -> u32 {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift_for(case.mana));
    let hand_slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, case.id)
}

fn protected_spell(color: Color) -> (&'static str, ManaGift) {
    match color {
        Color::White => ("swords_to_plowshares", mana(1, 0, 0, 0, 0, 0)),
        Color::Blue => ("unsummon", mana(0, 1, 0, 0, 0, 0)),
        Color::Black => ("murder", mana(0, 0, 2, 0, 0, 1)),
        Color::Red => ("lightning_bolt", mana(0, 0, 0, 1, 0, 0)),
        Color::Green => ("giant_growth", mana(0, 0, 0, 0, 1, 0)),
    }
}

fn blocker_for(color: Color) -> &'static str {
    match color {
        Color::White => "savannah_lions",
        Color::Blue => "cloud_spirit",
        Color::Black => "walking_dead",
        Color::Red => "viashino_pyromancer",
        Color::Green => "grizzly_bears",
    }
}

const fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cast_targeting(
    e: &mut GameEngine,
    spell: &str,
    gift: ManaGift,
    target: u32,
) -> Result<(), String> {
    inject_card_into_hand(e, 0, spell);
    give_mana(e, 0, gift);
    let slot = hand_index_for_card(e, 0, spell);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
}

#[test]
fn q150_protection_canary_simplest_angelic_curator_rejects_artifact_blockers() {
    let case = case("angelic_curator");
    let mut e = engine(150_010_001);
    let curator = cast_creature(&mut e, &case);
    let characteristics = e.characteristics(curator).expect("characteristics");
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(1), Some(1))
    );
    assert_eq!(characteristics.protections, [ARTIFACT_PROTECTION]);
    assert!(e.effective_has_keyword(curator, Keyword::Flying));

    let blocker = inject_creature_on_battlefield(&mut e, 1, "ornithopter");
    e.state
        .objects
        .get_mut(&curator)
        .expect("curator")
        .summoning_sick = false;
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![curator]))
        .expect("declare the protected attacker");
    pass_both_players(&mut e);
    assert!(
        !e.initial_response_batch().legal_by_player[&1]
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == curator && pair.blocker_id == blocker),
        "an artifact creature cannot block protection from artifacts"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: curator,
                blocker_id: blocker,
            }]),
        )
        .is_err(),
        "the engine rejects the artifact block"
    );
}

#[test]
fn q150_protection_canary_hardest_mirran_crusader_has_double_strike_and_two_protections() {
    let case = case("mirran_crusader");
    let mut e = engine(150_010_002);
    let crusader = cast_creature(&mut e, &case);
    assert!(e.effective_has_keyword(crusader, Keyword::DoubleStrike));
    assert!(!e.effective_has_keyword(crusader, Keyword::FirstStrike));
    assert_eq!(
        e.characteristics(crusader)
            .expect("characteristics")
            .protections,
        case.protections
    );

    for color in [Color::Black, Color::Green] {
        let (spell, gift) = protected_spell(color);
        assert!(
            cast_targeting(&mut e, spell, gift, crusader).is_err(),
            "{color:?} cannot target the Crusader"
        );
        assert!(e.state.stack.is_empty());
    }

    cast_targeting(&mut e, "lightning_bolt", mana(0, 0, 0, 1, 0, 0), crusader)
        .expect("red is not protected from");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&crusader].zone, Zone::Graveyard);
}

#[test]
fn q150_protection_cards_cast_with_exact_printed_characteristics() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(150_011_000 + index as u64);
        let creature = cast_creature(&mut e, case);
        let characteristics = e.characteristics(creature).expect("characteristics");
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            characteristics.protections, case.protections,
            "{}: exact protections",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(creature, *keyword),
                "{}: printed {keyword:?}",
                case.id
            );
        }
        if !case.keywords.contains(&Keyword::FirstStrike) {
            assert!(
                !e.effective_has_keyword(creature, Keyword::FirstStrike),
                "{}: no unprinted first strike",
                case.id
            );
        }
        if !case.keywords.contains(&Keyword::DoubleStrike) {
            assert!(
                !e.effective_has_keyword(creature, Keyword::DoubleStrike),
                "{}: no unprinted double strike",
                case.id
            );
        }
        assert!(
            zone_view_rules_annotation_labels(&mut e, 0, creature)
                .iter()
                .any(|label| label.starts_with("Protection from")),
            "{}: the protection is published",
            case.id
        );
    }
}

#[test]
fn q150_protection_cards_reject_each_printed_color_spell() {
    for (index, case) in cases().iter().enumerate() {
        for (offset, protection) in case.protections.iter().enumerate() {
            let ProtectionQuality::Color(color) = protection else {
                continue;
            };
            let mut e = engine(150_012_000 + (index * 10 + offset) as u64);
            let creature = inject_creature_on_battlefield(&mut e, 1, case.id);
            let (spell, gift) = protected_spell(*color);
            assert!(
                cast_targeting(&mut e, spell, gift, creature).is_err(),
                "{}: {color:?} spell cannot target",
                case.id
            );
            assert!(e.state.stack.is_empty(), "{}", case.id);
            assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
        }

        let (spell, gift, expectation) = match case.id {
            "paladin_en-vec" => ("giant_growth", mana(0, 0, 0, 0, 1, 0), "green"),
            _ => ("lightning_bolt", mana(0, 0, 0, 1, 0, 0), "red"),
        };
        let mut e = engine(150_013_000 + index as u64);
        let creature = inject_creature_with_stats(&mut e, 0, case.id, case.body.0, case.body.1);
        cast_targeting(&mut e, spell, gift, creature)
            .unwrap_or_else(|error| panic!("{}: {expectation} is not protected: {error}", case.id));
        resolve_entire_stack_two_player(&mut e);
        if spell == "lightning_bolt" {
            let object = &e.state.objects[&creature];
            if object.zone == Zone::Graveyard {
                assert!(
                    case.body.1 <= 3,
                    "{}: only a creature with toughness 3 or less dies",
                    case.id
                );
            } else {
                assert_eq!(object.damage, 3, "{}: non-protected damage lands", case.id);
            }
        } else {
            assert_eq!(
                e.effective_power(creature),
                Some(2 + 3),
                "{}: non-protected pump lands",
                case.id
            );
        }
    }
}

#[test]
fn q150_protection_cards_reject_blockers_of_each_printed_color() {
    for (index, case) in cases().iter().enumerate() {
        for (offset, protection) in case.protections.iter().enumerate() {
            let ProtectionQuality::Color(color) = protection else {
                continue;
            };
            let mut e = engine(150_014_000 + (index * 10 + offset) as u64);
            let attacker = inject_creature_on_battlefield(&mut e, 0, case.id);
            let blocker = inject_creature_on_battlefield(&mut e, 1, blocker_for(*color));
            e.apply_scenario_command(0, &primitive_yield())
                .expect("main1 to beginning of combat");
            pass_both_players(&mut e);
            e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
                .expect("declare the attacker");
            pass_both_players(&mut e);
            assert!(
                !e.initial_response_batch().legal_by_player[&1]
                    .legal_block_pairs
                    .iter()
                    .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker),
                "{}: {color:?} creature cannot block",
                case.id
            );
            assert!(
                e.apply_scenario_command(
                    1,
                    &declare_blockers(vec![BlockPair {
                        attacker_id: attacker,
                        blocker_id: blocker,
                    }]),
                )
                .is_err(),
                "{}: block rejected",
                case.id
            );
        }
    }

    let mut e = engine(150_014_100);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "paladin_en-vec");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("a green creature is not protected from");
}

#[test]
fn q150_protection_from_creatures_rejects_a_creature_ability_but_not_a_spell() {
    let mut e = engine(150_015_001);
    let eesha = cast_creature(&mut e, &case("commander_eesha"));
    let pinger = inject_creature_on_battlefield(&mut e, 1, "prodigal_pyromancer");
    let command = activate_ability_for(&e, pinger, 0, target_object(eesha));
    let before = format!("{:?}", e.state);
    e.apply_scenario_command(1, &command)
        .expect_err("a creature ability cannot target protection from creatures");
    assert_eq!(format!("{:?}", e.state), before);

    cast_targeting(&mut e, "lightning_bolt", mana(0, 0, 0, 1, 0, 0), eesha)
        .expect("a noncreature source is not protected from");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&eesha].damage, 3);
}

#[test]
fn q150_protection_from_artifacts_prevents_artifact_combat_damage() {
    let mut e = engine(150_016_001);
    let attacker = inject_creature_with_stats(&mut e, 0, "ornithopter", 2, 2);
    let curator = inject_creature_with_stats(&mut e, 1, "angelic_curator", 1, 1);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("the artifact creature attacks");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: curator,
        }]),
    )
    .expect("the protected creature blocks");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&curator].damage, 0,
        "damage from the artifact source is prevented"
    );
    assert_eq!(e.state.objects[&curator].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&attacker].damage, 1);
}
