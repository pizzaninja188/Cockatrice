//! Actual-card scenarios for the reviewed queue-v109 `protection + rider` family:
//! Needlebug, Tel-Jilad Archers, Woodlot Crawler and Mountain Yeti.
//!
//! Expectations are printed Oracle values. CR 702.16b-f define protection as a static ability with
//! five separate effects: a source of the protected quality cannot target the permanent, attach to
//! it, damage it, or block it. "Protection from artifacts" therefore cares about the *source* being
//! an artifact — a green instant such as Naturalize may still target an artifact creature — so the
//! reject legs use an artifact source (an Equipment's equip ability, an artifact creature) or a
//! colored source (a green or white spell or creature), per member. CR 702.14a-c define landwalk.
//! CR 702.8a is flash and 702.17 is reach.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{Evasion, ProtectionCardType, ProtectionQuality};
use tricerules_cards::Color;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::BlockPair;

struct Case {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [tricerules_cards::Keyword],
    quality: ProtectionQuality,
    /// A creature that itself carries the protected quality: the illegal blocker and the
    /// damage-prevention source. Chosen with nonzero power so prevention is observable.
    quality_creature: &'static str,
    /// A creature that does *not* carry the protected quality: the legal blocker and the
    /// damage control source.
    neutral_creature: &'static str,
    /// How the target-rejection leg produces a source of the protected quality.
    rejection: Rejection,
    landwalk_subtype: Option<&'static str>,
}

/// The two ways a source can carry the protected quality in this family.
enum Rejection {
    /// An artifact Equipment's equip ability: the source permanent is an artifact.
    ArtifactEquip,
    /// A colored spell targeting a creature.
    ColoredSpell { card: &'static str },
}

const fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cases() -> [Case; 4] {
    [
        // Needlebug prints Flash and protection from artifacts. Alloy Myr is a 2/2 artifact
        // creature; Grizzly Bears is a nonartifact creature.
        Case {
            id: "needlebug",
            mana: gift(0, 0, 0, 0, 0, 4),
            power: 2,
            toughness: 2,
            keywords: &[tricerules_cards::Keyword::Flash],
            quality: ProtectionQuality::CardType(ProtectionCardType::Artifact),
            quality_creature: "alloy_myr",
            neutral_creature: "grizzly_bears",
            rejection: Rejection::ArtifactEquip,
            landwalk_subtype: None,
        },
        // Tel-Jilad Archers prints Reach and protection from artifacts.
        Case {
            id: "tel-jilad_archers",
            mana: gift(0, 0, 0, 0, 1, 4),
            power: 2,
            toughness: 4,
            keywords: &[tricerules_cards::Keyword::Reach],
            quality: ProtectionQuality::CardType(ProtectionCardType::Artifact),
            quality_creature: "alloy_myr",
            neutral_creature: "grizzly_bears",
            rejection: Rejection::ArtifactEquip,
            landwalk_subtype: None,
        },
        // Woodlot Crawler prints forestwalk and protection from green; Giant Growth is green.
        Case {
            id: "woodlot_crawler",
            mana: gift(0, 1, 1, 0, 0, 0),
            power: 2,
            toughness: 1,
            keywords: &[],
            quality: ProtectionQuality::Color(Color::Green),
            quality_creature: "grizzly_bears",
            neutral_creature: "savannah_lions",
            rejection: Rejection::ColoredSpell {
                card: "giant_growth",
            },
            landwalk_subtype: Some("Forest"),
        },
        // Mountain Yeti prints mountainwalk and protection from white; Pacifism is white.
        Case {
            id: "mountain_yeti",
            mana: gift(0, 0, 0, 2, 0, 2),
            power: 3,
            toughness: 3,
            keywords: &[],
            quality: ProtectionQuality::Color(Color::White),
            quality_creature: "savannah_lions",
            neutral_creature: "grizzly_bears",
            rejection: Rejection::ColoredSpell { card: "pacifism" },
            landwalk_subtype: Some("Mountain"),
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("forest", &[])]);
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
    grant_pool(&mut e, 0);
    grant_pool(&mut e, 1);
    e
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

/// Casts the case's card from hand and asserts exactly the printed cost is debited, so a wrong
/// cost cannot pass.
fn cast_creature(e: &mut GameEngine, case: &Case) -> u32 {
    assert!(
        tricerules_cards::registry::global().get(case.id).is_some(),
        "{}: the card is registered",
        case.id
    );
    let slot = inject_card_into_hand(e, 0, case.id);
    let hand_slot = hand_index_for_card(e, 0, case.id);
    let before = pool(e, 0);
    semantic::accepted(e, 0, &cast_spell(hand_slot, vec![]));
    let after = pool(e, 0);
    assert_eq!(
        (
            before.0 - after.0,
            before.1 - after.1,
            before.2 - after.2,
            before.3 - after.3,
            before.4 - after.4,
            before.5 - after.5,
        ),
        (
            case.mana.w,
            case.mana.u,
            case.mana.b,
            case.mana.r,
            case.mana.g,
            case.mana.c
        ),
        "{}: the printed cost is debited exactly",
        case.id
    );
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{}: resolves onto the battlefield",
        case.id
    );
    slot
}

#[test]
fn q109_protection_riders_cast_with_exact_printed_characteristics() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_010_000 + index as u64);
        let creature = cast_creature(&mut e, &case);
        assert_eq!(e.effective_power(creature), Some(case.power), "{}", case.id);
        assert_eq!(
            e.effective_toughness(creature),
            Some(case.toughness),
            "{}",
            case.id
        );
        let characteristics = e.characteristics(creature).expect("characteristics");
        assert_eq!(
            characteristics.protections,
            [case.quality],
            "{}: the printed protection quality",
            case.id
        );
        assert_eq!(
            characteristics.keywords, case.keywords,
            "{}: the printed keyword set",
            case.id
        );
        match case.landwalk_subtype {
            Some(subtype) => assert_eq!(
                characteristics.evasions,
                [Evasion::Landwalk {
                    land_subtype: subtype.to_string()
                }],
                "{}: the printed landwalk subtype",
                case.id
            ),
            None => assert!(
                characteristics.evasions.is_empty(),
                "{}: no landwalk is printed",
                case.id
            ),
        }
        assert!(
            zone_view_rules_annotation_labels(&mut e, 0, creature)
                .iter()
                .any(|label| label.starts_with("Protection from")),
            "{}: the protection is published on the zone view",
            case.id
        );
    }
}

#[test]
fn q109_protection_riders_reject_targeting_by_the_protected_quality() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_011_000 + index as u64);
        let protected = inject_creature_on_battlefield(&mut e, 1, case.id);

        match &case.rejection {
            Rejection::ArtifactEquip => {
                // Both creatures are controlled by the equipment's controller, so the only possible
                // reason for a rejection is the protection itself. Equip's target filter is
                // "creature you control"; using an opponent's creature would make the rejection
                // pass for the wrong reason.
                let own_protected = inject_creature_on_battlefield(&mut e, 0, case.id);
                let equipment = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
                let open = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
                apply_ability(&mut e, 0, equipment, 0, target_object(open))
                    .expect("the control equip is accepted");
                resolve_entire_stack_two_player(&mut e);
                assert_eq!(
                    e.state.objects[&equipment].attached_to,
                    Some(tricerules_core::AttachmentRecipient::Object(open)),
                    "{}: the control equipment really attaches to an unprotected creature you control",
                    case.id
                );

                // Rejection: the Equipment is an artifact source, so it cannot target the
                // artifact-protected creature even though its controller controls it.
                assert!(
                    apply_ability(&mut e, 0, equipment, 0, target_object(own_protected)).is_err(),
                    "{}: an artifact source cannot target the protected creature it controls",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&equipment].attached_to,
                    Some(tricerules_core::AttachmentRecipient::Object(open)),
                    "{}: the rejected activation left the equipment on its previous recipient",
                    case.id
                );
            }
            Rejection::ColoredSpell { card } => {
                // Control: the same colored spell resolves against a creature of another color, so
                // the rejection below is about the protected quality, not an uncastable spell.
                let open = inject_creature_on_battlefield(&mut e, 0, case.neutral_creature);
                inject_card_into_hand(&mut e, 0, card);
                let slot = hand_index_for_card(&e, 0, card);
                semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(open)));
                resolve_entire_stack_two_player(&mut e);

                // Rejection: the spell is a source of the protected quality. It targets "any
                // creature", so the opponent's copy is a legal target for every reason except the
                // protection itself.
                inject_card_into_hand(&mut e, 0, card);
                let slot = hand_index_for_card(&e, 0, card);
                assert!(
                    e.apply_scenario_command(0, &cast_spell(slot, target_object(protected)))
                        .is_err(),
                    "{}: a {card} source cannot target the protected creature",
                    case.id
                );
                assert!(
                    e.state.stack.is_empty(),
                    "{}: nothing was put on the stack",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&protected].damage, 0,
                    "{}: the protected creature is untouched",
                    case.id
                );
            }
        }
    }
}

#[test]
fn q109_protection_riders_cannot_be_blocked_by_the_protected_quality() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_012_000 + index as u64);
        let protected = inject_creature_on_battlefield(&mut e, 0, case.id);
        let blocker = inject_creature_on_battlefield(&mut e, 1, case.quality_creature);
        // A landwalk attacker would be unblockable for a different reason if the defender held the
        // named land, so this board holds none.
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![protected]))
            .expect("declare the protected attacker");
        pass_both_players(&mut e);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == protected && pair.blocker_id == blocker),
            "{}: a source of the protected quality is not offered as a blocker",
            case.id
        );
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: protected,
                    blocker_id: blocker,
                }]),
            )
            .is_err(),
            "{}: the engine rejects the illegal block",
            case.id
        );
    }
}

#[test]
fn q109_protection_riders_allow_a_neutral_blocker() {
    // Control for the blocking restriction: a creature that does not carry the protected quality
    // may block the same attacker. Without this, a definition that made the creature unblockable
    // outright would still pass the rejection test.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_013_000 + index as u64);
        let protected = inject_creature_on_battlefield(&mut e, 0, case.id);
        let blocker = inject_creature_on_battlefield(&mut e, 1, case.neutral_creature);
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![protected]))
            .expect("declare the protected attacker");
        pass_both_players(&mut e);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == protected && pair.blocker_id == blocker),
            "{}: a neutral creature may block the protected attacker",
            case.id
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: protected,
                blocker_id: blocker,
            }]),
        )
        .expect("the neutral blocker is accepted");
    }
}

#[test]
fn q109_protection_riders_prevent_damage_from_the_protected_quality() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_014_000 + index as u64);
        // The quality creature attacks and the protected creature blocks it. The block is legal
        // because only the attacker's own protections restrict who may block; the observation is
        // that the damage this attacker would deal is prevented.
        //
        // `inject_creature_on_battlefield` builds every fixture body as a generic 2/2
        // (`helpers.rs`), so the printed bodies cannot be relied on here. The quality creature and
        // the protected blocker are both 2/2 by construction. Without prevention the attacker deals
        // 2 lethal damage and the blocker dies; with prevention the blocker survives. Because the
        // blocker also deals 2 back, the attacker dies either way, so the attacker's zone is **not**
        // usable as the evidence that damage happened. A paired combat below against a neutral
        // blocker is the positive evidence that the combat damage step ran at all.
        let attacker = inject_creature_on_battlefield(&mut e, 0, case.quality_creature);
        let protected = inject_creature_on_battlefield(&mut e, 1, case.id);
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the quality attacker");
        pass_both_players(&mut e);
        // The protected creature blocks. A second blocker is not needed: the control below is in
        // a separate combat so the two observations stay independent.
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: protected,
            }]),
        )
        .expect("the protected creature blocks the quality attacker");
        e.apply_scenario_command(0, &pass())
            .expect("active pass declare blockers");
        e.apply_scenario_command(1, &pass())
            .expect("defender pass to combat damage");
        assert_eq!(
            e.state.objects[&protected].zone,
            Zone::Battlefield,
            "{}: the protected creature survives the combat damage from {}",
            case.id,
            case.quality.label()
        );
        assert_eq!(
            e.state.objects[&protected].damage, 0,
            "{}: damage from the protected quality is prevented",
            case.id
        );
        // The unprotected control is put on the battlefield so a fixture that skipped the whole
        // damage step would leave it with zero damage as well; the paired combat below proves the
        // step ran.

        // Paired positive control: the same quality attacker against the neutral creature (which
        // does not carry the protected quality) deals its damage, proving the step ran and the
        // prevention above is specific to the protection.
        let mut e = engine(109_024_000 + index as u64);
        let attacker = inject_creature_on_battlefield(&mut e, 0, case.quality_creature);
        let neutral = inject_creature_on_battlefield(&mut e, 1, case.neutral_creature);
        e.apply_scenario_command(0, &primitive_yield())
            .expect("control: main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("control: declare the quality attacker");
        pass_both_players(&mut e);
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: neutral,
            }]),
        )
        .expect("control: the neutral creature blocks");
        e.apply_scenario_command(0, &pass())
            .expect("control: active pass declare blockers");
        e.apply_scenario_command(1, &pass())
            .expect("control: defender pass to combat damage");
        assert!(
            e.state.objects[&neutral].damage > 0
                || e.state.objects[&neutral].zone == Zone::Graveyard,
            "{}: the same attacker damages a neutral blocker, so the combat damage step really ran",
            case.id
        );
    }
}

#[test]
fn q109_protection_riders_allow_damage_from_other_qualities() {
    // Control for the prevention leg: Gut Shot ({R/P}, a 1-damage any-target spell) is red, so it is
    // a source of neither protected quality in this family, and it must damage the same creature.
    // Without this, a definition that silently prevented all damage would pass.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_015_000 + index as u64);
        let protected = inject_creature_on_battlefield(&mut e, 1, case.id);
        inject_card_into_hand(&mut e, 0, "gut_shot");
        give_mana(&mut e, 0, gift(0, 0, 0, 1, 0, 0));
        let slot = hand_index_for_card(&e, 0, "gut_shot");
        semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(protected)));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&protected].damage, 1,
            "{}: a red source is neither green nor white nor an artifact, so it is not prevented by {}",
            case.id,
            case.quality.label()
        );
    }
}

#[test]
fn q109_protection_riders_landwalk_needs_the_named_land_subtype() {
    for (index, case) in cases().into_iter().enumerate() {
        let Some(subtype) = case.landwalk_subtype else {
            continue;
        };
        // Control: a land of another subtype leaves the creature blockable. The blocker is the
        // neutral creature so the protection half cannot explain the result.
        let mut e = engine(109_016_000 + index as u64);
        inject_permanent_on_battlefield(&mut e, 1, "island");
        let attacker = inject_creature_on_battlefield(&mut e, 0, case.id);
        let blocker = inject_creature_on_battlefield(&mut e, 1, case.neutral_creature);
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the landwalker");
        pass_both_players(&mut e);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker),
            "{}: without the named land the {subtype}walk attacker is blockable",
            case.id
        );

        // Named land: the creature is unblockable.
        let mut e = engine(109_017_000 + index as u64);
        inject_permanent_on_battlefield(&mut e, 1, land_for(subtype));
        let attacker = inject_creature_on_battlefield(&mut e, 0, case.id);
        let blocker = inject_creature_on_battlefield(&mut e, 1, case.neutral_creature);
        e.apply_scenario_command(0, &primitive_yield())
            .expect("main1 to beginning of combat");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the landwalker");
        pass_both_players(&mut e);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker),
            "{}: the defender's {subtype} turns on {subtype}walk",
            case.id
        );
    }
}

/// The basic land that carries the printed landwalk subtype.
fn land_for(subtype: &str) -> &'static str {
    match subtype {
        "Forest" => "forest",
        "Mountain" => "mountain",
        "Island" => "island",
        "Swamp" => "swamp",
        other => panic!("unmapped landwalk subtype {other}"),
    }
}

#[test]
fn q109_protection_riders_reach_blocks_a_flyer_and_flash_casts_off_turn() {
    // Tel-Jilad Archers prints Reach: it may block a flyer. Ornithopter flies.
    let mut e = engine(109_018_000);
    let archers = inject_creature_on_battlefield(&mut e, 1, "tel-jilad_archers");
    let flyer = inject_creature_on_battlefield(&mut e, 0, "ornithopter");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![flyer]))
        .expect("declare the flyer");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == flyer && pair.blocker_id == archers),
        "Tel-Jilad Archers reaches a flying attacker"
    );
    // Control: a creature without reach cannot block the same flyer.
    let reachless = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == flyer && pair.blocker_id == reachless),
        "a reachless creature is not offered against the flyer"
    );

    // Needlebug prints Flash: it is castable during the opponent's main phase. The sequence is the
    // reviewed queue-v108 flash fixture's: end the turn, hand priority to the opponent, then cast.
    let mut e = engine(109_019_000);
    let needlebug = inject_card_into_hand(&mut e, 0, "needlebug");
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "the opponent has priority on their own turn"
    );
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    grant_pool(&mut e, 0);
    let index = hand_index_for_card(&e, 0, "needlebug");
    e.apply_scenario_command(0, &cast_spell(index, vec![]))
        .unwrap_or_else(|error| panic!("flash cast on the opponent's turn: {error:?}"));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&needlebug].zone,
        Zone::Battlefield,
        "Needlebug is castable during the opponent's main phase because it prints Flash"
    );

    // Sorcery-timing control: the same window rejects a card without Flash.
    let mut e = engine(109_020_000);
    inject_card_into_hand(&mut e, 0, "savannah_lions");
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    grant_pool(&mut e, 0);
    let index = hand_index_for_card(&e, 0, "savannah_lions");
    assert!(
        e.apply_scenario_command(0, &cast_spell(index, vec![]))
            .is_err(),
        "a sorcery-speed creature cannot be cast during the opponent's main phase"
    );
}
