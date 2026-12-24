//! Converge (#326): the colors of mana spent to cast an object, read by its entry replacement
//! (Rancorous Archaic), by the resolving spell itself (Together as One), and by a cast trigger
//! from the triggering spell (Magmablood Archaic).
use super::helpers::hand_size;
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, PaymentMana, PreviewPayment};

fn setup(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", &[]), deck_with("forest", &[])]),
    )
}

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> PaymentMana {
    PaymentMana { w, u, b, r, g, c }
}

/// Cast `card` from player 0's hand, paying exactly `payment` from a pool holding only it.
fn paid_cast(engine: &mut GameEngine, card: &str, targets: Vec<TargetRef>, payment: PaymentMana) {
    give_mana(
        engine,
        0,
        ManaGift {
            w: payment.w,
            u: payment.u,
            b: payment.b,
            r: payment.r,
            g: payment.g,
            c: payment.c,
        },
    );
    let mut command = cast_spell(hand_index_for_card(engine, 0, card), targets);
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        unreachable!()
    };
    let preview = engine.preview_payment_scenario(
        0,
        &PreviewPayment {
            cast_spell: Some(cast.clone()),
            ..Default::default()
        },
    );
    assert!(preview.valid, "{preview:?}");
    let mut selection = preview.selection.unwrap();
    selection.mana = Some(payment);
    cast.payment = Some(selection);
    semantic::accepted(engine, 0, &command);
}

fn finish(engine: &mut GameEngine) {
    semantic::complete(engine, 16, |_| None).require_exercised();
}

fn player_target(group_index: u32, player: i32) -> TargetRef {
    TargetRef {
        object_id: player as u32,
        group_index,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }
}

fn permanent_target(group_index: u32, object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index,
        kind: TargetRefKind::Permanent as i32,
        ..Default::default()
    }
}

fn stack_target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        ..Default::default()
    }
}

// --- Rancorous Archaic -------------------------------------------------------------------------

#[test]
fn rancorous_archaic_enters_with_one_counter_per_distinct_color_paid() {
    for (seed, payment, expected) in [
        (326_001, mana(1, 1, 1, 1, 1, 0), 5),
        (326_002, mana(3, 2, 0, 0, 0, 0), 2),
        (326_003, mana(1, 0, 0, 0, 0, 4), 1),
        (326_004, mana(0, 0, 0, 0, 0, 5), 0),
    ] {
        let mut engine = setup(seed);
        let archaic = inject_card_into_hand(&mut engine, 0, "rancorous_archaic");
        paid_cast(&mut engine, "rancorous_archaic", vec![], payment);
        finish(&mut engine);
        let object = &engine.state.objects[&archaic];
        assert_eq!(object.zone, tricerules_core::Zone::Battlefield);
        assert_eq!(
            object.counter_count(CounterKind::PlusOnePlusOne),
            expected,
            "{payment:?}"
        );
        assert_eq!(engine.effective_power(archaic), Some(2 + expected));
        assert_eq!(engine.effective_toughness(archaic), Some(2 + expected));
    }
}

#[test]
fn rancorous_archaic_put_onto_the_battlefield_without_being_cast_has_no_counters() {
    let mut engine = setup(326_005);
    let archaic = inject_permanent_on_battlefield(&mut engine, 0, "rancorous_archaic");
    assert_eq!(
        engine.state.objects[&archaic].counter_count(CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(engine.effective_power(archaic), Some(2));
}

// --- Together as One ---------------------------------------------------------------------------

#[test]
fn together_as_one_uses_the_distinct_colors_paid_for_every_clause() {
    for (seed, payment, x) in [
        (326_010, mana(1, 1, 1, 0, 0, 3), 3),
        (326_011, mana(1, 1, 1, 1, 2, 0), 5),
        (326_012, mana(0, 0, 0, 6, 0, 0), 1),
    ] {
        let mut engine = setup(seed);
        let bears = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
        inject_card_into_hand(&mut engine, 0, "together_as_one");
        paid_cast(
            &mut engine,
            "together_as_one",
            vec![player_target(0, 1), permanent_target(1, bears)],
            payment,
        );
        let opponent_hand = hand_size(&engine, 1);
        finish(&mut engine);
        assert_eq!(
            hand_size(&engine, 1),
            opponent_hand + x,
            "target player draws X"
        );
        assert_eq!(engine.state.players[0].life, 20 + x as i32, "you gain X");
        let bears_dead = engine.state.objects[&bears].zone != tricerules_core::Zone::Battlefield;
        assert_eq!(bears_dead, x >= 2, "X damage to the 2/2 target");
    }
}

#[test]
fn together_as_one_cast_with_only_colorless_mana_does_nothing() {
    let mut engine = setup(326_013);
    inject_card_into_hand(&mut engine, 0, "together_as_one");
    paid_cast(
        &mut engine,
        "together_as_one",
        vec![player_target(0, 0), player_target(1, 1)],
        mana(0, 0, 0, 0, 0, 6),
    );
    let hand = hand_size(&engine, 0);
    finish(&mut engine);
    assert_eq!(hand_size(&engine, 0), hand);
    assert_eq!(engine.state.players[0].life, 20);
    assert_eq!(engine.state.players[1].life, 20);
}

#[test]
fn an_uncast_copy_of_together_as_one_has_x_zero_while_the_original_keeps_its_colors() {
    let mut engine = setup(326_014);
    inject_card_into_hand(&mut engine, 0, "together_as_one");
    paid_cast(
        &mut engine,
        "together_as_one",
        vec![player_target(0, 0), player_target(1, 1)],
        mana(1, 1, 1, 1, 0, 2),
    );
    // The CR 707.10 copy at its own stack boundary, as engine copy effects create it: it was not
    // cast, so it carries no payment receipt of its own (ruling 2026-03-20).
    let mut copy = engine.state.stack.last().unwrap().clone();
    copy.id = engine.state.next_object_id;
    engine.state.next_object_id += 1;
    copy.is_copy = true;
    copy.cast_by = None;
    copy.cast_occurrence = None;
    copy.mana_spent_to_cast = Default::default();
    engine.state.stack.push(copy);

    let hand = hand_size(&engine, 0);
    finish(&mut engine);
    assert_eq!(
        hand_size(&engine, 0),
        hand + 4,
        "only the original draws its four"
    );
    assert_eq!(engine.state.players[1].life, 16);
    assert_eq!(engine.state.players[0].life, 24);
}

// --- Magmablood Archaic ------------------------------------------------------------------------

#[test]
fn magmablood_archaic_enters_with_counters_for_hybrid_mana_colors_paid() {
    for (seed, payment, expected) in [
        (326_020, mana(0, 0, 0, 3, 0, 0), 1),
        (326_021, mana(1, 1, 1, 1, 1, 0), 5),
        (326_022, mana(0, 0, 0, 1, 0, 4), 1),
    ] {
        let mut engine = setup(seed);
        let archaic = inject_card_into_hand(&mut engine, 0, "magmablood_archaic");
        paid_cast(&mut engine, "magmablood_archaic", vec![], payment);
        finish(&mut engine);
        assert_eq!(
            engine.state.objects[&archaic].counter_count(CounterKind::PlusOnePlusOne),
            expected,
            "{payment:?}"
        );
    }
}

#[test]
fn magmablood_archaic_pumps_your_creatures_by_the_instant_or_sorcerys_colors() {
    let mut engine = setup(326_023);
    let archaic = inject_permanent_on_battlefield(&mut engine, 0, "magmablood_archaic");
    let ally = inject_permanent_on_battlefield(&mut engine, 0, "grizzly_bears");
    let enemy = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "lightning_helix");
    paid_cast(
        &mut engine,
        "lightning_helix",
        vec![player_target(0, 1)],
        mana(1, 0, 0, 1, 0, 0),
    );
    finish(&mut engine);
    assert_eq!(engine.effective_power(archaic), Some(4));
    assert_eq!(engine.effective_toughness(archaic), Some(2));
    assert_eq!(engine.effective_power(ally), Some(4));
    assert_eq!(engine.effective_toughness(ally), Some(2));
    assert_eq!(
        engine.effective_power(enemy),
        Some(2),
        "only creatures you control"
    );
    assert_eq!(engine.state.players[1].life, 17);

    end_active_turn(&mut engine, 0);
    assert_eq!(
        engine.effective_power(archaic),
        Some(2),
        "until end of turn"
    );
    assert_eq!(engine.effective_power(ally), Some(2));
}

#[test]
fn magmablood_archaic_counts_the_triggering_spell_even_after_it_is_countered() {
    let mut engine = setup(326_024);
    let archaic = inject_permanent_on_battlefield(&mut engine, 0, "magmablood_archaic");
    inject_card_into_hand(&mut engine, 0, "lightning_helix");
    inject_card_into_hand(&mut engine, 1, "counterspell");
    paid_cast(
        &mut engine,
        "lightning_helix",
        vec![player_target(0, 1)],
        mana(1, 0, 0, 1, 0, 0),
    );
    let helix = engine
        .state
        .stack
        .iter()
        .find(|item| item.card_id == "lightning_helix")
        .expect("Helix on the stack")
        .id;
    semantic::accepted(&mut engine, 0, &pass());
    give_mana(
        &mut engine,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 1, "counterspell");
    semantic::accepted(&mut engine, 1, &cast_spell(slot, vec![stack_target(helix)]));
    finish(&mut engine);
    assert_eq!(engine.state.players[1].life, 20, "Helix was countered");
    assert_eq!(engine.state.players[0].life, 20);
    assert_eq!(
        engine.effective_power(archaic),
        Some(4),
        "the trigger captured both colors spent on the countered spell"
    );
}

#[test]
fn magmablood_archaic_ignores_creature_spells_and_opponents_spells() {
    let mut engine = setup(326_025);
    let archaic = inject_permanent_on_battlefield(&mut engine, 0, "magmablood_archaic");
    inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    paid_cast(&mut engine, "grizzly_bears", vec![], mana(0, 0, 0, 0, 1, 1));
    finish(&mut engine);
    assert_eq!(engine.effective_power(archaic), Some(2), "a creature spell");

    inject_card_into_hand(&mut engine, 1, "shock");
    give_mana(
        &mut engine,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    semantic::accepted(&mut engine, 0, &pass());
    let slot = hand_index_for_card(&engine, 1, "shock");
    semantic::accepted(&mut engine, 1, &cast_spell(slot, target_player(0)));
    finish(&mut engine);
    assert_eq!(engine.state.players[0].life, 18);
    assert_eq!(
        engine.effective_power(archaic),
        Some(2),
        "an opponent's spell"
    );
}

// --- Arcane Omens ------------------------------------------------------------------------------

#[test]
fn arcane_omens_makes_the_target_discard_one_card_per_color_paid() {
    for (seed, payment, hand, discarded) in [
        (326_100, mana(0, 1, 1, 1, 0, 2), 7, 3),
        (326_101, mana(1, 1, 1, 1, 1, 0), 7, 5),
        // Fewer cards than X: the whole hand goes.
        (326_102, mana(1, 1, 1, 1, 1, 0), 2, 2),
    ] {
        let mut engine = setup(seed);
        while hand_size(&engine, 1) > hand {
            let card = engine.state.players[1].hand.pop().unwrap();
            engine.state.players[1].library.push_back(card);
            engine.state.objects.get_mut(&card).unwrap().zone = tricerules_core::Zone::Library;
        }
        assert_eq!(hand_size(&engine, 1), hand);
        inject_card_into_hand(&mut engine, 0, "arcane_omens");
        paid_cast(
            &mut engine,
            "arcane_omens",
            vec![player_target(0, 1)],
            payment,
        );
        let mut prompts = 0;
        semantic::complete(&mut engine, 16, |engine| {
            prompts += 1;
            let choice = engine.state.pending_resolution.as_ref()?;
            assert_eq!(
                choice.deciding_player, 1,
                "the affected player chooses the cards"
            );
            let cards = engine.state.players[1].hand[..discarded].to_vec();
            Some((1, submit_resolution_choice(cards)))
        })
        .require_exercised();
        assert_eq!(hand_size(&engine, 1), hand - discarded, "{payment:?}");
        assert_eq!(engine.state.players[1].graveyard.len(), discarded);
        assert!(prompts <= 1);
    }
}

#[test]
fn arcane_omens_with_no_colored_mana_asks_for_nothing() {
    let mut engine = setup(326_103);
    inject_card_into_hand(&mut engine, 0, "arcane_omens");
    paid_cast(
        &mut engine,
        "arcane_omens",
        vec![player_target(0, 1)],
        mana(0, 0, 1, 0, 0, 4),
    );
    // A copy was not cast, so its X is 0 (ruling); it resolves first and needs no answer.
    let mut copy = engine.state.stack.last().unwrap().clone();
    copy.id = engine.state.next_object_id;
    engine.state.next_object_id += 1;
    copy.is_copy = true;
    copy.cast_by = None;
    copy.cast_occurrence = None;
    copy.mana_spent_to_cast = Default::default();
    engine.state.stack.push(copy);
    let hand = hand_size(&engine, 1);
    pass_both_players(&mut engine);
    assert!(engine.state.pending_resolution.is_none(), "no empty prompt");
    assert_eq!(engine.state.stack.len(), 1, "the copy resolved");
    assert_eq!(hand_size(&engine, 1), hand);
}

// --- Archaic's Agony ---------------------------------------------------------------------------

/// Cast Archaic's Agony at `target` and report how many cards player 0 may now play from exile.
fn agony_exiles(engine: &mut GameEngine, target: u32, payment: PaymentMana) -> usize {
    inject_card_into_hand(engine, 0, "archaics_agony");
    let library: Vec<u32> = engine.state.players[0].library.iter().copied().collect();
    paid_cast(
        engine,
        "archaics_agony",
        vec![permanent_target(0, target)],
        payment,
    );
    finish(engine);
    let left = engine.state.players[0].library.len();
    let exiled = &library[..library.len() - left];
    let mut playable: Vec<u32> = engine
        .state
        .active_exile_play_permissions
        .iter()
        .map(|permission| permission.object_id)
        .collect();
    playable.sort_unstable();
    let mut expected = exiled.to_vec();
    expected.sort_unstable();
    assert_eq!(
        playable, expected,
        "exactly the exiled cards from the top of the library may be played"
    );
    for card in exiled {
        assert_eq!(
            engine.state.objects[card].zone,
            tricerules_core::Zone::Exile
        );
    }
    exiled.len()
}

#[test]
fn archaics_agony_exiles_one_card_per_excess_damage() {
    for (seed, creature, payment, excess) in [
        (326_110, "grizzly_bears", mana(1, 1, 1, 1, 1, 0), 3),
        (326_111, "grizzly_bears", mana(0, 1, 0, 4, 0, 0), 0),
        (326_112, "grizzly_bears", mana(0, 0, 0, 5, 0, 0), 0),
    ] {
        let mut engine = setup(seed);
        let target = inject_permanent_on_battlefield(&mut engine, 1, creature);
        assert_eq!(
            agony_exiles(&mut engine, target, payment),
            excess,
            "{payment:?}"
        );
    }
}

#[test]
fn archaics_agony_counts_damage_already_marked_on_the_creature() {
    let mut engine = setup(326_113);
    let target = inject_permanent_on_battlefield(&mut engine, 1, "hill_giant");
    inject_card_into_hand(&mut engine, 0, "shock");
    paid_cast(
        &mut engine,
        "shock",
        vec![permanent_target(0, target)],
        mana(0, 0, 0, 1, 0, 0),
    );
    finish(&mut engine);
    assert_eq!(engine.state.objects[&target].damage, 2);
    // Three damage to a 3/3 with two damage marked: one is lethal, two are excess (ruling).
    assert_eq!(agony_exiles(&mut engine, target, mana(0, 1, 1, 3, 0, 0)), 2);
}

#[test]
fn archaics_agony_cards_are_playable_until_the_end_of_your_next_turn() {
    let mut engine = setup(326_114);
    let target = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    assert_eq!(agony_exiles(&mut engine, target, mana(0, 1, 1, 3, 0, 0)), 1);
    end_active_turn(&mut engine, 0);
    advance_to_main1_for(&mut engine, 0);
    assert_eq!(
        engine.state.active_exile_play_permissions.len(),
        1,
        "still playable on your next turn"
    );
    end_active_turn(&mut engine, 0);
    assert!(engine.state.active_exile_play_permissions.is_empty());
}

// --- Snarl Song --------------------------------------------------------------------------------

#[test]
fn snarl_song_puts_x_counters_on_each_fractal_and_gains_x_life() {
    for (seed, payment, x) in [
        (326_120, mana(1, 1, 0, 0, 4, 0), 3),
        (326_121, mana(0, 0, 0, 0, 6, 0), 1),
    ] {
        let mut engine = setup(seed);
        inject_card_into_hand(&mut engine, 0, "snarl_song");
        paid_cast(&mut engine, "snarl_song", vec![], payment);
        pass_both_players(&mut engine);
        let fractals = battlefield_token_oids(&engine, 0, "fractal_gu_0_0");
        assert_eq!(fractals.len(), 2);
        for fractal in fractals {
            assert_eq!(plus_one_counters(&engine, fractal), x);
            assert_eq!(engine.effective_power(fractal), Some(x));
            assert_eq!(engine.effective_toughness(fractal), Some(x));
        }
        assert_eq!(engine.state.players[0].life, 20 + x as i32);
    }
}

#[test]
fn snarl_song_with_x_zero_makes_fractals_that_die() {
    let mut engine = setup(326_122);
    inject_card_into_hand(&mut engine, 0, "snarl_song");
    paid_cast(&mut engine, "snarl_song", vec![], mana(0, 0, 0, 0, 6, 0));
    let spell = engine.state.stack.last_mut().unwrap();
    spell.mana_spent_to_cast = Default::default();
    pass_both_players(&mut engine);
    assert!(battlefield_token_oids(&engine, 0, "fractal_gu_0_0").is_empty());
    assert_eq!(engine.state.players[0].life, 20);
}

// --- Sundering Archaic -------------------------------------------------------------------------

/// Cast Sundering Archaic and pass until its trigger asks for a target or nothing is left.
fn sundering_trigger(engine: &mut GameEngine, payment: PaymentMana) -> u32 {
    let archaic = inject_card_into_hand(engine, 0, "sundering_archaic");
    paid_cast(engine, "sundering_archaic", vec![], payment);
    pass_both_players(engine);
    assert_eq!(
        engine.state.objects[&archaic].zone,
        tricerules_core::Zone::Battlefield
    );
    archaic
}

#[test]
fn sundering_archaic_exiles_only_within_the_colors_paid() {
    let mut engine = setup(326_130);
    let bears = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    let giant = inject_permanent_on_battlefield(&mut engine, 1, "hill_giant");
    let forest = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let own = inject_permanent_on_battlefield(&mut engine, 0, "grizzly_bears");
    sundering_trigger(&mut engine, mana(1, 1, 1, 0, 0, 3));
    for illegal in [giant, forest, own] {
        reject_unchanged(&mut engine, 0, &choose_trigger_permanent(illegal));
    }
    semantic::accepted(&mut engine, 0, &choose_trigger_permanent(bears));
    finish(&mut engine);
    assert_eq!(
        engine.state.objects[&bears].zone,
        tricerules_core::Zone::Exile
    );
    assert_eq!(
        engine.state.objects[&giant].zone,
        tricerules_core::Zone::Battlefield
    );
}

#[test]
fn sundering_archaic_keeps_its_limit_after_it_leaves_the_battlefield() {
    let mut engine = setup(326_131);
    let giant = inject_permanent_on_battlefield(&mut engine, 1, "hill_giant");
    let archaic = sundering_trigger(&mut engine, mana(1, 1, 1, 1, 0, 2));
    semantic::accepted(&mut engine, 0, &choose_trigger_permanent(giant));
    move_battlefield_to_hand(&mut engine, 0, archaic);
    finish(&mut engine);
    assert_eq!(
        engine.state.objects[&giant].zone,
        tricerules_core::Zone::Exile,
        "CR 608.2b rechecks the target against the mana spent on that cast"
    );
}

#[test]
fn sundering_archaic_cast_with_colorless_mana_can_only_take_mana_value_zero() {
    let mut engine = setup(326_132);
    let bears = inject_permanent_on_battlefield(&mut engine, 1, "grizzly_bears");
    sundering_trigger(&mut engine, mana(0, 0, 0, 0, 0, 6));
    finish(&mut engine);
    assert_eq!(
        engine.state.objects[&bears].zone,
        tricerules_core::Zone::Battlefield,
        "no legal target, so the trigger leaves the stack"
    );
}

// --- Transcendent Archaic ----------------------------------------------------------------------

/// Cast Transcendent Archaic with `payment` and stop at its first question, if it asks one.
fn transcendent_enters(engine: &mut GameEngine, payment: PaymentMana) {
    inject_card_into_hand(engine, 0, "transcendent_archaic");
    paid_cast(engine, "transcendent_archaic", vec![], payment);
    pass_both_players(engine);
    pass_both_players(engine);
}

#[test]
fn transcendent_archaic_draws_x_then_discards_two() {
    let mut engine = setup(326_140);
    transcendent_enters(&mut engine, mana(1, 1, 1, 1, 0, 3));
    let hand = hand_size(&engine, 0);
    semantic::accepted(&mut engine, 0, &select_resolution_branch(0));
    assert_eq!(hand_size(&engine, 0), hand + 4, "draws X before discarding");
    semantic::complete(&mut engine, 8, |engine| {
        let cards = engine.state.players[0].hand[..2].to_vec();
        Some((0, submit_resolution_choice(cards)))
    })
    .require_exercised();
    assert_eq!(hand_size(&engine, 0), hand + 2);
    assert_eq!(engine.state.players[0].graveyard.len(), 2);
}

#[test]
fn transcendent_archaic_discards_nothing_when_no_card_is_drawn() {
    // Declined.
    let mut engine = setup(326_141);
    transcendent_enters(&mut engine, mana(1, 1, 1, 1, 0, 3));
    let hand = hand_size(&engine, 0);
    semantic::accepted(
        &mut engine,
        0,
        &submit_resolution_decision(tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline),
    );
    finish(&mut engine);
    assert_eq!(hand_size(&engine, 0), hand);

    // X is 0.
    let mut engine = setup(326_142);
    transcendent_enters(&mut engine, mana(0, 0, 0, 0, 0, 7));
    let hand = hand_size(&engine, 0);
    semantic::complete(&mut engine, 8, |_| Some((0, select_resolution_branch(0))))
        .require_exercised();
    assert_eq!(hand_size(&engine, 0), hand);
    assert!(engine.state.players[0].graveyard.is_empty());
}

#[test]
fn transcendent_archaics_draw_cannot_be_chosen_past_a_draw_limit() {
    let mut engine = setup(326_143);
    let narset = inject_permanent_on_battlefield(&mut engine, 1, "narset,_parter_of_veils");
    engine
        .state
        .objects
        .get_mut(&narset)
        .unwrap()
        .counters
        .insert(CounterKind::Loyalty, 5);
    // Player 0 can draw one card at most this turn, so drawing two isn't offered (CR 121.2b).
    transcendent_enters(&mut engine, mana(1, 1, 0, 0, 0, 5));
    let hand = hand_size(&engine, 0);
    assert!(engine.state.pending_resolution.is_none());
    finish(&mut engine);
    assert_eq!(hand_size(&engine, 0), hand);
}

// --- Wildgrowth Archaic ------------------------------------------------------------------------

#[test]
fn wildgrowth_archaic_counts_its_own_colors_once() {
    for (seed, payment, x) in [
        (326_150, mana(1, 1, 0, 1, 1, 0), 4),
        (326_151, mana(0, 0, 0, 0, 2, 0), 1),
    ] {
        let mut engine = setup(seed);
        let archaic = inject_card_into_hand(&mut engine, 0, "wildgrowth_archaic");
        paid_cast(&mut engine, "wildgrowth_archaic", vec![], payment);
        assert_eq!(engine.state.stack.len(), 1, "it does not see its own cast");
        finish(&mut engine);
        assert_eq!(plus_one_counters(&engine, archaic), x, "{payment:?}");
    }
}

fn wildgrowth_on_battlefield(engine: &mut GameEngine) -> u32 {
    let archaic = inject_permanent_on_battlefield(engine, 0, "wildgrowth_archaic");
    engine
        .state
        .objects
        .get_mut(&archaic)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    archaic
}

#[test]
fn wildgrowth_archaic_gives_each_creature_spell_you_cast_its_own_counters() {
    let mut engine = setup(326_152);
    let archaic = wildgrowth_on_battlefield(&mut engine);
    let first = inject_card_into_hand(&mut engine, 0, "hill_giant");
    paid_cast(&mut engine, "hill_giant", vec![], mana(1, 1, 0, 1, 0, 1));
    finish(&mut engine);
    assert_eq!(plus_one_counters(&engine, first), 3);
    assert_eq!(engine.effective_power(first), Some(6));
    assert_eq!(plus_one_counters(&engine, archaic), 1, "only that creature");
    // The next cast is counted on its own.
    let second = inject_card_into_hand(&mut engine, 0, "hill_giant");
    paid_cast(&mut engine, "hill_giant", vec![], mana(0, 0, 0, 4, 0, 0));
    finish(&mut engine);
    assert_eq!(plus_one_counters(&engine, second), 1);
    assert_eq!(plus_one_counters(&engine, first), 3);
}

#[test]
fn wildgrowth_archaics_counters_add_up_and_can_be_increased() {
    // Two Wildgrowth Archaics give X each and Rancorous Archaic brings its own X. Hardened Scales
    // adds one to what each of those three effects puts on it (CR 614.16).
    for (seed, scales, expected) in [(326_153, false, 6), (326_154, true, 9)] {
        let mut engine = setup(seed);
        wildgrowth_on_battlefield(&mut engine);
        wildgrowth_on_battlefield(&mut engine);
        if scales {
            inject_permanent_on_battlefield(&mut engine, 0, "hardened_scales");
        }
        let rancorous = inject_card_into_hand(&mut engine, 0, "rancorous_archaic");
        paid_cast(
            &mut engine,
            "rancorous_archaic",
            vec![],
            mana(1, 1, 0, 0, 0, 3),
        );
        for _ in 0..12 {
            answer_trigger_order_in_engine_order(&mut engine);
            if engine.state.stack.is_empty() {
                break;
            }
            pass_both_players(&mut engine);
        }
        assert_eq!(
            plus_one_counters(&engine, rancorous),
            expected,
            "scales: {scales}"
        );
    }
}

#[test]
fn wildgrowth_archaic_still_adds_counters_after_it_leaves_but_not_to_a_countered_spells_card() {
    let mut engine = setup(326_155);
    let archaic = wildgrowth_on_battlefield(&mut engine);
    let giant = inject_card_into_hand(&mut engine, 0, "hill_giant");
    paid_cast(&mut engine, "hill_giant", vec![], mana(0, 1, 0, 3, 0, 0));
    pass_both_players(&mut engine);
    assert_eq!(engine.state.stack.len(), 1, "the trigger has resolved");
    move_battlefield_to_hand(&mut engine, 0, archaic);
    inject_card_into_hand(&mut engine, 1, "counterspell");
    semantic::accepted(&mut engine, 0, &pass());
    give_mana(
        &mut engine,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 1, "counterspell");
    semantic::accepted(&mut engine, 1, &cast_spell(slot, vec![stack_target(giant)]));
    finish(&mut engine);
    assert_eq!(
        engine.state.objects[&giant].zone,
        tricerules_core::Zone::Graveyard
    );
    // Cast again as a new object with no Archaic around: the old grant is gone.
    engine.state.players[0].graveyard.retain(|id| *id != giant);
    engine.state.players[0].hand.push(giant);
    engine.state.objects.get_mut(&giant).unwrap().zone = tricerules_core::Zone::Hand;
    paid_cast(&mut engine, "hill_giant", vec![], mana(0, 1, 0, 3, 0, 0));
    finish(&mut engine);
    assert_eq!(
        engine.state.objects[&giant].zone,
        tricerules_core::Zone::Battlefield
    );
    assert_eq!(plus_one_counters(&engine, giant), 0);

    let mut engine = setup(326_156);
    let archaic = wildgrowth_on_battlefield(&mut engine);
    let giant = inject_card_into_hand(&mut engine, 0, "hill_giant");
    paid_cast(&mut engine, "hill_giant", vec![], mana(0, 1, 0, 3, 0, 0));
    pass_both_players(&mut engine);
    move_battlefield_to_hand(&mut engine, 0, archaic);
    finish(&mut engine);
    assert_eq!(
        plus_one_counters(&engine, giant),
        2,
        "the resolved trigger no longer needs its source"
    );
}
