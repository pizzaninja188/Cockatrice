//! Issue #540: a negative printed power survives the layer system.
//!
//! Char-Rumbler (Oracle 758aeca5-6ef3-4463-a65a-66b39289cc86) prints -1/3, double strike and
//! "{R}: This creature gets +1/+0 until end of turn." CR 208.1 makes the printed -1 its base
//! power; CR 613.4c adds the pump in layer 7c; CR 510.1a means a creature with 0 or less power
//! assigns no combat damage; CR 702.4b gives double strike both damage steps. The 2007-05-01 and
//! 2021-03-19 rulings: it deals no damage at -1 or 0 and needs +2/+0 before it deals any.
use super::helpers::*;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::{ruled_event::Ev, RuledEventBatch};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("mountain", &[]), deck_with("island", &[])]);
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

fn cast_char_rumbler(e: &mut GameEngine) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    let card = inject_card_into_hand(e, 0, "char-rumbler");
    let hand_slot = hand_index_for_card(e, 0, "char-rumbler");
    semantic::accepted(e, 0, &cast_spell(hand_slot, vec![]));
    resolve_entire_stack_two_player(e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    card
}

fn pump(e: &mut GameEngine, creature: u32) {
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    apply_ability(e, 0, creature, 0, vec![]).expect("activate the {R} self-pump");
    resolve_entire_stack_two_player(e);
}

fn public_power_toughness(batch: &RuledEventBatch, object_id: u32) -> (i32, i32) {
    let view = batch
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view),
            _ => None,
        })
        .expect("batch carries a zone view");
    let object = view
        .per_player
        .iter()
        .flat_map(|player| player.battlefield_objects.iter())
        .find(|object| object.object_id == object_id)
        .expect("Char-Rumbler is public on the battlefield");
    (object.power, object.toughness)
}

#[test]
fn issue_540_char_rumbler_keeps_its_negative_printed_power_through_layer_seven() {
    let mut e = engine(540_001);
    let rumbler = cast_char_rumbler(&mut e);
    let characteristics = e.characteristics(rumbler).unwrap();
    assert_eq!(
        (
            characteristics.signed_power(),
            characteristics.signed_toughness()
        ),
        (Some(-1), Some(3)),
        "printed -1/3 is the layer-7 base"
    );
    assert_eq!(
        e.effective_power(rumbler),
        Some(0),
        "the nonnegative damage projection of -1 is 0"
    );
    assert_eq!(
        public_power_toughness(&e.initial_response_batch(), rumbler),
        (-1, 3),
        "the public battlefield view shows the signed printed power"
    );

    pump(&mut e, rumbler);
    assert_eq!(
        e.characteristics(rumbler).unwrap().signed_power(),
        Some(0),
        "one +1/+0 pump raises -1 to 0, not to 1"
    );
    pump(&mut e, rumbler);
    assert_eq!(e.characteristics(rumbler).unwrap().signed_power(), Some(1));
    assert_eq!(e.effective_toughness(rumbler), Some(3));
}

/// Attack unblocked after `pumps` activations and return the defender's life after the
/// first-strike step and after the regular damage step.
fn unblocked_attack_life(seed: u64, pumps: usize) -> (i32, i32) {
    let mut e = engine(seed);
    let rumbler = cast_char_rumbler(&mut e);
    // The fixture skips a turn cycle; summoning sickness is not under test here.
    e.state.objects.get_mut(&rumbler).unwrap().summoning_sick = false;
    for _ in 0..pumps {
        pump(&mut e, rumbler);
    }
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![rumbler]))
        .expect("declare Char-Rumbler");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass declare attackers");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass declare blockers");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass declare blockers");
    assert_eq!(
        e.state.turn_step,
        TurnStep::FirstStrikeDamage,
        "double strike creates a first-strike damage step even at 0 or less power"
    );
    let after_first_strike = e.state.players[1].life;
    e.apply_scenario_command(0, &pass())
        .expect("ap pass first-strike damage");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass first-strike damage");
    (after_first_strike, e.state.players[1].life)
}

#[test]
fn issue_540_char_rumbler_deals_no_combat_damage_until_pumped_twice() {
    assert_eq!(
        unblocked_attack_life(540_010, 0),
        (20, 20),
        "printed -1 power deals no damage and never negative damage"
    );
    assert_eq!(
        unblocked_attack_life(540_011, 1),
        (20, 20),
        "one pump leaves 0 power, which still deals no damage"
    );
    assert_eq!(
        unblocked_attack_life(540_012, 2),
        (19, 18),
        "two pumps give power 1, dealt in both double-strike steps"
    );
}
