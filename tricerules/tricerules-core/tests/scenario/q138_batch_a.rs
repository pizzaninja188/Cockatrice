//! Actual-card scenarios for the queue-v138 three-family batch:
//!
//! * `q138-01-delayed-draw-complements`: Flare, Force Void, Heal, Mystic Melting (Bone Harvest ejected, issue #553);
//! * `q138-02-sacrifice-counter`: Bloodflow Connoisseur, Carrion Feeder, Scarland Thrinax;
//! * `q138-03-equipment-trample`: Brawler's Plate, Meteoric Mace, Ramosian Greatsword.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/601.2c (targets), 118.12/118.12a (soft-counter payment), 120.3 (damage), 121.1
//! (draw), 122.1/122.2 (counters), 301.5/702.6 (Equipment and equip), 502.3/514.2 (until cleanup), 509.1b (block restrictions), 603.7a-b/d (delayed
//! triggers), 608.2b (stale targets), 613.4c (layer 7d), 614.1a/615.1 (prevention), 701.6
//! (counter), 701.8 (destroy), 701.21a (sacrifice as a cost), 702.19 (trample), 702.51a-c
//! (convoke), 702.85a-c (cascade) and 503.1 (the next upkeep).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{BlockPair, RuledCommand, TargetRef};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("island", opposing),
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

fn target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index: 0,
        ..Default::default()
    }
}

fn spell_target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index: 0,
        ..Default::default()
    }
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

fn plus_one_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

// ── 01 spells that draw at the next turn's upkeep ────────────────────────

fn cast_from_hand(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) {
    let index = player as usize;
    give_mana(e, player, mana);
    let slot = inject_card_into_hand(e, index, card_id);
    let hand_slot = e.state.players[index]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("the injected spell is in hand");
    e.apply_scenario_command(player, &cast_spell(hand_slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    resolve_entire_stack_two_player(e);
}

fn advance_to_upkeep_of(e: &mut GameEngine, _caster: i32) {
    let ending = e.state.active_player_id();
    end_active_turn(e, ending);
    assert_eq!(e.state.active_player_id(), 1 - ending);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(e);
    resolve_entire_stack_two_player(e);
}

fn assert_drawn_at_next_upkeep(
    e: &mut GameEngine,
    caster: i32,
    hand_before: usize,
    library_before: usize,
    opponent_hand_before: usize,
    opponent_library_before: usize,
) {
    advance_to_upkeep_of(e, caster);
    let index = caster as usize;
    let other = 1 - index;
    assert_eq!(
        e.state.players[index].hand.len(),
        hand_before + 1,
        "the spell's controller draws exactly one card"
    );
    assert_eq!(
        e.state.players[index].library.len(),
        library_before - 1,
        "exactly one card leaves the controller's library"
    );
    assert_eq!(
        e.state.players[other].hand.len(),
        opponent_hand_before,
        "the opponent does not draw"
    );
    assert_eq!(
        e.state.players[other].library.len(),
        opponent_library_before,
        "the opponent's library is untouched"
    );
}

#[test]
fn q138_delayed_draw_canary_flare_deals_one_and_draws() {
    let mut e = engine(138_010_001, &[], &[]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        0,
        "flare",
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
        target_player(1),
    );
    assert_eq!(e.state.players[1].life, 19, "the printed one damage");
    assert_drawn_at_next_upkeep(
        &mut e,
        0,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q138_delayed_draw_heal_prevents_one_and_draws_even_without_damage() {
    let mut e = engine(138_010_002, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        0,
        "heal",
        ManaGift {
            w: 1,
            ..Default::default()
        },
        vec![target(creature)],
    );
    assert_eq!(
        e.state.objects[&creature].damage, 0,
        "no damage was dealt, but the shield still existed"
    );
    assert_drawn_at_next_upkeep(
        &mut e,
        0,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q138_delayed_draw_heal_absorbs_one_of_three_and_draws() {
    let mut e = engine(138_010_003, &[], &["grizzly_bears"]);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 3, 3);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        0,
        "heal",
        ManaGift {
            w: 1,
            ..Default::default()
        },
        vec![target(creature)],
    );
    cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        vec![target(creature)],
    );
    assert_eq!(
        e.state.objects[&creature].damage, 2,
        "the one-point shield absorbs one of the three damage"
    );
    assert_drawn_at_next_upkeep(
        &mut e,
        0,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q138_delayed_draw_force_void_counters_and_draws_when_payment_is_declined() {
    let mut e = engine(138_010_004, &[], &[]);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(bolt_slot, target_player(1)))
        .expect("cast Lightning Bolt");
    let bolt = e.state.stack.last().expect("Bolt on stack").id;
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");

    inject_card_into_hand(&mut e, 1, "force_void");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let force_void_slot = hand_index_for_card(&e, 1, "force_void");
    e.apply_scenario_command(1, &cast_spell(force_void_slot, vec![spell_target(bolt)]))
        .expect("cast Force Void");
    let force_void = e.state.stack.last().expect("Force Void on stack").id;
    e.apply_scenario_command(1, &pass())
        .expect("Force Void controller passes");
    let parked = e
        .apply_scenario_command(0, &pass())
        .expect("target controller passes to resolve Force Void");
    let choice = find_resolution_choice(&parked).expect("payment choice");
    assert_eq!(choice.generic_mana_cost, 1, "the printed {{1}}");
    assert_eq!(choice.deciding_player_id, 0);
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline),
    )
    .expect("decline the optional payment");
    assert!(
        e.state.players[0].graveyard.contains(&bolt),
        "the bolt is countered"
    );
    assert!(
        e.state.players[1].graveyard.contains(&force_void),
        "the counter is in its owner's graveyard"
    );
    let hand_before = e.state.players[1].hand.len();
    let library_before = e.state.players[1].library.len();
    advance_to_upkeep_of(&mut e, 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        hand_before + 1,
        "Force Void's controller draws at the next upkeep"
    );
    assert_eq!(e.state.players[1].library.len(), library_before - 1);
}

#[test]
fn q138_delayed_draw_force_void_pays_and_still_draws() {
    let mut e = engine(138_010_005, &[], &[]);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(bolt_slot, target_player(1)))
        .expect("cast Lightning Bolt");
    let bolt = e.state.stack.last().expect("Bolt on stack").id;
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");

    inject_card_into_hand(&mut e, 1, "force_void");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let force_void_slot = hand_index_for_card(&e, 1, "force_void");
    e.apply_scenario_command(1, &cast_spell(force_void_slot, vec![spell_target(bolt)]))
        .expect("cast Force Void");
    e.apply_scenario_command(1, &pass())
        .expect("Force Void controller passes");
    let parked = e
        .apply_scenario_command(0, &pass())
        .expect("target controller passes to resolve Force Void");
    let choice = find_resolution_choice(&parked).expect("payment choice");
    assert_eq!(choice.generic_mana_cost, 1);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    submit_mana_resolution_decision(
        &mut e,
        0,
        tricerules_proto::ruled::v1::ResolutionChoiceDecision::PayMana,
    )
    .expect("pay the printed {1}");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 17,
        "the bolt resolves after payment"
    );
    assert!(
        e.state.players[0].graveyard.contains(&bolt),
        "the resolved bolt is in the graveyard"
    );
    let hand_before = e.state.players[1].hand.len();
    let library_before = e.state.players[1].library.len();
    advance_to_upkeep_of(&mut e, 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        hand_before + 1,
        "the delayed draw happens whether or not payment was made"
    );
    assert_eq!(e.state.players[1].library.len(), library_before - 1);
}

#[test]
fn q138_delayed_draw_mystic_melting_destroys_artifact_then_draws() {
    let mut e = engine(138_010_008, &[], &[]);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        0,
        "mystic_melting",
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
        vec![target(artifact)],
    );
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Graveyard,
        "the artifact is destroyed"
    );
    assert_drawn_at_next_upkeep(
        &mut e,
        0,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q138_delayed_draw_mystic_melting_destroys_enchantment_then_draws() {
    let mut e = engine(138_010_009, &[], &[]);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "abundance");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        0,
        "mystic_melting",
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
        vec![target(enchantment)],
    );
    assert_eq!(
        e.state.objects[&enchantment].zone,
        Zone::Graveyard,
        "the enchantment is destroyed"
    );
    assert_drawn_at_next_upkeep(
        &mut e,
        0,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q138_delayed_draw_rejects_an_illegal_target_and_creates_no_delayed_trigger() {
    let mut e = engine(138_010_010, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "mystic_melting");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("Mystic Melting in hand");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![target(creature)]))
            .is_err(),
        "a creature is not an artifact or enchantment"
    );
    assert_eq!(e.state.objects[&slot].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    let library_before = e.state.players[0].library.len();
    advance_to_upkeep_of(&mut e, 0);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "a rejected cast creates no delayed draw trigger"
    );
}

// ── 02 sacrifice a creature: put a +1/+1 counter ────────────────────────

fn source_on_battlefield(engine: &mut GameEngine, id: &str) -> u32 {
    inject_card_into_hand(engine, 0, id);
    relocate_to_battlefield(engine, 0, id, false)
}

fn activate_sacrifice(source: u32, sacrificed: u32) -> RuledCommand {
    activate_ability_with_costs(
        source,
        0,
        vec![],
        vec![permanent_cost_selection(0, sacrificed)],
    )
}

#[test]
fn q138_sacrifice_counter_canary_bloodflow_sacrifices_and_adds_one() {
    let mut e = engine(138_020_001, &[], &[]);
    let source = source_on_battlefield(&mut e, "bloodflow_connoisseur");
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &activate_sacrifice(source, fodder))
        .expect("activate the sacrifice ability");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(plus_one_counters(&e, source), 1);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "the printed +1/+1 counter"
    );
}

#[test]
fn q138_sacrifice_counter_cards_accumulate_counters() {
    for (index, (id, base_power, base_toughness)) in [
        ("bloodflow_connoisseur", 1, 1),
        ("carrion_feeder", 1, 1),
        ("scarland_thrinax", 2, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(138_021_000 + index as u64, &[], &[]);
        let source = source_on_battlefield(&mut e, id);
        let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        e.apply_scenario_command(0, &activate_sacrifice(source, first))
            .unwrap_or_else(|error| panic!("{id}: first activation: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        e.apply_scenario_command(0, &activate_sacrifice(source, second))
            .unwrap_or_else(|error| panic!("{id}: second activation: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(plus_one_counters(&e, source), 2, "{id}");
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(base_power + 2), Some(base_toughness + 2)),
            "{id}: two printed +1/+1 counters"
        );
    }
}

#[test]
fn q138_sacrifice_counter_cards_can_sacrifice_themselves_without_a_counter() {
    for (index, id) in [
        "bloodflow_connoisseur",
        "carrion_feeder",
        "scarland_thrinax",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(138_022_000 + index as u64, &[], &[]);
        let source = source_on_battlefield(&mut e, id);
        e.apply_scenario_command(0, &activate_sacrifice(source, source))
            .unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{id}: the source paid its own cost"
        );
        assert_eq!(e.state.stack.len(), 1, "{id}");
        resolve_entire_stack_two_player(&mut e);
        assert!(e.state.stack.is_empty(), "{id}");
        assert_eq!(
            plus_one_counters(&e, source),
            0,
            "{id}: the departed source receives no counter"
        );
    }
}

#[test]
fn q138_sacrifice_counter_rejects_an_opponents_creature_as_cost() {
    for (index, id) in [
        "bloodflow_connoisseur",
        "carrion_feeder",
        "scarland_thrinax",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(138_023_000 + index as u64, &[], &[]);
        let source = source_on_battlefield(&mut e, id);
        let theirs = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        assert!(
            e.apply_scenario_command(0, &activate_sacrifice(source, theirs))
                .is_err(),
            "{id}: an opponent's creature cannot pay the cost"
        );
        assert_eq!(e.state.objects[&theirs].zone, Zone::Battlefield, "{id}");
        assert_eq!(plus_one_counters(&e, source), 0, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
    }
}

#[test]
fn q138_sacrifice_counter_cards_need_no_mana_and_keep_the_source_untapped() {
    for (index, id) in [
        "bloodflow_connoisseur",
        "carrion_feeder",
        "scarland_thrinax",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(138_024_000 + index as u64, &[], &[]);
        let source = source_on_battlefield(&mut e, id);
        let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        e.apply_scenario_command(0, &activate_sacrifice(source, fodder))
            .unwrap_or_else(|error| panic!("{id}: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        assert!(!e.state.objects[&source].tapped, "{id}");
        assert_eq!(plus_one_counters(&e, source), 1, "{id}");
    }
}

#[test]
fn q138_sacrifice_counter_carrion_feeder_cannot_block() {
    let mut e = engine(138_025_001, &[], &["carrion_feeder"]);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let feeder = move_ready_to_battlefield(&mut e, 1, "carrion_feeder");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    pass_both_players(&mut e);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == feeder),
        "Carrion Feeder is never offered as a blocker"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: feeder,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden block"
    );
}

// ── 03 fixed Equipment with trample ─────────────────────────────────────

struct EquipmentCase {
    id: &'static str,
    cast: ManaGift,
    equip: ManaGift,
    power: u32,
    toughness: u32,
}

fn equipment_cases() -> [EquipmentCase; 3] {
    [
        EquipmentCase {
            id: "brawlers_plate",
            cast: ManaGift {
                c: 3,
                ..Default::default()
            },
            equip: ManaGift {
                c: 4,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
        },
        EquipmentCase {
            id: "meteoric_mace",
            cast: ManaGift {
                r: 2,
                c: 4,
                ..Default::default()
            },
            equip: ManaGift {
                c: 4,
                ..Default::default()
            },
            power: 4,
            toughness: 0,
        },
        EquipmentCase {
            id: "ramosian_greatsword",
            cast: ManaGift {
                r: 1,
                c: 4,
                ..Default::default()
            },
            equip: ManaGift {
                c: 2,
                ..Default::default()
            },
            power: 3,
            toughness: 1,
        },
    ]
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn cast_equipment(e: &mut GameEngine, id: &str, cast: ManaGift) -> u32 {
    give_mana(e, 0, cast);
    let slot = inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {id}: {error:?}"));
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact cast cost");
    resolve_entire_stack_two_player(e);
    assert_eq!(e.state.objects[&slot].zone, Zone::Battlefield, "{id}");
    assert_eq!(
        e.state.objects[&slot].attached_to, None,
        "{id}: enters unattached"
    );
    slot
}

fn equip(e: &mut GameEngine, equipment: u32, creature: u32, mana: ManaGift, id: &str) {
    give_mana(e, 0, mana);
    apply_ability(e, 0, equipment, 0, target_object(creature)).expect("equip");
    pass_both_players(e);
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact equip cost");
    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(creature)),
        "{id}: attached to the chosen creature"
    );
}

#[test]
fn q138_equipment_trample_canary_brawlers_plate_grants_printed_bonus() {
    let case = &equipment_cases()[0];
    let mut e = engine(138_030_001, &[], &[]);
    let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let equipment = cast_equipment(&mut e, case.id, gift(&case.cast));
    equip(&mut e, equipment, host, gift(&case.equip), case.id);
    assert_eq!(e.effective_power(host), Some(4));
    assert_eq!(e.effective_toughness(host), Some(4));
    assert!(e.effective_has_keyword(host, Keyword::Trample));
}

#[test]
fn q138_equipment_trample_cards_grant_exact_printed_bonus_and_follow_reattachment() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = engine(138_031_000 + index as u64, &[], &[]);
        let equipment = cast_equipment(&mut e, case.id, gift(&case.cast));
        let first = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let second = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
        equip(&mut e, equipment, first, gift(&case.equip), case.id);
        assert_eq!(
            e.effective_power(first),
            Some(2 + case.power),
            "{}",
            case.id
        );
        assert_eq!(
            e.effective_toughness(first),
            Some(2 + case.toughness),
            "{}",
            case.id
        );
        assert!(
            e.effective_has_keyword(first, Keyword::Trample),
            "{}",
            case.id
        );
        equip(&mut e, equipment, second, gift(&case.equip), case.id);
        assert_eq!(e.effective_power(first), Some(2), "{}: old host", case.id);
        assert_eq!(
            e.effective_toughness(first),
            Some(2),
            "{}: old host",
            case.id
        );
        assert!(
            !e.effective_has_keyword(first, Keyword::Trample),
            "{}: old host",
            case.id
        );
        assert_eq!(
            e.effective_power(second),
            Some(2 + case.power),
            "{}: new host",
            case.id
        );
        assert_eq!(
            e.effective_toughness(second),
            Some(2 + case.toughness),
            "{}: new host",
            case.id
        );
        assert!(
            e.effective_has_keyword(second, Keyword::Trample),
            "{}: new host",
            case.id
        );
    }
}

#[test]
fn q138_equipment_trample_rejects_opponent_creature_targets() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = engine(138_032_000 + index as u64, &[], &[]);
        let equipment = cast_equipment(&mut e, case.id, gift(&case.cast));
        let opponent = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        give_mana(&mut e, 0, gift(&case.equip));
        let before = pool(&e);
        assert!(
            apply_ability(&mut e, 0, equipment, 0, target_object(opponent)).is_err(),
            "{}: opponent creature is not a legal equip target",
            case.id
        );
        assert_eq!(
            pool(&e),
            before,
            "{}: rejected equip spends no mana",
            case.id
        );
        assert_eq!(e.state.objects[&equipment].attached_to, None, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q138_equipment_trample_equips_only_at_sorcery_speed() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = engine(138_033_000 + index as u64, &[], &[]);
        let equipment = cast_equipment(&mut e, case.id, gift(&case.cast));
        let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        end_active_turn(&mut e, 0);
        give_mana(&mut e, 0, gift(&case.equip));
        assert!(
            apply_ability(&mut e, 0, equipment, 0, target_object(host)).is_err(),
            "{}: equip is illegal outside a sorcery-speed window",
            case.id
        );
        assert_eq!(e.state.objects[&equipment].attached_to, None, "{}", case.id);
    }
}

#[test]
fn q138_equipment_trample_fizzles_when_equip_target_leaves() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = engine(138_034_000 + index as u64, &[], &[]);
        let equipment = cast_equipment(&mut e, case.id, gift(&case.cast));
        let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        give_mana(&mut e, 0, gift(&case.equip));
        apply_ability(&mut e, 0, equipment, 0, target_object(host)).expect("activate equip");
        e.state.players[0]
            .battlefield
            .retain(|object| *object != host);
        e.state.players[0].graveyard.push(host);
        e.state.objects.get_mut(&host).expect("host").zone = Zone::Graveyard;
        *e.state.zone_change_generation.entry(host).or_default() += 1;
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&equipment].attached_to, None, "{}", case.id);
        assert_eq!(
            e.state.objects[&equipment].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
    }
}

fn put_on_top_of_library(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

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

#[test]
fn q138_equipment_trample_meteoric_mace_triggers_cascade_at_printed_mana_value() {
    let case = equipment_cases()
        .into_iter()
        .find(|case| case.id == "meteoric_mace")
        .expect("Meteoric Mace");
    let mut e = engine(138_035_001, &[], &[]);
    put_on_top_of_library(&mut e, 0, "opt");
    give_mana(&mut e, 0, gift(&case.cast));
    inject_card_into_hand(&mut e, 0, case.id);
    let hand_slot = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .expect("cast Meteoric Mace");
    let cascade = e
        .state
        .stack
        .iter()
        .find(|item| item.ability_text.as_deref() == Some("Cascade"))
        .expect("cascade trigger on the stack");
    assert_eq!(
        cascade
            .triggered_ability
            .as_ref()
            .expect("cascade trigger definition")
            .effect,
        [tricerules_cards::primitives::SpellEffectKind::Cascade {
            source_mana_value: 6
        }],
        "cascade compares against the printed mana value six"
    );
    resolve_declining_offers(&mut e);
    let equipment = e
        .state
        .objects
        .values()
        .find(|object| object.card_id == case.id)
        .expect("Meteoric Mace on the battlefield")
        .id;
    let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    equip(&mut e, equipment, host, gift(&case.equip), case.id);
    assert_eq!(e.effective_power(host), Some(6));
    assert_eq!(e.effective_toughness(host), Some(2));
    assert!(e.effective_has_keyword(host, Keyword::Trample));
}

fn draft_convoke(
    engine: &GameEngine,
    card: &str,
    convoked: &[u32],
    mana: &ManaGift,
    targets: Vec<TargetRef>,
) -> tricerules_proto::ruled::v1::CastSpell {
    let hand = hand_index_for_card(engine, 0, card);
    let hand_object = engine.state.players[0].hand[hand];
    tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets,
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: hand_object,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&hand_object)
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: engine.state.command_index,
            convoke: convoked
                .iter()
                .map(
                    |&oid| tricerules_proto::ruled::v1::ObjectPaymentContribution {
                        object: Some(tricerules_proto::ruled::v1::CostObjectRef {
                            object_id: oid,
                            zone_change_generation: engine
                                .state
                                .zone_change_generation
                                .get(&oid)
                                .copied()
                                .unwrap_or(0),
                        }),
                        kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                    },
                )
                .collect(),
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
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

#[test]
fn q138_equipment_trample_ramosian_greatsword_convokes_four_generic() {
    let case = equipment_cases()
        .into_iter()
        .find(|case| case.id == "ramosian_greatsword")
        .expect("Ramosian Greatsword");
    let mut e = engine(138_036_001, &[], &[]);
    let mut convoked = vec![];
    for _ in 0..4 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, case.id);
    let cast = draft_convoke(
        &e,
        case.id,
        &convoked,
        &ManaGift {
            r: 1,
            ..Default::default()
        },
        vec![],
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .expect("convoke the four generic symbols");
    for oid in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "the creature paid for one generic symbol"
        );
    }
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "only the red symbol was paid from the pool"
    );
    resolve_entire_stack_two_player(&mut e);
    let equipment = e
        .state
        .objects
        .values()
        .find(|object| object.card_id == case.id)
        .expect("Greatsword on the battlefield")
        .id;
    let host = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    equip(&mut e, equipment, host, gift(&case.equip), case.id);
    assert_eq!(e.effective_power(host), Some(5));
    assert_eq!(e.effective_toughness(host), Some(3));
    assert!(e.effective_has_keyword(host, Keyword::Trample));
}
