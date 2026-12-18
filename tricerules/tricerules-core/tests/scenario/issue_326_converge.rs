//! Converge (#326): the colors of mana spent to cast an object, read by its entry replacement
//! (Rancorous Archaic), by the resolving spell itself (Together as One), and by a cast trigger
//! from the triggering spell (Magmablood Archaic).
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::{
    AbilityPresentation, Amount, CountExpression, CounterKind, Keyword, SpellEffectKind,
};
use tricerules_proto::ruled::v1::{ruled_command::Cmd, PaymentMana, PreviewPayment};

fn setup(seed: u64) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("island", &[]), deck_with("forest", &[])]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut engine);
    engine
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

fn hand_len(engine: &GameEngine, player: usize) -> usize {
    engine.state.players[player].hand.len()
}

fn converge_count() -> Amount {
    Amount::Count(CountExpression::ManaColorsSpentToCast)
}

// --- Rancorous Archaic -------------------------------------------------------------------------

#[test]
fn rancorous_archaic_registers_its_printed_identity() {
    let card = tricerules_cards::registry::global()
        .get("rancorous_archaic")
        .expect("Rancorous Archaic");
    let face = card.primary_face();
    assert_eq!(card.name, "Rancorous Archaic");
    assert_eq!(face.mana_cost.to_string(), "{5}");
    assert_eq!(face.types, ["Creature", "Avatar"]);
    assert!(face.colors().is_empty());
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    assert_eq!(face.keywords, [Keyword::Reach, Keyword::Trample]);
    assert_eq!(face.static_abilities.len(), 1);
    assert_eq!(
        face.static_abilities[0].presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &face.static_abilities[0].definition,
        tricerules_cards::primitives::StaticAbilityDef::EntersWithCounters {
            affected: tricerules_cards::primitives::EntersWithCountersAffected::Self_,
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Count(CountExpression::ManaColorsSpentToCast),
            cast_cost_condition: None,
        }
    ));
}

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
fn together_as_one_registers_three_converge_clauses_in_printed_order() {
    let card = tricerules_cards::registry::global()
        .get("together_as_one")
        .expect("Together as One");
    let face = card.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{6}");
    assert_eq!(face.types, ["Sorcery"]);
    assert!(face.colors().is_empty());
    assert!(matches!(
        face.spell_effect.as_slice(),
        [
            SpellEffectKind::TargetPlayerDraws { count: draw, .. },
            SpellEffectKind::DamageTarget { amount: damage, .. },
            SpellEffectKind::GainLife { amount: life, .. },
        ] if *draw == converge_count() && *damage == converge_count() && *life == converge_count()
    ));
    let groups = &face.targeting.as_ref().expect("two target groups").groups;
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!(groups[1].effect_indices, [1]);
}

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
        let opponent_hand = hand_len(&engine, 1);
        finish(&mut engine);
        assert_eq!(
            hand_len(&engine, 1),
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
    let hand = hand_len(&engine, 0);
    finish(&mut engine);
    assert_eq!(hand_len(&engine, 0), hand);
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
    copy.mana_colors_spent_to_cast = Default::default();
    engine.state.stack.push(copy);

    let hand = hand_len(&engine, 0);
    finish(&mut engine);
    assert_eq!(
        hand_len(&engine, 0),
        hand + 4,
        "only the original draws its four"
    );
    assert_eq!(engine.state.players[1].life, 16);
    assert_eq!(engine.state.players[0].life, 24);
}

// --- Magmablood Archaic ------------------------------------------------------------------------

#[test]
fn magmablood_archaic_registers_its_entry_counters_and_cast_trigger() {
    let card = tricerules_cards::registry::global()
        .get("magmablood_archaic")
        .expect("Magmablood Archaic");
    let face = card.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{2/R}{2/R}{2/R}");
    assert_eq!(face.types, ["Creature", "Avatar"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    assert_eq!(face.keywords, [Keyword::Reach, Keyword::Trample]);
    assert!(matches!(
        &face.static_abilities[0].definition,
        tricerules_cards::primitives::StaticAbilityDef::EntersWithCounters {
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Count(CountExpression::ManaColorsSpentToCast),
            ..
        }
    ));
    let trigger = &face.triggered_abilities[0];
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    let [SpellEffectKind::PumpAll {
        power: 0,
        toughness: 0,
        scale: Some(scale),
        ..
    }] = trigger.effect.as_slice()
    else {
        panic!("one scaled PumpAll: {:?}", trigger.effect);
    };
    assert_eq!((scale.power_per_unit, scale.toughness_per_unit), (1, 0));
}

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
