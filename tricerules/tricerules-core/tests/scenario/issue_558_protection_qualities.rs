//! Issue #558: protection from a subtype and from a color count.
//!
//! CR 702.16a lets the quality be any characteristic value, including a subtype; CR 105.2a-b
//! define monocolored (exactly one color) and multicolored (two or more). CR 702.16b-f give
//! protection's targeting, attachment, damage and blocking effects, and CR 702.73a makes a
//! Changeling every creature type. Expectations are printed Oracle values.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{ColorCountQuality, ProtectionQuality, ProtectionSubtype};
use tricerules_cards::{ContinuousEffectKind, EffectDuration};
use tricerules_core::{AffectedScope, AttachmentRecipient, ContinuousEffect, Zone};

fn subtype(value: &str) -> ProtectionQuality {
    ProtectionQuality::Subtype(ProtectionSubtype::new(value).expect("a creature or spell type"))
}

struct Card {
    id: &'static str,
    mana: &'static str,
    body: (u32, u32),
    qualities: Vec<ProtectionQuality>,
    labels: &'static [&'static str],
}

fn cards() -> Vec<Card> {
    vec![
        Card {
            id: "guardian_of_the_guildpact",
            mana: "{3}{W}",
            body: (2, 3),
            qualities: vec![ProtectionQuality::ColorCount(
                ColorCountQuality::Monocolored,
            )],
            labels: &["Protection from monocolored"],
        },
        Card {
            id: "enemy_of_the_guildpact",
            mana: "{4}{B}",
            body: (4, 2),
            qualities: vec![ProtectionQuality::ColorCount(
                ColorCountQuality::Multicolored,
            )],
            labels: &["Protection from multicolored"],
        },
        Card {
            id: "warren-scourge_elf",
            mana: "{1}{G}",
            body: (1, 1),
            qualities: vec![subtype("Goblin")],
            labels: &["Protection from Goblins"],
        },
        Card {
            id: "shoreline_raider",
            mana: "{2}{U}",
            body: (2, 2),
            qualities: vec![subtype("Kavu")],
            labels: &["Protection from Kavu"],
        },
        Card {
            id: "kitsune_riftwalker",
            mana: "{1}{W}{W}",
            body: (2, 1),
            qualities: vec![subtype("Spirit"), subtype("Arcane")],
            labels: &["Protection from Spirits", "Protection from Arcane"],
        },
        Card {
            id: "naths_buffoon",
            mana: "{1}{B}",
            body: (1, 1),
            qualities: vec![subtype("Elf")],
            labels: &["Protection from Elves"],
        },
        Card {
            id: "midnight_duelist",
            mana: "{W}",
            body: (1, 2),
            qualities: vec![subtype("Vampire")],
            labels: &["Protection from Vampires"],
        },
    ]
}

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

/// A creature with its printed characteristics, untapped and able to attack.
fn creature(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    put_creature_on_battlefield(e, player, card_id)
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

/// Cast `spell` from player 0's hand at `target`; `Ok` means the engine accepted the target.
fn cast_at(
    e: &mut GameEngine,
    spell: &str,
    mana: &str,
    target: u32,
) -> Result<(), tricerules_core::EngineError> {
    inject_card_into_hand(e, 0, spell);
    give_mana(e, 0, gift_for(mana));
    let slot = hand_index_for_card(e, 0, spell);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .map(|_| ())
}

fn to_declare_blockers(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(e);
}

/// Player 1's `blocker` blocks player 0's `attacker`; returns the damage marked on each.
fn block_and_deal_damage(e: &mut GameEngine, attacker: u32, blocker: u32) -> (u32, u32) {
    to_declare_blockers(e, attacker);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("the block is legal");
    e.apply_scenario_command(0, &pass())
        .expect("active pass declare blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass to combat damage");
    (
        e.state.objects[&attacker].damage,
        e.state.objects[&blocker].damage,
    )
}

/// Whether player 1's `blocker` may block player 0's attacking `attacker`.
fn can_block(e: &mut GameEngine, attacker: u32, blocker: u32) -> bool {
    to_declare_blockers(e, attacker);
    let offered = e.initial_response_batch().legal_by_player[&1]
        .legal_block_pairs
        .iter()
        .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker);
    let accepted = e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .is_ok();
    assert_eq!(offered, accepted, "legal actions agree with the command");
    accepted
}

#[test]
fn issue_558_cards_cast_with_exact_printed_characteristics_and_protection_qualities() {
    for (index, card) in cards().into_iter().enumerate() {
        let mut e = engine(9_558_000 + index as u64);
        let slot = inject_card_into_hand(&mut e, 0, card.id);
        give_mana(&mut e, 0, gift_for(card.mana));
        let hand_slot = e.state.players[0]
            .hand
            .iter()
            .position(|oid| *oid == slot)
            .expect("in hand");
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
            .expect("cast the creature");
        resolve_entire_stack_two_player(&mut e);
        let creature = battlefield_object_for_card(&e, 0, card.id);
        assert_eq!(
            e.effective_power(creature),
            Some(card.body.0),
            "{}",
            card.id
        );
        assert_eq!(
            e.effective_toughness(creature),
            Some(card.body.1),
            "{}",
            card.id
        );
        assert_eq!(
            e.characteristics(creature)
                .expect("characteristics")
                .protections,
            card.qualities,
            "{}: printed protection",
            card.id
        );
        let labels = zone_view_rules_annotation_labels(&mut e, 0, creature);
        for label in card.labels {
            assert!(
                labels.iter().any(|published| published == label),
                "{}: {label} is published in {labels:?}",
                card.id
            );
        }
    }
}

#[test]
fn issue_558_subtype_protection_prevents_damage_and_blocks_by_that_subtype() {
    // (protected card, a creature with the named subtype)
    for (index, (protected_id, source_id)) in [
        ("warren-scourge_elf", "goblin_bully"),
        ("shoreline_raider", "firescreamer"),
        ("kitsune_riftwalker", "furnace_spirit"),
        ("naths_buffoon", "elvish_ranger"),
        ("midnight_duelist", "child_of_night"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(9_558_100 + index as u64);
        let source = creature(&mut e, 0, source_id);
        let protected = creature(&mut e, 1, protected_id);
        let (_, protected_damage) = block_and_deal_damage(&mut e, source, protected);
        assert_eq!(
            protected_damage, 0,
            "{protected_id}: damage from a {source_id} is prevented (CR 702.16e)"
        );
        assert_eq!(e.state.objects[&protected].zone, Zone::Battlefield);

        let mut e = engine(9_558_150 + index as u64);
        let protected = creature(&mut e, 0, protected_id);
        let blocker = creature(&mut e, 1, source_id);
        assert!(
            !can_block(&mut e, protected, blocker),
            "{protected_id}: a {source_id} cannot block it (CR 702.16f)"
        );
    }
}

#[test]
fn issue_558_subtype_protection_leaves_other_subtypes_unaffected() {
    let mut e = engine(9_558_200);
    let bear = creature(&mut e, 0, "grizzly_bears");
    let elf = creature(&mut e, 1, "warren-scourge_elf");
    block_and_deal_damage(&mut e, bear, elf);
    assert_eq!(
        e.state.objects[&elf].zone,
        Zone::Graveyard,
        "a Bear is not a Goblin, so its 2 damage destroys the 1/1"
    );

    let mut e = engine(9_558_201);
    let elf = creature(&mut e, 0, "warren-scourge_elf");
    let bear = creature(&mut e, 1, "grizzly_bears");
    assert!(can_block(&mut e, elf, bear));
}

#[test]
fn issue_558_subtype_protection_rejects_targeting_by_a_source_of_that_subtype() {
    let mut e = engine(9_558_300);
    let artillery = creature(&mut e, 0, "goblin_artillery");
    let elf = creature(&mut e, 1, "warren-scourge_elf");
    assert!(
        apply_ability(&mut e, 0, artillery, 0, target_object(elf)).is_err(),
        "a Goblin's ability cannot target a creature with protection from Goblins (CR 702.16b)"
    );
    assert!(e.state.stack.is_empty());
    let bear = creature(&mut e, 1, "grizzly_bears");
    apply_ability(&mut e, 0, artillery, 0, target_object(bear))
        .expect("the same ability can target an unprotected creature");
}

#[test]
fn issue_558_changeling_is_every_creature_type_for_subtype_protection() {
    // CR 702.73a: Woodland Changeling is a Goblin.
    let mut e = engine(9_558_400);
    let changeling = creature(&mut e, 0, "woodland_changeling");
    let elf = creature(&mut e, 1, "warren-scourge_elf");
    let (_, elf_damage) = block_and_deal_damage(&mut e, changeling, elf);
    assert_eq!(elf_damage, 0, "a Changeling's damage is prevented");
    assert_eq!(e.state.objects[&elf].zone, Zone::Battlefield);

    let mut e = engine(9_558_401);
    let elf = creature(&mut e, 0, "warren-scourge_elf");
    let changeling = creature(&mut e, 1, "woodland_changeling");
    assert!(!can_block(&mut e, elf, changeling));
}

#[test]
fn issue_558_kitsune_riftwalker_has_protection_from_arcane_spells() {
    // Unnatural Speed is an Arcane instant; its own controller still cannot target Riftwalker.
    let mut e = engine(9_558_500);
    let riftwalker = creature(&mut e, 0, "kitsune_riftwalker");
    assert!(cast_at(&mut e, "unnatural_speed", "{R}", riftwalker).is_err());
    assert!(e.state.stack.is_empty());
    // Giant Growth is not Arcane.
    cast_at(&mut e, "giant_growth", "{G}", riftwalker)
        .expect("a non-Arcane spell can target Riftwalker");
    // Unnatural Speed can target a creature without that protection.
    let mut e = engine(9_558_501);
    let bear = creature(&mut e, 0, "grizzly_bears");
    cast_at(&mut e, "unnatural_speed", "{R}", bear).expect("Arcane spells target normally");
}

#[test]
fn issue_558_color_count_protection_controls_targeting_by_spells_and_auras() {
    // (protected card, rejected spells, accepted spells) with each spell's mana cost.
    let mono = [("lightning_bolt", "{R}"), ("holy_strength", "{W}")];
    // Torpor Dust's {U/B} hybrid symbol makes it blue and black (CR 107.4e, 105.2b).
    let multi = [("lightning_helix", "{R}{W}"), ("torpor_dust", "{2}{U}{B}")];
    for (index, (protected_id, rejected, accepted)) in [
        ("guardian_of_the_guildpact", mono, multi),
        ("enemy_of_the_guildpact", multi, mono),
    ]
    .into_iter()
    .enumerate()
    {
        for (spell, mana) in rejected {
            let mut e = engine(9_558_600 + index as u64);
            let protected = creature(&mut e, 1, protected_id);
            assert!(
                cast_at(&mut e, spell, mana, protected).is_err(),
                "{spell} cannot target {protected_id}"
            );
            assert!(e.state.stack.is_empty());
        }
        for (spell, mana) in accepted {
            let mut e = engine(9_558_610 + index as u64);
            let protected = creature(&mut e, 1, protected_id);
            cast_at(&mut e, spell, mana, protected)
                .unwrap_or_else(|error| panic!("{spell} can target {protected_id}: {error:?}"));
        }
    }
}

#[test]
fn issue_558_colorless_sources_are_neither_monocolored_nor_multicolored() {
    // CR 105.2c: Bonesplitter is colorless, so it can equip either creature.
    for (index, protected_id) in ["guardian_of_the_guildpact", "enemy_of_the_guildpact"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(9_558_700 + index as u64);
        let protected = creature(&mut e, 0, protected_id);
        let equipment = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 1,
                ..Default::default()
            },
        );
        apply_ability(&mut e, 0, equipment, 0, target_object(protected))
            .expect("equip the protected creature");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&equipment].attached_to,
            Some(AttachmentRecipient::Object(protected)),
            "{protected_id}"
        );
    }
}

#[test]
fn issue_558_color_count_protection_prevents_damage_and_blocks() {
    // Grizzly Bears is a monocolored green 2/2; Marsh Goblins is a black and red 1/1. The
    // unprotected exchange marks 1 damage on the 2/3 Guardian and destroys the 4/2 Enemy.
    for (index, (protected_id, stopped, allowed, survives)) in [
        (
            "guardian_of_the_guildpact",
            "grizzly_bears",
            "marsh_goblins",
            true,
        ),
        (
            "enemy_of_the_guildpact",
            "marsh_goblins",
            "grizzly_bears",
            false,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(9_558_800 + index as u64);
        let source = creature(&mut e, 0, stopped);
        let protected = creature(&mut e, 1, protected_id);
        let (_, damage) = block_and_deal_damage(&mut e, source, protected);
        assert_eq!(
            damage, 0,
            "{protected_id}: damage from {stopped} is prevented"
        );

        let mut e = engine(9_558_810 + index as u64);
        let source = creature(&mut e, 0, allowed);
        let protected = creature(&mut e, 1, protected_id);
        let (_, damage) = block_and_deal_damage(&mut e, source, protected);
        if survives {
            assert_eq!(damage, 1, "{protected_id}: damage from {allowed} is dealt");
        } else {
            assert_eq!(
                e.state.objects[&protected].zone,
                Zone::Graveyard,
                "{protected_id}: lethal damage from {allowed} is dealt"
            );
        }

        let mut e = engine(9_558_820 + index as u64);
        let protected = creature(&mut e, 0, protected_id);
        let blocker = creature(&mut e, 1, stopped);
        assert!(
            !can_block(&mut e, protected, blocker),
            "{stopped} cannot block {protected_id}"
        );

        let mut e = engine(9_558_830 + index as u64);
        let protected = creature(&mut e, 0, protected_id);
        let blocker = creature(&mut e, 1, allowed);
        assert!(
            can_block(&mut e, protected, blocker),
            "{allowed} can block {protected_id}"
        );
    }
}

/// CR 702.16c: an attached Aura with the stated quality is put into its owner's graveyard as a
/// state-based action once the permanent gains protection from that quality.
#[test]
fn issue_558_gained_subtype_and_color_count_protection_puts_attached_auras_into_the_graveyard() {
    // Bound in Silence is a Kindred Enchantment — Rebel Aura; Torpor Dust is blue and black.
    for (index, (aura_id, quality)) in [
        ("bound_in_silence", subtype("Rebel")),
        (
            "torpor_dust",
            ProtectionQuality::ColorCount(ColorCountQuality::Multicolored),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(9_558_900 + index as u64);
        let bear = creature(&mut e, 0, "grizzly_bears");
        let aura = inject_permanent_on_battlefield(&mut e, 0, aura_id);
        e.state.objects.get_mut(&aura).expect("Aura").attached_to =
            Some(AttachmentRecipient::Object(bear));
        e.apply_scenario_command(0, &pass())
            .expect("priority passes with the Aura legally attached");
        assert_eq!(e.state.objects[&aura].zone, Zone::Battlefield, "{aura_id}");

        e.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(bear),
            kind: ContinuousEffectKind::Layer6AddProtection(quality),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: e.state.command_index,
        });
        e.apply_scenario_command(1, &pass())
            .expect("state-based actions run before priority");
        assert_eq!(
            e.state.objects[&aura].zone,
            Zone::Graveyard,
            "{aura_id} falls off the protected creature"
        );
        assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    }
}
