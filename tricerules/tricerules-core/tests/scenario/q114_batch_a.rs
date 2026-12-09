//! Actual-card scenarios for the queue-v114 three-shape batch.
//!
//! * `q114-01-aura-static-keyword`: Angelic Gift, Battle Mastery, Diplomatic Immunity,
//!   Robe of Mirrors;
//! * `q114-02-payload-then-draw`: Bandage, Withstand, Refresh, Tranquil Path,
//!   Slip Through Space;
//! * `q114-03-prowess-riders`: Dwarven Forge-Chanter, Ingenious Skaab, Jhessian Thief,
//!   Lotus-Eye Mystics.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
//!
//! CR 115.1/115.3 (targets), 121.1 (draw), 303.4a (Aura attach), 509.1b (blocking
//! restrictions), 601.2c (targets at cast), 603.6a (entry triggers), 608.2b (stale targets),
//! 608.2c (printed order), 611.2a/514.2 (until end of turn), 613.1f (keyword grants), 614.1a/615.1
//! (prevention shields), 701.8 (destroy), 701.19a-b (regeneration), 702.4 (double strike),
//! 702.18 (shroud), 702.21a-b (ward), 702.108a-b (prowess), 702.114a (devoid) and 704.5m
//! (unattached Aura cleanup).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{AttachmentRecipient, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand, TargetRef, TargetRefKind,
};

fn engine(seed: u64, _own: &[&str], _opposing: &[&str]) -> GameEngine {
    // All cards under test are injected into the requested zone; an empty extras deck keeps a
    // second deck copy from being the object that `hand_index_for_card` finds.
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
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

fn hand_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].hand.len()
}

fn library_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].library.len()
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let id = inject_card_into_hand(e, player, card);
    give_mana(e, player as i32, mana);
    let slot = hand_index_for_card(e, player, card);
    semantic::accepted(e, player as i32, &cast_spell(slot, targets));
    id
}

fn cast_aura(e: &mut GameEngine, card: &str, target: u32, mana: ManaGift) -> u32 {
    let id = cast_from_hand(e, 0, card, mana, target_object(target));
    resolve_entire_stack_two_player(e);
    id
}

fn keywords(e: &GameEngine, object: u32) -> Vec<Keyword> {
    e.characteristics(object)
        .expect("characteristics")
        .keywords
        .clone()
}

fn graveyard_object(e: &GameEngine, player: usize, card: &str) -> u32 {
    e.state.players[player]
        .graveyard
        .iter()
        .find(|oid| e.state.objects[oid].card_id == card)
        .copied()
        .unwrap_or_else(|| panic!("{card}: missing from player {player}'s graveyard"))
}

fn stack_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        ..Default::default()
    }]
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(object_id),
        })),
    }
}

// ============================================================================
// Family 01: Aura static keyword
// ============================================================================

#[test]
fn q114_aura_canary_angelic_gift_draws_and_grants_flying() {
    let mut e = engine(114_010_001, &["angelic_gift"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "angelic_gift");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "angelic_gift");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        hand_size(&e, 0),
        hand_before,
        "the spell leaves the hand and exactly one card is drawn"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "exactly one card is drawn from the library"
    );
    assert!(
        keywords(&e, bear).contains(&Keyword::Flying),
        "the printed flying grant applies"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "flying does not change the body"
    );
    let aura = battlefield_object_for_card(&e, 0, "angelic_gift");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );
}

#[test]
fn q114_aura_keyword_grants_match_printed_text() {
    for (index, (id, keyword, mana)) in [
        (
            "battle_mastery",
            Keyword::DoubleStrike,
            ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "diplomatic_immunity",
            Keyword::Shroud,
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "robe_of_mirrors",
            Keyword::Shroud,
            ManaGift {
                u: 1,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(114_011_000 + index as u64, &[id], &[]);
        let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_aura(&mut e, id, bear, mana);
        assert!(
            keywords(&e, bear).contains(&keyword),
            "{}: printed {keyword:?} grant",
            id
        );
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(2), Some(2)),
            "{}: the grant does not change the body",
            id
        );
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(bear)),
            "{}: attached after resolution",
            id
        );
    }
}

#[test]
fn q114_aura_grants_end_when_the_aura_leaves() {
    let mut e = engine(114_012_001, &["battle_mastery"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_aura(
        &mut e,
        "battle_mastery",
        bear,
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert!(keywords(&e, bear).contains(&Keyword::DoubleStrike));
    e.state.players[0].battlefield.retain(|oid| *oid != aura);
    e.state.players[0].graveyard.push(aura);
    e.state.objects.get_mut(&aura).expect("Aura").zone = Zone::Graveyard;
    e.initial_response_batch();
    assert!(
        !keywords(&e, bear).contains(&Keyword::DoubleStrike),
        "CR 613.1f: the grant ends with the Aura"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2))
    );
}

#[test]
fn q114_aura_shroud_prevents_targeting() {
    let mut e = engine(114_013_001, &["robe_of_mirrors", "lightning_bolt"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_aura(
        &mut e,
        "robe_of_mirrors",
        bear,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(bear)))
            .is_err(),
        "CR 702.18: shroud prevents the enchanted creature from being targeted"
    );
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    let aura = battlefield_object_for_card(&e, 0, "robe_of_mirrors");
    e.state.players[0].battlefield.retain(|oid| *oid != aura);
    e.state.players[0].graveyard.push(aura);
    e.state.objects.get_mut(&aura).expect("Aura").zone = Zone::Graveyard;
    e.initial_response_batch();
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Graveyard,
        "without shroud the same spell kills the creature"
    );
}

#[test]
fn q114_aura_own_shroud_does_not_apply_on_the_stack() {
    let mut e = engine(114_014_001, &["diplomatic_immunity"], &["counterspell"]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_from_hand(
        &mut e,
        0,
        "diplomatic_immunity",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target_object(bear),
    );
    assert_eq!(e.state.stack.len(), 1, "the Aura spell is on the stack");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    inject_card_into_hand(&mut e, 1, "counterspell");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "counterspell");
    semantic::accepted(&mut e, 1, &cast_spell(slot, stack_target(aura)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "the pinned 2004-10-04 ruling: shroud starts only on the battlefield"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q114_aura_own_shroud_blocks_targeting_on_battlefield() {
    let mut e = engine(114_016_001, &["diplomatic_immunity"], &["naturalize"]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_aura(
        &mut e,
        "diplomatic_immunity",
        bear,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let aura = battlefield_object_for_card(&e, 0, "diplomatic_immunity");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    inject_card_into_hand(&mut e, 1, "naturalize");
    give_mana(
        &mut e,
        1,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "naturalize");
    assert!(
        e.apply_scenario_command(1, &cast_spell(slot, target_object(aura)))
            .is_err(),
        "CR 702.18: the Aura's own shroud prevents targeting it on the battlefield"
    );
    assert_eq!(e.state.objects[&aura].zone, Zone::Battlefield);
}

#[test]
fn q114_aura_stale_target_does_not_enter_or_draw() {
    let mut e = engine(114_015_001, &["angelic_gift"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "angelic_gift");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "angelic_gift");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    move_permanent_to_graveyard(&mut e, 0, bear);
    resolve_entire_stack_two_player(&mut e);
    let aura = e.state.players[0]
        .graveyard
        .iter()
        .find(|oid| e.state.objects[oid].card_id == "angelic_gift")
        .copied()
        .expect("the fizzled Aura is in the graveyard");
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "the fizzled Aura is in the graveyard"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before,
        "the entry trigger never happened, so no card was drawn"
    );
}

// ============================================================================
// Family 02: payload then draw
// ============================================================================

#[test]
fn q114_payload_canary_bandage_draws_then_shields_one() {
    let mut e = engine(114_020_001, &["bandage", "lightning_bolt"], &[]);
    inject_card_into_hand(&mut e, 0, "bandage");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "bandage");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_player(0)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        hand_size(&e, 0),
        hand_before,
        "the spell leaves and the draw arrives"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "one card was drawn"
    );

    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let bolt = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(bolt, target_player(0)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 18,
        "the one-point shield absorbs exactly one of the three damage"
    );
}

#[test]
fn q114_payload_withstand_absorbs_three_and_draws() {
    let mut e = engine(114_021_001, &["withstand", "alchemists_greeting"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "withstand");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "withstand");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(library_size(&e, 0), library_before - 1);
    inject_card_into_hand(&mut e, 0, "alchemists_greeting");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 4,
            ..Default::default()
        },
    );
    let greeting = hand_index_for_card(&e, 0, "alchemists_greeting");
    semantic::accepted(&mut e, 0, &cast_spell(greeting, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "the 2/2 survives the one point that gets through"
    );
    assert_eq!(
        e.state.objects[&bear].damage, 1,
        "the shield prevented exactly three of the four damage"
    );
}

#[test]
fn q114_payload_refresh_regenerates_and_draws() {
    let mut e = engine(114_022_001, &["refresh", "murder"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "bad_moon");
    inject_card_into_hand(&mut e, 0, "refresh");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "refresh");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(enchantment)))
            .is_err(),
        "CR 115.1: Refresh can target only a creature"
    );
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(library_size(&e, 0), library_before - 1);
    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let murder = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(murder, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "CR 701.19: the regeneration shield replaces the next destruction"
    );
}

#[test]
fn q114_payload_tranquil_path_sweeps_enchantments_then_draws() {
    let mut e = engine(
        114_023_001,
        &["tranquil_path", "angelic_gift", "battle_mastery"],
        &[],
    );
    let bear_a = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bear_b = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
    let non_aura = inject_permanent_on_battlefield(&mut e, 1, "bad_moon");
    cast_aura(
        &mut e,
        "angelic_gift",
        bear_a,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    cast_aura(
        &mut e,
        "battle_mastery",
        bear_b,
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "tranquil_path");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 4,
            ..Default::default()
        },
    );
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "tranquil_path");
    semantic::accepted(&mut e, 0, &cast_spell(slot, Vec::new()));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear_a].zone,
        Zone::Battlefield,
        "the sweep is enchantment-only"
    );
    assert_eq!(e.state.objects[&bear_b].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&graveyard_object(&e, 0, "angelic_gift")].zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state.objects[&graveyard_object(&e, 0, "battle_mastery")].zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state.objects[&non_aura].zone,
        Zone::Graveyard,
        "the sweep destroys a non-Aura enchantment too"
    );
    assert_eq!(hand_size(&e, 0), hand_before);
    assert_eq!(library_size(&e, 0), library_before - 1);
}

#[test]
fn q114_payload_slip_through_space_is_colorless_and_unblockable() {
    let mut e = engine(114_024_001, &["slip_through_space"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let other = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let definition = tricerules_cards::registry::global()
        .get("slip_through_space")
        .expect("definition");
    assert!(
        definition.primary_face().colors().is_empty(),
        "CR 702.114a: devoid makes the card colorless in every zone"
    );
    inject_card_into_hand(&mut e, 0, "slip_through_space");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "slip_through_space");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(library_size(&e, 0), library_before - 1);

    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![bear, other]))
        .expect("declare both attackers");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == bear),
        "CR 509.1b: no blocker is legal against the restricted creature"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == other),
        "the Chosen scope leaves the other attacker blockable"
    );
    assert_eq!(
        e.state.objects[&blocker].zone,
        Zone::Battlefield,
        "a potential blocker exists but the restriction forbids it against the chosen attacker"
    );
}

#[test]
fn q114_payload_stale_target_skips_the_draw() {
    let mut e = engine(114_025_001, &["refresh"], &[]);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "refresh");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let library_before = library_size(&e, 0);
    let slot = hand_index_for_card(&e, 0, "refresh");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    move_permanent_to_graveyard(&mut e, 0, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        library_size(&e, 0),
        library_before,
        "CR 608.2b: the sole target is stale, so none of the effects happen"
    );
}

// ============================================================================
// Family 03: prowess riders
// ============================================================================

#[test]
fn q114_prowess_canary_ingenious_skaab_pumps_on_noncreature_spell() {
    let mut e = engine(114_030_001, &["ingenious_skaab", "lightning_bolt"], &[]);
    let skaab = cast_from_hand(
        &mut e,
        0,
        "ingenious_skaab",
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
        Vec::new(),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(skaab), e.effective_toughness(skaab)),
        (Some(2), Some(3)),
        "printed 2/3 body"
    );
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let bolt = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(bolt, target_player(1)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(skaab), e.effective_toughness(skaab)),
        (Some(3), Some(4)),
        "prowess pumps the creature until end of turn"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &activate_ability_for(&e, skaab, 0, Vec::new()))
        .expect("activate {U}: +1/-1");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(skaab), e.effective_toughness(skaab)),
        (Some(4), Some(3)),
        "the printed activated ability trades one toughness for one power"
    );
}

#[test]
fn q114_prowess_each_member_has_the_shared_trigger() {
    for (index, (id, power, toughness, mana)) in [
        (
            "dwarven_forge-chanter",
            1,
            3,
            ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "ingenious_skaab",
            2,
            3,
            ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
        ),
        (
            "jhessian_thief",
            1,
            3,
            ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
        ),
        (
            "lotus-eye_mystics",
            3,
            2,
            ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(114_031_000 + index as u64, &[id, "lightning_bolt"], &[]);
        let creature = cast_from_hand(&mut e, 0, id, mana, Vec::new());
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(power), Some(toughness)),
            "{}: printed body",
            id
        );
        inject_card_into_hand(&mut e, 0, "lightning_bolt");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        let bolt = hand_index_for_card(&e, 0, "lightning_bolt");
        semantic::accepted(&mut e, 0, &cast_spell(bolt, target_player(1)));
        assert_eq!(
            e.state.stack.len(),
            2,
            "{}: the prowess trigger is above the spell",
            id
        );
        assert!(
            e.state.stack.last().expect("trigger").is_triggered,
            "{}: the top stack object is the prowess trigger",
            id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(power + 1), Some(toughness + 1)),
            "{}: prowess triggers once for the noncreature spell",
            id
        );

        cast_from_hand(
            &mut e,
            0,
            "grizzly_bears",
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            Vec::new(),
        );
        assert_eq!(
            e.state.stack.len(),
            1,
            "{}: a creature spell does not trigger prowess",
            id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(power + 1), Some(toughness + 1)),
            "{}: the creature spell added no prowess pump",
            id
        );
    }
}

#[test]
fn q114_prowess_creature_spell_does_not_trigger() {
    let mut e = engine(114_032_001, &["jhessian_thief", "grizzly_bears"], &[]);
    let thief = cast_from_hand(
        &mut e,
        0,
        "jhessian_thief",
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
        Vec::new(),
    );
    resolve_entire_stack_two_player(&mut e);
    cast_from_hand(
        &mut e,
        0,
        "grizzly_bears",
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
        Vec::new(),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(thief), e.effective_toughness(thief)),
        (Some(1), Some(3)),
        "CR 702.108a: a creature spell does not trigger prowess"
    );
}

#[test]
fn q114_prowess_combat_damage_draws() {
    let mut e = engine(114_033_001, &["jhessian_thief"], &[]);
    // Enter ready so the attack is legal on this turn; the printed body and trigger are the
    // actual card's. The cast cost is covered by the identity test.
    let thief = inject_creature_with_stats(&mut e, 0, "jhessian_thief", 1, 3);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    let hand_before = hand_size(&e, 0);
    let library_before = library_size(&e, 0);
    e.apply_scenario_command(0, &declare_attackers(vec![thief]))
        .expect("declare the attacker");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 19,
        "the unblocked 1/3 deals its printed one damage"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        hand_size(&e, 0),
        hand_before + 1,
        "the combat-damage trigger draws one card"
    );
    assert_eq!(library_size(&e, 0), library_before - 1);
}

#[test]
fn q114_prowess_etb_returns_enchantment() {
    let mut e = engine(114_034_001, &["lotus-eye_mystics"], &[]);
    let enchantment = inject_graveyard_card(&mut e, 0, "angelic_gift");
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opponent_enchantment = inject_graveyard_card(&mut e, 1, "angelic_gift");
    inject_card_into_hand(&mut e, 0, "lotus-eye_mystics");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lotus-eye_mystics");
    semantic::accepted(&mut e, 0, &cast_spell(slot, Vec::new()));
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1, "the entry trigger waits");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(creature))
            .is_err(),
        "CR 115.1d: only an enchantment card is a legal graveyard target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opponent_enchantment))
            .is_err(),
        "the printed instruction names only your graveyard"
    );
    e.apply_scenario_command(0, &choose_trigger_target(enchantment))
        .expect("choose the enchantment card");
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].hand.contains(&enchantment),
        "the chosen enchantment card returns to its owner's hand"
    );
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Hand);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
}

#[test]
fn q114_prowess_ward_declining_counters_the_spell() {
    let mut e = engine(114_035_001, &["dwarven_forge-chanter"], &["lightning_bolt"]);
    let chanter = inject_creature_on_battlefield(&mut e, 0, "dwarven_forge-chanter");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    inject_card_into_hand(&mut e, 1, "lightning_bolt");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "lightning_bolt");
    semantic::accepted(&mut e, 1, &cast_spell(slot, target_object(chanter)));
    assert_eq!(e.state.stack.len(), 2, "Ward triggers above the spell");
    let batch = pass_both_players_with_batch(&mut e);
    let prompt = find_resolution_choice(&batch).expect("Ward publishes its payment prompt");
    assert_eq!(prompt.deciding_player_id, 1, "the targeting player pays");
    semantic::accepted(
        &mut e,
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 20, "declining pays no life");
    assert_eq!(
        e.state.objects[&chanter].zone,
        Zone::Battlefield,
        "the countered spell never damages the Forge-Chanter"
    );
}

#[test]
fn q114_prowess_ward_paying_two_life_lets_the_spell_resolve() {
    let mut e = engine(114_036_001, &["dwarven_forge-chanter"], &["lightning_bolt"]);
    let chanter = inject_creature_on_battlefield(&mut e, 0, "dwarven_forge-chanter");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    inject_card_into_hand(&mut e, 1, "lightning_bolt");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "lightning_bolt");
    semantic::accepted(&mut e, 1, &cast_spell(slot, target_object(chanter)));
    let _ = pass_both_players_with_batch(&mut e);
    semantic::accepted(
        &mut e,
        1,
        &submit_resolution_decision(ResolutionChoiceDecision::SelectBranch),
    );
    assert_eq!(e.state.players[1].life, 18, "exactly 2 life is paid");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&chanter].zone,
        Zone::Graveyard,
        "the 3 damage kills the printed 1/3 body"
    );
}
